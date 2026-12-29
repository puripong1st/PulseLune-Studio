//! 3-thread decoupled `OBS_SOURCE_CUSTOM_DRAW` + D3D11VA Zero-Copy screen receiver.
//!
//! - Thread 1 (RX + FEC): continuously drains UDP (never blocked by decode/Map), runs
//!   interleaved/contiguous XOR-1 FEC + stale-frame expiry + smart PLI, pushes to bounded 3-slot queue.
//! - Thread 2 (Decode + GPU VP): decodes on OBS's exact DXGI adapter LUID, blits NV12 -> BGRA8
//!   into an 8-slot `D3D11_RESOURCE_MISC_SHARED` VRAM ring via `ID3D11VideoProcessor` (0 CPU copies!).
//!   Falls back cleanly to CPU BGRA dynamic texture if D3D11/shared handles are unavailable.
//! - OBS graphics thread (`video_tick` / `video_render`): latches newest slot, opens shared handle
//!   once per generation via `gs_texture_open_shared`, draws via `OBS_EFFECT_OPAQUE` + GPU mirror.

use crate::d3d11_zerocopy::{detect_obs_d3d11_adapter, D3D11ZeroCopy, ZeroCopySubmit, SHARED_SLOT_COUNT};
use crate::telemetry::{self, is_obs_on_wifi, register_cam_source, unregister_cam_source, uptime_ms, CamSourceMetrics};
use crate::video_decoder::{self, DecodeD3dResult, MfVideoDecoder, VideoCodec};
use crate::{
    read_c_string, resolve_target_ip, skip_http_headers, wait_cam_stop, CamShared,
    DEFAULT_WEB_PORT, GS_BGRA_UNORM, GS_DEVICE_DIRECT3D_11, GS_DYNAMIC, LOG_INFO, LOG_WARNING,
    OBS_API, OBS_EFFECT_OPAQUE,
};
use pulselink_proto::{
    tune_video_udp_socket,
    win_rt::{set_thread_above_normal, QosFlowGuard, QosTraffic, WlanStreamingGuard},
    CamFrameHeader, ReceiverFeedbackPacket, UdpVideoFecAssembler, VideoCtrlPacket,
    CAM_FLAG_KEYFRAME, CAM_HEADER_SIZE, PLI_REASON_DECODER_ERROR, PLI_REASON_NONE,
    PLI_REASON_QUEUE_OVERFLOW, PLI_REASON_SHARD_LOSS, PLI_REASON_STALE_TIMEOUT,
    VCTRL_FLAG_INTERLEAVED, VCTRL_FLAG_MTU_1392, VCTRL_FLAG_WIFI, VIDEO_SHARD_HEADER_SIZE,
    VIDEO_SHARD_MAX_PAYLOAD_LAN, VKIND_BYE, VKIND_HELLO, VKIND_PING, VKIND_PLI,
    VSTAT_FLAG_HW_DECODE, VSTAT_FLAG_PING_ECHO, VSTAT_FLAG_WIFI,
};
use std::collections::VecDeque;
use std::ffi::{c_char, c_void};
use std::io::{Cursor, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

struct DecodedInputPacket {
    flags: u8,
    width: u16,
    height: u16,
    fps: u16,
    enqueued_at: Instant,
    payload: Vec<u8>,
}

struct DecodeQueue {
    items: VecDeque<DecodedInputPacket>,
    free_bufs: Vec<Vec<u8>>,
    clear_signal: bool,
    closed: bool,
}

const GPU_FIFO_CAP: usize = 6;
const JITTER_WINDOW: usize = 60;
const MIN_SMOOTH_DELAY_NS: u64 = 2_000_000;
const MAX_SMOOTH_DELAY_NS: u64 = 20_000_000;
const SLEW_UP_NS: u64 = 500_000;
const SLEW_DOWN_NS: u64 = 200_000;

#[derive(Debug, Clone, Copy)]
struct GpuSlotFrame {
    slot: usize,
    shared_handle: u32,
    generation: u64,
    width: u32,
    height: u32,
    mirrored: bool,
    arrival_ns: u64,
}

/// Adaptive p95 inter-arrival jitter GPU FIFO ported from `moonlight-obs-main/src/obs/moonlight-source.cpp`.
/// Eliminates Wi-Fi bunching/micro-judder while reserving every queued & latched D3D11 slot.
struct GpuJitterFifo {
    fifo: VecDeque<GpuSlotFrame>,
    latched: Option<GpuSlotFrame>,
    jitter_ns: [u64; JITTER_WINDOW],
    jitter_count: usize,
    jitter_idx: usize,
    last_arrival_ns: Option<u64>,
    last_delta_ns: Option<u64>,
    current_delay_ns: u64,
}

impl GpuJitterFifo {
    fn new() -> Self {
        Self {
            fifo: VecDeque::with_capacity(GPU_FIFO_CAP),
            latched: None,
            jitter_ns: [0; JITTER_WINDOW],
            jitter_count: 0,
            jitter_idx: 0,
            last_arrival_ns: None,
            last_delta_ns: None,
            current_delay_ns: MIN_SMOOTH_DELAY_NS,
        }
    }

    fn clear(&mut self) {
        self.fifo.clear();
        self.latched = None;
        self.last_arrival_ns = None;
        self.last_delta_ns = None;
    }

    fn reserved_mask(&self) -> u32 {
        let mut mask = 0u32;
        if let Some(l) = self.latched {
            if l.slot < SHARED_SLOT_COUNT {
                mask |= 1u32 << l.slot;
            }
        }
        for f in &self.fifo {
            if f.slot < SHARED_SLOT_COUNT {
                mask |= 1u32 << f.slot;
            }
        }
        mask
    }

    fn push(&mut self, frame: GpuSlotFrame) -> u32 {
        if let Some(prev) = self.last_arrival_ns {
            let delta = frame.arrival_ns.saturating_sub(prev);
            // Measure inter-arrival JITTER deviation, not raw frame period (which falsely added 16-20 ms on clean LAN!).
            if delta > 0 && delta <= 50_000_000 {
                if let Some(prev_d) = self.last_delta_ns {
                    let jitter = delta.abs_diff(prev_d);
                    self.jitter_ns[self.jitter_idx] = jitter;
                    self.jitter_idx = (self.jitter_idx + 1) % JITTER_WINDOW;
                    if self.jitter_count < JITTER_WINDOW {
                        self.jitter_count += 1;
                    }
                }
                self.last_delta_ns = Some(delta);
            }
        }
        self.last_arrival_ns = Some(frame.arrival_ns);
        if self.fifo.len() >= GPU_FIFO_CAP {
            self.fifo.pop_front();
        }
        self.fifo.push_back(frame);
        self.reserved_mask()
    }

    fn tick(&mut self, tick_ns: u64) -> (Option<GpuSlotFrame>, u32) {
        let mut target_delay = MIN_SMOOTH_DELAY_NS;
        if self.jitter_count > 0 {
            let mut tmp = [0u64; JITTER_WINDOW];
            tmp[..self.jitter_count].copy_from_slice(&self.jitter_ns[..self.jitter_count]);
            let p95_idx = ((self.jitter_count * 95) / 100).min(self.jitter_count - 1);
            let slice = &mut tmp[..self.jitter_count];
            slice.select_nth_unstable(p95_idx);
            target_delay = slice[p95_idx].clamp(MIN_SMOOTH_DELAY_NS, MAX_SMOOTH_DELAY_NS);
        }
        if target_delay > self.current_delay_ns {
            self.current_delay_ns += (target_delay - self.current_delay_ns).min(SLEW_UP_NS);
        } else if target_delay < self.current_delay_ns {
            self.current_delay_ns -= (self.current_delay_ns - target_delay).min(SLEW_DOWN_NS);
        }
        let cutoff = tick_ns.saturating_sub(self.current_delay_ns);
        let mut best: Option<usize> = None;
        for (i, entry) in self.fifo.iter().enumerate() {
            if entry.arrival_ns <= cutoff {
                best = Some(i);
            }
        }
        if let Some(idx) = best {
            for i in 0..=idx {
                if let Some(f) = self.fifo.pop_front() {
                    if i == idx {
                        self.latched = Some(f);
                    }
                }
            }
        } else if self.latched.is_none() && !self.fifo.is_empty() {
            while let Some(f) = self.fifo.pop_front() {
                self.latched = Some(f);
            }
        } else if self.fifo.len() >= GPU_FIFO_CAP {
            if let Some(f) = self.fifo.pop_front() {
                self.latched = Some(f);
            }
        }
        (self.latched, self.reserved_mask())
    }
}

enum RenderPayload {
    None,
    Gpu,
    CpuBgra {
        width: u32,
        height: u32,
        mirrored: bool,
        pixels: Vec<u8>,
        seq: u64,
    },
}

struct RenderMailbox {
    latest: RenderPayload,
    gpu_fifo: GpuJitterFifo,
    origin: Instant,
    cpu_seq: u64,
}

fn record_shared_open_failure(failures: &mut u32, force_cpu: &AtomicBool) -> bool {
    *failures = failures.saturating_add(1);
    if *failures >= 3 {
        force_cpu.store(true, Ordering::Release);
        true
    } else {
        false
    }
}

fn upload_cpu_frame_if_needed(uploaded: &mut Option<u64>, seq: u64, upload: impl FnOnce()) {
    if *uploaded != Some(seq) {
        upload();
        *uploaded = Some(seq);
    }
}

pub struct ScreenZcSource {
    shared: Arc<CamShared>,
    reserved_mask: Arc<AtomicU32>,
    mailbox: Arc<Mutex<RenderMailbox>>,
    frame_w: AtomicU32,
    frame_h: AtomicU32,
    rx_worker: Option<JoinHandle<()>>,
    dec_worker: Option<JoinHandle<()>>,
    // Graphics-thread-only cached OBS textures:
    obs_shared_tex: [*mut c_void; SHARED_SLOT_COUNT],
    obs_shared_gen: [u64; SHARED_SLOT_COUNT],
    obs_shared_handle: [u32; SHARED_SLOT_COUNT],
    obs_dyn_tex: *mut c_void,
    obs_dyn_dims: (u32, u32),
    obs_dyn_seq: u64,
    uploaded_cpu_seq: Option<u64>,
    active_slot: Option<usize>,
    active_gpu_gen: u64,
    active_gpu_handle: u32,
    active_mirrored: bool,
    active_is_cpu: bool,
    cpu_upload_buf: Vec<u8>,
    open_shared_fails: u32,
    force_cpu_upload: Arc<AtomicBool>,
    // Pre-resolved OBS graphics C-string literals stored inline as byte slices.
    _keep_alive: bool,
}

fn push_decode_packet(
    q_pair: &(Mutex<DecodeQueue>, Condvar),
    pkt: DecodedInputPacket,
    is_kf: bool,
) -> bool {
    let mut overflow = false;
    if let Ok(mut q) = q_pair.0.lock() {
        // On a normal GOP keyframe, drop stale queued pre-KF frames without forcing decoder flush!
        if is_kf && q.items.len() >= 2 {
            while let Some(old) = q.items.pop_front() {
                if q.free_bufs.len() < 8 {
                    let mut b = old.payload;
                    b.clear();
                    q.free_bufs.push(b);
                }
            }
        }
        if q.items.len() >= 6 {
            // Bounded 6-slot queue prevents decode backlog while tolerating Wi-Fi bursts without IDR freezes!
            while let Some(old) = q.items.pop_front() {
                if q.free_bufs.len() < 8 {
                    let mut b = old.payload;
                    b.clear();
                    q.free_bufs.push(b);
                }
            }
            q.clear_signal = true;
            overflow = true;
        }
        q.items.push_back(pkt);
        q_pair.1.notify_one();
    }
    overflow
}

fn clear_decode_queue(q_pair: &(Mutex<DecodeQueue>, Condvar)) {
    if let Ok(mut q) = q_pair.0.lock() {
        while let Some(old) = q.items.pop_front() {
            if q.free_bufs.len() < 8 {
                let mut b = old.payload;
                b.clear();
                q.free_bufs.push(b);
            }
        }
        q.clear_signal = true;
        q_pair.1.notify_one();
    }
}

fn pop_free_buf(q_pair: &(Mutex<DecodeQueue>, Condvar)) -> Vec<u8> {
    q_pair
        .0
        .lock()
        .ok()
        .and_then(|mut q| q.free_bufs.pop())
        .unwrap_or_else(|| Vec::with_capacity(64 * 1024))
}

fn recycle_buf(q_pair: &(Mutex<DecodeQueue>, Condvar), mut b: Vec<u8>) {
    if let Ok(mut q) = q_pair.0.lock() {
        if q.free_bufs.len() < 8 {
            b.clear();
            q.free_bufs.push(b);
        }
    }
}

struct AdapterSend(Option<windows::Win32::Graphics::Dxgi::IDXGIAdapter1>);
unsafe impl Send for AdapterSend {}

#[inline]
fn next_pli_backoff_ms(
    current_ms: u64,
    base_ms: u64,
    max_ms: u64,
    sent_pli: bool,
    clean_keyframe: bool,
) -> u64 {
    if sent_pli {
        current_ms.saturating_mul(2).min(max_ms)
    } else if clean_keyframe {
        base_ms
    } else {
        current_ms
    }
}

fn run_rx_thread(
    shared: Arc<CamShared>,
    q_pair: Arc<(Mutex<DecodeQueue>, Condvar)>,
    mailbox: Arc<Mutex<RenderMailbox>>,
    pli_req: Arc<AtomicBool>,
    frame_w: Arc<AtomicU32>,
    frame_h: Arc<AtomicU32>,
    obs_adapter_wrap: AdapterSend,
) {
    let _ = (frame_w, frame_h);
    let obs_adapter = obs_adapter_wrap.0;
    let Some(api) = OBS_API.get() else { return };
    set_thread_above_normal();
    let mut hdr_buf = [0u8; CAM_HEADER_SIZE];
    let mut udp_pkt_buf = [0u8; VIDEO_SHARD_HEADER_SIZE + VIDEO_SHARD_MAX_PAYLOAD_LAN + 16];
    let mut tcp_probe_buf = [0u8; 64];
    let mut force_tcp_until: Option<Instant> = None;

    let clear_mailbox = |mailbox: &Mutex<RenderMailbox>| {
        if let Ok(mut mb) = mailbox.lock() {
            mb.latest = RenderPayload::None;
            mb.gpu_fifo.clear();
        }
    };

    while !shared.stop.load(Ordering::Relaxed) {
        shared.reconnect_needed.store(false, Ordering::Relaxed);
        if !shared.visible.load(Ordering::Relaxed) {
            clear_decode_queue(&q_pair);
            clear_mailbox(&mailbox);
            if let Ok(g) = shared.wake_lock.lock() {
                if !shared.stop.load(Ordering::Relaxed) && !shared.visible.load(Ordering::Relaxed) {
                    let _ = shared.wake_cv.wait_timeout(g, Duration::from_secs(3600));
                }
            }
            continue;
        }

        let manual_ip = shared.sender_ip.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let target_ip = resolve_target_ip(&manual_ip);
        if target_ip.is_empty() {
            clear_mailbox(&mailbox);
            wait_cam_stop(250, &shared);
            continue;
        }
        let cfg_port = shared.web_port.load(Ordering::Relaxed);
        let manual_trim = manual_ip.trim();
        let port = if cfg_port == DEFAULT_WEB_PORT && (manual_trim.is_empty() || manual_trim.eq_ignore_ascii_case("auto")) {
            crate::DISCOVERED_WEB_PORT.load(Ordering::Relaxed)
        } else {
            cfg_port
        };

        let sock_addr: SocketAddr = match target_ip.parse::<std::net::IpAddr>() {
            Ok(ip) => SocketAddr::new(ip, port),
            Err(_) => {
                let Ok(mut addrs) = format!("{target_ip}:{port}").to_socket_addrs() else {
                    wait_cam_stop(500, &shared);
                    continue;
                };
                let Some(a) = addrs.next() else {
                    wait_cam_stop(500, &shared);
                    continue;
                };
                a
            }
        };

        let mut stream = match TcpStream::connect_timeout(&sock_addr, Duration::from_millis(600)) {
            Ok(s) => s,
            Err(e) => {
                if let Ok(mut slot) = shared.metrics.last_error.lock() {
                    *slot = format!("TCP {sock_addr} connect failed: {e}");
                }
                clear_mailbox(&mailbox);
                wait_cam_stop(350, &shared);
                continue;
            }
        };
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_millis(120)));

        let sid = shared.source_id.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let norm = pulselink_proto::normalize_source_id(&sid);
        let path = format!("/stream/screen?source={norm}");
        let use_udp = force_tcp_until.is_none_or(|t| Instant::now() >= t);
        let obs_wifi = is_obs_on_wifi();
        let udp_sock = if use_udp {
            UdpSocket::bind("0.0.0.0:0").ok().and_then(|s| {
                let _ = s.set_read_timeout(Some(Duration::from_millis(8)));
                // Smaller 512 KB RCVBUF on Wi-Fi prevents bufferbloat backlog while fitting 300+ shards.
                tune_video_udp_socket(&s, 256 * 1024, if obs_wifi { 512 * 1024 } else { 1024 * 1024 });
                let p = s.local_addr().ok()?.port();
                Some((s, p))
            })
        } else {
            None
        };
        let udp_hdr_line = udp_sock
            .as_ref()
            .map(|(_, p)| format!("X-PulseLune-UDP-Video: {p}\r\n"))
            .unwrap_or_default();
        let caps = pulselink_proto::video_capabilities_flags(true);
        let (hevc_ok, hevc_reason) = video_decoder::hevc_decode_probe_on_adapter(obs_adapter.as_ref());
        if let Ok(mut r) = shared.metrics.hevc_probe_reason.lock() {
            *r = hevc_reason.clone();
        }
        if !hevc_ok {
            let reason_c = std::ffi::CString::new(hevc_reason.as_str()).unwrap_or_default();
            unsafe {
                (api.blog)(
                    LOG_INFO,
                    b"[PulseLune] HEVC HW decode disabled (%s); negotiating H.264\0".as_ptr() as *const c_char,
                    reason_c.as_ptr(),
                );
            }
        }
        let req = format!(
            "GET {path} HTTP/1.1\r\nHost: {target_ip}:{port}\r\nX-PulseLune-Caps: {caps}\r\nX-PulseLune-H264: 1\r\nX-PulseLune-HEVC: {}\r\n{udp_hdr_line}Connection: close\r\n\r\n",
            if hevc_ok { "1" } else { "0" }
        );
        if stream.write_all(req.as_bytes()).is_err() {
            wait_cam_stop(250, &shared);
            continue;
        }
        let ctrl_port_opt = match skip_http_headers(&mut stream, &shared) {
            Ok(opt) => opt,
            Err(e) => {
                if let Ok(mut slot) = shared.metrics.last_error.lock() {
                    *slot = format!("Video HTTP rejected ({sock_addr}): {e}");
                }
                wait_cam_stop(600, &shared);
                continue;
            }
        };
        let mut _qos_guard: Option<QosFlowGuard> = None;
        let mut _wlan_guard: Option<WlanStreamingGuard> = None;
        let udp_active: Option<(UdpSocket, SocketAddr)> = match (udp_sock, ctrl_port_opt) {
            (Some((sock, _)), Some(ctrl_port)) => {
                let ctrl_addr = SocketAddr::new(sock_addr.ip(), ctrl_port);
                _qos_guard = Some(QosFlowGuard::attach_udp(&sock, Some(ctrl_addr), QosTraffic::AudioVideo));
                if obs_wifi {
                    _wlan_guard = Some(WlanStreamingGuard::acquire());
                }
                let mut hflags = VCTRL_FLAG_INTERLEAVED;
                if obs_wifi {
                    hflags |= VCTRL_FLAG_WIFI;
                } else {
                    hflags |= VCTRL_FLAG_MTU_1392;
                }
                let hello = VideoCtrlPacket {
                    kind: VKIND_HELLO,
                    flags: hflags,
                    last_frame_id: 0,
                    ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32,
                };
                let _ = sock.send_to(&hello.encode(), ctrl_addr);
                let _ = stream.set_nonblocking(true);
                Some((sock, ctrl_addr))
            }
            _ => None,
        };
        if let Ok(mut slot) = shared.metrics.last_error.lock() {
            slot.clear();
        }
        telemetry::record_timeline_event(
            "obs",
            "video",
            &format!("zero-copy rx connected port {port} udp={}", udp_active.is_some()),
        );
        unsafe {
            (api.blog)(
                LOG_INFO,
                b"[PulseLune] Screen RX (custom_draw zero-copy) connected port %u (%s)\0".as_ptr() as *const c_char,
                port as u32,
                if udp_active.is_some() {
                    b"UDP+FEC+Interleaved+PLI\0".as_ptr() as *const c_char
                } else {
                    b"TCP\0".as_ptr() as *const c_char
                },
            );
        }
        shared.metrics.connected.store(true, Ordering::Relaxed);
        shared.metrics.is_screen.store(true, Ordering::Relaxed);
        shared.metrics.transport_id.store(if udp_active.is_some() { 1 } else { 0 }, Ordering::Relaxed);

        let mut udp_asm = UdpVideoFecAssembler::new();
        let mut last_pli_sent = Instant::now() - Duration::from_secs(1);
        let mut last_tcp_probe = Instant::now();
        let mut last_udp_rx = Instant::now();
        let mut last_stats_sent = Instant::now();
        let mut stats_seq: u32 = 0;
        let mut stats_win_bytes: u64 = 0;
        let mut stats_win_frames: u32 = 0;
        let mut last_rx_inst: Option<Instant> = None;
        let mut last_frame_gap_us: Option<f64> = None;
        let mut jitter_us_est: f64 = 0.0;
        let mut pending_pli_reason: u8 = PLI_REASON_NONE;
        let mut rx_fps_win = Instant::now();
        let mut rx_fps_frames = 0u32;
        let udp_start = Instant::now();
        let mut got_any_udp = false;
        let mut disconnect_reason = String::from("loop-exit");
        let stale_limit = Duration::from_millis(if obs_wifi { 320 } else { 140 });
        let pli_base_ms = if obs_wifi { 350u64 } else { 220u64 };
        let pli_max_ms = if obs_wifi { 1200u64 } else { 880u64 };
        let mut pli_backoff_ms = pli_base_ms;

        let send_pli = |usock: &UdpSocket, ctrl_addr: SocketAddr, last: &mut Instant, backoff_ms: &mut u64, fid: u32, reason: u8| {
            if last.elapsed() >= Duration::from_millis(*backoff_ms) {
                let pli = VideoCtrlPacket {
                    kind: VKIND_PLI,
                    flags: reason as u16,
                    last_frame_id: fid,
                    ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32,
                };
                let _ = usock.send_to(&pli.encode(), ctrl_addr);
                *last = Instant::now();
                *backoff_ms = next_pli_backoff_ms(*backoff_ms, pli_base_ms, pli_max_ms, true, false);
                shared.metrics.pli_sent.fetch_add(1, Ordering::Relaxed);
                shared.metrics.last_pli_reason.store(reason as u32, Ordering::Relaxed);
            }
        };

        let send_stats = |usock: &UdpSocket,
                          ctrl_addr: SocketAddr,
                          asm: &mut UdpVideoFecAssembler,
                          seq: &mut u32,
                          win_dt_s: f64,
                          win_bytes: u64,
                          win_frames: u32,
                          jit_us: u32,
                          pli_reason: u8,
                          echo_ts_us: Option<u32>| {
            let ws = asm.take_window_stats();
            let denom = ws.shards_rx.saturating_add(ws.shards_lost);
            let loss_ppm = if denom > 0 {
                ((ws.shards_lost as u64 * 1_000_000) / denom as u64).min(1_000_000) as u32
            } else {
                0
            };
            let rx_kbps = if win_dt_s > 0.05 {
                ((win_bytes as f64 * 8.0) / 1000.0 / win_dt_s).round() as u32
            } else {
                shared.metrics.bitrate_kbps.load(Ordering::Relaxed)
            };
            let rx_fps_x10 = if win_dt_s > 0.05 {
                ((win_frames as f64 / win_dt_s) * 10.0).round().min(u16::MAX as f64) as u16
            } else {
                shared.metrics.rx_fps_x10.load(Ordering::Relaxed).min(u16::MAX as u32) as u16
            };
            let dec_fps_x10 = shared.metrics.fps_x10.load(Ordering::Relaxed).min(u16::MAX as u32) as u16;
            let qdelay_us = shared.metrics.decode_queue_delay_us.load(Ordering::Relaxed);
            let rtt_us = shared.metrics.rtt_us.load(Ordering::Relaxed);
            let eff_reason = if pli_reason != PLI_REASON_NONE { pli_reason } else { ws.pli_reason };
            let mut flags = 0u16;
            if obs_wifi { flags |= VSTAT_FLAG_WIFI; }
            if shared.metrics.is_hw_decoder.load(Ordering::Relaxed) { flags |= VSTAT_FLAG_HW_DECODE; }
            if echo_ts_us.is_some() { flags |= VSTAT_FLAG_PING_ECHO; }
            *seq = seq.wrapping_add(1);
            let pkt = ReceiverFeedbackPacket {
                pli_reason: eff_reason,
                flags,
                rx_kbps,
                rx_fps_x10,
                decode_fps_x10: dec_fps_x10,
                loss_ppm,
                burst_loss: ws.max_burst_loss,
                ooo_packets: ws.shards_ooo,
                jitter_us: jit_us,
                rtt_us,
                fec_recovered: ws.fec_recovered,
                fec_unrecoverable: ws.unrecoverable,
                incomplete_frames: ws.incomplete_frames,
                decode_queue_delay_us: qdelay_us,
                echo_ts_us: echo_ts_us.unwrap_or(0),
                seq: *seq,
                session_id: 0,
            };
            let _ = usock.send_to(&pkt.encode(), ctrl_addr);
            shared.metrics.loss_ppm.store(loss_ppm, Ordering::Relaxed);
            shared.metrics.burst_loss.store(ws.max_burst_loss, Ordering::Relaxed);
            shared.metrics.ooo_packets.store(asm.shards_ooo, Ordering::Relaxed);
            shared.metrics.jitter_us.store(jit_us, Ordering::Relaxed);
            shared.metrics.fec_unrecoverable.store(asm.frames_unrecoverable, Ordering::Relaxed);
            shared.metrics.incomplete_frames.store(ws.incomplete_frames, Ordering::Relaxed);
        };

        while !shared.stop.load(Ordering::Relaxed)
            && shared.visible.load(Ordering::Relaxed)
            && !shared.reconnect_needed.load(Ordering::Relaxed)
        {
            if let Some((ref usock, ctrl_addr)) = udp_active {
                if pli_req.swap(false, Ordering::AcqRel) {
                    pending_pli_reason = PLI_REASON_DECODER_ERROR;
                    send_pli(usock, ctrl_addr, &mut last_pli_sent, &mut pli_backoff_ms, 0, PLI_REASON_DECODER_ERROR);
                }
                if last_tcp_probe.elapsed() >= Duration::from_millis(250) {
                    last_tcp_probe = Instant::now();
                    match stream.read(&mut tcp_probe_buf) {
                        Ok(0) => {
                            disconnect_reason = "tcp-eof".to_string();
                            break;
                        }
                        Ok(n) if n >= 20 => {
                            for win in tcp_probe_buf[..n].windows(20) {
                                if let Some(h) = CamFrameHeader::decode(win) {
                                    if h.is_privacy_muted() {
                                        clear_decode_queue(&q_pair);
                                        clear_mailbox(&mailbox);
                                        break;
                                    }
                                }
                            }
                        }
                        Err(e)
                            if e.kind() != std::io::ErrorKind::WouldBlock
                                && e.kind() != std::io::ErrorKind::TimedOut =>
                        {
                            disconnect_reason = format!("tcp-err ({}, os={:?})", e.kind(), e.raw_os_error());
                            break;
                        }
                        _ => {}
                    }
                }
                if udp_asm.expire_stale(stale_limit) > 0 {
                    shared.metrics.dropped_frames.store(udp_asm.frames_dropped, Ordering::Relaxed);
                    // Request IDR without flushing queued frames; avoids dead-freeze when PLI is in backoff.
                    pending_pli_reason = PLI_REASON_STALE_TIMEOUT;
                    send_pli(usock, ctrl_addr, &mut last_pli_sent, &mut pli_backoff_ms, 0, PLI_REASON_STALE_TIMEOUT);
                }
                let mut tmp = pop_free_buf(&q_pair);
                let mut err_break: Option<String> = None;
                for _ in 0..1024 {
                    match usock.recv_from(&mut udp_pkt_buf) {
                        Ok((n, src)) if src.ip() == sock_addr.ip() && n >= pulselink_proto::VIDEO_CTRL_SIZE && udp_pkt_buf[0..4] == pulselink_proto::MAGIC_VIDEO_CTRL => {
                            if let Some(ctrl) = VideoCtrlPacket::decode(&udp_pkt_buf[..n]) {
                                if ctrl.kind == VKIND_PING {
                                    // Reply with lightweight VKIND_PONG without calling take_window_stats(),
                                    // preserving exact 250 ms PLKS loss/bitrate accounting!
                                    let pong = VideoCtrlPacket {
                                        kind: pulselink_proto::VKIND_PONG,
                                        flags: 0,
                                        last_frame_id: 0,
                                        ts_us: ctrl.ts_us,
                                    };
                                    let _ = usock.send_to(&pong.encode(), ctrl_addr);
                                }
                            }
                        }
                        Ok((n, src)) if src.ip() == sock_addr.ip() && n >= VIDEO_SHARD_HEADER_SIZE => {
                            got_any_udp = true;
                            let now_pkt = Instant::now();
                            last_udp_rx = now_pkt;
                            stats_win_bytes = stats_win_bytes.saturating_add(n as u64);
                            if let Some(done) = udp_asm.push_shard(&udp_pkt_buf[..n], &mut tmp) {
                                if (done.cam_flags & pulselink_proto::CAM_FLAG_PRIVACY_MUTED) != 0 {
                                    let _ = udp_asm.take_pli();
                                    clear_decode_queue(&q_pair);
                                    clear_mailbox(&mailbox);
                                } else if !tmp.is_empty() {
                                    let is_kf = (done.cam_flags & CAM_FLAG_KEYFRAME) != 0;
                                    if is_kf {
                                        // Suppress bogus PLI when completing keyframe evicted an incomplete older frame!
                                        let _ = udp_asm.take_pli();
                                    }
                                    if let Some(prev) = last_rx_inst {
                                        let gap = now_pkt.duration_since(prev).as_micros() as f64;
                                        // Ignore VFR/static-desktop pauses > 2x nominal frame interval so they aren't misreported as jitter.
                                        let nom_us = 1_000_000.0 / (done.fps.max(1) as f64);
                                        if gap <= nom_us * 2.5 {
                                            if let Some(pg) = last_frame_gap_us {
                                                let d = (gap - pg).abs().min(50_000.0);
                                                jitter_us_est += (d - jitter_us_est) / 16.0;
                                            }
                                            last_frame_gap_us = Some(gap);
                                        }
                                    }
                                    last_rx_inst = Some(now_pkt);
                                    let next_tmp = pop_free_buf(&q_pair);
                                    let payload = std::mem::replace(&mut tmp, next_tmp);
                                    rx_fps_frames += 1;
                                    stats_win_frames += 1;
                                    let overflow = push_decode_packet(
                                        &q_pair,
                                        DecodedInputPacket {
                                            flags: done.cam_flags,
                                            width: done.width,
                                            height: done.height,
                                            fps: done.fps,
                                            enqueued_at: now_pkt,
                                            payload,
                                        },
                                        is_kf,
                                    );
                                    if overflow {
                                        pending_pli_reason = PLI_REASON_QUEUE_OVERFLOW;
                                        send_pli(usock, ctrl_addr, &mut last_pli_sent, &mut pli_backoff_ms, done.frame_id, PLI_REASON_QUEUE_OVERFLOW);
                                    } else if is_kf {
                                        pli_backoff_ms = next_pli_backoff_ms(pli_backoff_ms, pli_base_ms, pli_max_ms, false, true);
                                    }
                                    let dt_rx = rx_fps_win.elapsed().as_secs_f32();
                                    if dt_rx >= 1.0 {
                                        let rx_x10 = ((rx_fps_frames as f32 / dt_rx) * 10.0).round() as u32;
                                        shared.metrics.rx_fps_x10.store(rx_x10, Ordering::Relaxed);
                                        rx_fps_frames = 0;
                                        rx_fps_win = Instant::now();
                                    }
                                }
                            }
                            if udp_asm.take_pli() {
                                // Keep decoding until the requested IDR arrives (`push_decode_packet` clears on `is_kf`);
                                // decoder errors still flush + await_keyframe explicitly.
                                let r = if udp_asm.last_pli_reason != PLI_REASON_NONE { udp_asm.last_pli_reason } else { PLI_REASON_SHARD_LOSS };
                                pending_pli_reason = r;
                                send_pli(usock, ctrl_addr, &mut last_pli_sent, &mut pli_backoff_ms, 0, r);
                            }
                            shared.metrics.udp_fec_recovered.store(udp_asm.shards_recovered, Ordering::Relaxed);
                            shared.metrics.dropped_frames.store(udp_asm.frames_dropped, Ordering::Relaxed);
                        }
                        Ok(_) => continue,
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                || e.kind() == std::io::ErrorKind::TimedOut =>
                        {
                            break;
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                        Err(e) => {
                            err_break = Some(format!("udp-err ({}, os={:?})", e.kind(), e.raw_os_error()));
                            break;
                        }
                    }
                }
                recycle_buf(&q_pair, tmp);
                if last_stats_sent.elapsed() >= Duration::from_millis(250) {
                    let dt = last_stats_sent.elapsed().as_secs_f64();
                    send_stats(
                        usock,
                        ctrl_addr,
                        &mut udp_asm,
                        &mut stats_seq,
                        dt,
                        stats_win_bytes,
                        stats_win_frames,
                        jitter_us_est as u32,
                        pending_pli_reason,
                        None,
                    );
                    last_stats_sent = Instant::now();
                    stats_win_bytes = 0;
                    stats_win_frames = 0;
                    pending_pli_reason = PLI_REASON_NONE;
                }
                if let Some(r) = err_break {
                    disconnect_reason = r;
                    break;
                }
                if !got_any_udp && udp_start.elapsed() >= Duration::from_millis(1800) {
                    force_tcp_until = Some(Instant::now() + Duration::from_secs(30));
                    disconnect_reason = "udp-timeout-tcp-fallback".to_string();
                    break;
                }
                if got_any_udp && last_udp_rx.elapsed() >= Duration::from_millis(3500) {
                    force_tcp_until = Some(Instant::now() + Duration::from_secs(15));
                    disconnect_reason = "udp-stall-tcp-fallback".to_string();
                    break;
                }
            } else {
                // TCP fallback path
                if !crate::read_exact_or_stop(&mut stream, &mut hdr_buf, &shared) {
                    disconnect_reason = "tcp-read-stop".to_string();
                    break;
                }
                let Some(h) = CamFrameHeader::decode(&hdr_buf) else {
                    disconnect_reason = "bad-hdr".to_string();
                    break;
                };
                let len = h.payload_len as usize;
                if len > 32 * 1024 * 1024 {
                    disconnect_reason = format!("oversized-frame-{len}");
                    break;
                }
                if h.is_privacy_muted() {
                    clear_decode_queue(&q_pair);
                    clear_mailbox(&mailbox);
                    continue;
                }
                if len == 0 {
                    continue;
                }
                let mut payload = pop_free_buf(&q_pair);
                payload.resize(len, 0);
                if !crate::read_exact_or_stop(&mut stream, &mut payload, &shared) {
                    recycle_buf(&q_pair, payload);
                    disconnect_reason = "tcp-body-read-stop".to_string();
                    break;
                }
                let is_kf = (h.flags & CAM_FLAG_KEYFRAME) != 0;
                let _ = push_decode_packet(
                    &q_pair,
                    DecodedInputPacket {
                        flags: h.flags,
                        width: h.width,
                        height: h.height,
                        fps: h.fps,
                        enqueued_at: Instant::now(),
                        payload,
                    },
                    is_kf,
                );
            }
        }

        drop(_wlan_guard);
        drop(_qos_guard);
        if let Some((usock, ctrl_addr)) = udp_active {
            let bye = VideoCtrlPacket {
                kind: VKIND_BYE,
                flags: 0,
                last_frame_id: 0,
                ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32,
            };
            let _ = usock.send_to(&bye.encode(), ctrl_addr);
        }
        unsafe {
            let reason_c = std::ffi::CString::new(disconnect_reason.as_str()).unwrap_or_default();
            (api.blog)(
                LOG_INFO,
                b"[PulseLune] Screen RX disconnected (%s, got_udp=%u)\0".as_ptr() as *const c_char,
                reason_c.as_ptr(),
                got_any_udp as u32,
            );
        }
        if disconnect_reason != "loop-exit" {
            if let Ok(mut slot) = shared.metrics.last_error.lock() {
                *slot = disconnect_reason;
            }
        }
        drop(stream);
        clear_decode_queue(&q_pair);
        clear_mailbox(&mailbox);
        shared.metrics.connected.store(false, Ordering::Relaxed);
        shared.metrics.fps_x10.store(0, Ordering::Relaxed);
        shared.metrics.rx_fps_x10.store(0, Ordering::Relaxed);
        shared.metrics.bitrate_kbps.store(0, Ordering::Relaxed);
        shared.metrics.width.store(0, Ordering::Relaxed);
        shared.metrics.height.store(0, Ordering::Relaxed);
        shared.metrics.decode_us.store(0, Ordering::Relaxed);
        if !shared.stop.load(Ordering::Relaxed) && shared.visible.load(Ordering::Relaxed) {
            wait_cam_stop(150, &shared);
        }
    }
    if let Ok(mut q) = q_pair.0.lock() {
        q.closed = true;
        q_pair.1.notify_all();
    }
}

