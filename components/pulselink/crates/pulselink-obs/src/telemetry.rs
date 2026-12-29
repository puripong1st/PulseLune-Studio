//! Zero-Allocation Lock-Free Telemetry, Test Tone Trigger & Active Network Diagnostics for PulseLink OBS Plugin.

use pulselink_proto::{
    bind_discovery_udp_reuse, decode_discovery_beacon, decode_pong, disable_udp_connreset,
    discovery_broadcast_targets, encode_discovery_beacon_v2, encode_hello_with_flags,
    DEFAULT_CHAT_PORT, DEFAULT_DISCOVERY_PORT, DEFAULT_GAME_PORT, DEFAULT_MIC_PORT,
    DEFAULT_MUSIC_PORT, DEFAULT_RETURN_PORT, DEFAULT_WEB_PORT, HELLO_FLAG_WIFI,
};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::PathBuf;
use std::sync::atomic::{
    AtomicBool, AtomicI32, AtomicI64, AtomicU16, AtomicU32, AtomicU64, AtomicUsize, Ordering,
};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry, MIB_IFROW};
use windows_sys::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
    GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};

const IF_TYPE_ETHERNET_CSMACD: u32 = 6;
const IF_TYPE_IEEE80211: u32 = 71;

/// Pure-Win32 zero-spawn detection of whether this Streaming OBS PC is on Wi-Fi or wired LAN.
pub fn detect_obs_link_type() -> &'static str {
    unsafe {
        for dest in [0x0808_0808u32, 0x0101_A8C0u32, 0x0100_000Au32, 0x0100_10ACu32] {
            let mut if_idx = 0u32;
            if GetBestInterface(dest, &mut if_idx) == 0 {
                let mut row: MIB_IFROW = std::mem::zeroed();
                row.dwIndex = if_idx;
                if GetIfEntry(&mut row) == 0 {
                    return match row.dwType {
                        IF_TYPE_IEEE80211 => "wifi",
                        IF_TYPE_ETHERNET_CSMACD => "lan",
                        _ => continue,
                    };
                }
            }
        }
    }
    "unknown"
}

static OBS_IS_WIFI_CACHE: AtomicBool = AtomicBool::new(false);
static OBS_LINK_TYPE_CACHE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0); // 0=unknown, 1=lan, 2=wifi
static OBS_LINK_LAST_CHECK_MS: AtomicU64 = AtomicU64::new(0);

fn refresh_obs_link_cache(now: u64) -> u8 {
    OBS_LINK_LAST_CHECK_MS.store(now.max(1), Ordering::Relaxed);
    let code = match detect_obs_link_type() {
        "wifi" => 2,
        "lan" => 1,
        _ => 0,
    };
    OBS_LINK_TYPE_CACHE.store(code, Ordering::Relaxed);
    OBS_IS_WIFI_CACHE.store(code == 2, Ordering::Relaxed);
    code
}

/// Cached link type (`"wifi"`, `"lan"`, `"unknown"`), refreshed at most every 30s.
pub fn cached_obs_link_type() -> &'static str {
    let now = uptime_ms();
    let last = OBS_LINK_LAST_CHECK_MS.load(Ordering::Relaxed);
    let code = if last == 0 || now.saturating_sub(last) >= 30_000 {
        refresh_obs_link_cache(now)
    } else {
        OBS_LINK_TYPE_CACHE.load(Ordering::Relaxed)
    };
    match code {
        2 => "wifi",
        1 => "lan",
        _ => "unknown",
    }
}

/// Cached check (refreshes at most every 30s -> 0% CPU in hot paths).
pub fn is_obs_on_wifi() -> bool {
    let now = uptime_ms();
    let last = OBS_LINK_LAST_CHECK_MS.load(Ordering::Relaxed);
    if last == 0 || now.saturating_sub(last) >= 30_000 {
        return refresh_obs_link_cache(now) == 2;
    }
    OBS_IS_WIFI_CACHE.load(Ordering::Relaxed)
}

pub const PLUGIN_VERSION: &str = env!("CARGO_PKG_VERSION");

static BOOT_INSTANT: OnceLock<Instant> = OnceLock::new();
static NEXT_SOURCE_ID: AtomicU64 = AtomicU64::new(1);

#[inline]
pub fn uptime_ms() -> u64 {
    BOOT_INSTANT.get_or_init(Instant::now).elapsed().as_millis() as u64
}

#[inline]
pub fn next_source_id() -> u64 {
    NEXT_SOURCE_ID.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DiscoveredSender {
    pub ip: String,
    pub hostname: String,
    pub game_port: u16,
    pub chat_port: u16,
    pub music_port: u16,
    pub mic_port: u16,
    pub return_port: u16,
    pub web_port: u16,
    pub link_type: String,
    pub last_seen_ms: u64,
}

static DISCOVERED_SENDER: OnceLock<Mutex<DiscoveredSender>> = OnceLock::new();
static MANUAL_OVERRIDE_IP: OnceLock<Mutex<String>> = OnceLock::new();
static DISCOVERY_BIND_ERR: OnceLock<Mutex<String>> = OnceLock::new();

pub fn set_discovery_error(msg: String) {
    if let Ok(mut g) = DISCOVERY_BIND_ERR.get_or_init(|| Mutex::new(String::new())).lock() {
        *g = msg;
    }
}

pub fn get_discovery_error() -> String {
    DISCOVERY_BIND_ERR
        .get_or_init(|| Mutex::new(String::new()))
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

pub fn set_manual_sender_ip(ip: String) {
    if let Ok(mut g) = MANUAL_OVERRIDE_IP.get_or_init(|| Mutex::new(String::new())).lock() {
        *g = ip.trim().to_string();
    }
}

pub fn get_manual_sender_ip() -> String {
    MANUAL_OVERRIDE_IP
        .get_or_init(|| Mutex::new(String::new()))
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

/// Active local IPv4 probe across common LAN gateways (works offline / air-gapped too).
pub fn detect_obs_lan_ip() -> String {
    for probe in ["8.8.8.8:80", "192.168.1.1:80", "10.0.0.1:80", "172.16.0.1:80"] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(probe).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    if !addr.ip().is_loopback() && !addr.ip().is_unspecified() {
                        return addr.ip().to_string();
                    }
                }
            }
        }
    }
    "127.0.0.1".to_string()
}

fn sender_slot() -> &'static Mutex<DiscoveredSender> {
    DISCOVERED_SENDER.get_or_init(|| {
        Mutex::new(DiscoveredSender {
            ip: String::new(),
            hostname: String::new(),
            game_port: DEFAULT_GAME_PORT,
            chat_port: DEFAULT_CHAT_PORT,
            music_port: DEFAULT_MUSIC_PORT,
            mic_port: DEFAULT_MIC_PORT,
            return_port: DEFAULT_RETURN_PORT,
            web_port: DEFAULT_WEB_PORT,
            link_type: String::from("unknown"),
            last_seen_ms: 0,
        })
    })
}

