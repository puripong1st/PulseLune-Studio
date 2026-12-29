#![windows_subsystem = "windows"]

mod audio;
#[cfg(test)]
mod audio_simulation;
mod camera;
mod companion;
mod config;
mod cursor;
mod deck;
mod encoder;
mod h264_mf;
mod icons;
mod launcher;
mod mixer;
mod net_bench;
mod nvenc;
mod obs_bridge;
mod privacy_shield;
mod screen;
mod video_log;
mod server;
mod updater;

use config::{SharedState, StudioConfig, APP_VERSION};
use pulselink_dsp::CueKind;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, PostQuitMessage, RegisterClassW,
    SetForegroundWindow, TrackPopupMenu, TranslateMessage, MF_CHECKED, MF_SEPARATOR, MF_STRING,
    MSG, SW_SHOW, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP,
    WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_ENDSESSION, WM_LBUTTONDBLCLK, WM_LBUTTONUP,
    WM_QUERYENDSESSION, WM_RBUTTONUP, WNDCLASSW,
};

const WM_TRAY: u32 = WM_APP + 1;
const ID_STOP_SCREEN: usize = 1009;
const ID_PANIC: usize = 1010;
const ID_UNMUTE_MIC: usize = 1011;
const ID_OPEN_UI: usize = 1001;
const ID_TOGGLE_STREAM: usize = 1002;
const ID_MUTE_GAME: usize = 1003;
const ID_MUTE_CHAT: usize = 1004;
const ID_MUTE_MIC: usize = 1005;
const ID_MUTE_CAM: usize = 1006;
const ID_MUTE_MUSIC: usize = 1007;
const ID_MUTE_RETURN: usize = 1008;
const ID_PROF_BASE: usize = 1100;
const ID_PROF_MAX: usize = 1199;
const ID_QUIT: usize = 1299;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static STATE: OnceLock<Arc<SharedState>> = OnceLock::new();

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn studio_identity_matches(response: &[u8]) -> bool {
    let Some(split) = response.windows(4).position(|w| w == b"\r\n\r\n") else { return false; };
    if !response.starts_with(b"HTTP/1.1 200 OK\r\n") { return false; }
    serde_json::from_slice::<serde_json::Value>(&response[split + 4..])
        .is_ok_and(|v| v["product"] == "pulselune-studio" && v["api"] == 1)
}

/// Probe only the local UI, once per open. Never open a different product using the port.
fn is_studio_server(port: u16) -> bool {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(300)) else { return false; };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(300)));
    let request = format!("GET /api/identity HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    if stream.write_all(request.as_bytes()).is_err() { return false; }
    let deadline = Instant::now() + Duration::from_millis(500);
    let mut response = Vec::with_capacity(512);
    let mut chunk = [0u8; 512];
    while response.len() < 4096 {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else { return false; };
        if stream.set_read_timeout(Some(remaining)).is_err() { return false; }
        match stream.read(&mut chunk) {
            Ok(0) => return studio_identity_matches(&response),
            Ok(n) => response.extend_from_slice(&chunk[..n]),
            Err(_) => return false,
        }
    }
    false
}

fn report_ui_error(message: &str) {
    eprintln!("[PulseLune] {message}");
    unsafe {
        use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
        let text = to_wide(message);
        let _ = MessageBoxW(HWND(std::ptr::null_mut()), PCWSTR(text.as_ptr()), w!("PulseLune Studio"), MB_OK | MB_ICONERROR);
    }
}

#[cfg(test)]
mod ui_identity_tests {
    use super::*;

    #[test]
    fn refuses_another_product_and_error_pages() {
        let make_response = |body: &str| format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len());
        assert!(studio_identity_matches(make_response(r#"{"product":"pulselune-studio","api":1}"#).as_bytes()));
        for body in [r#"{"product":"pulselink","api":1}"#, r#"{"version":"4.0.1"}"#, "<html>PulseLune</html>", r#"{"product":"pulselune-studio","api":2}"#] {
            assert!(!studio_identity_matches(make_response(body).as_bytes()));
        }
        assert!(!studio_identity_matches(b"HTTP/1.1 403 Forbidden\r\n\r\n{\"product\":\"pulselune-studio\",\"api\":1}"));
        assert!(!studio_identity_matches(b"HTTP/1.1 200 OK\r\nContent-Length: 999\r\n\r\n{"));
    }
}

/// Open the PulseLune interface in a separate browser app window.
fn launch_studio_window(port: u16) {
    if !is_studio_server(port) {
        report_ui_error(&format!("เปิด PulseLune ไม่ได้: พอร์ต {port} ไม่ตอบว่าเป็น PulseLune Studio\nปิด PulseLune รุ่นเก่าแล้วเปิดใหม่ ตรวจว่าติดตั้งอัปเดตทั้งสองเครื่องแล้ว\nCannot verify the PulseLune UI on port {port}. Restart PulseLune and check the installed version."));
        return;
    }
    let url = format!("http://127.0.0.1:{port}");
    let profile_dir = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir())
        .join("PulseLune Studio")
        .join("studio-ui");
    let _ = std::fs::create_dir_all(&profile_dir);

    let candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files\BraveSoftware\Brave-Browser\Application\brave.exe",
    ];

