//! On-Demand PulseLune Studio OBS Control Center (`127.0.0.1:48287` + Edge/Chrome `--app` window).
//!
//! Architecture & Resource Doctrine:
//! - **Zero Idle Overhead:** `obs_module_load()` spawns ZERO threads, ZERO sockets, ZERO memory.
//! - Server binds strictly to `127.0.0.1` ONLY when the user clicks `Tools -> PulseLune Settings`.
//! - Protected by a 128-bit CSPRNG session token (`BCryptGenRandom`), `Host`/`Origin` CSRF guard,
//!   and `Cache-Control: no-store`. Never binds to LAN interfaces.
//! - Automatically shuts down `1.2 s` after window close (`POST /api/close`) or after `30 s` idle.
//! - Pure C ABI compatible across OBS Studio 30–34+ (zero Qt linkage).

use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::{control_bridge, telemetry, updater, voice_fx};

const DEFAULT_UI_PORT: u16 = 48287;
const IDLE_SHUTDOWN_MS: u64 = 30_000;
const CLOSE_GRACE_MS: u64 = 1_200;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const UI_HTML: &str = include_str!("tools_ui.html");
const APP_ICO: &[u8] = include_bytes!("../../../../../assets/pulselune.ico");
const APP_ICON_PNG: &[u8] = include_bytes!("../../../../../assets/pulselune-mark.png");
const WEB_MANIFEST: &[u8] = br##"{"name":"PulseLune OBS","short_name":"PulseLune","start_url":"/","display":"standalone","background_color":"#090c12","theme_color":"#090c12","icons":[{"src":"/icon.png","sizes":"256x256","type":"image/png"},{"src":"/favicon.ico","sizes":"64x64 32x32 16x16","type":"image/x-icon"}]}"##;
const F_400_TH: &[u8] = include_bytes!("../../../ui/fonts/sarabun-400-thai.woff2");
const F_400_LA: &[u8] = include_bytes!("../../../ui/fonts/sarabun-400-latin.woff2");
const F_600_TH: &[u8] = include_bytes!("../../../ui/fonts/sarabun-600-thai.woff2");
const F_600_LA: &[u8] = include_bytes!("../../../ui/fonts/sarabun-600-latin.woff2");
const F_700_TH: &[u8] = include_bytes!("../../../ui/fonts/sarabun-700-thai.woff2");
const F_700_LA: &[u8] = include_bytes!("../../../ui/fonts/sarabun-700-latin.woff2");

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
struct UiPrefs {
    lang: String,
    manual_ip: String,
    include_music: bool,
    include_cam: bool,
    vod_exclude_t2: bool,
    report_full_details: bool,
}

impl Default for UiPrefs {
    fn default() -> Self {
        Self {
            lang: "th".into(),
            manual_ip: String::new(),
            include_music: true,
            include_cam: false,
            vod_exclude_t2: true,
            report_full_details: false,
        }
    }
}

fn prefs_path() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let dir = PathBuf::from(base).join("PulseLuneStudio");
    let _ = fs::create_dir_all(&dir);
    Some(dir.join("obs_ui_prefs.json"))
}

