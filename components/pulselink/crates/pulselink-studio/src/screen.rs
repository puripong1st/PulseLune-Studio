//! On-demand Windows screen, window, and region capture for PulseLune OBS receivers.
//! Enforces global visual privacy masking, Alt+Tab window lock, multi-source slots
//! (advanced mode), and atomic stage/commit transitions before JPEG encoding.
use crate::video_log::{self as vl, inc, Trace};
use crate::config::{
    AppRoute, CaptureSourceKind, ScreenConfig, ScreenRegion, SharedState, StudioConfig,
};
use jpeg_encoder::{ColorType, Encoder};
use pulselink_proto::{
    cam_flags_to_vshard, encode_video_fec_shards_ex, normalize_source_id, tune_video_udp_socket,
    video_capabilities_flags,
    win_rt::{set_thread_above_normal, QosFlowGuard, QosTraffic, WlanStreamingGuard},
    CamFrameHeader, VideoCtrlPacket, CAM_FLAG_H264, CAM_FLAG_HEVC, CAM_FLAG_PRIVACY_MUTED,
    MAX_MULTI_SCREEN_SLOTS, VCTRL_FLAG_INTERLEAVED, VCTRL_FLAG_MTU_1392, VCTRL_FLAG_WIFI,
    VIDEO_CTRL_SIZE, VIDEO_SHARD_MAX_PAYLOAD, VIDEO_SHARD_MAX_PAYLOAD_LAN, VKIND_BYE, VKIND_HELLO,
    VKIND_PLI,
};
use serde::Serialize;
use std::collections::HashMap;
use std::io::Write;
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::{BOOL, CloseHandle, HANDLE, HMODULE, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1, IDXGIOutputDuplication,
};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
    EnumDisplaySettingsW, GetDC, GetDIBits, GetMonitorInfoW, MonitorFromWindow, ReleaseDC,
    SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DEVMODEW, DIB_RGB_COLORS,
    ENUM_CURRENT_SETTINGS, HBITMAP, HDC, HGDIOBJ, MONITORINFOEXW, MONITOR_DEFAULTTONEAREST,
    ROP_CODE, SRCCOPY,
};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, OpenProcess, QueryFullProcessImageNameW, SetWaitableTimer,
    WaitForSingleObject, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

struct ScreenHiResTimer(Option<HANDLE>);
impl ScreenHiResTimer {
    fn new() -> Self {
        let h = unsafe {
            CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                0x001F_0003,
            )
            .ok()
        };
        Self(h)
    }
    #[inline]
    fn wait_us(&self, us: u64) {
        if us == 0 {
            return;
        }
        if let Some(h) = self.0 {
            let due_100ns = -((us as i64).saturating_mul(10));
            unsafe {
                if SetWaitableTimer(h, &due_100ns, 0, None, None, false).is_ok() {
                    let _ = WaitForSingleObject(h, ((us / 1000) + 50).min(1000) as u32);
                    return;
                }
            }
        }
        std::thread::sleep(Duration::from_micros(us));
    }
    #[inline]
    fn wait_until(&self, deadline: Instant) {
        let now = Instant::now();
        if deadline <= now {
            return;
        }
        let rem = deadline - now;
        if let Some(h) = self.0 {
            let due_100ns = -((rem.as_nanos() / 100).max(1) as i64);
            let wait_ms = (rem.as_millis() as u32).saturating_add(50).min(1000);
            unsafe {
                if SetWaitableTimer(h, &due_100ns, 0, None, None, false).is_ok() {
                    let _ = WaitForSingleObject(h, wait_ms);
                    return;
                }
            }
        }
        std::thread::sleep(rem);
    }
}
impl Drop for ScreenHiResTimer {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            unsafe {
                let _ = CloseHandle(h);
            }
        }
    }
}
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId,
    IsIconic, IsWindow, IsWindowVisible,
};

static ACTIVE: AtomicBool = AtomicBool::new(false);
static FRAMES: AtomicU64 = AtomicU64::new(0);
static FPS_X10: AtomicU32 = AtomicU32::new(0);
static UDP_KBPS: AtomicU32 = AtomicU32::new(0);
static KBPS: AtomicU32 = AtomicU32::new(0);
static WIDTH: AtomicU32 = AtomicU32::new(0);
static HEIGHT: AtomicU32 = AtomicU32::new(0);
static QUALITY: AtomicU32 = AtomicU32::new(0);
static SESSION: AtomicU64 = AtomicU64::new(0);
static PRIVACY_MASKS_APPLIED: AtomicU64 = AtomicU64::new(0);
static PRIVACY_SHIELD_HITS: AtomicU64 = AtomicU64::new(0);
static ACTIVE_CODEC: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0); // 0=jpeg, 1=h264-hw, 2=h264-0copy, 3=hevc-0copy, 4=hevc-hw
static UDP_ACTIVE: AtomicBool = AtomicBool::new(false);
static UDP_HELLO_SEEN: AtomicBool = AtomicBool::new(false);
static UDP_SHARDS_SENT: AtomicU64 = AtomicU64::new(0);
static UDP_SEND_DROPS: AtomicU64 = AtomicU64::new(0);
static PLI_REQUESTS: AtomicU64 = AtomicU64::new(0);
static TRANSITION_SEQ: AtomicU64 = AtomicU64::new(1);
static SLOT_GEN: AtomicU64 = AtomicU64::new(1);

static ERROR: OnceLock<Mutex<String>> = OnceLock::new();
static HW_FALLBACK_REASON: OnceLock<Mutex<String>> = OnceLock::new();
static SLOTS: OnceLock<Mutex<HashMap<String, SlotMetrics>>> = OnceLock::new();
static STAGED: OnceLock<Mutex<Option<StagedTransition>>> = OnceLock::new();

#[derive(Debug, Clone, Serialize)]
pub struct SlotMetrics {
    pub source_id: String,
    pub connected: bool,
    pub frames: u64,
    pub fps: f32,
    pub kbps: u32,
    pub width: u32,
    pub height: u32,
    pub error: String,
    pub bitrate_percent: u32,
    pub resolution_step: u8,
    pub reason: &'static str,
    #[serde(skip)]
    pub peer_ip: Option<std::net::IpAddr>,
    #[serde(skip)]
    pub gen: u64,
}

impl SlotMetrics {
    fn new(source_id: String) -> Self {
        Self {
            source_id,
            connected: false,
            frames: 0,
            fps: 0.0,
            kbps: 0,
            width: 0,
            height: 0,
            error: String::new(),
            bitrate_percent: 100,
            resolution_step: 0,
            reason: "configured",
            peer_ip: None,
            gen: 0,
        }
    }
}

#[cfg(windows)]
fn enable_tcp_keepalive(stream: &TcpStream) {
    use std::os::windows::io::AsRawSocket;
    #[repr(C)]
    struct TcpKeepalive {
        onoff: u32,
        keepalivetime: u32,
        keepaliveinterval: u32,
    }
    #[link(name = "ws2_32")]
    extern "system" {
        fn WSAIoctl(
            s: usize,
            dw_io_control_code: u32,
            lpv_in_buffer: *const u8,
            cb_in_buffer: u32,
            lpv_out_buffer: *mut u8,
            cb_out_buffer: u32,
            lpcb_bytes_returned: *mut u32,
            lp_overlapped: *mut std::ffi::c_void,
            lp_completion_routine: *mut std::ffi::c_void,
        ) -> i32;
    }
    const SIO_KEEPALIVE_VALS: u32 = 0x9800_0004;
    let ka = TcpKeepalive {
        onoff: 1,
        keepalivetime: 2000,
        keepaliveinterval: 1000,
    };
    let mut returned = 0u32;
    unsafe {
        let _ = WSAIoctl(
            stream.as_raw_socket() as usize,
            SIO_KEEPALIVE_VALS,
            (&ka as *const TcpKeepalive).cast(),
            std::mem::size_of::<TcpKeepalive>() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
    }
}

#[cfg(not(windows))]
fn enable_tcp_keepalive(_stream: &TcpStream) {}

#[derive(Debug, Clone)]
pub struct StagedTransition {
    pub transition_id: u64,
    pub proposed_screen: ScreenConfig,
    pub linked_audio_route: Option<(String, AppRoute)>,
}

fn error_slot() -> &'static Mutex<String> {
    ERROR.get_or_init(|| Mutex::new(String::new()))
}

fn hw_fallback_slot() -> &'static Mutex<String> {
    HW_FALLBACK_REASON.get_or_init(|| Mutex::new(String::new()))
}

fn set_hw_fallback_reason(msg: impl Into<String>) {
    *hw_fallback_slot().lock().unwrap_or_else(|e| e.into_inner()) = msg.into();
}

fn hw_fallback_reason() -> String {
    hw_fallback_slot().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn slots_map() -> &'static Mutex<HashMap<String, SlotMetrics>> {
    SLOTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn staged_slot() -> &'static Mutex<Option<StagedTransition>> {
    STAGED.get_or_init(|| Mutex::new(None))
}

pub fn is_active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}

pub fn set_active(active: bool) {
    ACTIVE.store(false, Ordering::Release);
    SESSION.fetch_add(1, Ordering::AcqRel);
    QUALITY.store(0, Ordering::Relaxed);
    *error_slot().lock().unwrap() = String::new();
    set_hw_fallback_reason("");
    FRAMES.store(0, Ordering::Relaxed);
    FPS_X10.store(0, Ordering::Relaxed);
    KBPS.store(0, Ordering::Relaxed);
    UDP_KBPS.store(0, Ordering::Relaxed);
    WIDTH.store(0, Ordering::Relaxed);
    HEIGHT.store(0, Ordering::Relaxed);
    PRIVACY_MASKS_APPLIED.store(0, Ordering::Relaxed);
    if !active {
        PRIVACY_SHIELD_HITS.store(0, Ordering::Relaxed);
    }
    ACTIVE.store(active, Ordering::Release);
}

pub fn status() -> serde_json::Value {
    let slots = slots_map().lock().unwrap();
    let primary_connected = slots.get("primary").is_some_and(|s| s.connected);
    let slot_list: Vec<SlotMetrics> = slots.values().cloned().collect();
    let active_count = slot_list.iter().filter(|s| s.connected).count();
    serde_json::json!({
        "active": ACTIVE.load(Ordering::Acquire),
        "connected": primary_connected || active_count > 0,
        "connected_slots": active_count,
        "slots": slot_list,
        "effective_quality": QUALITY.load(Ordering::Relaxed),
        "error": *error_slot().lock().unwrap(),
        "hw_fallback_reason": hw_fallback_reason(),
        "frames": FRAMES.load(Ordering::Relaxed),
        "fps": FPS_X10.load(Ordering::Relaxed) as f32 / 10.0,
        "udp_kbps": UDP_KBPS.load(Ordering::Relaxed),
        "kbps": KBPS.load(Ordering::Relaxed),
        "width": WIDTH.load(Ordering::Relaxed),
        "height": HEIGHT.load(Ordering::Relaxed),
        "video_codec": match ACTIVE_CODEC.load(Ordering::Relaxed) {
            1 => "h264-hw",
            2 => "h264-gpu-0copy",
            3 => "hevc-gpu-0copy",
            4 => "hevc-hw",
            _ => "jpeg",
        },
        "gpu_zero_copy": matches!(ACTIVE_CODEC.load(Ordering::Relaxed), 2 | 3),
        "video_transport_active": if !UDP_ACTIVE.load(Ordering::Relaxed) {
            "tcp"
        } else if UDP_HELLO_SEEN.load(Ordering::Relaxed) {
            "udp-fec"
        } else {
            "udp-pending"
        },
        "udp_video_packets": UDP_SHARDS_SENT.load(Ordering::Relaxed),
        "udp_send_drops": UDP_SEND_DROPS.load(Ordering::Relaxed),
        "udp_hello_seen": UDP_HELLO_SEEN.load(Ordering::Relaxed),
        "pli_requests": PLI_REQUESTS.load(Ordering::Relaxed),
        "privacy_masks_applied": PRIVACY_MASKS_APPLIED.load(Ordering::Relaxed),
        "privacy_shield_hits": PRIVACY_SHIELD_HITS.load(Ordering::Relaxed),
    })
}

pub fn stage_transition(
    current: &StudioConfig,
    mut proposed: ScreenConfig,
    linked_audio_route: Option<(String, AppRoute)>,
) -> Result<serde_json::Value, String> {
    if !proposed.valid() {
        return Err("Proposed screen configuration is invalid".into());
    }
    proposed.source_id = normalize_source_id(&proposed.source_id);
    if proposed.source_kind == CaptureSourceKind::Window {
        if proposed.target_hwnd == 0 || proposed.target_exe.trim().is_empty() {
            return Err("Select a specific window before staging".into());
        }
        if current.is_video_private(&proposed.target_exe) {
            return Err("Selected window belongs to the global private video list".into());
        }
    }
    if proposed.multi_source_enabled && !current.advanced_mode {
        return Err("Enable Advanced Mode to use multiple screen sources".into());
    }
    let tid = TRANSITION_SEQ.fetch_add(1, Ordering::Relaxed);
    let diff = serde_json::json!({
        "transition_id": tid,
        "from_kind": current.screen.source_kind,
        "to_kind": proposed.source_kind,
        "from_display": current.screen.display,
        "to_display": proposed.display,
        "from_target_exe": current.screen.target_exe,
        "to_target_exe": proposed.target_exe,
        "to_source_id": proposed.source_id,
        "linked_audio_route": linked_audio_route,
    });
    *staged_slot().lock().unwrap() = Some(StagedTransition {
        transition_id: tid,
        proposed_screen: proposed,
        linked_audio_route,
    });
    Ok(diff)
}

pub fn cancel_transition(transition_id: Option<u64>) -> bool {
    let mut slot = staged_slot().lock().unwrap();
    match (*slot).as_ref() {
        Some(st) if transition_id.is_none() || transition_id == Some(st.transition_id) => {
            *slot = None;
            true
        }
        _ => false,
    }
}

pub fn take_staged_transition(transition_id: u64) -> Result<StagedTransition, String> {
    let mut slot = staged_slot().lock().unwrap();
    let Some(st) = slot.as_ref() else {
        return Err("No staged screen transition found".into());
    };
    if st.transition_id != transition_id {
        return Err("Staged transition changed; stage again before confirming".into());
    }
    Ok(slot.take().unwrap())
}

#[derive(Clone)]
pub struct Display {
    pub index: u32,
    pub id: String,
    pub width: u32,
    pub height: u32,
    pub refresh_hz: u32,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    adapter: IDXGIAdapter1,
    output: IDXGIOutput1,
}

fn query_display_refresh_hz(device_name: &str) -> u32 {
    let mut wide: Vec<u16> = device_name.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let mut dm = DEVMODEW::default();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(
            windows::core::PCWSTR(wide.as_ptr()),
            ENUM_CURRENT_SETTINGS,
            &mut dm,
        )
        .as_bool()
            && dm.dmDisplayFrequency >= 24
        {
            return dm.dmDisplayFrequency;
        }
    }
    0
}

#[derive(Debug, Clone, Serialize)]
pub struct WindowInfo {
    pub hwnd: u64,
    pub pid: u32,
    pub exe_name: String,
    pub title: String,
    pub display_id: String,
    pub display_index: u32,
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub dpi: u32,
    pub is_minimized: bool,
    pub is_private: bool,
}

fn displays() -> Result<Vec<Display>, String> {
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for ai in 0..32 {
            let Ok(adapter) = factory.EnumAdapters1(ai) else {
                break;
            };
            for oi in 0..32 {
                let Ok(output) = adapter.EnumOutputs(oi) else {
                    break;
                };
                let Ok(desc) = output.GetDesc() else { continue };
                if !desc.AttachedToDesktop.as_bool() {
                    continue;
                }
                let Ok(output) = output.cast::<IDXGIOutput1>() else {
                    continue;
                };
                let id = String::from_utf16_lossy(&desc.DeviceName)
                    .trim_end_matches('\0')
                    .to_string();
                let r = desc.DesktopCoordinates;
                let width = (r.right - r.left).max(0) as u32;
                let height = (r.bottom - r.top).max(0) as u32;
                if width > 0 && height > 0 {
                    let refresh_hz = query_display_refresh_hz(&id);
                    list.push(Display {
                        index: (list.len() + 1) as u32,
                        id,
                        width,
                        height,
                        refresh_hz,
                        left: r.left,
                        top: r.top,
                        right: r.right,
                        bottom: r.bottom,
                        adapter: adapter.clone(),
                        output,
                    });
                }
            }
        }
        Ok(list)
    }
}

pub fn display_list() -> Result<Vec<serde_json::Value>, String> {
    Ok(displays()?
        .into_iter()
        .map(|d| {
            serde_json::json!({
                "index": d.index,
                "id": d.id,
                "width": d.width,
                "height": d.height,
                "refresh_hz": d.refresh_hz,
                "left": d.left,
                "top": d.top,
            })
        })
        .collect())
}

pub(crate) fn exe_name_from_pid(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            h,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(h);
        if ok.is_err() || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        let name = full.rsplit('\\').next().unwrap_or(&full).to_string();
        (!name.is_empty()).then_some(name)
    }
}

fn window_dpi(hwnd: HWND) -> u32 {
    type GetDpiForWindowFn = unsafe extern "system" fn(HWND) -> u32;
    static FN_PTR: OnceLock<Option<GetDpiForWindowFn>> = OnceLock::new();
    let func = *FN_PTR.get_or_init(|| unsafe {
        let user32 = GetModuleHandleA(windows::core::s!("user32.dll")).ok()?;
        let sym = GetProcAddress(user32, windows::core::s!("GetDpiForWindow"))?;
        Some(std::mem::transmute::<_, GetDpiForWindowFn>(sym))
    });
    if let Some(f) = func {
        let dpi = unsafe { f(hwnd) };
        if dpi >= 72 {
            return dpi;
        }
    }
    96
}

fn is_window_cloaked(hwnd: HWND) -> bool {
    type DwmGetWindowAttributeFn =
        unsafe extern "system" fn(HWND, u32, *mut std::ffi::c_void, u32) -> i32;
    static FN_PTR: OnceLock<Option<DwmGetWindowAttributeFn>> = OnceLock::new();
    let func = *FN_PTR.get_or_init(|| unsafe {
        let dll = windows::Win32::System::LibraryLoader::LoadLibraryA(windows::core::s!("dwmapi.dll")).ok()?;
        let sym = GetProcAddress(dll, windows::core::s!("DwmGetWindowAttribute"))?;
        Some(std::mem::transmute::<_, DwmGetWindowAttributeFn>(sym))
    });
    if let Some(f) = func {
        let mut cloaked: u32 = 0;
        // DWMWA_CLOAKED = 14 (skips Windows 11 Virtual Desktop / suspended UWP hidden windows!)
        let hr = unsafe { f(hwnd, 14, &mut cloaked as *mut u32 as *mut std::ffi::c_void, 4) };
        if hr == 0 && cloaked != 0 {
            return true;
        }
    }
    false
}

fn monitor_id_for_window(hwnd: HWND) -> String {
    unsafe {
        let hm = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(hm, &mut info as *mut _ as *mut _).as_bool() {
            let end = info.szDevice.iter().position(|&c| c == 0).unwrap_or(info.szDevice.len());
            return String::from_utf16_lossy(&info.szDevice[..end]);
        }
    }
    String::new()
}

pub fn enumerate_windows(cfg: &StudioConfig) -> Vec<WindowInfo> {
    struct EnumCtx<'a> {
        cfg: &'a StudioConfig,
        display_indices: HashMap<String, u32>,
        out: Vec<WindowInfo>,
        self_pid: u32,
    }

    unsafe extern "system" fn callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut EnumCtx<'_>);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return BOOL(1);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == ctx.self_pid {
            return BOOL(1);
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return BOOL(1);
        }
        let is_minimized = IsIconic(hwnd).as_bool();
        let w = (rect.right - rect.left).max(0) as u32;
        let h = (rect.bottom - rect.top).max(0) as u32;
        if !is_minimized && (w < 64 || h < 64) {
            return BOOL(1);
        }
        let mut buf = vec![0u16; (title_len as usize) + 1];
        let copied = GetWindowTextW(hwnd, &mut buf);
        let title = String::from_utf16_lossy(&buf[..copied.max(0) as usize]);
        let exe_name = exe_name_from_pid(pid).unwrap_or_default();
        if exe_name.is_empty() {
            return BOOL(1);
        }
        let display_id = monitor_id_for_window(hwnd);
        let display_index = ctx.display_indices.get(&display_id).copied().unwrap_or(1);
        let is_private = ctx.cfg.is_video_private(&exe_name);
        ctx.out.push(WindowInfo {
            hwnd: hwnd.0 as usize as u64,
            pid,
            exe_name,
            title,
            display_id,
            display_index,
            x: rect.left,
            y: rect.top,
            w,
            h,
            dpi: window_dpi(hwnd),
            is_minimized,
            is_private,
        });
        BOOL(1)
    }

    let display_indices: HashMap<String, u32> = displays()
        .unwrap_or_default()
        .into_iter()
        .map(|d| (d.id, d.index))
        .collect();
    let mut ctx = EnumCtx {
        cfg,
        display_indices,
        out: Vec::new(),
        self_pid: std::process::id(),
    };
    unsafe {
        let _ = EnumWindows(Some(callback), LPARAM(&mut ctx as *mut _ as isize));
    }
    ctx.out.sort_by(|a, b| {
        a.display_index
            .cmp(&b.display_index)
            .then_with(|| a.exe_name.to_lowercase().cmp(&b.exe_name.to_lowercase()))
            .then_with(|| a.title.cmp(&b.title))
    });
    ctx.out
}

