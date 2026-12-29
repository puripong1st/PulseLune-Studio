//! Local PulseLune controls and IP-restricted LAN video streams.
use crate::camera::{self, CamViewerGuard};
use crate::config::{AppRoute, AudioCueConfig, CameraConfig, ScreenConfig, SharedState, APP_VERSION};
use crate::screen;
use pulselink_dsp::{AutoDuckConfig, CueKind, MicDspConfig};
use pulselink_proto::{CamFrameHeader, CAM_FLAG_MIRROR, CAM_FLAG_PRIVACY_MUTED};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const UI_HTML: &[u8] = include_bytes!("../../../ui/index.html");
const DECK_HTML: &[u8] = include_bytes!("../../../ui/deck.html");
const L10N_JS: &[u8] = include_bytes!("../../../ui/l10n.js");
const QR_JS: &[u8] = include_bytes!("../../../ui/qr.js");
const APP_ICO: &[u8] = include_bytes!("../app.ico");
const APP_ICON_PNG: &[u8] = include_bytes!("../../../../../assets/pulselune-mark.png");
const WEB_MANIFEST: &[u8] = br##"{"name":"PulseLune Studio","short_name":"PulseLune","start_url":"/","display":"standalone","background_color":"#090c12","theme_color":"#090c12","icons":[{"src":"/icon.png","sizes":"256x256","type":"image/png"},{"src":"/favicon.ico","sizes":"64x64 32x32 16x16","type":"image/x-icon"}]}"##;
const FONT_CSS: &[u8] = include_bytes!("../../../ui/fonts/sarabun.css");

const F_400_TH: &[u8] = include_bytes!("../../../ui/fonts/sarabun-400-thai.woff2");
const F_400_LA: &[u8] = include_bytes!("../../../ui/fonts/sarabun-400-latin.woff2");
const F_400_LE: &[u8] = include_bytes!("../../../ui/fonts/sarabun-400-latin-ext.woff2");
const F_500_TH: &[u8] = include_bytes!("../../../ui/fonts/sarabun-500-thai.woff2");
const F_500_LA: &[u8] = include_bytes!("../../../ui/fonts/sarabun-500-latin.woff2");
const F_500_LE: &[u8] = include_bytes!("../../../ui/fonts/sarabun-500-latin-ext.woff2");
const F_600_TH: &[u8] = include_bytes!("../../../ui/fonts/sarabun-600-thai.woff2");
const F_600_LA: &[u8] = include_bytes!("../../../ui/fonts/sarabun-600-latin.woff2");
const F_600_LE: &[u8] = include_bytes!("../../../ui/fonts/sarabun-600-latin-ext.woff2");
const F_700_TH: &[u8] = include_bytes!("../../../ui/fonts/sarabun-700-thai.woff2");
const F_700_LA: &[u8] = include_bytes!("../../../ui/fonts/sarabun-700-latin.woff2");
const F_700_LE: &[u8] = include_bytes!("../../../ui/fonts/sarabun-700-latin-ext.woff2");

#[derive(Serialize)]
struct StateResponse {
    version: String,
    audio_capabilities: serde_json::Value,
    streaming: bool,
    mic_test: bool,
    mic_meter: bool,
    mic_gate_open: bool,
    obs_audio_active: bool,
    obs_mic_active: bool,
    capture_mode: String,
    obs_peer: String,
    obs_peer_is_wifi: bool,
    effective_target_ip: String,
    effective_fec: bool,
    auto_profile_game: String,
    last_error: String,
    game_packets: u64,
    chat_packets: u64,
    music_packets: u64,
    mic_packets: u64,
    return_packets: u64,
    return_active: bool,
    cam_dropped_frames: u64,
    game_peak: f32,
    chat_peak: f32,
    music_peak: f32,
    mic_peak: f32,
    return_peak: f32,
    mic_input_db: f32,
    mic_comp_gr_db: f32,
    duck_gain: f32,
    companion: crate::config::CompanionStatus,
    update_info: crate::config::UpdateInfo,
    has_update_token: bool,
    has_obs_bridge_token: bool,
    obs_bridge_reachable: bool,
    obs_bridge_error_kind: String,
    obs_bridge_error: String,
    obs_peer_discovered: bool,
    can_undo: bool,
    config: crate::config::StudioConfig,
    apps: Vec<crate::config::AudioAppInfo>,
    running_exes: Vec<String>,
    mics: Vec<crate::config::MicDeviceInfo>,
    cameras: Vec<crate::config::CameraDeviceInfo>,
    camera_status: crate::config::CameraStatus,
    screen: serde_json::Value,
}

#[derive(Deserialize)]
struct StreamReq {
    streaming: bool,
}

#[derive(Deserialize)]
struct MicTestReq {
    enabled: bool,
}

#[derive(Deserialize)]
struct PanicReq {
    active: bool,
    confirmed: Option<bool>,
}

#[derive(Deserialize)]
struct RouteReq {
    exe_name: String,
    route: AppRoute,
    global_private: Option<bool>,
}

#[derive(Deserialize)]
struct AppVolReq {
    exe_name: String,
    volume_pct: f32,
}

#[derive(Deserialize)]
struct AppMixReq {
    exe_name: String,
    #[serde(flatten)]
    change: crate::mixer::MixChange,
}

#[derive(Deserialize)]
struct ProfileReq {
    id: String,
    expected_version: Option<u64>,
}

#[derive(Deserialize)]
struct CreateProfileReq {
    name: String,
}

#[derive(Deserialize)]
struct RenameProfileReq {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct GameRuleAddReq {
    exe_name: String,
    profile_id: String,
}

#[derive(Deserialize)]
struct GameRuleRemoveReq {
    exe_name: String,
}

#[derive(Deserialize)]
struct VoicePresetReq {
    preset: String,
}

#[derive(Deserialize)]
struct ConfigPatch {
    lang: Option<String>,
    volume_unit: Option<String>,
    lite_mode: Option<bool>,
    advanced_mode: Option<bool>,
    target_ip: Option<String>,
    game_port: Option<u16>,
    chat_port: Option<u16>,
    music_port: Option<u16>,
    mic_port: Option<u16>,
    return_port: Option<u16>,
    fec_enabled: Option<bool>,
    network_mode: Option<String>,
    frame_ms: Option<u32>,
    obs_auto_standby: Option<bool>,
    setup_completed: Option<bool>,
    private_new_apps: Option<bool>,
    dtx_silence_skip: Option<bool>,
    auto_start: Option<bool>,
    game_muted: Option<bool>,
    chat_muted: Option<bool>,
    music_muted: Option<bool>,
    mic_muted: Option<bool>,
    return_enabled: Option<bool>,
    return_muted: Option<bool>,
    game_volume_pct: Option<f32>,
    chat_volume_pct: Option<f32>,
    music_volume_pct: Option<f32>,
    mic_volume_pct: Option<f32>,
    return_volume_pct: Option<f32>,
    mic_device_id: Option<String>,
    mic_mute_hotkey_vk: Option<u32>,
    mic_mute_hotkey_label: Option<String>,
    mic_dsp: Option<MicDspConfig>,
    ducking: Option<AutoDuckConfig>,
    default_profile_id: Option<String>,
    cues: Option<AudioCueConfig>,
    camera: Option<CameraConfig>,
    privacy_shield: Option<crate::privacy_shield::PrivacyShieldConfig>,
}

#[derive(Deserialize)]
struct ScreenRequest {
    target_ip: String,
    #[serde(flatten)]
    screen: ScreenConfig,
}

#[derive(Deserialize)]
struct StartRequest {
    target_ip: String,
    display: String,
}

fn valid_target(ip: &str) -> bool {
    ip.parse::<std::net::Ipv4Addr>().is_ok_and(|v| (1..224).contains(&v.octets()[0]))
}

static DECK_OBS_POLLING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static LAST_BRIDGE_DIAG: std::sync::OnceLock<std::sync::Mutex<(bool, String, String)>> = std::sync::OnceLock::new();

fn set_last_bridge_diag(reachable: bool, kind: &str, err: &str) {
    let slot = LAST_BRIDGE_DIAG.get_or_init(|| std::sync::Mutex::new((false, String::new(), String::new())));
    if let Ok(mut g) = slot.lock() {
        *g = (reachable, kind.to_string(), err.to_string());
    }
}

fn get_last_bridge_diag() -> (bool, String, String) {
    LAST_BRIDGE_DIAG
        .get_or_init(|| std::sync::Mutex::new((false, String::new(), String::new())))
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| (false, String::new(), String::new()))
}

pub(crate) fn obs_stream_authorized(state: &SharedState, peer_ip: Option<IpAddr>) -> bool {
    let Some(ip) = peer_ip else { return false; };
    if ip.is_loopback() { return true; }
    let (target_ip, obs_host) = {
        let c = state.config.lock().unwrap_or_else(|e| e.into_inner());
        (c.target_ip.trim().to_string(), c.obs_bridge_host.trim().to_string())
    };
    if let Ok(t) = target_ip.parse::<IpAddr>() {
        return ip == t;
    }
    if target_ip.is_empty() || target_ip.eq_ignore_ascii_case("auto") {
        if let Ok(h) = obs_host.parse::<IpAddr>() {
            if ip == h { return true; }
        }
        if let Ok(comp) = state.companion.lock() {
            if comp.discovered_obs.iter().any(|p| p.ip.parse::<IpAddr>().ok() == Some(ip)) {
                return true;
            }
        }
    }
    false
}

// Only --app windows subscribe. Park their sockets without keeping HTTP workers
// alive or polling timers. A fresh subscription prunes disconnected windows.
static SHELLS: std::sync::Mutex<Vec<TcpStream>> = std::sync::Mutex::new(Vec::new());
const CLOSE_UI: &[u8] = b"data: close\n\n";

fn subscribe_shell(mut stream: TcpStream) {
    if stream.set_nonblocking(true).is_err() { return; }
    let mut shells = SHELLS.lock().unwrap_or_else(|e| e.into_inner());
    shells.retain(|s| matches!(s.peek(&mut [0]), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock));
    if shells.len() >= 8 { return; }
    let header = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n: connected\n\n";
    if stream.write_all(header).is_err() { return; }
    if crate::SHUTTING_DOWN.load(Ordering::Acquire) {
        let _ = stream.write_all(CLOSE_UI);
    } else {
        shells.push(stream);
    }
}

pub(crate) fn close_studio_windows() {
    for mut stream in SHELLS.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
        let _ = stream.write_all(CLOSE_UI);
    }
}

pub fn start_server(state: Arc<SharedState>) -> std::io::Result<()> {
    let port = state.config.lock().unwrap().web_port;
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    thread::spawn(move || {
        let mut workers = Vec::<thread::JoinHandle<()>>::new();
        for res in listener.incoming() {
            let stream = match res {
                Ok(s) => s,
                Err(_) => {
                    thread::sleep(Duration::from_millis(25));
                    continue;
                }
            };
            workers.retain(|h| !h.is_finished());
            if workers.len() >= 32 {
                let mut s = stream;
                let _ = s.set_write_timeout(Some(Duration::from_millis(250)));
                let _ = s.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                continue;
            }
            let st = state.clone();
            workers.push(thread::spawn(move || handle_client(stream, st)));
        }
    });
    Ok(())
}

fn valid_local_authority(host: &str, port: u16) -> bool {
    host.eq_ignore_ascii_case(&format!("127.0.0.1:{port}"))
        || host.eq_ignore_ascii_case(&format!("localhost:{port}"))
}

fn valid_local_origin(origin: &str, port: u16) -> bool {
    origin.strip_prefix("http://").is_some_and(|host| valid_local_authority(host, port))
}

#[cfg(test)]
mod authority_tests {
    use super::*;

    #[test]
    fn studio_identity_probe_accepts_only_our_local_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let state = SharedState::new(crate::config::StudioConfig::default());
        let worker = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            handle_client(stream, state);
        });
        assert!(crate::is_studio_server(port));
        worker.join().unwrap();

        // Match the wildcard bind used by both products; Windows can allow a
        // loopback-only listener alongside a wildcard listener on the same port.
        let occupied = TcpListener::bind("0.0.0.0:0").unwrap();
        let mut cfg = crate::config::StudioConfig::default();
        cfg.web_port = occupied.local_addr().unwrap().port();
        assert!(start_server(SharedState::new(cfg)).is_err());
    }

    #[test]
    fn receiver_must_be_one_explicit_host() {
        assert!(valid_target("192.168.1.20"));
        for ip in ["auto","0.0.0.0","192.168.1.300","224.0.0.1","255.255.255.255",""] {
            assert!(!valid_target(ip));
        }
    }
    #[test]
    fn only_local_browser_origins_are_accepted() {
        assert!(valid_local_origin("http://127.0.0.1:48280", 48280));
        assert!(valid_local_origin("http://localhost:48280", 48280));
        assert!(!valid_local_origin("http://localhost.evil.example:48280", 48280));
        assert!(!valid_local_origin("http://127.0.0.1:1234", 48280));
        assert!(!valid_local_origin("null", 48280));
    }

    #[test]
    fn malformed_url_encoding_does_not_panic() {
        assert_eq!(url_decode_simple("%E0%B8%81"), "ก");
        assert_eq!(url_decode_simple("%ก"), "%ก");
    }

    #[test]
    fn api_meters_and_live_mic_and_unlock_privacy() {
        let mut cfg = crate::config::StudioConfig::default();
        cfg.private_new_apps = true;
        cfg.app_routes.insert("game.exe".into(), AppRoute::Private);
        cfg.mic_dsp.voice_preset = "broadcast".into();
        cfg.mic_dsp.threshold_db = -40.0;
        let state = SharedState::new(cfg);
        assert!(!state.app_audio_allowed.load(Ordering::Acquire));

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let st_srv = state.clone();
        let srv = thread::spawn(move || {
            for _ in 0..3 {
                if let Ok((stream, _)) = listener.accept() {
                    handle_client(stream, st_srv.clone());
                }
            }
        });

        let send_http = |req: &str| -> String {
            let mut c = TcpStream::connect(addr).unwrap();
            c.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            c.write_all(req.as_bytes()).unwrap();
            let mut out = String::new();
            let _ = c.read_to_string(&mut out);
            out
        };

        // 1. GET /api/meters (zero-lock, compact, no mark_ui_active)
        state.mic_meter_enabled.store(true, Ordering::Relaxed);
        SharedState::set_f32(&state.game_peak_bits, 0.5);
        SharedState::set_f32(&state.mic_input_db_bits, -28.4);
        let r1 = send_http(&format!("GET /api/meters HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n", addr.port()));
        assert!(r1.starts_with("HTTP/1.1 200 OK"), "unexpected meters resp: {r1}");
        let b1 = r1.split("\r\n\r\n").nth(1).unwrap_or("");
        assert!(b1.len() < 220, "meters JSON too large: {b1}");
        let v1: serde_json::Value = serde_json::from_str(b1).unwrap();
        assert!((v1["g"].as_f64().unwrap() - 0.5).abs() < 0.01);
        assert!((v1["idb"].as_f64().unwrap() - (-28.4)).abs() < 0.2);
        assert_eq!(v1["fl"].as_u64().unwrap() & (1 << 8), 1 << 8);
        assert_eq!(v1["fl"].as_u64().unwrap() & (1 << 7), 0); // app_audio_allowed still false
        assert!(!state.is_ui_active());

        // 2. POST /api/mic/live updates threshold_db without overwriting voice_preset
        let before_ver = state.config_version.load(Ordering::Acquire);
        let live_body = r#"{"threshold_db":-32.5,"gain_db":3.0}"#;
        let r2 = send_http(&format!(
            "POST /api/mic/live HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{live_body}",
            addr.port(),
            live_body.len()
        ));
        assert!(r2.starts_with("HTTP/1.1 200 OK"), "unexpected mic/live resp: {r2}");
        assert!(state.config_version.load(Ordering::Acquire) > before_ver);
        {
            let c = state.config.lock().unwrap();
            assert!((c.mic_dsp.threshold_db - (-32.5)).abs() < 0.01);
            assert!((c.mic_dsp.gain_db - 3.0).abs() < 0.01);
            assert_eq!(c.mic_dsp.voice_preset, "broadcast");
        }

        // 3. POST /api/mic_meter toggles flag cleanly
        let mm_body = r#"{"enabled":false}"#;
        let r3 = send_http(&format!(
            "POST /api/mic_meter HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{mm_body}",
            addr.port(),
            mm_body.len()
        ));
        assert!(r3.starts_with("HTTP/1.1 200 OK"));
        assert!(!state.mic_meter_enabled.load(Ordering::Relaxed));
        let _ = srv.join();

        // 4. unlock_audio_privacy_to clears strict holds against an isolated temp file
        let tmp_path = std::env::temp_dir().join(format!("pulselune-unlock-priv-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&tmp_path);
        unlock_audio_privacy_to(&state, &tmp_path).unwrap();
        let _ = std::fs::remove_file(&tmp_path);
        assert!(state.app_audio_allowed.load(Ordering::Acquire));
        let c = state.config.lock().unwrap();
        assert!(!c.private_new_apps);
        assert_eq!(c.route_for("game.exe"), AppRoute::Game);
    }

    #[test]
    fn cam_preview_returns_409_when_disabled() {
        let mut cfg = crate::config::StudioConfig::default();
        cfg.camera.enabled = false;
        let state = SharedState::new(cfg);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let st_srv = state.clone();
        let srv = thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                handle_client(stream, st_srv);
            }
        });
        let mut c = TcpStream::connect(addr).unwrap();
        c.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let req = format!(
            "GET /api/cam/preview HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            addr.port()
        );
        c.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        let _ = c.read_to_string(&mut out);
        assert!(out.starts_with("HTTP/1.1 409 Conflict"), "unexpected resp: {out}");
        let _ = srv.join();
    }

    #[test]
    #[ignore]
    fn live_e2e_harness() {
        let port: u16 = std::env::var("PL_E2E_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(48380);
        let stop_file = std::env::var("PL_E2E_STOP").unwrap_or_default();
        let mut cfg = crate::config::StudioConfig::default();
        cfg.web_port = port;
        cfg.game_port = 48400;
        cfg.chat_port = 48401;
        cfg.mic_port = 48402;
        cfg.return_port = 48403;
        cfg.music_port = 48404;
        cfg.setup_completed = true;
        cfg.save().expect("save isolated e2e config");
        let state = crate::config::SharedState::new(cfg);
        start_server(state.clone()).expect("start isolated e2e server");
        crate::audio::start_audio_engine(state.clone());
        crate::camera::start_camera_engine(state.clone());
        crate::companion::start_companion_and_discovery(state.clone());
        println!("READY:{port}");
        while stop_file.is_empty() || !std::path::Path::new(&stop_file).exists() {
            std::thread::sleep(Duration::from_millis(100));
        }
        crate::screen::set_active(false);
        crate::companion::stop_discovery();
    }
}