fn nv12_to_bgra(y: &[u8], uv: &[u8], w: usize, h: usize, out: &mut Vec<u8>) {
    let needed = w.saturating_mul(h).saturating_mul(4);
    out.resize(needed, 255);
    let y_need = w * h;
    let uv_need = w * (h / 2);
    if y.len() < y_need || uv.len() < uv_need {
        return;
    }
    for row in 0..h {
        let yr = row * w;
        let uvr = (row / 2) * w;
        let dr = row * w * 4;
        for col in 0..w {
            let cy = (y[yr + col] as i32 - 16).max(0);
            let u = uv[uvr + (col & !1)] as i32 - 128;
            let v = uv[uvr + (col & !1) + 1] as i32 - 128;
            let r = ((298 * cy + 459 * v + 128) >> 8).clamp(0, 255) as u8;
            let g = ((298 * cy - 55 * u - 136 * v + 128) >> 8).clamp(0, 255) as u8;
            let b = ((298 * cy + 541 * u + 128) >> 8).clamp(0, 255) as u8;
            let o = dr + col * 4;
            out[o] = b;
            out[o + 1] = g;
            out[o + 2] = r;
            out[o + 3] = 255;
        }
    }
}

fn redundant_blt_window(stream_fps: u16, obs_ns: u64) -> Duration {
    if (stream_fps as u64).saturating_mul(obs_ns) > 1_250_000_000 {
        Duration::from_nanos(obs_ns.saturating_mul(2) / 5)
    } else {
        Duration::ZERO
    }
}