/// Lightweight zero-DXGI privacy-window scan clipped to `cap_bounds` (skips cloaked Windows 11
/// Virtual Desktop windows, checks `exe_name` BEFORE `title_len`, caches `pid -> exe`, reuses buffer).
fn enumerate_privacy_rects(
    cfg: &StudioConfig,
    cap_bounds: (i32, i32, i32, i32),
    pid_cache: &mut HashMap<u32, (String, Instant)>,
    title_buf: &mut Vec<u16>,
) -> (Vec<(i32, i32, i32, i32)>, u64) {
    struct Ctx<'a> {
        cfg: &'a StudioConfig,
        bounds: (i32, i32, i32, i32),
        pid_cache: &'a mut HashMap<u32, (String, Instant)>,
        title_buf: &'a mut Vec<u16>,
        out: Vec<(i32, i32, i32, i32)>,
        hits: u64,
        self_pid: u32,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut Ctx<'_>);
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() || is_window_cloaked(hwnd) {
            return BOOL(1);
        }
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return BOOL(1);
        }
        // Catch compact 2FA/OTP/password popups (>= 16x16).
        if (rect.right - rect.left) < 16 || (rect.bottom - rect.top) < 16 {
            return BOOL(1);
        }
        let wr = (rect.left, rect.top, rect.right, rect.bottom);
        if compute_overlap_rect(ctx.bounds, wr).is_none() {
            return BOOL(1);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == ctx.self_pid {
            return BOOL(1);
        }
        let exe_name = match ctx.pid_cache.get(&pid) {
            Some((name, ts)) if ts.elapsed() < Duration::from_secs(2) => name.clone(),
            _ => {
                let name = exe_name_from_pid(pid).unwrap_or_default();
                if ctx.pid_cache.len() > 256 {
                    ctx.pid_cache.retain(|_, (_, t)| t.elapsed() < Duration::from_secs(5));
                }
                ctx.pid_cache.insert(pid, (name.clone(), Instant::now()));
                name
            }
        };
        if exe_name.is_empty() {
            return BOOL(1);
        }
        // Check executable name BEFORE window title so borderless/empty-title password managers never bypass!
        if ctx.cfg.is_video_private(&exe_name) {
            ctx.out.push(wr);
            return BOOL(1);
        }
        if crate::privacy_shield::match_sensitive_window(&ctx.cfg.privacy_shield, &exe_name, "").is_some() {
            ctx.hits += 1;
            ctx.out.push(wr);
            return BOOL(1);
        }
        let title_len = GetWindowTextLengthW(hwnd);
        if title_len <= 0 {
            return BOOL(1);
        }
        let need = (title_len as usize) + 1;
        if ctx.title_buf.len() < need {
            ctx.title_buf.resize(need, 0);
        }
        let copied = GetWindowTextW(hwnd, &mut ctx.title_buf[..need]);
        let title = String::from_utf16_lossy(&ctx.title_buf[..copied.max(0) as usize]);
        if crate::privacy_shield::match_sensitive_window(&ctx.cfg.privacy_shield, &exe_name, &title).is_some() {
            ctx.hits += 1;
            ctx.out.push(wr);
        }
        BOOL(1)
    }
    let mut ctx = Ctx {
        cfg,
        bounds: cap_bounds,
        pid_cache,
        title_buf,
        out: Vec::new(),
        hits: 0,
        self_pid: std::process::id(),
    };
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut _ as isize));
    }
    (ctx.out, ctx.hits)
}

pub fn list_sources(cfg: &StudioConfig) -> serde_json::Value {
    let display_items = display_list().unwrap_or_default();
    let windows = enumerate_windows(cfg);
    let multi_enabled = cfg.advanced_mode && cfg.screen.multi_source_enabled;
    serde_json::json!({
        "displays": display_items,
        "windows": windows,
        "private_video_apps": cfg.private_video_apps,
        "capabilities": {
            "flags": video_capabilities_flags(multi_enabled),
            "multi_source_enabled": multi_enabled,
            "max_slots": if multi_enabled { MAX_MULTI_SCREEN_SLOTS } else { 1 },
            "privacy_mask": true,
            "window_lock": true,
            "region": true,
        }
    })
}

/// Pure intersection math for private-window occlusion masking inside a capture rect.
pub fn compute_overlap_rect(
    capture: (i32, i32, i32, i32),
    target: (i32, i32, i32, i32),
) -> Option<(i32, i32, i32, i32)> {
    let left = capture.0.max(target.0);
    let top = capture.1.max(target.1);
    let right = capture.2.min(target.2);
    let bottom = capture.3.min(target.3);
    if right > left && bottom > top {
        Some((left, top, right, bottom))
    } else {
        None
    }
}

/// Validate and clamp a crop region against the source display dimensions.
pub fn compute_crop_region(
    sw: usize,
    sh: usize,
    region: &ScreenRegion,
) -> Result<(usize, usize, usize, usize), String> {
    if !region.valid() {
        return Err("Invalid capture region dimensions".into());
    }
    let x = (region.x as usize).min(sw.saturating_sub(1));
    let y = (region.y as usize).min(sh.saturating_sub(1));
    let w = (region.w as usize).min(sw.saturating_sub(x));
    let h = (region.h as usize).min(sh.saturating_sub(y));
    if w < 16 || h < 16 {
        return Err("Capture region is outside the current display bounds".into());
    }
    Ok((x, y, w, h))
}

/// Draw an opaque Obsidian privacy block (#070B12) directly into a BGRA frame before JPEG encoding.
pub fn apply_rect_mask_bgra(
    pixels: &mut [u8],
    frame_w: usize,
    frame_h: usize,
    rx: usize,
    ry: usize,
    rw: usize,
    rh: usize,
) {
    let x0 = rx.min(frame_w);
    let y0 = ry.min(frame_h);
    let x1 = rx.saturating_add(rw).min(frame_w);
    let y1 = ry.saturating_add(rh).min(frame_h);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    const MASK_BGRA: [u8; 4] = [0x12, 0x0B, 0x07, 0xFF];
    for y in y0..y1 {
        let row_start = y * frame_w * 4;
        for x in x0..x1 {
            let off = row_start + x * 4;
            if off + 4 <= pixels.len() {
                pixels[off..off + 4].copy_from_slice(&MASK_BGRA);
            }
        }
    }
}

fn validate_locked_window(
    cfg: &StudioConfig,
    screen_cfg: &ScreenConfig,
    display: &Display,
) -> Result<ScreenRegion, String> {
    if screen_cfg.target_hwnd == 0 {
        return Err("No locked window selected".into());
    }
    if cfg.is_video_private(&screen_cfg.target_exe) {
        return Err("Locked window is marked private; showing placeholder".into());
    }
    let hwnd = HWND(screen_cfg.target_hwnd as usize as *mut _);
    unsafe {
        if !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return Err("Locked window closed or hidden; showing placeholder".into());
        }
        if IsIconic(hwnd).as_bool() {
            return Err("Locked window minimized; showing placeholder".into());
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let exe = exe_name_from_pid(pid).unwrap_or_default();
        if !screen_cfg.target_exe.is_empty() && !exe.eq_ignore_ascii_case(&screen_cfg.target_exe) {
            return Err("Window handle no longer matches target executable; showing placeholder".into());
        }
        if cfg.is_video_private(&exe) {
            return Err("Window executable is in global private video list".into());
        }
        if screen_cfg.target_dpi >= 72 {
            let cur_dpi = window_dpi(hwnd);
            if cur_dpi != screen_cfg.target_dpi {
                return Err("Display DPI changed; confirm window bounds before resuming".into());
            }
        }
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).map_err(|_| "Cannot read target window rect".to_string())?;
        let cap_rect = (display.left, display.top, display.right, display.bottom);
        let win_rect = (rect.left, rect.top, rect.right, rect.bottom);
        let (l, t, r, b) = compute_overlap_rect(cap_rect, win_rect)
            .ok_or_else(|| "Locked window moved off the captured display; showing placeholder".to_string())?;
        Ok(ScreenRegion {
            x: (l - display.left) as u32,
            y: (t - display.top) as u32,
            w: (r - l) as u32,
            h: (b - t) as u32,
        })
    }
}

struct Capture {
    display: Display,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    duplication: IDXGIOutputDuplication,
    staging: Option<ID3D11Texture2D>,
    staging_size: (u32, u32),
    pixels: Vec<u8>,
    columns: Vec<usize>,
    columns_key: (usize, usize, usize),
    jpeg: Vec<u8>,
    cached_private_rects: Vec<(i32, i32, i32, i32)>,
    mask_rects_scratch: Vec<RECT>,
    private_rects_at: Option<Instant>,
    pid_cache: HashMap<u32, (String, Instant)>,
    title_buf: Vec<u16>,
    last_shield_count: u64,
    last_source_size: (u32, u32),
    video_support: bool,
    cursor: crate::cursor::CursorState,
    last_gpu_tex: Option<ID3D11Texture2D>,
    last_gpu_size: (u32, u32),
    last_gpu_valid: bool,
    last_cursor_drawn: bool,
}

#[inline]
fn should_emit_cursor_only_frame(
    last_gpu_valid: bool,
    mouse_changed: bool,
    cursor_visible_now: bool,
    cursor_was_drawn: bool,
) -> bool {
    last_gpu_valid && mouse_changed && (cursor_visible_now || cursor_was_drawn)
}

enum FrameResult {
    Frame(u16, u16),
    NoDesktopUpdate,
    EncPending,
}

struct ComGuard;
impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::System::Com::CoUninitialize();
        }
    }
}

impl Capture {
    fn open(id: &str) -> Result<Self, String> {
        let list = displays()?;
        let display = if id.is_empty() {
            list.first()
        } else {
            list.iter().find(|d| d.id == id)
        }
        .ok_or("Selected display is unavailable")?
        .clone();
        unsafe {
            let mut device = None;
            let mut context = None;
            let hr = D3D11CreateDevice(
                &display.adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            );
            let mut video_support = true;
            if hr.is_err() {
                video_support = false;
                D3D11CreateDevice(
                    &display.adapter,
                    D3D_DRIVER_TYPE_UNKNOWN,
                    HMODULE::default(),
                    D3D11_CREATE_DEVICE_FLAG(0),
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut context),
                )
                .map_err(|e| format!("D3D11: {e}"))?;
            }
            let device = device.ok_or("Missing D3D11 device")?;
            let context = context.ok_or("Missing D3D11 context")?;
            let duplication = display
                .output
                .DuplicateOutput(&device)
                .map_err(|e| format!("Desktop Duplication: {e}"))?;
            Ok(Self {
                display,
                device,
                context,
                duplication,
                staging: None,
                staging_size: (0, 0),
                pixels: Vec::new(),
                columns: Vec::new(),
                columns_key: (0, 0, 0),
                jpeg: Vec::new(),
                cached_private_rects: Vec::new(),
                mask_rects_scratch: Vec::with_capacity(8),
                private_rects_at: None,
                pid_cache: HashMap::new(),
                title_buf: Vec::with_capacity(256),
                last_shield_count: 0,
                last_source_size: (0, 0),
                video_support,
                cursor: crate::cursor::CursorState::default(),
                last_gpu_tex: None,
                last_gpu_size: (0, 0),
                last_gpu_valid: false,
                last_cursor_drawn: false,
            })
        }
    }

    /// Pure GPU zero-copy capture & encode path with GPU-side `ClearView` privacy rects
    /// AND GPU `VideoProcessorSetStreamSourceRect` cropping for Display, Window, and Region!
    fn frame_zero_copy(
        &mut self,
        studio_cfg: &StudioConfig,
        cfg: &ScreenConfig,
        timeout_ms: u32,
        crop: Option<&ScreenRegion>,
        enc: &mut crate::h264_mf::HwH264Encoder,
        out_nal: &mut Vec<u8>,
        trace: &Trace,
    ) -> Result<FrameResult, String> {
        if studio_cfg.panic_active {
            return Err("Panic Mode active".into());
        }
        unsafe {
            let mut info = Default::default();
            let mut resource = None;
            let monitor = Some(trace);
            if let Some(t) = monitor { t.stage(vl::CAPTURE); }
            let start = Instant::now();
            let acquired = self.duplication.AcquireNextFrame(timeout_ms, &mut info, &mut resource);
            let acq_us = start.elapsed().as_micros() as u64;
            if let Some(t) = monitor {
                t.stats.last_acquire_us.set(acq_us);
                t.stats.acquire.add_us(acq_us);
            }
            match acquired {
                Ok(()) => (),
                Err(e) if e.code().0 as u32 == 0x887A0027 => {
                    if let Some(t) = monitor { inc(&t.stats.waits, 1); }
                    return Ok(FrameResult::NoDesktopUpdate);
                }
                Err(e) => return Err(format!("Acquire frame: {e}")),
            }
            if let Some(t) = monitor {
                if info.LastPresentTime != 0 || info.AccumulatedFrames != 0 {
                    inc(&t.stats.captured, 1);
                    inc(&t.stats.merged, info.AccumulatedFrames.saturating_sub(1) as u64);
                }
            }
            let mouse_changed = self.cursor.update_from_dxgi(&self.duplication, &info);
            let cursor_visible_now = self.cursor.has_visible_cursor();
            // Cursor-only DXGI wakes: emit strictly from a FRESH cached GPU frame and ONLY while
            // cursor is visible on this monitor (or once on exit to erase the old cursor cleanly).
            let is_cursor_only = info.LastPresentTime == 0 && info.AccumulatedFrames == 0;
            if is_cursor_only {
                if let Some(t) = monitor { inc(&t.stats.idle, 1); }
                if self.last_gpu_tex.is_none()
                    || !should_emit_cursor_only_frame(
                        self.last_gpu_valid,
                        mouse_changed,
                        cursor_visible_now,
                        self.last_cursor_drawn,
                    )
                {
                    if let Some(t) = monitor { inc(&t.stats.cursor_skipped, 1); }
                    let _ = self.duplication.ReleaseFrame();
                    return Ok(FrameResult::NoDesktopUpdate);
                }
                if let Some(t) = monitor { inc(&t.stats.cursor_emitted, 1); }
            }
            let res = (|| -> Result<FrameResult, String> {
                let texture: ID3D11Texture2D = if is_cursor_only {
                    self.last_gpu_tex.as_ref().ok_or("Missing cached desktop texture")?.clone()
                } else {
                    resource
                        .ok_or("Empty desktop texture")?
                        .cast()
                        .map_err(|e| e.to_string())?
                };
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                texture.GetDesc(&mut desc);
                if desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM {
                    return Err("Non-BGRA DXGI texture".into());
                }
                if !is_cursor_only {
                    if self.last_gpu_size != (desc.Width, desc.Height) {
                        self.last_gpu_valid = false;
                        let cache_desc = D3D11_TEXTURE2D_DESC {
                            Width: desc.Width,
                            Height: desc.Height,
                            MipLevels: 1,
                            ArraySize: 1,
                            Format: desc.Format,
                            SampleDesc: windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                            Usage: D3D11_USAGE_DEFAULT,
                            BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                            CPUAccessFlags: 0,
                            MiscFlags: 0,
                        };
                        let mut cached = None;
                        if self.device.CreateTexture2D(&cache_desc, None, Some(&mut cached)).is_ok() {
                            self.last_gpu_tex = cached;
                            self.last_gpu_size = (desc.Width, desc.Height);
                        }
                    }
                    // Only snapshot into `last_gpu_tex` while the cursor is actually visible on this
                    // monitor; when the cursor is hidden (fullscreen gaming / moved to Monitor 2),
                    // skipping CopyResource keeps the gaming path TRUE 0-copy AND eliminates stale flicker!
                    if cursor_visible_now {
                        if let Some(ref cached) = self.last_gpu_tex {
                            self.context.CopyResource(cached, &texture);
                            self.last_gpu_valid = true;
                        }
                    } else {
                        self.last_gpu_valid = false;
                    }
                }
                let (source_rect, eff_w, eff_h) = if let Some(cr) = crop {
                    let max_w = desc.Width.max(16);
                    let max_h = desc.Height.max(16);
                    let l = cr.x.min(max_w.saturating_sub(16)) as i32;
                    let t = cr.y.min(max_h.saturating_sub(16)) as i32;
                    let r = (cr.x.saturating_add(cr.w.max(16))).min(max_w).max(l as u32 + 16) as i32;
                    let b = (cr.y.saturating_add(cr.h.max(16))).min(max_h).max(t as u32 + 16) as i32;
                    let cw = (r - l) as u32;
                    let ch = (b - t) as u32;
                    (Some(RECT { left: l, top: t, right: r, bottom: b }), cw, ch)
                } else {
                    (None, desc.Width, desc.Height)
                };
                // Offset manual privacy masks from crop-relative coords into full-monitor coords!
                let (mask_ox, mask_oy) = source_rect.map(|sr| (sr.left as u32, sr.top as u32)).unwrap_or((0, 0));
                self.mask_rects_scratch.clear();
                for mask in &cfg.privacy_masks {
                    let mx = mask.x.saturating_add(mask_ox);
                    let my = mask.y.saturating_add(mask_oy);
                    let l = (mx as i32).clamp(0, desc.Width as i32);
                    let t = (my as i32).clamp(0, desc.Height as i32);
                    let r = mx.saturating_add(mask.w).min(desc.Width) as i32;
                    let b = my.saturating_add(mask.h).min(desc.Height) as i32;
                    if r > l && b > t {
                        self.mask_rects_scratch.push(RECT { left: l, top: t, right: r, bottom: b });
                    }
                }
                let cap_desk = (
                    self.display.left,
                    self.display.top,
                    self.display.left + self.display.width as i32,
                    self.display.top + self.display.height as i32,
                );
                for pr in &self.cached_private_rects {
                    if let Some((ol, ot, or_, ob)) = compute_overlap_rect(cap_desk, *pr) {
                        let l = ((ol - cap_desk.0) as f32 * desc.Width as f32 / self.display.width.max(1) as f32) as i32;
                        let t = ((ot - cap_desk.1) as f32 * desc.Height as f32 / self.display.height.max(1) as f32) as i32;
                        let r = ((or_ - cap_desk.0) as f32 * desc.Width as f32 / self.display.width.max(1) as f32).ceil() as i32;
                        let b = ((ob - cap_desk.1) as f32 * desc.Height as f32 / self.display.height.max(1) as f32).ceil() as i32;
                        if r > l && b > t {
                            self.mask_rects_scratch.push(RECT {
                                left: l.clamp(0, desc.Width as i32),
                                top: t.clamp(0, desc.Height as i32),
                                right: r.clamp(0, desc.Width as i32),
                                bottom: b.clamp(0, desc.Height as i32),
                            });
                        }
                    }
                }
                if !self.mask_rects_scratch.is_empty() {
                    PRIVACY_MASKS_APPLIED.fetch_add(self.mask_rects_scratch.len() as u64, Ordering::Relaxed);
                }
                let (ow, oh) = scaled_size(eff_w as usize, eff_h as usize, cfg.max_width as usize);
                trace.stage(vl::ENCODE);
                let begin = Instant::now();
                let cursor_ov = self.cursor.overlay();
                let output = enc.encode_d3d11_texture_rect_masked(
                    &texture,
                    desc.Width,
                    desc.Height,
                    source_rect,
                    &self.mask_rects_scratch,
                    cursor_ov.as_ref(),
                    out_nal,
                );
                trace.stats.encode.add(begin);
                if is_cursor_only && !cursor_visible_now {
                    // Cursor exited Monitor 1 — we just sent one erase frame; invalidate cache so
                    // no stale frame can ever be re-emitted while the cursor stays on Monitor 2.
                    self.last_gpu_valid = false;
                }
                self.last_cursor_drawn = cursor_visible_now;
                if output? && !out_nal.is_empty()
                {
                    Ok(FrameResult::Frame(ow as u16, oh as u16))
                } else {
                    inc(&trace.stats.pending, 1);
                    Ok(FrameResult::EncPending)
                }
            })();
            let _ = self.duplication.ReleaseFrame();
            res
        }
    }

    fn refresh_privacy_rects(&mut self, studio_cfg: &StudioConfig) {
        let need_refresh = self
            .private_rects_at
            .is_none_or(|t| t.elapsed() >= Duration::from_millis(500));
        if need_refresh {
            let bounds = (
                self.display.left,
                self.display.top,
                self.display.left + self.display.width as i32,
                self.display.top + self.display.height as i32,
            );
            let (rects, shield_hits) = enumerate_privacy_rects(
                studio_cfg,
                bounds,
                &mut self.pid_cache,
                &mut self.title_buf,
            );
            self.cached_private_rects = rects;
            self.private_rects_at = Some(Instant::now());
            // Count transitions rather than spamming +4/sec while the same window stays open.
            if shield_hits > self.last_shield_count {
                PRIVACY_SHIELD_HITS.fetch_add(shield_hits - self.last_shield_count, Ordering::Relaxed);
            }
            self.last_shield_count = shield_hits;
        }
    }

    fn frame(
        &mut self,
        studio_cfg: &StudioConfig,
        cfg: &ScreenConfig,
        timeout_ms: u32,
        encode_jpeg: bool,
        trace: Option<&Trace>,
    ) -> Result<Option<(u16, u16)>, String> {
        let mut dummy = None;
        self.frame_inner(studio_cfg, cfg, timeout_ms, encode_jpeg, trace, &mut dummy)
    }

    fn frame_inner(
        &mut self,
        studio_cfg: &StudioConfig,
        cfg: &ScreenConfig,
        timeout_ms: u32,
        encode_jpeg: bool,
        trace: Option<&Trace>,
        direct_enc: &mut Option<(&mut crate::h264_mf::HwH264Encoder, &mut Vec<u8>, &mut Option<Result<bool, String>>)>,
    ) -> Result<Option<(u16, u16)>, String> {
        if studio_cfg.panic_active {
            return Err("Panic Mode active".into());
        }
        let crop_region = match cfg.source_kind {
            CaptureSourceKind::Display => None,
            CaptureSourceKind::Region => Some(
                cfg.region
                    .clone()
                    .ok_or_else(|| "Region capture requires a region".to_string())?,
            ),
            CaptureSourceKind::Window => Some(validate_locked_window(studio_cfg, cfg, &self.display)?),
        };

        self.refresh_privacy_rects(studio_cfg);
        let private_rects = &self.cached_private_rects;

        unsafe {
            let mut info = Default::default();
            let mut resource = None;
            let monitor = trace;
            if let Some(t) = monitor { t.stage(vl::CAPTURE); }
            let start = Instant::now();
            let acquired = self.duplication.AcquireNextFrame(timeout_ms, &mut info, &mut resource);
            let acq_us = start.elapsed().as_micros() as u64;
            if let Some(t) = monitor {
                t.stats.last_acquire_us.set(acq_us);
                t.stats.acquire.add_us(acq_us);
            }
            match acquired {
                Ok(()) => (),
                Err(e) if e.code().0 as u32 == 0x887A0027 => {
                    if let Some(t) = monitor { inc(&t.stats.waits, 1); }
                    return Ok(None);
                }
                Err(e) => return Err(format!("Acquire frame: {e}")),
            }
            if let Some(t) = monitor {
                if info.LastPresentTime != 0 || info.AccumulatedFrames != 0 {
                    inc(&t.stats.captured, 1);
                    inc(&t.stats.merged, info.AccumulatedFrames.saturating_sub(1) as u64);
                }
            }
            let _ = self.cursor.update_from_dxgi(&self.duplication, &info);
            // Skip cursor-only / uninitialized first-frame DXGI wakes (all-zero black surface).
            if info.LastPresentTime == 0 && info.AccumulatedFrames == 0 {
                if let Some(t) = monitor {
                    inc(&t.stats.idle, 1);
                    inc(&t.stats.cursor_skipped, 1);
                }
                let _ = self.duplication.ReleaseFrame();
                return Ok(None);
            }
            let result = (|| -> Result<Option<(u16, u16, usize, usize, usize, usize)>, String> {
                let texture: ID3D11Texture2D = resource
                    .ok_or("Empty desktop texture")?
                    .cast()
                    .map_err(|e| e.to_string())?;
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                texture.GetDesc(&mut desc);
                if desc.Format != DXGI_FORMAT_B8G8R8A8_UNORM
                    || desc.Width == 0
                    || desc.Height == 0
                    || desc.Width > 8192
                    || desc.Height > 4320
                {
                    return Err("Unsupported desktop texture format or size".into());
                }
                if self.staging_size != (desc.Width, desc.Height) {
                    desc.Usage = D3D11_USAGE_STAGING;
                    desc.BindFlags = 0;
                    desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
                    desc.MiscFlags = 0;
                    let mut staging = None;
                    self.device
                        .CreateTexture2D(&desc, None, Some(&mut staging))
                        .map_err(|e| e.to_string())?;
                    self.staging = staging;
                    self.columns.clear();
                    self.staging_size = (desc.Width, desc.Height);
                }
                let staging = self.staging.as_ref().ok_or("Missing staging texture")?;
                self.context.CopyResource(staging, &texture);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                self.context
                    .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
                    .map_err(|e| e.to_string())?;
                let sw = self.staging_size.0 as usize;
                let sh = self.staging_size.1 as usize;
                let (cx, cy, cw, ch) = match &crop_region {
                    Some(reg) => compute_crop_region(sw, sh, reg)?,
                    None => (0, 0, sw, sh),
                };
                let (w, h) = scaled_size(cw, ch, cfg.max_width as usize);
                let can_direct_hw = direct_enc.is_some()
                    && !encode_jpeg
                    && w == cw
                    && h == ch
                    && cfg.privacy_masks.is_empty()
                    && private_rects.is_empty()
                    && !self.cursor.has_visible_cursor();
                let result: Result<(), String> = if mapped.pData.is_null()
                    || (mapped.RowPitch as usize) < sw * 4
                    || w > 3840
                    || h > 2160
                {
                    Err("Unsupported mapped desktop size".into())
                } else if can_direct_hw {
                    // Convert strided staging surface (including Region/Window crop offset) straight
                    // into MF buffer — skips the 8.3 MB self.pixels RAM copy!
                    let (enc, out_nal, out_res) = direct_enc.as_mut().unwrap();
                    if enc.dimensions() == (w, h) {
                        let pitch = mapped.RowPitch as usize;
                        let src_len = pitch.saturating_mul(sh);
                        let off = cy.saturating_mul(pitch).saturating_add(cx.saturating_mul(4));
                        let src = std::slice::from_raw_parts(mapped.pData as *const u8, src_len);
                        if let Some(t) = monitor { t.stage(vl::ENCODE); }
                        let enc_start = Instant::now();
                        let r = enc.encode_bgra_strided(&src[off.min(src.len())..], pitch, out_nal);
                        if let Some(t) = monitor { t.stats.encode.add(enc_start); }
                        **out_res = Some(r);
                        Ok(())
                    } else {
                        self.pixels.resize(w * h * 4, 0);
                        let base = mapped.pData as *const u8;
                        let pitch = mapped.RowPitch as usize;
                        let start_x = cx * 4;
                        for (y, dst) in self.pixels.chunks_exact_mut(w * 4).enumerate() {
                            let sy = (cy + y).min(sh.saturating_sub(1));
                            let row = std::slice::from_raw_parts(base.add(sy * pitch), sw * 4);
                            let end_x = (start_x + cw * 4).min(row.len());
                            let copy_len = dst.len().min(end_x.saturating_sub(start_x));
                            dst[..copy_len].copy_from_slice(&row[start_x..start_x + copy_len]);
                        }
                        Ok(())
                    }
                } else {
                    self.pixels.resize(w * h * 4, 0);
                    let next_key = (cx, cw, w);
                    if w != cw && self.columns_key != next_key {
                        self.columns.clear();
                        self.columns.extend((0..w).map(|x| (cx + (x * cw / w)) * 4));
                        self.columns_key = next_key;
                    }
                    let base = mapped.pData as *const u8;
                    for (y, dst) in self.pixels.chunks_exact_mut(w * 4).enumerate() {
                        let sy = cy + (y * ch / h);
                        let row = std::slice::from_raw_parts(
                            base.add(sy * mapped.RowPitch as usize),
                            sw * 4,
                        );
                        if w == cw {
                            let start = cx * 4;
                            dst.copy_from_slice(&row[start..start + cw * 4]);
                        } else {
                            for (pixel, &xoff) in dst.chunks_exact_mut(4).zip(&self.columns) {
                                pixel.copy_from_slice(&row[xoff..xoff + 4]);
                            }
                        }
                    }
                    Ok(())
                };
                self.context.Unmap(staging, 0);
                result?;
                Ok(Some((w as u16, h as u16, cx, cy, cw, ch)))
            })();
            let _ = self.duplication.ReleaseFrame();
            let dimensions = result?;
            if let Some((w, h, cx, cy, cw, ch)) = dimensions {
                if direct_enc.as_ref().is_none_or(|(_, _, r)| r.is_none()) {
                    let fw = w as usize;
                    let fh = h as usize;
                    let mut masks_hit = 0u64;
                    // Apply explicit user privacy masks (relative to captured display/region).
                    for mask in &cfg.privacy_masks {
                        let rx = (mask.x as usize * fw) / cw.max(1);
                        let ry = (mask.y as usize * fh) / ch.max(1);
                        let rw = ((mask.w as usize * fw) / cw.max(1)).max(1);
                        let rh = ((mask.h as usize * fh) / ch.max(1)).max(1);
                        apply_rect_mask_bgra(&mut self.pixels, fw, fh, rx, ry, rw, rh);
                        masks_hit += 1;
                    }
                    // Apply global private-window occlusion masks before JPEG encoding.
                    let cap_desktop = (
                        self.display.left + cx as i32,
                        self.display.top + cy as i32,
                        self.display.left + (cx + cw) as i32,
                        self.display.top + (cy + ch) as i32,
                    );
                    for pr in private_rects {
                        if let Some((ol, ot, or_, ob)) = compute_overlap_rect(cap_desktop, *pr) {
                            let rx = ((ol - cap_desktop.0) as usize * fw) / cw.max(1);
                            let ry = ((ot - cap_desktop.1) as usize * fh) / ch.max(1);
                            let rw = (((or_ - ol) as usize * fw) / cw.max(1)).max(1);
                            let rh = (((ob - ot) as usize * fh) / ch.max(1)).max(1);
                            apply_rect_mask_bgra(&mut self.pixels, fw, fh, rx, ry, rw, rh);
                            masks_hit += 1;
                        }
                    }
                    if masks_hit > 0 {
                        PRIVACY_MASKS_APPLIED.fetch_add(masks_hit, Ordering::Relaxed);
                    }
                    if let Some(cur) = self.cursor.overlay() {
                        if w as usize == cw && h as usize == ch {
                            crate::cursor::blend_cursor_bgra(&mut self.pixels, fw, fh, cx as i32, cy as i32, &cur);
                        }
                    }
                }

                if encode_jpeg {
                    self.jpeg.clear();
                    Encoder::new(&mut self.jpeg, cfg.quality)
                        .encode(&self.pixels, w, h, ColorType::Bgra)
                        .map_err(|e| e.to_string())?;
                } else {
                    self.jpeg.clear();
                }
                self.last_source_size = (cw as u32, ch as u32);
                return Ok(Some((w, h)));
            }
            Ok(None)
        }
    }
}

