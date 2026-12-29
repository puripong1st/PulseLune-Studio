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
    html_served: AtomicBool,
    launching: AtomicBool,
    port: AtomicU16,
    last_ping_ms: AtomicU64,
    close_requested_ms: AtomicU64,
    token: String,
    prefs: Mutex<UiPrefs>,
    last_diag: Mutex<Option<telemetry::DiagnosticsReport>>,
    cached_health: Mutex<(Option<telemetry::SceneHealthSnapshot>, u64)>,
    health_refreshing: AtomicBool,
    worker: Mutex<Option<JoinHandle<()>>>,
    lifecycle: Mutex<Option<TcpStream>>,
    app: Mutex<Option<std::process::Child>>,
}

const SCENE_HEALTH_TTL_MS: u64 = 4_000;
const STATIC_CACHE: &str = "private, max-age=86400, immutable";
const PANEL_WINDOW_TITLE: &str = "PulseLune Studio \u{2014} OBS Control Center\0";

fn get_cached_scene_health(st: &Arc<PanelState>) -> telemetry::SceneHealthSnapshot {
    let now = telemetry::uptime_ms().max(1);
    let (snap_opt, ts) = st
        .cached_health
        .lock()
        .map(|g| g.clone())
        .unwrap_or((None, 0));
    let stale = ts == 0 || now.saturating_sub(ts) >= SCENE_HEALTH_TTL_MS;
    if stale
        && st
            .health_refreshing
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
    {
        let st_bg = st.clone();
        thread::spawn(move || {
            struct Guard(Arc<PanelState>);
            impl Drop for Guard {
                fn drop(&mut self) {
                    self.0.health_refreshing.store(false, Ordering::Release);
                }
            }
            let _g = Guard(st_bg.clone());
            let fresh = crate::inspect_obs_scene_health();
            let done_ms = telemetry::uptime_ms().max(1);
            if let Ok(mut slot) = st_bg.cached_health.lock() {
                *slot = (Some(fresh), done_ms);
            }
        });
    }
    snap_opt.unwrap_or_default()
}

fn invalidate_scene_health(st: &PanelState) {
    if let Ok(mut slot) = st.cached_health.lock() {
        slot.1 = 0;
    }
}

static PANEL: OnceLock<Mutex<Option<Arc<PanelState>>>> = OnceLock::new();

fn panel_slot() -> &'static Mutex<Option<Arc<PanelState>>> {
    PANEL.get_or_init(|| Mutex::new(None))
}

/// Starts the on-demand loopback UI server (if not running) and opens the Obsidian Control Center window.
pub fn open_panel() {
    updater::check_for_updates_if_stale();
    let (panel, url, reuse_existing) = {
        let mut slot = panel_slot().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref st) = *slot {
            if !st.stop.load(Ordering::Acquire) {
                st.last_ping_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
                st.close_requested_ms.store(0, Ordering::Relaxed);
                let url = format!("http://127.0.0.1:{}/", st.port.load(Ordering::Acquire));
                let served = st.html_served.load(Ordering::Acquire);
                (st.clone(), url, served)
            } else {
                *slot = None;
                match spawn_server() {
                    Ok((st, port)) => {
                        *slot = Some(st.clone());
                        (st, format!("http://127.0.0.1:{port}/"), false)
                    }
                    Err(e) => {
                        crate::log_warn(&format!("Tools panel server failed to start: {e}"));
                        return;
                    }
                }
            }
        } else {
            match spawn_server() {
                Ok((st, port)) => {
                    *slot = Some(st.clone());
                    (st, format!("http://127.0.0.1:{port}/"), false)
                }
                Err(e) => {
                    crate::log_warn(&format!("Tools panel server failed to start: {e}"));
                    return;
                }
            }
        }
    };
    crate::log_info(&format!("Tools panel server ready at {url}"));
    // Avoid double-click race launching duplicate browser windows.
    if panel
        .launching
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
        .is_err()
    {
        return;
    }
    if !reuse_existing {
        panel.html_served.store(false, Ordering::Release);
    }
    thread::spawn(move || {
        if let Some(child) = launch_app_window(&url, &panel, reuse_existing) {
            *panel.app.lock().unwrap_or_else(|e| e.into_inner()) = Some(child);
        }
        panel.launching.store(false, Ordering::Release);
    });
}