fn load_prefs() -> UiPrefs {
    let Some(p) = prefs_path() else {
        return UiPrefs::default();
    };
    let Ok(raw) = fs::read_to_string(p) else {
        return UiPrefs::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_prefs(prefs: &UiPrefs) {
    let Some(p) = prefs_path() else { return };
    let Ok(bytes) = serde_json::to_vec_pretty(prefs) else { return };
    let tmp = p.with_extension("json.tmp");
    if fs::write(&tmp, bytes).is_ok() {
        let _ = fs::rename(&tmp, &p);
    }
}

fn random_hex_token() -> String {
    let mut buf = [0u8; 16];
    let ok = unsafe {
        windows_sys::Win32::Security::Cryptography::BCryptGenRandom(
            std::ptr::null_mut(),
            buf.as_mut_ptr(),
            buf.len() as u32,
            0x0000_0002, // BCRYPT_USE_SYSTEM_PREFERRED_RNG
        ) == 0
    };
    if !ok {
        let seed = telemetry::uptime_ms() ^ (std::process::id() as u64).rotate_left(17);
        for (i, b) in buf.iter_mut().enumerate() {
            *b = seed.rotate_left((i * 7) as u32) as u8;
        }
    }
    let mut out = String::with_capacity(32);
    for b in buf {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

struct PanelState {
    stop: AtomicBool,
    port: AtomicU16,
    last_ping_ms: AtomicU64,
    close_requested_ms: AtomicU64,
    token: String,
    prefs: Mutex<UiPrefs>,
    last_diag: Mutex<Option<telemetry::DiagnosticsReport>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

static PANEL: OnceLock<Mutex<Option<Arc<PanelState>>>> = OnceLock::new();

fn panel_slot() -> &'static Mutex<Option<Arc<PanelState>>> {
    PANEL.get_or_init(|| Mutex::new(None))
}

/// Starts the on-demand loopback UI server (if not running) and opens the Obsidian Control Center window.
pub fn open_panel() {
    updater::check_for_updates_if_stale();
    let url = {
        let mut slot = panel_slot().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref st) = *slot {
            if !st.stop.load(Ordering::Acquire) {
                st.last_ping_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
                st.close_requested_ms.store(0, Ordering::Relaxed);
                format!("http://127.0.0.1:{}/", st.port.load(Ordering::Acquire))
            } else {
                *slot = None;
                match spawn_server() {
                    Ok((st, port)) => {
                        *slot = Some(st);
                        format!("http://127.0.0.1:{port}/")
                    }
                    Err(_) => return,
                }
            }
        } else {
            match spawn_server() {
                Ok((st, port)) => {
                    *slot = Some(st);
                    format!("http://127.0.0.1:{port}/")
                }
                Err(_) => return,
            }
        }
    };
    launch_app_window(&url);
}

/// Stops the loopback UI server cleanly (called from `obs_module_unload()`).
pub fn close_panel() {
    let st_opt = panel_slot().lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(st) = st_opt {
        st.stop.store(true, Ordering::Release);
        let port = st.port.load(Ordering::Acquire);
        if port > 0 {
            // Wake blocking accept() cleanly.
            let _ = TcpStream::connect_timeout(
                &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
                Duration::from_millis(80),
            );
        }
        if let Some(h) = st.worker.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = h.join();
        }
    }
}

fn spawn_server() -> Result<(Arc<PanelState>, u16), String> {
    let listener = TcpListener::bind(("127.0.0.1", DEFAULT_UI_PORT))
        .or_else(|_| TcpListener::bind(("127.0.0.1", 0)))
        .map_err(|e| format!("bind failed: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let _ = listener.set_nonblocking(true);

    let loaded_prefs = load_prefs();
    if !loaded_prefs.manual_ip.is_empty() {
        telemetry::set_manual_sender_ip(loaded_prefs.manual_ip.clone());
    }
    let st = Arc::new(PanelState {
        stop: AtomicBool::new(false),
        port: AtomicU16::new(port),
        last_ping_ms: AtomicU64::new(telemetry::uptime_ms().max(1)),
        close_requested_ms: AtomicU64::new(0),
        token: random_hex_token(),
        prefs: Mutex::new(loaded_prefs),
        last_diag: Mutex::new(None),
        worker: Mutex::new(None),
    });
    let st_run = st.clone();
    let handle = thread::spawn(move || server_loop(listener, st_run));
    *st.worker.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle);
    Ok((st, port))
}

fn server_loop(listener: TcpListener, st: Arc<PanelState>) {
    while !st.stop.load(Ordering::Acquire) {
        let now = telemetry::uptime_ms().max(1);
        let close_at = st.close_requested_ms.load(Ordering::Relaxed);
        if close_at > 0 && now.saturating_sub(close_at) >= CLOSE_GRACE_MS {
            break;
        }
        let last_ping = st.last_ping_ms.load(Ordering::Relaxed);
        if last_ping > 0 && now.saturating_sub(last_ping) >= IDLE_SHUTDOWN_MS {
            break;
        }

        match listener.accept() {
            Ok((stream, _)) => {
                let st_c = st.clone();
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
                // Spawn a short-lived worker so slow `/api/diagnostics` probes never stall `/api/state` or `/api/close`.
                thread::spawn(move || handle_client(stream, &st_c));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => {
                thread::sleep(Duration::from_millis(120));
            }
        }
    }
    st.stop.store(true, Ordering::Release);
    if let Ok(mut slot) = panel_slot().lock() {
        if slot.as_ref().is_some_and(|s| Arc::ptr_eq(s, &st)) {
            *slot = None;
        }
    }
}

fn ensure_icon_file() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")?;
    let dir = PathBuf::from(base).join("PulseLuneStudio");
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("pulselune.ico");
    let needs_write = fs::metadata(&path).map(|m| m.len() != APP_ICO.len() as u64).unwrap_or(true);
    if needs_write {
        let _ = fs::write(&path, APP_ICO);
    }
    Some(path)
}

fn apply_app_window_icon_once() {
    let Some(ico_path) = ensure_icon_file() else { return };
    thread::spawn(move || {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON,
            LR_LOADFROMFILE, WM_SETICON,
        };
        let title: Vec<u16> = "PulseLune Studio \u{2014} OBS Control Center\0".encode_utf16().collect();
        let wpath: Vec<u16> = ico_path
            .as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            let h_sm = LoadImageW(0, wpath.as_ptr(), IMAGE_ICON, 16, 16, LR_LOADFROMFILE);
            let h_lg = LoadImageW(0, wpath.as_ptr(), IMAGE_ICON, 32, 32, LR_LOADFROMFILE);
            if h_sm == 0 && h_lg == 0 {
                return;
            }
            for _ in 0..20 {
                let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
                if hwnd != 0 {
                    if h_sm != 0 {
                        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, h_sm);
                    }
                    if h_lg != 0 {
                        SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, h_lg);
                    }
                    break;
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
    });
}

fn launch_app_window(url: &str) {
    let profile_dir = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("PulseLuneStudio")
        .join("obs-ui");
    let _ = fs::create_dir_all(&profile_dir);
    let profile_arg = format!("--user-data-dir={}", profile_dir.display());
    let candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    ];
    for exe in candidates {
        if Path::new(exe).is_file() {
            let arg_app = format!("--app={url}");
            if Command::new(exe)
                .args([
                    arg_app.as_str(),
                    "--window-size=1140,800",
                    profile_arg.as_str(),
                    "--no-first-run",
                    "--disable-extensions",
                    "--disable-background-mode",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn()
                .is_ok()
            {
                apply_app_window_icon_once();
                return;
            }
        }
    }
    // Fallback to user default browser (one-shot on explicit user click).
    let _ = Command::new("cmd.exe").args(["/c", "start", "", url]).creation_flags(CREATE_NO_WINDOW).spawn();
}

fn send_resp(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let hdr = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(hdr.as_bytes());
    let _ = stream.write_all(body);
}

fn send_json(stream: &mut TcpStream, status: &str, val: serde_json::Value) {
    let body = val.to_string();
    send_resp(stream, status, "application/json; charset=utf-8", body.as_bytes());
}

fn read_http_request(stream: &mut TcpStream) -> Option<(String, String, String, String, String, String)> {
    let mut buf = Vec::with_capacity(4096);
    let mut chunk = [0u8; 2048];
    let header_end;
    loop {
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if buf.len() > 32 * 1024 {
            return None;
        }
    }
    let head = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = head.lines();
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_uppercase();
    let full_path = parts.next()?.to_string();
    let (path, query) = match full_path.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (full_path, String::new()),
    };

    let mut host = String::new();
    let mut origin = String::new();
    let mut token = String::new();
    let mut content_len = 0usize;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match kl.as_str() {
                "host" => host = val.to_string(),
                "origin" => origin = val.to_string(),
                "x-pl-token" => token = val.to_string(),
                "content-length" => content_len = val.parse().unwrap_or(0).min(128 * 1024),
                _ => {}
            }
        }
    }

    let mut body = buf[header_end..].to_vec();
    while body.len() < content_len {
        let to_read = (content_len - body.len()).min(chunk.len());
        let n = stream.read(&mut chunk[..to_read]).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    let body_str = String::from_utf8_lossy(&body[..body.len().min(content_len)]).into_owned();
    Some((method, path, query, host, origin, format!("{token}\0{body_str}")))
}

fn valid_loopback_host(host: &str, port: u16) -> bool {
    let h = host.to_ascii_lowercase();
    h == format!("127.0.0.1:{port}") || h == format!("localhost:{port}")
}

fn valid_loopback_origin(origin: &str, port: u16) -> bool {
    if origin.is_empty() {
        return true;
    }
    let o = origin.to_ascii_lowercase();
    o == format!("http://127.0.0.1:{port}") || o == format!("http://localhost:{port}")
}

fn query_token(query: &str) -> Option<&str> {
    for kv in query.split('&') {
        if let Some((k, v)) = kv.split_once('=') {
            if k == "token" {
                return Some(v);
            }
        }
    }
    None
}

fn handle_client(mut stream: TcpStream, st: &PanelState) {
    let Some((method, path, query, host, origin, tok_body)) = read_http_request(&mut stream) else {
        return;
    };
    let port = st.port.load(Ordering::Acquire);
    if !valid_loopback_host(&host, port) || !valid_loopback_origin(&origin, port) {
        send_json(&mut stream, "403 Forbidden", json!({"ok": false, "error": "Forbidden host/origin"}));
        return;
    }
    let (hdr_token, body) = tok_body.split_once('\0').unwrap_or(("", ""));
    let supplied_tok = if !hdr_token.is_empty() {
        hdr_token
    } else {
        query_token(&query).unwrap_or("")
    };

    // Static assets (GET only, no token required for font loads)
    if method == "GET" {
        match path.as_str() {
            "/" => {
                st.last_ping_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
                st.close_requested_ms.store(0, Ordering::Relaxed);
                let html = UI_HTML.replace("__PL_TOKEN__", &st.token);
                send_resp(&mut stream, "200 OK", "text/html; charset=utf-8", html.as_bytes());
                return;
            }
            "/favicon.ico" => return send_resp(&mut stream, "200 OK", "image/x-icon", APP_ICO),
            "/icon.png" => return send_resp(&mut stream, "200 OK", "image/png", APP_ICON_PNG),
            "/manifest.webmanifest" => return send_resp(&mut stream, "200 OK", "application/manifest+json", WEB_MANIFEST),
            "/fonts/sarabun-400-thai.woff2" => return send_resp(&mut stream, "200 OK", "font/woff2", F_400_TH),
            "/fonts/sarabun-400-latin.woff2" => return send_resp(&mut stream, "200 OK", "font/woff2", F_400_LA),
            "/fonts/sarabun-600-thai.woff2" => return send_resp(&mut stream, "200 OK", "font/woff2", F_600_TH),
            "/fonts/sarabun-600-latin.woff2" => return send_resp(&mut stream, "200 OK", "font/woff2", F_600_LA),
            "/fonts/sarabun-700-thai.woff2" => return send_resp(&mut stream, "200 OK", "font/woff2", F_700_TH),
            "/fonts/sarabun-700-latin.woff2" => return send_resp(&mut stream, "200 OK", "font/woff2", F_700_LA),
            _ => {}
        }
    }

    // All API routes require the CSPRNG session token!
    if supplied_tok != st.token {
        send_json(&mut stream, "403 Forbidden", json!({"ok": false, "error": "Invalid session token"}));
        return;
    }

    st.last_ping_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
    if path != "/api/close" {
        st.close_requested_ms.store(0, Ordering::Relaxed);
    }

    match (method.as_str(), path.as_str()) {
        ("GET", "/api/state") => {
            let (audio, video) = telemetry::snapshot_sources();
            let returns = telemetry::snapshot_return_filters();
            let disc = telemetry::get_discovered_sender();
            let bridge = control_bridge::bridge_ui_snapshot();
            let scene_h = crate::inspect_obs_scene_health();
            let preflight: Vec<_> = crate::run_obs_preflight_summary_with_health(Some(scene_h.clone()))
                .into_iter()
                .map(|c| json!({"label": c.name, "status": c.severity, "detail": c.detail}))
                .collect();
            let vfx = crate::get_stream_voice_fx_config();
            let upd = updater::get_update_status();
            let prefs = st.prefs.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let manual_ip = telemetry::get_manual_sender_ip();
            let sender_ip = if !manual_ip.is_empty() {
                manual_ip.clone()
            } else if !prefs.manual_ip.is_empty() {
                prefs.manual_ip.clone()
            } else {
                disc.ip.clone()
            };
            let sender_age_ms = if disc.last_seen_ms > 0 {
                telemetry::uptime_ms().saturating_sub(disc.last_seen_ms)
            } else {
                u64::MAX
            };
            send_json(
                &mut stream,
                "200 OK",
                json!({
                    "ok": true,
                    "version": telemetry::PLUGIN_VERSION,
                    "sender_ip": sender_ip,
                    "manual_ip": manual_ip,
                    "sender_age_ms": if sender_age_ms == u64::MAX { serde_json::Value::Null } else { json!(sender_age_ms) },
                    "sender_hostname": disc.hostname,
                    "discovery_error": telemetry::get_discovery_error(),
                    "obs_exe_path": telemetry::host_exe_path().map(|p| p.display().to_string()).unwrap_or_default(),
                    "web_port": if disc.web_port > 0 { disc.web_port } else { pulselink_proto::DEFAULT_WEB_PORT },
                    "link_type": telemetry::detect_obs_link_type(),
                    "moonlight_conflict": scene_h.moonlight_found && scene_h.moonlight_audio_enabled,
                    "moonlight_video_risk": scene_h.moonlight_video_possible && video.iter().any(|v|
                        v.is_screen && v.connected && v.frames_total > 0 &&
                        telemetry::uptime_ms().saturating_sub(v.last_frame_ms) < 5000),
                    "audio": audio,
                    "video": video,
                    "video_history": telemetry::snapshot_video_history(),
                    "returns": returns,
                    "preflight": preflight,
                    "voicefx": {
                        "enabled": vfx.enabled,
                        "preset": vfx.voice_preset,
                        "rnnoise_enabled": vfx.rnnoise_enabled,
                        "hpf_enabled": vfx.hpf_enabled,
                        "comp_enabled": vfx.comp_enabled,
                    },
                    "bridge": bridge,
                    "update": {
                        "state": upd.state,
                        "latest_version": upd.latest_version,
                        "message": upd.message,
                    },
                    "history": {
                        "enabled": telemetry::diagnostic_history_enabled(),
                        "count": telemetry::diagnostic_history_count(),
                        "loss_warning_threshold_pct": telemetry::diagnostic_loss_warning_threshold(),
                    },
                    "prefs": prefs,
                }),
            );
        }
        ("POST", "/api/ping") => send_json(&mut stream, "200 OK", json!({"ok": true})),
        ("POST", "/api/close") => {
            st.close_requested_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
            send_json(&mut stream, "200 OK", json!({"ok": true}));
        }
        ("POST", "/api/prefs") => {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
                let mut p = st.prefs.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(l) = v["lang"].as_str() {
                    if l == "th" || l == "en" {
                        p.lang = l.to_string();
                    }
                }
                if let Some(b) = v["report_full_details"].as_bool() {
                    p.report_full_details = b;
                }
                if let Some(b) = v["include_music"].as_bool() {
                    p.include_music = b;
                }
                if let Some(b) = v["include_cam"].as_bool() {
                    p.include_cam = b;
                }
                if let Some(b) = v["vod_exclude_t2"].as_bool() {
                    p.vod_exclude_t2 = b;
                }
                save_prefs(&p);
            }
            send_json(&mut stream, "200 OK", json!({"ok": true}));
        }
        ("POST", "/api/manual_ip") => {
            let ip = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v["ip"].as_str().map(|s| s.trim().to_string()))
                .unwrap_or_default();
            if !ip.is_empty() && !ip.eq_ignore_ascii_case("auto") && ip.parse::<std::net::Ipv4Addr>().is_err() {
                send_json(&mut stream, "400 Bad Request", json!({"ok": false, "error": "Invalid IPv4 address"}));
                return;
            }
            let norm = if ip.eq_ignore_ascii_case("auto") { String::new() } else { ip };
            // Unified override: actually drives OBS audio/video sources without poisoning LAN discovery age!
            telemetry::set_manual_sender_ip(norm.clone());
            {
                let mut p = st.prefs.lock().unwrap_or_else(|e| e.into_inner());
                p.manual_ip = norm.clone();
                save_prefs(&p);
            }
            send_json(&mut stream, "200 OK", json!({"ok": true, "manual_ip": norm}));
        }
        ("POST", "/api/setup") => {
            let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
            let inc_m = v["include_music"].as_bool().unwrap_or(true);
            let vod_t2 = v["vod_exclude_t2"].as_bool().unwrap_or(true);
            let inc_c = v["include_cam"].as_bool().unwrap_or(false);
            {
                let mut p = st.prefs.lock().unwrap_or_else(|e| e.into_inner());
                p.include_music = inc_m;
                p.vod_exclude_t2 = vod_t2;
                p.include_cam = inc_c;
                save_prefs(&p);
            }
            match crate::run_one_click_auto_setup(inc_m, inc_c, vod_t2) {
                Ok(rep) => {
                    let summary = format!("Created {} · Skipped {}", rep.created.len(), rep.skipped.len());
                    send_json(&mut stream, "200 OK", json!({"ok": true, "summary": summary, "created": rep.created, "skipped": rep.skipped}));
                }
                Err(e) => send_json(&mut stream, "500 Internal Server Error", json!({"ok": false, "error": e})),
            }
        }
        ("POST", "/api/cleanup") => match crate::cleanup_duplicate_pulselune_sources() {
            Ok(n) => send_json(&mut stream, "200 OK", json!({"ok": true, "removed": n, "summary": format!("Removed {n} duplicate source(s)")})),
            Err(e) => send_json(&mut stream, "500 Internal Server Error", json!({"ok": false, "error": e})),
        },
        ("POST", "/api/test_tone") => {
            let id = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v["id"].as_u64());
            let count = telemetry::trigger_test_tone(id);
            send_json(&mut stream, "200 OK", json!({"ok": true, "count": count}));
        }
        ("POST", "/api/sync") => {
            let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
            let id = v["id"].as_u64();
            let ms = v["offset_ms"].as_i64().unwrap_or(0).clamp(-500, 500);
            let n = crate::apply_sync_offset_ms(id, ms);
            send_json(&mut stream, "200 OK", json!({"ok": true, "updated": n}));
        }
        ("POST", "/api/voicefx") => {
            let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
            let mut cfg = crate::get_stream_voice_fx_config();
            if let Some(b) = v["enabled"].as_bool() { cfg.enabled = b; }
            if let Some(p) = v["preset"].as_str() { cfg.voice_preset = p.to_string(); }
            if let Some(b) = v["rnnoise_enabled"].as_bool() { cfg.rnnoise_enabled = b; }
            if let Some(b) = v["hpf_enabled"].as_bool() { cfg.hpf_enabled = b; }
            if let Some(b) = v["comp_enabled"].as_bool() { cfg.comp_enabled = b; }
            crate::set_stream_voice_fx_config(cfg);
            send_json(&mut stream, "200 OK", json!({"ok": true}));
        }
        ("POST", "/api/bridge/pin") => match control_bridge::generate_pairing_pin() {
            Ok(pin) => send_json(&mut stream, "200 OK", json!({"ok": true, "pin": pin})),
            Err(e) if e.contains("not listening") || e.contains("bind failed") => {
                send_json(&mut stream, "503 Service Unavailable", json!({"ok": false, "error": e}))
            }
            Err(e) => send_json(&mut stream, "429 Too Many Requests", json!({"ok": false, "error": e})),
        },
        ("POST", "/api/bridge/revoke") => {
            control_bridge::revoke_pairing();
            send_json(&mut stream, "200 OK", json!({"ok": true}));
        }
        ("POST", "/api/diagnostics") => {
            let full = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v["full"].as_bool())
                .unwrap_or(false);
            let rep = telemetry::run_diagnostics();
            telemetry::record_diagnostic_history(&rep);
            let txt = format_diag_report(&rep, full);
            *st.last_diag.lock().unwrap_or_else(|e| e.into_inner()) = Some(rep.clone());
            send_json(&mut stream, "200 OK", json!({"ok": true, "report": rep, "report_text": txt}));
        }
        ("GET", "/api/timeline") => {
            send_json(&mut stream, "200 OK", json!({"ok": true, "json": telemetry::export_timeline_json()}));
        }
        ("POST", "/api/history/toggle") => {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
                if let Some(b) = v["enabled"].as_bool() {
                    let _ = telemetry::set_diagnostic_history_enabled(b);
                }
                if let Some(th) = v["loss_threshold_pct"].as_f64() {
                    let _ = telemetry::set_diagnostic_loss_warning_threshold(th as f32);
                }
            }
            send_json(&mut stream, "200 OK", json!({"ok": true}));
        }
        ("POST", "/api/history/clear") => {
            let _ = telemetry::clear_diagnostic_history();
            send_json(&mut stream, "200 OK", json!({"ok": true}));
        }
        ("POST", "/api/update/check") => {
            updater::check_for_updates_async();
            send_json(&mut stream, "200 OK", json!({"ok": true}));
        }
        ("POST", "/api/update/apply") => match updater::download_and_apply_update_async() {
            Ok(()) => send_json(&mut stream, "200 OK", json!({"ok": true})),
            Err(e) => send_json(&mut stream, "400 Bad Request", json!({"ok": false, "error": e})),
        },
        ("POST", "/api/replay_save") => match crate::trigger_save_replay() {
            Ok(msg) => send_json(&mut stream, "200 OK", json!({"ok": true, "message": msg})),
            Err(e) => send_json(&mut stream, "400 Bad Request", json!({"ok": false, "error": e})),
        },
        ("POST", "/api/panic_brb") => match crate::trigger_panic_brb() {
            Ok(o) => send_json(&mut stream, "200 OK", json!({"ok": true, "outcome": o})),
            Err(e) => send_json(&mut stream, "500 Internal Server Error", json!({"ok": false, "error": e})),
        },
        _ => send_json(&mut stream, "404 Not Found", json!({"ok": false, "error": "Not found"})),
    }
}