/// Captured single-frame preview JPEG along with original unscaled source dimensions
/// so UI privacy-mask / crop coordinates map 1:1 back to real monitor pixels.
pub struct PreviewFrame {
    pub jpeg: Vec<u8>,
    pub source_width: u32,
    pub source_height: u32,
    pub backend: &'static str,
}

fn finalize_preview_bgra_to_jpeg(
    raw_bgra: &[u8],
    sw: usize,
    sh: usize,
    display_bounds: (i32, i32, i32, i32),
    cfg: &ScreenConfig,
    crop_region: Option<&ScreenRegion>,
    private_rects: &[(i32, i32, i32, i32)],
    backend: &'static str,
) -> Result<PreviewFrame, String> {
    if sw == 0 || sh == 0 || raw_bgra.len() < sw.saturating_mul(sh).saturating_mul(4) {
        return Err("Invalid desktop bitmap dimensions".into());
    }
    let (cx, cy, cw, ch) = match crop_region {
        Some(reg) => compute_crop_region(sw, sh, reg)?,
        None => (0, 0, sw, sh),
    };
    let (w, h) = scaled_size(cw, ch, cfg.max_width as usize);
    if w > 3840 || h > 2160 {
        return Err("Unsupported preview dimensions".into());
    }
    let mut pixels = vec![0u8; w * h * 4];
    let cols: Vec<usize> = if w != cw {
        (0..w).map(|x| (cx + (x * cw / w)) * 4).collect()
    } else {
        Vec::new()
    };
    let row_bytes = sw * 4;
    for (y, dst) in pixels.chunks_exact_mut(w * 4).enumerate() {
        let sy = cy + (y * ch / h);
        let row = &raw_bgra[sy * row_bytes..(sy + 1) * row_bytes];
        if w == cw {
            let start = cx * 4;
            dst.copy_from_slice(&row[start..start + cw * 4]);
        } else {
            for (pixel, &xoff) in dst.chunks_exact_mut(4).zip(&cols) {
                pixel.copy_from_slice(&row[xoff..xoff + 4]);
            }
        }
    }
    let fw = w;
    let fh = h;
    for mask in &cfg.privacy_masks {
        let rx = (mask.x as usize * fw) / cw.max(1);
        let ry = (mask.y as usize * fh) / ch.max(1);
        let rw = ((mask.w as usize * fw) / cw.max(1)).max(1);
        let rh = ((mask.h as usize * fh) / ch.max(1)).max(1);
        apply_rect_mask_bgra(&mut pixels, fw, fh, rx, ry, rw, rh);
    }
    let cap_desktop = (
        display_bounds.0 + cx as i32,
        display_bounds.1 + cy as i32,
        display_bounds.0 + (cx + cw) as i32,
        display_bounds.1 + (cy + ch) as i32,
    );
    for pr in private_rects {
        if let Some((ol, ot, or_, ob)) = compute_overlap_rect(cap_desktop, *pr) {
            let rx = ((ol - cap_desktop.0) as usize * fw) / cw.max(1);
            let ry = ((ot - cap_desktop.1) as usize * fh) / ch.max(1);
            let rw = (((or_ - ol) as usize * fw) / cw.max(1)).max(1);
            let rh = (((ob - ot) as usize * fh) / ch.max(1)).max(1);
            apply_rect_mask_bgra(&mut pixels, fw, fh, rx, ry, rw, rh);
        }
    }
    let mut jpeg = Vec::new();
    Encoder::new(&mut jpeg, cfg.quality)
        .encode(&pixels, w as u16, h as u16, ColorType::Bgra)
        .map_err(|e| e.to_string())?;
    Ok(PreviewFrame {
        jpeg,
        source_width: cw as u32,
        source_height: ch as u32,
        backend,
    })
}

fn is_logical_preview_error(err: &str) -> bool {
    err.contains("Panic Mode")
        || err.contains("Region capture")
        || err.contains("Capture region")
        || err.contains("No locked window")
        || err.contains("Locked window")
        || err.contains("Window handle")
        || err.contains("Window executable")
        || err.contains("Display DPI changed")
        || err.contains("global private")
}

struct ScreenDcGuard(HDC);
impl Drop for ScreenDcGuard {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe {
                let _ = ReleaseDC(HWND::default(), self.0);
            }
        }
    }
}

struct MemDcGuard(HDC);
impl Drop for MemDcGuard {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe {
                let _ = DeleteDC(self.0);
            }
        }
    }
}

struct BitmapGuard(HBITMAP);
impl Drop for BitmapGuard {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(self.0.0));
            }
        }
    }
}

struct SelectedObjGuard {
    dc: HDC,
    old: HGDIOBJ,
    active: bool,
}
impl SelectedObjGuard {
    fn restore_now(&mut self) {
        if self.active && !self.dc.0.is_null() && !self.old.0.is_null() {
            unsafe {
                let _ = SelectObject(self.dc, self.old);
            }
            self.active = false;
        }
    }
}
impl Drop for SelectedObjGuard {
    fn drop(&mut self) {
        self.restore_now();
    }
}

fn capture_preview_gdi_jpeg(
    studio_cfg: &StudioConfig,
    cfg: &ScreenConfig,
) -> Result<PreviewFrame, String> {
    let list = displays()?;
    let display = if cfg.display.is_empty() {
        list.first()
    } else {
        list.iter().find(|d| d.id == cfg.display)
    }
    .ok_or("Selected display is unavailable")?
    .clone();

    let crop_region = match cfg.source_kind {
        CaptureSourceKind::Display => None,
        CaptureSourceKind::Region => Some(
            cfg.region
                .clone()
                .ok_or_else(|| "Region capture requires a region".to_string())?,
        ),
        CaptureSourceKind::Window => Some(validate_locked_window(studio_cfg, cfg, &display)?),
    };

    let display_bounds = (
        display.left,
        display.top,
        display.left + display.width as i32,
        display.top + display.height as i32,
    );
    let mut pid_cache = HashMap::new();
    let mut title_buf = Vec::with_capacity(256);
    let (private_rects, _hits) =
        enumerate_privacy_rects(studio_cfg, display_bounds, &mut pid_cache, &mut title_buf);

    let dw = display.width;
    let dh = display.height;
    if dw == 0 || dh == 0 || dw > 8192 || dh > 4320 {
        return Err("Unsupported desktop bitmap dimensions".into());
    }

    let mut raw_bgra = vec![0u8; (dw as usize) * (dh as usize) * 4];
    unsafe {
        let screen_dc = GetDC(HWND::default());
        if screen_dc.0.is_null() {
            return Err("GDI GetDC failed for desktop preview".into());
        }
        let _screen_dc_guard = ScreenDcGuard(screen_dc);

        let mem_dc = CreateCompatibleDC(screen_dc);
        if mem_dc.0.is_null() {
            return Err("GDI CreateCompatibleDC failed".into());
        }
        let _mem_dc_guard = MemDcGuard(mem_dc);

        let hbmp = CreateCompatibleBitmap(screen_dc, dw as i32, dh as i32);
        if hbmp.0.is_null() {
            return Err("GDI CreateCompatibleBitmap failed".into());
        }
        let _hbmp_guard = BitmapGuard(hbmp);

        let old = SelectObject(mem_dc, HGDIOBJ(hbmp.0));
        if old.0.is_null() {
            return Err("GDI SelectObject failed".into());
        }
        let mut sel_guard = SelectedObjGuard {
            dc: mem_dc,
            old,
            active: true,
        };

        BitBlt(
            mem_dc,
            0,
            0,
            dw as i32,
            dh as i32,
            screen_dc,
            display.left,
            display.top,
            ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0),
        )
        .map_err(|e| format!("GDI BitBlt failed: {e}"))?;

        // Microsoft GetDIBits contract: bitmap must not be selected into a DC during GetDIBits.
        sel_guard.restore_now();

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: dw as i32,
                biHeight: -(dh as i32), // top-down scanlines
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let lines = GetDIBits(
            mem_dc,
            hbmp,
            0,
            dh,
            Some(raw_bgra.as_mut_ptr() as *mut std::ffi::c_void),
            &mut bmi,
            DIB_RGB_COLORS,
        );
        if lines == 0 {
            return Err("GDI GetDIBits returned 0 scanlines".into());
        }
    }

    finalize_preview_bgra_to_jpeg(
        &raw_bgra,
        dw as usize,
        dh as usize,
        display_bounds,
        cfg,
        crop_region.as_ref(),
        &private_rects,
        "gdi",
    )
}

/// On-demand single-frame JPEG preview for source selection.
/// Never leaks pixels from Panic Mode or globally private video apps.
pub fn capture_preview_jpeg(
    studio_cfg: &StudioConfig,
    proposed: &ScreenConfig,
) -> Result<PreviewFrame, String> {
    if studio_cfg.panic_active {
        return Err("Panic Mode active; preview disabled".into());
    }
    if proposed.source_kind == CaptureSourceKind::Window
        && studio_cfg.is_video_private(&proposed.target_exe)
    {
        return Err("Source is in the global private video list; preview blocked".into());
    }
    let mut preview_cfg = proposed.clone();
    preview_cfg.max_width = 960;
    preview_cfg.quality = 72;

    if matches!(
        preview_cfg.source_kind,
        CaptureSourceKind::Window | CaptureSourceKind::Region
    ) {
        let list = displays()?;
        let display = if preview_cfg.display.is_empty() {
            list.first()
        } else {
            list.iter().find(|d| d.id == preview_cfg.display)
        }
        .ok_or("Selected display is unavailable")?;
        if preview_cfg.source_kind == CaptureSourceKind::Region {
            let reg = preview_cfg
                .region
                .as_ref()
                .ok_or_else(|| "Region capture requires a region".to_string())?;
            compute_crop_region(display.width as usize, display.height as usize, reg)?;
        } else {
            validate_locked_window(studio_cfg, &preview_cfg, display)?;
        }
    }

    if let Ok(mut cap) = Capture::open(&preview_cfg.display) {
        for _ in 0..3 {
            match cap.frame(studio_cfg, &preview_cfg, 50, true, None) {
                Ok(Some(_)) if !cap.jpeg.is_empty() => {
                    return Ok(PreviewFrame {
                        jpeg: cap.jpeg,
                        source_width: cap.last_source_size.0,
                        source_height: cap.last_source_size.1,
                        backend: "dxgi",
                    });
                }
                Ok(Some(_)) | Ok(None) => continue,
                Err(e) if is_logical_preview_error(&e) => return Err(e),
                Err(_) => break,
            }
        }
    }

    capture_preview_gdi_jpeg(studio_cfg, &preview_cfg)
}

fn scaled_size(w: usize, h: usize, max_width: usize) -> (usize, usize) {
    let scale = (max_width as f64 / w.max(1) as f64)
        .min(2160.0 / h.max(1) as f64)
        .min(1.0);
    let sw = ((w as f64 * scale) as usize).max(2);
    let sh = ((h as f64 * scale) as usize).max(2);
    ((sw & !1).max(2), (sh & !1).max(2))
}

#[derive(Default)]
struct Pacing {
    penalty: u8,
    late: u32,
    early: u32,
}

fn video_wifi(mode: &str, local: bool, remote: bool) -> bool {
    match mode {
        "wifi" => true,
        "lan" => false,
        _ => local || remote,
    }
}

/// Reserve ~2 ms inside each frame slot for GPU encode/enqueue so DXGI timeout overshoot
/// does not push the capture loop past the next deadline (6 ms @ 120 FPS, 14 ms @ 60 FPS).
#[inline]
fn acquire_timeout_ms(fps: u32) -> u32 {
    let period_ms = 1000 / fps.max(1);
    period_ms.saturating_sub(2).clamp(4, 14)
}

// Pace submitted pictures, including asynchronous MFT inputs. Never repay a long
// stall with an unbounded burst or spin aggressively on idle DXGI timeouts.
fn capture_deadline(last: Instant, now: Instant, period: Duration, submitted: bool) -> Instant {
    // A small late wake (e.g. 9 ms for 120 Hz) should not shift every later frame.
    // Carry at most a quarter period of debt. Rebase completely after a missed slot.
    let target = last + period;
    if !submitted {
        // Stay phase-aligned whenever the early idle/cursor wake sits inside the current frame slot
        // (fixes 120 Hz AcquireNextFrame(6) leaving 2.33 ms > 2 ms and Monitor-2 cursor busy-spins).
        return if target > now && target.duration_since(now) <= period {
            target
        } else {
            now
        };
    }
    if now >= target + period {
        now
    } else if now > target + period / 4 {
        now - period / 4
    } else {
        target
    }
}