// A dedicated app-mode page holds one authenticated request. The cloned socket
// outlives its HTTP worker, so shutdown needs no background polling or wait loop.
fn dismiss_panel(st: &PanelState) {
    if let Some(mut stream) = st.lifecycle.lock().unwrap_or_else(|e| e.into_inner()).take() {
        let _ = stream.set_write_timeout(Some(Duration::from_millis(50)));
        send_resp(&mut stream, "200 OK", "text/plain", b"close", false);
    }
    // Chromium may refuse window.close(). Never close by title alone, never
    // terminate a browser process, and never target the default browser tab.
    let mut app = st.app.lock().unwrap_or_else(|e| e.into_inner());
    let Some(child) = app.as_mut() else { return };
    if !matches!(child.try_wait(), Ok(None)) { return; }
    let title: Vec<u16> = PANEL_WINDOW_TITLE.encode_utf16().collect();
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            FindWindowW, GetWindowThreadProcessId, PostMessageW, WM_CLOSE,
        };
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        let mut pid = 0u32;
        if hwnd != 0 && GetWindowThreadProcessId(hwnd, &mut pid) != 0 && pid == child.id() {
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
        }
    }
}

pub(crate) fn dismiss_for_update() {
    let panel = panel_slot().lock().unwrap_or_else(|e| e.into_inner()).clone();
    if let Some(st) = panel { dismiss_panel(&st); }
}

/// Stops the loopback UI server cleanly (called from `obs_module_unload()`).
pub fn close_panel() {
    let st_opt = panel_slot().lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(st) = st_opt {
        st.stop.store(true, Ordering::Release);
        dismiss_panel(&st);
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
        html_served: AtomicBool::new(false),
        launching: AtomicBool::new(false),
        port: AtomicU16::new(port),
        last_ping_ms: AtomicU64::new(telemetry::uptime_ms().max(1)),
        close_requested_ms: AtomicU64::new(0),
        token: random_hex_token(),
        prefs: Mutex::new(loaded_prefs),
        last_diag: Mutex::new(None),
        cached_health: Mutex::new((None, 0)),
        health_refreshing: AtomicBool::new(false),
        worker: Mutex::new(None),
        lifecycle: Mutex::new(None),
        app: Mutex::new(None),
    });
    // Pre-warm scene health snapshot off the caller thread so the first `/api/state` returns instantly.
    let _ = get_cached_scene_health(&st);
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
                let _ = stream.set_nodelay(true);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
                // Persistent keep-alive worker eliminates repeated TCP/thread spawns for fonts and 1s polls.
                thread::spawn(move || handle_client(stream, &st_c));
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(25));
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
        let title: Vec<u16> = PANEL_WINDOW_TITLE.encode_utf16().collect();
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
            for _ in 0..60 {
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
                thread::sleep(Duration::from_millis(50));
            }
        }
    });
}

fn focus_existing_panel_window() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };
    let title: Vec<u16> = PANEL_WINDOW_TITLE.encode_utf16().collect();
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        if hwnd != 0 && (IsWindowVisible(hwnd) != 0 || IsIconic(hwnd) != 0) {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
            return true;
        }
    }
    false
}

fn should_try_next_browser(html_served: bool, exited_code: Option<i32>, waited_ms: u64) -> bool {
    if html_served {
        return false;
    }
    match exited_code {
        Some(code) if code != 0 => true,
        // Elevated Edge may de-elevate and exit stub PID with 0 while real window loads.
        Some(_) => waited_ms >= 2_000,
        None => waited_ms >= 3_500,
    }
}