#[test]
fn blt_window_tracks_real_obs_rate() {
    assert_eq!(redundant_blt_window(120, 8_333_333), Duration::ZERO);
    assert_eq!(redundant_blt_window(60, 16_666_667), Duration::ZERO);
    assert_eq!(redundant_blt_window(120, 16_666_667), Duration::from_nanos(6_666_666));
    assert_eq!(redundant_blt_window(60, 33_333_333), Duration::from_nanos(13_333_333));
    assert_eq!(redundant_blt_window(120, 0), Duration::ZERO);
}

fn run_decode_thread(
    shared: Arc<CamShared>,
    q_pair: Arc<(Mutex<DecodeQueue>, Condvar)>,
    mailbox: Arc<Mutex<RenderMailbox>>,
    reserved_mask: Arc<AtomicU32>,
    pli_req: Arc<AtomicBool>,
    obs_adapter_wrap: AdapterSend,
    force_cpu_upload: Arc<AtomicBool>,
) {
    set_thread_above_normal();
    let obs_adapter = obs_adapter_wrap.0;
    let mut zc_retry_at: Option<Instant> = None;

    let mut mf_dec: Option<MfVideoDecoder> = None;
    let mut zc: Option<D3D11ZeroCopy> = None;
    let mut zc_gen: u64 = 1;
    let mut dec_retry_at: Option<Instant> = None;
    let mut await_keyframe = false;
    let mut blt_origin = Instant::now();
    let _ = &mut blt_origin;
    let mut last_blt_inst: Option<Instant> = None;
    let mut last_blt_dims: (u32, u32) = (0, 0);
    let mut nv12_y = Vec::<u8>::new();
    let mut nv12_uv = Vec::<u8>::new();
    let mut rgba_scratch = Vec::<u8>::new();
    let mut fps_win_start = Instant::now();
    let mut fps_win_frames = 0u32;
    let mut win_bytes = 0u64;
    let mut win_interval_sum_us = 0u64;
    let mut win_interval_max_us = 0u32;
    let mut last_frame_inst: Option<Instant> = None;
    let mut idle_since: Option<Instant> = None;

    loop {
        let (pkt_opt, cleared, closed) = {
            let guard = match q_pair.0.lock() {
                Ok(g) => g,
                Err(_) => break,
            };
            let (mut g, _) = q_pair
                .1
                .wait_timeout_while(guard, Duration::from_millis(500), |q| {
                    q.items.is_empty() && !q.clear_signal && !q.closed
                })
                .unwrap_or_else(|e| e.into_inner());
            let cl = std::mem::replace(&mut g.clear_signal, false);
            let item = g.items.pop_front();
            (item, cl, g.closed)
        };
        if closed || shared.stop.load(Ordering::Relaxed) {
            break;
        }
        if cleared {
            await_keyframe = true;
            if let Some(d) = mf_dec.as_mut() {
                d.flush();
            }
        }
        let Some(pkt) = pkt_opt else {
            if !shared.visible.load(Ordering::Relaxed) {
                let st = idle_since.get_or_insert_with(Instant::now);
                if st.elapsed() >= Duration::from_secs(5) {
                    zc = None;
                    mf_dec = None;
                    nv12_y = Vec::new();
                    nv12_uv = Vec::new();
                    rgba_scratch = Vec::new();
                }
            }
            continue;
        };
        let qdelay_us = pkt.enqueued_at.elapsed().as_micros().min(u32::MAX as u128) as u32;
        shared.metrics.decode_queue_delay_us.store(qdelay_us, Ordering::Relaxed);
        idle_since = None;

        let hdr_cam = CamFrameHeader {
            flags: pkt.flags,
            width: pkt.width,
            height: pkt.height,
            fps: pkt.fps,
            sync_offset_ms: 0,
            payload_len: pkt.payload.len() as u32,
        };
        let is_kf = (pkt.flags & CAM_FLAG_KEYFRAME) != 0;
        let mirrored = hdr_cam.is_mirrored();
        let decode_t0 = Instant::now();
        let payload_len = pkt.payload.len();

        // Only drop decoded output when the queue genuinely backs up (>= 3 frames);
        // 1-2 queued frames is normal Wi-Fi packet bunching and must NOT halve OBS FPS.
        let skip_output = q_pair
            .0
            .lock()
            .map(|q| q.items.len() >= 3)
            .unwrap_or(false);

        if hdr_cam.is_h264() || hdr_cam.is_hevc() {
            if await_keyframe {
                if !is_kf {
                    // RX thread governs PLI with exponential backoff; do not spam a PLI per dropped P-frame.
                    recycle_buf(&q_pair, pkt.payload);
                    continue;
                }
                await_keyframe = false;
            }
            let codec = if hdr_cam.is_hevc() {
                VideoCodec::Hevc
            } else {
                VideoCodec::H264
            };
            if mf_dec
                .as_ref()
                .is_none_or(|d| !d.matches(codec, hdr_cam.width as u32, hdr_cam.height as u32))
            {
                if dec_retry_at.is_none_or(|t| Instant::now() >= t) {
                    match MfVideoDecoder::open_with_adapter(
                        codec,
                        hdr_cam.width as u32,
                        hdr_cam.height as u32,
                        (hdr_cam.fps as u32).max(15),
                        obs_adapter.as_ref(),
                    ) {
                        Ok(d) => {
                            zc = None;
                            mf_dec = Some(d);
                            dec_retry_at = None;
                        }
                        Err(_) => {
                            mf_dec = None;
                            zc = None;
                            dec_retry_at = Some(Instant::now() + Duration::from_secs(1));
                        }
                    }
                }
            }
            let Some(dec) = mf_dec.as_mut() else {
                recycle_buf(&q_pair, pkt.payload);
                continue;
            };
            shared.metrics.is_hw_decoder.store(dec.is_hardware, Ordering::Relaxed);
            shared.metrics.codec_id.store(if codec == VideoCodec::Hevc { 2 } else { 1 }, Ordering::Relaxed);

            match dec.decode_annexb_d3d11_or_nv12(&pkt.payload, is_kf, skip_output, &mut nv12_y, &mut nv12_uv) {
                Ok(DecodeD3dResult::Gpu(gpu_f)) => {
                    shared.metrics.decode_us.store(decode_t0.elapsed().as_micros() as u32, Ordering::Relaxed);
                    shared.metrics.drain_dropped.store(dec.drain_dropped, Ordering::Relaxed);
                    let mut published_gpu = false;
                    if force_cpu_upload.load(Ordering::Acquire) {
                        // The graphics thread could not import our shared handles. Keep hardware
                        // decoding, but release the unused VP ring and publish CPU BGRA instead.
                        zc = None;
                    } else if zc_retry_at.is_none_or(|t| Instant::now() >= t) {
                        if let Some((dev, ctx)) = dec.d3d_pair() {
                            let mut desc = windows::Win32::Graphics::Direct3D11::D3D11_TEXTURE2D_DESC::default();
                            unsafe { gpu_f.tex.GetDesc(&mut desc); }
                            if zc.as_ref().is_none_or(|z| !z.matches(desc.Width, desc.Height, gpu_f.width, gpu_f.height)) {
                                zc_gen = zc_gen.wrapping_add(1);
                                match D3D11ZeroCopy::new(
                                    &dev,
                                    &ctx,
                                    desc.Width,
                                    desc.Height,
                                    gpu_f.width,
                                    gpu_f.height,
                                    (hdr_cam.fps as u32).max(15),
                                    reserved_mask.clone(),
                                    zc_gen,
                                ) {
                                    Ok(z) => {
                                        zc = Some(z);
                                        zc_retry_at = None;
                                    }
                                    Err(_) => {
                                        zc = None;
                                        zc_retry_at = Some(Instant::now() + Duration::from_secs(3));
                                    }
                                }
                            }
                            let obs_ns = OBS_API.get().and_then(|a| a.obs_get_frame_interval_ns)
                                .map_or(0, |get| unsafe { get() });
                            let window = redundant_blt_window(hdr_cam.fps, obs_ns);
                            let skip_redundant_blt = !window.is_zero()
                                && reserved_mask.load(Ordering::Acquire) != 0
                                && last_blt_dims == (gpu_f.width, gpu_f.height)
                                && last_blt_inst.is_some_and(|t| t.elapsed() < window);
                            if skip_redundant_blt {
                                // Keep DPB reference decoding intact while avoiding redundant GPU VP blits for >OBS-rate streams.
                                published_gpu = true;
                            } else if let Some(ref mut z) = zc {
                                match z.process_nv12_texture(
                                    &gpu_f.tex,
                                    gpu_f.subresource_idx,
                                    gpu_f.width,
                                    gpu_f.height,
                                    false,
                                ) {
                                    Ok(ZeroCopySubmit::Ready { frame, completed_pending }) => {
                                        last_blt_inst = Some(Instant::now());
                                        last_blt_dims = (frame.width, frame.height);
                                        if let Ok(mut mb) = mailbox.lock() {
                                            let now_ns = mb.origin.elapsed().as_nanos() as u64;
                                            mb.latest = RenderPayload::Gpu;
                                            let mut mask = 0u32;
                                            if let Some(pf) = completed_pending {
                                                mask = mb.gpu_fifo.push(GpuSlotFrame {
                                                    slot: pf.slot,
                                                    shared_handle: pf.shared_handle,
                                                    generation: pf.generation,
                                                    width: pf.width,
                                                    height: pf.height,
                                                    mirrored,
                                                    arrival_ns: now_ns,
                                                });
                                            }
                                            mask |= mb.gpu_fifo.push(GpuSlotFrame {
                                                slot: frame.slot,
                                                shared_handle: frame.shared_handle,
                                                generation: frame.generation,
                                                width: frame.width,
                                                height: frame.height,
                                                mirrored,
                                                arrival_ns: now_ns,
                                            });
                                            reserved_mask.store(mask, Ordering::Release);
                                        }
                                        shared.metrics.width.store(frame.width, Ordering::Relaxed);
                                        shared.metrics.height.store(frame.height, Ordering::Relaxed);
                                        published_gpu = true;
                                    }
                                    Ok(ZeroCopySubmit::Deferred) => {
                                        last_blt_inst = Some(Instant::now());
                                        last_blt_dims = (gpu_f.width, gpu_f.height);
                                        published_gpu = true;
                                    }
                                    Err(_) => {}
                                }
                            }
                        }
                    }
                    if !published_gpu {
                        // Safe CPU BGRA fallback if zero-copy VP init failed or ring busy.
                        if dec.copy_gpu_tex_to_nv12_pub(&gpu_f.tex, gpu_f.subresource_idx, &mut nv12_y, &mut nv12_uv) {
                            nv12_to_bgra(&nv12_y, &nv12_uv, gpu_f.width as usize, gpu_f.height as usize, &mut rgba_scratch);
                            if let Ok(mut mb) = mailbox.lock() {
                                mb.cpu_seq = mb.cpu_seq.wrapping_add(1);
                                let seq = mb.cpu_seq;
                                mb.latest = RenderPayload::CpuBgra {
                                    width: gpu_f.width,
                                    height: gpu_f.height,
                                    mirrored,
                                    pixels: rgba_scratch.clone(),
                                    seq,
                                };
                            }
                            shared.metrics.width.store(gpu_f.width, Ordering::Relaxed);
                            shared.metrics.height.store(gpu_f.height, Ordering::Relaxed);
                        } else {
                            recycle_buf(&q_pair, pkt.payload);
                            continue;
                        }
                    }
                }
                Ok(DecodeD3dResult::CpuNv12(w, h)) => {
                    shared.metrics.decode_us.store(decode_t0.elapsed().as_micros() as u32, Ordering::Relaxed);
                    nv12_to_bgra(&nv12_y, &nv12_uv, w, h, &mut rgba_scratch);
                    if let Ok(mut mb) = mailbox.lock() {
                        mb.cpu_seq = mb.cpu_seq.wrapping_add(1);
                        let seq = mb.cpu_seq;
                        mb.latest = RenderPayload::CpuBgra {
                            width: w as u32,
                            height: h as u32,
                            mirrored,
                            pixels: rgba_scratch.clone(),
                            seq,
                        };
                    }
                    shared.metrics.width.store(w as u32, Ordering::Relaxed);
                    shared.metrics.height.store(h as u32, Ordering::Relaxed);
                }
                Ok(DecodeD3dResult::None) => {
                    if skip_output {
                        shared.metrics.drain_dropped.fetch_add(1, Ordering::Relaxed);
                    }
                    recycle_buf(&q_pair, pkt.payload);
                    continue;
                }
                Err(_) => {
                    await_keyframe = true;
                    dec.flush();
                    pli_req.store(true, Ordering::Release);
                    recycle_buf(&q_pair, pkt.payload);
                    continue;
                }
            }
        } else {
            // Intra-frame JPEG fallback (BGRA upload path)
            shared.metrics.codec_id.store(0, Ordering::Relaxed);
            shared.metrics.is_hw_decoder.store(false, Ordering::Relaxed);
            let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::BGRA);
            let mut dec = JpegDecoder::new_with_options(Cursor::new(&pkt.payload[..]), opts);
            if dec.decode_headers().is_err() {
                recycle_buf(&q_pair, pkt.payload);
                continue;
            }
            let Some((jw, jh)) = dec.dimensions() else {
                recycle_buf(&q_pair, pkt.payload);
                continue;
            };
            let needed = jw.saturating_mul(jh).saturating_mul(4);
            if jw == 0 || jh == 0 || needed == 0 || needed > 36 * 1024 * 1024 {
                recycle_buf(&q_pair, pkt.payload);
                continue;
            }
            if rgba_scratch.len() < needed {
                rgba_scratch.resize(needed, 255);
            }
            if dec.decode_into(&mut rgba_scratch[..needed]).is_err() {
                recycle_buf(&q_pair, pkt.payload);
                continue;
            }
            shared.metrics.decode_us.store(decode_t0.elapsed().as_micros() as u32, Ordering::Relaxed);
            if let Ok(mut mb) = mailbox.lock() {
                mb.cpu_seq = mb.cpu_seq.wrapping_add(1);
                let seq = mb.cpu_seq;
                mb.latest = RenderPayload::CpuBgra {
                    width: jw as u32,
                    height: jh as u32,
                    mirrored,
                    pixels: rgba_scratch[..needed].to_vec(),
                    seq,
                };
            }
            shared.metrics.width.store(jw as u32, Ordering::Relaxed);
            shared.metrics.height.store(jh as u32, Ordering::Relaxed);
        }

        recycle_buf(&q_pair, pkt.payload);
        let decode_us_now = shared.metrics.decode_us.load(Ordering::Relaxed);
        shared.metrics.frames_total.fetch_add(1, Ordering::Relaxed);
        shared.metrics.last_frame_ms.store(uptime_ms(), Ordering::Relaxed);
        let now_inst = Instant::now();
        if let Some(prev) = last_frame_inst {
            let gap_us = now_inst.duration_since(prev).as_micros().min(5_000_000) as u32;
            win_interval_sum_us = win_interval_sum_us.saturating_add(gap_us as u64);
            if gap_us > win_interval_max_us {
                win_interval_max_us = gap_us;
            }
        }
        last_frame_inst = Some(now_inst);
        win_bytes = win_bytes.saturating_add(payload_len as u64);
        fps_win_frames += 1;
        let dt = fps_win_start.elapsed().as_secs_f32();
        if dt >= 1.0 {
            let fps_x10 = ((fps_win_frames as f32 / dt) * 10.0).round() as u32;
            let kbps = ((win_bytes as f64 * 8.0) / 1000.0 / (dt as f64)).round() as u32;
            let avg_us = if fps_win_frames > 0 {
                (win_interval_sum_us / fps_win_frames as u64) as u32
            } else {
                0
            };
            shared.metrics.fps_x10.store(fps_x10, Ordering::Relaxed);
            shared.metrics.bitrate_kbps.store(kbps, Ordering::Relaxed);
            shared.metrics.frame_interval_avg_us.store(avg_us, Ordering::Relaxed);
            shared.metrics.frame_interval_max_us.store(win_interval_max_us, Ordering::Relaxed);
            telemetry::record_video_sample(
                fps_x10 as f32 / 10.0,
                decode_us_now,
                avg_us,
                win_interval_max_us,
                kbps,
            );
            fps_win_frames = 0;
            win_bytes = 0;
            win_interval_sum_us = 0;
            win_interval_max_us = 0;
            fps_win_start = Instant::now();
        }
    }
}