#[allow(clippy::too_many_arguments)]
pub fn record_discovered_sender(
    ip: String,
    hostname: String,
    game_port: u16,
    chat_port: u16,
    music_port: u16,
    mic_port: u16,
    return_port: u16,
    web_port: u16,
    link_type: String,
) {
    if let Ok(mut s) = sender_slot().lock() {
        s.ip = ip;
        s.hostname = hostname;
        if game_port >= 1024 {
            s.game_port = game_port;
        }
        if chat_port >= 1024 {
            s.chat_port = chat_port;
        }
        if music_port >= 1024 {
            s.music_port = music_port;
        }
        if mic_port >= 1024 {
            s.mic_port = mic_port;
        }
        if return_port >= 1024 {
            s.return_port = return_port;
        }
        if web_port >= 1024 {
            s.web_port = web_port;
        }
        if !link_type.is_empty() {
            s.link_type = link_type;
        }
        s.last_seen_ms = uptime_ms();
    }
}

pub fn get_discovered_sender() -> DiscoveredSender {
    sender_slot().lock().map(|s| s.clone()).unwrap_or_default()
}

/// Lock-free atomic metrics updated by each `PulseLink Audio Receiver` source thread.
pub struct AudioSourceMetrics {
    pub id: u64,
    pub obs_source_ptr: AtomicUsize,
    pub bus_preset: AtomicI64,
    pub port: AtomicU16,
    pub jitter_ms: AtomicU32,
    pub measured_jitter_us: AtomicU32,
    pub sync_offset_ms: AtomicI64,
    pub bound_ok: AtomicBool,
    pub packets_received: AtomicU64,
    pub packets_recovered: AtomicU64,
    pub packets_lost: AtomicU64,
    pub rtt_us: AtomicU32,
    pub asrc_ppm: AtomicI32,
    pub last_pong_ms: AtomicU64,
    pub last_rx_ms: AtomicU64,
    pub test_tone_req: AtomicBool,
    pub last_bind_error: Mutex<String>,
}

impl AudioSourceMetrics {
    pub fn new(bus_preset: i64, port: u16, jitter_ms: u32, obs_source_ptr: usize) -> Arc<Self> {
        Arc::new(Self {
            id: next_source_id(),
            obs_source_ptr: AtomicUsize::new(obs_source_ptr),
            bus_preset: AtomicI64::new(bus_preset),
            port: AtomicU16::new(port),
            jitter_ms: AtomicU32::new(jitter_ms),
            measured_jitter_us: AtomicU32::new(0),
            sync_offset_ms: AtomicI64::new(0),
            bound_ok: AtomicBool::new(false),
            packets_received: AtomicU64::new(0),
            packets_recovered: AtomicU64::new(0),
            packets_lost: AtomicU64::new(0),
            rtt_us: AtomicU32::new(0),
            asrc_ppm: AtomicI32::new(0),
            last_pong_ms: AtomicU64::new(0),
            last_rx_ms: AtomicU64::new(0),
            test_tone_req: AtomicBool::new(false),
            last_bind_error: Mutex::new(String::new()),
        })
    }
}

/// Lock-free atomic metrics updated by each `PulseLink Audio Return` OBS filter instance.
pub struct ReturnFilterMetrics {
    pub id: u64,
    pub port: AtomicU16,
    pub packets_sent: AtomicU64,
    pub active: AtomicBool,
    pub last_tx_ms: AtomicU64,
}

impl ReturnFilterMetrics {
    pub fn new(port: u16) -> Arc<Self> {
        Arc::new(Self {
            id: next_source_id(),
            port: AtomicU16::new(port),
            packets_sent: AtomicU64::new(0),
            active: AtomicBool::new(false),
            last_tx_ms: AtomicU64::new(0),
        })
    }
}

/// Lock-free atomic metrics updated by each `PulseLune Screen/Camera Receiver` source thread.
pub struct CamSourceMetrics {
    pub id: u64,
    pub is_screen: AtomicBool,
    pub visible: AtomicBool,
    pub connected: AtomicBool,
    pub width: AtomicU32,
    pub height: AtomicU32,
    pub fps_x10: AtomicU32,
    pub rx_fps_x10: AtomicU32,
    pub bitrate_kbps: AtomicU32,
    /// 0=JPEG, 1=H.264, 2=HEVC
    pub codec_id: AtomicU32,
    /// 0=TCP, 1=UDP+FEC+PLI
    pub transport_id: AtomicU32,
    pub is_hw_decoder: AtomicBool,
    pub frames_total: AtomicU64,
    pub dropped_frames: AtomicU64,
    pub drain_dropped: AtomicU64,
    pub udp_fec_recovered: AtomicU64,
    pub fec_unrecoverable: AtomicU64,
    pub incomplete_frames: AtomicU32,
    pub loss_ppm: AtomicU32,
    pub burst_loss: AtomicU32,
    pub ooo_packets: AtomicU64,
    pub jitter_us: AtomicU32,
    pub rtt_us: AtomicU32,
    pub decode_queue_delay_us: AtomicU32,
    pub last_pli_reason: AtomicU32,
    pub pli_sent: AtomicU64,
    pub decode_us: AtomicU32,
    pub frame_interval_avg_us: AtomicU32,
    pub frame_interval_max_us: AtomicU32,
    pub last_frame_ms: AtomicU64,
    pub hevc_probe_reason: Mutex<String>,
    pub last_error: Mutex<String>,
}

impl CamSourceMetrics {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            id: next_source_id(),
            is_screen: AtomicBool::new(false),
            visible: AtomicBool::new(true),
            connected: AtomicBool::new(false),
            width: AtomicU32::new(0),
            height: AtomicU32::new(0),
            fps_x10: AtomicU32::new(0),
            rx_fps_x10: AtomicU32::new(0),
            bitrate_kbps: AtomicU32::new(0),
            codec_id: AtomicU32::new(0),
            transport_id: AtomicU32::new(0),
            is_hw_decoder: AtomicBool::new(false),
            frames_total: AtomicU64::new(0),
            dropped_frames: AtomicU64::new(0),
            drain_dropped: AtomicU64::new(0),
            udp_fec_recovered: AtomicU64::new(0),
            fec_unrecoverable: AtomicU64::new(0),
            incomplete_frames: AtomicU32::new(0),
            loss_ppm: AtomicU32::new(0),
            burst_loss: AtomicU32::new(0),
            ooo_packets: AtomicU64::new(0),
            jitter_us: AtomicU32::new(0),
            rtt_us: AtomicU32::new(0),
            decode_queue_delay_us: AtomicU32::new(0),
            last_pli_reason: AtomicU32::new(0),
            pli_sent: AtomicU64::new(0),
            decode_us: AtomicU32::new(0),
            frame_interval_avg_us: AtomicU32::new(0),
            frame_interval_max_us: AtomicU32::new(0),
            last_frame_ms: AtomicU64::new(0),
            hevc_probe_reason: Mutex::new(String::new()),
            last_error: Mutex::new(String::new()),
        })
    }
}

#[derive(Clone, Serialize)]
pub struct VideoSamplePoint {
    pub t_s: u64,
    pub fps: f32,
    pub decode_ms: f32,
    pub frame_ms: f32,
    pub max_gap_ms: f32,
    pub kbps: u32,
}