/// Read one HTTP/1.1 request from a persistent keep-alive buffer.
/// Returns `(method, raw_path, body, keep_alive)`.
fn read_http_request_with_auth(
    stream: &mut TcpStream,
    buf: &mut Vec<u8>,
) -> Option<(String, String, String, bool, Option<String>, bool, bool, Option<u16>)> {
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_len = 0usize;
    let mut keep_alive = true;
    let mut bearer: Option<String> = None;
    let mut prefer_h264 = false;
    let mut prefer_hevc = false;
    let mut udp_video_port: Option<u16> = None;

    loop {
        if header_end.is_none() {
            if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                header_end = Some(pos + 4);
                let hdr_str = String::from_utf8_lossy(&buf[..pos]);
                let local_port = stream.peer_addr().ok()
                    .filter(|a| a.ip().is_loopback())
                    .and_then(|_| stream.local_addr().ok()).map(|a| a.port());
                let mut valid_host = local_port.is_none();
                let mut seen_host = false;
                let mut seen_cl = false;
                let mut host_hdr = String::new();
                let mut origin_hdr: Option<String> = None;
                for line in hdr_str.lines() {
                    if let Some((k, v)) = line.split_once(':') {
                        let kl = k.trim();
                        if kl.eq_ignore_ascii_case("transfer-encoding") && v.to_ascii_lowercase().contains("chunked") {
                            return None;
                        }
                        if kl.eq_ignore_ascii_case("host") {
                            if seen_host { return None; }
                            seen_host = true;
                            host_hdr = v.trim().to_string();
                            if let Some(port) = local_port {
                                valid_host = valid_local_authority(&host_hdr, port);
                            }
                        } else if kl.eq_ignore_ascii_case("origin") {
                            if let Some(port) = local_port {
                                if !valid_local_origin(v.trim(), port) {
                                    return None;
                                }
                            } else {
                                origin_hdr = Some(v.trim().to_string());
                            }
                        }
                        if kl.eq_ignore_ascii_case("authorization") {
                            if let Some(tok) = v.trim().strip_prefix("Bearer ").or_else(|| v.trim().strip_prefix("bearer ")) {
                                bearer = Some(tok.trim().to_string());
                            }
                        } else if kl.eq_ignore_ascii_case("x-pulselune-h264") {
                            prefer_h264 = v.trim() == "1";
                        } else if kl.eq_ignore_ascii_case("x-pulselune-hevc") {
                            prefer_hevc = v.trim() == "1";
                        } else if kl.eq_ignore_ascii_case("x-pulselune-udp-video") {
                            udp_video_port = v.trim().parse::<u16>().ok().filter(|&p| p >= 1024);
                        } else if kl.eq_ignore_ascii_case("content-length") {
                            if seen_cl { return None; }
                            seen_cl = true;
                            content_len = v.trim().parse().ok()?;
                            if content_len > 262_144 { return None; }
                        } else if kl.eq_ignore_ascii_case("connection") {
                            if v.to_ascii_lowercase().contains("close") {
                                keep_alive = false;
                            }
                        }
                    }
                }
                if !valid_host { return None; }
                // Reject cross-site LAN browser CSRF where Origin host does not match request Host.
                if local_port.is_none() {
                    if let Some(orig) = origin_hdr {
                        let orig_host = orig.strip_prefix("http://").or_else(|| orig.strip_prefix("https://")).unwrap_or("");
                        if orig_host.is_empty() || host_hdr.is_empty() || !orig_host.eq_ignore_ascii_case(&host_hdr) {
                            return None;
                        }
                    }
                }
            }
        }
        if let Some(hend) = header_end {
            if buf.len() >= hend + content_len {
                break;
            }
        }
        if buf.len() > 262_144 {
            return None;
        }
        let n = match stream.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => n,
            Err(_) => return None,
        };
        buf.extend_from_slice(&chunk[..n]);
    }

    let hend = header_end?;
    let total = hend + content_len;
    let hdr_str = String::from_utf8_lossy(&buf[..hend]);
    let first = hdr_str.lines().next()?;
    let mut parts = first.split_whitespace();
    let method = parts.next()?.to_string();
    let path = parts.next()?.to_string();
    if let Some(ver) = parts.next() {
        if ver.eq_ignore_ascii_case("HTTP/1.0") {
            keep_alive = false;
        }
    }
    let body = String::from_utf8_lossy(&buf[hend..total]).into_owned();
    buf.drain(..total);
    Some((method, path, body, keep_alive, bearer, prefer_h264, prefer_hevc, udp_video_port))
}

fn url_decode_simple(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(hex) = std::str::from_utf8(&b[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
                }
            }
        } else if b[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn serve_obs_cam_stream(mut stream: TcpStream, state: Arc<SharedState>) {
    let _ = stream.set_nodelay(true);
    // Cap kernel TCP send buffer to 128 KB so congestion drops stale MJPEG instead of queuing 0.5-1.7 s!
    pulselink_proto::tune_tcp_buffers(&stream, 128 * 1024, 0);
    pulselink_proto::enable_tcp_keepalive(&stream, 2000, 1000);
    // Tight 250 ms write timeout prevents stalling behind slow Wi-Fi sockets.
    let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));

    let hdr = "HTTP/1.1 200 OK\r\nContent-Type: application/x-pulselink-cam\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n";
    if stream.write_all(hdr.as_bytes()).is_err() {
        return;
    }

    // RAII guard increments OBS viewer count; dropping it on disconnect turns webcam LED OFF!
    let _guard = CamViewerGuard::acquire(true);
    let hub = camera::hub();
    let mut last_seq = 0u64;
    let mut last_keepalive = Instant::now();
    let mut tx_buf: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut cfg_ver_seen = u64::MAX;
    let mut snap_cam = state.config.lock().unwrap_or_else(|e| e.into_inner()).effective_camera();
    let mut snap_panic = state.config.lock().unwrap_or_else(|e| e.into_inner()).panic_active;
    let mut last_auth_check = Instant::now();

    loop {
        let peer = stream.peer_addr().ok().map(|a| a.ip());
        let cur_ver = state.config_version.load(Ordering::Acquire);
        if cur_ver != cfg_ver_seen {
            cfg_ver_seen = cur_ver;
            if let Ok(c) = state.config.try_lock() {
                snap_panic = c.panic_active;
                snap_cam = c.effective_camera();
            }
            if !obs_stream_authorized(&state, peer) {
                break;
            }
            last_auth_check = Instant::now();
        } else if last_auth_check.elapsed() >= Duration::from_millis(500) {
            if !obs_stream_authorized(&state, peer) {
                break;
            }
            last_auth_check = Instant::now();
        }
        if let Some(frame) = hub.wait_next_frame(last_seq, Duration::from_millis(300)) {
            // Wi-Fi Congestion Latest-Frame Drop: if a newer frame is already published, skip stale one!
            if hub.latest_seq() > frame.seq && !frame.privacy_muted {
                last_seq = frame.seq;
                state.cam_dropped_frames.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            last_seq = frame.seq;
            let muted = frame.privacy_muted || snap_panic || !snap_cam.enabled || snap_cam.privacy_muted;
            let mut flags = 0u8;
            if muted {
                flags |= CAM_FLAG_PRIVACY_MUTED;
            }
            if frame.mirror {
                flags |= CAM_FLAG_MIRROR;
            }
            let payload_len = if muted {
                0
            } else {
                frame.jpeg.len() as u32
            };
            let pkt_hdr = CamFrameHeader {
                flags,
                width: frame.width,
                height: frame.height,
                fps: frame.fps,
                sync_offset_ms: frame.lip_sync_ms,
                payload_len,
            };
            // Coalesce 20-byte header + JPEG body into one TCP write (no tiny extra TCP segment!).
            tx_buf.clear();
            tx_buf.extend_from_slice(&pkt_hdr.encode());
            if payload_len > 0 {
                tx_buf.extend_from_slice(&frame.jpeg);
            }
            if stream.write_all(&tx_buf).is_err() {
                break;
            }
            last_keepalive = Instant::now();
        } else if last_keepalive.elapsed() >= Duration::from_millis(500) {
            // Periodic privacy/keepalive heartbeat detects closed OBS TCP socket promptly (faster LED-off!).
            let mut flags = 0u8;
            if snap_cam.privacy_muted || !snap_cam.enabled || snap_panic {
                flags |= CAM_FLAG_PRIVACY_MUTED;
            }
            if snap_cam.mirror {
                flags |= CAM_FLAG_MIRROR;
            }
            let hb = CamFrameHeader {
                flags,
                width: snap_cam.width.min(3840) as u16,
                height: snap_cam.height.min(2160) as u16,
                fps: snap_cam.fps.min(120) as u16,
                sync_offset_ms: snap_cam.lip_sync_ms.clamp(-500, 500) as i16,
                payload_len: 0,
            };
            if stream.write_all(&hb.encode()).is_err() {
                break;
            }
            last_keepalive = Instant::now();
        }
    }
}

fn is_tcp_peer_closed(stream: &TcpStream) -> bool {
    let mut b = [0u8; 1];
    match stream.peek(&mut b) {
        Ok(0) => true,
        Ok(_) => false,
        Err(e)
            if e.kind() == std::io::ErrorKind::WouldBlock
                || e.kind() == std::io::ErrorKind::TimedOut =>
        {
            false
        }
        Err(_) => true,
    }
}

fn serve_mjpeg_preview(mut stream: TcpStream, state: &SharedState) {
    let blocked_now = state
        .config
        .lock()
        .map(|c| c.panic_active || !c.camera.enabled || c.camera.privacy_muted)
        .unwrap_or(true);
    if blocked_now {
        let body = br#"{"ok":false,"error":"Camera is disabled or privacy blackout is active"}"#;
        send(&mut stream, "409 Conflict", "application/json", body, false, false);
        return;
    }

    let _ = stream.set_nodelay(true);
    pulselink_proto::tune_tcp_buffers(&stream, 128 * 1024, 0);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));

    let hdr = "HTTP/1.1 200 OK\r\nContent-Type: multipart/x-mixed-replace; boundary=pulselinkframe\r\nCache-Control: no-store, no-cache\r\nConnection: close\r\n\r\n";
    if stream.write_all(hdr.as_bytes()).is_err() {
        return;
    }

    let _guard = CamViewerGuard::acquire(false);
    let hub = camera::hub();
    let mut last_seq = 0u64;
    let mut last_sent = Instant::now() - Duration::from_millis(100);
    let mut tx_buf: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut sent_any = false;
    let started = Instant::now();

    loop {
        if is_tcp_peer_closed(&stream) {
            break;
        }
        if !sent_any && started.elapsed() >= Duration::from_millis(1800) {
            let has_err = state
                .camera_status
                .try_lock()
                .map(|cs| !cs.last_error.is_empty())
                .unwrap_or(false);
            if has_err {
                break;
            }
        }
        if let Some(frame) = hub.wait_next_frame(last_seq, Duration::from_millis(250)) {
            let blocked = state
                .config
                .try_lock()
                .map(|c| c.panic_active || !c.camera.enabled || c.camera.privacy_muted)
                .unwrap_or(false);
            if blocked || frame.privacy_muted || frame.jpeg.is_empty() {
                last_seq = frame.seq;
                continue;
            }
            // Only cap above ~30 fps; update `last_seq` ONLY when actually sent so 30 fps cams stay 30 fps!
            if last_sent.elapsed() < Duration::from_millis(32) {
                continue;
            }
            last_seq = frame.seq;
            last_sent = Instant::now();
            tx_buf.clear();
            let _ = write!(
                tx_buf,
                "--pulselinkframe\r\nContent-Type: image/jpeg\r\nContent-Length: {}\r\n\r\n",
                frame.jpeg.len()
            );
            tx_buf.extend_from_slice(&frame.jpeg);
            tx_buf.extend_from_slice(b"\r\n");
            if stream.write_all(&tx_buf).is_err() {
                break;
            }
            sent_any = true;
        }
    }
}

fn unlock_audio_privacy_to(state: &SharedState, path: &std::path::Path) -> Result<(), String> {
    let mut current = state.config.lock().unwrap();
    let mut cfg = current.clone();
    cfg.private_new_apps = false;
    cfg.private_audio_apps.clear();
    for route in cfg.app_routes.values_mut() {
        if *route == crate::config::AppRoute::Private {
            *route = crate::config::AppRoute::Game;
        }
    }
    for ctrl in cfg.app_controls.values_mut() {
        ctrl.obs_muted = false;
    }
    let res = cfg.save_into_active_profile_to(path);
    if res.is_ok() {
        *current = cfg;
        state.sync_hot_atomics_from_cfg(&current);
        state.config_dirty.store(true, Ordering::Relaxed);
    }
    res
}