pub unsafe extern "C" fn screen_zc_create(settings: *mut c_void, _source: *mut c_void) -> *mut c_void {
    let Some(api) = OBS_API.get() else {
        return ptr::null_mut();
    };
    let sender_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"sender_ip\0".as_ptr() as *const c_char,
    ));
    let web_port = crate::read_video_web_port(settings);
    let source_id = pulselink_proto::normalize_source_id(&read_c_string((api.obs_data_get_string)(
        settings,
        b"source_id\0".as_ptr() as *const c_char,
    )));

    // Resolve OBS's IDXGIAdapter1 INSIDE obs_enter_graphics..obs_leave_graphics (AddRef'd safely!).
    let mut obs_adapter: Option<windows::Win32::Graphics::Dxgi::IDXGIAdapter1> = None;
    let mut has_obs_d3d11 = false;
    if let (Some(enter), Some(leave), Some(dev_type), Some(dev_obj)) = (
        api.obs_enter_graphics,
        api.obs_leave_graphics,
        api.gs_get_device_type,
        api.gs_get_device_obj,
    ) {
        enter();
        if dev_type() == GS_DEVICE_DIRECT3D_11 {
            let ptr_dev = dev_obj();
            if !ptr_dev.is_null() {
                has_obs_d3d11 = true;
                obs_adapter = detect_obs_d3d11_adapter(ptr_dev);
            }
        }
        leave();
    }

    let metrics = CamSourceMetrics::new();
    metrics.is_screen.store(true, Ordering::Relaxed);
    register_cam_source(metrics.clone());

    let shared = Arc::new(CamShared {
        screen: true,
        stop: AtomicBool::new(false),
        visible: AtomicBool::new(true),
        reconnect_needed: AtomicBool::new(false),
        wake_lock: Mutex::new(()),
        wake_cv: Condvar::new(),
        sender_ip: Mutex::new(sender_ip),
        source_id: Mutex::new(source_id),
        web_port: AtomicU16::new(web_port),
        metrics,
    });
    let reserved_mask = Arc::new(AtomicU32::new(0));
    let mailbox = Arc::new(Mutex::new(RenderMailbox {
        latest: RenderPayload::None,
        gpu_fifo: GpuJitterFifo::new(),
        origin: Instant::now(),
        cpu_seq: 0,
    }));
    let q_pair = Arc::new((
        Mutex::new(DecodeQueue {
            items: VecDeque::with_capacity(4),
            free_bufs: Vec::with_capacity(8),
            clear_signal: false,
            closed: false,
        }),
        Condvar::new(),
    ));
    let pli_req = Arc::new(AtomicBool::new(false));
    let frame_w = Arc::new(AtomicU32::new(0));
    let frame_h = Arc::new(AtomicU32::new(0));

    let rx_shared = shared.clone();
    let rx_q = q_pair.clone();
    let rx_mb = mailbox.clone();
    let rx_pli = pli_req.clone();
    let rx_fw = frame_w.clone();
    let rx_fh = frame_h.clone();
    let rx_adapter = AdapterSend(obs_adapter.clone());
    let rx_worker = thread::spawn(move || {
        run_rx_thread(rx_shared, rx_q, rx_mb, rx_pli, rx_fw, rx_fh, rx_adapter);
    });

    let dec_shared = shared.clone();
    let dec_q = q_pair;
    let dec_mb = mailbox.clone();
    let dec_mask = reserved_mask.clone();
    let dec_pli = pli_req;
    let dec_dev = AdapterSend(obs_adapter);
    let force_cpu_upload = Arc::new(AtomicBool::new(!has_obs_d3d11));
    let dec_force_cpu = force_cpu_upload.clone();
    let dec_worker = thread::spawn(move || {
        run_decode_thread(dec_shared, dec_q, dec_mb, dec_mask, dec_pli, dec_dev, dec_force_cpu);
    });

    Box::into_raw(Box::new(ScreenZcSource {
        shared,
        reserved_mask,
        mailbox,
        frame_w: AtomicU32::new(0),
        frame_h: AtomicU32::new(0),
        rx_worker: Some(rx_worker),
        dec_worker: Some(dec_worker),
        obs_shared_tex: [ptr::null_mut(); SHARED_SLOT_COUNT],
        obs_shared_gen: [0; SHARED_SLOT_COUNT],
        obs_shared_handle: [0; SHARED_SLOT_COUNT],
        obs_dyn_tex: ptr::null_mut(),
        obs_dyn_dims: (0, 0),
        obs_dyn_seq: 0,
        uploaded_cpu_seq: None,
        active_slot: None,
        active_gpu_gen: 0,
        active_gpu_handle: 0,
        active_mirrored: false,
        active_is_cpu: false,
        cpu_upload_buf: Vec::new(),
        open_shared_fails: 0,
        force_cpu_upload,
        _keep_alive: true,
    })) as *mut c_void
}