    for exe in candidates {
        if std::path::Path::new(exe).exists() {
            let launched = Command::new(exe)
                .arg(format!("--app={url}/#studio-shell"))
                .arg("--window-size=1180,800")
                .arg(format!("--user-data-dir={}", profile_dir.display()))
                .arg("--no-first-run")
                .arg("--disable-extensions")
                .arg("--disable-background-mode")
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
            if launched.is_ok() {
                return;
            }
        }
    }

    // Fallback: system default browser
    let wurl = to_wide(&url);
    unsafe {
        ShellExecuteW(
            HWND(std::ptr::null_mut()),
            w!("open"),
            PCWSTR(wurl.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        );
    }
}

static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);

fn perform_graceful_stop() {
    if SHUTTING_DOWN.swap(true, Ordering::AcqRel) {
        return;
    }
    server::close_studio_windows();
    if let Some(st) = STATE.get() {
        st.streaming.store(false, Ordering::Release);
        st.mic_test_enabled.store(false, Ordering::Release);
        st.mic_meter_enabled.store(false, Ordering::Release);
        crate::screen::set_active(false);
        crate::camera::notify_camera_config_changed();
        crate::companion::stop_discovery();
    }
    // Give active audio/screen/camera loops a short window to stop WASAPI & send final DTX/BYE.
    std::thread::sleep(std::time::Duration::from_millis(220));
}

