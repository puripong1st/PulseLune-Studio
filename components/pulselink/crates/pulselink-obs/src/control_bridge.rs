//! Lightweight, zero-idle-CPU TCP+JSON control bridge inside `pulselune-obs.dll`.
//!
//! - Single blocking `TcpListener` thread on `0.0.0.0:48286` (no polling, no HTTP/WebView).
//! - Pairing: one-time 6-digit CSPRNG PIN (120 s TTL) shown in `OBS -> Tools -> PulseLune Settings`,
//!   or instant `auto_pair_local` strictly from loopback (`127.0.0.1` / `::1`).
//! - Auth: constant-time persistent bearer token check + request-ID dedup ring + 15 s TTL.
//! - Safety: `record_stop`, `live_start`, `live_stop` enforce `confirmed: true`; `panic_brb`
//!   always succeeds in one tap (ensures `PulseLune BRB` scene + mutes OBS audio inputs).

use pulselink_proto::{DEFAULT_OBS_BRIDGE_PORT, PANIC_BRB_SCENE_NAME};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows_sys::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};

const MAX_LINE_BYTES: usize = 16 * 1024;
const PIN_TTL_MS: u64 = 120_000;
const PIN_LOCKOUT_MS: u64 = 30_000;
const MAX_PIN_ATTEMPTS: u32 = 5;
const CMD_TTL_MS: u64 = 15_000;
const MAX_REQ_IDS: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BridgeStatusSnapshot {
    pub obs_connected: bool,
    pub plugin_version: String,
    pub current_scene: String,
    pub scenes: Vec<String>,
    pub brb_scene_exists: bool,
    pub recording: bool,
    pub streaming: bool,
    pub replay_active: bool,
    #[serde(default)]
    pub moonlight_found: bool,
    #[serde(default)]
    pub moonlight_video_possible: bool,
    #[serde(default)]
    pub moonlight_needs_stop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoSetupOutcome {
    pub created: Vec<String>,
    pub skipped: Vec<String>,
    pub brb_created: bool,
    pub vod_track2_excluded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanicOutcome {
    pub brb_scene: String,
    pub brb_created: bool,
    pub switched_to_brb: bool,
    pub muted_sources: usize,
}

pub trait BridgeBackend: Send + Sync + 'static {
    fn status(&self) -> BridgeStatusSnapshot;
    fn stop_moonlight(&self) -> Result<(usize, usize), String>;
    fn switch_scene(&self, scene: &str) -> Result<String, String>;
    fn panic_brb(&self, brb_name: &str) -> Result<PanicOutcome, String>;
    fn mute_audio_sources(&self, muted: bool) -> Result<usize, String>;
    fn recording_set(&self, active: bool) -> Result<bool, String>;
    fn streaming_set(&self, active: bool) -> Result<bool, String>;
    fn replay_save(&self) -> Result<String, String>;
    fn replay_start(&self) -> Result<bool, String>;
    fn auto_setup(
        &self,
        include_music: bool,
        include_cam: bool,
        vod_exclude_track2: bool,
    ) -> Result<AutoSetupOutcome, String>;
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct PersistedBridgeAuth {
    token: String,
    paired_sender: String,
    paired_at_ms: u64,
}

#[derive(Debug, Clone)]
struct PinChallenge {
    pin: String,
    expires_at_ms: u64,
    used: bool,
    failed_attempts: u32,
}

struct BridgeState {
    auth: Option<PersistedBridgeAuth>,
    pin: Option<PinChallenge>,
    pin_lockout_until_ms: u64,
    seen_order: VecDeque<String>,
    seen_set: HashSet<String>,
    auth_path: Option<PathBuf>,
}

#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_data_in: *const DataBlob,
        sz_data_descr: *const u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut std::ffi::c_void,
        p_prompt_struct: *mut std::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
    fn CryptUnprotectData(
        p_data_in: *const DataBlob,
        ppsz_data_descr: *mut *mut u16,
        p_optional_entropy: *const DataBlob,
        pv_reserved: *mut std::ffi::c_void,
        p_prompt_struct: *mut std::ffi::c_void,
        dw_flags: u32,
        p_data_out: *mut DataBlob,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(hmem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
}

const DPAPI_PREFIX: &[u8] = b"PLDP1:";

fn dpapi_protect(plain: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let mut inp = DataBlob {
            cb_data: plain.len() as u32,
            pb_data: plain.as_ptr() as *mut u8,
        };
        let mut out = DataBlob { cb_data: 0, pb_data: std::ptr::null_mut() };
        if CryptProtectData(&mut inp, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0x01, &mut out) == 0 {
            return None;
        }
        let slice = std::slice::from_raw_parts(out.pb_data, out.cb_data as usize);
        let mut buf = Vec::with_capacity(DPAPI_PREFIX.len() + slice.len());
        buf.extend_from_slice(DPAPI_PREFIX);
        buf.extend_from_slice(slice);
        let _ = LocalFree(out.pb_data as *mut std::ffi::c_void);
        Some(buf)
    }
}

fn dpapi_unprotect(data: &[u8]) -> Option<Vec<u8>> {
    let body = data.strip_prefix(DPAPI_PREFIX)?;
    unsafe {
        let mut inp = DataBlob {
            cb_data: body.len() as u32,
            pb_data: body.as_ptr() as *mut u8,
        };
        let mut out = DataBlob { cb_data: 0, pb_data: std::ptr::null_mut() };
        if CryptUnprotectData(&mut inp, std::ptr::null_mut(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), 0x01, &mut out) == 0 {
            return None;
        }
        let plain = std::slice::from_raw_parts(out.pb_data, out.cb_data as usize).to_vec();
        let _ = LocalFree(out.pb_data as *mut std::ffi::c_void);
        Some(plain)
    }
}

impl BridgeState {
    fn load(path: Option<PathBuf>) -> Self {
        let mut needs_upgrade = false;
        let auth = path.as_ref().and_then(|p| {
            let bytes = std::fs::read(p).ok()?;
            let json_bytes = if bytes.starts_with(DPAPI_PREFIX) {
                dpapi_unprotect(&bytes)?
            } else {
                needs_upgrade = true;
                bytes
            };
            let a: PersistedBridgeAuth = serde_json::from_slice(&json_bytes).ok()?;
            if a.token.len() >= 32 { Some(a) } else { None }
        });
        let st = Self {
            auth,
            pin: None,
            pin_lockout_until_ms: 0,
            seen_order: VecDeque::new(),
            seen_set: HashSet::new(),
            auth_path: path,
        };
        if needs_upgrade && st.auth.is_some() {
            st.save_auth();
        }
        st
    }

    fn save_auth(&self) {
        let Some(path) = &self.auth_path else { return };
        if let Some(auth) = &self.auth {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_vec_pretty(auth) {
                let payload = match dpapi_protect(&json) {
                    Some(enc) => enc,
                    None => {
                        eprintln!("[PulseLune] DPAPI protect failed for obs_bridge.json");
                        json
                    }
                };
                let tmp = path.with_extension("json.tmp");
                if let Err(e) = std::fs::write(&tmp, &payload).and_then(|_| std::fs::rename(&tmp, path)) {
                    eprintln!("[PulseLune] Failed to persist obs_bridge.json: {e}");
                }
            }
        } else {
            let _ = std::fs::remove_file(path);
        }
    }

    fn active_pin_unexpired(&mut self, now_ms: u64) -> Option<String> {
        let valid = self
            .pin
            .as_ref()
            .is_some_and(|p| !p.used && now_ms <= p.expires_at_ms);
        if valid {
            self.pin.as_ref().map(|p| p.pin.clone())
        } else {
            self.pin = None;
            None
        }
    }

    fn start_pin(&mut self, now_ms: u64) -> Result<String, String> {
        let pin = gen_pin()?;
        self.pin_lockout_until_ms = 0;
        self.pin = Some(PinChallenge {
            pin: pin.clone(),
            expires_at_ms: now_ms + PIN_TTL_MS,
            used: false,
            failed_attempts: 0,
        });
        Ok(pin)
    }

    fn issue_token(&mut self, sender_name: &str, now_ms: u64) -> Result<String, String> {
        let token = gen_token()?;
        let clean: String = if sender_name.trim().is_empty() {
            "PulseLune Sender".into()
        } else {
            sender_name.trim().chars().take(48).collect()
        };
        self.auth = Some(PersistedBridgeAuth {
            token: token.clone(),
            paired_sender: clean,
            paired_at_ms: now_ms,
        });
        self.save_auth();
        Ok(token)
    }

    fn check_token(&self, token: &str) -> bool {
        self.auth
            .as_ref()
            .is_some_and(|a| !token.is_empty() && constant_time_eq(a.token.as_bytes(), token.as_bytes()))
    }

    fn check_and_record_req(&mut self, req_id: &str, issued_at_ms: u64, now_ms: u64) -> Result<(), String> {
        let trimmed = req_id.trim();
        if trimmed.is_empty() || trimmed.len() > 80 {
            return Err("Invalid or missing request_id".into());
        }
        if self.seen_set.contains(trimmed) {
            return Err("Duplicate request_id ignored".into());
        }
        if issued_at_ms == 0 {
            return Err("Command expired or invalid timestamp (missing issued_at_ms)".into());
        }
        let skew = now_ms.abs_diff(issued_at_ms);
        if skew > CMD_TTL_MS {
            return Err(format!(
                "Clock skew detected ({} s difference between Gaming PC and OBS PC; server_time_ms={now_ms})",
                skew / 1000
            ));
        }
        if self.seen_order.len() >= MAX_REQ_IDS {
            if let Some(old) = self.seen_order.pop_front() {
                self.seen_set.remove(&old);
            }
        }
        self.seen_order.push_back(trimmed.to_string());
        self.seen_set.insert(trimmed.to_string());
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
struct BridgeRequest {
    op: String,
    #[serde(default)]
    token: String,
    #[serde(default)]
    pin: String,
    #[serde(default)]
    sender_name: String,
    #[serde(default)]
    request_id: String,
    #[serde(default)]
    issued_at_ms: u64,
    #[serde(default)]
    scene: String,
    #[serde(default)]
    confirmed: bool,
    #[serde(default)]
    muted: bool,
    #[serde(default = "yes")]
    include_music: bool,
    #[serde(default = "yes")]
    include_cam: bool,
    #[serde(default = "yes")]
    vod_exclude_track2: bool,
    #[serde(default)]
    launch_kind: String,
    #[serde(default)]
    launch_target: String,
    #[serde(default)]
    bench_duration_ms: u64,
    #[serde(default)]
    bench_session_id: u32,
}

#[derive(Default)]
struct BenchSinkState {
    stop: Arc<AtomicBool>,
    running: bool,
    udp_port: u16,
    packets_rx: u64,
    bytes_rx: u64,
    ooo_packets: u64,
    max_burst_loss: u32,
    lost_packets: u64,
    jitter_us: u32,
    duration_ms: u64,
}

fn bench_sink_slot() -> &'static Mutex<BenchSinkState> {
    static SLOT: OnceLock<Mutex<BenchSinkState>> = OnceLock::new();
    SLOT.get_or_init(|| Mutex::new(BenchSinkState::default()))
}

fn start_udp_bench_sink(duration_ms: u64, initial_session_prefix: u32) -> Result<serde_json::Value, String> {
    let clamped_ms = duration_ms.clamp(1000, 60_000);
    {
        let mut st = bench_sink_slot().lock().unwrap_or_else(|e| e.into_inner());
        if st.running {
            st.stop.store(true, Ordering::Release);
        }
        *st = BenchSinkState {
            stop: Arc::new(AtomicBool::new(false)),
            running: true,
            ..Default::default()
        };
    }
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind failed: {e}"))?;
    // 4 MB RCVBUF supports up to 200 Mbps stepped UDP sweeps without artificial socket drops.
    pulselink_proto::tune_video_udp_socket(&sock, 256 * 1024, 4 * 1024 * 1024);
    sock.set_read_timeout(Some(Duration::from_millis(60))).ok();
    let port = sock.local_addr().map_err(|e| e.to_string())?.port();
    let stop_flag = {
        let mut st = bench_sink_slot().lock().unwrap_or_else(|e| e.into_inner());
        st.udp_port = port;
        st.stop.clone()
    };
    let run_prefix = initial_session_prefix >> 8;
    let wifi = pulselink_proto::win_rt::query_wifi_link_info();
    thread::Builder::new()
        .name("pulselune-net-bench-rx".into())
        .spawn(move || {
            let mut buf = [0u8; 2048];
            let deadline = Instant::now() + Duration::from_millis(clamped_ms + 3000);
            let mut cur_session: u32 = 0;
            let mut first_rx: Option<Instant> = None;
            let mut last_rx: Option<Instant> = None;
            let mut expected_seq: u32 = 0;
            let mut max_seq: u32 = 0;
            let mut seen_any = false;
            let mut seen_bitmap: u64 = 0;
            let mut pkt_rx: u64 = 0;
            let mut bytes_rx: u64 = 0;
            let mut ooo: u64 = 0;
            let mut lost: u64 = 0;
            let mut max_burst: u32 = 0;
            let mut last_gap: Option<f64> = None;
            let mut jitter_us: f64 = 0.0;
            let commit = |sid: u32, rx: u64, b: u64, l: u64, o: u64, mb: u32, j: u32, a: Option<Instant>, z: Option<Instant>, running: bool| {
                let dur_ms = match (a, z) {
                    (Some(x), Some(y)) => y.duration_since(x).as_millis() as u64,
                    _ => 0,
                };
                if let Ok(mut st) = bench_sink_slot().lock() {
                    if st.udp_port == port {
                        st.running = running;
                        let _ = sid;
                        st.packets_rx = rx;
                        st.bytes_rx = b;
                        st.ooo_packets = o;
                        st.lost_packets = l;
                        st.max_burst_loss = mb;
                        st.jitter_us = j;
                        st.duration_ms = dur_ms;
                    }
                }
            };
            while !stop_flag.load(Ordering::Acquire) && Instant::now() < deadline {
                match sock.recv_from(&mut buf) {
                    Ok((n, src)) if n >= pulselink_proto::NET_BENCH_HEADER_SIZE => {
                        let Some(hdr) = pulselink_proto::NetBenchHeader::decode(&buf[..n]) else {
                            continue;
                        };
                        if run_prefix != 0 && (hdr.session_id >> 8) != run_prefix {
                            continue;
                        }
                        let now = Instant::now();
                        match hdr.kind {
                            pulselink_proto::BENCH_KIND_PING => {
                                let pong = pulselink_proto::NetBenchHeader {
                                    kind: pulselink_proto::BENCH_KIND_PONG,
                                    session_id: hdr.session_id,
                                    seq: hdr.seq,
                                    ts_us: hdr.ts_us,
                                    payload_len: 0,
                                };
                                let _ = sock.send_to(&pong.encode(), src);
                            }
                            pulselink_proto::BENCH_KIND_DATA => {
                                if hdr.session_id != cur_session {
                                    cur_session = hdr.session_id;
                                    first_rx = None;
                                    last_rx = None;
                                    expected_seq = 0;
                                    max_seq = 0;
                                    seen_any = false;
                                    seen_bitmap = 0;
                                    pkt_rx = 0;
                                    bytes_rx = 0;
                                    ooo = 0;
                                    lost = 0;
                                    max_burst = 0;
                                    last_gap = None;
                                    jitter_us = 0.0;
                                }
                                if first_rx.is_none() { first_rx = Some(now); }
                                if let Some(prev) = last_rx {
                                    let gap = now.duration_since(prev).as_micros() as f64;
                                    if let Some(pg) = last_gap {
                                        let d = (gap - pg).abs().min(50_000.0);
                                        jitter_us += (d - jitter_us) / 16.0;
                                    }
                                    last_gap = Some(gap);
                                }
                                last_rx = Some(now);
                                bytes_rx += n as u64;
                                if !seen_any {
                                    seen_any = true;
                                    pkt_rx = 1;
                                    expected_seq = hdr.seq.wrapping_add(1);
                                    max_seq = hdr.seq;
                                    seen_bitmap = 1;
                                } else if hdr.seq == expected_seq {
                                    pkt_rx += 1;
                                    expected_seq = hdr.seq.wrapping_add(1);
                                    max_seq = hdr.seq;
                                    seen_bitmap = (seen_bitmap << 1) | 1;
                                } else if (hdr.seq.wrapping_sub(max_seq) as i32) > 0 {
                                    let gap = hdr.seq.wrapping_sub(expected_seq);
                                    pkt_rx += 1;
                                    lost += gap as u64;
                                    if gap > max_burst { max_burst = gap; }
                                    let shift = (gap + 1).min(63);
                                    seen_bitmap = if shift >= 63 { 1 } else { (seen_bitmap << shift) | 1 };
                                    max_seq = hdr.seq;
                                    expected_seq = hdr.seq.wrapping_add(1);
                                } else {
                                    let behind = max_seq.wrapping_sub(hdr.seq);
                                    let is_dup = behind < 64 && ((seen_bitmap >> behind) & 1) != 0;
                                    if !is_dup {
                                        if behind < 64 {
                                            seen_bitmap |= 1u64 << behind;
                                        }
                                        pkt_rx += 1;
                                        ooo += 1;
                                        lost = lost.saturating_sub(1);
                                    }
                                }
                            }
                            pulselink_proto::BENCH_KIND_END => {
                                commit(cur_session, pkt_rx, bytes_rx, lost, ooo, max_burst, jitter_us as u32, first_rx, last_rx, true);
                                let ack = pulselink_proto::NetBenchHeader {
                                    kind: pulselink_proto::BENCH_KIND_PONG,
                                    session_id: hdr.session_id,
                                    seq: pkt_rx as u32,
                                    ts_us: bytes_rx,
                                    payload_len: 0,
                                };
                                let _ = sock.send_to(&ack.encode(), src);
                                // Single-step legacy callers (prefix == 0) exit on END; stepped sweeps stay open.
                                if run_prefix == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                    }
                    Ok(_) => continue,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock || e.kind() == std::io::ErrorKind::TimedOut => continue,
                    Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                    Err(_) => break,
                }
            }
            commit(cur_session, pkt_rx, bytes_rx, lost, ooo, max_burst, jitter_us as u32, first_rx, last_rx, false);
        })
        .map_err(|e| e.to_string())?;
    Ok(serde_json::json!({
        "ok": true,
        "udp_port": port,
        "obs_wifi": wifi.is_wifi,
        "obs_adapter": wifi.adapter_name,
        "obs_link_speed_mbps": wifi.link_speed_mbps,
        "obs_signal_pct": wifi.signal_pct,
    }))
}

pub(crate) fn export_obs_receiver_logs_json() -> serde_json::Value {
    let (audio, cam) = crate::telemetry::snapshot_sources();
    let mut log_lines: Vec<String> = Vec::new();
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = std::path::PathBuf::from(appdata).join("obs-studio").join("logs");
        if let Ok(rd) = std::fs::read_dir(dir) {
            let mut latest: Option<(std::time::SystemTime, std::path::PathBuf)> = None;
            for ent in rd.flatten() {
                let p = ent.path();
                if p.extension().and_then(|s| s.to_str()) == Some("txt") {
                    if let Ok(m) = ent.metadata() {
                        if let Ok(t) = m.modified() {
                            if latest.as_ref().is_none_or(|(lt, _)| t > *lt) {
                                latest = Some((t, p));
                            }
                        }
                    }
                }
            }
            if let Some((_, p)) = latest {
                if let Ok(raw) = std::fs::read_to_string(p) {
                    for line in raw.lines().filter(|l| {
                        l.contains("[PulseLune]")
                            || l.contains("output_frame:")
                            || l.contains("rendering_lag")
                            || l.contains("encoding_lag")
                            || l.contains("HEVC")
                    }) {
                        // Strip any user-profile prefix just in case.
                        let clean = if let Some(pos) = line.find("\\Users\\") {
                            let rest = &line[pos + 7..];
                            let sep = rest.find('\\').unwrap_or(rest.len());
                            format!("{}\\Users\\%USER%{}", &line[..pos], &rest[sep..])
                        } else {
                            line.to_string()
                        };
                        log_lines.push(clean);
                    }
                    if log_lines.len() > 250 {
                        let start = log_lines.len() - 250;
                        log_lines.drain(0..start);
                    }
                }
            }
        }
    }
    serde_json::json!({
        "ok": true,
        "plugin_version": crate::telemetry::PLUGIN_VERSION,
        "uptime_ms": crate::telemetry::uptime_ms(),
        "audio_sources": audio,
        "video_sources": cam,
        "timeline": crate::telemetry::export_timeline_json(),
        "obs_log_tail": log_lines,
    })
}

fn net_bench_status_json() -> serde_json::Value {
    let st = bench_sink_slot().lock().unwrap_or_else(|e| e.into_inner());
    let mbps = if st.duration_ms >= 50 {
        ((st.bytes_rx as f64 * 8.0) / (st.duration_ms as f64 / 1000.0) / 1_000_000.0 * 100.0).round() / 100.0
    } else {
        0.0
    };
    serde_json::json!({
        "ok": true,
        "running": st.running,
        "udp_port": st.udp_port,
        "packets_rx": st.packets_rx,
        "bytes_rx": st.bytes_rx,
        "lost_packets": st.lost_packets,
        "ooo_packets": st.ooo_packets,
        "max_burst_loss": st.max_burst_loss,
        "jitter_ms": ((st.jitter_us as f64 / 1000.0) * 100.0).round() / 100.0,
        "duration_ms": st.duration_ms,
        "throughput_mbps": mbps,
    })
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: *mut std::ffi::c_void,
        lp_operation: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show_cmd: i32,
    ) -> isize;
}

#[link(name = "user32")]
extern "system" {
    fn keybd_event(b_vk: u8, b_scan: u8, dw_flags: u32, dw_extra_info: usize);
}

const KEYEVENTF_KEYUP: u32 = 0x0002;
const SW_SHOWNORMAL: i32 = 1;

fn is_safe_http_url(url: &str) -> bool {
    let t = url.trim();
    if t.is_empty() || t.len() > 512 || t.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let low = t.to_ascii_lowercase();
    (low.starts_with("https://") && t.len() > 8) || (low.starts_with("http://") && t.len() > 7)
}

fn tap_vk(vk: u8) {
    unsafe {
        keybd_event(vk, 0, 0, 0);
        keybd_event(vk, 0, KEYEVENTF_KEYUP, 0);
    }
}

fn chord_vk(mods: &[u8], key: u8) {
    unsafe {
        for &m in mods {
            keybd_event(m, 0, 0, 0);
        }
        keybd_event(key, 0, 0, 0);
        keybd_event(key, 0, KEYEVENTF_KEYUP, 0);
        for &m in mods.iter().rev() {
            keybd_event(m, 0, KEYEVENTF_KEYUP, 0);
        }
    }
}

fn exec_sys_key(key: &str) -> Result<String, String> {
    match key {
        "media_play_pause" => { tap_vk(0xB3); Ok("Play/Pause sent".into()) }
        "media_next" => { tap_vk(0xB0); Ok("Next track sent".into()) }
        "media_prev" => { tap_vk(0xB1); Ok("Previous track sent".into()) }
        "media_mute" => { tap_vk(0xAD); Ok("Volume mute toggled".into()) }
        "show_desktop" => { chord_vk(&[0x5B], 0x44); Ok("Show Desktop toggled".into()) }
        "task_manager" => { chord_vk(&[0x11, 0x10], 0x1B); Ok("Task Manager opened".into()) }
        "screenshot" => { chord_vk(&[0x5B, 0x10], 0x53); Ok("Snipping overlay opened".into()) }
        "emoji_panel" => { chord_vk(&[0x5B], 0xBE); Ok("Emoji panel toggled".into()) }
        "clipboard_history" => { chord_vk(&[0x5B], 0x56); Ok("Clipboard history toggled".into()) }
        _ => Err("Unknown system action".into()),
    }
}

fn validate_launch_local(kind: &str, target: &str) -> Result<(), String> {
    let t = target.trim();
    if t.is_empty() || t.contains('\0') {
        return Err("Launch target is empty or invalid".into());
    }
    match kind {
        "url" => {
            if !is_safe_http_url(t) {
                return Err("Only http:// and https:// URLs are allowed".into());
            }
            Ok(())
        }
        "app" => {
            if !std::path::Path::new(t).is_file() {
                return Err("Configured executable or file does not exist".into());
            }
            Ok(())
        }
        "folder" => {
            if !std::path::Path::new(t).is_dir() {
                return Err("Configured folder does not exist".into());
            }
            Ok(())
        }
        "sys" => {
            if matches!(
                t,
                "media_play_pause"
                    | "media_next"
                    | "media_prev"
                    | "media_mute"
                    | "show_desktop"
                    | "task_manager"
                    | "screenshot"
                    | "emoji_panel"
                    | "clipboard_history"
            ) {
                Ok(())
            } else {
                Err("Unknown system action".into())
            }
        }
        _ => Err("Unsupported launch_kind".into()),
    }
}

fn launch_local_target(kind: &str, target: &str) -> Result<String, String> {
    let t = target.trim();
    validate_launch_local(kind, t)?;
    if kind == "sys" {
        return exec_sys_key(t);
    }
    let w_open: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();
    let w_target: Vec<u16> = t.encode_utf16().chain(std::iter::once(0)).collect();
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            w_open.as_ptr(),
            w_target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if rc <= 32 {
        return Err(format!("ShellExecuteW failed (code {rc})"));
    }
    Ok(match kind {
        "url" => "URL opened on OBS PC",
        "app" => "Application launched on OBS PC",
        "folder" => "Folder opened on OBS PC",
        _ => "Done",
    }
    .into())
}

fn yes() -> bool {
    true
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn csprng(out: &mut [u8]) -> Result<(), String> {
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            out.as_mut_ptr(),
            out.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status == 0 {
        Ok(())
    } else {
        Err(format!("BCryptGenRandom failed: 0x{status:08X}"))
    }
}

fn gen_pin() -> Result<String, String> {
    let mut b = [0u8; 4];
    // Rejection sampling eliminates modulo bias (4_294_000_000 is exact multiple of 1_000_000).
    loop {
        csprng(&mut b)?;
        let v = u32::from_le_bytes(b);
        if v < 4_294_000_000 {
            return Ok(format!("{:06}", v % 1_000_000));
        }
    }
}

fn gen_token() -> Result<String, String> {
    let mut b = [0u8; 32];
    csprng(&mut b)?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn default_auth_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)?;
    Some(base.join("PulseLuneStudio").join("obs_bridge.json"))
}

fn process_line(
    line: &str,
    peer_loopback: bool,
    state: &Arc<Mutex<BridgeState>>,
    backend: &Arc<dyn BridgeBackend>,
    now_ms: u64,
) -> serde_json::Value {
    let req: BridgeRequest = match serde_json::from_str(line) {
        Ok(r) => r,
        Err(e) => return serde_json::json!({"ok": false, "error": format!("Invalid JSON: {e}")}),
    };

    match req.op.as_str() {
        "hello" => {
            let st = state.lock().unwrap_or_else(|e| e.into_inner());
            serde_json::json!({
                "ok": true,
                "protocol": "pulselune-obs-bridge-v1",
                "paired": st.auth.is_some(),
                "plugin_version": crate::telemetry::PLUGIN_VERSION,
                "loopback_auto_pair": peer_loopback,
                "server_time_ms": now_ms,
            })
        }
        "auto_pair_local" => {
            if !peer_loopback {
                return serde_json::json!({"ok": false, "error": "Local auto-pair is only allowed from 127.0.0.1"});
            }
            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
            match st.issue_token(&req.sender_name, now_ms) {
                Ok(tok) => serde_json::json!({
                    "ok": true,
                    "token": tok,
                    "plugin_version": crate::telemetry::PLUGIN_VERSION,
                    "server_time_ms": now_ms,
                    "status": backend.status(),
                }),
                Err(e) => serde_json::json!({"ok": false, "error": e}),
            }
        }
        "pair" => {
            let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
            if now_ms < st.pin_lockout_until_ms {
                return serde_json::json!({"ok": false, "error": "Too many wrong PIN attempts. Wait 30s and generate a new PIN."});
            }
            let Some(ch) = st.pin.as_mut() else {
                return serde_json::json!({"ok": false, "error": "No active pairing PIN. Click Generate PIN in OBS Tools -> PulseLune Settings."});
            };
            if ch.used || now_ms > ch.expires_at_ms {
                st.pin = None;
                return serde_json::json!({"ok": false, "error": "Pairing PIN expired"});
            }
            if !constant_time_eq(ch.pin.as_bytes(), req.pin.trim().as_bytes()) {
                ch.failed_attempts = ch.failed_attempts.saturating_add(1);
                if ch.failed_attempts >= MAX_PIN_ATTEMPTS {
                    st.pin = None;
                    st.pin_lockout_until_ms = now_ms + PIN_LOCKOUT_MS;
                    return serde_json::json!({"ok": false, "error": "PIN locked after 5 failed attempts. Generate a new PIN in OBS."});
                }
                return serde_json::json!({"ok": false, "error": "Invalid pairing PIN"});
            }
            ch.used = true;
            st.pin = None;
            match st.issue_token(&req.sender_name, now_ms) {
                Ok(tok) => serde_json::json!({
                    "ok": true,
                    "token": tok,
                    "plugin_version": crate::telemetry::PLUGIN_VERSION,
                    "server_time_ms": now_ms,
                    "status": backend.status(),
                }),
                Err(e) => serde_json::json!({"ok": false, "error": e}),
            }
        }
        op => {
            {
                let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                if !st.check_token(&req.token) {
                    return serde_json::json!({"ok": false, "error": "Unauthorized bridge token"});
                }
                if let Err(e) = st.check_and_record_req(&req.request_id, req.issued_at_ms, now_ms) {
                    return serde_json::json!({"ok": false, "error": e, "server_time_ms": now_ms});
                }
            }
            match op {
                "ping" | "status" => {
                    serde_json::json!({"ok": true, "status": backend.status()})
                }
                "stop_moonlight" if !req.confirmed => {
                    serde_json::json!({"ok":false,"error":"Confirm Moonlight disconnect first"})
                }
                "stop_moonlight" => match backend.stop_moonlight() {
                    Ok((hidden, updated)) => serde_json::json!({
                        "ok":true, "hidden_items":hidden, "updated_sources":updated,
                        "detail":"Moonlight disconnect requested"
                    }),
                    Err(e) => serde_json::json!({"ok":false,"error":e}),
                },
                "scene_switch" => {
                    if req.scene.trim().is_empty() {
                        return serde_json::json!({"ok": false, "error": "Scene name required"});
                    }
                    match backend.switch_scene(req.scene.trim()) {
                        Ok(s) => serde_json::json!({"ok": true, "detail": format!("Switched to {s}"), "current_scene": s}),
                        Err(e) => serde_json::json!({"ok": false, "error": e}),
                    }
                }
                "panic_brb" => match backend.panic_brb(PANIC_BRB_SCENE_NAME) {
                    Ok(out) => serde_json::json!({
                        "ok": true,
                        "detail": format!("BRB active ({} source(s) muted)", out.muted_sources),
                        "panic": out,
                    }),
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "mute_obs_mics" => match backend.mute_audio_sources(req.muted) {
                    Ok(n) => serde_json::json!({"ok": true, "muted": req.muted, "count": n}),
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "record_start" => match backend.recording_set(true) {
                    Ok(active) => serde_json::json!({"ok": active, "recording": active, "detail": if active { "Recording started" } else { "OBS did not start recording" }}),
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "record_stop" => {
                    if !req.confirmed {
                        return serde_json::json!({"ok": false, "error": "Explicit confirmation required to stop recording"});
                    }
                    match backend.recording_set(false) {
                        Ok(_) => serde_json::json!({"ok": true, "recording": false, "detail": "Recording stopped"}),
                        Err(e) => serde_json::json!({"ok": false, "error": e}),
                    }
                }
                "live_start" | "live_stop" => {
                    if !req.confirmed {
                        return serde_json::json!({"ok": false, "error": "Explicit confirmation required for live start/stop"});
                    }
                    let want = op == "live_start";
                    match backend.streaming_set(want) {
                        Ok(active) => serde_json::json!({"ok": true, "streaming": active, "detail": if want { "Streaming started" } else { "Streaming stopped" }}),
                        Err(e) => serde_json::json!({"ok": false, "error": e}),
                    }
                }
                "replay_save" => match backend.replay_save() {
                    Ok(msg) => serde_json::json!({"ok": true, "detail": msg}),
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "replay_start" => match backend.replay_start() {
                    Ok(active) => serde_json::json!({"ok": active, "replay_active": active, "detail": if active { "Replay Buffer started" } else { "Replay Buffer not enabled in OBS Settings" }}),
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "launch_local" => match launch_local_target(req.launch_kind.trim(), req.launch_target.trim()) {
                    Ok(msg) => serde_json::json!({"ok": true, "detail": msg}),
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "net_bench_start" => match start_udp_bench_sink(if req.bench_duration_ms == 0 { 3000 } else { req.bench_duration_ms }, req.bench_session_id) {
                    Ok(v) => v,
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "net_bench_status" => net_bench_status_json(),
                "net_bench_stop" => {
                    if let Ok(st) = bench_sink_slot().lock() {
                        st.stop.store(true, Ordering::Release);
                    }
                    net_bench_status_json()
                }
                "export_logs" => export_obs_receiver_logs_json(),
                "auto_setup" => match backend.auto_setup(req.include_music, req.include_cam, req.vod_exclude_track2) {
                    Ok(rep) => serde_json::json!({"ok": true, "report": rep}),
                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                },
                "autopilot_eval" => {
                    let st = backend.status();
                    let inp = crate::autopilot::AutoPilotInput {
                        current_scene: st.current_scene,
                        game_running: !req.scene.is_empty(),
                        ..Default::default()
                    };
                    let decision = crate::autopilot::evaluate(&inp);
                    serde_json::json!({"ok": true, "decision": decision})
                }
                "self_heal_status" => {
                    let (audio, cam) = crate::telemetry::snapshot_sources();
                    let is_wifi = crate::telemetry::is_obs_on_wifi();
                    let worst_loss = audio
                        .iter()
                        .map(|a| a.loss_pct)
                        .fold(0.0f32, f32::max);
                    let avg_rtt = {
                        let rtts: Vec<f32> = audio.iter().filter_map(|a| a.rtt_ms).collect();
                        if rtts.is_empty() {
                            0.0
                        } else {
                            rtts.iter().sum::<f32>() / rtts.len() as f32
                        }
                    };
                    let max_drift = audio
                        .iter()
                        .map(|a| a.asrc_ppm.abs())
                        .max()
                        .unwrap_or(0);
                    let cur_jitter = audio
                        .iter()
                        .map(|a| a.jitter_ms)
                        .max()
                        .unwrap_or(if is_wifi { 15 } else { 10 });
                    let cur_sync = audio.first().map(|a| a.sync_offset_ms).unwrap_or(0);
                    let recovered_total: u64 = audio.iter().map(|a| a.packets_recovered).sum::<u64>()
                        + cam.iter().map(|c| c.udp_fec_recovered).sum::<u64>();
                    let pli_total: u64 = cam.iter().map(|c| c.pli_sent).sum();
                    let decode_us_max: u32 = cam.iter().map(|c| c.decode_us).max().unwrap_or(0);
                    let measured_jit_ms = audio
                        .iter()
                        .map(|a| (a.est_latency_ms - a.rtt_ms.unwrap_or(1.5) * 0.5 - a.jitter_ms as f32 - 5.0).max(0.0))
                        .fold(0.0f32, f32::max);
                    let metrics = crate::self_heal::LinkMetrics {
                        rtt_ms: avg_rtt,
                        jitter_ms: if measured_jit_ms > 0.05 { measured_jit_ms } else if is_wifi { 1.5 } else { 0.4 },
                        loss_pct: worst_loss,
                        audio_video_drift_ms: (max_drift as i64) / 200,
                        current_jitter_buf_ms: cur_jitter,
                        current_sync_offset_ms: cur_sync,
                        fec_enabled: recovered_total > 0 || is_wifi,
                        is_wifi,
                    };
                    serde_json::json!({
                        "ok": true,
                        "self_heal": crate::self_heal::compute_heal(&metrics),
                        "asrc_max_ppm": max_drift,
                        "fec_recovered_total": recovered_total,
                        "pli_sent_total": pli_total,
                        "decode_us_max": decode_us_max,
                        "audio_sources": audio,
                        "video_sources": cam,
                    })
                }
                "voicefx_defaults" => {
                    serde_json::json!({"ok": true, "voice_fx": crate::get_stream_voice_fx_config()})
                }
                "voicefx_set" => {
                    let next: crate::voice_fx::StreamVoiceFxConfig = match serde_json::from_str(line)
                        .ok()
                        .and_then(|v: serde_json::Value| v.get("voice_fx").cloned())
                        .and_then(|v| serde_json::from_value(v).ok())
                    {
                        Some(cfg) => cfg,
                        None => return serde_json::json!({"ok": false, "error": "Invalid voice_fx config"}),
                    };
                    crate::set_stream_voice_fx_config(next.clone());
                    serde_json::json!({"ok": true, "voice_fx": next})
                }
                _ => serde_json::json!({"ok": false, "error": format!("Unknown op: {op}")}),
            }
        }
    }
}

fn handle_conn(
    stream: TcpStream,
    state: Arc<Mutex<BridgeState>>,
    backend: Arc<dyn BridgeBackend>,
) {
    let peer_loopback = stream.peer_addr().map(|a| a.ip().is_loopback()).unwrap_or(false);
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));

    let mut reader = match stream.try_clone() {
        Ok(s) => BufReader::new(s),
        Err(_) => return,
    };
    let mut writer = stream;
    let mut line = String::new();
    match reader.by_ref().take(MAX_LINE_BYTES as u64).read_line(&mut line) {
        Ok(0) | Err(_) => return,
        Ok(_) => {}
    }
    let resp = process_line(line.trim(), peer_loopback, &state, &backend, now_unix_ms());
    if let Ok(mut bytes) = serde_json::to_vec(&resp) {
        bytes.push(b'\n');
        let _ = writer.write_all(&bytes);
    }
}

static BRIDGE_STOP: AtomicBool = AtomicBool::new(false);
static BRIDGE_LISTENING: AtomicBool = AtomicBool::new(false);
static BRIDGE_PORT: AtomicU16 = AtomicU16::new(DEFAULT_OBS_BRIDGE_PORT);
static BRIDGE_BIND_ERROR: OnceLock<Mutex<String>> = OnceLock::new();
static BRIDGE_STATE: OnceLock<Arc<Mutex<BridgeState>>> = OnceLock::new();
static BRIDGE_WORKER: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

fn set_bind_error(msg: String) {
    if let Ok(mut g) = BRIDGE_BIND_ERROR.get_or_init(|| Mutex::new(String::new())).lock() {
        *g = msg;
    }
}

pub fn last_bind_error() -> String {
    BRIDGE_BIND_ERROR
        .get_or_init(|| Mutex::new(String::new()))
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

fn global_state() -> &'static Arc<Mutex<BridgeState>> {
    BRIDGE_STATE.get_or_init(|| Arc::new(Mutex::new(BridgeState::load(default_auth_path()))))
}

static BRIDGE_CONNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const MAX_BRIDGE_CONNS: usize = 8;

/// Starts the lightweight blocking accept thread once. Zero polling when idle.
pub fn start_bridge(backend: Arc<dyn BridgeBackend>, port: u16) -> bool {
    let mut worker = BRIDGE_WORKER.lock().unwrap_or_else(|e| e.into_inner());
    if worker.is_some() {
        return BRIDGE_LISTENING.load(Ordering::Relaxed);
    }
    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            set_bind_error(format!("TCP {port} bind failed: {e}"));
            BRIDGE_LISTENING.store(false, Ordering::Release);
            return false;
        }
    };
    set_bind_error(String::new());
    let actual_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
    BRIDGE_PORT.store(actual_port, Ordering::Release);
    BRIDGE_STOP.store(false, Ordering::Release);
    BRIDGE_LISTENING.store(true, Ordering::Release);
    let _ = listener.set_nonblocking(false);

    let st = global_state().clone();
    *worker = Some(thread::spawn(move || {
        for incoming in listener.incoming() {
            if BRIDGE_STOP.load(Ordering::Acquire) {
                break;
            }
            match incoming {
                Ok(stream) => {
                    let prev = BRIDGE_CONNS.fetch_add(1, Ordering::AcqRel);
                    if prev >= MAX_BRIDGE_CONNS {
                        BRIDGE_CONNS.fetch_sub(1, Ordering::AcqRel);
                        drop(stream);
                        continue;
                    }
                    let s = st.clone();
                    let b = backend.clone();
                    thread::spawn(move || {
                        struct Guard;
                        impl Drop for Guard {
                            fn drop(&mut self) {
                                BRIDGE_CONNS.fetch_sub(1, Ordering::AcqRel);
                            }
                        }
                        let _g = Guard;
                        handle_conn(stream, s, b);
                    });
                }
                Err(_) => {
                    if BRIDGE_STOP.load(Ordering::Acquire) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(25));
                }
            }
        }
        BRIDGE_LISTENING.store(false, Ordering::Release);
    }));
    true
}

pub fn stop_bridge() {
    let was_listening = BRIDGE_LISTENING.load(Ordering::Acquire);
    BRIDGE_STOP.store(true, Ordering::Release);
    if was_listening {
        let port = BRIDGE_PORT.load(Ordering::Acquire);
        let _ = TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
            Duration::from_millis(60),
        );
    }
    if let Some(handle) = BRIDGE_WORKER.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let deadline = Instant::now() + Duration::from_millis(600);
        while !handle.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(15));
        }
        if handle.is_finished() {
            let _ = handle.join();
        }
    }
    let conn_deadline = Instant::now() + Duration::from_millis(400);
    while BRIDGE_CONNS.load(Ordering::Acquire) > 0 && Instant::now() < conn_deadline {
        thread::sleep(Duration::from_millis(15));
    }
    BRIDGE_LISTENING.store(false, Ordering::Release);
}

pub fn generate_pairing_pin() -> Result<String, String> {
    if !BRIDGE_LISTENING.load(Ordering::Acquire) {
        let err = last_bind_error();
        return Err(if err.is_empty() {
            "Control Bridge is not listening".into()
        } else {
            err
        });
    }
    global_state().lock().unwrap_or_else(|e| e.into_inner()).start_pin(now_unix_ms())
}

pub fn revoke_pairing() {
    let mut st = global_state().lock().unwrap_or_else(|e| e.into_inner());
    st.auth = None;
    st.pin = None;
    st.save_auth();
}

#[derive(Clone, Serialize)]
pub struct BridgeUiSnapshot {
    pub listening: bool,
    pub port: u16,
    pub paired: bool,
    pub paired_sender: String,
    pub paired_at_ms: u64,
    pub active_pin: Option<String>,
    pub pin_expires_in_secs: u64,
    pub lockout_remaining_secs: u64,
    pub last_error: String,
}

/// Rich snapshot for the redesigned OBS Control Center UI.
pub fn bridge_ui_snapshot() -> BridgeUiSnapshot {
    let now = now_unix_ms();
    let listening = BRIDGE_LISTENING.load(Ordering::Acquire);
    let port = BRIDGE_PORT.load(Ordering::Acquire);
    let mut st = global_state().lock().unwrap_or_else(|e| e.into_inner());
    let active_pin = st.active_pin_unexpired(now);
    let pin_expires_in_secs = if active_pin.is_some() {
        st.pin
            .as_ref()
            .map(|p| p.expires_at_ms.saturating_sub(now) / 1000)
            .unwrap_or(0)
    } else {
        0
    };
    let lockout_remaining_secs = st.pin_lockout_until_ms.saturating_sub(now) / 1000;
    let (paired, paired_sender, paired_at_ms) = match st.auth.as_ref() {
        Some(a) => (true, a.paired_sender.clone(), a.paired_at_ms),
        None => (false, String::new(), 0),
    };
    BridgeUiSnapshot {
        listening,
        port,
        paired,
        paired_sender,
        paired_at_ms,
        active_pin,
        pin_expires_in_secs,
        lockout_remaining_secs,
        last_error: last_bind_error(),
    }
}

/// Returns `(listening, port, active_pin_if_unexpired, is_paired)`.
pub fn bridge_status_summary() -> (bool, u16, Option<String>, bool) {
    let listening = BRIDGE_LISTENING.load(Ordering::Acquire);
    let port = BRIDGE_PORT.load(Ordering::Acquire);
    let mut st = global_state().lock().unwrap_or_else(|e| e.into_inner());
    let pin = st.active_pin_unexpired(now_unix_ms());
    let paired = st.auth.is_some();
    (listening, port, pin, paired)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockBackend {
        scenes: Mutex<Vec<String>>,
        current: Mutex<String>,
        recording: AtomicBool,
        streaming: AtomicBool,
        replay: AtomicBool,
        muted: Mutex<usize>,
    }

    impl MockBackend {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                scenes: Mutex::new(vec!["Gaming".into(), "Chatting".into()]),
                current: Mutex::new("Gaming".into()),
                recording: AtomicBool::new(false),
                streaming: AtomicBool::new(false),
                replay: AtomicBool::new(true),
                muted: Mutex::new(0),
            })
        }
    }

    impl BridgeBackend for MockBackend {
        fn status(&self) -> BridgeStatusSnapshot {
            let scenes = self.scenes.lock().unwrap().clone();
            BridgeStatusSnapshot {
                obs_connected: true,
                plugin_version: "test".into(),
                current_scene: self.current.lock().unwrap().clone(),
                brb_scene_exists: scenes.iter().any(|s| s == PANIC_BRB_SCENE_NAME),
                scenes,
                recording: self.recording.load(Ordering::Relaxed),
                streaming: self.streaming.load(Ordering::Relaxed),
                replay_active: self.replay.load(Ordering::Relaxed),
                ..Default::default()
            }
        }
        fn stop_moonlight(&self) -> Result<(usize, usize), String> { Ok((1, 1)) }
        fn switch_scene(&self, scene: &str) -> Result<String, String> {
            if !self.scenes.lock().unwrap().iter().any(|s| s == scene) {
                return Err("Scene not found".into());
            }
            *self.current.lock().unwrap() = scene.to_string();
            Ok(scene.to_string())
        }
        fn panic_brb(&self, brb_name: &str) -> Result<PanicOutcome, String> {
            let mut sc = self.scenes.lock().unwrap();
            let mut created = false;
            if !sc.iter().any(|s| s == brb_name) {
                sc.push(brb_name.to_string());
                created = true;
            }
            *self.current.lock().unwrap() = brb_name.to_string();
            *self.muted.lock().unwrap() = 3;
            Ok(PanicOutcome {
                brb_scene: brb_name.to_string(),
                brb_created: created,
                switched_to_brb: true,
                muted_sources: 3,
            })
        }
        fn mute_audio_sources(&self, muted: bool) -> Result<usize, String> {
            *self.muted.lock().unwrap() = if muted { 3 } else { 0 };
            Ok(3)
        }
        fn recording_set(&self, active: bool) -> Result<bool, String> {
            self.recording.store(active, Ordering::Relaxed);
            Ok(active)
        }
        fn streaming_set(&self, active: bool) -> Result<bool, String> {
            self.streaming.store(active, Ordering::Relaxed);
            Ok(active)
        }
        fn replay_save(&self) -> Result<String, String> {
            if self.replay.load(Ordering::Relaxed) {
                Ok("Replay saved".into())
            } else {
                Err("Replay inactive".into())
            }
        }
        fn replay_start(&self) -> Result<bool, String> {
            self.replay.store(true, Ordering::Relaxed);
            Ok(true)
        }
        fn auto_setup(&self, _: bool, _: bool, vod: bool) -> Result<AutoSetupOutcome, String> {
            Ok(AutoSetupOutcome {
                created: vec!["Game".into()],
                skipped: vec![],
                brb_created: true,
                vod_track2_excluded: vod,
            })
        }
    }

    #[test]
    fn bridge_auth_pin_confirm_dedup_and_panic_brb() {
        let state = Arc::new(Mutex::new(BridgeState::load(None)));
        let backend: Arc<dyn BridgeBackend> = MockBackend::new();

        // Remote auto_pair_local MUST fail.
        let r = process_line(r#"{"op":"auto_pair_local"}"#, false, &state, &backend, 1000);
        assert_eq!(r["ok"], false);

        // PIN pair flow: single-use, expires after 120s.
        let pin = state.lock().unwrap().start_pin(1000).unwrap();
        let bad = process_line(
            &format!(r#"{{"op":"pair","pin":"{}"}}"#, if pin == "000000" { "111111" } else { "000000" }),
            false,
            &state,
            &backend,
            2000,
        );
        assert_eq!(bad["ok"], false);

        let paired = process_line(
            &format!(r#"{{"op":"pair","pin":"{pin}","sender_name":"GamePC"}}"#),
            false,
            &state,
            &backend,
            3000,
        );
        assert_eq!(paired["ok"], true);
        let tok = paired["token"].as_str().unwrap().to_string();

        // Reuse PIN rejected.
        let reuse = process_line(&format!(r#"{{"op":"pair","pin":"{pin}"}}"#), false, &state, &backend, 3100);
        assert_eq!(reuse["ok"], false);

        // Unauthorized command rejected.
        let unauth = process_line(r#"{"op":"status","token":"bad"}"#, false, &state, &backend, 4000);
        assert_eq!(unauth["ok"], false);

        for (id, token, confirmed, expected) in [
            ("moon1", "invalid", true, false), ("moon2", tok.as_str(), false, false),
            ("moon3", tok.as_str(), true, true), ("moon3", tok.as_str(), true, false),
        ] {
            let request = serde_json::json!({"op":"stop_moonlight","token":token,"confirmed":confirmed,
                "request_id":id,"issued_at_ms":4000});
            let reply = process_line(&request.to_string(), false, &state, &backend, 4000);
            assert_eq!(reply["ok"], expected);
            if expected { assert_eq!(reply["hidden_items"], 1); }
        }

        // Stop recording without confirmed rejected.
        let unconf = process_line(
            &format!(r#"{{"op":"record_stop","token":"{tok}","confirmed":false}}"#),
            false,
            &state,
            &backend,
            4000,
        );
        assert_eq!(unconf["ok"], false);

        // Live start without confirmed rejected; with confirmed accepted.
        let unconf_live = process_line(
            &format!(r#"{{"op":"live_start","token":"{tok}","confirmed":false}}"#),
            false,
            &state,
            &backend,
            4000,
        );
        assert_eq!(unconf_live["ok"], false);

        // Duplicate request_id rejected.
        let ok1 = process_line(
            &format!(r#"{{"op":"scene_switch","token":"{tok}","scene":"Chatting","request_id":"r1","issued_at_ms":4000}}"#),
            false,
            &state,
            &backend,
            4100,
        );
        assert_eq!(ok1["ok"], true);
        let dup = process_line(
            &format!(r#"{{"op":"scene_switch","token":"{tok}","scene":"Gaming","request_id":"r1","issued_at_ms":4000}}"#),
            false,
            &state,
            &backend,
            4200,
        );
        assert_eq!(dup["ok"], false);

        // Stale command rejected with server_time_ms for clock-skew compensation.
        let stale = process_line(
            &format!(r#"{{"op":"replay_save","token":"{tok}","request_id":"r2","issued_at_ms":1000}}"#),
            false,
            &state,
            &backend,
            30_000,
        );
        assert_eq!(stale["ok"], false);
        assert_eq!(stale["server_time_ms"], 30_000);

        // Missing request_id rejected for authenticated ops (no replay bypass).
        let no_rid = process_line(
            &format!(r#"{{"op":"panic_brb","token":"{tok}"}}"#),
            false,
            &state,
            &backend,
            30_100,
        );
        assert_eq!(no_rid["ok"], false);

        // Panic BRB with valid request_id + timestamp creates BRB scene and switches immediately.
        let panic = process_line(
            &format!(r#"{{"op":"panic_brb","token":"{tok}","request_id":"r3","issued_at_ms":30100}}"#),
            false,
            &state,
            &backend,
            30_100,
        );
        assert_eq!(panic["ok"], true);
        assert_eq!(panic["panic"]["brb_created"], true);
        assert_eq!(backend.status().current_scene, PANIC_BRB_SCENE_NAME);

        // Local auto-pair succeeds on loopback and includes server_time_ms.
        let loc = process_line(r#"{"op":"auto_pair_local","sender_name":"Local"}"#, true, &state, &backend, 30_200);
        assert_eq!(loc["ok"], true);
        assert_eq!(loc["server_time_ms"], 30_200);
    }

    #[test]
    fn bridge_tcp_roundtrip_on_ephemeral_port() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = Arc::new(Mutex::new(BridgeState::load(None)));
        let backend: Arc<dyn BridgeBackend> = MockBackend::new();
        let st_c = state.clone();
        let bk_c = backend.clone();
        let srv = thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                handle_conn(stream, st_c, bk_c);
            }
        });
        let mut client = TcpStream::connect(("127.0.0.1", port)).unwrap();
        client.write_all(b"{\"op\":\"hello\"}\n").unwrap();
        let mut line = String::new();
        BufReader::new(client).read_line(&mut line).unwrap();
        srv.join().unwrap();
        let val: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(val["ok"], true);
        assert_eq!(val["protocol"], "pulselune-obs-bridge-v1");
    }

    #[test]
    fn launch_local_enforces_auth_and_safe_targets() {
        let state = Arc::new(Mutex::new(BridgeState::load(None)));
        let backend: Arc<dyn BridgeBackend> = MockBackend::new();

        // Unauthenticated call must fail.
        let unauth = process_line(
            r#"{"op":"launch_local","launch_kind":"url","launch_target":"https://example.com","request_id":"l0","issued_at_ms":1000}"#,
            false,
            &state,
            &backend,
            1000,
        );
        assert_eq!(unauth["ok"], false);

        let tok = state.lock().unwrap().issue_token("Test", 1000).unwrap();

        // Unsafe URL schemes, unknown sys keys, and nonexistent files must fail.
        for (rid, kind, target) in [
            ("l1", "url", "javascript:alert(1)"),
            ("l2", "url", "file:///C:/Windows/System32/cmd.exe"),
            ("l3", "sys", "format_disk"),
            ("l4", "app", "C:\\does-not-exist-pulselune-12345.exe"),
            ("l5", "folder", "C:\\does-not-exist-pulselune-dir-12345"),
            ("l6", "shell", "whoami"),
        ] {
            let line = serde_json::json!({
                "op": "launch_local",
                "token": tok,
                "request_id": rid,
                "issued_at_ms": 1000,
                "launch_kind": kind,
                "launch_target": target,
            })
            .to_string();
            let res = process_line(&line, false, &state, &backend, 1000);
            assert_eq!(res["ok"], false, "expected failure for {kind}:{target}");
        }

        assert!(validate_launch_local("url", "https://www.twitch.tv/popout/demo/chat").is_ok());
        assert!(validate_launch_local("sys", "media_play_pause").is_ok());
    }
}