static VIDEO_HISTORY: OnceLock<Mutex<std::collections::VecDeque<VideoSamplePoint>>> = OnceLock::new();

pub fn record_video_sample(fps: f32, decode_us: u32, frame_avg_us: u32, frame_max_us: u32, kbps: u32) {
    let q = VIDEO_HISTORY.get_or_init(|| Mutex::new(std::collections::VecDeque::with_capacity(64)));
    if let Ok(mut ring) = q.lock() {
        if ring.len() >= 60 {
            ring.pop_front();
        }
        ring.push_back(VideoSamplePoint {
            t_s: uptime_ms() / 1000,
            fps: (fps * 10.0).round() / 10.0,
            decode_ms: ((decode_us as f32) / 100.0).round() / 10.0,
            frame_ms: ((frame_avg_us as f32) / 100.0).round() / 10.0,
            max_gap_ms: ((frame_max_us as f32) / 100.0).round() / 10.0,
            kbps,
        });
    }
}

pub fn snapshot_video_history() -> Vec<VideoSamplePoint> {
    VIDEO_HISTORY
        .get()
        .and_then(|q| q.lock().ok())
        .map(|r| r.iter().cloned().collect())
        .unwrap_or_default()
}

static AUDIO_REGISTRY: OnceLock<Mutex<Vec<Arc<AudioSourceMetrics>>>> = OnceLock::new();
static CAM_REGISTRY: OnceLock<Mutex<Vec<Arc<CamSourceMetrics>>>> = OnceLock::new();
static RETURN_REGISTRY: OnceLock<Mutex<Vec<Arc<ReturnFilterMetrics>>>> = OnceLock::new();

pub fn register_return_filter(m: Arc<ReturnFilterMetrics>) {
    let reg = RETURN_REGISTRY.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut list) = reg.lock() {
        list.push(m);
    }
}

pub fn unregister_return_filter(id: u64) {
    if let Some(reg) = RETURN_REGISTRY.get() {
        if let Ok(mut list) = reg.lock() {
            list.retain(|x| x.id != id);
        }
    }
}