fn format_diag_report(rep: &telemetry::DiagnosticsReport, full: bool) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "PulseLune OBS Diagnostics v{}\nDiagnosis: {}\nSender: {} ({})\nTCP Studio :{}: {} (HTTP {}, RTT: {:?})\nBridge TCP :{}: {} {}\nDiscovery UDP :{}: {}\nNetwork Public Profile: {} | OBS UDP Rule: {} | Firewall Risk: {}\n",
        telemetry::PLUGIN_VERSION,
        rep.diagnosis_code,
        rep.sender_ip,
        rep.sender_hostname,
        rep.tcp_port,
        if rep.tcp_studio_ok { "OK" } else { "FAIL" },
        rep.tcp_http_status,
        rep.tcp_rtt_ms,
        rep.bridge_port,
        if rep.bridge_listening { "LISTENING" } else { "OFFLINE" },
        rep.bridge_error,
        rep.discovery_port,
        if rep.discovery_error.is_empty() { "OK" } else { &rep.discovery_error },
        rep.any_public_profile,
        rep.has_obs_udp_rule,
        rep.firewall_risk
    ));
    out.push_str(&format!("Recommendation (TH): {}\nRecommendation (EN): {}\n", rep.recommendation_th, rep.recommendation_en));
    for b in &rep.buses {
        out.push_str(&format!(
            "  - {} (UDP {}): bound={} reachable={} rtt={:?} loss={:?}\n",
            b.name, b.port, b.bound_ok, b.reachable, b.rtt_ms, b.loss_pct
        ));
    }
    if full {
        out.push_str(&format!(
            "\nDLL: {}\nAudio Sources: {} | Video Sources: {}\nHistory:\n{}",
            rep.dll_path,
            rep.audio_source_count,
            rep.cam_source_count,
            telemetry::diagnostic_history_text(true)
        ));
    }
    out
}