// Session-only adaptation: saved width/FPS/bitrate remain the user's ceilings.
// WebRTC GCC / Moonlight-style: NEVER cut bitrate from isolated PLIs alone; use real receiver
// feedback (loss %, burst loss, queue delay) + measured capacity minus audio & FEC overhead.
struct StreamAdaptation {
    bitrate_scale: f32,
    resolution_step: u8,
    congested_windows: u8,
    clean_windows: u8,
    wifi_quality_windows: u8,
    fec_k: u8,
    fec_clean_windows: u8,
    hold_recovery_until: Option<Instant>,
    last_reason: &'static str,
}
impl Default for StreamAdaptation {
    fn default() -> Self {
        Self {
            bitrate_scale: 1.0,
            resolution_step: 0,
            congested_windows: 0,
            clean_windows: 0,
            wifi_quality_windows: 0,
            fec_k: 8,
            fec_clean_windows: 0,
            hold_recovery_until: None,
            last_reason: "configured",
        }
    }
}
impl StreamAdaptation {
    fn observe_feedback(
        &mut self,
        enabled: bool,
        any_wifi: bool,
        drops: u64,
        fb: Option<&pulselink_proto::ReceiverFeedbackPacket>,
        now: Instant,
    ) {
        if !enabled {
            *self = Self::default();
            self.fec_k = if any_wifi { 8 } else { 16 };
            return;
        }
        let (loss_pct, burst, qdelay_us, unrec, pli_reason) = match fb {
            Some(s) => (
                s.loss_pct(),
                s.burst_loss,
                s.decode_queue_delay_us,
                s.fec_unrecoverable,
                s.pli_reason,
            ),
            None => (0.0, 0, 0, 0, pulselink_proto::PLI_REASON_NONE),
        };
        let ignore_pli = matches!(
            pli_reason,
            pulselink_proto::PLI_REASON_DECODER_ERROR | pulselink_proto::PLI_REASON_STARTUP
        );
        let congested = drops >= 1
            || loss_pct >= 0.8
            || burst >= 3
            || qdelay_us >= 35_000
            || (unrec >= 1 && !ignore_pli && loss_pct >= 0.4);

        // Adaptive FEC with hysteresis: drop k immediately on loss/burst; climb k back after 8 clean windows.
        let target_k = pulselink_proto::adaptive_fec_k(any_wifi, loss_pct, burst, congested);
        if target_k < self.fec_k {
            self.fec_k = target_k;
            self.fec_clean_windows = 0;
        } else if target_k > self.fec_k && drops == 0 && unrec == 0 && loss_pct < 0.2 {
            self.fec_clean_windows = self.fec_clean_windows.saturating_add(1);
            if self.fec_clean_windows >= 8 {
                self.fec_k = target_k;
                self.fec_clean_windows = 0;
            }
        } else {
            self.fec_clean_windows = 0;
        }

        if congested {
            self.clean_windows = 0;
            self.hold_recovery_until = Some(now + Duration::from_millis(1500));
            self.last_reason = if drops >= 1 {
                "sender_drop"
            } else if qdelay_us >= 35_000 {
                "queue_delay"
            } else if burst >= 3 {
                "burst_loss"
            } else {
                "packet_loss"
            };
            if self.bitrate_scale > 0.45 {
                let factor = if drops >= 1 || loss_pct >= 3.0 { 0.78 } else { 0.85 };
                self.bitrate_scale = (self.bitrate_scale * factor).max(0.45);
                self.congested_windows = 0;
            } else {
                // Keep FPS & lower bitrate to floor before touching resolution_step.
                self.congested_windows += 1;
                if self.congested_windows >= 6 {
                    self.resolution_step = (self.resolution_step + 1).min(2);
                    self.congested_windows = 0;
                    self.last_reason = "resolution_step";
                }
            }
        } else {
            self.congested_windows = 0;
            let holding = self.hold_recovery_until.is_some_and(|t| now < t);
            let jitter_ok = fb.is_none_or(|s| s.jitter_us < 12_000 && s.decode_queue_delay_us < 20_000);
            if !holding && drops == 0 && loss_pct < 0.25 && unrec == 0 && jitter_ok {
                self.clean_windows = self.clean_windows.saturating_add(1);
                if self.resolution_step > 0 && self.clean_windows >= 6 {
                    self.resolution_step -= 1;
                    self.clean_windows = 0;
                    self.last_reason = "network_recovery";
                } else if self.resolution_step == 0 && self.bitrate_scale < 1.0 && self.clean_windows >= 4 {
                    // Recovers 64% -> 100% in ~4 s on clean 250 ms feedback cadence (meets 3-5 s target).
                    self.bitrate_scale = (self.bitrate_scale + 0.10).min(1.0);
                    self.clean_windows = 0;
                    self.last_reason = if self.bitrate_scale >= 1.0 { "configured" } else { "network_recovery" };
                }
            } else if loss_pct >= 0.25 || unrec > 0 {
                self.clean_windows = 0;
            }
        }
    }

    fn observe(&mut self, enabled: bool, drops: u64, plis: u64) {
        if !enabled {
            *self = Self::default();
        } else if drops >= 1 || plis >= 2 {
            self.clean_windows = 0;
            self.last_reason = "network_congestion";
            if self.bitrate_scale > 0.45 {
                self.bitrate_scale = (self.bitrate_scale * 0.80).max(0.45);
                self.congested_windows = 0;
            } else {
                self.congested_windows += 1;
                if self.congested_windows >= 4 {
                    self.resolution_step = (self.resolution_step + 1).min(2);
                    self.congested_windows = 0;
                }
            }
        } else {
            self.congested_windows = 0;
            if drops == 0 && plis == 0 {
                self.clean_windows = self.clean_windows.saturating_add(1);
                if self.resolution_step > 0 && self.clean_windows >= 10 {
                    self.resolution_step -= 1;
                    self.clean_windows = 0;
                } else if self.resolution_step == 0 && self.clean_windows >= 6 {
                    self.bitrate_scale = (self.bitrate_scale + 0.05).min(1.0);
                    self.clean_windows = 0;
                }
            } else {
                self.clean_windows = 0;
            }
        }
    }

    fn observe_wifi_quality(&mut self, eligible: bool, busy_video: bool, drops: u64, plis: u64) {
        if !eligible || drops > 0 || plis > 0 || self.resolution_step != 0 || self.bitrate_scale < 1.0 {
            self.wifi_quality_windows = 0;
        } else if busy_video {
            self.wifi_quality_windows = (self.wifi_quality_windows + 1).min(24);
        }
    }

    fn max_width(&self, cfg: &ScreenConfig) -> u32 {
        if !cfg.adaptive || self.resolution_step == 0 {
            return cfg.max_width;
        }
        let percent = if self.resolution_step == 1 { 75 } else { 50 };
        (cfg.max_width.saturating_mul(percent) / 100)
            .max(cfg.max_width.min(960)) & !1
    }

    fn bitrate(&self, cfg: &ScreenConfig, w: u32, h: u32, any_wifi: bool, is_hevc: bool) -> u32 {
        let base = if cfg.bitrate_kbps > 0 {
            cfg.bitrate_kbps.saturating_mul(1000)
        } else {
            let px_fps = w as u64 * h as u64 * cfg.fps.max(1) as u64;
            let raw = if any_wifi {
                let steps = if cfg.adaptive && cfg.fps >= 90 { self.wifi_quality_windows / 6 } else { 0 };
                let mut ceiling = 18_000_000 + u64::from(steps) * 2_000_000;
                let meas_bps = crate::net_bench::measured_capacity_bps();
                if meas_bps > 0 {
                    let usable = ((meas_bps as f32 * 0.80) - 2_500_000.0).max(4_000_000.0);
                    let safe_vid = (usable / pulselink_proto::fec_overhead_ratio(self.fec_k)) as u64;
                    ceiling = ceiling.min(safe_vid.max(4_000_000));
                }
                (px_fps / 10).clamp(6_000_000, ceiling)
            } else {
                let mut ceiling = 55_000_000u64;
                let meas_bps = crate::net_bench::measured_capacity_bps();
                if meas_bps > 0 {
                    let usable = ((meas_bps as f32 * 0.85) - 2_500_000.0).max(6_000_000.0);
                    let safe_vid = (usable / pulselink_proto::fec_overhead_ratio(self.fec_k)) as u64;
                    ceiling = ceiling.min(safe_vid.max(6_000_000));
                }
                (px_fps / 5).clamp(8_000_000, ceiling)
            };
            (raw as f32 * if is_hevc { 0.85 } else { 1.0 }) as u32
        };
        let scale = if cfg.adaptive { self.bitrate_scale } else { 1.0 };
        ((base as f32 * scale) as u32)
            .max(base.min(crate::h264_mf::MIN_HW_BITRATE_BPS)).min(base)
    }

    fn telemetry(&self, enabled: bool) -> (u32, u8, &'static str) {
        if !enabled {
            (100, 0, "adaptive_disabled")
        } else if self.bitrate_scale < 1.0 || self.resolution_step > 0 {
            let reason = if self.clean_windows > 0 { "network_recovery" } else { self.last_reason };
            ((self.bitrate_scale * 100.0).round() as u32, self.resolution_step, reason)
        } else {
            (100, 0, "configured")
        }
    }
}

fn is_capture_device_error(err: &str) -> bool {
    err.contains("Acquire frame:")
        || err.contains("Desktop Duplication:")
        || err.contains("Empty desktop texture")
}

fn select_hw_codec(
    cfg_codec: &str,
    max_width: u32,
    fps: u32,
    prefer_h264: bool,
    prefer_hevc: bool,
    hevc_enc_failed: bool,
) -> Option<crate::h264_mf::HwCodec> {
    let allow_hevc = prefer_hevc && !hevc_enc_failed;
    match cfg_codec {
        "jpeg" => None,
        "hevc" if allow_hevc => Some(crate::h264_mf::HwCodec::Hevc),
        // Graceful fallback: if Streaming PC or GPU lacks HEVC HW encode/decode, stay on HW H.264 instead of CPU JPEG!
        "hevc" if prefer_h264 => Some(crate::h264_mf::HwCodec::H264),
        "h264" if prefer_h264 => Some(crate::h264_mf::HwCodec::H264),
        "auto" if allow_hevc && (max_width >= 2560 || (max_width >= 1920 && fps >= 90)) => {
            Some(crate::h264_mf::HwCodec::Hevc)
        }
        "auto" if prefer_h264 => Some(crate::h264_mf::HwCodec::H264),
        "auto" if allow_hevc => Some(crate::h264_mf::HwCodec::Hevc),
        _ => None,
    }
}

fn update_encoder_bitrate<T>(
    encoder: &mut Option<T>,
    current_bps: &mut u32,
    target_bps: u32,
    force: bool,
    can_reopen: bool,
    setter: impl FnOnce(&mut T, u32) -> bool,
) -> bool {
    if *current_bps == target_bps {
        return false;
    }
    // Downward changes enforce the current ceiling even below the normal hysteresis.
    let needs_update = force || *current_bps > target_bps
        || current_bps.abs_diff(target_bps) > (*current_bps / 12).max(250_000);
    if needs_update {
        if let Some(enc) = encoder.as_mut() {
            if setter(enc, target_bps) {
                *current_bps = target_bps;
            } else {
                // Only reopen when forced or when a large step clears the reopen cooldown;
                // avoids killing a healthy HW encoder every 1.5 s on drivers that reject live bitrate changes.
                let delta = current_bps.abs_diff(target_bps);
                let big_step = delta >= (*current_bps / 5).max(1_500_000);
                if force || (can_reopen && big_step) {
                    *encoder = None;
                    return true;
                }
            }
        }
    }
    false
}
impl Pacing {
    fn quality(&self, cfg: &ScreenConfig) -> u8 {
        if cfg.adaptive {
            cfg.quality.saturating_sub(self.penalty).max(50)
        } else {
            cfg.quality
        }
    }
    fn observe(&mut self, cfg: &ScreenConfig, cost: Duration) {
        if !cfg.adaptive {
            *self = Self::default();
            return;
        }
        let load = cost.as_secs_f64() * cfg.fps as f64;
        if load > 1.1 {
            self.early = 0;
            self.late += 1;
            if self.late >= 4 {
                self.penalty = (self.penalty + 5)
                    .min(25)
                    .min(cfg.quality.saturating_sub(50));
                self.late = 0;
            }
        } else {
            self.late = 0;
            if load < 0.78 {
                self.early += 1;
            } else {
                self.early = 0;
            }
            if self.early >= cfg.fps * 2 {
                self.penalty = self.penalty.saturating_sub(2);
                self.early = 0;
            }
        }
    }
}

fn blank() -> [u8; pulselink_proto::CAM_HEADER_SIZE] {
    CamFrameHeader {
        flags: CAM_FLAG_PRIVACY_MUTED,
        width: 0,
        height: 0,
        fps: 0,
        sync_offset_ms: 0,
        payload_len: 0,
    }
    .encode()
}

struct SlotGuard {
    source_id: String,
    is_primary: bool,
    gen: u64,
}

impl Drop for SlotGuard {
    fn drop(&mut self) {
        let mut slots = slots_map().lock().unwrap_or_else(|e| e.into_inner());
        let is_owner = slots.get(&self.source_id).is_some_and(|m| m.gen == self.gen);
        if is_owner {
            slots.remove(&self.source_id);
            if self.is_primary {
                FRAMES.store(0, Ordering::Relaxed);
                FPS_X10.store(0, Ordering::Relaxed);
                KBPS.store(0, Ordering::Relaxed);
    UDP_KBPS.store(0, Ordering::Relaxed);
                WIDTH.store(0, Ordering::Relaxed);
                HEIGHT.store(0, Ordering::Relaxed);
                QUALITY.store(0, Ordering::Relaxed);
                ACTIVE_CODEC.store(0, Ordering::Relaxed);
                UDP_ACTIVE.store(false, Ordering::Relaxed);
                UDP_HELLO_SEEN.store(false, Ordering::Relaxed);
                set_hw_fallback_reason("");
            }
        }
    }
}

fn slot_config_for(studio_cfg: &StudioConfig, source_id: &str) -> Option<ScreenConfig> {
    if source_id == "primary" {
        return Some(studio_cfg.screen.clone());
    }
    if !studio_cfg.advanced_mode || !studio_cfg.screen.multi_source_enabled {
        return None;
    }
    let extra = studio_cfg
        .screen
        .secondary_sources
        .iter()
        .find(|s| normalize_source_id(&s.source_id) == source_id)?;
    Some(ScreenConfig {
        display: extra.display.clone(),
        fps: extra.fps,
        max_width: extra.max_width,
        quality: extra.quality,
        adaptive: studio_cfg.screen.adaptive,
        codec: studio_cfg.screen.codec.clone(),
        video_transport: studio_cfg.screen.video_transport.clone(),
        bitrate_kbps: studio_cfg.screen.bitrate_kbps,
        source_kind: extra.source_kind,
        source_id: source_id.to_string(),
        target_hwnd: extra.target_hwnd,
        target_exe: extra.target_exe.clone(),
        target_title: extra.target_title.clone(),
        target_monitor_index: 0,
        target_dpi: 0,
        region: extra.region.clone(),
        privacy_masks: studio_cfg.screen.privacy_masks.clone(),
        multi_source_enabled: true,
        secondary_sources: Vec::new(),
        linked_audio_exe: None,
    })
}

#[allow(dead_code)]
pub fn serve_slot(stream: TcpStream, state: Arc<SharedState>, raw_source_id: &str) {
    serve_slot_ex(stream, state, raw_source_id, false, false, None);
}

fn is_annexb_keyframe(cam_flags: u8, payload: &[u8]) -> bool {
    if (cam_flags & (CAM_FLAG_H264 | CAM_FLAG_HEVC)) == 0 {
        return true; // JPEG frames are always independent keyframes
    }
    let is_hevc = (cam_flags & CAM_FLAG_HEVC) != 0;
    let mut i = 0usize;
    while i + 4 < payload.len() {
        let sc = if payload[i] == 0 && payload[i + 1] == 0 && payload[i + 2] == 1 {
            Some(i + 3)
        } else if payload[i] == 0 && payload[i + 1] == 0 && payload[i + 2] == 0 && payload[i + 3] == 1 {
            Some(i + 4)
        } else {
            None
        };
        if let Some(pos) = sc {
            if let Some(&nal) = payload.get(pos) {
                if is_hevc {
                    let t = (nal >> 1) & 0x3F;
                    if matches!(t, 19..=21) {
                        return true;
                    }
                } else if (nal & 0x1F) == 5 {
                    return true;
                }
            }
            i = pos + 1;
        } else {
            i += 1;
        }
    }
    false
}