pub unsafe extern "C" fn screen_zc_update(data: *mut c_void, settings: *mut c_void) {
    if data.is_null() {
        return;
    }
    let Some(api) = OBS_API.get() else { return };
    let src = &*(data as *const ScreenZcSource);
    let sender_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"sender_ip\0".as_ptr() as *const c_char,
    ));
    let web_port = crate::read_video_web_port(settings);
    let sid = pulselink_proto::normalize_source_id(&read_c_string((api.obs_data_get_string)(
        settings,
        b"source_id\0".as_ptr() as *const c_char,
    )));
    if let Ok(mut ip) = src.shared.sender_ip.lock() {
        *ip = sender_ip;
    }
    if let Ok(mut g) = src.shared.source_id.lock() {
        *g = sid;
    }
    src.shared.web_port.store(web_port, Ordering::Relaxed);
    if let Ok(_g) = src.shared.wake_lock.lock() {
        src.shared.reconnect_needed.store(true, Ordering::Relaxed);
        src.shared.wake_cv.notify_all();
    }
}

pub unsafe extern "C" fn screen_zc_show(data: *mut c_void) {
    if !data.is_null() {
        let src = &*(data as *const ScreenZcSource);
        src.shared.metrics.visible.store(true, Ordering::Relaxed);
        if let Ok(_g) = src.shared.wake_lock.lock() {
            src.shared.visible.store(true, Ordering::Relaxed);
            src.shared.wake_cv.notify_all();
        }
    }
}