fn open_with_shell_execute(url: &str) -> bool {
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
    let op: Vec<u16> = "open\0".encode_utf16().collect();
    let wurl: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            wurl.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    rc > 32
}

fn launch_app_window(url: &str, st: &Arc<PanelState>, reuse_existing: bool) -> Option<std::process::Child> {
    // Only focus an existing window when THIS active server instance already served its HTML;
    // otherwise a stale/hidden window from a prior session with an old port/token blocks launch!
    if reuse_existing && focus_existing_panel_window() {
        crate::log_info("Focused existing PulseLune Settings window");
        return None;
    }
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
        if !Path::new(exe).is_file() {
            continue;
        }
        let arg_app = format!("--app={url}#obs-shell");
        match Command::new(exe)
            .args([
                arg_app.as_str(),
                "--window-size=1140,800",
                profile_arg.as_str(),
                "--no-first-run",
                "--no-default-browser-check",
                "--disable-extensions",
                "--disable-background-mode",
                "--disable-background-networking",
                "--disable-component-update",
                "--disable-sync",
            ])
            .spawn()
        {
            Ok(mut child) => {
                crate::log_info(&format!("Launched Tools UI via {exe} (pid={})", child.id()));
                apply_app_window_icon_once();
                let mut waited_ms = 0u64;
                loop {
                    if st.stop.load(Ordering::Acquire) {
                        return Some(child);
                    }
                    if st.html_served.load(Ordering::Acquire) {
                        return Some(child);
                    }
                    let exited_code = match child.try_wait() {
                        Ok(Some(status)) => Some(status.code().unwrap_or(-1)),
                        _ => None,
                    };
                    if should_try_next_browser(false, exited_code, waited_ms) {
                        crate::log_warn(&format!(
                            "Tools UI browser did not connect ({exe}, exit={exited_code:?}, waited={waited_ms}ms); trying fallback"
                        ));
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                    waited_ms += 100;
                }
            }
            Err(e) => {
                crate::log_warn(&format!("Failed to launch {exe}: {e}"));
            }
        }
    }
    if open_with_shell_execute(url) {
        crate::log_info("Opened Tools UI via ShellExecuteW default browser fallback");
        return None;
    }
    // Last-resort fallback (one-shot on explicit user click).
    match Command::new("cmd.exe")
        .args(["/c", "start", "", url])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
    {
        Ok(_) => crate::log_info("Opened Tools UI via cmd start fallback"),
        Err(e) => crate::log_warn(&format!("All Tools UI launch methods failed: {e}")),
    }
    None
}

fn send_resp_ext(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8], cache: &str, keep_alive: bool) {
    let conn = if keep_alive { "keep-alive" } else { "close" };
    let hdr = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: {cache}\r\nX-Content-Type-Options: nosniff\r\nConnection: {conn}\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(hdr.as_bytes());
    let _ = stream.write_all(body);
}

fn send_resp(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8], keep_alive: bool) {
    send_resp_ext(stream, status, ctype, body, "no-store", keep_alive);
}

fn send_static(stream: &mut TcpStream, ctype: &str, body: &[u8], keep_alive: bool) {
    send_resp_ext(stream, "200 OK", ctype, body, STATIC_CACHE, keep_alive);
}

fn send_json(stream: &mut TcpStream, status: &str, val: serde_json::Value, keep_alive: bool) {
    let body = val.to_string();
    send_resp(stream, status, "application/json; charset=utf-8", body.as_bytes(), keep_alive);
}