pub fn request_app_quit() {
    if let Some(st) = STATE.get() {
        st.streaming.store(false, Ordering::Release);
        st.mic_test_enabled.store(false, Ordering::Release);
        st.mic_meter_enabled.store(false, Ordering::Release);
        crate::screen::set_active(false);
    }
    let hwnd_raw = TRAY_HWND.load(Ordering::Acquire);
    if hwnd_raw != 0 {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                HWND(hwnd_raw as *mut std::ffi::c_void),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            );
        }
    } else {
        perform_graceful_stop();
        std::process::exit(0);
    }
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let Some(st) = STATE.get() else { return };
    let (lang, game_m, chat_m, music_m, mic_m, ret_m, cam_m, active_prof, profiles) = {
        let c = st.config.lock().unwrap();
        (
            c.lang.clone(),
            c.game_muted,
            c.chat_muted,
            c.music_muted,
            c.mic_muted,
            c.return_muted,
            c.camera.privacy_muted,
            c.active_profile.clone(),
            c.profiles
                .iter()
                .map(|p| (p.id.clone(), p.name_th.clone(), p.name_en.clone()))
                .collect::<Vec<_>>(),
        )
    };
    let streaming = st.streaming.load(Ordering::Relaxed);
    let th = lang == "th";

    let Ok(menu) = CreatePopupMenu() else { return };
    let add = |id: usize, txt: &str, checked: bool| {
        let wt = to_wide(txt);
        let flags = if checked {
            MF_STRING | MF_CHECKED
        } else {
            MF_STRING
        };
        let _ = AppendMenuW(menu, flags, id, PCWSTR(wt.as_ptr()));
    };

    add(
        ID_OPEN_UI,
        if th {
            "เปิดหน้าต่าง PulseLune Studio"
        } else {
            "Open PulseLune Studio"
        },
        false,
    );
    if screen::is_active() {
        add(ID_STOP_SCREEN, if th { "หยุดแชร์หน้าจอทันที" } else { "Stop sharing screen" }, false);
    }
    add(ID_PANIC, if th { "ฉุกเฉิน: หยุดภาพและเสียง PulseLune" } else { "Panic: stop PulseLune sources" }, st.config.lock().unwrap().panic_active);
    add(
        ID_TOGGLE_STREAM,
        if streaming {
            if th {
                "หยุดส่งเสียงเข้า OBS"
            } else {
                "Stop Audio Stream"
            }
        } else if th {
            "เริ่มส่งเสียงเข้า OBS"
        } else {
            "Start Audio Stream"
        },
        streaming,
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    add(
        ID_MUTE_MIC,
        if th {
            "ปิดไมค์ (Mute Mic)"
        } else {
            "Mute Mic"
        },
        mic_m,
    );
    if mic_m {
        add(ID_UNMUTE_MIC, if th { "เปิดไมค์" } else { "Unmute mic" }, false);
    }
    add(
        ID_MUTE_CAM,
        if th {
            "ปิดกล้องด่วน (Privacy Mute)"
        } else {
            "Camera Privacy Mute"
        },
        cam_m,
    );
    add(
        ID_MUTE_GAME,
        if th {
            "ปิดเสียง Game Bus"
        } else {
            "Mute Game Bus"
        },
        game_m,
    );
    add(
        ID_MUTE_CHAT,
        if th {
            "ปิดเสียง Chat Bus"
        } else {
            "Mute Chat Bus"
        },
        chat_m,
    );
    add(
        ID_MUTE_MUSIC,
        if th {
            "ปิดเสียง Music / VOD Bus"
        } else {
            "Mute Music / VOD Bus"
        },
        music_m,
    );
    add(
        ID_MUTE_RETURN,
        if th {
            "ปิดเสียงแจ้งเตือนจาก OBS (Return)"
        } else {
            "Mute OBS Alerts Return"
        },
        ret_m,
    );
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    for (idx, (id, name_th, name_en)) in profiles.iter().take(32).enumerate() {
        let label = if th {
            format!("โปรไฟล์: {name_th}")
        } else {
            format!("Profile: {name_en}")
        };
        add(ID_PROF_BASE + idx, &label, active_prof == *id);
    }
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    add(
        ID_QUIT,
        if th {
            "ออกจาก PulseLune Studio"
        } else {
            "Quit PulseLune Studio"
        },
        false,
    );

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(
        menu,
        TPM_LEFTALIGN | TPM_BOTTOMALIGN,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    );
    let _ = DestroyMenu(menu);
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TRAY => {
            let ev = (lparam.0 & 0xFFFF) as u32;
            if ev == WM_LBUTTONUP || ev == WM_LBUTTONDBLCLK {
                if let Some(st) = STATE.get() {
                    let port = st.config.lock().unwrap().web_port;
                    launch_studio_window(port);
                }
            } else if ev == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            if let Some(st) = STATE.get() {
                match id {
                    ID_OPEN_UI => {
                        let port = st.config.lock().unwrap().web_port;
                        launch_studio_window(port);
                    }
                    ID_STOP_SCREEN => screen::set_active(false),
                    ID_PANIC => { if let Err(error) = st.set_panic(true) { eprintln!("[PulseLune] Panic active, but could not save: {error}"); } }
                    ID_TOGGLE_STREAM => {
                        let next = !st.streaming.load(Ordering::Relaxed);
                        if let Err(error) = st.set_audio_streaming(next) { eprintln!("[PulseLune] {error}"); }
                    }
                    ID_MUTE_GAME => {
                        let mut c = st.config.lock().unwrap_or_else(|e| e.into_inner());
                        if c.panic_active && c.game_muted {
                            return LRESULT(0);
                        }
                        c.game_muted = !c.game_muted;
                        if let Err(error) = c.save() {
                            eprintln!("[PulseLune] Failed to save settings: {error}");
                        }
                        st.bump_config_version();
                    }
                    ID_MUTE_CHAT => {
                        let mut c = st.config.lock().unwrap_or_else(|e| e.into_inner());
                        if c.panic_active && c.chat_muted {
                            return LRESULT(0);
                        }
                        c.chat_muted = !c.chat_muted;
                        if let Err(error) = c.save() {
                            eprintln!("[PulseLune] Failed to save settings: {error}");
                        }
                        st.bump_config_version();
                    }
                    ID_MUTE_MUSIC => {
                        let mut c = st.config.lock().unwrap_or_else(|e| e.into_inner());
                        if c.panic_active && c.music_muted {
                            return LRESULT(0);
                        }
                        c.music_muted = !c.music_muted;
                        if let Err(error) = c.save() {
                            eprintln!("[PulseLune] Failed to save settings: {error}");
                        }
                        st.bump_config_version();
                    }
                    ID_MUTE_RETURN => {
                        let mut c = st.config.lock().unwrap_or_else(|e| e.into_inner());
                        c.return_muted = !c.return_muted;
                        if let Err(error) = c.save() {
                            eprintln!("[PulseLune] Failed to save settings: {error}");
                        }
                        st.bump_config_version();
                    }
                    ID_MUTE_MIC | ID_UNMUTE_MIC => {
                        let target = id == ID_MUTE_MIC;
                        if let Err(error) = st.set_mic_muted(target) {
                            eprintln!("[PulseLune] Failed to set mic mute: {error}");
                        } else {
                            st.trigger_cue(if target { CueKind::MicMuted } else { CueKind::MicUnmuted });
                        }
                    }
                    ID_MUTE_CAM => {
                        let muted = {
                            let mut c = st.config.lock().unwrap_or_else(|e| e.into_inner());
                            if c.panic_active && c.camera.privacy_muted {
                                return LRESULT(0);
                            }
                            c.camera.privacy_muted = !c.camera.privacy_muted;
                            if let Err(error) = c.save() {
                                eprintln!("[PulseLune] Failed to save settings: {error}");
                            }
                            st.bump_config_version();
                            c.camera.privacy_muted
                        };
                        st.camera_dirty.store(true, Ordering::Relaxed);
                        camera::notify_camera_config_changed();
                        st.trigger_cue(if muted {
                            CueKind::CamMuted
                        } else {
                            CueKind::CamUnmuted
                        });
                    }
                    id if (ID_PROF_BASE..=ID_PROF_MAX).contains(&id) => {
                        let idx = id - ID_PROF_BASE;
                        let mut c = st.config.lock().unwrap_or_else(|e| e.into_inner());
                        if let Some(pid) = c.profiles.get(idx).map(|p| p.id.clone()) {
                            let before = c.mix_snapshot();
                            match c.apply_profile(&pid) {
                                Ok(true) => { *st.previous_mix.lock().unwrap_or_else(|e| e.into_inner()) = Some(before); }
                                Err(error) => eprintln!("[PulseLune] Failed to apply profile: {error}"),
                                _ => {}
                            }
                            st.sync_hot_atomics_from_cfg(&c);
                            st.config_dirty.store(true, Ordering::Relaxed);
                        }
                    }
                    ID_QUIT => {
                        request_app_quit();
                    }
                    _ => {}
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            perform_graceful_stop();
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_QUERYENDSESSION => LRESULT(1),
        WM_ENDSESSION => {
            if wparam.0 != 0 {
                perform_graceful_stop();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            perform_graceful_stop();
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn enable_per_monitor_dpi_v2() {
    #[link(name = "user32")]
    extern "system" {
        fn SetProcessDpiAwarenessContext(value: isize) -> i32;
    }
    // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = (DPI_AWARENESS_CONTEXT)-4
    unsafe {
        let _ = SetProcessDpiAwarenessContext(-4);
    }
}

fn main() {
    enable_per_monitor_dpi_v2();
    let args: Vec<String> = std::env::args().collect();
    let silent_tray = args.iter().any(|a| a == "--minimized" || a == "--tray");

    // Acquire single-instance mutex BEFORE StudioConfig::load() so concurrent upgrades
    // never race schema migrations or config writes!
    let _instance_mutex = unsafe {
        use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows::Win32::System::Threading::CreateMutexW;
        let h = CreateMutexW(None, false, w!("Local\\PulseLuneStudioSingleInstance")).ok();
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // An already running version owns migrations; only read its saved port here.
            let port = std::fs::read(StudioConfig::config_path()).ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                .and_then(|v| v["web_port"].as_u64())
                .filter(|&port| (1024..=65535).contains(&port))
                .map(|port| port as u16)
                .unwrap_or(pulselink_proto::DEFAULT_WEB_PORT);
            if !silent_tray {
                launch_studio_window(port);
            }
            return;
        }
        h
    };

    let cfg = StudioConfig::load();
    let auto_start = cfg.auto_start && !cfg.panic_active;
    let web_port = cfg.web_port;

    let state = SharedState::new(cfg);
    if auto_start {
        if let Err(error) = state.set_audio_streaming(true) {
            *state.last_error.lock().unwrap() = error;
        }
    }
    let _ = STATE.set(state.clone());

    if let Err(error) = server::start_server(state.clone()) {
        let message = format!("เปิด PulseLune ไม่ได้: พอร์ต {web_port} ไม่พร้อมใช้งาน ({error})\nPulseLune could not bind TCP {web_port}. Close the conflicting service or change its port.");
        if !silent_tray { report_ui_error(&message); } else { eprintln!("[PulseLune] {message}"); }
        std::process::exit(1);
    }
    audio::start_audio_engine(state.clone());
    camera::start_camera_engine(state.clone());
    companion::start_companion_and_discovery(state.clone());
    updater::check_for_updates_on_startup(state.clone());

    if !silent_tray {

        launch_studio_window(web_port);
    }

    unsafe {
        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let cls = w!("PulseLuneStudioTrayHost");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinst.into(),
            lpszClassName: cls,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            cls,
            w!("PulseLune Studio"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            HWND(std::ptr::null_mut()),
            None,
            hinst,
            None,
        )
        .expect("Create tray host window failed");
        TRAY_HWND.store(hwnd.0 as isize, Ordering::Release);

        let hicon = LoadIconW(hinst, PCWSTR(1 as *const u16)).unwrap_or_default();
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: hicon,
            ..Default::default()
        };
        let tip = format!("PulseLune Studio v{APP_VERSION} — Click to open Studio");
        for (i, ch) in tip.encode_utf16().take(127).enumerate() {
            nid.szTip[i] = ch;
        }
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
        std::process::exit(0);
    }
}