pub unsafe extern "C" fn screen_zc_hide(data: *mut c_void) {
    if !data.is_null() {
        let src = &mut *(data as *mut ScreenZcSource);
        src.shared.metrics.visible.store(false, Ordering::Relaxed);
        src.active_slot = None;
        src.active_is_cpu = false;
        src.reserved_mask.store(0, Ordering::Release);
        src.frame_w.store(0, Ordering::Relaxed);
        src.frame_h.store(0, Ordering::Relaxed);
        if let Ok(mut mb) = src.mailbox.lock() {
            mb.latest = RenderPayload::None;
            mb.gpu_fifo.clear();
        }
        if let Ok(_g) = src.shared.wake_lock.lock() {
            src.shared.visible.store(false, Ordering::Relaxed);
            src.shared.wake_cv.notify_all();
        }
    }
}

pub unsafe extern "C" fn screen_zc_get_width(data: *mut c_void) -> u32 {
    if data.is_null() {
        return 0;
    }
    (*(data as *const ScreenZcSource)).frame_w.load(Ordering::Relaxed)
}

pub unsafe extern "C" fn screen_zc_get_height(data: *mut c_void) -> u32 {
    if data.is_null() {
        return 0;
    }
    (*(data as *const ScreenZcSource)).frame_h.load(Ordering::Relaxed)
}