fn read_http_request(
    stream: &mut TcpStream,
    leftover: &mut Vec<u8>,
) -> Option<(String, String, String, String, String, String, bool)> {
    let mut buf = std::mem::take(leftover);
    let mut chunk = [0u8; 2048];
    let header_end;
    loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            header_end = pos + 4;
            break;
        }
        if buf.len() > 32 * 1024 {
            return None;
        }
        let n = stream.read(&mut chunk).ok()?;
        if n == 0 {
            return None;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let head = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = head.lines();
    let req_line = lines.next()?;
    let mut parts = req_line.split_whitespace();
    let method = parts.next()?.to_uppercase();
    let full_path = parts.next()?.to_string();
    let version = parts.next().unwrap_or("HTTP/1.1");
    let (path, query) = match full_path.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (full_path, String::new()),
    };

    let mut host = String::new();
    let mut origin = String::new();
    let mut token = String::new();
    let mut content_len = 0usize;
    let mut conn_hdr = String::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let kl = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match kl.as_str() {
                "host" => host = val.to_string(),
                "origin" => origin = val.to_string(),
                "x-pl-token" => token = val.to_string(),
                "content-length" => content_len = val.parse().unwrap_or(0).min(128 * 1024),
                "connection" => conn_hdr = val.to_ascii_lowercase(),
                _ => {}
            }
        }
    }
    let keep_alive = if version == "HTTP/1.0" {
        conn_hdr.contains("keep-alive")
    } else {
        !conn_hdr.contains("close")
    };

    let mut body = buf.split_off(header_end);
    while body.len() < content_len {
        let to_read = (content_len - body.len()).min(chunk.len());
        let n = stream.read(&mut chunk[..to_read]).ok()?;
        if n == 0 {
            break;
        }
        body.extend_from_slice(&chunk[..n]);
    }
    if body.len() > content_len {
        *leftover = body.split_off(content_len);
    }
    let body_str = String::from_utf8_lossy(&body[..body.len().min(content_len)]).into_owned();
    Some((method, path, query, host, origin, format!("{token}\0{body_str}"), keep_alive))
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

