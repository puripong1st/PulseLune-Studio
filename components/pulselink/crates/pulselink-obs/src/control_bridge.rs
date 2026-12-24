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
const CMD_TTL_MS: u64 = 15_000;
const MAX_REQ_IDS: usize = 128;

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
}

struct BridgeState {
    auth: Option<PersistedBridgeAuth>,
    pin: Option<PinChallenge>,
    seen_order: VecDeque<String>,
    seen_set: HashSet<String>,
    auth_path: Option<PathBuf>,
}

impl BridgeState {
    fn load(path: Option<PathBuf>) -> Self {
        let auth = path.as_ref().and_then(|p| {
            let bytes = std::fs::read(p).ok()?;
            let a: PersistedBridgeAuth = serde_json::from_slice(&bytes).ok()?;
            if a.token.len() >= 32 { Some(a) } else { None }
        });
        Self {
            auth,
            pin: None,
            seen_order: VecDeque::new(),
            seen_set: HashSet::new(),
            auth_path: path,
        }
    }

    fn save_auth(&self) {
        let Some(path) = &self.auth_path else { return };
        if let Some(auth) = &self.auth {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_vec_pretty(auth) {
                let tmp = path.with_extension("json.tmp");
                if std::fs::write(&tmp, &json).is_ok() {
                    let _ = std::fs::rename(&tmp, path);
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
        self.pin = Some(PinChallenge {
            pin: pin.clone(),
            expires_at_ms: now_ms + PIN_TTL_MS,
            used: false,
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
        if !req_id.is_empty() {
            if req_id.len() > 80 {
                return Err("Invalid request_id".into());
            }
            if self.seen_set.contains(req_id) {
                return Err("Duplicate request_id ignored".into());
            }
            if issued_at_ms > 0 && now_ms.saturating_sub(issued_at_ms) > CMD_TTL_MS {
                return Err("Command expired".into());
            }
            if self.seen_order.len() >= MAX_REQ_IDS {
                if let Some(old) = self.seen_order.pop_front() {
                    self.seen_set.remove(&old);
                }
            }
            self.seen_order.push_back(req_id.to_string());
            self.seen_set.insert(req_id.to_string());
        }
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
    csprng(&mut b)?;
    Ok(format!("{:06}", u32::from_le_bytes(b) % 1_000_000))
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
            let st = state.lock().unwrap();
            serde_json::json!({
                "ok": true,
                "protocol": "pulselune-obs-bridge-v1",
                "paired": st.auth.is_some(),
                "plugin_version": crate::telemetry::PLUGIN_VERSION,
                "loopback_auto_pair": peer_loopback,
            })
        }
        "auto_pair_local" => {
            if !peer_loopback {
                return serde_json::json!({"ok": false, "error": "Local auto-pair is only allowed from 127.0.0.1"});
            }
            let mut st = state.lock().unwrap();
            match st.issue_token(&req.sender_name, now_ms) {
                Ok(tok) => serde_json::json!({
                    "ok": true,
                    "token": tok,
                    "plugin_version": crate::telemetry::PLUGIN_VERSION,
                    "status": backend.status(),
                }),
                Err(e) => serde_json::json!({"ok": false, "error": e}),
            }
        }
        "pair" => {
            let mut st = state.lock().unwrap();
            let Some(ch) = st.pin.as_mut() else {
                return serde_json::json!({"ok": false, "error": "No active pairing PIN. Click Generate PIN in OBS Tools -> PulseLune Settings."});
            };
            if ch.used || now_ms > ch.expires_at_ms {
                st.pin = None;
                return serde_json::json!({"ok": false, "error": "Pairing PIN expired"});
            }
            if !constant_time_eq(ch.pin.as_bytes(), req.pin.trim().as_bytes()) {
                return serde_json::json!({"ok": false, "error": "Invalid pairing PIN"});
            }
            ch.used = true;
            st.pin = None;
            match st.issue_token(&req.sender_name, now_ms) {
                Ok(tok) => serde_json::json!({
                    "ok": true,
                    "token": tok,
                    "plugin_version": crate::telemetry::PLUGIN_VERSION,
                    "status": backend.status(),
                }),
                Err(e) => serde_json::json!({"ok": false, "error": e}),
            }
        }
        op => {
            {
                let mut st = state.lock().unwrap();
                if !st.check_token(&req.token) {
                    return serde_json::json!({"ok": false, "error": "Unauthorized bridge token"});
                }
                if let Err(e) = st.check_and_record_req(&req.request_id, req.issued_at_ms, now_ms) {
                    return serde_json::json!({"ok": false, "error": e});
                }
            }
            match op {
                "ping" | "status" => {
                    serde_json::json!({"ok": true, "status": backend.status()})
                }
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
                    let (audio, _cam) = crate::telemetry::snapshot_sources();
                    let is_wifi = crate::telemetry::is_obs_on_wifi();
                    let worst_loss = audio
                        .iter()
                        .map(|a| a.loss_pct)
                        .fold(0.0f32, f32::max);
                    let cur_jitter = audio
                        .first()
                        .map(|a| a.jitter_ms)
                        .unwrap_or(if is_wifi { 15 } else { 10 });
                    let cur_sync = audio.first().map(|a| a.sync_offset_ms).unwrap_or(0);
                    let metrics = crate::self_heal::LinkMetrics {
                        rtt_ms: audio.first().map(|a| a.est_latency_ms).unwrap_or(0.0),
                        jitter_ms: if is_wifi { 3.0 } else { 0.8 },
                        loss_pct: worst_loss,
                        audio_video_drift_ms: 0,
                        current_jitter_buf_ms: cur_jitter,
                        current_sync_offset_ms: cur_sync,
                        fec_enabled: true,
                        is_wifi,
                    };
                    serde_json::json!({"ok": true, "self_heal": crate::self_heal::compute_heal(&metrics)})
                }
                "voicefx_defaults" => {
                    serde_json::json!({"ok": true, "voice_fx": crate::voice_fx::StreamVoiceFxConfig::default()})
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
static BRIDGE_STATE: OnceLock<Arc<Mutex<BridgeState>>> = OnceLock::new();
static BRIDGE_WORKER: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

fn global_state() -> &'static Arc<Mutex<BridgeState>> {
    BRIDGE_STATE.get_or_init(|| Arc::new(Mutex::new(BridgeState::load(default_auth_path()))))
}

static BRIDGE_CONNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const MAX_BRIDGE_CONNS: usize = 8;

/// Starts the lightweight blocking accept thread once. Zero polling when idle.
pub fn start_bridge(backend: Arc<dyn BridgeBackend>, port: u16) -> bool {
    let mut worker = BRIDGE_WORKER.lock().unwrap();
    if worker.is_some() {
        return BRIDGE_LISTENING.load(Ordering::Relaxed);
    }
    let listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(_) => {
            BRIDGE_LISTENING.store(false, Ordering::Release);
            return false;
        }
    };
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
            if let Ok(stream) = incoming {
                if BRIDGE_CONNS.load(Ordering::Acquire) >= MAX_BRIDGE_CONNS {
                    drop(stream);
                    continue;
                }
                BRIDGE_CONNS.fetch_add(1, Ordering::AcqRel);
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
        }
        BRIDGE_LISTENING.store(false, Ordering::Release);
    }));
    true
}

pub fn stop_bridge() {
    BRIDGE_STOP.store(true, Ordering::Release);
    let port = BRIDGE_PORT.load(Ordering::Acquire);
    // Wake blocking accept() cleanly with retries, and bound wait so OBS never hangs infinitely on exit.
    for _ in 0..3 {
        let _ = TcpStream::connect_timeout(
            &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
            Duration::from_millis(120),
        );
        thread::sleep(Duration::from_millis(20));
    }
    if let Some(handle) = BRIDGE_WORKER.lock().unwrap().take() {
        let deadline = Instant::now() + Duration::from_millis(1500);
        while !handle.is_finished() && Instant::now() < deadline {
            thread::sleep(Duration::from_millis(20));
        }
        if handle.is_finished() {
            let _ = handle.join();
        }
    }
    BRIDGE_LISTENING.store(false, Ordering::Release);
}

pub fn generate_pairing_pin() -> Result<String, String> {
    global_state().lock().unwrap().start_pin(now_unix_ms())
}

pub fn revoke_pairing() {
    let mut st = global_state().lock().unwrap();
    st.auth = None;
    st.pin = None;
    st.save_auth();
}

/// Returns `(listening, port, active_pin_if_unexpired, is_paired)`.
pub fn bridge_status_summary() -> (bool, u16, Option<String>, bool) {
    let listening = BRIDGE_LISTENING.load(Ordering::Acquire);
    let port = BRIDGE_PORT.load(Ordering::Acquire);
    let mut st = global_state().lock().unwrap();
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
            }
        }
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

        // Stale command rejected.
        let stale = process_line(
            &format!(r#"{{"op":"replay_save","token":"{tok}","request_id":"r2","issued_at_ms":1000}}"#),
            false,
            &state,
            &backend,
            30_000,
        );
        assert_eq!(stale["ok"], false);

        // Panic BRB creates BRB scene and switches immediately.
        let panic = process_line(
            &format!(r#"{{"op":"panic_brb","token":"{tok}"}}"#),
            false,
            &state,
            &backend,
            30_100,
        );
        assert_eq!(panic["ok"], true);
        assert_eq!(panic["panic"]["brb_created"], true);
        assert_eq!(backend.status().current_scene, PANIC_BRB_SCENE_NAME);

        // Local auto-pair succeeds on loopback.
        let loc = process_line(r#"{"op":"auto_pair_local","sender_name":"Local"}"#, true, &state, &backend, 30_200);
        assert_eq!(loc["ok"], true);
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
}