fn handle_client(mut stream: TcpStream, state: Arc<SharedState>) {
    let peer_ip = stream.peer_addr().ok().map(|a| a.ip());
    let _ = stream.set_nodelay(true);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
    let mut rx_buf = Vec::with_capacity(4096);

    loop {
        let Some((method, raw_path, body, keep_alive, bearer, prefer_h264, prefer_hevc, udp_video_port)) =
            read_http_request_with_auth(&mut stream, &mut rx_buf)
        else {
            return;
        };
        let (path, query) = raw_path.split_once('?').unwrap_or((&raw_path, ""));

        // Never expose the full Sender settings UI on LAN.
        // Only the paired/scoped PulseLune Deck endpoints and allowed OBS streams are reachable.
        if !peer_ip.is_some_and(|ip| ip.is_loopback()) {
            let lan_ok = match (method.as_str(), path) {
                ("GET", "/deck") => send(&mut stream, "200 OK", "text/html; charset=utf-8", DECK_HTML, false, keep_alive),
                ("GET", "/glass.css") => send(&mut stream, "200 OK", "text/css; charset=utf-8", include_bytes!("../../../ui/glass.css"), false, keep_alive),
                ("GET", "/l10n.js") => send(&mut stream, "200 OK", "text/javascript; charset=utf-8", L10N_JS, false, keep_alive),
                ("GET", "/icon.png") => send(&mut stream, "200 OK", "image/png", APP_ICON_PNG, true, keep_alive),
                ("GET", "/favicon.ico") => send(&mut stream, "200 OK", "image/x-icon", APP_ICO, true, keep_alive),
                ("GET", "/manifest.webmanifest") => send(&mut stream, "200 OK", "application/manifest+json", WEB_MANIFEST, true, keep_alive),
                ("GET", "/fonts/sarabun.css") => send(&mut stream, "200 OK", "text/css", FONT_CSS, true, keep_alive),
                ("GET", p) if p.starts_with("/fonts/") => {
                    if let Some(b) = serve_font_bytes(p) {
                        send(&mut stream, "200 OK", "font/woff2", b, true, keep_alive)
                    } else {
                        send(&mut stream, "404 Not Found", "text/plain", b"Not Found", false, keep_alive)
                    }
                }
                ("POST", "/api/deck/pair") => handle_deck_pair(&mut stream, &state, &body, keep_alive),
                ("GET", "/api/deck/state") => handle_deck_state(&mut stream, &state, bearer.as_deref(), keep_alive),
                ("GET", "/api/deck/layout") => handle_deck_layout_get(&mut stream, &state, bearer.as_deref(), keep_alive),
                ("POST", "/api/deck/command") => handle_deck_command(&mut stream, &state, bearer.as_deref(), &body, keep_alive),
                _ => {
                    let authorized = obs_stream_authorized(&state, peer_ip);
                    if authorized && method == "GET" && path == "/stream/cam" {
                        serve_obs_cam_stream(stream, state);
                        return;
                    }
                    if authorized && method == "GET" && path == "/stream/screen" {
                        let src = pulselink_proto::extract_query_param(query, "source").unwrap_or("primary");
                        screen::serve_slot_ex(stream, state, src, prefer_h264, prefer_hevc, udp_video_port);
                        return;
                    }
                    if authorized && method == "GET" && path == "/api/state" {
                        let cfg = state.config.lock().unwrap();
                        let summary = serde_json::json!({
                            "version": APP_VERSION,
                            "streaming": state.streaming.load(Ordering::Relaxed),
                            "config": { "network_mode": cfg.network_mode, "frame_ms": cfg.frame_ms }
                        });
                        drop(cfg);
                        let bytes = serde_json::to_vec(&summary).unwrap_or_default();
                        send(&mut stream, "200 OK", "application/json", &bytes, false, keep_alive)
                    } else {
                        send(&mut stream, "403 Forbidden", "text/plain", b"Forbidden", false, false);
                        return;
                    }
                }
            };
            if !lan_ok || !keep_alive {
                return;
            }
            continue;
        }

        let ok = match (method.as_str(), path) {
            ("GET", "/api/ui/lifecycle") => {
                subscribe_shell(stream);
                return;
            }
            ("GET", "/api/logs/sender-video") | ("GET", "/api/logs/sender") => match crate::video_log::export() {
                Ok(data) if data.is_empty() => send(&mut stream,"204 No Content","text/plain",b"",false,keep_alive),
                Ok(data) => send_with_headers(&mut stream,"200 OK","application/x-ndjson",&data,false,keep_alive,
                    "Content-Disposition: attachment; filename=PulseLune-Sender.jsonl\r\n"),
                Err(_) => send(&mut stream,"500 Internal Server Error","text/plain",b"Log unavailable",false,keep_alive),
            },
            ("GET", "/api/logs/network") => {
                let data = crate::net_bench::export_network_jsonl();
                if data.is_empty() {
                    send(&mut stream, "204 No Content", "text/plain", b"", false, keep_alive)
                } else {
                    send_with_headers(
                        &mut stream,
                        "200 OK",
                        "application/x-ndjson",
                        &data,
                        false,
                        keep_alive,
                        "Content-Disposition: attachment; filename=PulseLune-Network.jsonl\r\n",
                    )
                }
            }
            ("GET", "/api/logs/audio") => {
                let snap = {
                    let c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                    serde_json::json!({
                        "event": "audio_snapshot",
                        "unix_ms": crate::video_log::unix_ms_now(),
                        "frame_ms": c.frame_ms,
                        "return_enabled": c.return_enabled,
                        "return_active": state.return_active.load(Ordering::Relaxed),
                        "return_packets_recv": state.return_packets_recv.load(Ordering::Relaxed),
                        "mic_enabled": !c.mic_muted && !c.mic_device_id.is_empty(),
                        "rnnoise_enabled": c.mic_dsp.rnnoise_enabled,
                        "last_error": crate::video_log::redact_text(&state.last_error.lock().map(|e| e.clone()).unwrap_or_default()),
                        "av_sync_measured": false,
                    })
                };
                let mut data = crate::video_log::export_audio().unwrap_or_default();
                data.extend_from_slice(snap.to_string().as_bytes());
                data.push(b'\n');
                send_with_headers(
                    &mut stream,
                    "200 OK",
                    "application/x-ndjson",
                    &data,
                    false,
                    keep_alive,
                    "Content-Disposition: attachment; filename=PulseLune-Audio.jsonl\r\n",
                )
            }
            ("GET", "/api/logs/obs") => {
                let (b_host, b_port, b_tok) = resolve_obs_bridge_target(&state);
                if b_host.trim().is_empty() || b_tok.trim().is_empty() {
                    send(&mut stream, "503 Service Unavailable", "application/json",
                        br#"{"ok":false,"error":"OBS Control Bridge not paired"}"#, false, keep_alive)
                } else {
                    match crate::obs_bridge::call_bridge(&b_host, b_port, serde_json::json!({
                        "op": "export_logs",
                        "token": b_tok,
                        "request_id": format!("logs-obs-{}", crate::video_log::unix_ms_now()),
                        "issued_at_ms": crate::video_log::unix_ms_now(),
                    })) {
                        Ok(v) if v["ok"].as_bool() == Some(true) => {
                            let bytes = serde_json::to_vec_pretty(&v).unwrap_or_default();
                            send_with_headers(&mut stream, "200 OK", "application/json", &bytes, false, keep_alive,
                                "Content-Disposition: attachment; filename=PulseLune-OBS-Receiver.json\r\n")
                        }
                        Ok(v) => send(&mut stream, "502 Bad Gateway", "application/json", v.to_string().as_bytes(), false, keep_alive),
                        Err(e) => {
                            let err = serde_json::json!({"ok": false, "error": format!("OBS unreachable: {e}")});
                            send(&mut stream, "503 Service Unavailable", "application/json", err.to_string().as_bytes(), false, keep_alive)
                        }
                    }
                }
            }
            ("GET", "/api/logs/bundle") => {
                let sender_video = crate::video_log::export().unwrap_or_default();
                let sender_events = crate::video_log::export_sender_events().unwrap_or_default();
                let network = crate::net_bench::export_network_jsonl();
                let bench_hist = crate::net_bench::export_benchmark_history_json();
                let audio_log = crate::video_log::export_audio().unwrap_or_default();
                let (b_host, b_port, b_tok) = resolve_obs_bridge_target(&state);
                let (obs_bytes, obs_included) = if !b_host.trim().is_empty() && !b_tok.trim().is_empty() {
                    match crate::obs_bridge::call_bridge(&b_host, b_port, serde_json::json!({
                        "op": "export_logs",
                        "token": b_tok,
                        "request_id": format!("logs-zip-{}", crate::video_log::unix_ms_now()),
                        "issued_at_ms": crate::video_log::unix_ms_now(),
                    })) {
                        Ok(v) if v["ok"].as_bool() == Some(true) => (serde_json::to_vec_pretty(&v).unwrap_or_default(), true),
                        Ok(v) => (format!("OBS export error: {}\n", v["error"].as_str().unwrap_or("unknown")).into_bytes(), false),
                        Err(e) => (format!("OBS unreachable: {e}\n").into_bytes(), false),
                    }
                } else {
                    (b"OBS Control Bridge not paired\n".to_vec(), false)
                };
                let sanitized_cfg = {
                    let c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                    serde_json::to_vec_pretty(&serde_json::json!({
                        "version": env!("CARGO_PKG_VERSION"),
                        "network_mode": c.network_mode,
                        "frame_ms": c.frame_ms,
                        "fps": c.screen.fps,
                        "max_width": c.screen.max_width,
                        "codec": c.screen.codec,
                        "bitrate_kbps": c.screen.bitrate_kbps,
                        "adaptive": c.screen.adaptive,
                        "private_audio_count": c.private_audio_apps.len(),
                        "private_video_count": c.private_video_apps.len(),
                        "return_enabled": c.return_enabled,
                        "mic_enabled": !c.mic_muted && !c.mic_device_id.is_empty(),
                    })).unwrap_or_default()
                };
                let manifest = serde_json::to_vec_pretty(&serde_json::json!({
                    "schema": 1,
                    "product": "PulseLune Studio",
                    "version": env!("CARGO_PKG_VERSION"),
                    "generated_unix_ms": crate::video_log::unix_ms_now(),
                    "lost_log_records": crate::video_log::lost_log_records(),
                    "obs_included": obs_included,
                    "redacted": ["tokens", "pins", "passwords", "stream_keys", "ssids", "bssids", "user_paths", "private_app_names"],
                })).unwrap_or_default();
                let obs_entry_name = if obs_included { "obs-receiver.json" } else { "obs-unavailable.txt" };
                let zip = crate::video_log::build_zip_store(&[
                    ("manifest.json", &manifest),
                    ("sanitized-config.json", &sanitized_cfg),
                    ("sender-video.jsonl", &sender_video),
                    ("sender-events.jsonl", &sender_events),
                    ("network.jsonl", &network),
                    ("benchmark-history.json", &bench_hist),
                    ("audio.jsonl", &audio_log),
                    (obs_entry_name, &obs_bytes),
                ]);
                let fname = format!("PulseLune-Diagnostics-{}.zip", crate::video_log::unix_ms_now());
                let hdr = format!("Content-Disposition: attachment; filename={fname}\r\n");
                send_with_headers(&mut stream, "200 OK", "application/zip", &zip, false, keep_alive, &hdr)
            }
            ("GET", "/api/net/metrics") => {
                let (b_host, _, _) = resolve_obs_bridge_target(&state);
                crate::net_bench::validate_capacity_context(&b_host);
                let (streaming, is_wifi, is_hevc) = {
                    let c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                    let s = screen::status();
                    let w = c.network_mode == "wifi"
                        || state.companion.lock().map(|m| m.detected_link_type == "wifi").unwrap_or(false);
                    (s["active"].as_bool().unwrap_or(false), w, c.screen.codec == "hevc")
                };
                let v = crate::net_bench::net_metrics_json(streaming, is_wifi, is_hevc);
                send(&mut stream, "200 OK", "application/json", v.to_string().as_bytes(), false, keep_alive)
            }
            ("GET", "/api/net/recommend") => {
                let (is_wifi, is_hevc) = {
                    let c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                    let w = c.network_mode == "wifi"
                        || state.companion.lock().map(|m| m.detected_link_type == "wifi").unwrap_or(false);
                    (w, c.screen.codec == "hevc")
                };
                let v = serde_json::to_value(crate::net_bench::current_recommend(is_wifi, is_hevc)).unwrap_or_default();
                send(&mut stream, "200 OK", "application/json", v.to_string().as_bytes(), false, keep_alive)
            }
            ("GET", "/api/net/bench/status") => {
                let v = crate::net_bench::bench_status_json();
                send(&mut stream, "200 OK", "application/json", v.to_string().as_bytes(), false, keep_alive)
            }
            ("POST", "/api/net/bench/cancel") => {
                crate::net_bench::cancel_network_benchmark();
                send(&mut stream, "200 OK", "application/json", br#"{"ok":true}"#, false, keep_alive)
            }
            ("POST", "/api/net/bench/start") => {
                #[derive(Deserialize, Default)]
                struct BenchReq {
                    duration_ms: Option<u64>,
                    target_mbps: Option<u32>,
                    adaptive: Option<bool>,
                    confirm_during_live: Option<bool>,
                }
                let req: BenchReq = serde_json::from_str(&body).unwrap_or_default();
                if screen::status()["active"].as_bool().unwrap_or(false) && !req.confirm_during_live.unwrap_or(false) {
                    send(
                        &mut stream,
                        "409 Conflict",
                        "application/json",
                        br#"{"ok":false,"error":"Streaming is active; confirm_during_live required before bandwidth stress test"}"#,
                        false,
                        keep_alive,
                    )
                } else {
                    let (b_host, b_port, b_tok) = resolve_obs_bridge_target(&state);
                    let adaptive = req.adaptive.unwrap_or(true);
                    match crate::net_bench::start_network_benchmark_ex(
                        b_host,
                        b_port,
                        b_tok,
                        req.duration_ms.unwrap_or(if adaptive { 1200 } else { 3000 }),
                        req.target_mbps.unwrap_or(200),
                        adaptive,
                    ) {
                        Ok(()) => send(&mut stream, "200 OK", "application/json", br#"{"ok":true,"started":true}"#, false, keep_alive),
                        Err(e) => send_bad_request(&mut stream, &e, keep_alive),
                    }
                }
            }
            ("GET", "/api/identity") => send(
                &mut stream, "200 OK", "application/json",
                br#"{"product":"pulselune-studio","api":1}"#, false, keep_alive,
            ),
            ("GET", "/stream/cam") => {
                serve_obs_cam_stream(stream, state);
                return;
            }
            ("GET", "/stream/screen") => {
                let src = pulselink_proto::extract_query_param(query, "source").unwrap_or("primary");
                screen::serve_slot_ex(stream, state, src, prefer_h264, prefer_hevc, udp_video_port);
                return;
            }
            ("GET", "/api/hardware/encoders") => {
                let report = crate::encoder::probe_hardware_encoders();
                let bytes = serde_json::to_vec(&report).unwrap_or_default();
                send(&mut stream, "200 OK", "application/json", &bytes, false, keep_alive)
            }
            ("POST", "/api/discover/rescan") => {
                crate::companion::trigger_rescan();
                send(&mut stream, "200 OK", "application/json", br#"{"ok":true}"#, false, keep_alive)
            }
            ("GET", "/api/net/health") => {
                let info = query_windows_net_health();
                send(&mut stream, "200 OK", "application/json", info.to_string().as_bytes(), false, keep_alive)
            }
            ("POST", "/api/preflight/network") => {
                // Non-intrusive `bus_id = 0xFE` RTT probe does not touch live audio peers, so allow while streaming.
                let (gp, cp, mp, musp) = {
                    let c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                    (c.game_port, c.chat_port, c.mic_port, c.music_port)
                };
                let ip = state.effective_target_ip();
                let link = state.companion.lock().unwrap_or_else(|e| e.into_inner()).detected_link_type.clone();
                let mut port_probed = gp;
                let mut last_rep = None;
                for &p in &[gp, cp, mp, musp] {
                    match crate::encoder::run_preflight_network_test(&ip, p, &link, 3) {
                        Ok(rep) => {
                            let ok_recv = rep.probes_received > 0;
                            port_probed = p;
                            last_rep = Some(rep);
                            if ok_recv {
                                break;
                            }
                        }
                        Err(e) => {
                            send_bad_request(&mut stream, &e, keep_alive);
                            last_rep = None;
                            break;
                        }
                    }
                }
                if let Some(rep) = last_rep {
                    let (b_host, b_port, _) = resolve_obs_bridge_target(&state);
                    let (bridge_ok, bridge_kind, bridge_err) = if b_host.is_empty() {
                        (false, "unconfigured".to_string(), "No OBS host configured".to_string())
                    } else {
                        match crate::obs_bridge::call_bridge(&b_host, b_port, serde_json::json!({"op": "hello"})) {
                            Ok(v) if v["ok"].as_bool() == Some(true) => (true, String::new(), String::new()),
                            Ok(v) => {
                                let em = v["error"].as_str().unwrap_or("Bridge error").to_string();
                                (false, crate::obs_bridge::classify_bridge_error(&em).to_string(), em)
                            }
                            Err(e) => (false, crate::obs_bridge::classify_bridge_error(&e).to_string(), e),
                        }
                    };
                    set_last_bridge_diag(bridge_ok, &bridge_kind, &bridge_err);
                    let mut val = serde_json::to_value(&rep).unwrap_or_default();
                    if let Some(obj) = val.as_object_mut() {
                        obj.insert("port_probed".into(), serde_json::json!(port_probed));
                        obj.insert("bridge_tcp_ok".into(), serde_json::json!(bridge_ok));
                        obj.insert("bridge_port".into(), serde_json::json!(b_port));
                        obj.insert("bridge_error_kind".into(), serde_json::json!(bridge_kind));
                        obj.insert("bridge_error".into(), serde_json::json!(bridge_err));
                    }
                    send(&mut stream, "200 OK", "application/json", val.to_string().as_bytes(), false, keep_alive)
                } else {
                    true
                }
            }
            ("POST", "/api/perf/config") => {
                #[derive(Deserialize)]
                struct PerfReq {
                    perf_mode: Option<crate::encoder::PerfMode>,
                    game_intent: Option<crate::encoder::GameIntent>,
                    max_queue_mb: Option<u32>,
                }
                let result = serde_json::from_str::<PerfReq>(&body)
                    .map_err(|e| e.to_string())
                    .and_then(|r| {
                        let mut cur = state.config.lock().unwrap();
                        let mut next = cur.clone();
                        if let Some(m) = r.perf_mode { next.perf_mode = m; }
                        if let Some(g) = r.game_intent { next.game_intent = g; }
                        if let Some(mb) = r.max_queue_mb { next.max_queue_mb = mb.clamp(4, 128); }
                        next.save()?;
                        *cur = next;
                        state.bump_config_version();
                        Ok(())
                    });
                send_save_result(&mut stream, result, keep_alive)
            }
            ("GET", "/api/screen/displays") => {
                let value = match screen::display_list() {
                    Ok(displays) => serde_json::json!({"displays": displays}),
                    Err(error) => serde_json::json!({"displays": [], "error": error}),
                };
                send(&mut stream, "200 OK", "application/json", value.to_string().as_bytes(), false, keep_alive)
            }
            ("GET", "/api/screen/sources") => {
                let cfg = state.config.lock().unwrap().clone();
                let value = screen::list_sources(&cfg);
                send(&mut stream, "200 OK", "application/json", value.to_string().as_bytes(), false, keep_alive)
            }
            ("POST", "/api/screen/preview") => {
                let cfg = state.config.lock().unwrap().clone();
                let proposed = if body.trim().is_empty() || body.trim() == "{}" {
                    cfg.screen.clone()
                } else {
                    match serde_json::from_str::<ScreenConfig>(&body) {
                        Ok(s) if s.valid() => s,
                        Ok(_) => {
                            send_bad_request(&mut stream, "Invalid screen preview config", keep_alive);
                            continue;
                        }
                        Err(e) => {
                            send_bad_request(&mut stream, &e.to_string(), keep_alive);
                            continue;
                        }
                    }
                };
                match screen::capture_preview_jpeg(&cfg, &proposed) {
                    Ok(pf) => {
                        let extra = format!(
                            "X-PulseLune-Source-Width: {}\r\nX-PulseLune-Source-Height: {}\r\nX-PulseLune-Preview-Backend: {}\r\n",
                            pf.source_width, pf.source_height, pf.backend
                        );
                        send_with_headers(
                            &mut stream,
                            "200 OK",
                            "image/jpeg",
                            &pf.jpeg,
                            false,
                            keep_alive,
                            &extra,
                        )
                    }
                    Err(error) => send_save_result(&mut stream, Err(error), keep_alive),
                }
            }
            ("POST", "/api/screen/privacy") => {
                #[derive(Deserialize)]
                struct VideoPrivacyReq { exe_name: String, private: bool }
                let result = serde_json::from_str::<VideoPrivacyReq>(&body)
                    .map_err(|e| e.to_string())
                    .and_then(|r| {
                        let key = r.exe_name.trim().to_lowercase();
                        if key.is_empty() || key.len() > 260 { return Err("Invalid executable name".into()); }
                        let mut current = state.config.lock().unwrap();
                        let mut next = current.clone();
                        if r.private { next.private_video_apps.insert(key.clone()); } else { next.private_video_apps.remove(&key); }
                        next.save()?;
                        if r.private
                            && ((next.screen.source_kind == crate::config::CaptureSourceKind::Window
                                && next.screen.target_exe.eq_ignore_ascii_case(&key))
                                || next.screen.secondary_sources.iter().any(|s| {
                                    s.source_kind == crate::config::CaptureSourceKind::Window
                                        && s.target_exe.eq_ignore_ascii_case(&key)
                                }))
                        {
                            screen::set_active(false);
                        }
                        *current = next;
                        state.sync_hot_atomics_from_cfg(&current);
                        Ok(())
                    });
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/screen/stage") => {
                #[derive(Deserialize)]
                struct StageReq {
                    screen: ScreenConfig,
                    linked_audio_exe: Option<String>,
                    linked_audio_route: Option<AppRoute>,
                }
                let result = serde_json::from_str::<StageReq>(&body)
                    .map_err(|e| e.to_string())
                    .and_then(|r| {
                        let cfg = state.config.lock().unwrap();
                        let link = match (r.linked_audio_exe, r.linked_audio_route) {
                            (Some(exe), Some(route)) if !exe.trim().is_empty() => Some((exe.trim().to_lowercase(), route)),
                            _ => None,
                        };
                        screen::stage_transition(&cfg, r.screen, link)
                    });
                match result {
                    Ok(diff) => send(&mut stream, "200 OK", "application/json", diff.to_string().as_bytes(), false, keep_alive),
                    Err(error) => send_save_result(&mut stream, Err(error), keep_alive),
                }
            }
            ("POST", "/api/screen/commit") => {
                #[derive(Deserialize)]
                struct CommitReq { transition_id: u64 }
                let result = serde_json::from_str::<CommitReq>(&body)
                    .map_err(|e| e.to_string())
                    .and_then(|r| {
                        let staged = screen::take_staged_transition(r.transition_id)?;
                        let mut current = state.config.lock().unwrap();
                        let mut next = current.clone();
                        if staged.proposed_screen.source_kind == crate::config::CaptureSourceKind::Window
                            && next.is_video_private(&staged.proposed_screen.target_exe)
                        {
                            screen::set_active(false);
                            return Err("Target window became private; switched to placeholder".into());
                        }
                        next.screen = staged.proposed_screen;
                        if let Some((exe, route)) = staged.linked_audio_route {
                            next.app_routes.insert(exe, route);
                        }
                        if state.streaming.load(Ordering::Acquire) {
                            next.validate_native_mix()?;
                        }
                        next.save_into_active_profile()?;
                        *current = next;
                        state.sync_hot_atomics_from_cfg(&current);
                        state.config_dirty.store(true, Ordering::Relaxed);
                        Ok(())
                    });
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/screen/cancel") => {
                #[derive(Deserialize)]
                struct CancelReq { transition_id: Option<u64> }
                let tid = serde_json::from_str::<CancelReq>(&body).ok().and_then(|r| r.transition_id);
                let ok = screen::cancel_transition(tid);
                let msg = serde_json::json!({"ok": true, "cancelled": ok}).to_string();
                send(&mut stream, "200 OK", "application/json", msg.as_bytes(), false, keep_alive)
            }
            ("GET", "/glass.css") => send(&mut stream, "200 OK","text/css; charset=utf-8",include_bytes!("../../../ui/glass.css"),false,keep_alive),
            ("GET", "/l10n.js") => send(&mut stream, "200 OK","text/javascript; charset=utf-8",L10N_JS,false,keep_alive),
            ("GET", "/qr.js") => send(&mut stream, "200 OK","text/javascript; charset=utf-8",QR_JS,true,keep_alive),
            ("GET", "/favicon.ico") => send(&mut stream, "200 OK","image/x-icon",APP_ICO,true,keep_alive),
            ("GET", "/icon.png") => send(&mut stream, "200 OK","image/png",APP_ICON_PNG,true,keep_alive),
            ("GET", "/manifest.webmanifest") => send(&mut stream, "200 OK","application/manifest+json",WEB_MANIFEST,true,keep_alive),
            ("POST", "/api/screen/config") => {
                let result = match serde_json::from_str::<ScreenRequest>(&body) {
                    Ok(req) if req.screen.valid()
                        && (req.target_ip == "auto" || valid_target(&req.target_ip)) => {
                        let mut cfg = state.config.lock().unwrap();
                        if req.screen.multi_source_enabled && !cfg.advanced_mode {
                            Err("Enable Advanced Mode to use multiple screen sources".into())
                        } else if req.screen.source_kind == crate::config::CaptureSourceKind::Window
                            && cfg.is_video_private(&req.screen.target_exe)
                        {
                            Err("Selected window belongs to the global private video list".into())
                        } else {
                            let changed_target = cfg.target_ip != req.target_ip;
                            if !changed_target && cfg.screen == req.screen {
                                Ok(())
                            } else {
                                let mut next = cfg.clone();
                                next.target_ip = req.target_ip;
                                if changed_target && next.target_ip != "auto" && next.obs_bridge_host != next.target_ip {
                                    next.obs_bridge_host.clear();
                                    set_last_bridge_diag(false, "", "");
                                }
                                next.screen = req.screen;
                                next.save().map(|_| {
                                    if changed_target
                                        || next.screen.display != cfg.screen.display
                                        || next.screen.source_kind != cfg.screen.source_kind
                                        || next.screen.target_hwnd != cfg.screen.target_hwnd
                                        || next.screen.target_exe != cfg.screen.target_exe
                                    {
                                        screen::set_active(false);
                                    }
                                    *cfg = next;
                                    state.bump_config_version();
                                    state.config_dirty.store(true, Ordering::Relaxed);
                                })
                            }
                        }
                    }
                    _ => Err("Invalid display or OBS address".into()),
                };
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/screen/start") => {
                let res = serde_json::from_str::<StartRequest>(&body)
                    .map_err(|e| format!("Invalid start request: {e}"))
                    .and_then(|r| {
                        let req_ip = r.target_ip.trim();
                        let eff = state.effective_target_ip();
                        let ip_ok = req_ip.eq_ignore_ascii_case("auto") || valid_target(req_ip);
                        if !ip_ok {
                            return Err("กรุณากรอก IPv4 เครื่อง OBS ให้ถูกต้อง (หรือใช้โหมด auto)".into());
                        }
                        let disp = r.display.trim();
                        if !disp.is_empty() && !screen::display_list().is_ok_and(|ds| ds.iter().any(|d| d["id"] == disp)) {
                            return Err("ไม่พบจอภาพที่เลือก กรุณากดโหลดรายการจอใหม่".into());
                        }
                        let cfg = state.config.lock().unwrap_or_else(|e| e.into_inner());
                        if cfg.panic_active {
                            return Err("อยู่ในโหมดฉุกเฉิน BRB กรุณายกเลิกโหมดฉุกเฉินก่อนแชร์จอ".into());
                        }
                        let target_matches = cfg.target_ip == req_ip
                            || (cfg.target_ip.eq_ignore_ascii_case("auto") && !eff.is_empty() && eff == req_ip);
                        if !target_matches {
                            return Err("IP เครื่อง OBS ยังไม่ตรงกับค่าที่บันทึกไว้ กรุณากดบันทึก/เชื่อมต่อเครื่องนี้ก่อน".into());
                        }
                        if !disp.is_empty() && !cfg.screen.display.is_empty() && cfg.screen.display != disp {
                            return Err("จอที่เลือกยังไม่ตรงกับค่าที่บันทึกไว้ กรุณากดบันทึกการตั้งค่าจอ".into());
                        }
                        if !cfg.screen.valid() {
                            return Err("การตั้งค่าจอภาพไม่ถูกต้อง".into());
                        }
                        screen::set_active(true);
                        Ok(())
                    });
                match res {
                    Ok(()) => send(&mut stream, "200 OK", "application/json", br#"{"ok":true}"#, false, keep_alive),
                    Err(e) => {
                        let msg = serde_json::json!({"ok": false, "error": e}).to_string();
                        send(&mut stream, "400 Bad Request", "application/json", msg.as_bytes(), false, keep_alive)
                    }
                }
            }
            ("POST", "/api/screen/stop") => {
                screen::set_active(false);
                send(&mut stream, "200 OK", "application/json", b"{\"ok\":true}", false, keep_alive)
            }
            ("GET", "/api/cam/preview") => {
                serve_mjpeg_preview(stream, &state);
                return;
            }
            ("GET", "/deck") => send(
                &mut stream,
                "200 OK",
                "text/html; charset=utf-8",
                DECK_HTML,
                false,
                keep_alive,
            ),
            ("POST", "/api/deck/pair") => handle_deck_pair(&mut stream, &state, &body, keep_alive),
            ("GET", "/api/deck/state") => handle_deck_state(&mut stream, &state, bearer.as_deref(), keep_alive),
            ("POST", "/api/deck/command") => handle_deck_command(&mut stream, &state, bearer.as_deref(), &body, keep_alive),
            ("POST", "/api/deck/challenge") => {
                let perms = serde_json::from_str::<crate::deck::DeckPermissions>(&body).unwrap_or_default();
                let res = state.deck.lock().unwrap().start_pairing(perms, crate::deck::now_unix_ms());
                match res {
                    Ok(ch) => {
                        let lan_ip = state.companion.lock().unwrap().lan_ip.clone();
                        let port = state.config.lock().unwrap().web_port;
                        let host = if lan_ip.is_empty() { "127.0.0.1".to_string() } else { lan_ip };
                        // Put PIN in URL fragment so it is never sent over HTTP or logged in access logs.
                        let deck_url = format!("http://{host}:{port}/deck#pin={}", ch.pin);
                        let out = serde_json::json!({
                            "ok": true,
                            "pin": ch.pin,
                            "expires_at_ms": ch.expires_at_ms,
                            "permissions": ch.granted_permissions,
                            "deck_url": deck_url,
                            "tls_required_for_lan_phones": true,
                            "ios_android_trust_verified": false,
                            "qr_payload": deck_url,
                        });
                        send(&mut stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
                    }
                    Err(e) => send_save_result(&mut stream, Err(e), keep_alive),
                }
            }
            ("GET", "/api/moonlight/local") => {
                let found = local_moonlight(false) > 0;
                send(&mut stream, "200 OK", "application/json", serde_json::json!({"ok":true,"found":found}).to_string().as_bytes(), false, keep_alive)
            }
            ("GET", "/api/obs/status") => handle_obs_status(&mut stream, &state, keep_alive),
            ("POST", "/api/obs/pair") => handle_obs_pair(&mut stream, &state, &body, keep_alive),
            ("POST", "/api/quit") => {
                send(&mut stream, "200 OK", "application/json", br#"{"ok":true,"quitting":true}"#, false, false);
                std::thread::spawn(|| {
                    std::thread::sleep(std::time::Duration::from_millis(80));
                    crate::request_app_quit();
                });
                return;
            }
            ("POST", "/api/obs/unpair") => {
                let res = {
                    let mut c = state.config.lock().unwrap();
                    let mut next = c.clone();
                    next.obs_bridge_token.clear();
                    next.obs_bridge_host.clear();
                    next.save().map(|_| *c = next)
                };
                if res.is_ok() {
                    state.obs_bridge_busy.store(false, Ordering::Release);
                    set_last_bridge_diag(false, "", "");
                    if let Ok(mut cache) = state.obs_bridge_cache.lock() { *cache = serde_json::Value::Null; }
                    if let Ok(mut at) = state.obs_bridge_cache_at.lock() { *at = None; }
                }
                send_save_result(&mut stream, res, keep_alive)
            }
            ("POST", "/api/obs/command") => handle_obs_command(&mut stream, &state, &body, keep_alive),
            ("GET", "/api/deck/devices") => {
                let list = state.deck.lock().unwrap().list_public_devices();
                let out = serde_json::json!({"ok": true, "devices": list, "tls_required_for_lan_phones": true, "ios_android_trust_verified": false});
                send(&mut stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
            }
            ("POST", "/api/deck/revoke") => {
                #[derive(Deserialize)]
                struct RevokeReq { device_id: String }
                let (revoked, remaining) = match serde_json::from_str::<RevokeReq>(&body) {
                    Ok(r) => {
                        let mut deck = state.deck.lock().unwrap();
                        let ok = deck.revoke_device(&r.device_id);
                        (ok, ok.then(|| deck.devices.clone()))
                    }
                    Err(_) => (false, None),
                };
                if let Some(devs) = remaining {
                    let mut c = state.config.lock().unwrap();
                    let mut next = c.clone();
                    next.paired_deck_devices = devs;
                    if next.save().is_ok() {
                        *c = next;
                    }
                }
                let out = serde_json::json!({"ok": revoked, "revoked": revoked});
                send(&mut stream, if revoked { "200 OK" } else { "404 Not Found" }, "application/json", out.to_string().as_bytes(), false, keep_alive)
            }
            ("GET", "/api/deck/layout") => handle_deck_layout_get(&mut stream, &state, bearer.as_deref(), keep_alive),
            ("GET", "/api/deck/layout/export") => {
                let res = crate::deck::export_layout_sanitized(&state.deck.lock().unwrap().layout);
                match res {
                    Ok(json) => send(&mut stream, "200 OK", "application/json", json.as_bytes(), false, keep_alive),
                    Err(e) => send_save_result(&mut stream, Err(e), keep_alive),
                }
            }
            ("POST", "/api/deck/layout") => {
                let res = serde_json::from_str::<crate::deck::DeckLayout>(&body)
                    .map_err(|e| format!("Invalid layout JSON: {e}"))
                    .and_then(|mut layout| {
                        if layout.pages.is_empty() || layout.pages.len() > 16 {
                            return Err("Layout must contain 1-16 pages".into());
                        }
                        if layout.pages.iter().any(|p| p.buttons.len() > 24) {
                            return Err("Maximum 24 buttons per page".into());
                        }
                        if layout.chat_channels.len() > 16 {
                            return Err("Maximum 16 chat channels".into());
                        }
                        for ch in &mut layout.chat_channels {
                            ch.id = ch.id.trim().chars().take(64).collect();
                            ch.label = ch.label.trim().chars().take(48).collect();
                            ch.platform = ch.platform.trim().chars().take(24).collect();
                            ch.url = ch.url.trim().to_string();
                            if ch.id.is_empty() || ch.label.is_empty() || !crate::deck::is_safe_http_url(&ch.url) {
                                return Err("Each chat channel needs an ID, label, and valid http(s) URL".into());
                            }
                        }
                        for p in &layout.pages {
                            if p.columns > 6 || p.rows > 4 {
                                return Err("Grid size must be at most 6 columns x 4 rows".into());
                            }
                            for b in &p.buttons {
                                if b.param.contains('\0') {
                                    return Err("Button parameter contains invalid null byte".into());
                                }
                                if b.action.starts_with("url:") {
                                    let target = if !b.param.trim().is_empty() {
                                        b.param.trim()
                                    } else {
                                        b.action["url:".len()..].trim()
                                    };
                                    if !crate::deck::is_safe_http_url(target) {
                                        return Err(format!("Button '{}' has an invalid URL (http/https only)", b.id));
                                    }
                                }
                            }
                        }
                        let serialized = serde_json::to_string(&layout).map_err(|e| e.to_string())?;
                        {
                            let mut c = state.config.lock().unwrap();
                            let mut next = c.clone();
                            next.deck_layout_json = Some(serialized);
                            next.save()?;
                            *c = next;
                        }
                        state.deck.lock().unwrap().layout = layout;
                        Ok(())
                    });
                send_save_result(&mut stream, res, keep_alive)
            }
            ("GET", "/api/preflight/live") => {
                let cfg = state.config.lock().unwrap().clone();
                let mics = state.mics.lock().unwrap().clone();
                let mic_selected = !cfg.mic_device_id.is_empty();
                let mic_present = mic_selected && mics.iter().any(|m| m.id == cfg.mic_device_id);
                let mic_peak = SharedState::get_f32(&state.mic_peak_bits);
                let clipping = mic_peak >= 0.96;
                let shield_cfg = cfg.privacy_shield.clone();
                let sensitive_wins: Vec<String> = screen::list_sources(&cfg)["windows"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|w| {
                        let exe = w["exe_name"].as_str()?;
                        let title = w["title"].as_str().unwrap_or("");
                        let is_min = w["is_minimized"].as_bool().unwrap_or(false);
                        if is_min { return None; }
                        let matched = w["is_private"].as_bool().unwrap_or(false)
                            || crate::privacy_shield::match_sensitive_window(&shield_cfg, exe, title).is_some();
                        matched.then(|| format!("{exe}"))
                    })
                    .collect();
                let sc = screen::status();
                let out = serde_json::json!({
                    "ok": true,
                    "panic_clear": !cfg.panic_active,
                    "mic_selected": mic_selected,
                    "mic_present": mic_present,
                    "mic_muted": cfg.mic_muted,
                    "mic_clipping": clipping,
                    "obs_bridge_paired": !cfg.obs_bridge_token.is_empty(),
                    "video_codec": sc["video_codec"],
                    "sensitive_windows": sensitive_wins,
                    "privacy_shield_hits": sc["privacy_shield_hits"],
                });
                send(&mut stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
            }
            ("GET", "/") | ("GET", "/index.html") => {
                state.mark_ui_active();
                send(
                    &mut stream,
                    "200 OK",
                    "text/html; charset=utf-8",
                    UI_HTML,
                    false,
                    keep_alive,
                )
            }
            ("GET", "/fonts/sarabun.css") => send(
                &mut stream,
                "200 OK",
                "text/css",
                FONT_CSS,
                true,
                keep_alive,
            ),
            ("GET", p) if p.starts_with("/fonts/") => {
                if let Some(b) = serve_font_bytes(p) {
                    send(&mut stream, "200 OK", "font/woff2", b, true, keep_alive)
                } else {
                    send(
                        &mut stream,
                        "404 Not Found",
                        "text/plain",
                        b"Not Found",
                        false,
                        keep_alive,
                    )
                }
            }
            ("GET", "/api/icon") => {
                let exe = query
                    .split('&')
                    .find_map(|kv| kv.strip_prefix("exe="))
                    .map(url_decode_simple)
                    .unwrap_or_default()
                    .to_lowercase();
                let png = state.icon_cache.lock().unwrap().get(&exe).cloned();
                if let Some(bytes) = png {
                    send(&mut stream, "200 OK", "image/png", &bytes, true, keep_alive)
                } else {
                    send(
                        &mut stream,
                        "404 Not Found",
                        "text/plain",
                        b"No Icon",
                        false,
                        keep_alive,
                    )
                }
            }
            ("GET", "/api/state") => {
                state.mark_ui_active();
                let eff_ip = state.effective_target_ip();
                let mut comp = state.companion.lock().unwrap().clone();
                let mut cfg_clone = state.config.lock().unwrap().clone();
                let has_update_token = !cfg_clone.update_token.is_empty()
                    || std::env::var("PULSELUNE_GITHUB_TOKEN").is_ok_and(|v| !v.trim().is_empty());
                let has_obs_bridge_token = !cfg_clone.obs_bridge_token.is_empty();
                cfg_clone.update_token.clear(); // Never expose GitHub token over HTTP.
                cfg_clone.obs_bridge_token.clear(); // Never expose OBS bridge token over HTTP.
                cfg_clone.paired_deck_devices.clear(); // Never expose paired Deck bearer tokens over HTTP.
                let obs_wifi = state.obs_peer_is_wifi.load(Ordering::Relaxed);
                let eff_fec = cfg_clone.effective_fec(&comp.detected_link_type, obs_wifi);
                let (bridge_ok, bridge_err_kind, bridge_err) = get_last_bridge_diag();
                let sc = screen::status();
                let sc_connected = sc["connected"].as_bool().unwrap_or(false);
                let peer_discovered = !eff_ip.is_empty()
                    && comp.discovered_obs.iter().any(|p| p.ip == eff_ip);
                let obs_connected = state.obs_audio_active.load(Ordering::Relaxed)
                    || state.obs_mic_active.load(Ordering::Relaxed)
                    || sc_connected
                    || bridge_ok;
                comp.obs_connected = obs_connected;
                let resp = StateResponse {
                    version: APP_VERSION.to_string(),
                    audio_capabilities: serde_json::json!({
                        "isolated_app_capture": false,
                        "independent_headphone_capture": false,
                        "app_audio_held_for_privacy": cfg_clone.requires_isolated_app_capture(),
                        "headphone_max_pct": 100,
                        "obs_max_pct": 200,
                        "microphone_backup": false
                    }),
                    streaming: state.streaming.load(Ordering::Relaxed),
                    mic_test: state.mic_test_enabled.load(Ordering::Relaxed),
                    mic_meter: state.mic_meter_enabled.load(Ordering::Relaxed),
                    mic_gate_open: state.mic_gate_open.load(Ordering::Relaxed),
                    obs_audio_active: state.obs_audio_active.load(Ordering::Relaxed),
                    obs_mic_active: state.obs_mic_active.load(Ordering::Relaxed),
                    capture_mode: state.capture_mode_text.lock().unwrap().clone(),
                    obs_peer: state.obs_peer_text.lock().unwrap().clone(),
                    obs_peer_is_wifi: obs_wifi,
                    effective_target_ip: eff_ip,
                    effective_fec: eff_fec,
                    auto_profile_game: state.auto_profile_game.lock().unwrap().clone(),
                    last_error: state.last_error.lock().unwrap().clone(),
                    game_packets: state.game_packets_sent.load(Ordering::Relaxed),
                    chat_packets: state.chat_packets_sent.load(Ordering::Relaxed),
                    music_packets: state.music_packets_sent.load(Ordering::Relaxed),
                    mic_packets: state.mic_packets_sent.load(Ordering::Relaxed),
                    return_packets: state.return_packets_recv.load(Ordering::Relaxed),
                    return_active: state.return_active.load(Ordering::Relaxed),
                    cam_dropped_frames: state.cam_dropped_frames.load(Ordering::Relaxed),
                    game_peak: SharedState::get_f32(&state.game_peak_bits),
                    chat_peak: SharedState::get_f32(&state.chat_peak_bits),
                    music_peak: SharedState::get_f32(&state.music_peak_bits),
                    mic_peak: SharedState::get_f32(&state.mic_peak_bits),
                    return_peak: SharedState::get_f32(&state.return_peak_bits),
                    mic_input_db: SharedState::get_f32(&state.mic_input_db_bits),
                    mic_comp_gr_db: SharedState::get_f32(&state.mic_comp_gr_bits),
                    duck_gain: SharedState::get_f32(&state.duck_gain_bits),
                    companion: comp,
                    update_info: state.update_info.lock().unwrap().clone(),
                    has_update_token,
                    has_obs_bridge_token,
                    obs_bridge_reachable: bridge_ok,
                    obs_bridge_error_kind: bridge_err_kind,
                    obs_bridge_error: bridge_err,
                    obs_peer_discovered: peer_discovered,
                    can_undo: state.previous_mix.lock().map(|g| g.is_some()).unwrap_or(false),
                    config: cfg_clone,
                    apps: state.apps.lock().unwrap().clone(),
                    running_exes: state.running_exes.lock().unwrap().clone(),
                    mics: state.mics.lock().unwrap().clone(),
                    cameras: state.cameras.lock().unwrap().clone(),
                    camera_status: state.camera_status.lock().unwrap().clone(),
                    screen: sc,
                };
                let json = serde_json::to_vec(&resp).unwrap_or_else(|_| b"{}".to_vec());
                send(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    &json,
                    false,
                    keep_alive,
                )
            }
            ("GET", "/api/meters") => {
                // Zero-lock, zero-heap-alloc real-time VU meter snapshot (do NOT call mark_ui_active()).
                let mut flags: u32 = 0;
                if state.streaming.load(Ordering::Relaxed) { flags |= 1 << 0; }
                if state.mic_test_enabled.load(Ordering::Relaxed) { flags |= 1 << 1; }
                if state.mic_gate_open.load(Ordering::Relaxed) { flags |= 1 << 2; }
                if state.obs_audio_active.load(Ordering::Relaxed) { flags |= 1 << 3; }
                if state.obs_mic_active.load(Ordering::Relaxed) { flags |= 1 << 4; }
                if state.return_active.load(Ordering::Relaxed) { flags |= 1 << 5; }
                if state.mic_muted_atomic.load(Ordering::Relaxed) { flags |= 1 << 6; }
                if state.app_audio_allowed.load(Ordering::Relaxed) { flags |= 1 << 7; }
                if state.mic_meter_enabled.load(Ordering::Relaxed) { flags |= 1 << 8; }
                let mut jbuf = [0u8; 320];
                let blen = {
                    let mut cur = std::io::Cursor::new(&mut jbuf[..]);
                    let _ = write!(
                        cur,
                        "{{\"v\":{},\"g\":{:.3},\"c\":{:.3},\"m\":{:.3},\"i\":{:.3},\"r\":{:.3},\"idb\":{:.1},\"gr\":{:.1},\"dk\":{:.3},\"gp\":{},\"mp\":{},\"fl\":{}}}",
                        state.config_version.load(Ordering::Acquire),
                        SharedState::get_f32(&state.game_peak_bits),
                        SharedState::get_f32(&state.chat_peak_bits),
                        SharedState::get_f32(&state.music_peak_bits),
                        SharedState::get_f32(&state.mic_peak_bits),
                        SharedState::get_f32(&state.return_peak_bits),
                        SharedState::get_f32(&state.mic_input_db_bits),
                        SharedState::get_f32(&state.mic_comp_gr_bits),
                        SharedState::get_f32(&state.duck_gain_bits),
                        state.game_packets_sent.load(Ordering::Relaxed),
                        state.mic_packets_sent.load(Ordering::Relaxed),
                        flags,
                    );
                    cur.position() as usize
                };
                let conn = if keep_alive { "keep-alive\r\nKeep-Alive: timeout=15" } else { "close" };
                let mut pkt = [0u8; 640];
                let plen = {
                    let mut cur = std::io::Cursor::new(&mut pkt[..]);
                    let _ = write!(
                        cur,
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {blen}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: {conn}\r\n\r\n"
                    );
                    let hlen = cur.position() as usize;
                    pkt[hlen..hlen + blen].copy_from_slice(&jbuf[..blen]);
                    hlen + blen
                };
                stream.write_all(&pkt[..plen]).is_ok()
            }
            ("POST", "/api/mic_meter") => {
                match serde_json::from_str::<MicTestReq>(&body) {
                    Ok(r) => {
                        let panic = state.config.lock().unwrap().panic_active;
                        if panic && r.enabled {
                            send_bad_request(&mut stream, "Exit Panic Mode before testing", keep_alive)
                        } else {
                            state.mic_meter_enabled.store(r.enabled, Ordering::Relaxed);
                            send(&mut stream, "200 OK", "application/json", b"{\"ok\":true}", false, keep_alive)
                        }
                    }
                    Err(e) => send_bad_request(&mut stream, &e.to_string(), keep_alive),
                }
            }
            ("POST", "/api/mic/live") => {
                // Zero disk I/O live mic DSP update while dragging Noise Gate threshold / gain sliders.
                match serde_json::from_str::<serde_json::Value>(&body) {
                    Ok(v) => {
                        let mut cfg = state.config.lock().unwrap();
                        if let Some(x) = v.get("threshold_db").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.threshold_db = (x as f32).clamp(-60.0, 0.0);
                        }
                        if let Some(x) = v.get("gain_db").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.gain_db = (x as f32).clamp(-12.0, 18.0);
                        }
                        if let Some(x) = v.get("gate_hold_ms").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.gate_hold_ms = (x as f32).clamp(20.0, 800.0);
                        }
                        if let Some(x) = v.get("gate_release_ms").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.gate_release_ms = (x as f32).clamp(20.0, 800.0);
                        }
                        if let Some(x) = v.get("ptt_release_ms").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.ptt_release_ms = (x as f32).clamp(0.0, 800.0);
                        }
                        if let Some(x) = v.get("eq_low_db").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.eq_low_db = (x as f32).clamp(-12.0, 12.0);
                        }
                        if let Some(x) = v.get("eq_mid_db").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.eq_mid_db = (x as f32).clamp(-12.0, 12.0);
                        }
                        if let Some(x) = v.get("eq_high_db").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.eq_high_db = (x as f32).clamp(-12.0, 12.0);
                        }
                        if let Some(x) = v.get("comp_threshold_db").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.comp_threshold_db = (x as f32).clamp(-40.0, -2.0);
                        }
                        if let Some(x) = v.get("comp_ratio").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.comp_ratio = (x as f32).clamp(1.0, 10.0);
                        }
                        if let Some(x) = v.get("comp_makeup_db").and_then(|x| x.as_f64()).filter(|x| x.is_finite()) {
                            cfg.mic_dsp.comp_makeup_db = (x as f32).clamp(-6.0, 15.0);
                        }
                        drop(cfg);
                        state.bump_config_version();
                        send(&mut stream, "200 OK", "application/json", b"{\"ok\":true}", false, keep_alive)
                    }
                    Err(e) => send_bad_request(&mut stream, &e.to_string(), keep_alive),
                }
            }
            ("POST", "/api/audio/unlock_privacy") => {
                // Explicit 1-click user action: clear Strict Privacy / private holds so desktop audio flows immediately.
                let save_result = unlock_audio_privacy_to(&state, &crate::config::StudioConfig::config_path());
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/stream") => {
                let result = serde_json::from_str::<StreamReq>(&body).map_err(|e| e.to_string())
                    .and_then(|r| state.set_audio_streaming(r.streaming));
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/panic") => {
                let parsed = serde_json::from_str::<PanicReq>(&body).map_err(|e| e.to_string());
                match parsed {
                    Ok(r) => {
                        if !r.active && r.confirmed != Some(true) {
                            send_save_result(&mut stream, Err("Confirm exiting Panic Mode".into()), keep_alive)
                        } else {
                            let local_res = state.set_panic(r.active);
                            let obs_outcome = if r.active {
                                Some(dispatch_obs_bridge(&state, "panic_brb", serde_json::json!({})))
                            } else {
                                None
                            };
                            let ok_local = local_res.is_ok();
                            let out = serde_json::json!({
                                "ok": ok_local,
                                "saved": ok_local,
                                "error": local_res.err(),
                                "obs_bridge": obs_outcome.map(|res| match res {
                                    Ok(v) => v,
                                    Err(e) => serde_json::json!({"ok": false, "error": e}),
                                }),
                            });
                            send(&mut stream, if ok_local { "200 OK" } else { "500 Internal Server Error" }, "application/json", out.to_string().as_bytes(), false, keep_alive)
                        }
                    }
                    Err(e) => send_save_result(&mut stream, Err(e), keep_alive),
                }
            }
            ("POST", "/api/mic_test") => {
                match serde_json::from_str::<MicTestReq>(&body) {
                    Ok(r) => {
                        let cfg = state.config.lock().unwrap();
                        if cfg.panic_active && r.enabled {
                            drop(cfg);
                            send_bad_request(&mut stream, "Exit Panic Mode before testing", keep_alive)
                        } else {
                            drop(cfg);
                            state.mic_test_enabled.store(r.enabled, Ordering::Relaxed);
                            send(&mut stream, "200 OK", "application/json", b"{\"ok\":true}", false, keep_alive)
                        }
                    }
                    Err(e) => send_bad_request(&mut stream, &e.to_string(), keep_alive),
                }
            }
            ("POST", "/api/voice_preset") => {
                let mut save_result = Err("Invalid voice preset request".to_string());
                if let Ok(r) = serde_json::from_str::<VoicePresetReq>(&body) {
                    let mut current = state.config.lock().unwrap();
                    let mut cfg = current.clone();
                    cfg.mic_dsp.apply_voice_preset(&r.preset);
                    save_result = cfg.save_into_active_profile();
                    if save_result.is_ok() {
                        *current = cfg;
                        state.sync_hot_atomics_from_cfg(&current);
                        state.config_dirty.store(true, Ordering::Relaxed);
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/cue_test") => {
                state.trigger_cue(CueKind::MicUnmuted);
                send(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    b"{\"ok\":true}",
                    false,
                    keep_alive,
                )
            }
            ("POST", "/api/camera/open_settings") => {
                camera::open_windows_camera_settings();
                send(
                    &mut stream,
                    "200 OK",
                    "application/json",
                    b"{\"ok\":true}",
                    false,
                    keep_alive,
                )
            }
            ("POST", "/api/config") => {
                let mut save_result = Err("Invalid config request".to_string());
                if let Ok(p) = serde_json::from_str::<ConfigPatch>(&body) {
                    if p.lang.as_ref().is_some_and(|lang| !matches!(lang.as_str(), "th" | "en")) {
                        send_bad_request(&mut stream, "Choose Thai or English", keep_alive);
                        continue;
                    }
                    if p.volume_unit.as_ref().is_some_and(|u| !matches!(u.as_str(), "pct" | "db")) {
                        send_bad_request(&mut stream, "Choose pct or db", keep_alive);
                        continue;
                    }
                    if p.network_mode.as_ref().is_some_and(|m| !matches!(m.as_str(), "auto" | "lan" | "wifi")) {
                        send_bad_request(&mut stream, "Invalid network_mode", keep_alive);
                        continue;
                    }
                    if p.frame_ms.is_some_and(|f| !matches!(f, 5 | 10 | 20)) {
                        send_bad_request(&mut stream, "frame_ms must be 5, 10, or 20", keep_alive);
                        continue;
                    }
                    if [p.game_port, p.chat_port, p.music_port, p.mic_port, p.return_port]
                        .into_iter()
                        .flatten()
                        .any(|pt| pt < 1024)
                    {
                        send_bad_request(&mut stream, "Ports must be >= 1024", keep_alive);
                        continue;
                    }
                    {
                        let cur = state.config.lock().unwrap_or_else(|e| e.into_inner());
                        let ports = [
                            p.game_port.unwrap_or(cur.game_port),
                            p.chat_port.unwrap_or(cur.chat_port),
                            p.music_port.unwrap_or(cur.music_port),
                            p.mic_port.unwrap_or(cur.mic_port),
                            p.return_port.unwrap_or(cur.return_port),
                        ];
                        let uniq: std::collections::HashSet<u16> = ports.into_iter().collect();
                        if uniq.len() != ports.len() {
                            drop(cur);
                            send_bad_request(&mut stream, "Audio UDP ports must all be unique", keep_alive);
                            continue;
                        }
                    }
                    if p.target_ip.as_ref().is_some_and(|ip| ip != "auto" && !valid_target(ip)) {
                        send_bad_request(&mut stream, "Invalid IPv4", keep_alive);
                        continue;
                    }
                    let vols = [p.game_volume_pct, p.chat_volume_pct, p.music_volume_pct, p.mic_volume_pct, p.return_volume_pct];
                    if vols.into_iter().flatten().any(|v| !v.is_finite()) {
                        send_bad_request(&mut stream, "Volume must be a finite number", keep_alive);
                        continue;
                    }
                    let mut cues_to_play: Vec<CueKind> = Vec::with_capacity(2);
                    let mut wake_cam = false;
                    {
                        let mut current = state.config.lock().unwrap();
                        let mut cfg = current.clone();
                        if let Some(v) = p.lang {
                            cfg.lang = v;
                        }
                        if let Some(v) = p.volume_unit {
                            cfg.volume_unit = v;
                        }
                        if let Some(v) = p.lite_mode {
                            cfg.lite_mode = v;
                        }
                        if let Some(v) = p.advanced_mode {
                            cfg.advanced_mode = v;
                        }
                        if let Some(v) = p.target_ip {
                            cfg.target_ip = v;
                        }
                        if let Some(v) = p.game_port {
                            cfg.game_port = v;
                        }
                        if let Some(v) = p.chat_port {
                            cfg.chat_port = v;
                        }
                        if let Some(v) = p.music_port {
                            cfg.music_port = v;
                        }
                        if let Some(v) = p.mic_port {
                            cfg.mic_port = v;
                        }
                        if let Some(v) = p.return_port {
                            cfg.return_port = v;
                        }
                        if let Some(v) = p.fec_enabled {
                            cfg.fec_enabled = v;
                        }
                        if let Some(v) = p.network_mode {
                            cfg.network_mode = v;
                        }
                        if let Some(v) = p.frame_ms {
                            cfg.frame_ms = v;
                        }
                        if let Some(v) = p.obs_auto_standby {
                            cfg.obs_auto_standby = v;
                        }
                        if let Some(v) = p.setup_completed {
                            cfg.setup_completed = v;
                        }
                        if let Some(v) = p.private_new_apps {
                            cfg.private_new_apps = v;
                        }
                        if let Some(v) = p.dtx_silence_skip {
                            cfg.dtx_silence_skip = v;
                        }
                        if let Some(v) = p.auto_start {
                            cfg.auto_start = v;
                        }
                        if cfg.panic_active && (p.game_muted == Some(false) || p.chat_muted == Some(false) || p.music_muted == Some(false)) {
                            drop(current);
                            send_bad_request(&mut stream, "Exit Panic Mode before unmuting buses", keep_alive);
                            continue;
                        }
                        if let Some(v) = p.game_muted {
                            cfg.game_muted = v;
                        }
                        if let Some(v) = p.chat_muted {
                            cfg.chat_muted = v;
                        }
                        if let Some(v) = p.music_muted {
                            cfg.music_muted = v;
                        }
                        if let Some(v) = p.return_enabled {
                            cfg.return_enabled = v;
                        }
                        if let Some(v) = p.return_muted {
                            cfg.return_muted = v;
                        }
                        if let Some(v) = p.mic_muted {
                            if cfg.panic_active && !v {
                                drop(current);
                                send_bad_request(&mut stream, "Exit Panic Mode before unmuting", keep_alive);
                                continue;
                            }
                            if v != cfg.mic_muted {
                                cues_to_play.push(if v {
                                    CueKind::MicMuted
                                } else {
                                    CueKind::MicUnmuted
                                });
                            }
                            cfg.mic_muted = v;
                        }
                        if let Some(v) = p.game_volume_pct {
                            cfg.game_volume_pct = v.clamp(0.0, 200.0);
                        }
                        if let Some(v) = p.chat_volume_pct {
                            cfg.chat_volume_pct = v.clamp(0.0, 200.0);
                        }
                        if let Some(v) = p.music_volume_pct {
                            cfg.music_volume_pct = v.clamp(0.0, 200.0);
                        }
                        if let Some(v) = p.mic_volume_pct {
                            cfg.mic_volume_pct = v.clamp(0.0, 200.0);
                        }
                        if let Some(v) = p.return_volume_pct {
                            cfg.return_volume_pct = v.clamp(0.0, 200.0);
                        }
                        if let Some(v) = p.mic_device_id {
                            cfg.mic_device_id = v;
                        }
                        if let Some(v) = p.mic_mute_hotkey_vk {
                            cfg.mic_mute_hotkey_vk = v;
                        }
                        if let Some(v) = p.mic_mute_hotkey_label {
                            cfg.mic_mute_hotkey_label = v;
                        }
                        if let Some(v) = p.mic_dsp {
                            cfg.mic_dsp = v;
                        }
                        if let Some(v) = p.ducking {
                            cfg.ducking = v;
                        }
                        if let Some(v) = p.default_profile_id {
                            cfg.default_profile_id = v;
                        }
                        if let Some(v) = p.cues {
                            cfg.cues = v;
                        }
                        if let Some(v) = p.privacy_shield {
                            cfg.privacy_shield = v;
                        }
                        if let Some(v) = p.camera {
                            if cfg.panic_active && (v.enabled || !v.privacy_muted) {
                                drop(current);
                                send_bad_request(&mut stream, "Exit Panic Mode before enabling camera", keep_alive);
                                continue;
                            }
                            if v.privacy_muted != cfg.camera.privacy_muted {
                                cues_to_play.push(if v.privacy_muted {
                                    CueKind::CamMuted
                                } else {
                                    CueKind::CamUnmuted
                                });
                            }
                            cfg.camera = v;
                            wake_cam = true;
                        }
                        if state.streaming.load(Ordering::Acquire) {
                            if let Err(error) = cfg.validate_native_mix() {
                                drop(current);
                                send_bad_request(&mut stream, &error, keep_alive);
                                continue;
                            }
                        }
                        save_result = cfg.save_into_active_profile();
                        if let Err(e) = save_result {
                            // Fail-closed: if the user requested mic mute and saving failed,
                            // still enforce mute in runtime so the mic never stays live.
                            if cfg.mic_muted && !current.mic_muted {
                                current.mic_muted = true;
                                state.sync_hot_atomics_from_cfg(&current);
                            }
                            drop(current);
                            send_save_result(&mut stream, Err(e), keep_alive);
                            continue;
                        }
                        if current.target_ip != cfg.target_ip {
                            screen::set_active(false);
                            if cfg.target_ip != "auto" && cfg.obs_bridge_host != cfg.target_ip {
                                cfg.obs_bridge_host.clear();
                                let _ = cfg.save_into_active_profile();
                                set_last_bridge_diag(false, "", "");
                            }
                        }
                        *current = cfg;
                        state.sync_hot_atomics_from_cfg(&current);
                    }
                    state.config_dirty.store(true, Ordering::Relaxed);
                    if wake_cam {
                        state.camera_dirty.store(true, Ordering::Relaxed);
                        camera::notify_camera_config_changed();
                    }
                    for kind in cues_to_play {
                        state.trigger_cue(kind);
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/app_route") => {
                let mut save_result = Err("Invalid app route request".to_string());
                if let Ok(r) = serde_json::from_str::<RouteReq>(&body) {
                    let key = r.exe_name.trim().to_lowercase();
                    if !key.is_empty() && key.len() <= 260 && !key.contains(['/', '\\', ':', '<', '>', '"', '\'']) && key.ends_with(".exe") {
                        let mut current = state.config.lock().unwrap();
                        let mut cfg = current.clone();
                        match r.global_private {
                            Some(true) => { cfg.private_audio_apps.insert(key); }
                            Some(false) => { cfg.private_audio_apps.remove(&key); }
                            None => { cfg.app_routes.insert(key, r.route); }
                        }
                        if state.streaming.load(Ordering::Acquire) {
                            if let Err(error) = cfg.validate_native_mix() {
                                drop(current);
                                send_bad_request(&mut stream, &error, keep_alive);
                                continue;
                            }
                        }
                        save_result = cfg.save_into_active_profile();
                        if save_result.is_ok() {
                            *current = cfg;
                            state.sync_hot_atomics_from_cfg(&current);
                            state.config_dirty.store(true, Ordering::Relaxed);
                        }
                    } else {
                        save_result = Err("Invalid executable name".into());
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/app_remove") => {
                #[derive(Deserialize)]
                struct AppRemoveReq { exe_name: String }
                let mut save_result = Err("Invalid executable name".to_string());
                if let Ok(r) = serde_json::from_str::<AppRemoveReq>(&body) {
                    let key = r.exe_name.trim().to_lowercase();
                    if !key.is_empty() && key.len() <= 260 && key.ends_with(".exe") {
                        let mut current = state.config.lock().unwrap();
                        let mut cfg = current.clone();
                        cfg.app_routes.remove(&key);
                        cfg.app_volumes_pct.remove(&key);
                        cfg.app_controls.remove(&key);
                        cfg.private_audio_apps.remove(&key);
                        save_result = cfg.save_into_active_profile();
                        if save_result.is_ok() {
                            *current = cfg;
                            state.sync_hot_atomics_from_cfg(&current);
                            state.config_dirty.store(true, Ordering::Relaxed);
                        }
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/audio/simulate") => {
                let result = serde_json::from_str::<crate::mixer::ModelRequest>(&body).map_err(|e| e.to_string())
                    .and_then(crate::mixer::simulate);
                match result {
                    Ok(value) => send(&mut stream, "200 OK", "application/json", serde_json::to_vec(&value).unwrap().as_slice(), false, keep_alive),
                    Err(error) => send_save_result(&mut stream, Err(error), keep_alive),
                }
            }
            ("POST", "/api/app_vol") => {
                let result = serde_json::from_str::<AppVolReq>(&body).map_err(|e| e.to_string())
                    .and_then(|r| apply_app_change(&state, &r.exe_name, &crate::mixer::MixChange::ObsLevel(r.volume_pct)));
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/app_mix") => {
                let result = serde_json::from_str::<AppMixReq>(&body).map_err(|e| e.to_string())
                    .and_then(|r| apply_app_change(&state, &r.exe_name, &r.change));
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/profile/preview") => {
                let result = serde_json::from_str::<ProfileReq>(&body).map_err(|e| e.to_string())
                    .and_then(|r| {
                        let cfg = state.config.lock().unwrap();
                        let next = cfg.preview_profile(&r.id)?.ok_or("Profile not found")?;
                        let before = serde_json::to_value(cfg.mix_snapshot()).map_err(|e| e.to_string())?;
                        let after = serde_json::to_value(next.mix_snapshot()).map_err(|e| e.to_string())?;
                        let changes: serde_json::Map<String, serde_json::Value> = after.as_object().unwrap()
                            .iter().filter(|(key, value)| before.get(*key) != Some(*value))
                            .map(|(key, value)| (key.clone(), serde_json::json!({"before": before[key], "after": value}))).collect();
                        Ok(serde_json::json!({"ok": true, "version": state.config_version.load(Ordering::Acquire), "changes": changes}))
                    });
                match result {
                    Ok(value) => send(&mut stream, "200 OK", "application/json", value.to_string().as_bytes(), false, keep_alive),
                    Err(error) => send_save_result(&mut stream, Err(error), keep_alive),
                }
            }
            ("POST", "/api/profile/undo") => {
                let mut cfg = state.config.lock().unwrap();
                let mut previous = state.previous_mix.lock().unwrap();
                let result = if let Some(mix) = previous.as_ref() {
                    let current = cfg.mix_snapshot();
                    cfg.restore_mix(mix).map(|_| { *previous = Some(current); })
                } else { Err("No profile change to undo".into()) };
                if result.is_ok() { state.sync_hot_atomics_from_cfg(&cfg); state.config_dirty.store(true, Ordering::Relaxed); }
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/profile") => {
                let mut save_result = Err("Invalid profile request".to_string());
                if let Ok(r) = serde_json::from_str::<ProfileReq>(&body) {
                    let mut cfg = state.config.lock().unwrap();
                    if r.expected_version.is_some_and(|v| v != state.config_version.load(Ordering::Acquire)) {
                        drop(cfg);
                        send_save_result(&mut stream, Err("Settings changed; preview the profile again".into()), keep_alive);
                        continue;
                    }
                    let before = cfg.mix_snapshot();
                    save_result = cfg.apply_profile(&r.id).and_then(|applied| {
                        if applied {
                            Ok(())
                        } else {
                            Err("Profile not found".to_string())
                        }
                    });
                    if save_result.is_ok() {
                        *state.previous_mix.lock().unwrap() = Some(before);
                        state.sync_hot_atomics_from_cfg(&cfg);
                        state.config_dirty.store(true, Ordering::Relaxed);
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/profile/create") => {
                let mut save_result = Err("Invalid profile request".to_string());
                if let Ok(r) = serde_json::from_str::<CreateProfileReq>(&body) {
                    let mut cfg = state.config.lock().unwrap();
                    save_result = cfg.create_profile(&r.name).map(|_| ());
                    if save_result.is_ok() {
                        state.sync_hot_atomics_from_cfg(&cfg);
                        state.config_dirty.store(true, Ordering::Relaxed);
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/profile/rename") => {
                let mut save_result = Err("Invalid profile request".to_string());
                if let Ok(r) = serde_json::from_str::<RenameProfileReq>(&body) {
                    let mut cfg = state.config.lock().unwrap();
                    save_result = cfg.rename_profile(&r.id, &r.name).and_then(|renamed| {
                        if renamed {
                            Ok(())
                        } else {
                            Err("Profile not found or name is empty".to_string())
                        }
                    });
                    if save_result.is_ok() {
                        state.bump_config_version();
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/profile/delete") => {
                let mut save_result = Err("Invalid profile request".to_string());
                if let Ok(r) = serde_json::from_str::<ProfileReq>(&body) {
                    let mut cfg = state.config.lock().unwrap();
                    save_result = cfg.delete_profile(&r.id).and_then(|deleted| {
                        if deleted {
                            Ok(())
                        } else {
                            Err("Profile could not be deleted".to_string())
                        }
                    });
                    if save_result.is_ok() {
                        state.sync_hot_atomics_from_cfg(&cfg);
                        state.config_dirty.store(true, Ordering::Relaxed);
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/game_rule/add") => {
                let mut save_result = Err("Invalid game rule request".to_string());
                if let Ok(r) = serde_json::from_str::<GameRuleAddReq>(&body) {
                    let mut cfg = state.config.lock().unwrap();
                    save_result =
                        cfg.upsert_game_rule(&r.exe_name, &r.profile_id)
                            .and_then(|saved| {
                                if saved {
                                    Ok(())
                                } else {
                                    Err("Game rule or profile is invalid".to_string())
                                }
                            });
                    if save_result.is_ok() {
                        state.sync_hot_atomics_from_cfg(&cfg);
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/game_rule/remove") => {
                let mut save_result = Err("Invalid game rule request".to_string());
                if let Ok(r) = serde_json::from_str::<GameRuleRemoveReq>(&body) {
                    let mut cfg = state.config.lock().unwrap();
                    save_result = cfg.remove_game_rule(&r.exe_name);
                    if save_result.is_ok() {
                        state.sync_hot_atomics_from_cfg(&cfg);
                    }
                }
                send_save_result(&mut stream, save_result, keep_alive)
            }
            ("POST", "/api/reset_category") => {
                #[derive(Deserialize)]
                struct ResetReq { category: String }
                let result = serde_json::from_str::<ResetReq>(&body)
                    .map_err(|e| e.to_string())
                    .and_then(|r| {
                        let mut c = state.config.lock().unwrap();
                        c.reset_category(&r.category)?;
                        if r.category == "deck" {
                            state.deck.lock().unwrap().layout = crate::deck::DeckLayout::default();
                        } else {
                            state.sync_hot_atomics_from_cfg(&c);
                            state.config_dirty.store(true, Ordering::Relaxed);
                        }
                        Ok(())
                    });
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/update_token") => {
                #[derive(Deserialize)]
                struct TokenReq { token: String }
                let result = serde_json::from_str::<TokenReq>(&body)
                    .map_err(|e| e.to_string())
                    .and_then(|r| {
                        let mut c = state.config.lock().unwrap();
                        let mut next = c.clone();
                        next.update_token = r.token.trim().to_string();
                        next.save()?;
                        *c = next;
                        Ok(())
                    });
                send_save_result(&mut stream, result, keep_alive)
            }
            ("POST", "/api/check_update") => {
                crate::updater::check_for_updates_async(state.clone());
                let info = state.update_info.lock().unwrap().clone();
                let bytes = serde_json::to_vec(&serde_json::json!({"ok": true, "update_info": info})).unwrap_or_default();
                send(&mut stream, "200 OK", "application/json", &bytes, false, keep_alive)
            }
            ("POST", "/api/install_update") => {
                let res = crate::updater::download_and_install_update_async(state.clone());
                send_save_result(&mut stream, res, keep_alive)
            }
            _ => send(
                &mut stream,
                "404 Not Found",
                "text/plain",
                b"Not Found",
                false,
                keep_alive,
            ),
        };

        if !ok || !keep_alive {
            return;
        }
    }
}

fn send_with_headers(
    stream: &mut TcpStream,
    status: &str,
    ct: &str,
    body: &[u8],
    cache: bool,
    keep_alive: bool,
    extra_headers: &str,
) -> bool {
    let cc = if cache {
        "public, max-age=86400"
    } else {
        "no-store"
    };
    let conn = if keep_alive {
        "keep-alive\r\nKeep-Alive: timeout=15"
    } else {
        "close"
    };
    let hdr = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nCache-Control: {cc}\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: default-src 'self'; img-src 'self' blob: data:; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'\r\n{extra_headers}Connection: {conn}\r\n\r\n",
        body.len()
    );
    stream.write_all(hdr.as_bytes()).is_ok() && stream.write_all(body).is_ok()
}

fn send(
    stream: &mut TcpStream,
    status: &str,
    ct: &str,
    body: &[u8],
    cache: bool,
    keep_alive: bool,
) -> bool {
    send_with_headers(stream, status, ct, body, cache, keep_alive, "")
}

fn serve_font_bytes(path: &str) -> Option<&'static [u8]> {
    match path {
        "/fonts/sarabun-400-thai.woff2" => Some(F_400_TH),
        "/fonts/sarabun-400-latin.woff2" => Some(F_400_LA),
        "/fonts/sarabun-400-latin-ext.woff2" => Some(F_400_LE),
        "/fonts/sarabun-500-thai.woff2" => Some(F_500_TH),
        "/fonts/sarabun-500-latin.woff2" => Some(F_500_LA),
        "/fonts/sarabun-500-latin-ext.woff2" => Some(F_500_LE),
        "/fonts/sarabun-600-thai.woff2" => Some(F_600_TH),
        "/fonts/sarabun-600-latin.woff2" => Some(F_600_LA),
        "/fonts/sarabun-600-latin-ext.woff2" => Some(F_600_LE),
        "/fonts/sarabun-700-thai.woff2" => Some(F_700_TH),
        "/fonts/sarabun-700-latin.woff2" => Some(F_700_LA),
        "/fonts/sarabun-700-latin-ext.woff2" => Some(F_700_LE),
        _ => None,
    }
}

fn send_bad_request(stream: &mut TcpStream, error: &str, keep_alive: bool) -> bool {
    let body = serde_json::json!({ "ok": false, "saved": false, "error": error }).to_string();
    send(
        stream,
        "400 Bad Request",
        "application/json",
        body.as_bytes(),
        false,
        keep_alive,
    )
}

fn send_save_result(stream: &mut TcpStream, result: Result<(), String>, keep_alive: bool) -> bool {
    match result {
        Ok(()) => send(
            stream,
            "200 OK",
            "application/json",
            b"{\"ok\":true,\"saved\":true}",
            false,
            keep_alive,
        ),
        Err(error) => {
            let body =
                serde_json::json!({ "ok": false, "saved": false, "error": error }).to_string();
            send(
                stream,
                "500 Internal Server Error",
                "application/json",
                body.as_bytes(),
                false,
                keep_alive,
            )
        }
    }
}

fn apply_app_change(state: &SharedState, exe: &str, change: &crate::mixer::MixChange) -> Result<(), String> {
    let key = exe.trim().to_lowercase();
    if key.is_empty() || key.len() > 260 || key.contains(['/', '\\', ':']) || !key.ends_with(".exe") {
        return Err("Select an executable name without a path".into());
    }
    let (mut cfg, version) = {
        let current = state.config.lock().unwrap();
        if current.panic_active && matches!(change, crate::mixer::MixChange::ObsMuted(false)) {
            return Err("Exit Panic Mode before unmuting OBS audio".into());
        }
        (current.clone(), state.config_version.load(Ordering::Acquire))
    };
    let level = cfg.app_volumes_pct.entry(key.clone()).or_insert(100.0);
    let native = cfg.app_controls.entry(key.clone()).or_default().change(level, change)?;
    if state.streaming.load(Ordering::Acquire) { cfg.validate_native_mix()?; }
    let control = cfg.app_controls[&key].clone();
    let commit = || {
        let mut current = state.config.lock().unwrap();
        if state.config_version.load(Ordering::Acquire) != version {
            return Err("Settings changed during the volume command; read the current state and try again".into());
        }
        if state.streaming.load(Ordering::Acquire) { cfg.validate_native_mix()?; }
        cfg.save_into_active_profile()?;
        *current = cfg;
        state.sync_hot_atomics_from_cfg(&current);
        state.config_dirty.store(true, Ordering::Release);
        Ok(())
    };
    // Device enumeration and Windows volume changes never hold the config lock.
    // A concurrent profile/Panic command invalidates the proposal and triggers rollback.
    if native { crate::audio::with_headphone_change(&control, &key, change, commit) }
    else { commit() }
}

fn handle_deck_pair(stream: &mut TcpStream, state: &SharedState, body: &str, keep_alive: bool) -> bool {
    #[derive(Deserialize)]
    struct PairReq {
        pin: String,
        #[serde(default)]
        device_name: Option<String>,
        #[serde(default)]
        name: Option<String>,
    }
    let res = serde_json::from_str::<PairReq>(body)
        .map_err(|e| e.to_string())
        .and_then(|r| {
            let label = r
                .device_name
                .as_deref()
                .or(r.name.as_deref())
                .unwrap_or("Mobile Deck");
            let mut deck = state.deck.lock().unwrap();
            let dev = deck.complete_pairing(&r.pin, label, crate::deck::now_unix_ms())?;
            let all_devs = deck.devices.clone();
            drop(deck);
            {
                let mut c = state.config.lock().unwrap();
                let mut next = c.clone();
                next.paired_deck_devices = all_devs;
                if let Err(e) = next.save() {
                    let _ = state.deck.lock().unwrap().revoke_device(&dev.device_id);
                    return Err(format!("Failed to persist paired device: {e}"));
                }
                *c = next;
            }
            Ok(dev)
        });
    match res {
        Ok(dev) => {
            let out = serde_json::json!({
                "ok": true,
                "device_id": dev.device_id,
                "name": dev.name,
                "token": dev.token,
                "permissions": dev.permissions,
            });
            send(stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
        }
        Err(e) => {
            let out = serde_json::json!({"ok": false, "error": e});
            send(stream, "403 Forbidden", "application/json", out.to_string().as_bytes(), false, keep_alive)
        }
    }
}

fn resolve_obs_bridge_target(state: &SharedState) -> (String, u16, String) {
    let (manual_host, port, token) = {
        let cfg = state.config.lock().unwrap_or_else(|e| e.into_inner());
        (cfg.obs_bridge_host.trim().to_string(), cfg.obs_bridge_port, cfg.obs_bridge_token.clone())
    };
    let host = if !manual_host.is_empty() {
        manual_host
    } else {
        state.effective_target_ip()
    };
    let port = if port == 0 {
        pulselink_proto::DEFAULT_OBS_BRIDGE_PORT
    } else {
        port
    };
    (host, port, token)
}

fn dispatch_obs_bridge(
    state: &SharedState,
    op: &str,
    extra: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let (host, port, token) = resolve_obs_bridge_target(state);
    crate::obs_bridge::send_authed(&host, port, &token, op, extra)
}

fn handle_obs_status(stream: &mut TcpStream, state: &SharedState, keep_alive: bool) -> bool {
    let (host, port, token) = resolve_obs_bridge_target(state);
    let paired = !token.is_empty();
    let configured = !host.is_empty();
    let out = if !configured {
        set_last_bridge_diag(false, "unconfigured", "No OBS host configured");
        serde_json::json!({
            "ok": true,
            "configured": false,
            "paired": paired,
            "reachable": false,
            "bridge_addr": "",
            "error_kind": "unconfigured",
            "error": "No OBS host IP configured yet",
            "status": serde_json::Value::Null,
        })
    } else if !paired {
        match crate::obs_bridge::call_bridge(&host, port, serde_json::json!({"op": "hello"})) {
            Ok(v) if v["ok"].as_bool() == Some(true) => {
                set_last_bridge_diag(true, "", "");
                serde_json::json!({
                    "ok": true,
                    "configured": true,
                    "paired": false,
                    "reachable": true,
                    "bridge_addr": format!("{host}:{port}"),
                    "plugin_version": v["plugin_version"],
                    "status": serde_json::Value::Null,
                })
            }
            Ok(v) => {
                let err = v["error"].as_str().unwrap_or("Unexpected OBS bridge response").to_string();
                let kind = crate::obs_bridge::classify_bridge_error(&err);
                set_last_bridge_diag(false, kind, &err);
                serde_json::json!({
                    "ok": true,
                    "configured": true,
                    "paired": false,
                    "reachable": false,
                    "bridge_addr": format!("{host}:{port}"),
                    "error_kind": kind,
                    "error": err,
                    "status": serde_json::Value::Null,
                })
            }
            Err(e) => {
                let kind = crate::obs_bridge::classify_bridge_error(&e);
                set_last_bridge_diag(false, kind, &e);
                serde_json::json!({
                    "ok": true,
                    "configured": true,
                    "paired": false,
                    "reachable": false,
                    "bridge_addr": format!("{host}:{port}"),
                    "error_kind": kind,
                    "error": e,
                    "status": serde_json::Value::Null,
                })
            }
        }
    } else {
        match crate::obs_bridge::send_authed(&host, port, &token, "status", serde_json::json!({})) {
            Ok(val) => {
                let busy = val["status"]["recording"].as_bool().unwrap_or(false)
                    || val["status"]["streaming"].as_bool().unwrap_or(false);
                state.obs_bridge_busy.store(busy, Ordering::Release);
                set_last_bridge_diag(true, "", "");
                if let Ok(mut c) = state.obs_bridge_cache.lock() { *c = val["status"].clone(); }
                if let Ok(mut t) = state.obs_bridge_cache_at.lock() { *t = Some(Instant::now()); }
                serde_json::json!({
                    "ok": true,
                    "configured": true,
                    "paired": true,
                    "reachable": true,
                    "bridge_addr": format!("{host}:{port}"),
                    "status": val["status"],
                })
            }
            Err(e) => {
                let kind = crate::obs_bridge::classify_bridge_error(&e);
                state.obs_bridge_busy.store(false, Ordering::Release);
                set_last_bridge_diag(false, kind, &e);
                if let Ok(mut c) = state.obs_bridge_cache.lock() { *c = serde_json::Value::Null; }
                if let Ok(mut t) = state.obs_bridge_cache_at.lock() { *t = Some(Instant::now()); }
                serde_json::json!({
                    "ok": true,
                    "configured": true,
                    "paired": true,
                    "reachable": false,
                    "bridge_addr": format!("{host}:{port}"),
                    "error_kind": kind,
                    "error": e,
                    "status": serde_json::Value::Null,
                })
            }
        }
    };
    send(stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
}

fn handle_obs_pair(stream: &mut TcpStream, state: &SharedState, body: &str, keep_alive: bool) -> bool {
    #[derive(Deserialize)]
    struct ObsPairReq {
        #[serde(default)]
        host: String,
        #[serde(default)]
        port: u16,
        #[serde(default)]
        pin: String,
        #[serde(default)]
        auto_local: bool,
        #[serde(default)]
        sync_target: bool,
    }
    let req = match serde_json::from_str::<ObsPairReq>(body) {
        Ok(r) => r,
        Err(e) => return send_save_result(stream, Err(e.to_string()), keep_alive),
    };
    let port = if req.port == 0 { pulselink_proto::DEFAULT_OBS_BRIDGE_PORT } else { req.port };
    if port < 1024 {
        return send_save_result(stream, Err("OBS bridge port must be >= 1024".into()), keep_alive);
    }
    let (default_host, _, _) = resolve_obs_bridge_target(state);
    let host = if req.auto_local {
        "127.0.0.1".to_string()
    } else if !req.host.trim().is_empty() {
        req.host.trim().to_string()
    } else {
        default_host
    };
    if host.is_empty() {
        return send_save_result(stream, Err("Specify Streaming PC IPv4 before pairing".into()), keep_alive);
    }
    if host != "127.0.0.1" && host != "localhost" && !valid_target(&host) {
        return send_save_result(stream, Err("Invalid OBS bridge IPv4 address".into()), keep_alive);
    }
    let own_ip = state.companion.lock().unwrap_or_else(|e| e.into_inner()).lan_ip.clone();
    if !req.auto_local && host != "127.0.0.1" && !own_ip.is_empty() && host == own_ip {
        return send_save_result(
            stream,
            Err(format!("IP {host} คือ IP ของเครื่องนี้เอง — กรอก IP ของเครื่องสตรีมที่เปิด OBS หรือกดปุ่ม 'เครื่องเดียวกัน'")),
            keep_alive,
        );
    }
    let sender_name = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "PulseLune-Sender".into());
    let pair_res = if req.auto_local {
        crate::obs_bridge::auto_pair_local(port, &sender_name)
    } else {
        crate::obs_bridge::pair_with_pin(&host, port, &req.pin, &sender_name)
    }.map_err(|e| {
        let kind = crate::obs_bridge::classify_bridge_error(&e);
        if kind == "refused" {
            format!("ติดต่อ OBS Control Bridge ที่ {host}:{port} ไม่ได้ (ถูกปฏิเสธ/10061) — ตรวจว่าเปิด OBS Studio ที่มีปลั๊กอิน PulseLune Studio (v{}) บนเครื่องสตรีมแล้ว ({e})", env!("CARGO_PKG_VERSION"))
        } else if kind == "timeout" {
            format!("ติดต่อ OBS Control Bridge ที่ {host}:{port} หมดเวลา (10060) — มักเกิดจาก Windows Firewall บล็อกหรือเครือข่ายตั้งเป็น Public ({e})")
        } else {
            e
        }
    });
    match pair_res {
        Ok(val) => {
            let Some(token) = val["token"].as_str().filter(|t| t.len() >= 32) else {
                return send_save_result(stream, Err("Invalid token returned by OBS bridge".into()), keep_alive);
            };
            let save_res = {
                let mut c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                let mut next = c.clone();
                next.obs_bridge_host = host.clone();
                next.obs_bridge_port = port;
                next.obs_bridge_token = token.to_string();
                if req.auto_local || req.sync_target || next.target_ip.eq_ignore_ascii_case("auto") {
                    if host == "127.0.0.1" || valid_target(&host) {
                        next.target_ip = host.clone();
                    }
                }
                next.save().map(|_| {
                    *c = next;
                    state.bump_config_version();
                })
            };
            if let Err(e) = save_res {
                return send_save_result(stream, Err(e), keep_alive);
            }
            set_last_bridge_diag(true, "", "");
            if let Ok(mut cache) = state.obs_bridge_cache.lock() { *cache = val["status"].clone(); }
            if let Ok(mut t) = state.obs_bridge_cache_at.lock() { *t = Some(Instant::now()); }
            let out = serde_json::json!({
                "ok": true,
                "paired": true,
                "bridge_addr": format!("{host}:{port}"),
                "plugin_version": val["plugin_version"],
                "status": val["status"],
            });
            send(stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
        }
        Err(e) => {
            let kind = crate::obs_bridge::classify_bridge_error(&e);
            let out = serde_json::json!({"ok": false, "error_kind": kind, "error": e});
            send(stream, "400 Bad Request", "application/json", out.to_string().as_bytes(), false, keep_alive)
        }
    }
}

/// On-demand Windows network profile + firewall rule check (never called in background loops).
fn query_windows_net_health() -> serde_json::Value {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        // Never export Wi-Fi SSID ($_.Name) — expose only InterfaceAlias and NetworkCategory.
        let ps = "$p = @(Get-NetConnectionProfile | Where-Object { $_.IPv4Connectivity -ne 'Disconnected' } | ForEach-Object { @{name='[redacted]'; alias=$_.InterfaceAlias; category=[string]$_.NetworkCategory} }); \
                  $r = @(Get-NetFirewallRule -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like 'PulseLune*' -and $_.Enabled -eq 'True' -and $_.Direction -eq 'Inbound' } | ForEach-Object { @{name=$_.DisplayName; profile=[string]$_.Profile; action=[string]$_.Action} }); \
                  @{profiles=$p; rules=$r} | ConvertTo-Json -Compress -Depth 3";
        if let Ok(out) = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", ps])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if out.status.success() {
                if let Ok(mut v) = serde_json::from_slice::<serde_json::Value>(&out.stdout) {
                    let any_public = v["profiles"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|p| p["category"].as_str().is_some_and(|c| c.eq_ignore_ascii_case("Public")));
                    let has_public_rule = v["rules"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|r| {
                            r["action"].as_str() == Some("Allow")
                                && r["profile"].as_str().is_some_and(|pr| {
                                    pr.contains("Public") || pr.eq_ignore_ascii_case("Any")
                                })
                        });
                    let has_any_rule = v["rules"]
                        .as_array()
                        .is_some_and(|arr| !arr.is_empty());
                    if let Some(obj) = v.as_object_mut() {
                        obj.insert("ok".into(), serde_json::json!(true));
                        obj.insert("any_public".into(), serde_json::json!(any_public));
                        obj.insert("has_any_rule".into(), serde_json::json!(has_any_rule));
                        obj.insert("has_public_rule".into(), serde_json::json!(has_public_rule));
                        obj.insert("firewall_risk".into(), serde_json::json!(!has_any_rule || (any_public && !has_public_rule)));
                    }
                    return v;
                }
            }
        }
    }
    serde_json::json!({
        "ok": false,
        "any_public": false,
        "has_any_rule": false,
        "has_public_rule": false,
        "firewall_risk": false,
        "profiles": [],
        "rules": []
    })
}

// Localhost-only UI. Never accept a client-supplied process ID or window handle.
fn local_moonlight(close: bool) -> usize {
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
    };
    struct Scan { close: bool, count: usize }
    unsafe extern "system" fn visit(hwnd: HWND, param: LPARAM) -> BOOL {
        let scan = &mut *(param.0 as *mut Scan);
        if !IsWindowVisible(hwnd).as_bool() { return BOOL(1); }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if crate::screen::exe_name_from_pid(pid).is_some_and(|s| s.eq_ignore_ascii_case("moonlight.exe")) {
            if !scan.close { scan.count = 1; return BOOL(0); }
            let mut current = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut current));
            if current == pid && PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() {
                scan.count += 1;
            }
        }
        BOOL(1)
    }
    let mut scan = Scan {close, count:0};
    unsafe { let _ = EnumWindows(Some(visit), LPARAM(&mut scan as *mut Scan as isize)); }
    scan.count
}

fn handle_obs_command(stream: &mut TcpStream, state: &SharedState, body: &str, keep_alive: bool) -> bool {
    #[derive(Deserialize)]
    struct ObsCmdReq {
        action: String,
        #[serde(default)]
        scene: String,
        #[serde(default)]
        confirmed: bool,
        #[serde(default)]
        muted: bool,
        #[serde(default = "obs_yes")]
        include_music: bool,
        #[serde(default = "obs_yes")]
        include_cam: bool,
        #[serde(default = "obs_yes")]
        vod_exclude_track2: bool,
    }
    fn obs_yes() -> bool { true }
    let req = match serde_json::from_str::<ObsCmdReq>(body) {
        Ok(r) => r,
        Err(e) => return send_save_result(stream, Err(e.to_string()), keep_alive),
    };
    let (op, extra) = match req.action.as_str() {
        "stop_moonlight" | "close_local_moonlight" if !req.confirmed => {
            return send(stream,"400 Bad Request","application/json",br#"{"ok":false,"error":"Explicit Moonlight action required"}"#,false,keep_alive)
        }
        "close_local_moonlight" => {
            let requested = local_moonlight(true);
            return send(stream,"200 OK","application/json",serde_json::json!({"ok":true,"requested":requested}).to_string().as_bytes(),false,keep_alive)
        }
        "stop_moonlight" => ("stop_moonlight", serde_json::json!({"confirmed": true})),
        "scene_switch" => ("scene_switch", serde_json::json!({"scene": req.scene})),
        "panic_brb" => {
            let _ = state.set_panic(true);
            ("panic_brb", serde_json::json!({}))
        }
        "mute_obs_mics" => ("mute_obs_mics", serde_json::json!({"muted": req.muted})),
        "record_start" => ("record_start", serde_json::json!({})),
        "record_stop" => {
            if !req.confirmed {
                return send(stream, "400 Bad Request", "application/json", br#"{"ok":false,"error":"Confirmation required to stop recording"}"#, false, keep_alive);
            }
            ("record_stop", serde_json::json!({"confirmed": true}))
        }
        "live_start" | "live_stop" => {
            if !req.confirmed {
                return send(stream, "400 Bad Request", "application/json", br#"{"ok":false,"error":"Confirmation required for live start/stop"}"#, false, keep_alive);
            }
            (req.action.as_str(), serde_json::json!({"confirmed": true}))
        }
        "replay_save" => ("replay_save", serde_json::json!({})),
        "replay_start" => ("replay_start", serde_json::json!({})),
        "auto_setup" => (
            "auto_setup",
            serde_json::json!({
                "include_music": req.include_music,
                "include_cam": req.include_cam,
                "vod_exclude_track2": req.vod_exclude_track2,
            }),
        ),
        _ => return send(stream, "400 Bad Request", "application/json", br#"{"ok":false,"error":"Unknown OBS action"}"#, false, keep_alive),
    };
    match dispatch_obs_bridge(state, op, extra) {
        Ok(val) => send(stream, "200 OK", "application/json", val.to_string().as_bytes(), false, keep_alive),
        Err(e) => {
            let out = serde_json::json!({"ok": false, "error": e});
            send(stream, "502 Bad Gateway", "application/json", out.to_string().as_bytes(), false, keep_alive)
        }
    }
}

fn handle_deck_layout_get(stream: &mut TcpStream, state: &SharedState, bearer: Option<&str>, keep_alive: bool) -> bool {
    let Some(tok) = bearer else {
        return send(stream, "401 Unauthorized", "application/json", br#"{"ok":false,"error":"Missing bearer token"}"#, false, keep_alive);
    };
    let layout_opt = {
        let mut deck = state.deck.lock().unwrap();
        deck.authenticate(tok, crate::deck::now_unix_ms()).map(|_| deck.layout.clone())
    };
    let Some(layout) = layout_opt else {
        return send(stream, "401 Unauthorized", "application/json", br#"{"ok":false,"error":"Invalid or revoked device token"}"#, false, keep_alive);
    };
    let out = serde_json::json!({ "ok": true, "layout": layout });
    send(stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
}

fn handle_deck_state(stream: &mut TcpStream, state: &SharedState, bearer: Option<&str>, keep_alive: bool) -> bool {
    let Some(tok) = bearer else {
        return send(stream, "401 Unauthorized", "application/json", br#"{"ok":false,"error":"Missing bearer token"}"#, false, keep_alive);
    };
    let (perms, layout) = {
        let mut deck = state.deck.lock().unwrap();
        let Some(perms) = deck.authenticate(tok, crate::deck::now_unix_ms()) else {
            return send(stream, "401 Unauthorized", "application/json", br#"{"ok":false,"error":"Invalid or revoked device token"}"#, false, keep_alive);
        };
        (perms, deck.layout.clone())
    };
    // Single-flight rate-limited OBS Control Bridge query (<= 0.5 Hz OK, 5 s cooldown on error)
    // so unreachable OBS never stampedes Sender's 32 HTTP workers or stalls OBS's Qt UI thread!
    let obs_bridge_status = {
        let (_, _, bridge_tok) = resolve_obs_bridge_target(state);
        if bridge_tok.is_empty() {
            serde_json::Value::Null
        } else {
            let cached_null = state.obs_bridge_cache.lock().map(|g| g.is_null()).unwrap_or(true);
            let min_wait = if cached_null { Duration::from_secs(5) } else { Duration::from_secs(2) };
            let stale = state.obs_bridge_cache_at.lock().ok()
                .map(|g| g.is_none_or(|t| t.elapsed() >= min_wait))
                .unwrap_or(true);
            if stale && DECK_OBS_POLLING.compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                match dispatch_obs_bridge(state, "status", serde_json::json!({})) {
                    Ok(val) => {
                        let st_val = val["status"].clone();
                        let busy = st_val["recording"].as_bool().unwrap_or(false)
                            || st_val["streaming"].as_bool().unwrap_or(false);
                        state.obs_bridge_busy.store(busy, Ordering::Release);
                        if let Ok(mut c) = state.obs_bridge_cache.lock() { *c = st_val; }
                    }
                    Err(_) => {
                        state.obs_bridge_busy.store(false, Ordering::Release);
                        if let Ok(mut c) = state.obs_bridge_cache.lock() { *c = serde_json::Value::Null; }
                    }
                }
                if let Ok(mut t) = state.obs_bridge_cache_at.lock() { *t = Some(Instant::now()); }
                DECK_OBS_POLLING.store(false, Ordering::Release);
            }
            state.obs_bridge_cache.lock().map(|g| g.clone()).unwrap_or(serde_json::Value::Null)
        }
    };
    let obs_reachable = !obs_bridge_status.is_null();
    let obs_connected = obs_bridge_status["obs_connected"].as_bool().unwrap_or(false)
        || state.obs_audio_active.load(Ordering::Relaxed)
        || state.obs_mic_active.load(Ordering::Relaxed);
    let cfg = state.config.lock().unwrap();
    let sc = screen::status();
    let out = serde_json::json!({
        "ok": true,
        "panic_active": cfg.panic_active,
        "mic_muted": cfg.mic_muted,
        "mic_selected": !cfg.mic_device_id.is_empty(),
        "mic_gate_open": state.mic_gate_open.load(Ordering::Relaxed),
        "mic_input_db": SharedState::get_f32(&state.mic_input_db_bits),
        "active_profile": cfg.active_profile,
        "obs_connected": obs_connected,
        "obs_bridge": { "reachable": obs_reachable, "status": obs_bridge_status },
        "screen_active": screen::is_active(),
        "camera": {
            "enabled": cfg.camera.enabled,
            "privacy_muted": cfg.camera.privacy_muted,
        },
        "screen": {
            "active": sc["active"],
            "fps": sc["fps"],
            "kbps": sc["kbps"],
            "video_codec": sc["video_codec"],
            "privacy_shield_hits": sc["privacy_shield_hits"],
        },
        "mixer": {
            "game": { "volume_pct": cfg.game_volume_pct, "muted": cfg.game_muted, "peak": SharedState::get_f32(&state.game_peak_bits) },
            "chat": { "volume_pct": cfg.chat_volume_pct, "muted": cfg.chat_muted, "peak": SharedState::get_f32(&state.chat_peak_bits) },
            "music": { "volume_pct": cfg.music_volume_pct, "muted": cfg.music_muted, "peak": SharedState::get_f32(&state.music_peak_bits) },
            "mic": { "volume_pct": cfg.mic_volume_pct, "muted": cfg.mic_muted, "peak": SharedState::get_f32(&state.mic_peak_bits) },
        },
        "permissions": perms,
        "layout": layout,
    });
    send(stream, "200 OK", "application/json", out.to_string().as_bytes(), false, keep_alive)
}

fn handle_deck_command(stream: &mut TcpStream, state: &SharedState, bearer: Option<&str>, body: &str, keep_alive: bool) -> bool {
    let Some(tok) = bearer else {
        return send(stream, "401 Unauthorized", "application/json", br#"{"ok":false,"error":"Missing bearer token"}"#, false, keep_alive);
    };
    let req: crate::deck::DeckCommandRequest = match serde_json::from_str(body) {
        Ok(r) => r,
        Err(e) => {
            let out = serde_json::json!({"ok": false, "error": e.to_string()});
            return send(stream, "400 Bad Request", "application/json", out.to_string().as_bytes(), false, keep_alive);
        }
    };
    {
        let mut deck = state.deck.lock().unwrap();
        let now_ms = crate::deck::now_unix_ms();
        let Some(perms) = deck.authenticate(tok, now_ms) else {
            return send(stream, "401 Unauthorized", "application/json", br#"{"ok":false,"error":"Invalid or revoked device token"}"#, false, keep_alive);
        };
        if let Err(err) = deck.validate_command(&perms, &req, now_ms) {
            let out = serde_json::json!({"ok": false, "error": err});
            return send(stream, "403 Forbidden", "application/json", out.to_string().as_bytes(), false, keep_alive);
        }
    }
    let (sender_res, obs_res) = if req.action.trim() == "macro" {
        let steps: Vec<String> = req
            .value
            .as_ref()
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();
        let mut all_ok = true;
        let mut s_msgs = Vec::new();
        let mut o_msgs = Vec::new();
        for step in &steps {
            let (sr, or_) = execute_single_deck_action(state, step, req.confirmed, req.value.as_ref());
            if !sr.ok || !or_.ok { all_ok = false; }
            if sr.detail != "n/a" { s_msgs.push(sr.detail); }
            if or_.detail != "n/a" { o_msgs.push(or_.detail); }
        }
        (
            crate::deck::TargetOutcome { ok: all_ok, detail: if s_msgs.is_empty() { "n/a".into() } else { s_msgs.join("; ") } },
            crate::deck::TargetOutcome { ok: all_ok, detail: if o_msgs.is_empty() { "n/a".into() } else { o_msgs.join("; ") } },
        )
    } else {
        execute_single_deck_action(state, req.action.trim(), req.confirmed, req.value.as_ref())
    };
    let result = crate::deck::DeckCommandResult {
        ok: sender_res.ok && obs_res.ok,
        request_id: req.request_id,
        sender: sender_res,
        obs: obs_res,
    };
    send(stream, "200 OK", "application/json", serde_json::to_vec(&result).unwrap_or_default().as_slice(), false, keep_alive)
}

fn execute_single_deck_action(
    state: &SharedState,
    action: &str,
    confirmed: bool,
    value: Option<&serde_json::Value>,
) -> (crate::deck::TargetOutcome, crate::deck::TargetOutcome) {
    let na = || crate::deck::TargetOutcome { ok: true, detail: "n/a".into() };
    let obs_outcome = |op: &str, payload: serde_json::Value| -> crate::deck::TargetOutcome {
        match dispatch_obs_bridge(state, op, payload) {
            Ok(val) => crate::deck::TargetOutcome {
                ok: true,
                detail: val["detail"].as_str().unwrap_or("OK").to_string(),
            },
            Err(e) => crate::deck::TargetOutcome { ok: false, detail: e },
        }
    };
    match action {
        "panic_on" => {
            let s = match state.set_panic(true) {
                Ok(()) => crate::deck::TargetOutcome { ok: true, detail: "Panic engaged & saved".into() },
                Err(e) => crate::deck::TargetOutcome { ok: true, detail: format!("Panic engaged (save failed: {e})") },
            };
            let o = obs_outcome("panic_brb", serde_json::json!({}));
            (s, o)
        }
        "toggle_mic_mute" => {
            let next_muted = !state.config.lock().unwrap().mic_muted;
            match state.set_mic_muted(next_muted) {
                Ok(()) => (crate::deck::TargetOutcome { ok: true, detail: format!("Mic muted={next_muted}") }, na()),
                Err(e) => (crate::deck::TargetOutcome { ok: next_muted, detail: e }, na()),
            }
        }
        "set_mic_muted:true" => match state.set_mic_muted(true) {
            Ok(()) => (crate::deck::TargetOutcome { ok: true, detail: "Mic muted".into() }, na()),
            Err(e) => (crate::deck::TargetOutcome { ok: true, detail: format!("Mic muted fail-closed (save error: {e})") }, na()),
        },
        "set_mic_muted:false" => match state.set_mic_muted(false) {
            Ok(()) => (crate::deck::TargetOutcome { ok: true, detail: "Mic unmuted".into() }, na()),
            Err(e) => (crate::deck::TargetOutcome { ok: false, detail: e }, na()),
        },
        "camera_on" | "camera_off" | "camera_privacy_toggle" | "toggle_cam_privacy" => {
            let mut c = state.config.lock().unwrap();
            if c.panic_active && action == "camera_on" {
                return (crate::deck::TargetOutcome { ok: false, detail: "Exit Panic Mode before enabling camera".into() }, na());
            }
            let mut next = c.clone();
            match action {
                "camera_on" => {
                    next.camera.enabled = true;
                    next.camera.privacy_muted = false;
                }
                "camera_off" => {
                    next.camera.enabled = false;
                    next.camera.privacy_muted = true;
                }
                _ => {
                    if !next.panic_active {
                        next.camera.privacy_muted = !next.camera.privacy_muted;
                    } else {
                        next.camera.privacy_muted = true;
                    }
                }
            }
            let res = next.save();
            if res.is_ok() {
                *c = next;
                state.sync_hot_atomics_from_cfg(&c);
                state.camera_dirty.store(true, Ordering::Relaxed);
                camera::notify_camera_config_changed();
                (crate::deck::TargetOutcome { ok: true, detail: format!("{action} ok") }, na())
            } else {
                let err = res.err().unwrap_or_default();
                if action != "camera_on" {
                    c.camera.privacy_muted = true;
                    state.sync_hot_atomics_from_cfg(&c);
                    state.camera_dirty.store(true, Ordering::Relaxed);
                    camera::notify_camera_config_changed();
                }
                (crate::deck::TargetOutcome { ok: action == "camera_off", detail: err }, na())
            }
        }
        a if a.starts_with("set_bus_muted:") => {
            let mut parts = a["set_bus_muted:".len()..].splitn(2, ':');
            let bus = parts.next().unwrap_or("");
            let muted = match parts.next() {
                Some("true") => true,
                Some("false") => false,
                _ => return (crate::deck::TargetOutcome { ok: false, detail: "Invalid mute value".into() }, na()),
            };
            if bus == "mic" {
                match state.set_mic_muted(muted) {
                    Ok(()) => (crate::deck::TargetOutcome { ok: true, detail: format!("mic muted={muted}") }, na()),
                    Err(e) => (crate::deck::TargetOutcome { ok: muted, detail: e }, na()),
                }
            } else {
                let mut c = state.config.lock().unwrap();
                if c.panic_active && !muted {
                    return (crate::deck::TargetOutcome { ok: false, detail: "Exit Panic Mode before unmuting bus".into() }, na());
                }
                let mut next = c.clone();
                match bus {
                    "game" => next.game_muted = muted,
                    "chat" => next.chat_muted = muted,
                    "music" => next.music_muted = muted,
                    _ => return (crate::deck::TargetOutcome { ok: false, detail: "Unknown bus".into() }, na()),
                }
                match next.save() {
                    Ok(()) => { *c = next; state.sync_hot_atomics_from_cfg(&c); state.config_dirty.store(true, Ordering::Relaxed); (crate::deck::TargetOutcome { ok: true, detail: format!("{bus} muted={muted}") }, na()) }
                    Err(e) => {
                        if muted {
                            match bus {
                                "game" => c.game_muted = true,
                                "chat" => c.chat_muted = true,
                                "music" => c.music_muted = true,
                                _ => {}
                            }
                            state.sync_hot_atomics_from_cfg(&c);
                            state.config_dirty.store(true, Ordering::Relaxed);
                        }
                        (crate::deck::TargetOutcome { ok: false, detail: e }, na())
                    }
                }
            }
        }
        a if a.starts_with("set_bus_vol:") => {
            let mut parts = a["set_bus_vol:".len()..].splitn(2, ':');
            let bus = parts.next().unwrap_or("");
            let Some(vol) = parts.next().and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite() && (0.0..=200.0).contains(v)) else {
                return (crate::deck::TargetOutcome { ok: false, detail: "Invalid volume (must be finite 0..200)".into() }, na());
            };
            let mut c = state.config.lock().unwrap();
            let mut next = c.clone();
            match bus {
                "game" => next.game_volume_pct = vol,
                "chat" => next.chat_volume_pct = vol,
                "music" => next.music_volume_pct = vol,
                "mic" => next.mic_volume_pct = vol,
                _ => return (crate::deck::TargetOutcome { ok: false, detail: "Unknown bus".into() }, na()),
            }
            match next.save_into_active_profile() {
                Ok(()) => { *c = next; state.sync_hot_atomics_from_cfg(&c); state.config_dirty.store(true, Ordering::Relaxed); (crate::deck::TargetOutcome { ok: true, detail: format!("{bus}={vol:.0}%") }, na()) }
                Err(e) => (crate::deck::TargetOutcome { ok: false, detail: e }, na()),
            }
        }
        "stop_screen" => {
            screen::set_active(false);
            (crate::deck::TargetOutcome { ok: true, detail: "Screen sharing stopped".into() }, na())
        }
        a if a.starts_with("profile:") => {
            let pid = &a["profile:".len()..];
            let mut c = state.config.lock().unwrap();
            match c.apply_profile(pid) {
                Ok(true) => {
                    state.sync_hot_atomics_from_cfg(&c);
                    state.config_dirty.store(true, Ordering::Relaxed);
                    (crate::deck::TargetOutcome { ok: true, detail: format!("Profile {pid} applied") }, na())
                }
                Ok(false) => (crate::deck::TargetOutcome { ok: false, detail: "Profile not found".into() }, na()),
                Err(e) => (crate::deck::TargetOutcome { ok: false, detail: e }, na()),
            }
        }
        "scene_switch" => {
            let scene = value.and_then(|v| v.as_str().or_else(|| v["scene"].as_str())).unwrap_or("").trim();
            if scene.is_empty() {
                (na(), crate::deck::TargetOutcome { ok: false, detail: "Missing scene name".into() })
            } else {
                (na(), obs_outcome("scene_switch", serde_json::json!({"scene": scene})))
            }
        }
        a if a.starts_with("obs_scene:") => {
            let scene = &a["obs_scene:".len()..];
            (na(), obs_outcome("scene_switch", serde_json::json!({"scene": scene})))
        }
        "obs_replay_save" => (na(), obs_outcome("replay_save", serde_json::json!({}))),
        "obs_replay_start" => (na(), obs_outcome("replay_start", serde_json::json!({}))),
        "obs_record_start" => (na(), obs_outcome("record_start", serde_json::json!({}))),
        "obs_record_stop" => (na(), obs_outcome("record_stop", serde_json::json!({"confirmed": confirmed}))),
        "live_start" | "live_stop" => (na(), obs_outcome(action, serde_json::json!({"confirmed": confirmed}))),
        a if a.starts_with("sys:") => {
            let key = &a["sys:".len()..];
            match crate::launcher::execute_system_action(key) {
                Ok(msg) => (crate::deck::TargetOutcome { ok: true, detail: msg }, na()),
                Err(e) => (crate::deck::TargetOutcome { ok: false, detail: e }, na()),
            }
        }
        a if a.starts_with("open_chat_pc:") => {
            let cid = a["open_chat_pc:".len()..].trim();
            let ch_opt = state.deck.lock().unwrap().layout.find_chat(cid).cloned();
            let Some(ch) = ch_opt else {
                return (na(), crate::deck::TargetOutcome { ok: false, detail: "Chat channel not found".into() });
            };
            if !crate::deck::is_safe_http_url(&ch.url) {
                return (na(), crate::deck::TargetOutcome { ok: false, detail: "Invalid chat URL".into() });
            }
            (na(), obs_outcome("launch_local", serde_json::json!({"launch_kind": "url", "launch_target": ch.url})))
        }
        a if a.starts_with("launch_btn:") => {
            let bid = a["launch_btn:".len()..].trim();
            let btn_opt = state.deck.lock().unwrap().layout.find_button(bid).cloned();
            let Some(btn) = btn_opt else {
                return (crate::deck::TargetOutcome { ok: false, detail: "Button not found in PC allowlist".into() }, na());
            };
            let (kind, rest) = match btn.action.split_once(':') {
                Some((k, r)) if matches!(k, "app" | "folder" | "url" | "sys") => (k, r.trim()),
                _ => return (crate::deck::TargetOutcome { ok: false, detail: "Button is not a launch action".into() }, na()),
            };
            let target = if kind == "sys" {
                if !rest.is_empty() { rest } else { btn.param.trim() }
            } else if !btn.param.trim().is_empty() {
                btn.param.trim()
            } else {
                rest
            };
            let run_sender = || match crate::launcher::launch_local_target(kind, target) {
                Ok(msg) => crate::deck::TargetOutcome { ok: true, detail: msg },
                Err(e) => crate::deck::TargetOutcome { ok: false, detail: e },
            };
            let run_obs = || obs_outcome("launch_local", serde_json::json!({"launch_kind": kind, "launch_target": target}));
            match btn.target {
                crate::deck::DeckTarget::Sender => (run_sender(), na()),
                crate::deck::DeckTarget::Obs => (na(), run_obs()),
                crate::deck::DeckTarget::Both => (run_sender(), run_obs()),
            }
        }
        _ => (
            crate::deck::TargetOutcome { ok: false, detail: "Unsupported action".into() },
            crate::deck::TargetOutcome { ok: false, detail: "Unsupported action".into() },
        ),
    }
}