fn handle_client(mut stream: TcpStream, st: &Arc<PanelState>) {
    let mut leftover = Vec::new();
    for _ in 0..128 {
        if st.stop.load(Ordering::Acquire) {
            return;
        }
        let Some((method, path, query, host, origin, tok_body, keep_alive)) =
            read_http_request(&mut stream, &mut leftover)
        else {
            return;
        };
        let keep = keep_alive && !st.stop.load(Ordering::Acquire);
        if !handle_single_request(&mut stream, st, &method, &path, &query, &host, &origin, &tok_body, keep)
            || !keep
        {
            return;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_single_request(
    stream: &mut TcpStream,
    st: &Arc<PanelState>,
    method: &str,
    path: &str,
    query: &str,
    host: &str,
    origin: &str,
    tok_body: &str,
    keep_alive: bool,
) -> bool {
    let port = st.port.load(Ordering::Acquire);
    if !valid_loopback_host(host, port) || !valid_loopback_origin(origin, port) {
        send_json(stream, "403 Forbidden", json!({"ok": false, "error": "Forbidden host/origin"}), false);
        return false;
    }
    let (hdr_token, body) = tok_body.split_once('\0').unwrap_or(("", ""));
    let supplied_tok = if !hdr_token.is_empty() {
        hdr_token
    } else {
        query_token(query).unwrap_or("")
    };

    // Static assets (GET only, no token required for font loads)
    if method == "GET" {
        match path {
            "/" => {
                st.last_ping_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
                st.close_requested_ms.store(0, Ordering::Relaxed);
                if !st.html_served.swap(true, Ordering::AcqRel) {
                    crate::log_info("Tools UI page loaded");
                }
                let html = UI_HTML.replace("__PL_TOKEN__", &st.token);
                send_resp(stream, "200 OK", "text/html; charset=utf-8", html.as_bytes(), keep_alive);
                return keep_alive;
            }
            "/favicon.ico" => { send_static(stream, "image/x-icon", APP_ICO, keep_alive); return keep_alive; }
            "/icon.png" => { send_static(stream, "image/png", APP_ICON_PNG, keep_alive); return keep_alive; }
            "/manifest.webmanifest" => { send_static(stream, "application/manifest+json", WEB_MANIFEST, keep_alive); return keep_alive; }
            "/fonts/sarabun-400-thai.woff2" => { send_static(stream, "font/woff2", F_400_TH, keep_alive); return keep_alive; }
            "/fonts/sarabun-400-latin.woff2" => { send_static(stream, "font/woff2", F_400_LA, keep_alive); return keep_alive; }
            "/fonts/sarabun-600-thai.woff2" => { send_static(stream, "font/woff2", F_600_TH, keep_alive); return keep_alive; }
            "/fonts/sarabun-600-latin.woff2" => { send_static(stream, "font/woff2", F_600_LA, keep_alive); return keep_alive; }
            "/fonts/sarabun-700-thai.woff2" => { send_static(stream, "font/woff2", F_700_TH, keep_alive); return keep_alive; }
            "/fonts/sarabun-700-latin.woff2" => { send_static(stream, "font/woff2", F_700_LA, keep_alive); return keep_alive; }
            _ => {}
        }
    }

    // All API routes require the CSPRNG session token!
    if supplied_tok != st.token {
        send_json(stream, "403 Forbidden", json!({"ok": false, "error": "Invalid session token"}), false);
        return false;
    }

    st.last_ping_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
    if path != "/api/close" {
        st.close_requested_ms.store(0, Ordering::Relaxed);
    }

    match (method, path) {
        ("GET", "/api/panel/lifecycle") => {
            let mut socket = st.lifecycle.lock().unwrap_or_else(|e| e.into_inner());
            if st.stop.load(Ordering::Acquire) {
                send_resp(stream, "200 OK", "text/plain", b"close", false);
            } else if let Ok(handle) = stream.try_clone() {
                *socket = Some(handle);
            }
            return false;
        }
        ("GET", "/api/state") => {
            let (audio, video) = telemetry::snapshot_sources();
            let returns = telemetry::snapshot_return_filters();
            let disc = telemetry::get_discovered_sender();
            let bridge = control_bridge::bridge_ui_snapshot();
            // Zero-stall cached snapshot (refreshed asynchronously off the HTTP thread).
            let scene_h = get_cached_scene_health(st);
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
                stream,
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
                    "link_type": telemetry::cached_obs_link_type(),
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
                keep_alive,
            );
        }
        ("POST", "/api/ping") => send_json(stream, "200 OK", json!({"ok": true}), keep_alive),
        ("POST", "/api/close") => {
            st.close_requested_ms.store(telemetry::uptime_ms().max(1), Ordering::Relaxed);
            send_json(stream, "200 OK", json!({"ok": true}), false);
            return false;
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
            send_json(stream, "200 OK", json!({"ok": true}), keep_alive);
        }
        ("POST", "/api/manual_ip") => {
            let ip = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v["ip"].as_str().map(|s| s.trim().to_string()))
                .unwrap_or_default();
            if !ip.is_empty() && !ip.eq_ignore_ascii_case("auto") && ip.parse::<std::net::Ipv4Addr>().is_err() {
                send_json(stream, "400 Bad Request", json!({"ok": false, "error": "Invalid IPv4 address"}), keep_alive);
                return keep_alive;
            }
            let norm = if ip.eq_ignore_ascii_case("auto") { String::new() } else { ip };
            // Unified override: actually drives OBS audio/video sources without poisoning LAN discovery age!
            telemetry::set_manual_sender_ip(norm.clone());
            {
                let mut p = st.prefs.lock().unwrap_or_else(|e| e.into_inner());
                p.manual_ip = norm.clone();
                save_prefs(&p);
            }
            send_json(stream, "200 OK", json!({"ok": true, "manual_ip": norm}), keep_alive);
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
                    invalidate_scene_health(st);
                    let summary = format!("Created {} · Skipped {}", rep.created.len(), rep.skipped.len());
                    send_json(stream, "200 OK", json!({"ok": true, "summary": summary, "created": rep.created, "skipped": rep.skipped}), keep_alive);
                }
                Err(e) => send_json(stream, "500 Internal Server Error", json!({"ok": false, "error": e}), keep_alive),
            }
        }
        ("POST", "/api/cleanup") => match crate::cleanup_duplicate_pulselune_sources() {
            Ok(n) => {
                invalidate_scene_health(st);
                send_json(stream, "200 OK", json!({"ok": true, "removed": n, "summary": format!("Removed {n} duplicate source(s)")}), keep_alive);
            }
            Err(e) => send_json(stream, "500 Internal Server Error", json!({"ok": false, "error": e}), keep_alive),
        },
        ("POST", "/api/test_tone") => {
            let id = serde_json::from_str::<serde_json::Value>(body)
                .ok()
                .and_then(|v| v["id"].as_u64());
            let count = telemetry::trigger_test_tone(id);
            send_json(stream, "200 OK", json!({"ok": true, "count": count}), keep_alive);
        }
        ("POST", "/api/sync") => {
            let v: serde_json::Value = serde_json::from_str(body).unwrap_or_default();
            let id = v["id"].as_u64();
            let ms = v["offset_ms"].as_i64().unwrap_or(0).clamp(-500, 500);
            let n = crate::apply_sync_offset_ms(id, ms);
            send_json(stream, "200 OK", json!({"ok": true, "updated": n}), keep_alive);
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
            send_json(stream, "200 OK", json!({"ok": true}), keep_alive);
        }
        ("POST", "/api/bridge/pin") => match control_bridge::generate_pairing_pin() {
            Ok(pin) => send_json(stream, "200 OK", json!({"ok": true, "pin": pin}), keep_alive),
            Err(e) if e.contains("not listening") || e.contains("bind failed") => {
                send_json(stream, "503 Service Unavailable", json!({"ok": false, "error": e}), keep_alive)
            }
            Err(e) => send_json(stream, "429 Too Many Requests", json!({"ok": false, "error": e}), keep_alive),
        },
        ("POST", "/api/bridge/revoke") => {
            control_bridge::revoke_pairing();
            send_json(stream, "200 OK", json!({"ok": true}), keep_alive);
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
            send_json(stream, "200 OK", json!({"ok": true, "report": rep, "report_text": txt}), keep_alive);
        }
        ("GET", "/api/timeline") => {
            send_json(stream, "200 OK", json!({"ok": true, "json": telemetry::export_timeline_json()}), keep_alive);
        }
        ("GET", "/api/logs/export") => {
            let bundle = crate::control_bridge::export_obs_receiver_logs_json();
            let bytes = serde_json::to_vec_pretty(&bundle).unwrap_or_default();
            let hdr = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Disposition: attachment; filename=PulseLune-OBS-Receiver.json\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n";
            let full = format!("{hdr}Content-Length: {}\r\n\r\n", bytes.len());
            let _ = stream.write_all(full.as_bytes());
            let _ = stream.write_all(&bytes);
            return false;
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
            send_json(stream, "200 OK", json!({"ok": true}), keep_alive);
        }
        ("POST", "/api/history/clear") => {
            let _ = telemetry::clear_diagnostic_history();
            send_json(stream, "200 OK", json!({"ok": true}), keep_alive);
        }
        ("POST", "/api/update/check") => {
            updater::check_for_updates_async();
            send_json(stream, "200 OK", json!({"ok": true}), keep_alive);
        }
        ("POST", "/api/update/apply") => match updater::download_and_apply_update_async() {
            Ok(()) => send_json(stream, "200 OK", json!({"ok": true}), keep_alive),
            Err(e) => send_json(stream, "400 Bad Request", json!({"ok": false, "error": e}), keep_alive),
        },
        ("POST", "/api/replay_save") => match crate::trigger_save_replay() {
            Ok(msg) => send_json(stream, "200 OK", json!({"ok": true, "message": msg}), keep_alive),
            Err(e) => send_json(stream, "400 Bad Request", json!({"ok": false, "error": e}), keep_alive),
        },
        ("POST", "/api/panic_brb") => match crate::trigger_panic_brb() {
            Ok(o) => {
                invalidate_scene_health(st);
                send_json(stream, "200 OK", json!({"ok": true, "outcome": o}), keep_alive);
            }
            Err(e) => send_json(stream, "500 Internal Server Error", json!({"ok": false, "error": e}), keep_alive),
        },
        _ => send_json(stream, "404 Not Found", json!({"ok": false, "error": "Not found"}), keep_alive),
    }
    keep_alive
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
    fn browser_fallback_handles_elevated_stub_exit_and_served_state() {
        assert!(!should_try_next_browser(true, Some(1), 5000));
        assert!(should_try_next_browser(false, Some(1), 0));
        assert!(!should_try_next_browser(false, Some(0), 500));
        assert!(should_try_next_browser(false, Some(0), 2000));
        assert!(!should_try_next_browser(false, None, 1500));
        assert!(should_try_next_browser(false, None, 3500));
    }

    #[test]
    fn on_demand_panel_enforces_token_and_closes_cleanly() {
        // Bind strictly on loopback ephemeral port inside test (zero browser popup).
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        listener.set_nonblocking(true).unwrap();
        let st = Arc::new(PanelState {
            stop: AtomicBool::new(false),
            html_served: AtomicBool::new(false),
            launching: AtomicBool::new(false),
            port: AtomicU16::new(port),
            last_ping_ms: AtomicU64::new(telemetry::uptime_ms().max(1)),
            close_requested_ms: AtomicU64::new(0),
            token: "deadbeef01234567".into(),
            prefs: Mutex::new(UiPrefs::default()),
            last_diag: Mutex::new(None),
            cached_health: Mutex::new((None, 0)),
            health_refreshing: AtomicBool::new(false),
            worker: Mutex::new(None),
            lifecycle: Mutex::new(None),
            app: Mutex::new(None),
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
        assert!(st.html_served.load(Ordering::Acquire), "html_served flag must be set on GET /");

        let denied = raw_http(port, &format!(
            "GET /api/panel/lifecycle HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        ));
        assert!(denied.starts_with("HTTP/1.1 403"));
        assert!(st.lifecycle.lock().unwrap().is_none());
        let mut shell = TcpStream::connect(("127.0.0.1",port)).unwrap();
        shell.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        write!(shell,"GET /api/panel/lifecycle HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-PL-Token: deadbeef01234567\r\nConnection: close\r\n\r\n").unwrap();
        for _ in 0..200 {
            if st.lifecycle.lock().unwrap().is_some() { break; }
            thread::sleep(Duration::from_millis(5));
        }
        assert!(st.lifecycle.lock().unwrap().is_some());
        dismiss_panel(&st);
        let mut reply = String::new();
        shell.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 200") && reply.ends_with("\r\n\r\nclose"));
        assert!(st.lifecycle.lock().unwrap().is_none());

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
        assert!(r_mf.starts_with("HTTP/1.1 200") && r_mf.contains("PulseLune OBS") && r_mf.contains("max-age=86400"), "manifest route failed");

        // Verify HTTP/1.1 keep-alive serves multiple requests over a single TCP socket.
        {
            let mut ka = TcpStream::connect(("127.0.0.1", port)).unwrap();
            ka.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let req1 = format!("GET /api/state HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-PL-Token: deadbeef01234567\r\n\r\n");
            let req2 = format!("POST /api/ping HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-PL-Token: deadbeef01234567\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}");
            ka.write_all(req1.as_bytes()).unwrap();
            ka.write_all(req2.as_bytes()).unwrap();
            let mut both = String::new();
            ka.read_to_string(&mut both).unwrap();
            assert_eq!(both.matches("HTTP/1.1 200 OK").count(), 2, "expected 2 keep-alive responses: {both}");
            assert!(both.contains("Connection: keep-alive"));
        }

        st.stop.store(true, Ordering::Release);
        let _ = TcpStream::connect_timeout(&std::net::SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(80));
        let worker = st.worker.lock().unwrap().take();
        if let Some(w) = worker {
            w.join().unwrap();
        }
    }
}