struct UdpVideoJob {
    payload: Vec<u8>,
    cam_flags: u8,
    is_kf: bool,
    w: u16,
    h: u16,
    fps: u16,
    fec_k: u8,
    any_wifi: bool,
    interleaved: bool,
    allow_1392: bool,
    enqueued_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnqueueOutcome {
    Enqueued,
    DroppedFull,
    Disconnected,
}

#[derive(Default)]
struct UdpSendStats {
    packets: AtomicU64,
    frames_sent: AtomicU64,
    frames_dropped: AtomicU64,
    drops: AtomicU64,
    retries: AtomicU64,
    bytes: AtomicU64,
    keyframes: AtomicU64,
    fatal_err: AtomicBool,
    need_keyframe: AtomicBool,
}

#[inline]
fn effective_abr_plis(in_warmup: bool, drops: u64, plis: u64) -> u64 {
    if in_warmup && drops == 0 { 0 } else { plis }
}

/// Returns `(pace_every, pace_us, budget_us)` for intra-frame UDP pacing inside `pulselune-udp-tx`.
/// Breaks Wi-Fi micro-bursts for normal 1080p120 P-frames (12-20 shards) without adding encoder lag.
#[inline]
fn udp_pace_plan(any_wifi: bool, is_kf: bool, shard_count: usize, fps: u16) -> Option<(usize, u64, u64)> {
    let slot_us = 1_000_000u64 / fps.max(1) as u64;
    if any_wifi {
        if shard_count <= 8 {
            return None;
        }
        let pace_every = 4usize;
        let groups = (shard_count / pace_every).max(1) as u64;
        let (budget_us, min_us, max_us) = if is_kf {
            ((slot_us * 3) / 4, 150, 450)
        } else {
            (slot_us / 4, 80, 220)
        };
        let pace_us = (budget_us / groups).clamp(min_us, max_us);
        Some((pace_every, pace_us, budget_us))
    } else {
        if shard_count <= 24 {
            return None;
        }
        let pace_every = 8usize;
        let groups = (shard_count / pace_every).max(1) as u64;
        let budget_us = (slot_us * 3) / 4;
        let pace_us = (budget_us / groups).clamp(40, 160);
        Some((pace_every, pace_us, budget_us))
    }
}

struct UdpSendWorker {
    tx: Option<std::sync::mpsc::SyncSender<UdpVideoJob>>,
    free_rx: std::sync::mpsc::Receiver<(Vec<u8>, u64)>,
    stats: Arc<UdpSendStats>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl UdpSendWorker {
    fn spawn(sock: UdpSocket, dest: SocketAddr) -> Result<Self, String> {
        let (tx, rx) = std::sync::mpsc::sync_channel::<UdpVideoJob>(4);
        let (free_tx, free_rx) = std::sync::mpsc::sync_channel::<(Vec<u8>, u64)>(8);
        let stats = Arc::new(UdpSendStats::default());
        let st = stats.clone();
        let join = std::thread::Builder::new()
            .name("pulselune-udp-tx".into())
            .spawn(move || {
                set_thread_above_normal();
                let pacer = ScreenHiResTimer::new();
                let mut shards: Vec<Vec<u8>> = Vec::new();
                let mut seq: u32 = 1;
                while let Ok(mut job) = rx.recv() {
                    let is_real_video = !job.payload.is_empty();
                    // Latency-budget stale frame guard: drop queued P-frames older than 45 ms instead of bursting.
                    if is_real_video && !job.is_kf && job.enqueued_at.elapsed() > Duration::from_millis(45) {
                        st.frames_dropped.fetch_add(1, Ordering::Relaxed);
                        st.drops.fetch_add(1, Ordering::Relaxed);
                        st.need_keyframe.store(true, Ordering::Release);
                        job.payload.clear();
                        let _ = free_tx.try_send((job.payload, 0));
                        continue;
                    }
                    let sending = Instant::now();
                    let fid = seq;
                    seq = seq.wrapping_add(1);
                    let fec_k: u8 = job.fec_k.clamp(2, 32);
                    let max_pl = if !job.any_wifi && job.allow_1392 {
                        VIDEO_SHARD_MAX_PAYLOAD_LAN
                    } else {
                        VIDEO_SHARD_MAX_PAYLOAD
                    };
                    let vflags = cam_flags_to_vshard(job.cam_flags, job.is_kf);
                    let n = encode_video_fec_shards_ex(
                        fid,
                        vflags,
                        job.w,
                        job.h,
                        job.fps,
                        fec_k,
                        max_pl,
                        job.interleaved,
                        &job.payload,
                        &mut shards,
                    );
                    let mut sent = 0u64;
                    let mut bytes = 0u64;
                    let mut retries_total = 0u64;
                    let mut timer_waits = 0u8;
                    let pace_plan = udp_pace_plan(job.any_wifi, job.is_kf, n, job.fps);
                    let pace_start = Instant::now();
                    let mut next_pace = pace_start;
                    let mut fatal = false;
                    for (idx, pkt) in shards[..n].iter().enumerate() {
                        if let Some((pace_every, pace_us, budget_us)) = pace_plan {
                            if idx > 0 && (idx % pace_every) == 0 {
                                next_pace += Duration::from_micros(pace_us);
                                let now = Instant::now();
                                if now.duration_since(pace_start) < Duration::from_micros(budget_us) && next_pace > now {
                                    pacer.wait_until(next_pace);
                                }
                            }
                        }
                        let mut retries = 0u8;
                        loop {
                            match sock.send_to(pkt, dest) {
                                Ok(size) => {
                                    bytes += size as u64;
                                    sent += 1;
                                    break;
                                }
                                Err(e)
                                    if e.kind() == std::io::ErrorKind::WouldBlock
                                        || e.kind() == std::io::ErrorKind::Interrupted =>
                                {
                                    retries_total += 1;
                                    retries += 1;
                                    if retries <= 6 {
                                        std::thread::yield_now();
                                    } else if timer_waits < 4 {
                                        timer_waits += 1;
                                        pacer.wait_us(200);
                                    } else {
                                        UDP_SEND_DROPS.fetch_add(1, Ordering::Relaxed);
                                        break;
                                    }
                                }
                                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => {
                                    UDP_SEND_DROPS.fetch_add(1, Ordering::Relaxed);
                                    break;
                                }
                                Err(_) => {
                                    fatal = true;
                                    break;
                                }
                            }
                        }
                        if fatal {
                            break;
                        }
                    }
                    let send_us = sending.elapsed().as_micros() as u64;
                    let dropped = n as u64 - sent;
                    if sent > 0 {
                        st.packets.fetch_add(sent, Ordering::Relaxed);
                        st.bytes.fetch_add(bytes, Ordering::Relaxed);
                        UDP_SHARDS_SENT.fetch_add(sent, Ordering::Relaxed);
                    }
                    if is_real_video {
                        if dropped == 0 && sent == n as u64 {
                            st.frames_sent.fetch_add(1, Ordering::Relaxed);
                            if job.is_kf {
                                st.keyframes.fetch_add(1, Ordering::Relaxed);
                            }
                            crate::video_log::note_udp_tx_progress();
                        } else {
                            st.frames_dropped.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                    if dropped > 0 {
                        st.drops.fetch_add(dropped, Ordering::Relaxed);
                    }
                    if retries_total > 0 {
                        st.retries.fetch_add(retries_total, Ordering::Relaxed);
                    }
                    if fatal {
                        st.fatal_err.store(true, Ordering::Release);
                        break;
                    }
                    job.payload.clear();
                    let _ = free_tx.try_send((job.payload, send_us));
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            tx: Some(tx),
            free_rx,
            stats,
            join: Some(join),
        })
    }

    fn drain_completions(&self, trace: &Trace) -> Option<Vec<u8>> {
        let mut reuse = None;
        while let Ok((buf, send_us)) = self.free_rx.try_recv() {
            trace.stats.send.add_us(send_us);
            reuse = Some(buf);
        }
        reuse
    }

    fn enqueue(
        &self,
        cam_flags: u8,
        is_kf: bool,
        w: u16,
        h: u16,
        fps: u16,
        fec_k: u8,
        payload: &[u8],
        any_wifi: bool,
        interleaved: bool,
        allow_1392: bool,
        pacer: &ScreenHiResTimer,
        trace: &Trace,
    ) -> EnqueueOutcome {
        if self.stats.fatal_err.load(Ordering::Acquire) {
            return EnqueueOutcome::Disconnected;
        }
        let Some(ref tx) = self.tx else { return EnqueueOutcome::Disconnected };
        let mut buf = self.drain_completions(trace).unwrap_or_else(|| Vec::with_capacity(payload.len().max(64 * 1024)));
        buf.clear();
        buf.extend_from_slice(payload);
        let mut job = UdpVideoJob {
            payload: buf,
            cam_flags,
            is_kf,
            w,
            h,
            fps,
            fec_k,
            any_wifi,
            interleaved,
            allow_1392,
            enqueued_at: Instant::now(),
        };
        let enqueue_t0 = Instant::now();
        let deadline = enqueue_t0 + Duration::from_micros((1_000_000 / fps.max(1) as u64) / 2).max(Duration::from_millis(2));
        loop {
            match tx.try_send(job) {
                Ok(()) => {
                    trace.stats.enqueue.add(enqueue_t0);
                    return EnqueueOutcome::Enqueued;
                }
                Err(std::sync::mpsc::TrySendError::Disconnected(_)) => {
                    trace.stats.enqueue.add(enqueue_t0);
                    return EnqueueOutcome::Disconnected;
                }
                Err(std::sync::mpsc::TrySendError::Full(returned)) => {
                    if Instant::now() >= deadline {
                        trace.stats.enqueue.add(enqueue_t0);
                        // Request an IDR on next tick and report true drop outcome (never fake sent!).
                        self.stats.drops.fetch_add(1, Ordering::Relaxed);
                        if !returned.payload.is_empty() {
                            self.stats.frames_dropped.fetch_add(1, Ordering::Relaxed);
                        }
                        self.stats.need_keyframe.store(true, Ordering::Release);
                        return EnqueueOutcome::DroppedFull;
                    }
                    job = returned;
                    pacer.wait_us(200);
                }
            }
        }
    }

    fn take_need_keyframe(&self) -> bool {
        self.stats.need_keyframe.swap(false, Ordering::AcqRel)
    }

    fn flush_stats(&self, trace: &Trace, local_drops: &std::cell::Cell<u64>, udp_bytes: &std::cell::Cell<u64>) {
        // Count actual socket-transmitted video frames (after send_to completes for all shards).
        let frames_sent = self.stats.frames_sent.swap(0, Ordering::Relaxed);
        let pkts = self.stats.packets.swap(0, Ordering::Relaxed);
        let drops = self.stats.drops.swap(0, Ordering::Relaxed);
        let _frames_dropped = self.stats.frames_dropped.swap(0, Ordering::Relaxed);
        let retries = self.stats.retries.swap(0, Ordering::Relaxed);
        let bytes = self.stats.bytes.swap(0, Ordering::Relaxed);
        let kfs = self.stats.keyframes.swap(0, Ordering::Relaxed);
        if frames_sent > 0 { inc(&trace.stats.sent, frames_sent); }
        if pkts > 0 { inc(&trace.stats.packets, pkts); }
        if drops > 0 { inc(&trace.stats.drops, drops); local_drops.set(local_drops.get() + drops); }
        if retries > 0 { inc(&trace.stats.retries, retries); }
        if bytes > 0 { udp_bytes.set(udp_bytes.get() + bytes); }
        if kfs > 0 { inc(&trace.stats.keyframes, kfs); }
    }
}

impl Drop for UdpSendWorker {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

pub fn serve_slot_ex(
    mut stream: TcpStream,
    state: Arc<SharedState>,
    raw_source_id: &str,
    prefer_h264: bool,
    prefer_hevc: bool,
    udp_video_port: Option<u16>,
) {
    let source_id = normalize_source_id(raw_source_id);
    let is_primary = source_id == "primary";
    let peer = stream.peer_addr().ok().map(|a| a.ip());
    if !crate::server::obs_stream_authorized(&state, peer) {
        if is_primary {
            *error_slot().lock().unwrap_or_else(|e| e.into_inner()) = format!(
                "Unauthorized screen pull from {} (set Streaming PC IP or discover OBS first)",
                peer.map(|p| p.to_string()).unwrap_or_else(|| "unknown".into())
            );
        }
        let msg = r#"{"ok":false,"error":"Unauthorized screen peer; set Streaming PC IP or pair OBS Control Bridge"}"#;
        let resp = format!(
            "HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}",
            msg.len()
        );
        let _ = stream.write_all(resp.as_bytes());
        return;
    }
    let my_gen = SLOT_GEN.fetch_add(1, Ordering::AcqRel);
    {
        let cfg = state.config.lock().unwrap_or_else(|e| e.into_inner());
        let multi = cfg.advanced_mode && cfg.screen.multi_source_enabled;
        if !is_primary && !multi {
            let msg = r#"{"ok":false,"error":"Multi-source screen streaming requires Advanced Mode and multi_source_enabled on Sender"}"#;
            let resp = format!(
                "HTTP/1.1 409 Conflict\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}",
                msg.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            return;
        }
        let mut slots = slots_map().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(existing) = slots.get(&source_id) {
            let same_peer = existing.peer_ip == peer || peer.is_some_and(|p| p.is_loopback());
            if !same_peer {
                if is_primary {
                    *error_slot().lock().unwrap_or_else(|e| e.into_inner()) =
                        "Screen source slot already in use by another PC".to_string();
                }
                let msg = r#"{"ok":false,"error":"Screen source slot already connected; assign a unique source_id in Advanced Mode"}"#;
                let resp = format!(
                    "HTTP/1.1 409 Conflict\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}",
                    msg.len()
                );
                let _ = stream.write_all(resp.as_bytes());
                return;
            }
            // Same authorized peer reconnecting (e.g. half-open TCP or UDP->TCP fallback): evict stale slot cleanly.
        } else if slots.len() >= if multi { MAX_MULTI_SCREEN_SLOTS } else { 1 } {
            let msg = r#"{"ok":false,"error":"Maximum screen source slots reached"}"#;
            let resp = format!(
                "HTTP/1.1 409 Conflict\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{msg}",
                msg.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            return;
        }
        let mut m = SlotMetrics::new(source_id.clone());
        m.connected = true;
        m.peer_ip = peer;
        m.gen = my_gen;
        slots.insert(source_id.clone(), m);
    }

    let _guard = SlotGuard {
        source_id: source_id.clone(),
        is_primary,
        gen: my_gen,
    };
    let _ = stream.set_nodelay(true);
    let _ = stream.set_write_timeout(Some(Duration::from_millis(150)));
    enable_tcp_keepalive(&stream);
    // Slight sender thread priority boost keeps frame pacing tight even under heavy game load.
    set_thread_above_normal();
    let caps = {
        let cfg = state.config.lock().unwrap_or_else(|e| e.into_inner());
        video_capabilities_flags(cfg.advanced_mode && cfg.screen.multi_source_enabled)
    };
    let (udp_ctrl_sock, udp_tx, udp_ctrl_hdr, _qos_guard) = {
        let want_udp = udp_video_port.is_some()
            && state.config.lock().unwrap_or_else(|e| e.into_inner()).screen.video_transport != "tcp";
        if want_udp {
            match (udp_video_port, peer, UdpSocket::bind("0.0.0.0:0")) {
                (Some(port), Some(ip), Ok(sock)) => {
                    let _ = sock.set_nonblocking(true);
                    // 512 KB SO_SNDBUF bounds kernel bufferbloat while absorbing paced 1080p/1440p IDR bursts!
                    tune_video_udp_socket(&sock, 512 * 1024, 128 * 1024);
                    let dest = SocketAddr::new(ip, port);
                    let qos = QosFlowGuard::attach_udp(&sock, Some(dest), QosTraffic::AudioVideo);
                    let ctrl_port = sock.local_addr().ok().map(|a| a.port()).unwrap_or(0);
                    if ctrl_port > 0 {
                        match sock.try_clone().map_err(|e| e.to_string()).and_then(|s| UdpSendWorker::spawn(s, dest)) {
                            Ok(worker) => {
                                let hdr_line = format!("X-PulseLune-UDP-Ctrl: {ctrl_port}\r\n");
                                (Some(sock), Some(worker), hdr_line, Some(qos))
                            }
                            Err(_) => (None, None, String::new(), None),
                        }
                    } else {
                        (None, None, String::new(), None)
                    }
                }
                _ => (None, None, String::new(), None),
            }
        } else {
            (None, None, String::new(), None)
        }
    };
    if is_primary {
        UDP_ACTIVE.store(udp_tx.is_some(), Ordering::Relaxed);
        UDP_HELLO_SEEN.store(false, Ordering::Relaxed);
    }
    let hdr = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/x-pulselune-screen\r\nX-PulseLune-Source: {source_id}\r\nX-PulseLune-Caps: {caps}\r\n{udp_ctrl_hdr}Cache-Control: no-store\r\nConnection: close\r\n\r\n"
    );
    if stream.write_all(hdr.as_bytes()).is_err() {
        if is_primary { UDP_ACTIVE.store(false, Ordering::Relaxed); }
        return;
    }

    let mut tcp_tx_buf: Vec<u8> = Vec::with_capacity(64 * 1024);
    let mut ctrl_buf = [0u8; 64];
    let mut last_tcp_ka = Instant::now();
    let mut obs_on_wifi = state.obs_peer_is_wifi.load(Ordering::Relaxed);
    let mut obs_interleaved = false;
    let mut received_hello = false;
    let mut last_payload_kbps = 0u32;
    let mut obs_mtu_1392 = false;
    let mut adaptation = StreamAdaptation::default();
    let mut last_abr_eval = Instant::now();
    let mut abr_warmup_until = Instant::now() + Duration::from_secs(3);
    let mut last_feedback: Option<pulselink_proto::ReceiverFeedbackPacket> = None;
    let mut last_feedback_at: Option<Instant> = None;
    let mut last_fb_seq: Option<u32> = None;
    let mut fb_consumed = true;
    let mut last_wifi_q_eval = Instant::now();
    let mut last_ping_sent = Instant::now();
    let ping_origin = Instant::now();
    let mut last_rtt_us: u32 = 0;
    let mut win_pli_count: u64 = 0;
    let mut pli_backoff_step: u32 = 0;
    let cur_fec_k = std::cell::Cell::new(8u8);
    let obs_ctrl_addr = udp_video_port.zip(peer).map(|(p, ip)| SocketAddr::new(ip, p));
    let trace = Trace::new(my_gen, is_primary);
    let mut running = false;
    let local_drops = std::cell::Cell::new(0u64);
    let udp_bytes = std::cell::Cell::new(0u64);
    let mut local_plis = 0u64;
    let mut wlan_guard: Option<WlanStreamingGuard> = None;

    let send_udp_payload = |tx: &UdpSendWorker,
                            cam_flags: u8,
                            is_kf: bool,
                            w: u16,
                            h: u16,
                            fps: u16,
                            payload: &[u8],
                            any_wifi: bool,
                            interleaved: bool,
                            allow_1392: bool,
                            pacer: &ScreenHiResTimer|
     -> bool {
        tx.enqueue(cam_flags, is_kf, w, h, fps, cur_fec_k.get(), payload, any_wifi, interleaved, allow_1392, pacer, &trace)
            != EnqueueOutcome::Disconnected
    };

    let write_tcp_frame = |stream: &mut TcpStream, tx_buf: &mut Vec<u8>, hdr: &CamFrameHeader, body: &[u8]| -> bool {
        tx_buf.clear();
        tx_buf.extend_from_slice(&hdr.encode());
        tx_buf.extend_from_slice(body);
        trace.stage(vl::SEND);
        let sending = Instant::now();
        let ok = stream.write_all(tx_buf).is_ok();
        trace.stats.send.add(sending);
        if !ok { trace.fault("tcp_write"); }
        ok
    };

    let mut capture: Option<Capture> = None;
    let mut display_id = String::new();
    let mut heartbeat = Instant::now();
    let mut sample_start = Instant::now();
    let mut sample_frames = 0u64;
    let mut sample_bytes = 0u64;
    let mut pacing = Pacing::default();
    let mut generation = SESSION.load(Ordering::Acquire);
    let mut hw_enc: Option<crate::h264_mf::HwH264Encoder> = None;
    let mut hw_enc_size: (u32, u32, u32, u8) = (0, 0, 0, 0);
    let mut hw_enc_bps: u32 = 0;
    let mut hw_disabled = !prefer_h264 && !prefer_hevc;
    let mut hw_retry_at: Option<Instant> = None;
    let mut zc_disabled_until: Option<Instant> = None;
    let mut hevc_enc_failed = false;
    let mut zc_d3d_unsupported = false;
    let mut d3d_fallback_code: Option<String> = None;
    let mut zc_consec_fails: u32 = 0;
    let mut last_bitrate_reopen = Instant::now() - Duration::from_secs(10);
    let mut nal_buf: Vec<u8> = Vec::new();
    let mut last_pli_exec = Instant::now() - Duration::from_secs(1);
    let _com_guard = unsafe {
        let hr = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_MULTITHREADED,
        );
        hr.is_ok().then_some(ComGuard)
    };
    let mut cfg_ver_seen = u64::MAX;
    let mut studio_snapshot = state.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let mut cfg = slot_config_for(&studio_snapshot, &source_id).unwrap_or_else(|| studio_snapshot.screen.clone());
    let mut requested_cfg = cfg.clone();
    let mut sender_on_wifi = state.companion.lock().map(|c| c.detected_link_type == "wifi").unwrap_or(false);
    let mut last_meta_check = Instant::now();
    let hi_timer = ScreenHiResTimer::new();
    let mut next_frame_at = Instant::now();

    loop {
        if slots_map().lock().unwrap_or_else(|e| e.into_inner()).get(&source_id).is_none_or(|m| m.gen != my_gen) {
            break;
        }
        let cur_ver = state.config_version.load(Ordering::Acquire);
        let ver_changed = cur_ver != cfg_ver_seen;
        if ver_changed {
            cfg_ver_seen = cur_ver;
            studio_snapshot = state.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
        }
        if ver_changed || last_meta_check.elapsed() >= Duration::from_millis(250) {
            last_meta_check = Instant::now();
            sender_on_wifi = state.companion.lock().map(|c| c.detected_link_type == "wifi").unwrap_or(false);
            if !crate::server::obs_stream_authorized(&state, peer) {
                break;
            }
        }
        let any_wifi = video_wifi(&studio_snapshot.network_mode, sender_on_wifi, obs_on_wifi);
        let send_blank_now = |stream: &mut TcpStream| -> bool {
            if let Some(tx) = udp_tx.as_ref() {
                let _ = send_udp_payload(tx, CAM_FLAG_PRIVACY_MUTED, true, 0, 0, 0, &[], any_wifi, false, false, &hi_timer);
            }
            stream.write_all(&blank()).is_ok()
        };
        let Some(next_cfg) = slot_config_for(&studio_snapshot, &source_id) else {
            // Secondary slot removed or multi-source disabled -> blank both UDP+TCP immediately.
            let _ = send_blank_now(&mut stream);
            break;
        };
        let settings_changed = requested_cfg != next_cfg;
        if settings_changed {
            requested_cfg = next_cfg.clone();
            pacing = Pacing::default();
            adaptation = StreamAdaptation::default();
            last_abr_eval = Instant::now();
            abr_warmup_until = Instant::now() + Duration::from_secs(3);
            local_plis = 0;
            win_pli_count = 0;
            pli_backoff_step = 0;
            last_feedback = None;
            last_feedback_at = None;
            last_fb_seq = None;
            fb_consumed = true;
            hw_disabled = !prefer_h264 && !prefer_hevc;
            hw_retry_at = None;
            hevc_enc_failed = false;
            zc_d3d_unsupported = false;
            d3d_fallback_code = None;
            zc_consec_fails = 0;
        }
        cfg = next_cfg;
        let current = SESSION.load(Ordering::Acquire);
        if generation != current {
            generation = current;
            capture = None;
            hw_enc = None;
            pacing = Pacing::default();
            adaptation = StreamAdaptation::default();
            last_abr_eval = Instant::now();
            abr_warmup_until = Instant::now() + Duration::from_secs(3);
            local_plis = 0;
            win_pli_count = 0;
            pli_backoff_step = 0;
            last_feedback = None;
            last_feedback_at = None;
            last_fb_seq = None;
            fb_consumed = true;
            last_rtt_us = 0;
            received_hello = false;
            hevc_enc_failed = false;
            zc_d3d_unsupported = false;
            d3d_fallback_code = None;
            zc_consec_fails = 0;
            if !send_blank_now(&mut stream) {
                break;
            }
            heartbeat = Instant::now();
        }
        if !is_active() || studio_snapshot.panic_active {
            if running {
                trace.stage(vl::IDLE);
                trace.emit("paused", serde_json::json!({}));
                running = false;
            }
            // Release WLAN streaming mode when idle/stopped so OS roaming & power save behave normally!
            wlan_guard = None;
            if capture.is_some() || hw_enc.is_some() {
                capture = None;
                hw_enc = None;
                // Blank IMMEDIATELY on Stop/Panic transition (0 ms delay on UDP+TCP!).
                if !send_blank_now(&mut stream) {
                    break;
                }
                heartbeat = Instant::now();
            }
            sample_start = Instant::now();
            sample_frames = 0;
            sample_bytes = 0;
            udp_bytes.set(0);
            if heartbeat.elapsed() >= Duration::from_secs(1) {
                if !send_blank_now(&mut stream) {
                    break;
                }
                heartbeat = Instant::now();
            }
            trace.stage(vl::IDLE);
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        if !running || settings_changed {
            trace.stage(vl::OPEN);
            trace.emit("configured", serde_json::json!({
                "target_fps":cfg.fps,"max_width":cfg.max_width,"bitrate_kbps":cfg.bitrate_kbps,
                "adaptive":cfg.adaptive,"peer_h264":prefer_h264,"peer_hevc":prefer_hevc,
                "udp":udp_tx.is_some(),"wifi":any_wifi,
                "capture_kind":match cfg.source_kind {CaptureSourceKind::Display=>"display", CaptureSourceKind::Window=>"window",CaptureSourceKind::Region=>"region"},
                "requested_codec":match cfg.codec.as_str() {"h264"=>"h264","hevc"=>"hevc","jpeg"=>"jpeg",_=>"auto"}
            }));
            running = true;
        }
        // Enable active-only WLAN media streaming mode strictly while streaming over Wi-Fi!
        if any_wifi && wlan_guard.is_none() {
            wlan_guard = Some(WlanStreamingGuard::acquire());
        } else if !any_wifi && wlan_guard.is_some() {
            wlan_guard = None;
        }
        if capture.is_none() || display_id != cfg.display {
            capture = None;
            hw_enc = None;
            zc_d3d_unsupported = false;
            d3d_fallback_code = None;
            zc_consec_fails = 0;
            trace.stage(vl::OPEN);
            match Capture::open(&cfg.display) {
                Ok(c) => {
                    capture = Some(c);
                    display_id = cfg.display.clone();
                    if is_primary {
                        *error_slot().lock().unwrap_or_else(|e| e.into_inner()) = String::new();
                    }
                    if let Some(m) = slots_map().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&source_id) {
                        m.error.clear();
                    }
                }
                Err(e) => {
                    trace.fault("capture_open");
                    if !send_blank_now(&mut stream) {
                        break;
                    }
                    if is_primary {
                        FRAMES.store(0, Ordering::Relaxed);
                        if is_active() {
                            *error_slot().lock().unwrap_or_else(|e| e.into_inner()) = e.clone();
                        }
                    }
                    if let Some(m) = slots_map().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&source_id) {
                        m.error = e;
                    }
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                }
            }
        }
        let tick = Instant::now();
        trace.stats.last_acquire_us.set(0);
        if let Some(tx) = udp_tx.as_ref() {
            if tx.take_need_keyframe() {
                if let Some(enc) = hw_enc.as_mut() {
                    enc.request_keyframe();
                }
            }
            tx.flush_stats(&trace, &local_drops, &udp_bytes);
        }
        // Drain OBS PLKR/PLKS feedback (PLI keyframe request, live stats, RTT echo, BYE) non-blocking.
        if let (Some(sock), Some(expected_ip)) = (udp_ctrl_sock.as_ref(), peer) {
            if let Some(obs_addr) = obs_ctrl_addr {
                if received_hello && last_ping_sent.elapsed() >= Duration::from_millis(500) {
                    let ping = VideoCtrlPacket {
                        kind: pulselink_proto::VKIND_PING,
                        flags: 0,
                        last_frame_id: 0,
                        ts_us: (ping_origin.elapsed().as_micros() & 0xFFFF_FFFF) as u32,
                    };
                    let _ = sock.send_to(&ping.encode(), obs_addr);
                    last_ping_sent = Instant::now();
                }
            }
            let mut close_requested = false;
            for _ in 0..32 {
                match sock.recv_from(&mut ctrl_buf) {
                    Ok((n, src)) => {
                        if src.ip() != expected_ip {
                            continue;
                        }
                        if n >= pulselink_proto::VIDEO_STATS_SIZE
                            && ctrl_buf[0..4] == pulselink_proto::MAGIC_VIDEO_STATS
                        {
                            if let Some(fb) = pulselink_proto::ReceiverFeedbackPacket::decode(&ctrl_buf[..n]) {
                                // Reject duplicate/reordered PLKS packets using wrapping sequence comparison.
                                let is_fresh_seq = match last_fb_seq {
                                    None => true,
                                    Some(prev) => (fb.seq.wrapping_sub(prev) as i32) > 0 || (fb.seq < 4 && prev > 1000),
                                };
                                if (fb.flags & pulselink_proto::VSTAT_FLAG_PING_ECHO) != 0 {
                                    let now_us = (ping_origin.elapsed().as_micros() & 0xFFFF_FFFF) as u32;
                                    let rtt = now_us.wrapping_sub(fb.echo_ts_us);
                                    if rtt < 2_000_000 {
                                        last_rtt_us = rtt;
                                    }
                                }
                                if is_fresh_seq {
                                    last_fb_seq = Some(fb.seq);
                                    last_feedback = Some(fb);
                                    last_feedback_at = Some(Instant::now());
                                    fb_consumed = false;
                                }
                                if is_primary {
                                    UDP_HELLO_SEEN.store(true, Ordering::Relaxed);
                                }
                            }
                            continue;
                        }
                        if n < VIDEO_CTRL_SIZE {
                            continue;
                        }
                        if let Some(ctrl) = VideoCtrlPacket::decode(&ctrl_buf[..n]) {
                            match ctrl.kind {
                                VKIND_HELLO => {
                                    received_hello = true;
                                    obs_on_wifi = (ctrl.flags & VCTRL_FLAG_WIFI) != 0;
                                    obs_interleaved = (ctrl.flags & VCTRL_FLAG_INTERLEAVED) != 0;
                                    obs_mtu_1392 = (ctrl.flags & VCTRL_FLAG_MTU_1392) != 0;
                                    if is_primary {
                                        UDP_HELLO_SEEN.store(true, Ordering::Relaxed);
                                    }
                                }
                                pulselink_proto::VKIND_PONG => {
                                    let now_us = (ping_origin.elapsed().as_micros() & 0xFFFF_FFFF) as u32;
                                    let rtt = now_us.wrapping_sub(ctrl.ts_us);
                                    if rtt < 2_000_000 {
                                        last_rtt_us = rtt;
                                    }
                                    if is_primary {
                                        UDP_HELLO_SEEN.store(true, Ordering::Relaxed);
                                    }
                                }
                                VKIND_PLI => {
                                    if is_primary {
                                        UDP_HELLO_SEEN.store(true, Ordering::Relaxed);
                                    }
                                    let base_cd = if any_wifi { 300u64 } else { 200u64 };
                                    let pli_cd = (base_cd << pli_backoff_step.min(2)).min(if any_wifi { 1200 } else { 800 });
                                    if last_pli_exec.elapsed() >= Duration::from_millis(pli_cd) {
                                        if last_pli_exec.elapsed() > Duration::from_secs(3) {
                                            pli_backoff_step = 0;
                                        } else {
                                            pli_backoff_step = (pli_backoff_step + 1).min(2);
                                        }
                                        last_pli_exec = Instant::now();
                                        if let Some(enc) = hw_enc.as_mut() {
                                            enc.request_keyframe();
                                        }
                                        inc(&trace.stats.pli, 1);
                                        local_plis += 1;
                                        win_pli_count += 1;
                                        PLI_REQUESTS.fetch_add(1, Ordering::Relaxed);
                                    } else {
                                        inc(&trace.stats.pli_suppressed, 1);
                                    }
                                }
                                VKIND_BYE => {
                                    close_requested = true;
                                }
                                _ => {}
                            }
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                    Err(_) => break,
                }
            }
            if close_requested {
                break;
            }
        }
        let c = capture.as_mut().unwrap();
        // Refresh monitor-clipped privacy rects independently (zero DXGI factory call,
        // GPU ClearView keeps zero-copy active even when Privacy Shield or manual Masks hit!).
        c.refresh_privacy_rects(&studio_snapshot);
        let requested = cfg.quality;
        let actual = pacing.quality(&cfg);
        cfg.quality = actual;
        // Smart ABR: consume each fresh OBS `PLKS` packet EXACTLY ONCE (prevents 1 loss packet
        // from triggering 8 consecutive cuts across the 2 s freshness window!).
        let fresh_fb = last_feedback.as_ref().filter(|_| last_feedback_at.is_some_and(|t| t.elapsed() < Duration::from_secs(2)));
        let abr_interval = if fresh_fb.is_some() { Duration::from_millis(250) } else { Duration::from_millis(1500) };
        if last_abr_eval.elapsed() >= abr_interval {
            let drops = local_drops.replace(0);
            let raw_plis = std::mem::take(&mut local_plis);
            let in_warmup = Instant::now() < abr_warmup_until;
            if let Some(fb) = fresh_fb {
                if !fb_consumed {
                    fb_consumed = true;
                    if in_warmup && drops == 0 {
                        // Still let Adaptive FEC see real loss during ABR warmup without cutting bitrate scale.
                        let target_k = pulselink_proto::adaptive_fec_k(any_wifi, fb.loss_pct(), fb.burst_loss, false);
                        if target_k < adaptation.fec_k {
                            adaptation.fec_k = target_k;
                        }
                    } else {
                        adaptation.observe_feedback(cfg.adaptive, any_wifi, drops, Some(fb), Instant::now());
                    }
                } else if drops > 0 {
                    adaptation.observe_feedback(cfg.adaptive, any_wifi, drops, None, Instant::now());
                }
            } else {
                let plis = effective_abr_plis(in_warmup, drops, raw_plis);
                adaptation.observe(cfg.adaptive, drops, plis);
            }
            cur_fec_k.set(if cfg.adaptive { adaptation.fec_k } else if any_wifi { 8 } else { 16 });
            if last_wifi_q_eval.elapsed() >= Duration::from_secs(1) {
                last_wifi_q_eval = Instant::now();
                adaptation.observe_wifi_quality(
                    any_wifi && received_hello && cfg.adaptive && cfg.bitrate_kbps == 0 && cfg.fps >= 90,
                    hw_enc_bps > 0 && last_payload_kbps >= hw_enc_bps / 1_000 * 7 / 10,
                    drops, raw_plis,
                );
            }
            last_abr_eval = Instant::now();
        }
        cfg.max_width = adaptation.max_width(&cfg);
        let want_codec = select_hw_codec(
            cfg.codec.as_str(),
            cfg.max_width,
            cfg.fps,
            prefer_h264,
            prefer_hevc,
            hevc_enc_failed,
        );
        if hw_disabled && (prefer_h264 || prefer_hevc) && hw_retry_at.is_some_and(|t| Instant::now() >= t) {
            hw_disabled = false;
            hw_retry_at = None;
        }
        // Keep Display, Window AND Region 100% on GPU zero-copy (VideoProcessorSetStreamSourceRect crop!).
        let zc_crop: Option<ScreenRegion> = match cfg.source_kind {
            CaptureSourceKind::Display => None,
            CaptureSourceKind::Region => cfg.region.clone(),
            CaptureSourceKind::Window => validate_locked_window(&studio_snapshot, &cfg, &c.display).ok(),
        };
        let crop_ok = match cfg.source_kind {
            CaptureSourceKind::Display => true,
            CaptureSourceKind::Region | CaptureSourceKind::Window => zc_crop.is_some(),
        };
        let can_zero_copy = !hw_disabled
            && !zc_d3d_unsupported
            && zc_disabled_until.is_none_or(|t| Instant::now() >= t)
            && want_codec.is_some()
            && crop_ok;
        let mut emitted_zc = false;
        let mut zc_no_update = false;
        let mut idle_capture = false;
        let mut zc_failed_this_tick = false;
        if can_zero_copy {
            let mut codec = want_codec.unwrap();
            let mut is_hevc = codec == crate::h264_mf::HwCodec::Hevc;
            let mut codec_id = if is_hevc { 1u8 } else { 0u8 };
            let (in_w, in_h) = match zc_crop {
                Some(ref r) => {
                    let max_w = c.display.width.max(16);
                    let max_h = c.display.height.max(16);
                    let l = r.x.min(max_w.saturating_sub(16));
                    let t = r.y.min(max_h.saturating_sub(16));
                    let rr = r.x.saturating_add(r.w.max(16)).min(max_w).max(l + 16);
                    let bb = r.y.saturating_add(r.h.max(16)).min(max_h).max(t + 16);
                    ((rr - l) as usize, (bb - t) as usize)
                }
                None => (c.display.width as usize, c.display.height as usize),
            };
            let (dw, dh) = scaled_size(in_w, in_h, cfg.max_width as usize);
            let mut bitrate = adaptation.bitrate(&cfg, dw as u32, dh as u32, any_wifi, is_hevc);
            let mut target_key = (dw as u32, dh as u32, cfg.fps, codec_id);
            if hw_enc_size == target_key {
                let can_reopen = last_bitrate_reopen.elapsed() >= Duration::from_secs(4);
                if update_encoder_bitrate(
                    &mut hw_enc,
                    &mut hw_enc_bps,
                    bitrate,
                    settings_changed || !cfg.adaptive || adaptation.bitrate_scale == 1.0,
                    can_reopen,
                    |enc, bps| enc.set_bitrate(bps),
                ) {
                    last_bitrate_reopen = Instant::now();
                }
            }
            if hw_enc.is_none() || hw_enc_size != target_key {
                trace.stage(vl::OPEN);
                let mut open_res = crate::h264_mf::HwH264Encoder::open_with_device(
                    codec,
                    Some(c.device.clone()),
                    Some(c.context.clone()),
                    dw as u32,
                    dh as u32,
                    cfg.fps,
                    bitrate,
                );
                if open_res.is_err() && codec == crate::h264_mf::HwCodec::Hevc && prefer_h264 {
                    hevc_enc_failed = true;
                    trace.fault("hevc_unavailable");
                    set_hw_fallback_reason("HEVC HW encoder unavailable; switched to HW H.264");
                    codec = crate::h264_mf::HwCodec::H264;
                    is_hevc = false;
                    codec_id = 0;
                    bitrate = adaptation.bitrate(&cfg, dw as u32, dh as u32, any_wifi, false);
                    target_key = (dw as u32, dh as u32, cfg.fps, codec_id);
                    open_res = crate::h264_mf::HwH264Encoder::open_with_device(
                        codec,
                        Some(c.device.clone()),
                        Some(c.context.clone()),
                        dw as u32,
                        dh as u32,
                        cfg.fps,
                        bitrate,
                    );
                }
                match open_res {
                    Ok(mut enc) => {
                        enc.request_keyframe();
                        if let Some(nv_err) = enc.nvenc_failure_code() {
                            trace.emit("nvenc_fallback", serde_json::json!({
                                "codec": if is_hevc { "hevc" } else { "h264" },
                                "output_size": [dw, dh],
                                "reason": nv_err,
                                "backend": enc.backend_name(),
                            }));
                        }
                        let bound = enc.d3d_bound;
                        if bound || enc.is_async_mft() {
                            // Overlap HW encode of frame N with DXGI capture of frame N+1.
                            // Safe on sysmem fallback too because encode_bgra_strided allocates fresh MF buffers.
                            enc.set_async_pipeline(true);
                        }
                        if bound {
                            zc_consec_fails = 0;
                            d3d_fallback_code = None;
                            let aligned = enc.requested_size_aligned();
                            if aligned {
                                trace.emit("d3d_aligned16", serde_json::json!({
                                    "codec": if is_hevc { "hevc" } else { "h264" },
                                    "requested_size": [dw, dh],
                                    "encoded_size": [enc.dimensions().0, enc.dimensions().1],
                                }));
                            }
                        } else {
                            let reason = enc.d3d_failure_code().unwrap_or("unknown").to_owned();
                            zc_d3d_unsupported = true;
                            d3d_fallback_code = Some(reason.clone());
                            trace.emit("d3d_fallback", serde_json::json!({
                                "codec": if is_hevc { "hevc" } else { "h264" },
                                "output_size": [dw, dh],
                                "reason": reason,
                                "video_support": c.video_support,
                                "capture_kind": match cfg.source_kind { CaptureSourceKind::Display => "display", CaptureSourceKind::Window => "window", CaptureSourceKind::Region => "region" },
                            }));
                            set_hw_fallback_reason(format!("HW encoder not D3D11-bound ({reason}); using sysmem HW encode"));
                        }
                        hw_enc = Some(enc);
                        hw_enc_size = target_key;
                        hw_enc_bps = bitrate;
                    }
                    Err(e) => {
                        hw_enc = None;
                        trace.fault("encoder_open");
                        set_hw_fallback_reason(format!("HW encoder open failed: {e}"));
                        zc_disabled_until = Some(Instant::now() + Duration::from_secs(3));
                        zc_failed_this_tick = true;
                    }
                }
            }
            if !zc_d3d_unsupported {
            if let Some(enc) = hw_enc.as_mut() {
                // Drain pipelined outputs BEFORE blocking in AcquireNextFrame so frame N-1 ships immediately.
                let mut pre_send_failed = false;
                for _ in 0..4 {
                    trace.stage(vl::POLL);
                    match enc.poll_output(&mut nal_buf) {
                        Ok(true) if !nal_buf.is_empty() && is_active() && generation == SESSION.load(Ordering::Acquire) => {
                            let is_kf = enc.last_frame_is_keyframe()
                                || is_annexb_keyframe(enc.codec.flag_bit(), &nal_buf[..nal_buf.len().min(256)]);
                            let flags = enc.codec.flag_bit()
                                | if is_kf { pulselink_proto::CAM_FLAG_KEYFRAME } else { 0 };
                            let width = enc.dimensions().0 as u16;
                            let height = enc.dimensions().1 as u16;
                            let header = CamFrameHeader { flags, width, height, fps: cfg.fps as u16, sync_offset_ms: 0, payload_len: nal_buf.len() as u32 };
                            if let Some(tx) = udp_tx.as_ref() {
                                if !send_udp_payload(tx, header.flags, is_kf, width, height, header.fps, &nal_buf, any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer) {
                                    pre_send_failed = true;
                                    break;
                                }
                                if last_tcp_ka.elapsed() >= Duration::from_secs(1) {
                                    let ka = CamFrameHeader { flags: 0, width: 0, height: 0, fps: header.fps, sync_offset_ms: 0, payload_len: 0 };
                                    if stream.write_all(&ka.encode()).is_err() {
                                        pre_send_failed = true;
                                        break;
                                    }
                                    last_tcp_ka = Instant::now();
                                }
                            } else if !write_tcp_frame(&mut stream, &mut tcp_tx_buf, &header, &nal_buf) {
                                pre_send_failed = true;
                                break;
                            } else {
                                inc(&trace.stats.sent, 1);
                            }
                            ACTIVE_CODEC.store(if is_hevc { 3 } else { 2 }, Ordering::Relaxed);
                            inc(&trace.stats.encoded, 1);
                            if is_primary {
                                FRAMES.fetch_add(1, Ordering::Relaxed);
                                WIDTH.store(width as u32, Ordering::Relaxed);
                                HEIGHT.store(height as u32, Ordering::Relaxed);
                            }
                            sample_frames += 1;
                            sample_bytes += nal_buf.len() as u64;
                            heartbeat = Instant::now();
                        }
                        Ok(_) => break,
                        Err(e) => {
                            trace.fault("pre_poll");
                            set_hw_fallback_reason(format!("Zero-copy pre-poll error: {e}"));
                            zc_failed_this_tick = true;
                            break;
                        }
                    }
                }
                if pre_send_failed {
                    break;
                }
                if !zc_failed_this_tick {
                let acq_to = acquire_timeout_ms(cfg.fps);
                match c.frame_zero_copy(&studio_snapshot, &cfg, acq_to, zc_crop.as_ref(), enc, &mut nal_buf, &trace) {
                    Ok(FrameResult::Frame(width, height)) => {
                        emitted_zc = true;
                        zc_consec_fails = 0;
                        if !hw_fallback_reason().is_empty() {
                            set_hw_fallback_reason("");
                        }
                        cfg.quality = requested;
                        if is_active() && generation == SESSION.load(Ordering::Acquire) {
                            let sent_len = nal_buf.len();
                            let is_kf = enc.last_frame_is_keyframe()
                                || is_annexb_keyframe(enc.codec.flag_bit(), &nal_buf[..nal_buf.len().min(256)]);
                            let flags = enc.codec.flag_bit()
                                | if is_kf { pulselink_proto::CAM_FLAG_KEYFRAME } else { 0 };
                            let header = CamFrameHeader {
                                flags,
                                width,
                                height,
                                fps: cfg.fps as u16,
                                sync_offset_ms: 0,
                                payload_len: sent_len as u32,
                            };
                            if let Some(tx) = udp_tx.as_ref() {
                                if !send_udp_payload(tx, header.flags, is_kf, width, height, header.fps, &nal_buf, any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer) {
                                    break;
                                }
                                if last_tcp_ka.elapsed() >= Duration::from_secs(1) {
                                    let ka = CamFrameHeader { flags: 0, width: 0, height: 0, fps: header.fps, sync_offset_ms: 0, payload_len: 0 };
                                    if stream.write_all(&ka.encode()).is_err() { break; }
                                    last_tcp_ka = Instant::now();
                                }
                            } else if !write_tcp_frame(&mut stream, &mut tcp_tx_buf, &header, &nal_buf) {
                                break;
                            } else {
                                inc(&trace.stats.sent, 1);
                            }
                            ACTIVE_CODEC.store(if is_hevc { 3 } else { 2 }, Ordering::Relaxed);
                            inc(&trace.stats.encoded, 1);
                            let proc_dur = tick.elapsed().saturating_sub(Duration::from_micros(trace.stats.last_acquire_us.get()));
                            pacing.observe(&cfg, proc_dur);
                            if is_primary {
                                QUALITY.store(actual as u32, Ordering::Relaxed);
                                FRAMES.fetch_add(1, Ordering::Relaxed);
                                WIDTH.store(width as u32, Ordering::Relaxed);
                                HEIGHT.store(height as u32, Ordering::Relaxed);
                            }
                            if let Some(m) = slots_map().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&source_id) {
                                m.frames += 1;
                                m.width = width as u32;
                                m.height = height as u32;
                                m.error.clear();
                            }
                            sample_frames += 1;
                            sample_bytes += sent_len as u64;
                            heartbeat = Instant::now();
                        }
                    }
                    Ok(result @ (FrameResult::NoDesktopUpdate | FrameResult::EncPending)) => {
                        idle_capture = matches!(result, FrameResult::NoDesktopUpdate);
                        zc_no_update = true;
                        // Drain ALL ready encoded outputs on idle/pending ticks so zero frames strand in MFT FIFO!
                        let mut drained_any = false;
                        let mut idle_send_failed = false;
                        for _ in 0..4 {
                            let got_output = match enc.poll_output(&mut nal_buf) {
                                Ok(got) => got,
                                Err(e) => {
                                    trace.fault("poll_output");
                                    set_hw_fallback_reason(format!("Zero-copy poll_output error: {e}"));
                                    zc_failed_this_tick = true;
                                    zc_no_update = false;
                                    break;
                                }
                            };
                            if got_output {
                                if !nal_buf.is_empty() && is_active() && generation == SESSION.load(Ordering::Acquire) {
                                    let is_kf = enc.last_frame_is_keyframe()
                                        || is_annexb_keyframe(enc.codec.flag_bit(), &nal_buf[..nal_buf.len().min(256)]);
                                    let flags = enc.codec.flag_bit()
                                        | if is_kf { pulselink_proto::CAM_FLAG_KEYFRAME } else { 0 };
                                    let width = enc.dimensions().0 as u16;
                                    let height = enc.dimensions().1 as u16;
                                    let header = CamFrameHeader { flags, width, height, fps: cfg.fps as u16, sync_offset_ms: 0, payload_len: nal_buf.len() as u32 };
                                    if let Some(tx) = udp_tx.as_ref() {
                                        if !send_udp_payload(tx, header.flags, is_kf, width, height, header.fps, &nal_buf, any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer) {
                                            idle_send_failed = true;
                                            break;
                                        }
                                        if last_tcp_ka.elapsed() >= Duration::from_secs(1) {
                                            let ka = CamFrameHeader { flags: 0, width: 0, height: 0, fps: header.fps, sync_offset_ms: 0, payload_len: 0 };
                                            if stream.write_all(&ka.encode()).is_err() { idle_send_failed = true; break; }
                                            last_tcp_ka = Instant::now();
                                        }
                                    } else if !write_tcp_frame(&mut stream, &mut tcp_tx_buf, &header, &nal_buf) {
                                        idle_send_failed = true;
                                        break;
                                    } else {
                                        inc(&trace.stats.sent, 1);
                                    }
                                    inc(&trace.stats.encoded, 1);
                                    if is_primary {
                                        FRAMES.fetch_add(1, Ordering::Relaxed);
                                        WIDTH.store(width as u32, Ordering::Relaxed);
                                        HEIGHT.store(height as u32, Ordering::Relaxed);
                                    }
                                    sample_frames += 1;
                                    sample_bytes += nal_buf.len() as u64;
                                    heartbeat = Instant::now();
                                    drained_any = true;
                                }
                            } else {
                                break;
                            }
                        }
                        if idle_send_failed {
                            break;
                        }
                        if !drained_any && heartbeat.elapsed() >= Duration::from_millis(800) {
                            if let Some(tx) = udp_tx.as_ref() {
                                let _ = send_udp_payload(tx, 0, false, 0, 0, cfg.fps as u16, &[], any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer);
                            }
                            let ka = CamFrameHeader { flags: 0, width: 0, height: 0, fps: cfg.fps as u16, sync_offset_ms: 0, payload_len: 0 };
                            if stream.write_all(&ka.encode()).is_err() { break; }
                            heartbeat = Instant::now();
                        }
                    }
                    Err(e) => {
                        if is_capture_device_error(&e) {
                            capture = None;
                            hw_enc = None;
                            trace.fault("dxgi_reset");
                            set_hw_fallback_reason(format!("DXGI capture reset: {e}"));
                            std::thread::sleep(Duration::from_millis(40));
                            continue;
                        }
                        // Drop D3D-bound encoder cleanly; retry zero-copy or drop HEVC->H.264 before sysmem HW fallback.
                        hw_enc = None;
                        zc_consec_fails = zc_consec_fails.saturating_add(1);
                        trace.fault("encoder_reset");
                        set_hw_fallback_reason(format!("Zero-copy encode reset ({zc_consec_fails}): {e}"));
                        if codec == crate::h264_mf::HwCodec::Hevc && prefer_h264 && zc_consec_fails >= 2 {
                            hevc_enc_failed = true;
                            zc_consec_fails = 0;
                            continue;
                        }
                        if zc_consec_fails < 3 {
                            continue;
                        }
                        zc_disabled_until = Some(Instant::now() + Duration::from_secs(5));
                    }
                }
                }
            }
            }
        }
        if zc_failed_this_tick {
            hw_enc = None;
            zc_disabled_until = Some(Instant::now() + Duration::from_secs(2));
        }
        if !emitted_zc && !zc_no_update {
        let need_jpeg = hw_disabled || want_codec.is_none();
        // Pre-poll pipelined async sysmem HW outputs before blocking in AcquireNextFrame.
        if !need_jpeg {
            if let Some(enc) = hw_enc.as_mut() {
                let mut pre_send_failed = false;
                for _ in 0..4 {
                    trace.stage(vl::POLL);
                    match enc.poll_output(&mut nal_buf) {
                        Ok(true) if !nal_buf.is_empty() && is_active() && generation == SESSION.load(Ordering::Acquire) => {
                            let is_kf = enc.last_frame_is_keyframe()
                                || is_annexb_keyframe(enc.codec.flag_bit(), &nal_buf[..nal_buf.len().min(256)]);
                            let flags = enc.codec.flag_bit()
                                | if is_kf { pulselink_proto::CAM_FLAG_KEYFRAME } else { 0 };
                            let width = enc.dimensions().0 as u16;
                            let height = enc.dimensions().1 as u16;
                            let header = CamFrameHeader { flags, width, height, fps: cfg.fps as u16, sync_offset_ms: 0, payload_len: nal_buf.len() as u32 };
                            if let Some(tx) = udp_tx.as_ref() {
                                if !send_udp_payload(tx, header.flags, is_kf, width, height, header.fps, &nal_buf, any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer) {
                                    pre_send_failed = true;
                                    break;
                                }
                                if last_tcp_ka.elapsed() >= Duration::from_secs(1) {
                                    let ka = CamFrameHeader { flags: 0, width: 0, height: 0, fps: header.fps, sync_offset_ms: 0, payload_len: 0 };
                                    if stream.write_all(&ka.encode()).is_err() {
                                        pre_send_failed = true;
                                        break;
                                    }
                                    last_tcp_ka = Instant::now();
                                }
                            } else if !write_tcp_frame(&mut stream, &mut tcp_tx_buf, &header, &nal_buf) {
                                pre_send_failed = true;
                                break;
                            } else {
                                inc(&trace.stats.sent, 1);
                            }
                            inc(&trace.stats.encoded, 1);
                            ACTIVE_CODEC.store(if enc.codec == crate::h264_mf::HwCodec::Hevc { 4 } else { 1 }, Ordering::Relaxed);
                            if is_primary {
                                FRAMES.fetch_add(1, Ordering::Relaxed);
                                WIDTH.store(width as u32, Ordering::Relaxed);
                                HEIGHT.store(height as u32, Ordering::Relaxed);
                            }
                            sample_frames += 1;
                            sample_bytes += nal_buf.len() as u64;
                            heartbeat = Instant::now();
                        }
                        Ok(_) => break,
                        Err(e) => {
                            trace.fault("sysmem_pre_poll");
                            set_hw_fallback_reason(format!("Sysmem HW pre-poll error: {e}"));
                            hw_enc = None;
                            break;
                        }
                    }
                }
                if pre_send_failed {
                    break;
                }
            }
        }
        let acq_to = acquire_timeout_ms(cfg.fps);
        let mut direct_res: Option<Result<bool, String>> = None;
        let result = if !need_jpeg && hw_enc.is_some() {
            let mut direct_slot = Some((hw_enc.as_mut().unwrap(), &mut nal_buf, &mut direct_res));
            c.frame_inner(&studio_snapshot, &cfg, acq_to, false, Some(&trace), &mut direct_slot)
        } else {
            c.frame(&studio_snapshot, &cfg, acq_to, need_jpeg, Some(&trace))
        };
        cfg.quality = requested;
        match result {
            Ok(Some((width, height))) => {
                if !is_active() || generation != SESSION.load(Ordering::Acquire) {
                    continue;
                }
                let mut sent_flags = 0u8;
                let mut sent_is_kf = true;
                let mut sent_len = c.jpeg.len();
                let mut used_hw = false;
                if !hw_disabled && want_codec.is_some() {
                    let codec = want_codec.unwrap();
                    let codec_id = if codec == crate::h264_mf::HwCodec::Hevc { 1u8 } else { 0u8 };
                    let bitrate = adaptation.bitrate(&cfg, width as u32, height as u32, any_wifi, codec == crate::h264_mf::HwCodec::Hevc);
                    let target_key = (width as u32, height as u32, cfg.fps, codec_id);
                    if hw_enc_size == target_key {
                        let can_reopen = last_bitrate_reopen.elapsed() >= Duration::from_secs(4);
                        if update_encoder_bitrate(
                            &mut hw_enc,
                            &mut hw_enc_bps,
                            bitrate,
                            settings_changed || !cfg.adaptive || adaptation.bitrate_scale == 1.0,
                            can_reopen,
                            |enc, bps| enc.set_bitrate(bps),
                        ) {
                            last_bitrate_reopen = Instant::now();
                        }
                    }
                    if direct_res.is_none() && (hw_enc.is_none() || hw_enc_size != target_key) {
                        match crate::h264_mf::HwH264Encoder::open_with_device(
                            codec,
                            Some(c.device.clone()),
                            Some(c.context.clone()),
                            width as u32,
                            height as u32,
                            cfg.fps,
                            bitrate,
                        ) {
                            Ok(mut enc) => {
                                enc.request_keyframe();
                                if enc.is_async_mft() {
                                    enc.set_async_pipeline(true);
                                }
                                let _ = enc.dimensions();
                                if !enc.d3d_bound {
                                    if let Some(reason) = enc.d3d_failure_code() {
                                        d3d_fallback_code = Some(reason.to_owned());
                                    }
                                }
                                hw_enc = Some(enc);
                                hw_enc_size = target_key;
                                hw_enc_bps = bitrate;
                            }
                            Err(e) => {
                                hw_enc = None;
                                if codec == crate::h264_mf::HwCodec::Hevc && prefer_h264 {
                                    hevc_enc_failed = true;
                                    set_hw_fallback_reason("HEVC sysmem HW open failed; switched to H.264");
                                } else {
                                    hw_disabled = true;
                                    hw_retry_at = Some(Instant::now() + Duration::from_secs(5));
                                    trace.fault("jpeg_fallback");
                                    set_hw_fallback_reason(format!("HW encoder unavailable (JPEG fallback): {e}"));
                                    ACTIVE_CODEC.store(0, Ordering::Relaxed);
                                }
                            }
                        }
                    }
                    if let Some(enc) = hw_enc.as_mut() {
                        let enc_result = if let Some(r) = direct_res.take() {
                            r
                        } else {
                            trace.stage(vl::ENCODE);
                            let start = Instant::now();
                            let r = enc.encode_bgra(&c.pixels, &mut nal_buf);
                            trace.stats.encode.add(start);
                            r
                        };
                        match enc_result {
                            Ok(true) if !nal_buf.is_empty() => {
                                sent_is_kf = enc.last_frame_is_keyframe()
                                    || is_annexb_keyframe(enc.codec.flag_bit(), &nal_buf[..nal_buf.len().min(256)]);
                                sent_flags = enc.codec.flag_bit()
                                    | if sent_is_kf { pulselink_proto::CAM_FLAG_KEYFRAME } else { 0 };
                                sent_len = nal_buf.len();
                                used_hw = true;
                                ACTIVE_CODEC.store(if codec == crate::h264_mf::HwCodec::Hevc { 4 } else { 1 }, Ordering::Relaxed);
                            }
                            Ok(_) => {
                                inc(&trace.stats.pending, 1);
                            }
                            Err(e) => {
                                hw_enc = None;
                                trace.fault("encode_bgra");
                                set_hw_fallback_reason(format!("HW encode_bgra error: {e}"));
                                if codec == crate::h264_mf::HwCodec::Hevc && prefer_h264 {
                                    hevc_enc_failed = true;
                                } else {
                                    hw_disabled = true;
                                    hw_retry_at = Some(Instant::now() + Duration::from_secs(3));
                                    ACTIVE_CODEC.store(0, Ordering::Relaxed);
                                }
                            }
                        }
                    }
                } else {
                    ACTIVE_CODEC.store(0, Ordering::Relaxed);
                }
                if used_hw || need_jpeg {
                    let payload: &[u8] = if used_hw { &nal_buf } else { &c.jpeg };
                    let header = CamFrameHeader {
                        flags: sent_flags,
                        width,
                        height,
                        fps: cfg.fps as u16,
                        sync_offset_ms: 0,
                        payload_len: sent_len as u32,
                    };
                    if let Some(tx) = udp_tx.as_ref() {
                        if !send_udp_payload(tx, header.flags, sent_is_kf, width, height, header.fps, payload, any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer) {
                            break;
                        }
                        if last_tcp_ka.elapsed() >= Duration::from_secs(1) {
                            let ka = CamFrameHeader { flags: 0, width: 0, height: 0, fps: header.fps, sync_offset_ms: 0, payload_len: 0 };
                            if stream.write_all(&ka.encode()).is_err() { break; }
                            last_tcp_ka = Instant::now();
                        }
                    } else if !write_tcp_frame(&mut stream, &mut tcp_tx_buf, &header, payload) {
                        break;
                    } else {
                        inc(&trace.stats.sent, 1);
                    }
                    let proc_dur = tick.elapsed().saturating_sub(Duration::from_micros(trace.stats.last_acquire_us.get()));
                    pacing.observe(&cfg, proc_dur);
                    inc(&trace.stats.encoded, 1);
                    if is_primary {
                        QUALITY.store(actual as u32, Ordering::Relaxed);
                        FRAMES.fetch_add(1, Ordering::Relaxed);
                        WIDTH.store(width as u32, Ordering::Relaxed);
                        HEIGHT.store(height as u32, Ordering::Relaxed);
                    }
                    if let Some(m) = slots_map().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&source_id) {
                        m.frames += 1;
                        m.width = width as u32;
                        m.height = height as u32;
                        m.error.clear();
                    }
                    sample_frames += 1;
                    sample_bytes += sent_len as u64;
                    heartbeat = Instant::now();
                }
            }
            Ok(None) => {
                idle_capture = true;
                if let Some(enc) = hw_enc.as_mut() {
                    if !hw_disabled && want_codec.is_some() {
                        let mut poll_send_failed = false;
                        for _ in 0..4 {
                            match enc.poll_output(&mut nal_buf) {
                                Ok(true) if !nal_buf.is_empty() && is_active() && generation == SESSION.load(Ordering::Acquire) => {
                                    let is_kf = enc.last_frame_is_keyframe()
                                        || is_annexb_keyframe(enc.codec.flag_bit(), &nal_buf[..nal_buf.len().min(256)]);
                                    let flags = enc.codec.flag_bit()
                                        | if is_kf { pulselink_proto::CAM_FLAG_KEYFRAME } else { 0 };
                                    let width = enc.dimensions().0 as u16;
                                    let height = enc.dimensions().1 as u16;
                                    let header = CamFrameHeader { flags, width, height, fps: cfg.fps as u16, sync_offset_ms: 0, payload_len: nal_buf.len() as u32 };
                                    if let Some(tx) = udp_tx.as_ref() {
                                        if !send_udp_payload(tx, header.flags, is_kf, width, height, header.fps, &nal_buf, any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer) {
                                            poll_send_failed = true;
                                            break;
                                        }
                                        if last_tcp_ka.elapsed() >= Duration::from_secs(1) {
                                            let ka = CamFrameHeader { flags: 0, width: 0, height: 0, fps: header.fps, sync_offset_ms: 0, payload_len: 0 };
                                            if stream.write_all(&ka.encode()).is_err() { poll_send_failed = true; break; }
                                            last_tcp_ka = Instant::now();
                                        }
                                    } else if !write_tcp_frame(&mut stream, &mut tcp_tx_buf, &header, &nal_buf) {
                                        poll_send_failed = true;
                                        break;
                                    } else {
                                        inc(&trace.stats.sent, 1);
                                    }
                                    inc(&trace.stats.encoded, 1);
                                    ACTIVE_CODEC.store(if enc.codec == crate::h264_mf::HwCodec::Hevc { 4 } else { 1 }, Ordering::Relaxed);
                                    if is_primary {
                                        FRAMES.fetch_add(1, Ordering::Relaxed);
                                        WIDTH.store(width as u32, Ordering::Relaxed);
                                        HEIGHT.store(height as u32, Ordering::Relaxed);
                                    }
                                    sample_frames += 1;
                                    sample_bytes += nal_buf.len() as u64;
                                    heartbeat = Instant::now();
                                }
                                Ok(_) => break,
                                Err(e) => {
                                    trace.fault("sysmem_poll");
                                    set_hw_fallback_reason(format!("Sysmem HW poll error: {e}"));
                                    hw_enc = None;
                                    break;
                                }
                            }
                        }
                        if poll_send_failed {
                            break;
                        }
                    }
                }
                if heartbeat.elapsed() >= Duration::from_millis(800) {
                    if let Some(tx) = udp_tx.as_ref() {
                        let _ = send_udp_payload(tx, 0, false, 0, 0, cfg.fps as u16, &[], any_wifi, obs_interleaved, obs_mtu_1392, &hi_timer);
                    }
                    let heartbeat_packet = CamFrameHeader {
                        flags: 0,
                        width: 0,
                        height: 0,
                        fps: cfg.fps as u16,
                        sync_offset_ms: 0,
                        payload_len: 0,
                    };
                    if stream.write_all(&heartbeat_packet.encode()).is_err() {
                        break;
                    }
                    heartbeat = Instant::now();
                }
            }
            Err(e) => {
                trace.fault("capture_read");
                if !send_blank_now(&mut stream) {
                    break;
                }
                if is_primary {
                    FRAMES.store(0, Ordering::Relaxed);
                    if is_active() {
                        *error_slot().lock().unwrap_or_else(|e| e.into_inner()) = e.clone();
                    }
                }
                if let Some(m) = slots_map().lock().unwrap_or_else(|e| e.into_inner()).get_mut(&source_id) {
                    m.error = e;
                }
                capture = None;
                hw_enc = None;
                std::thread::sleep(Duration::from_millis(80));
            }
        }
        }
        cfg.quality = requested;
        let tick_elapsed = tick.elapsed();
        let acq_dur = Duration::from_micros(trace.stats.last_acquire_us.get());
        let proc_dur = tick_elapsed.saturating_sub(acq_dur);
        trace.stats.work.add_us(tick_elapsed.as_micros() as u64);
        if !idle_capture {
            trace.stats.processing.add_us(proc_dur.as_micros() as u64);
            // Measure over_budget strictly on active Sender processing time (exclude blocking DXGI wait
            // so a 60 FPS source inside a 120 FPS capture loop does not report false over-budget spikes).
            if proc_dur.as_secs_f64() * cfg.fps as f64 > 1.0 {
                inc(&trace.stats.late, 1);
            }
        }
        let elapsed = sample_start.elapsed().as_secs_f64();
        if elapsed >= 1.0 {
            if let Some(tx) = udp_tx.as_ref() {
                tx.flush_stats(&trace, &local_drops, &udp_bytes);
            }
            let fps_x10 = (sample_frames as f64 * 10.0 / elapsed) as u32;
            let kbps = (sample_bytes as f64 * 8.0 / 1000.0 / elapsed) as u32;
            last_payload_kbps = kbps;
            if is_primary {
                FPS_X10.store(fps_x10, Ordering::Relaxed);
                UDP_KBPS.store((udp_bytes.get() as f64 * 0.008 / elapsed) as u32, Ordering::Relaxed);
                KBPS.store(kbps, Ordering::Relaxed);
            }
            let (percent, step, reason) = adaptation.telemetry(cfg.adaptive);
            let codec = if hw_enc.is_none() { "jpeg" } else if hw_enc_size.3 == 1 { "hevc" } else { "h264" };
            let encoder_backend = hw_enc.as_ref().map(|e| e.backend_name()).unwrap_or("jpeg");
            let dims = slots_map().lock().unwrap_or_else(|e| e.into_inner())
                .get(&source_id).map(|m| [m.width,m.height]);
            let gpu_path = can_zero_copy && hw_enc.is_some() && !zc_d3d_unsupported;
            let udp_kbps_now = (udp_bytes.get() as f64 * 0.008 / elapsed) as u32;
            let active_fec_k = cur_fec_k.get();
            if is_primary {
                let cap_mbps = {
                    let m = crate::net_bench::measured_capacity_bps() as f32 / 1_000_000.0;
                    if m > 0.0 { m } else if any_wifi { 24.0 } else { 60.0 }
                };
                let fb_ref = last_feedback.as_ref().filter(|_| last_feedback_at.is_some_and(|t| t.elapsed() < Duration::from_secs(2)));
                let loss_pct = fb_ref.map(|f| f.loss_pct()).unwrap_or(0.0);
                let qdelay_ms = fb_ref.map(|f| f.decode_queue_delay_us as f32 / 1000.0).unwrap_or(0.0);
                let used_mbps = udp_kbps_now as f32 / 1000.0;
                let fec_kbps = udp_kbps_now.saturating_sub(kbps);
                let audio_kbps = if any_wifi { 2500 } else { 2500 };
                let used_total_mbps = used_mbps + audio_kbps as f32 / 1000.0;
                let status = crate::net_bench::classify_network_status(used_total_mbps, cap_mbps, loss_pct, qdelay_ms, 0);
                crate::net_bench::push_net_sample(crate::net_bench::NetSample {
                    ts_ms: crate::net_bench::now_unix_ms(),
                    status,
                    reason: reason.to_string(),
                    capacity_mbps: cap_mbps,
                    used_mbps: used_total_mbps,
                    video_kbps: kbps,
                    fec_kbps,
                    audio_kbps,
                    headroom_mbps: (cap_mbps - used_total_mbps).max(0.0),
                    fec_k: active_fec_k,
                    fec_overhead_pct: if kbps > 0 { (fec_kbps as f32 / kbps as f32) * 100.0 } else { 0.0 },
                    loss_pct,
                    burst_loss: fb_ref.map(|f| f.burst_loss).unwrap_or(0),
                    ooo_packets: fb_ref.map(|f| f.ooo_packets).unwrap_or(0),
                    rtt_ms: last_rtt_us as f32 / 1000.0,
                    jitter_ms: fb_ref.map(|f| f.jitter_us as f32 / 1000.0).unwrap_or(0.0),
                    rx_fps: fb_ref.map(|f| f.rx_fps_x10 as f32 / 10.0).unwrap_or(0.0),
                    decode_fps: fb_ref.map(|f| f.decode_fps_x10 as f32 / 10.0).unwrap_or(0.0),
                    queue_delay_ms: qdelay_ms,
                    fec_recovered: fb_ref.map(|f| f.fec_recovered).unwrap_or(0),
                    fec_unrecoverable: fb_ref.map(|f| f.fec_unrecoverable).unwrap_or(0),
                    incomplete_frames: fb_ref.map(|f| f.incomplete_frames).unwrap_or(0),
                    pli_count: std::mem::take(&mut win_pli_count),
                    pli_reason: fb_ref.map(|f| pulselink_proto::pli_reason_name(f.pli_reason)).unwrap_or("none"),
                });
            }
            let mut row = serde_json::json!({
                "window_ms":(elapsed*1000.0) as u64,"target_fps":cfg.fps,"fps":fps_x10 as f64/10.0,
                "monitor_hz":capture.as_ref().map(|cap| cap.display.refresh_hz).unwrap_or(0),
                "frames":sample_frames,"output_size":dims,"width_limit":cfg.max_width,
                "codec":codec,"encoder_backend":encoder_backend,"gpu_path":gpu_path,
                "encoder_target_kbps":if hw_enc.is_some(){hw_enc_bps/1000}else{0},
                "payload_kbps":kbps,"udp_kbps":udp_kbps_now,
                "udp":udp_tx.is_some(),"wifi":any_wifi,"fec_group":active_fec_k,
                "rtt_ms":last_rtt_us as f32 / 1000.0,
                "abr_percent":percent,"resolution_step":step,"adaptation":reason,
                "wifi_quality_steps":adaptation.wifi_quality_windows / 6
            });
            if !gpu_path && hw_enc.is_some() {
                if let Some(ref code) = d3d_fallback_code {
                    row["d3d_fallback"] = serde_json::json!(code);
                }
            }
            trace.sample(row);
            if let Some(m) = slots_map().lock().unwrap().get_mut(&source_id) {
                m.fps = fps_x10 as f32 / 10.0;
                m.kbps = kbps;
                let (bitrate_percent, resolution_step, reason) = adaptation.telemetry(cfg.adaptive);
                m.bitrate_percent = bitrate_percent;
                m.resolution_step = resolution_step;
                m.reason = reason;
            }
            sample_start = Instant::now();
            sample_frames = 0;
            sample_bytes = 0;
            udp_bytes.set(0);
        }
        let frame_dur = Duration::from_secs_f64(1.0 / cfg.fps.max(1) as f64);
        let now = Instant::now();
        next_frame_at = capture_deadline(next_frame_at, now, frame_dur, !idle_capture);
        if next_frame_at > now {
            hi_timer.wait_until(next_frame_at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PrivacyMask;
    #[test]
    fn udp_send_worker_sends_loopback_and_shuts_down_cleanly() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let dest = rx.local_addr().unwrap();
        let tx_sock = UdpSocket::bind("127.0.0.1:0").unwrap();
        tx_sock.set_nonblocking(true).unwrap();
        let worker = UdpSendWorker::spawn(tx_sock, dest).unwrap();
        let pacer = ScreenHiResTimer::new();
        let trace = Trace::new(9999, false);
        let payload = vec![0xABu8; 2048];
        assert_eq!(
            worker.enqueue(CAM_FLAG_H264, true, 1920, 1080, 60, 8, &payload, false, false, false, &pacer, &trace),
            EnqueueOutcome::Enqueued
        );
        let mut buf = [0u8; 2048];
        let (n, _) = rx.recv_from(&mut buf).unwrap();
        assert!(n > 0);
        drop(worker);
    }

    #[test]
    fn configured_transport_and_async_capture_cadence() {
        assert!(video_wifi("wifi", false, false));
        assert!(video_wifi("auto", false, true));
        assert!(!video_wifi("lan", true, true));
        for fps in [60, 120] {
            let period = Duration::from_secs_f64(1.0 / fps as f64);
            let start = Instant::now();
            let mut at = start;
            for _ in 0..fps {
                at = capture_deadline(at, at + Duration::from_millis(2), period, true);
            }
            assert!(at.duration_since(start).abs_diff(Duration::from_secs(1)) < Duration::from_micros(1));
            // Early idle/cursor wake at `at` waits one full slot `at + period` (prevents spin loop).
            assert_eq!(capture_deadline(at, at, period, false), at + period);
            assert_eq!(capture_deadline(start, at, period, true), at);
        }
    }

    #[test]
    fn cadence_recovers_small_overruns_without_catch_up_bursts() {
        let start = Instant::now();
        let period = Duration::from_secs_f64(1.0 / 120.0);
        let mut deadline = start;
        for _ in 0..60 {
            let late = deadline + period + Duration::from_millis(1);
            deadline = capture_deadline(deadline, late, period, true);
            assert!(deadline <= late);
            deadline = capture_deadline(deadline, late + Duration::from_millis(2), period, true);
        }
        assert_eq!(deadline, start + period * 120);
        let stall = deadline + period + period / 2;
        assert_eq!(capture_deadline(deadline, stall, period, true), stall - period / 4);
        assert_eq!(capture_deadline(deadline, stall, period, false), stall);
    }

    #[test]
    fn acquire_timeout_reserves_encode_headroom() {
        assert_eq!(acquire_timeout_ms(120), 6);
        assert_eq!(acquire_timeout_ms(90), 9);
        assert_eq!(acquire_timeout_ms(60), 14);
        assert_eq!(acquire_timeout_ms(30), 14);
        assert_eq!(acquire_timeout_ms(240), 4);
    }

    #[test]
    fn wifi_pacing_breaks_pframe_microbursts_and_ignores_startup_pli() {
        assert_eq!(udp_pace_plan(true, false, 8, 120), None);
        let p = udp_pace_plan(true, false, 16, 120).expect("16-shard Wi-Fi P-frame should pace");
        assert_eq!(p.0, 4);
        assert!((80..=220).contains(&p.1));
        let kf = udp_pace_plan(true, true, 60, 120).expect("60-shard Wi-Fi IDR should pace");
        assert_eq!(kf.0, 4);
        assert!((150..=450).contains(&kf.1));
        assert_eq!(udp_pace_plan(false, false, 24, 120), None);
        assert!(udp_pace_plan(false, false, 32, 120).is_some());
        assert!(udp_pace_plan(false, true, 60, 120).is_some());
        assert_eq!(effective_abr_plis(true, 0, 2), 0);
        assert_eq!(effective_abr_plis(true, 1, 2), 2);
        assert_eq!(effective_abr_plis(false, 0, 2), 2);
    }

    #[test]
    fn smart_abr_ignores_isolated_pli_and_recovers_within_5_seconds() {
        let mut a = StreamAdaptation::default();
        let t0 = Instant::now();
        // Decoder-error PLI or isolated PLI with 0% loss MUST NOT cut bitrate.
        let dec_err_fb = pulselink_proto::ReceiverFeedbackPacket {
            pli_reason: pulselink_proto::PLI_REASON_DECODER_ERROR,
            fec_unrecoverable: 1,
            loss_ppm: 0,
            ..Default::default()
        };
        a.observe_feedback(true, true, 0, Some(&dec_err_fb), t0);
        assert_eq!(a.bitrate_scale, 1.0);

        // Genuine packet loss cuts bitrate and lowers FEC k.
        let loss_fb = pulselink_proto::ReceiverFeedbackPacket {
            pli_reason: pulselink_proto::PLI_REASON_SHARD_LOSS,
            loss_ppm: 25_000, // 2.5%
            burst_loss: 3,
            fec_unrecoverable: 1,
            ..Default::default()
        };
        a.observe_feedback(true, true, 0, Some(&loss_fb), t0);
        a.observe_feedback(true, true, 0, Some(&loss_fb), t0 + Duration::from_millis(250));
        assert!(a.bitrate_scale < 0.80);
        assert_eq!(a.fec_k, 4);

        // Clean link after drop: recovers back to 1.0 within <= 5 seconds of 250 ms feedback windows!
        let clean_fb = pulselink_proto::ReceiverFeedbackPacket {
            loss_ppm: 0,
            jitter_us: 3_000,
            decode_queue_delay_us: 5_000,
            ..Default::default()
        };
        let mut recovered_ms = 0u64;
        for step in 1..=28 {
            let now = t0 + Duration::from_millis(250 + step * 250);
            a.observe_feedback(true, true, 0, Some(&clean_fb), now);
            if a.bitrate_scale >= 1.0 && recovered_ms == 0 {
                recovered_ms = step * 250;
            }
        }
        assert!(recovered_ms > 0 && recovered_ms <= 5000, "recovery took {recovered_ms} ms");
        assert_eq!(a.fec_k, 8, "FEC k should relax after sustained clean link");
    }

    #[test]
    fn network_impairment_matrix_fec_and_pacing() {
        // Deterministic PRNG impairment matrix: 1080p60/120 @ 10/15/20/25/30/40 Mbps,
        // loss 0/0.5/1/3/5%, jitter 2/5/10/20 ms, BW caps 10/20/30/50 Mbps.
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next_u32 = || -> u32 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed >> 16) as u32
        };

        let mut shards: Vec<Vec<u8>> = Vec::new();
        let mut out: Vec<u8> = Vec::new();
        let mut recovered_total = 0u64;
        let mut scenarios_checked = 0u32;

        for &fps in &[60u16, 120u16] {
            for &mbps in &[10u32, 15, 20, 25, 30, 40] {
                let frame_bytes = ((mbps as usize * 1_000_000) / 8 / fps as usize).max(4000);
                let payload: Vec<u8> = (0..frame_bytes).map(|i| (i * 37 + 13) as u8).collect();
                for &loss_ppm in &[0u32, 5_000, 10_000, 30_000, 50_000] {
                    let fec_k = pulselink_proto::adaptive_fec_k(true, loss_ppm as f32 / 10_000.0, if loss_ppm >= 30_000 { 2 } else { 0 }, false);
                    let mut asm = pulselink_proto::UdpVideoFecAssembler::new();
                    let mut completed = 0u32;
                    for fid in 1..=20u32 {
                        let n = pulselink_proto::encode_video_fec_shards_ex(
                            fid,
                            pulselink_proto::VSHARD_FLAG_H264,
                            1920,
                            1080,
                            fps,
                            fec_k,
                            pulselink_proto::VIDEO_SHARD_MAX_PAYLOAD,
                            true,
                            &payload,
                            &mut shards,
                        );
                        assert!(udp_pace_plan(true, false, n, fps).is_some() || n <= 8);
                        for s in &shards[..n] {
                            let roll = next_u32() % 1_000_000;
                            if roll < loss_ppm {
                                continue;
                            }
                            if asm.push_shard(s, &mut out).is_some() {
                                completed += 1;
                            }
                        }
                    }
                    recovered_total += asm.shards_recovered;
                    scenarios_checked += 1;
                    if loss_ppm == 0 {
                        assert_eq!(completed, 20, "0% loss must deliver 20/20 frames ({fps}fps {mbps}Mbps)");
                    }
                }
            }
        }
        assert_eq!(scenarios_checked, 60);
        assert!(recovered_total > 0, "interleaved FEC must recover real simulated losses");

        // Verify BW cap headroom math for 10/20/30/50 Mbps caps + jitter tolerance.
        for &cap in &[10.0f32, 20.0, 30.0, 50.0] {
            let rec = crate::net_bench::recommend_stream_profile(cap, "benchmark", true, false);
            assert!((rec.bitrate_kbps as f32 / 1000.0) < cap, "recommended video must fit below cap {cap}");
            let mut a = StreamAdaptation::default();
            for &jit_ms in &[2u32, 5, 10, 20] {
                let fb = pulselink_proto::ReceiverFeedbackPacket {
                    loss_ppm: 0,
                    jitter_us: jit_ms * 1000,
                    decode_queue_delay_us: jit_ms * 1000,
                    ..Default::default()
                };
                a.observe_feedback(true, true, 0, Some(&fb), Instant::now());
            }
            assert_eq!(a.bitrate_scale, 1.0, "pure jitter <=20ms with 0 loss must not tank bitrate");
        }
    }

    #[test]
    fn idle_timeout_keeps_phase_without_busy_spin() {
        let start = Instant::now();
        let period = Duration::from_secs_f64(1.0 / 120.0);
        // Timed out at 6.0 ms (acquire_timeout_ms(120)) -> wait remaining 2.33 ms, never spin!
        let early6 = start + Duration::from_micros(6000);
        assert_eq!(capture_deadline(start, early6, period, false), start + period);
        // Skipped cursor wake at 0.1 ms (Monitor 2 movement) -> wait remaining 8.23 ms, never hot-spin!
        let early_cursor = start + Duration::from_micros(100);
        assert_eq!(capture_deadline(start, early_cursor, period, false), start + period);
        // Timed out past the slot -> rebase immediately to `now` (never burst).
        let late = start + Duration::from_micros(9000);
        assert_eq!(capture_deadline(start, late, period, false), late);
    }

    #[test]
    fn high_fps_auto_wifi_only_expands_under_clean_load() {
        let mut cfg = ScreenConfig { fps: 120, max_width: 1920, bitrate_kbps: 0, adaptive: true, ..ScreenConfig::default() };
        let mut a = StreamAdaptation::default();
        for _ in 0..24 { a.observe_wifi_quality(true, false, 0, 0); }
        assert_eq!(a.bitrate(&cfg, 1920, 1080, true, false), 18_000_000);
        for expected in [20_000_000, 22_000_000, 24_000_000, 24_883_200] {
            for _ in 0..6 { a.observe_wifi_quality(true, true, 0, 0); }
            assert_eq!(a.bitrate(&cfg, 1920, 1080, true, false), expected);
        }
        cfg.bitrate_kbps = 12_000;
        assert_eq!(a.bitrate(&cfg, 1920, 1080, true, false), 12_000_000);
        cfg.bitrate_kbps = 0;
        a.observe_wifi_quality(true, true, 0, 1);
        assert_eq!(a.bitrate(&cfg, 1920, 1080, true, false), 18_000_000);
        a.observe(true, 1, 0);
        for _ in 0..18 { a.observe_wifi_quality(true, true, 0, 0); }
        assert_eq!(a.bitrate(&cfg, 1920, 1080, true, false), 14_400_000);
    }

    #[test]
    fn bitrate_apply_restores_small_changes_enforces_ceiling_and_invalidates_failed_encoder() {
        let mut encoder = Some(11_400_000u32);
        let mut cached = 11_400_000;
        let mut calls = 0;
        // Disabling adaptation must restore 12 Mbps even within the old 8% deadband.
        assert!(!update_encoder_bitrate(&mut encoder, &mut cached, 12_000_000, true, true, |enc, bps| {
            calls += 1; *enc = bps; true
        }));
        assert_eq!(encoder, Some(12_000_000));
        assert_eq!(cached, 12_000_000);
        // A smaller configured ceiling is always applied, even without the force flag.
        assert!(!update_encoder_bitrate(&mut encoder, &mut cached, 11_500_000, false, true, |enc, bps| {
            calls += 1; *enc = bps; true
        }));
        assert_eq!(encoder, Some(11_500_000));
        assert_eq!(cached, 11_500_000);
        assert_eq!(calls, 2);
        // Forced failure removes the old encoder, triggering the actual callers' device-bound open+IDR.
        assert!(update_encoder_bitrate(&mut encoder, &mut cached, 11_000_000, true, true, |_, _| false));
        assert!(encoder.is_none());
        assert_eq!(cached, 11_500_000);
    }

    #[test]
    fn bitrate_setter_failure_does_not_reopen_storm_on_small_adaptive_steps() {
        let mut encoder = Some(12_000_000u32);
        let mut cached = 12_000_000;
        // Small rejected step keeps the live HW encoder alive (no reopen storm!).
        assert!(!update_encoder_bitrate(&mut encoder, &mut cached, 11_000_000, false, true, |_, _| false));
        assert_eq!(encoder, Some(12_000_000));
        // Large rejected step inside cooldown also keeps the live encoder alive.
        assert!(!update_encoder_bitrate(&mut encoder, &mut cached, 8_000_000, false, false, |_, _| false));
        assert_eq!(encoder, Some(12_000_000));
        // Large rejected step once cooldown expires triggers clean reopen.
        assert!(update_encoder_bitrate(&mut encoder, &mut cached, 8_000_000, false, true, |_, _| false));
        assert!(encoder.is_none());
    }

    #[test]
    fn hevc_failure_falls_back_to_h264_instead_of_jpeg() {
        use crate::h264_mf::HwCodec;
        assert_eq!(select_hw_codec("auto", 1920, 90, true, true, false), Some(HwCodec::Hevc));
        assert_eq!(select_hw_codec("auto", 1920, 90, true, true, true), Some(HwCodec::H264));
        assert_eq!(select_hw_codec("hevc", 1920, 60, true, true, true), Some(HwCodec::H264));
        assert_eq!(select_hw_codec("jpeg", 1920, 60, true, true, false), None);
        assert_eq!(select_hw_codec("auto", 1920, 60, false, true, true), None);
    }

    #[test]
    fn capture_device_errors_classified_separately_from_encoder_errors() {
        assert!(is_capture_device_error("Acquire frame: DXGI_ERROR_ACCESS_LOST"));
        assert!(is_capture_device_error("Desktop Duplication: denied"));
        assert!(is_capture_device_error("Empty desktop texture"));
        assert!(!is_capture_device_error("Hardware encoder stalled accepting input; restart required"));
        assert!(!is_capture_device_error("ProcessInput: E_FAIL"));
    }

    #[test]
    fn adaptive_low_manual_ceiling_reaches_supported_floor_and_reports_reason() {
        let cfg = ScreenConfig { max_width: 1920, bitrate_kbps: 2_000, adaptive: true, ..ScreenConfig::default() };
        let mut a = StreamAdaptation::default();
        for _ in 0..5 { a.observe(true, 2, 0); }
        let target = a.bitrate(&cfg, 1920, 1080, true, false);
        assert_eq!(target, crate::h264_mf::MIN_HW_BITRATE_BPS);
        let mut encoder = Some(2_000_000u32);
        let mut cached = 2_000_000;
        assert!(!update_encoder_bitrate(&mut encoder, &mut cached, target, false, true, |enc, bps| {
            *enc = bps; true
        }));
        assert_eq!(encoder, Some(target));
        assert_eq!(cached, target);
        assert_eq!(a.telemetry(true), (45, 0, "network_congestion"));
        a.observe(true, 0, 0);
        assert_eq!(a.telemetry(true), (45, 0, "network_recovery"));
        assert_eq!(a.telemetry(false), (100, 0, "adaptive_disabled"));
    }

    #[test]
    fn adaptive_reduces_bitrate_before_resolution_and_preserves_saved_settings() {
        let cfg = ScreenConfig { max_width: 1920, fps: 60, bitrate_kbps: 12_000, adaptive: true, ..ScreenConfig::default() };
        let saved = serde_json::to_value(&cfg).unwrap();
        let mut a = StreamAdaptation::default();
        for _ in 0..5 {
            a.observe(true, 2, 0);
            assert_eq!(a.max_width(&cfg), 1920);
        }
        assert_eq!(a.bitrate(&cfg, 1920, 1080, true, false), 5_400_000);
        for _ in 0..4 { a.observe(true, 2, 0); }
        assert_eq!(a.max_width(&cfg), 1440);
        for _ in 0..9 { a.observe(true, 0, 0); }
        assert_eq!(a.max_width(&cfg), 1440);
        a.observe(true, 0, 0);
        assert_eq!(a.max_width(&cfg), 1920);
        assert_eq!(cfg.fps, 60);
        assert_eq!(serde_json::to_value(&cfg).unwrap(), saved);
    }

    #[test]
    fn disabling_adaptive_restores_manual_bitrate_and_width_immediately() {
        let mut cfg = ScreenConfig { max_width: 1920, bitrate_kbps: 2_000, adaptive: true, ..ScreenConfig::default() };
        let mut a = StreamAdaptation::default();
        for _ in 0..20 { a.observe(true, 2, 3); }
        assert!(a.max_width(&cfg) < cfg.max_width);
        assert!(a.bitrate(&cfg, 1920, 1080, false, false) <= 2_000_000);
        cfg.adaptive = false;
        assert_eq!(a.max_width(&cfg), 1920);
        assert_eq!(a.bitrate(&cfg, 1920, 1080, false, false), 2_000_000);
        a.observe(false, 2, 3);
        cfg.adaptive = true;
        assert_eq!(a.max_width(&cfg), 1920);
        assert_eq!(a.bitrate(&cfg, 1920, 1080, false, false), 2_000_000);
    }

    #[test]
    fn secondary_source_respects_shared_adaptive_switch() {
        let mut cfg = StudioConfig::default();
        cfg.advanced_mode = true;
        cfg.screen.multi_source_enabled = true;
        cfg.screen.secondary_sources.push(crate::config::ScreenSlotConfig {
            source_id: "secondary".into(), source_kind: CaptureSourceKind::Display,
            display: String::new(), target_hwnd: 0, target_exe: String::new(),
            target_title: String::new(), region: None, fps: 60, max_width: 1920, quality: 85,
        });
        cfg.screen.adaptive = false;
        assert!(!slot_config_for(&cfg, "secondary").unwrap().adaptive);
        cfg.screen.adaptive = true;
        assert!(slot_config_for(&cfg, "secondary").unwrap().adaptive);
    }

    #[test]
    fn adaptive_quality_respects_limits_and_recovers() {
        let mut cfg = ScreenConfig::default();
        let mut p = Pacing::default();
        for _ in 0..50 {
            p.observe(&cfg, Duration::from_millis(50));
        }
        assert_eq!(p.quality(&cfg), 60);
        for _ in 0..(cfg.fps * 2) {
            p.observe(&cfg, Duration::from_millis(8));
        }
        assert_eq!(p.quality(&cfg), 62);
        cfg.quality = 55;
        assert_eq!(p.quality(&cfg), 50);
        cfg.adaptive = false;
        assert_eq!(p.quality(&cfg), 55);
    }
    #[test]
    fn stop_clears_the_last_frame() {
        let packet = CamFrameHeader::decode(&blank()).unwrap();
        assert!(packet.is_privacy_muted());
        assert_eq!(packet.payload_len, 0);
    }
    #[test]
    fn cursor_only_emit_prevents_stale_alt_tab_flicker() {
        // Never emit if cache has no valid frame yet.
        assert!(!should_emit_cursor_only_frame(false, true, true, false));
        // Cursor moving on monitor 1 emits from fresh cache.
        assert!(should_emit_cursor_only_frame(true, true, true, true));
        // Cursor leaving monitor 1 -> monitor 2 emits ONCE to erase old cursor.
        assert!(should_emit_cursor_only_frame(true, true, false, true));
        // While cursor stays on monitor 2, never emit cursor-only frames (zero stale flicker!).
        assert!(!should_emit_cursor_only_frame(true, true, false, false));
        assert!(!should_emit_cursor_only_frame(true, false, false, false));
        // Cursor returning to monitor 1 emits once from always-fresh cache.
        assert!(should_emit_cursor_only_frame(true, true, true, false));
    }

    #[test]
    fn scales_without_upscaling() {
        assert_eq!(scaled_size(3840, 2160, 1920), (1920, 1080));
        assert_eq!(scaled_size(1280, 720, 1920), (1280, 720));
    }
    #[test]
    fn privacy_mask_and_overlap_cover_private_window_only() {
        let overlap = compute_overlap_rect((0, 0, 1920, 1080), (1800, 100, 2200, 500));
        assert_eq!(overlap, Some((1800, 100, 1920, 500)));
        assert_eq!(compute_overlap_rect((0, 0, 1920, 1080), (1920, 0, 2500, 500)), None);
        let mut px = vec![255u8; 4 * 4 * 4];
        apply_rect_mask_bgra(&mut px, 4, 4, 1, 1, 2, 2);
        assert_eq!(&px[0..4], &[255, 255, 255, 255]); // corner untouched
        assert_eq!(&px[(1 * 4 + 1) * 4..(1 * 4 + 1) * 4 + 4], &[0x12, 0x0B, 0x07, 0xFF]); // masked
    }
    #[test]
    fn crop_region_validates_and_clamps() {
        let reg = ScreenRegion { x: 100, y: 100, w: 500, h: 400 };
        assert_eq!(compute_crop_region(1920, 1080, &reg).unwrap(), (100, 100, 500, 400));
        let off = ScreenRegion { x: 1915, y: 0, w: 100, h: 100 };
        assert!(compute_crop_region(1920, 1080, &off).is_err());
        let mask = PrivacyMask { x: 0, y: 0, w: 100, h: 50, label: "chat".into() };
        assert!(mask.valid());
    }
    #[test]
    fn stage_commit_and_cancel_protect_privacy_and_mode() {
        let mut cfg = StudioConfig::default();
        cfg.private_video_apps.insert("discord.exe".into());
        let mut priv_screen = cfg.screen.clone();
        priv_screen.source_kind = CaptureSourceKind::Window;
        priv_screen.target_hwnd = 999;
        priv_screen.target_exe = "Discord.exe".into();
        assert!(stage_transition(&cfg, priv_screen, None).is_err());

        let mut multi_screen = cfg.screen.clone();
        multi_screen.multi_source_enabled = true;
        assert!(stage_transition(&cfg, multi_screen.clone(), None).is_err());
        cfg.advanced_mode = true;
        let diff = stage_transition(&cfg, multi_screen, None).unwrap();
        let tid = diff["transition_id"].as_u64().unwrap();
        assert!(cancel_transition(Some(tid)));
        assert!(take_staged_transition(tid).is_err());
    }
    #[test]
    fn preview_blocks_panic_and_private_windows() {
        let mut cfg = StudioConfig::default();
        cfg.panic_active = true;
        let sc = cfg.screen.clone();
        assert!(capture_preview_jpeg(&cfg, &sc)
            .err()
            .is_some_and(|e| e.contains("Panic Mode")));

        cfg.panic_active = false;
        cfg.private_video_apps.insert("keepass.exe".into());
        let mut priv_sc = cfg.screen.clone();
        priv_sc.source_kind = CaptureSourceKind::Window;
        priv_sc.target_hwnd = 12345;
        priv_sc.target_exe = "KeePass.exe".into();
        assert!(capture_preview_jpeg(&cfg, &priv_sc)
            .err()
            .is_some_and(|e| e.contains("private")));
    }
    #[test]
    fn finalize_preview_applies_mask_crop_and_reports_source_size() {
        let sw = 1920usize;
        let sh = 1200usize;
        // Solid bright white-cyan BGRA frame so Obsidian privacy mask (#070B12) is unmistakable.
        let mut raw = vec![0xF0u8; sw * sh * 4];
        for px in raw.chunks_exact_mut(4) {
            px[3] = 0xFF;
        }
        let mut cfg = ScreenConfig::default();
        cfg.max_width = 960;
        cfg.quality = 90;
        cfg.privacy_masks.push(PrivacyMask {
            x: 0,
            y: 0,
            w: 400,
            h: 400,
            label: "secret".into(),
        });
        let pf = finalize_preview_bgra_to_jpeg(
            &raw,
            sw,
            sh,
            (0, 0, sw as i32, sh as i32),
            &cfg,
            None,
            &[],
            "gdi",
        )
        .unwrap();
        assert_eq!(pf.source_width, 1920);
        assert_eq!(pf.source_height, 1200);
        assert_eq!(pf.backend, "gdi");
        assert!(pf.jpeg.starts_with(&[0xFF, 0xD8]));
        assert!(pf.jpeg.len() > 100);

        let crop = ScreenRegion { x: 100, y: 100, w: 640, h: 480 };
        let pf_crop = finalize_preview_bgra_to_jpeg(
            &raw,
            sw,
            sh,
            (0, 0, sw as i32, sh as i32),
            &cfg,
            Some(&crop),
            &[],
            "gdi",
        )
        .unwrap();
        assert_eq!(pf_crop.source_width, 640);
        assert_eq!(pf_crop.source_height, 480);
    }
}