#[allow(dead_code)]
fn _keep_voice_fx(_: voice_fx::StreamVoiceFxConfig) {}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw_http(port: u16, req: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect panel");
        s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut buf = Vec::new();
        let _ = s.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    }

    #[test]
    fn loopback_host_and_origin_guards_reject_external() {
        assert!(valid_loopback_host("127.0.0.1:48287", 48287));
        assert!(valid_loopback_host("localhost:48287", 48287));
        assert!(!valid_loopback_host("evil.example:48287", 48287));
        assert!(!valid_loopback_host("127.0.0.1:9999", 48287));
        assert!(valid_loopback_origin("", 48287));
        assert!(valid_loopback_origin("http://127.0.0.1:48287", 48287));
        assert!(!valid_loopback_origin("https://evil.example", 48287));
    }

    #[test]
    fn on_demand_panel_enforces_token_and_closes_cleanly() {
        // Bind strictly on loopback ephemeral port inside test (zero browser popup).
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let st = Arc::new(PanelState {
            stop: AtomicBool::new(false),
            port: AtomicU16::new(port),
            last_ping_ms: AtomicU64::new(telemetry::uptime_ms().max(1)),
            close_requested_ms: AtomicU64::new(0),
            token: "deadbeef01234567".into(),
            prefs: Mutex::new(UiPrefs::default()),
            last_diag: Mutex::new(None),
            worker: Mutex::new(None),
        });
        let st_run = st.clone();
        let h = thread::spawn(move || server_loop(listener, st_run));
        *st.worker.lock().unwrap() = Some(h);

        let r_bad_host = raw_http(
            port,
            &format!("GET /api/state HTTP/1.1\r\nHost: evil.com:{port}\r\nX-PL-Token: deadbeef01234567\r\nConnection: close\r\n\r\n"),
        );
        assert!(r_bad_host.starts_with("HTTP/1.1 403"), "{r_bad_host}");

        let r_no_tok = raw_http(
            port,
            &format!("GET /api/state HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
        );
        assert!(r_no_tok.starts_with("HTTP/1.1 403"), "{r_no_tok}");

        let r_html = raw_http(
            port,
            &format!("GET / HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
        );
        assert!(r_html.starts_with("HTTP/1.1 200") && r_html.contains("deadbeef01234567"), "HTML token injection failed");

        let r_ok = raw_http(
            port,
            &format!("GET /api/state HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-PL-Token: deadbeef01234567\r\nConnection: close\r\n\r\n"),
        );
        assert!(r_ok.starts_with("HTTP/1.1 200") && r_ok.contains("\"video_history\""), "{r_ok}");

        let r_ico = raw_http(
            port,
            &format!("GET /favicon.ico HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
        );
        assert!(r_ico.starts_with("HTTP/1.1 200") && r_ico.contains("image/x-icon"), "favicon route failed");

        let r_mf = raw_http(
            port,
            &format!("GET /manifest.webmanifest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
        );
        assert!(r_mf.starts_with("HTTP/1.1 200") && r_mf.contains("PulseLune OBS"), "manifest route failed");

        st.stop.store(true, Ordering::Release);
        let _ = TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(80));
        let worker = st.worker.lock().unwrap().take();
        if let Some(w) = worker {
            w.join().unwrap();
        }
    }
}