pub unsafe extern "C" fn screen_zc_video_tick(data: *mut c_void, _seconds: f32) {
    if data.is_null() {
        return;
    }
    let src = &mut *(data as *mut ScreenZcSource);
    let Ok(mut mb) = src.mailbox.try_lock() else {
        return;
    };
    match mb.latest {
        RenderPayload::None => {
            mb.gpu_fifo.clear();
            src.active_slot = None;
            src.active_is_cpu = false;
            src.reserved_mask.store(0, Ordering::Release);
            src.frame_w.store(0, Ordering::Relaxed);
            src.frame_h.store(0, Ordering::Relaxed);
        }
        RenderPayload::Gpu => {
            let now_ns = mb.origin.elapsed().as_nanos() as u64;
            let (latched, mask) = mb.gpu_fifo.tick(now_ns);
            src.reserved_mask.store(mask, Ordering::Release);
            if let Some(f) = latched {
                src.active_slot = Some(f.slot);
                src.active_gpu_gen = f.generation;
                src.active_gpu_handle = f.shared_handle;
                src.active_mirrored = f.mirrored;
                src.active_is_cpu = false;
                src.frame_w.store(f.width, Ordering::Relaxed);
                src.frame_h.store(f.height, Ordering::Relaxed);
            }
        }
        RenderPayload::CpuBgra {
            width,
            height,
            mirrored,
            ref pixels,
            seq,
        } => {
            src.active_slot = None;
            src.reserved_mask.store(0, Ordering::Release);
            src.active_is_cpu = true;
            src.active_mirrored = mirrored;
            src.frame_w.store(width, Ordering::Relaxed);
            src.frame_h.store(height, Ordering::Relaxed);
            if seq != src.obs_dyn_seq {
                src.cpu_upload_buf.clear();
                src.cpu_upload_buf.extend_from_slice(pixels);
                src.obs_dyn_seq = seq;
                src.obs_dyn_dims = (width, height);
            }
        }
    }
}