pub fn list_audio_source_ptrs(
    target_id: Option<u64>,
) -> Vec<(u64, usize, Arc<AudioSourceMetrics>)> {
    AUDIO_REGISTRY
        .get()
        .and_then(|r| r.lock().ok())
        .map(|list| {
            list.iter()
                .filter(|m| target_id.is_none() || target_id == Some(m.id))
                .filter_map(|m| {
                    let ptr = m.obs_source_ptr.load(Ordering::Acquire);
                    if ptr != 0 {
                        Some((m.id, ptr, m.clone()))
                    } else {
                        None
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn register_audio_source(m: Arc<AudioSourceMetrics>) {
    let reg = AUDIO_REGISTRY.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut list) = reg.lock() {
        list.push(m);
    }
}

pub fn unregister_audio_source(id: u64) {
    if let Some(reg) = AUDIO_REGISTRY.get() {
        if let Ok(mut list) = reg.lock() {
            list.retain(|x| x.id != id);
        }
    }
}

pub fn register_cam_source(m: Arc<CamSourceMetrics>) {
    let reg = CAM_REGISTRY.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut list) = reg.lock() {
        list.push(m);
    }
}

pub fn unregister_cam_source(id: u64) {
    if let Some(reg) = CAM_REGISTRY.get() {
        if let Ok(mut list) = reg.lock() {
            list.retain(|x| x.id != id);
        }
    }
}

/// Request all (or one specific) OBS `PulseLink Audio Receiver` sources to emit a gentle 450 ms chime directly into OBS Mixer.
pub fn trigger_test_tone(target_id: Option<u64>) -> usize {
    let Some(reg) = AUDIO_REGISTRY.get() else {
        return 0;
    };
    let Ok(list) = reg.lock() else {
        return 0;
    };
    let mut count = 0usize;
    for s in list.iter() {
        if target_id.is_none() || target_id == Some(s.id) {
            s.test_tone_req.store(true, Ordering::Release);
            count += 1;
        }
    }
    count
}

#[derive(Clone, Serialize)]
pub struct AudioSourceSnapshot {
    pub id: u64,
    pub bus_name: &'static str,
    pub port: u16,
    pub jitter_ms: u32,
    pub sync_offset_ms: i64,
    pub est_latency_ms: f32,
    pub bound_ok: bool,
    pub active: bool,
    pub rtt_ms: Option<f32>,
    pub packets_received: u64,
    pub packets_recovered: u64,
    pub packets_lost: u64,
    pub loss_pct: f32,
    pub asrc_ppm: i32,
}

#[derive(Clone, Serialize)]
pub struct CamSourceSnapshot {
    pub id: u64,
    pub is_screen: bool,
    pub visible: bool,
    pub connected: bool,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub rx_fps: f32,
    pub bitrate_kbps: u32,
    pub codec: &'static str,
    pub transport: &'static str,
    pub is_hw_decoder: bool,
    pub frames_total: u64,
    pub dropped_frames: u64,
    pub drain_dropped: u64,
    pub udp_fec_recovered: u64,
    pub fec_unrecoverable: u64,
    pub incomplete_frames: u32,
    pub loss_pct: f32,
    pub burst_loss: u32,
    pub ooo_packets: u64,
    pub jitter_ms: f32,
    pub rtt_ms: f32,
    pub decode_queue_ms: f32,
    pub last_pli_reason: &'static str,
    pub pli_sent: u64,
    pub decode_us: u32,
    pub frame_interval_avg_us: u32,
    pub frame_interval_max_us: u32,
    pub last_frame_ms: u64,
    pub hevc_probe_reason: String,
    pub last_error: String,
}

#[derive(Clone, Serialize)]
pub struct ReturnFilterSnapshot {
    pub id: u64,
    pub port: u16,
    pub active: bool,
    pub packets_sent: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SceneHealthSnapshot {
    pub moonlight_found: bool,
    pub moonlight_audio_enabled: bool,
    pub moonlight_video_possible: bool,
    pub moonlight_source_name: String,
    pub pulselink_audio_count: usize,
    pub pulselink_cam_count: usize,
}

pub fn moonlight_may_stream(paired: bool, had_frame: bool, showing: bool, hidden_behavior: i64) -> bool {
    // Moonlight's KeepActive (0) keeps receiving even while the scene is hidden.
    paired && had_frame && (showing || hidden_behavior == 0)
}

#[test]
fn moonlight_warning_respects_hidden_disconnect_and_first_frame() {
    assert!(moonlight_may_stream(true, true, false, 0));
    assert!(moonlight_may_stream(true, true, true, 1));
    assert!(!moonlight_may_stream(true, true, false, 1));
    assert!(!moonlight_may_stream(true, true, false, 2));
    assert!(!moonlight_may_stream(false, true, true, 0));
    assert!(!moonlight_may_stream(true, false, true, 0));
}

pub fn snapshot_return_filters() -> Vec<ReturnFilterSnapshot> {
    let now = uptime_ms();
    RETURN_REGISTRY
        .get()
        .and_then(|r| r.lock().ok())
        .map(|list| {
            list.iter()
                .map(|m| {
                    let last = m.last_tx_ms.load(Ordering::Relaxed);
                    let active = last > 0 && now.saturating_sub(last) < 2500;
                    ReturnFilterSnapshot {
                        id: m.id,
                        port: m.port.load(Ordering::Relaxed),
                        active,
                        packets_sent: m.packets_sent.load(Ordering::Relaxed),
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn snapshot_sources() -> (Vec<AudioSourceSnapshot>, Vec<CamSourceSnapshot>) {
    let now = uptime_ms();
    let audio = AUDIO_REGISTRY
        .get()
        .and_then(|r| r.lock().ok())
        .map(|list| {
            list.iter()
                .map(|m| {
                    let rx = m.packets_received.load(Ordering::Relaxed);
                    let rec = m.packets_recovered.load(Ordering::Relaxed);
                    let lost = m.packets_lost.load(Ordering::Relaxed);
                    let denom = rx + lost;
                    let loss_pct = if denom > 0 {
                        ((lost as f64 / denom as f64) * 100.0) as f32
                    } else {
                        0.0
                    };
                    let last_rx = m.last_rx_ms.load(Ordering::Relaxed);
                    let active = last_rx > 0 && now.saturating_sub(last_rx) < 2500;
                    let last_pong = m.last_pong_ms.load(Ordering::Relaxed);
                    let rtt_us = m.rtt_us.load(Ordering::Relaxed);
                    let rtt_ms =
                        if last_pong > 0 && now.saturating_sub(last_pong) < 5000 && rtt_us > 0 {
                            Some((rtt_us as f32) / 1000.0)
                        } else {
                            None
                        };
                    let bus_name = match m.bus_preset.load(Ordering::Relaxed) {
                        0 => "Game Bus",
                        1 => "Chat Bus",
                        2 => "Gaming PC Mic",
                        4 => "Music / VOD",
                        _ => "Custom UDP",
                    };
                    let jit = m.jitter_ms.load(Ordering::Relaxed);
                    let meas_jit_ms = m.measured_jitter_us.load(Ordering::Relaxed) as f32 / 1000.0;
                    let est_latency_ms =
                        ((rtt_ms.unwrap_or(1.5) * 0.5 + jit as f32 + 5.0 + meas_jit_ms.min(20.0)) * 10.0).round() / 10.0;
                    AudioSourceSnapshot {
                        id: m.id,
                        bus_name,
                        port: m.port.load(Ordering::Relaxed),
                        jitter_ms: jit,
                        sync_offset_ms: m.sync_offset_ms.load(Ordering::Relaxed),
                        est_latency_ms,
                        bound_ok: m.bound_ok.load(Ordering::Relaxed),
                        active,
                        rtt_ms,
                        packets_received: rx,
                        packets_recovered: rec,
                        packets_lost: lost,
                        loss_pct: (loss_pct * 100.0).round() / 100.0,
                        asrc_ppm: m.asrc_ppm.load(Ordering::Relaxed),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let cam = CAM_REGISTRY
        .get()
        .and_then(|r| r.lock().ok())
        .map(|list| {
            list.iter()
                .map(|m| CamSourceSnapshot {
                    id: m.id,
                    is_screen: m.is_screen.load(Ordering::Relaxed),
                    visible: m.visible.load(Ordering::Relaxed),
                    connected: m.connected.load(Ordering::Relaxed),
                    width: m.width.load(Ordering::Relaxed),
                    height: m.height.load(Ordering::Relaxed),
                    fps: (m.fps_x10.load(Ordering::Relaxed) as f32) / 10.0,
                    rx_fps: (m.rx_fps_x10.load(Ordering::Relaxed) as f32) / 10.0,
                    bitrate_kbps: m.bitrate_kbps.load(Ordering::Relaxed),
                    codec: match m.codec_id.load(Ordering::Relaxed) {
                        2 => "HEVC",
                        1 => "H.264",
                        _ => "JPEG",
                    },
                    transport: if m.transport_id.load(Ordering::Relaxed) == 1 {
                        "UDP+FEC+PLI"
                    } else {
                        "TCP"
                    },
                    is_hw_decoder: m.is_hw_decoder.load(Ordering::Relaxed),
                    frames_total: m.frames_total.load(Ordering::Relaxed),
                    dropped_frames: m.dropped_frames.load(Ordering::Relaxed),
                    drain_dropped: m.drain_dropped.load(Ordering::Relaxed),
                    udp_fec_recovered: m.udp_fec_recovered.load(Ordering::Relaxed),
                    fec_unrecoverable: m.fec_unrecoverable.load(Ordering::Relaxed),
                    incomplete_frames: m.incomplete_frames.load(Ordering::Relaxed),
                    loss_pct: (m.loss_ppm.load(Ordering::Relaxed) as f32) / 10_000.0,
                    burst_loss: m.burst_loss.load(Ordering::Relaxed),
                    ooo_packets: m.ooo_packets.load(Ordering::Relaxed),
                    jitter_ms: (m.jitter_us.load(Ordering::Relaxed) as f32) / 1000.0,
                    rtt_ms: (m.rtt_us.load(Ordering::Relaxed) as f32) / 1000.0,
                    decode_queue_ms: (m.decode_queue_delay_us.load(Ordering::Relaxed) as f32) / 1000.0,
                    last_pli_reason: pulselink_proto::pli_reason_name(m.last_pli_reason.load(Ordering::Relaxed) as u8),
                    pli_sent: m.pli_sent.load(Ordering::Relaxed),
                    decode_us: m.decode_us.load(Ordering::Relaxed),
                    frame_interval_avg_us: m.frame_interval_avg_us.load(Ordering::Relaxed),
                    frame_interval_max_us: m.frame_interval_max_us.load(Ordering::Relaxed),
                    last_frame_ms: m.last_frame_ms.load(Ordering::Relaxed),
                    hevc_probe_reason: m.hevc_probe_reason.lock().map(|g| g.clone()).unwrap_or_default(),
                    last_error: m.last_error.lock().map(|g| g.clone()).unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();

    (audio, cam)
}

/// Resolve the exact on-disk path of this loaded `pulselink-obs.dll` using Win32 address lookup.
pub fn current_dll_path() -> Option<PathBuf> {
    unsafe {
        let mut hmod: isize = 0;
        let ok = GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            current_dll_path as *const u16,
            &mut hmod,
        );
        if ok == 0 || hmod == 0 {
            return None;
        }
        let mut buf = [0u16; 1024];
        let len = GetModuleFileNameW(hmod, buf.as_mut_ptr(), buf.len() as u32) as usize;
        if len == 0 || len >= buf.len() {
            return None;
        }
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
    }
}

/// Resolve the host `obs64.exe` executable path.
pub fn host_exe_path() -> Option<PathBuf> {
    unsafe {
        let mut buf = [0u16; 1024];
        let len = GetModuleFileNameW(0, buf.as_mut_ptr(), buf.len() as u32) as usize;
        if len == 0 || len >= buf.len() {
            return None;
        }
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
    }
}

#[derive(Clone, Serialize)]
pub struct BusProbeResult {
    pub name: &'static str,
    pub port: u16,
    pub reachable: bool,
    pub rtt_ms: Option<f32>,
    pub source_present: bool,
    pub bound_ok: bool,
    pub loss_pct: Option<f32>,
}

#[derive(Clone, Serialize)]
pub struct DiagnosticsReport {
    pub diagnosis_code: &'static str,
    pub recommendation_th: &'static str,
    pub recommendation_en: &'static str,
    pub loss_warning_threshold_pct: f32,
    pub sender_ip: String,
    pub sender_hostname: String,
    pub discovery_ok: bool,
    pub tcp_studio_ok: bool,
    pub tcp_port: u16,
    pub tcp_http_status: u16,
    pub tcp_rtt_ms: Option<f32>,
    pub bridge_listening: bool,
    pub bridge_port: u16,
    pub bridge_error: String,
    pub discovery_port: u16,
    pub discovery_error: String,
    pub obs_exe_path: String,
    pub network_profiles: Vec<serde_json::Value>,
    pub any_public_profile: bool,
    pub has_obs_udp_rule: bool,
    pub has_public_fw_rule: bool,
    pub firewall_risk: bool,
    pub studio_version: String,
    pub studio_link_type: String,
    pub studio_frame_ms: u32,
    pub studio_streaming: bool,
    pub buses: Vec<BusProbeResult>,
    pub dll_path: String,
    pub audio_source_count: usize,
    pub cam_source_count: usize,
}

#[derive(Clone, Deserialize, Serialize)]
struct DiagnosticHistory {
    enabled: bool,
    #[serde(default = "default_diagnostic_loss_threshold")]
    loss_warning_threshold_pct: f32,
    entries: Vec<DiagnosticHistoryEntry>,
}

#[derive(Clone, Deserialize, Serialize)]
struct DiagnosticHistoryEntry {
    checked_at_unix_secs: u64,
    diagnosis_code: String,
    tcp_studio_ok: bool,
    reachable_udp_ports: usize,
    total_udp_ports: usize,
}

static DIAGNOSTIC_HISTORY_LOCK: Mutex<()> = Mutex::new(());
static DIAGNOSTIC_HISTORY_ENABLED: OnceLock<AtomicBool> = OnceLock::new();
static DIAGNOSTIC_HISTORY_COUNT: OnceLock<AtomicUsize> = OnceLock::new();
static DIAGNOSTIC_LOSS_THRESHOLD_BITS: OnceLock<AtomicU32> = OnceLock::new();

fn default_diagnostic_loss_threshold() -> f32 {
    3.0
}

fn diagnostic_history_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|root| {
        PathBuf::from(root)
            .join("PulseLuneStudio")
            .join("diagnostics.json")
    })
}

static EVENT_TIMELINE: OnceLock<Mutex<crate::recovery::EventTimeline>> = OnceLock::new();

pub fn record_timeline_event(node: &'static str, category: &'static str, summary: &str) {
    let tl = EVENT_TIMELINE.get_or_init(|| Mutex::new(crate::recovery::EventTimeline::default()));
    if let Ok(mut guard) = tl.lock() {
        guard.record(uptime_ms(), node, category, summary);
    }
}

pub fn export_timeline_json() -> String {
    EVENT_TIMELINE
        .get()
        .and_then(|tl| tl.lock().ok())
        .map(|g| g.export_preview_json())
        .unwrap_or_else(|| "[]".to_string())
}

fn read_diagnostic_history() -> DiagnosticHistory {
    let Some(path) = diagnostic_history_path() else {
        return DiagnosticHistory {
            enabled: true,
            loss_warning_threshold_pct: default_diagnostic_loss_threshold(),
            entries: Vec::new(),
        };
    };
    let mut h: DiagnosticHistory = std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or(DiagnosticHistory {
            enabled: true,
            loss_warning_threshold_pct: default_diagnostic_loss_threshold(),
            entries: Vec::new(),
        });
    if !h.loss_warning_threshold_pct.is_finite() || h.loss_warning_threshold_pct < 0.0 {
        h.loss_warning_threshold_pct = default_diagnostic_loss_threshold();
    } else {
        h.loss_warning_threshold_pct = h.loss_warning_threshold_pct.min(50.0);
    }
    h
}

fn write_diagnostic_history(history: &DiagnosticHistory) -> bool {
    let Some(path) = diagnostic_history_path() else {
        return false;
    };
    let Some(parent) = path.parent() else {
        return false;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return false;
    }
    let Ok(bytes) = serde_json::to_vec_pretty(history) else {
        return false;
    };
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, bytes).is_err() {
        return false;
    }
    std::fs::rename(&tmp, &path).is_ok()
}

pub fn diagnostic_history_enabled() -> bool {
    DIAGNOSTIC_HISTORY_ENABLED
        .get_or_init(|| AtomicBool::new(read_diagnostic_history().enabled))
        .load(Ordering::Relaxed)
}

pub fn diagnostic_history_count() -> usize {
    DIAGNOSTIC_HISTORY_COUNT
        .get_or_init(|| AtomicUsize::new(read_diagnostic_history().entries.len()))
        .load(Ordering::Relaxed)
}

pub fn diagnostic_loss_warning_threshold() -> f32 {
    f32::from_bits(
        DIAGNOSTIC_LOSS_THRESHOLD_BITS
            .get_or_init(|| {
                AtomicU32::new(
                    read_diagnostic_history()
                        .loss_warning_threshold_pct
                        .to_bits(),
                )
            })
            .load(Ordering::Relaxed),
    )
}

pub fn set_diagnostic_loss_warning_threshold(val: f32) -> bool {
    let clamped = if val <= 0.0 { 0.0 } else { val.clamp(0.5, 50.0) };
    let Ok(_guard) = DIAGNOSTIC_HISTORY_LOCK.lock() else {
        return false;
    };
    let mut history = read_diagnostic_history();
    history.loss_warning_threshold_pct = clamped;
    if write_diagnostic_history(&history) {
        DIAGNOSTIC_LOSS_THRESHOLD_BITS
            .get_or_init(|| AtomicU32::new(clamped.to_bits()))
            .store(clamped.to_bits(), Ordering::Relaxed);
        true
    } else {
        false
    }
}

pub fn cycle_diagnostic_loss_warning_threshold() -> Option<f32> {
    let Ok(_guard) = DIAGNOSTIC_HISTORY_LOCK.lock() else {
        return None;
    };
    let mut history = read_diagnostic_history();
    let next = if history.loss_warning_threshold_pct == 3.0 {
        1.0
    } else if history.loss_warning_threshold_pct == 1.0 {
        5.0
    } else if history.loss_warning_threshold_pct == 5.0 {
        0.0
    } else {
        3.0
    };
    history.loss_warning_threshold_pct = next;
    if write_diagnostic_history(&history) {
        DIAGNOSTIC_LOSS_THRESHOLD_BITS
            .get_or_init(|| AtomicU32::new(next.to_bits()))
            .store(next.to_bits(), Ordering::Relaxed);
        Some(next)
    } else {
        None
    }
}

fn format_utc_timestamp(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let seconds_in_day = unix_secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    if month <= 2 {
        year += 1;
    }
    let hour = seconds_in_day / 3_600;
    let minute = (seconds_in_day % 3_600) / 60;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

pub fn diagnostic_history_text(th: bool) -> String {
    let Ok(_guard) = DIAGNOSTIC_HISTORY_LOCK.lock() else {
        return if th {
            "อ่านประวัติไม่สำเร็จ"
        } else {
            "Could not read diagnostic history."
        }
        .to_string();
    };
    let history = read_diagnostic_history();
    if history.entries.is_empty() {
        return if th {
            "ยังไม่มีประวัติการตรวจระบบ"
        } else {
            "No diagnostic checks have been saved yet."
        }
        .to_string();
    }
    let mut text = if th {
        "ประวัติตรวจระบบล่าสุด (เก็บในเครื่อง)\r\n".to_string()
    } else {
        "Recent diagnostic history (stored locally)\r\n".to_string()
    };
    for entry in history.entries.iter().rev() {
        let status = diagnosis_label(&entry.diagnosis_code, th);
        text.push_str(&format!(
            "{} | {} | TCP {} | UDP {}/{}\r\n",
            format_utc_timestamp(entry.checked_at_unix_secs),
            status,
            if entry.tcp_studio_ok { "OK" } else { "FAIL" },
            entry.reachable_udp_ports,
            entry.total_udp_ports
        ));
    }
    text
}

pub fn set_diagnostic_history_enabled(enabled: bool) -> bool {
    let Ok(_guard) = DIAGNOSTIC_HISTORY_LOCK.lock() else {
        return false;
    };
    let mut history = read_diagnostic_history();
    history.enabled = enabled;
    if !enabled {
        history.entries.clear();
    }
    let saved = write_diagnostic_history(&history);
    if saved {
        DIAGNOSTIC_HISTORY_ENABLED
            .get_or_init(|| AtomicBool::new(enabled))
            .store(enabled, Ordering::Relaxed);
        if !enabled {
            DIAGNOSTIC_HISTORY_COUNT
                .get_or_init(|| AtomicUsize::new(0))
                .store(0, Ordering::Relaxed);
        }
    }
    saved
}

pub fn clear_diagnostic_history() -> bool {
    let Ok(_guard) = DIAGNOSTIC_HISTORY_LOCK.lock() else {
        return false;
    };
    let mut history = read_diagnostic_history();
    history.entries.clear();
    let saved = write_diagnostic_history(&history);
    if saved {
        DIAGNOSTIC_HISTORY_COUNT
            .get_or_init(|| AtomicUsize::new(0))
            .store(0, Ordering::Relaxed);
    }
    saved
}

pub fn record_diagnostic_history(report: &DiagnosticsReport) {
    let Ok(_guard) = DIAGNOSTIC_HISTORY_LOCK.lock() else {
        return;
    };
    let mut history = read_diagnostic_history();
    if !diagnostic_history_enabled() || !history.enabled {
        return;
    }
    history.entries.push(DiagnosticHistoryEntry {
        checked_at_unix_secs: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        diagnosis_code: report.diagnosis_code.to_string(),
        tcp_studio_ok: report.tcp_studio_ok,
        reachable_udp_ports: report.buses.iter().filter(|bus| bus.reachable).count(),
        total_udp_ports: report.buses.len(),
    });
    if history.entries.len() > 20 {
        history.entries.drain(..history.entries.len() - 20);
    }
    if write_diagnostic_history(&history) {
        DIAGNOSTIC_HISTORY_COUNT
            .get_or_init(|| AtomicUsize::new(history.entries.len()))
            .store(history.entries.len(), Ordering::Relaxed);
    }
}

fn diagnosis_recommendation(code: &str) -> (&'static str, &'static str) {
    match code {
        "sender_offline" => (
            "ไม่พบ PulseLune Studio: ตรวจว่าเปิดอยู่ทั้งสองเครื่องและอยู่เครือข่ายเดียวกัน",
            "PulseLune Studio was not found. Check that it is running on the other PC and both PCs share a network.",
        ),
        "firewall_udp" => (
            "พบเครื่องแล้วแต่ UDP ไม่ตอบ: ตรวจ Windows Firewall และกฎพอร์ต PulseLune (48300-48309) บน Gaming PC",
            "The PC was found but UDP did not respond. Check Windows Firewall and PulseLune UDP rules (48300-48309) on the Gaming PC.",
        ),
        "no_sources" => (
            "เครือข่ายตอบสนอง แต่ยังไม่มี PulseLune Source ใน OBS: ใช้ Auto-Setup แล้วตรวจซ้ำ",
            "The network responded, but OBS has no PulseLune sources. Run Auto-Setup, then test again.",
        ),
        "ok" => (
            "การเชื่อมต่อหลักผ่านแล้ว หากยังไม่มีเสียง ให้ตรวจระดับเสียงและสถานะ Source ใน OBS",
            "Core connectivity passed. If audio is still missing, check source levels and source status in OBS.",
        ),
        "quality_warning" => (
            "พบ packet loss สูงกว่าเกณฑ์: ตรวจคุณภาพ Wi-Fi/สาย LAN และลองใช้สาย LAN หรือเปิด FEC",
            "Packet loss exceeded the warning threshold. Check Wi-Fi/LAN quality, try wired LAN, or enable FEC.",
        ),
        _ => (
            "เชื่อมต่อได้บางส่วน: ตรวจพอร์ตที่ไม่ผ่าน และยืนยันว่า Source ที่ใช้อยู่ถูกเปิดใน OBS",
            "Connectivity is partial. Check the failed ports and confirm the sources you use are enabled in OBS.",
        ),
    }
}

pub fn diagnosis_label(code: &str, th: bool) -> &'static str {
    match (code, th) {
        ("sender_offline", true) => "ไม่พบเครื่องส่ง",
        ("sender_offline", false) => "Sender not found",
        ("firewall_udp", true) => "UDP ไม่ตอบสนอง",
        ("firewall_udp", false) => "UDP not responding",
        ("no_sources", true) => "ยังไม่มี OBS Source",
        ("no_sources", false) => "No OBS sources",
        ("quality_warning", true) => "Packet Loss สูง",
        ("quality_warning", false) => "High packet loss",
        ("ok", true) => "เชื่อมต่อปกติ",
        ("ok", false) => "Connected",
        (_, true) => "เชื่อมต่อได้บางส่วน",
        (_, false) => "Partial connection",
    }
}

/// Active burst LAN discovery if no sender was seen in the last 6 seconds.
/// Binds with `SO_REUSEADDR` on port 48309 (or receives unicast replies from sender) so beacons never get missed.
fn ensure_sender_discovery() -> DiscoveredSender {
    let manual = get_manual_sender_ip();
    let mut cur = get_discovered_sender();
    let now = uptime_ms();
    if !manual.is_empty() {
        cur.ip = manual;
        if cur.hostname.is_empty() {
            cur.hostname = "Manual IP".to_string();
        }
        return cur;
    }
    if !cur.ip.is_empty() && cur.last_seen_ms > 0 && now.saturating_sub(cur.last_seen_ms) < 6000 {
        return cur;
    }

    let sock_opt = bind_discovery_udp_reuse(DEFAULT_DISCOVERY_PORT)
        .or_else(|| UdpSocket::bind("0.0.0.0:0").ok());
    if let Some(sock) = sock_opt {
        disable_udp_connreset(&sock);
        let _ = sock.set_broadcast(true);
        let _ = sock.set_read_timeout(Some(Duration::from_millis(80)));
        let host = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "OBS-PC".to_string());
        let link = detect_obs_link_type();
        let lan_ip = detect_obs_lan_ip();
        let targets = discovery_broadcast_targets(&lan_ip, DEFAULT_DISCOVERY_PORT);
        let beacon = encode_discovery_beacon_v2(
            "obs",
            &host,
            DEFAULT_GAME_PORT,
            DEFAULT_CHAT_PORT,
            DEFAULT_MIC_PORT,
            DEFAULT_WEB_PORT,
            DEFAULT_MUSIC_PORT,
            DEFAULT_RETURN_PORT,
            link,
        );
        for addr in &targets {
            let _ = sock.send_to(&beacon, addr);
        }
        let deadline = Instant::now() + Duration::from_millis(450);
        let mut rx = [0u8; 256];
        while Instant::now() < deadline {
            match sock.recv_from(&mut rx) {
                Ok((n, src)) => {
                    if let Some(b) = decode_discovery_beacon(&rx[..n]) {
                        if b.role == "sender" {
                            record_discovered_sender(
                                src.ip().to_string(),
                                b.hostname,
                                b.game_port,
                                b.chat_port,
                                b.music_port,
                                b.mic_port,
                                b.return_port,
                                b.web_port,
                                b.link_type,
                            );
                            break;
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                Err(_) => continue,
            }
        }
    }

    get_discovered_sender()
}

pub(crate) fn probe_udp_port_rtt(ip: &str, port: u16) -> Option<f32> {
    if ip.is_empty() {
        return None;
    }
    let addr: SocketAddr = format!("{ip}:{port}").to_socket_addrs().ok()?.next()?;
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    disable_udp_connreset(&sock);
    let _ = sock.set_read_timeout(Some(Duration::from_millis(180)));

    // Try up to 2 quick non-intrusive probes (bus_id 0xFE = diagnostic ping, never hijacks live OBS peer!)
    let mut rx = [0u8; 64];
    for _ in 0..2 {
        let t0 = Instant::now();
        let ts_us = uptime_ms() * 1000 + (t0.elapsed().as_micros() as u64);
        let flags = if is_obs_on_wifi() { HELLO_FLAG_WIFI } else { 0 };
        let pkt = encode_hello_with_flags(0xFE, flags, ts_us);
        if sock.send_to(&pkt, addr).is_err() {
            return None;
        }
        let deadline = Instant::now() + Duration::from_millis(220);
        while Instant::now() < deadline {
            match sock.recv_from(&mut rx) {
                Ok((n, src)) => {
                    if src.ip() != addr.ip() {
                        continue;
                    }
                    if let Some((_bus, echoed)) = decode_pong(&rx[..n]) {
                        if echoed == ts_us {
                            let rtt = (t0.elapsed().as_micros() as f32) / 1000.0;
                            return Some((rtt * 100.0).round() / 100.0);
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                Err(_) => break,
            }
        }
    }
    None
}

fn query_obs_windows_firewall() -> (Vec<serde_json::Value>, bool, bool, bool) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let ps = "$p = @(Get-NetConnectionProfile | Where-Object { $_.IPv4Connectivity -ne 'Disconnected' } | ForEach-Object { @{name=$_.Name; alias=$_.InterfaceAlias; category=[string]$_.NetworkCategory} }); \
                  $r = @(Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like 'PulseLune*' -and $_.Enabled -eq 'True' -and $_.Direction -eq 'Inbound' } | ForEach-Object { $af=$_ | Get-NetFirewallApplicationFilter; $pf=$_ | Get-NetFirewallPortFilter; @{name=$_.DisplayName; profile=[string]$_.Profile; action=[string]$_.Action; proto=[string]$pf.Protocol; prog=[string]$af.Program} }); \
                  @{profiles=$p; rules=$r} | ConvertTo-Json -Compress -Depth 3";
        if let Ok(out) = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if out.status.success() {
                if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
                    let profiles = v["profiles"].as_array().cloned().unwrap_or_default();
                    let rules = v["rules"].as_array().cloned().unwrap_or_default();
                    let any_public = profiles
                        .iter()
                        .any(|p| p["category"].as_str().is_some_and(|c| c.eq_ignore_ascii_case("Public")));
                    let has_public_rule = rules.iter().any(|r| {
                        r["action"].as_str() == Some("Allow")
                            && r["profile"].as_str().is_some_and(|pr| {
                                pr.contains("Public") || pr.eq_ignore_ascii_case("Any")
                            })
                    });
                    let has_obs_udp = rules.iter().any(|r| {
                        r["action"].as_str() == Some("Allow")
                            && r["proto"].as_str().is_some_and(|pr| pr.eq_ignore_ascii_case("UDP"))
                            && r["prog"].as_str().is_some_and(|pg| pg.to_ascii_lowercase().contains("obs64.exe"))
                    });
                    let risk = rules.is_empty() || (any_public && !has_public_rule) || !has_obs_udp;
                    return (profiles, any_public, has_obs_udp, has_public_rule || !risk);
                }
            }
        }
    }
    (Vec::new(), false, false, false)
}

fn probe_tcp_studio(ip: &str, port: u16) -> (bool, u16, Option<f32>, String, String, u32, bool) {
    if ip.is_empty() {
        return (false, 0, None, String::new(), String::new(), 0, false);
    }
    let Some(addr) = format!("{ip}:{port}")
        .to_socket_addrs()
        .ok()
        .and_then(|mut it| it.next())
    else {
        return (false, 0, None, String::new(), String::new(), 0, false);
    };
    let t0 = Instant::now();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(700)) else {
        return (false, 0, None, String::new(), String::new(), 0, false);
    };
    let rtt = ((t0.elapsed().as_micros() as f32) / 1000.0 * 100.0).round() / 100.0;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
    let req = format!("GET /api/state HTTP/1.1\r\nHost: {ip}:{port}\r\nConnection: close\r\n\r\n");
    if stream.write_all(req.as_bytes()).is_err() {
        return (false, 0, Some(rtt), String::new(), String::new(), 0, false);
    }
    let mut raw = Vec::with_capacity(8192);
    let mut buf = [0u8; 2048];
    while raw.len() < 65_536 {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => raw.extend_from_slice(&buf[..n]),
            Err(_) => break,
        }
    }
    let txt = String::from_utf8_lossy(&raw);
    let status_code = txt
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|c| c.parse::<u16>().ok())
        .unwrap_or(0);
    let http_ok = status_code == 200;
    let body = txt.split("\r\n\r\n").nth(1).unwrap_or("");
    if http_ok {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
            let ver = v
                .get("version")
                .or_else(|| v.get("app_version"))
                .and_then(|x| x.as_str())
                .map(|s| {
                    if s.starts_with('v') {
                        s.to_string()
                    } else {
                        format!("v{s}")
                    }
                })
                .unwrap_or_default();
            let link = v
                .get("companion")
                .and_then(|c| c.get("detected_link_type"))
                .or_else(|| v.get("config").and_then(|c| c.get("network_mode")))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            let fms = v
                .get("config")
                .and_then(|c| c.get("frame_ms"))
                .and_then(|x| x.as_u64())
                .unwrap_or(0) as u32;
            let streaming = v
                .get("streaming")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
            return (true, status_code, Some(rtt), ver, link, fms, streaming);
        }
    }
    (http_ok, status_code, Some(rtt), String::new(), String::new(), 0, false)
}

pub fn run_diagnostics() -> DiagnosticsReport {
    let mut sender = ensure_sender_discovery();
    // Same-PC convenience fallback: if no LAN beacon seen, probe localhost :48380 to detect local Studio!
    let mut discovery_ok = !sender.ip.is_empty();
    let probe_ip = if !sender.ip.is_empty() {
        sender.ip.clone()
    } else {
        "127.0.0.1".to_string()
    };

    let (tcp_ok, tcp_http_status, tcp_rtt_ms, studio_version, studio_link_type, studio_frame_ms, studio_streaming) =
        probe_tcp_studio(&probe_ip, sender.web_port);

    if !discovery_ok && (tcp_ok || tcp_http_status == 403) {
        sender.ip = "127.0.0.1".to_string();
        if sender.hostname.is_empty() {
            sender.hostname = "This PC (Localhost)".to_string();
        }
        discovery_ok = true;
    }

    let (network_profiles, any_public_profile, has_obs_udp_rule, fw_ok) = query_obs_windows_firewall();
    let has_public_fw_rule = fw_ok && !any_public_profile || (any_public_profile && fw_ok);
    let firewall_risk = any_public_profile && !fw_ok || !has_obs_udp_rule;
    let bridge = crate::control_bridge::bridge_ui_snapshot();
    let disc_err = get_discovery_error();

    let (audio_snaps, cam_snaps) = snapshot_sources();
    let return_snaps = snapshot_return_filters();
    let targets = [
        ("Game Bus", sender.game_port),
        ("Chat Bus", sender.chat_port),
        ("Music / VOD", sender.music_port),
        ("Gaming PC Mic", sender.mic_port),
        ("Audio Return", sender.return_port),
    ];

    let mut buses = Vec::with_capacity(5);
    let mut udp_ok_count = 0usize;
    let mut game_bus_ok = false;

    for (name, port) in targets {
        let is_return = port == sender.return_port;
        let matched = audio_snaps.iter().find(|s| s.port == port);
        let ret_matched = if is_return {
            return_snaps.iter().find(|s| s.port == port)
        } else {
            None
        };
        let source_present = matched.is_some() || ret_matched.is_some();
        let bound_ok = matched.map(|s| s.bound_ok).unwrap_or(false)
            || ret_matched.map(|r| r.active || r.port == port).unwrap_or(false);

        // Reuse live RTT if active source already measured a fresh pong (<5s); else run direct probe.
        let rtt = matched.and_then(|s| s.rtt_ms).or_else(|| {
            if discovery_ok {
                probe_udp_port_rtt(&sender.ip, port)
            } else {
                None
            }
        });
        let reachable = rtt.is_some()
            || matched.map(|s| s.active).unwrap_or(false)
            || ret_matched.map(|r| r.active).unwrap_or(false);
        if reachable {
            udp_ok_count += 1;
            if port == sender.game_port {
                game_bus_ok = true;
            }
        }
        buses.push(BusProbeResult {
            name,
            port,
            reachable,
            rtt_ms: rtt,
            source_present,
            bound_ok,
            loss_pct: matched.and_then(|source| {
                (source.packets_received + source.packets_lost >= 100).then_some(source.loss_pct)
            }),
        });
    }

    let loss_warning_threshold_pct = diagnostic_loss_warning_threshold();
    let excessive_loss = loss_warning_threshold_pct > 0.0
        && audio_snaps.iter().any(|source| {
            source.packets_received + source.packets_lost >= 100
                && source.loss_pct >= loss_warning_threshold_pct
        });
    let diagnosis_code = if !discovery_ok && !tcp_ok {
        "sender_offline"
    } else if tcp_ok && udp_ok_count == 0 {
        "firewall_udp"
    } else if audio_snaps.is_empty() && cam_snaps.is_empty() {
        "no_sources"
    } else if tcp_ok && game_bus_ok && udp_ok_count >= 4 && excessive_loss {
        "quality_warning"
    } else if tcp_ok && game_bus_ok && udp_ok_count >= 4 {
        "ok"
    } else {
        "partial"
    };

    let (recommendation_th, recommendation_en) = diagnosis_recommendation(diagnosis_code);

    DiagnosticsReport {
        diagnosis_code,
        recommendation_th,
        recommendation_en,
        loss_warning_threshold_pct,
        sender_ip: sender.ip,
        sender_hostname: sender.hostname,
        discovery_ok,
        tcp_studio_ok: tcp_ok,
        tcp_port: sender.web_port,
        tcp_http_status,
        tcp_rtt_ms,
        bridge_listening: bridge.listening,
        bridge_port: bridge.port,
        bridge_error: bridge.last_error,
        discovery_port: DEFAULT_DISCOVERY_PORT,
        discovery_error: disc_err,
        obs_exe_path: host_exe_path().map(|p| p.display().to_string()).unwrap_or_default(),
        network_profiles,
        any_public_profile,
        has_obs_udp_rule,
        has_public_fw_rule,
        firewall_risk,
        studio_version,
        studio_link_type,
        studio_frame_ms,
        studio_streaming,
        buses,
        dll_path: current_dll_path()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        audio_source_count: audio_snaps.len(),
        cam_source_count: cam_snaps.len(),
    }
}

#[cfg(test)]
mod diagnostics_tests {
    use super::{diagnosis_recommendation, format_utc_timestamp};

    #[test]
    fn recommendations_cover_each_diagnosis_and_are_bilingual() {
        for code in [
            "sender_offline",
            "firewall_udp",
            "no_sources",
            "ok",
            "quality_warning",
            "partial",
        ] {
            let (th, en) = diagnosis_recommendation(code);
            assert!(!th.is_empty(), "missing Thai recommendation for {code}");
            assert!(!en.is_empty(), "missing English recommendation for {code}");
        }
        assert!(diagnosis_recommendation("ok").0.contains("ผ่านแล้ว"));
        assert!(diagnosis_recommendation("firewall_udp")
            .1
            .contains("Firewall"));
        assert!(diagnosis_recommendation("quality_warning")
            .1
            .contains("FEC"));
    }

    #[test]
    fn history_timestamp_format_is_utc_and_handles_leap_years() {
        assert_eq!(format_utc_timestamp(0), "1970-01-01 00:00 UTC");
        assert_eq!(format_utc_timestamp(951_782_400), "2000-02-29 00:00 UTC");
    }
}