pub unsafe extern "C" fn screen_zc_video_render(data: *mut c_void, _effect: *mut c_void) {
    if data.is_null() {
        return;
    }
    let Some(api) = OBS_API.get() else { return };
    let src = &mut *(data as *mut ScreenZcSource);
    let (Some(get_base_fx), Some(fx_param), Some(fx_set_tex), Some(fx_loop), Some(draw_sprite)) = (
        api.obs_get_base_effect,
        api.gs_effect_get_param_by_name,
        api.gs_effect_set_texture,
        api.gs_effect_loop,
        api.gs_draw_sprite,
    ) else {
        return;
    };

    let tex: *mut c_void = if !src.active_is_cpu && !src.force_cpu_upload.load(Ordering::Acquire) {
        let Some(slot) = src.active_slot else { return };
        let (Some(open_shared), Some(destroy_tex)) =
            (api.gs_texture_open_shared, api.gs_texture_destroy)
        else {
            src.force_cpu_upload.store(true, Ordering::Release);
            return;
        };
        if src.obs_shared_tex[slot].is_null()
            || src.obs_shared_gen[slot] != src.active_gpu_gen
            || src.obs_shared_handle[slot] != src.active_gpu_handle
        {
            if !src.obs_shared_tex[slot].is_null() {
                destroy_tex(src.obs_shared_tex[slot]);
                src.obs_shared_tex[slot] = ptr::null_mut();
            }
            let opened = open_shared(src.active_gpu_handle);
            if opened.is_null() {
                if record_shared_open_failure(&mut src.open_shared_fails, &src.force_cpu_upload) {
                    let msg = b"[PulseLune] gs_texture_open_shared failed 3x; using dynamic BGRA upload\0";
                    (api.blog)(LOG_WARNING, msg.as_ptr() as *const c_char);
                }
                return;
            }
            src.open_shared_fails = 0;
            src.obs_shared_tex[slot] = opened;
            src.obs_shared_gen[slot] = src.active_gpu_gen;
            src.obs_shared_handle[slot] = src.active_gpu_handle;
        }
        src.obs_shared_tex[slot]
    } else if src.active_is_cpu && !src.cpu_upload_buf.is_empty() {
        let (w, h) = src.obs_dyn_dims;
        if w == 0 || h == 0 {
            return;
        }
        let (Some(create_tex), Some(set_img), Some(destroy_tex)) =
            (api.gs_texture_create, api.gs_texture_set_image, api.gs_texture_destroy)
        else {
            return;
        };
        if src.obs_dyn_tex.is_null() {
            src.obs_dyn_tex = create_tex(w, h, GS_BGRA_UNORM, 1, ptr::null(), GS_DYNAMIC);
            src.uploaded_cpu_seq = None;
        } else if let (Some(tw), Some(th)) = (api.gs_texture_get_width, api.gs_texture_get_height) {
            if tw(src.obs_dyn_tex) != w || th(src.obs_dyn_tex) != h {
                destroy_tex(src.obs_dyn_tex);
                src.obs_dyn_tex = create_tex(w, h, GS_BGRA_UNORM, 1, ptr::null(), GS_DYNAMIC);
                src.uploaded_cpu_seq = None;
            }
        }
        if src.obs_dyn_tex.is_null() {
            return;
        }
        upload_cpu_frame_if_needed(&mut src.uploaded_cpu_seq, src.obs_dyn_seq, || {
            set_img(src.obs_dyn_tex, src.cpu_upload_buf.as_ptr(), w * 4, false);
        });
        src.obs_dyn_tex
    } else {
        return;
    };

    let fx = get_base_fx(OBS_EFFECT_OPAQUE);
    if fx.is_null() {
        return;
    }
    let param = fx_param(fx, b"image\0".as_ptr() as *const c_char);
    if param.is_null() {
        return;
    }

    let prev_srgb = api.gs_framebuffer_srgb_enabled.map(|f| f()).unwrap_or(false);
    if let Some(en_srgb) = api.gs_enable_framebuffer_srgb {
        en_srgb(false);
    }
    if let Some(en_blend) = api.gs_enable_blending {
        en_blend(false);
    }

    let did_flip = src.active_mirrored
        && api.gs_matrix_push.is_some()
        && api.gs_matrix_pop.is_some()
        && api.gs_matrix_translate3f.is_some()
        && api.gs_matrix_scale3f.is_some();
    if did_flip {
        let w = src.frame_w.load(Ordering::Relaxed) as f32;
        (api.gs_matrix_push.unwrap())();
        (api.gs_matrix_translate3f.unwrap())(w, 0.0, 0.0);
        (api.gs_matrix_scale3f.unwrap())(-1.0, 1.0, 1.0);
    }

    fx_set_tex(param, tex);
    while fx_loop(fx, b"Draw\0".as_ptr() as *const c_char) {
        draw_sprite(tex, 0, 0, 0);
    }

    if did_flip {
        (api.gs_matrix_pop.unwrap())();
    }
    if let Some(en_blend) = api.gs_enable_blending {
        en_blend(true);
    }
    if let Some(en_srgb) = api.gs_enable_framebuffer_srgb {
        en_srgb(prev_srgb);
    }
}

pub unsafe extern "C" fn screen_zc_destroy(data: *mut c_void) {
    if data.is_null() {
        return;
    }
    let mut boxed = Box::from_raw(data as *mut ScreenZcSource);
    if let Ok(_g) = boxed.shared.wake_lock.lock() {
        boxed.shared.stop.store(true, Ordering::Relaxed);
        boxed.shared.wake_cv.notify_all();
    }
    unregister_cam_source(boxed.shared.metrics.id);
    if let Some(h) = boxed.rx_worker.take() {
        let _ = h.join();
    }
    if let Some(h) = boxed.dec_worker.take() {
        let _ = h.join();
    }
    if let Some(api) = OBS_API.get() {
        if let (Some(enter), Some(leave), Some(destroy_tex)) = (
            api.obs_enter_graphics,
            api.obs_leave_graphics,
            api.gs_texture_destroy,
        ) {
            enter();
            for slot in &mut boxed.obs_shared_tex {
                if !slot.is_null() {
                    destroy_tex(*slot);
                    *slot = ptr::null_mut();
                }
            }
            if !boxed.obs_dyn_tex.is_null() {
                destroy_tex(boxed.obs_dyn_tex);
                boxed.obs_dyn_tex = ptr::null_mut();
            }
            leave();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_import_failure_reaches_decode_thread_after_three_attempts() {
        let render_force_cpu = Arc::new(AtomicBool::new(false));
        let decode_force_cpu = render_force_cpu.clone();
        let mut failures = 0;
        for _ in 0..2 {
            assert!(!record_shared_open_failure(&mut failures, &render_force_cpu));
            assert!(!decode_force_cpu.load(Ordering::Acquire));
        }
        assert!(record_shared_open_failure(&mut failures, &render_force_cpu));
        assert!(decode_force_cpu.load(Ordering::Acquire));
    }

    #[test]
    fn repeated_renders_upload_cpu_frame_only_once_until_new_frame_or_texture() {
        let mut uploaded = None;
        let mut uploads = 0;
        for _ in 0..120 {
            upload_cpu_frame_if_needed(&mut uploaded, 1, || uploads += 1);
        }
        assert_eq!(uploads, 1);
        upload_cpu_frame_if_needed(&mut uploaded, 2, || uploads += 1);
        assert_eq!(uploads, 2);
        uploaded = None; // Texture recreated after resolution/device change.
        upload_cpu_frame_if_needed(&mut uploaded, 2, || uploads += 1);
        assert_eq!(uploads, 3);
    }

    #[test]
    fn jitter_fifo_smooths_bursty_arrivals_and_reserves_all_slots() {
        let mut fifo = GpuJitterFifo::new();
        let mk = |slot: usize, arrival_ms: u64| GpuSlotFrame {
            slot,
            shared_handle: (slot + 1) as u32,
            generation: 1,
            width: 1920,
            height: 1080,
            mirrored: false,
            arrival_ns: arrival_ms * 1_000_000,
        };
        let m1 = fifo.push(mk(0, 10));
        let m2 = fifo.push(mk(1, 26));
        assert_eq!(m1, 1 << 0);
        assert_eq!(m2, (1 << 0) | (1 << 1));
        // Startup latches immediately so video never blanks.
        let (f, mask) = fifo.tick(11_000_000);
        assert_eq!(f.unwrap().slot, 1);
        assert_eq!(mask, 1 << 1);
        // Burst arrives ahead of adaptive cutoff — remains queued & reserved.
        let m3 = fifo.push(mk(2, 42));
        assert_eq!(m3, (1 << 1) | (1 << 2));
        let (f2, mask2) = fifo.tick(42_500_000);
        assert_eq!(f2.unwrap().slot, 1);
        assert_eq!(mask2, (1 << 1) | (1 << 2));
        // Once past adaptive cutoff, advances cleanly to slot 2.
        let (f3, mask3) = fifo.tick(60_000_000);
        assert_eq!(f3.unwrap().slot, 2);
        assert_eq!(mask3, 1 << 2);
    }

    #[test]
    fn jitter_fifo_advances_without_blanking_on_overflow() {
        let mut fifo = GpuJitterFifo::new();
        for i in 0..8 {
            fifo.push(GpuSlotFrame {
                slot: i,
                shared_handle: (i + 1) as u32,
                generation: 1,
                width: 1920,
                height: 1080,
                mirrored: false,
                arrival_ns: (100 + i as u64) * 1_000_000,
            });
        }
        let (f, mask) = fifo.tick(100_500_000);
        assert!(f.is_some());
        assert_ne!(mask, 0);
    }

    #[test]
    fn pli_backoff_only_resets_on_clean_keyframe() {
        assert_eq!(next_pli_backoff_ms(350, 350, 1200, true, false), 700);
        assert_eq!(next_pli_backoff_ms(700, 350, 1200, true, false), 1200);
        assert_eq!(next_pli_backoff_ms(1200, 350, 1200, true, false), 1200);
        // Normal P-frame must NOT reset backoff.
        assert_eq!(next_pli_backoff_ms(700, 350, 1200, false, false), 700);
        // Clean IDR resets to base backoff.
        assert_eq!(next_pli_backoff_ms(1200, 350, 1200, false, true), 350);
    }
}
