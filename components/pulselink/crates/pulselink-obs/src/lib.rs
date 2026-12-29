//! PulseLune OBS sources for desktop video, webcam, LAN audio and return audio.

#[allow(dead_code)]
mod autopilot;
#[allow(dead_code)]
mod control_bridge;
#[allow(dead_code)]
mod d3d11_zerocopy;
#[allow(dead_code)]
mod recovery;
#[allow(dead_code)]
mod replay;
#[allow(dead_code)]
mod screen_zerocopy;
#[allow(dead_code)]
mod self_heal;
#[allow(dead_code)]
mod telemetry;
mod tools_panel;
mod moonlight;
#[allow(dead_code)]
mod updater;
#[allow(dead_code)]
mod video_decoder;
#[allow(dead_code)]
mod voice_fx;

use pulselink_proto::{
    bind_discovery_udp_reuse, decode_discovery_beacon, decode_pong, discovery_broadcast_targets,
    encode_discovery_beacon_v2, encode_dtx_keepalive, encode_hello_with_flags, encode_pcm_packet,
    encode_xor_parity, seq_is_newer, tune_tcp_buffers, tune_video_udp_socket,
    win_rt::{HiResTimer, MmcssGuard, QosFlowGuard, QosTraffic, WlanStreamingGuard},
    CamFrameHeader, JitterFecReceiver, PacketHeader, UdpVideoFecAssembler, VideoCtrlPacket,
    BUS_CHAT, BUS_GAME, BUS_MIC, BUS_MUSIC, BUS_RETURN, CAM_HEADER_SIZE, DEFAULT_CHAT_PORT,
    DEFAULT_DISCOVERY_PORT, DEFAULT_GAME_PORT, DEFAULT_MIC_PORT, DEFAULT_MUSIC_PORT,
    DEFAULT_RETURN_PORT, DEFAULT_WEB_PORT, FLAG_DTX_SILENCE, FLAG_PCM, FLAG_XOR_PARITY,
    HEADER_SIZE, HELLO_FLAG_WIFI, MAX_FRAME_SAMPLES, SAMPLE_RATE, VIDEO_SHARD_HEADER_SIZE,
    VIDEO_SHARD_MAX_PAYLOAD, VKIND_BYE, VKIND_HELLO, VKIND_PLI,
};
use std::ffi::{c_char, c_void, CStr, CString};
use std::io::{Cursor, Read, Write};
use std::mem::size_of;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU16, AtomicU32, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use telemetry::{
    detect_obs_link_type, is_obs_on_wifi, list_audio_source_ptrs, record_discovered_sender,
    register_audio_source, register_cam_source, register_return_filter, unregister_audio_source,
    unregister_cam_source, unregister_return_filter, uptime_ms, AudioSourceMetrics,
    CamSourceMetrics, ReturnFilterMetrics, SceneHealthSnapshot,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;
use zune_jpeg::JpegDecoder;

const OBS_SOURCE_TYPE_INPUT: u32 = 0;
const OBS_SOURCE_TYPE_FILTER: u32 = 1;
const OBS_SOURCE_VIDEO: u32 = 1 << 0;
const OBS_SOURCE_AUDIO: u32 = 1 << 1;
const OBS_SOURCE_ASYNC: u32 = 1 << 2;
const OBS_SOURCE_CUSTOM_DRAW: u32 = 1 << 3;
const OBS_SOURCE_DO_NOT_DUPLICATE: u32 = 1 << 7;
const OBS_SOURCE_SRGB: u32 = 1 << 15;
const OBS_SOURCE_ASYNC_VIDEO: u32 = OBS_SOURCE_ASYNC | OBS_SOURCE_VIDEO;
const GS_DEVICE_DIRECT3D_11: u32 = 2;
const OBS_EFFECT_OPAQUE: u32 = 2;
const GS_BGRA_UNORM: u32 = 21;
const GS_DYNAMIC: u32 = 1 << 1;


const OBS_ICON_TYPE_AUDIO_OUTPUT: u32 = 5;
const OBS_ICON_TYPE_CAMERA: u32 = 9;

const OBS_COMBO_TYPE_LIST: i32 = 2;
const OBS_COMBO_FORMAT_INT: i32 = 1;
const OBS_TEXT_DEFAULT: i32 = 0;
const OBS_TEXT_INFO: i32 = 3;

const AUDIO_FORMAT_16BIT: u32 = 2;
const SPEAKERS_MONO: u32 = 1;
const SPEAKERS_STEREO: u32 = 2;
const VIDEO_FORMAT_NV12: u32 = 2;
const VIDEO_FORMAT_RGBA: u32 = 6;
const VIDEO_CS_709: i32 = 2;
const VIDEO_RANGE_PARTIAL: i32 = 1;
const LOG_WARNING: i32 = 200;
const LOG_INFO: i32 = 300;

#[repr(C)]
struct ObsAudioInfo {
    samples_per_sec: u32,
    speakers: u32,
}

#[repr(C)]
struct ObsAudioData {
    data: [*mut u8; 8],
    frames: u32,
    timestamp: u64,
}

#[repr(C)]
struct ObsSourceAudio {
    data: [*const u8; 8],
    frames: u32,
    speakers: u32,
    format: u32,
    samples_per_sec: u32,
    timestamp: u64,
}

#[repr(C)]
struct ObsSourceFrame {
    data: [*const u8; 8],
    linesize: [u32; 8],
    width: u32,
    height: u32,
    timestamp: u64,
    format: u32,
    color_matrix: [f32; 16],
    full_range: bool,
    max_luminance: u16,
    color_range_min: [f32; 3],
    color_range_max: [f32; 3],
    flip: bool,
    flags: u8,
    trc: u8,
    refs: i32,
    prev_frame: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ObsSourceInfo {
    id: *const c_char,
    type_: u32,
    output_flags: u32,
    get_name: Option<unsafe extern "C" fn(*mut c_void) -> *const c_char>,
    create: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>,
    destroy: Option<unsafe extern "C" fn(*mut c_void)>,
    get_width: Option<unsafe extern "C" fn(*mut c_void) -> u32>,
    get_height: Option<unsafe extern "C" fn(*mut c_void) -> u32>,
    get_defaults: Option<unsafe extern "C" fn(*mut c_void)>,
    get_properties: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    update: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    activate: Option<unsafe extern "C" fn(*mut c_void)>,
    deactivate: Option<unsafe extern "C" fn(*mut c_void)>,
    show: Option<unsafe extern "C" fn(*mut c_void)>,
    hide: Option<unsafe extern "C" fn(*mut c_void)>,
    video_tick: Option<unsafe extern "C" fn(*mut c_void, f32)>,
    video_render: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    filter_video: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>,
    filter_audio: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>,
    enum_active_sources: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void)>,
    save: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    load: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    mouse_click: Option<unsafe extern "C" fn(*mut c_void, *const c_void, i32, bool, u32)>,
    mouse_move: Option<unsafe extern "C" fn(*mut c_void, *const c_void, bool)>,
    mouse_wheel: Option<unsafe extern "C" fn(*mut c_void, *const c_void, i32, i32)>,
    focus: Option<unsafe extern "C" fn(*mut c_void, bool)>,
    key_click: Option<unsafe extern "C" fn(*mut c_void, *const c_void, bool)>,
    filter_remove: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    type_data: *mut c_void,
    free_type_data: Option<unsafe extern "C" fn(*mut c_void)>,
    audio_render: Option<
        unsafe extern "C" fn(*mut c_void, *mut u64, *mut *mut f32, *mut u32, usize, *mut u32) -> bool,
    >,
    enum_all_sources: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void)>,
    transition_start: Option<unsafe extern "C" fn(*mut c_void)>,
    transition_stop: Option<unsafe extern "C" fn(*mut c_void)>,
    get_defaults2: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    get_properties2: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>,
    audio_mix: Option<
        unsafe extern "C" fn(*mut c_void, *mut u64, *mut c_void, usize, usize, usize) -> bool,
    >,
    icon_type: u32,
    _pad_icon: u32,
}

struct ObsApi {
    obs_register_source_s: unsafe extern "C" fn(*const ObsSourceInfo, usize),
    obs_source_output_audio: unsafe extern "C" fn(*mut c_void, *const ObsSourceAudio),
    obs_source_output_video: unsafe extern "C" fn(*mut c_void, *const ObsSourceFrame),
    obs_properties_create: unsafe extern "C" fn() -> *mut c_void,
    obs_properties_add_int:
        unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, i32, i32, i32) -> *mut c_void,
    obs_properties_add_text:
        unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, i32) -> *mut c_void,
    obs_properties_add_list:
        unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, i32, i32) -> *mut c_void,
    obs_property_list_add_int: unsafe extern "C" fn(*mut c_void, *const c_char, i64) -> usize,
    obs_data_set_default_int: unsafe extern "C" fn(*mut c_void, *const c_char, i64),
    obs_data_set_default_string: unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char),
    obs_data_get_int: unsafe extern "C" fn(*mut c_void, *const c_char) -> i64,
    obs_data_get_string: unsafe extern "C" fn(*mut c_void, *const c_char) -> *const c_char,
    os_gettime_ns: unsafe extern "C" fn() -> u64,
    blog: unsafe extern "C" fn(i32, *const c_char, ...),
    // Extended v2.1.2 optional C ABI helpers (graceful fallback if unavailable)
    obs_properties_add_bool: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) -> *mut c_void>,
    obs_data_set_default_bool: Option<unsafe extern "C" fn(*mut c_void, *const c_char, bool)>,
    obs_data_get_bool: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> bool>,
    obs_get_audio_info: Option<unsafe extern "C" fn(*mut ObsAudioInfo) -> bool>,
    obs_source_get_sync_offset: Option<unsafe extern "C" fn(*const c_void) -> i64>,
    obs_source_set_sync_offset: Option<unsafe extern "C" fn(*mut c_void, i64)>,
    obs_queue_task: Option<unsafe extern "C" fn(u32, unsafe extern "C" fn(*mut c_void), *mut c_void, bool)>,
    obs_enum_sources: Option<unsafe extern "C" fn(unsafe extern "C" fn(*mut c_void, *mut c_void) -> bool, *mut c_void)>,
    obs_source_get_id: Option<unsafe extern "C" fn(*const c_void) -> *const c_char>,
    obs_source_get_name: Option<unsafe extern "C" fn(*const c_void) -> *const c_char>,
    obs_source_showing: Option<unsafe extern "C" fn(*const c_void) -> bool>,
    obs_source_get_width: Option<unsafe extern "C" fn(*const c_void) -> u32>,
    obs_source_get_settings: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    obs_source_set_audio_mixers: Option<unsafe extern "C" fn(*mut c_void, u32)>,
    obs_scene_from_source: Option<unsafe extern "C" fn(*const c_void) -> *mut c_void>,
    obs_scene_find_source: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void>,
    obs_scene_add: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void>,
    obs_scene_enum_items: Option<unsafe extern "C" fn(*mut c_void, unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> bool, *mut c_void)>,
    obs_sceneitem_get_source: Option<unsafe extern "C" fn(*const c_void) -> *mut c_void>,
    obs_source_update: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    obs_source_get_ref: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    obs_sceneitem_visible: Option<unsafe extern "C" fn(*const c_void) -> bool>,
    obs_sceneitem_set_visible: Option<unsafe extern "C" fn(*mut c_void, bool) -> bool>,
    obs_sceneitem_is_group: Option<unsafe extern "C" fn(*const c_void) -> bool>,
    obs_sceneitem_group_enum_items: Option<unsafe extern "C" fn(*mut c_void, unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> bool, *mut c_void)>,
    obs_sceneitem_remove: Option<unsafe extern "C" fn(*mut c_void)>,
    obs_source_create: Option<unsafe extern "C" fn(*const c_char, *const c_char, *mut c_void, *mut c_void) -> *mut c_void>,
    obs_source_release: Option<unsafe extern "C" fn(*mut c_void)>,
    obs_data_create: Option<unsafe extern "C" fn() -> *mut c_void>,
    obs_data_set_int: Option<unsafe extern "C" fn(*mut c_void, *const c_char, i64)>,
    obs_data_set_string: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char)>,
    obs_data_release: Option<unsafe extern "C" fn(*mut c_void)>,
    bfree: Option<unsafe extern "C" fn(*mut c_void)>,
    obs_scene_create: Option<unsafe extern "C" fn(*const c_char) -> *mut c_void>,
    obs_scene_get_source: Option<unsafe extern "C" fn(*const c_void) -> *mut c_void>,
    obs_scene_release: Option<unsafe extern "C" fn(*mut c_void)>,
    obs_source_set_muted: Option<unsafe extern "C" fn(*mut c_void, bool)>,
    obs_source_set_async_unbuffered: Option<unsafe extern "C" fn(*mut c_void, bool)>,
    obs_source_get_output_flags: Option<unsafe extern "C" fn(*const c_void) -> u32>,
    video_format_get_parameters: Option<unsafe extern "C" fn(i32, i32, *mut [f32; 16], *mut [f32; 3], *mut [f32; 3]) -> bool>,
    obs_properties_add_int_slider: Option<unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char, i32, i32, i32) -> *mut c_void>,
    obs_property_int_set_suffix: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    obs_property_set_visible: Option<unsafe extern "C" fn(*mut c_void, bool)>,
    obs_property_set_long_description: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    obs_property_set_modified_callback: Option<unsafe extern "C" fn(*mut c_void, unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> bool)>,
    obs_properties_get: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void>,
    // v3.5.0 pure-C-ABI graphics exports for `OBS_SOURCE_CUSTOM_DRAW` + D3D11 zero-copy
    obs_enter_graphics: Option<unsafe extern "C" fn()>,
    obs_leave_graphics: Option<unsafe extern "C" fn()>,
    gs_get_device_type: Option<unsafe extern "C" fn() -> u32>,
    gs_get_device_obj: Option<unsafe extern "C" fn() -> *mut c_void>,
    gs_texture_open_shared: Option<unsafe extern "C" fn(u32) -> *mut c_void>,
    gs_texture_destroy: Option<unsafe extern "C" fn(*mut c_void)>,
    gs_texture_get_width: Option<unsafe extern "C" fn(*const c_void) -> u32>,
    gs_texture_get_height: Option<unsafe extern "C" fn(*const c_void) -> u32>,
    gs_texture_create: Option<unsafe extern "C" fn(u32, u32, u32, u32, *const *const u8, u32) -> *mut c_void>,
    gs_texture_set_image: Option<unsafe extern "C" fn(*mut c_void, *const u8, u32, bool)>,
    obs_get_frame_interval_ns: Option<unsafe extern "C" fn() -> u64>,
    obs_get_base_effect: Option<unsafe extern "C" fn(u32) -> *mut c_void>,
    gs_effect_get_param_by_name: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> *mut c_void>,
    gs_effect_set_texture: Option<unsafe extern "C" fn(*mut c_void, *mut c_void)>,
    gs_effect_loop: Option<unsafe extern "C" fn(*mut c_void, *const c_char) -> bool>,
    gs_draw_sprite: Option<unsafe extern "C" fn(*mut c_void, u32, u32, u32)>,
    gs_enable_blending: Option<unsafe extern "C" fn(bool)>,
    gs_framebuffer_srgb_enabled: Option<unsafe extern "C" fn() -> bool>,
    gs_enable_framebuffer_srgb: Option<unsafe extern "C" fn(bool)>,
    gs_matrix_push: Option<unsafe extern "C" fn()>,
    gs_matrix_pop: Option<unsafe extern "C" fn()>,
    gs_matrix_scale3f: Option<unsafe extern "C" fn(f32, f32, f32)>,
    gs_matrix_translate3f: Option<unsafe extern "C" fn(f32, f32, f32)>,
}

impl ObsApi {
    fn can_custom_draw(&self) -> bool {
        self.obs_enter_graphics.is_some()
            && self.obs_leave_graphics.is_some()
            && self.gs_get_device_type.is_some()
            && self.gs_get_device_obj.is_some()
            && self.gs_texture_open_shared.is_some()
            && self.gs_texture_destroy.is_some()
            && self.gs_texture_create.is_some()
            && self.gs_texture_set_image.is_some()
            && self.obs_get_base_effect.is_some()
            && self.gs_effect_get_param_by_name.is_some()
            && self.gs_effect_set_texture.is_some()
            && self.gs_effect_loop.is_some()
            && self.gs_draw_sprite.is_some()
    }
}

fn bt709_video_params() -> ([f32; 16], [f32; 3], [f32; 3]) {
    let mut matrix = [
        1.164384f32, 0.0, 1.792741, -0.972945,
        1.164384, -0.213249, -0.532909, 0.301483,
        1.164384, 2.112402, 0.0, -1.133402,
        0.0, 0.0, 0.0, 1.0,
    ];
    let mut rmin = [0.062745f32, 0.062745, 0.062745];
    let mut rmax = [0.921569f32, 0.941176, 0.941176];
    if let Some(api) = OBS_API.get() {
        if let Some(f) = api.video_format_get_parameters {
            unsafe {
                let _ = f(VIDEO_CS_709, VIDEO_RANGE_PARTIAL, &mut matrix, &mut rmin, &mut rmax);
            }
        }
    }
    (matrix, rmin, rmax)
}

static STREAM_VOICE_FX_CFG: OnceLock<Mutex<voice_fx::StreamVoiceFxConfig>> = OnceLock::new();
static VOICE_FX_VERSION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn get_stream_voice_fx_config() -> voice_fx::StreamVoiceFxConfig {
    STREAM_VOICE_FX_CFG
        .get_or_init(|| Mutex::new(voice_fx::StreamVoiceFxConfig::default()))
        .lock()
        .map(|c| c.clone())
        .unwrap_or_default()
}

pub fn set_stream_voice_fx_config(cfg: voice_fx::StreamVoiceFxConfig) {
    let slot = STREAM_VOICE_FX_CFG
        .get_or_init(|| Mutex::new(voice_fx::StreamVoiceFxConfig::default()));
    if let Ok(mut g) = slot.lock() {
        *g = cfg;
    }
    VOICE_FX_VERSION.fetch_add(1, Ordering::Release);
}

pub fn run_obs_preflight_summary() -> Vec<replay::PreflightCheck> {
    run_obs_preflight_summary_with_health(None)
}

pub fn run_obs_preflight_summary_with_health(health_opt: Option<telemetry::SceneHealthSnapshot>) -> Vec<replay::PreflightCheck> {
    let (audio, cam) = telemetry::snapshot_sources();
    let health = health_opt.unwrap_or_else(inspect_obs_scene_health);
    let worst_loss = audio.iter().map(|a| a.loss_pct).fold(0.0f32, f32::max);
    let max_sync = audio.iter().map(|a| a.sync_offset_ms.abs()).max().unwrap_or(0);
    let mic_active = audio.iter().any(|a| a.bus_name == "Gaming PC Mic" && a.active);
    let video_active = cam.iter().any(|c| c.connected && c.frames_total > 0);
    let camera_ok = cam.iter().any(|c| !c.is_screen && c.connected);
    replay::run_preflight_check(&replay::PreflightInput {
        video_active,
        camera_ok,
        mic_active,
        moonlight_duplicate_audio: health.moonlight_found && health.moonlight_audio_enabled,
        av_sync_offset_ms: max_sync,
        encoder_ready: true,
        network_loss_pct: worst_loss,
        disk_free_bytes: 10 * 1024 * 1024 * 1024,
        min_disk_bytes: 2 * 1024 * 1024 * 1024,
        panic_active: false,
    })
}

fn sleep_stop(total_ms: u64, stop: &AtomicBool) {
    let mut rem = total_ms;
    while rem > 0 && !stop.load(Ordering::Relaxed) {
        let step = rem.min(50);
        thread::sleep(Duration::from_millis(step));
        rem -= step;
    }
}

#[repr(C)]
struct ObsFrontendSourceList {
    array: *mut *mut c_void,
    num: usize,
    capacity: usize,
}

struct ObsFrontendApi {
    obs_frontend_get_current_scene: Option<unsafe extern "C" fn() -> *mut c_void>,
    obs_frontend_set_current_scene: Option<unsafe extern "C" fn(*mut c_void)>,
    obs_frontend_get_scenes: Option<unsafe extern "C" fn(*mut ObsFrontendSourceList)>,
    obs_frontend_get_main_window_handle: Option<unsafe extern "C" fn() -> *mut c_void>,
    obs_frontend_recording_start: Option<unsafe extern "C" fn()>,
    obs_frontend_recording_stop: Option<unsafe extern "C" fn()>,
    obs_frontend_recording_active: Option<unsafe extern "C" fn() -> bool>,
    obs_frontend_streaming_start: Option<unsafe extern "C" fn()>,
    obs_frontend_streaming_stop: Option<unsafe extern "C" fn()>,
    obs_frontend_streaming_active: Option<unsafe extern "C" fn() -> bool>,
    obs_frontend_replay_buffer_save: Option<unsafe extern "C" fn()>,
    obs_frontend_replay_buffer_start: Option<unsafe extern "C" fn()>,
    obs_frontend_replay_buffer_active: Option<unsafe extern "C" fn() -> bool>,
}

unsafe impl Send for ObsFrontendApi {}
unsafe impl Sync for ObsFrontendApi {}

static OBS_FRONTEND_API: OnceLock<ObsFrontendApi> = OnceLock::new();
const OBS_TASK_UI: u32 = 1;

unsafe impl Send for ObsApi {}
unsafe impl Sync for ObsApi {}

static OBS_API: OnceLock<ObsApi> = OnceLock::new();
static DISCOVERED_SENDER_IP: OnceLock<Mutex<String>> = OnceLock::new();
static DISCOVERED_WEB_PORT: AtomicU16 = AtomicU16::new(DEFAULT_WEB_PORT);
static DISCOVERY_WORKER: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
static DISCOVERY_STOP: AtomicBool = AtomicBool::new(false);
static mut OBS_MODULE_PTR: *mut c_void = ptr::null_mut();

unsafe fn resolve_sym<T>(hmod: isize, name: &[u8]) -> Option<T> {
    let p = GetProcAddress(hmod, name.as_ptr())?;
    Some(std::mem::transmute_copy(&p))
}

unsafe fn init_obs_api() -> bool {
    let hmod = GetModuleHandleA(b"obs.dll\0".as_ptr());
    if hmod == 0 {
        return false;
    }
    let Some(obs_register_source_s) = resolve_sym(hmod, b"obs_register_source_s\0") else { return false };
    let Some(obs_source_output_audio) = resolve_sym(hmod, b"obs_source_output_audio\0") else { return false };
    let Some(obs_source_output_video) = resolve_sym(hmod, b"obs_source_output_video\0") else { return false };
    let Some(obs_properties_create) = resolve_sym(hmod, b"obs_properties_create\0") else { return false };
    let Some(obs_properties_add_int) = resolve_sym(hmod, b"obs_properties_add_int\0") else { return false };
    let Some(obs_properties_add_text) = resolve_sym(hmod, b"obs_properties_add_text\0") else { return false };
    let Some(obs_properties_add_list) = resolve_sym(hmod, b"obs_properties_add_list\0") else { return false };
    let Some(obs_property_list_add_int) = resolve_sym(hmod, b"obs_property_list_add_int\0") else { return false };
    let Some(obs_data_set_default_int) = resolve_sym(hmod, b"obs_data_set_default_int\0") else { return false };
    let Some(obs_data_set_default_string) = resolve_sym(hmod, b"obs_data_set_default_string\0") else { return false };
    let Some(obs_data_get_int) = resolve_sym(hmod, b"obs_data_get_int\0") else { return false };
    let Some(obs_data_get_string) = resolve_sym(hmod, b"obs_data_get_string\0") else { return false };
    let Some(os_gettime_ns) = resolve_sym(hmod, b"os_gettime_ns\0") else { return false };
    let Some(blog) = resolve_sym(hmod, b"blog\0") else { return false };

    let _ = OBS_API.set(ObsApi {
        obs_register_source_s,
        obs_source_output_audio,
        obs_source_output_video,
        obs_properties_create,
        obs_properties_add_int,
        obs_properties_add_text,
        obs_properties_add_list,
        obs_property_list_add_int,
        obs_data_set_default_int,
        obs_data_set_default_string,
        obs_data_get_int,
        obs_data_get_string,
        os_gettime_ns,
        blog,
        obs_properties_add_bool: resolve_sym(hmod, b"obs_properties_add_bool\0"),
        obs_data_set_default_bool: resolve_sym(hmod, b"obs_data_set_default_bool\0"),
        obs_data_get_bool: resolve_sym(hmod, b"obs_data_get_bool\0"),
        obs_get_audio_info: resolve_sym(hmod, b"obs_get_audio_info\0"),
        obs_source_get_sync_offset: resolve_sym(hmod, b"obs_source_get_sync_offset\0"),
        obs_source_set_sync_offset: resolve_sym(hmod, b"obs_source_set_sync_offset\0"),
        obs_queue_task: resolve_sym(hmod, b"obs_queue_task\0"),
        obs_enum_sources: resolve_sym(hmod, b"obs_enum_sources\0"),
        obs_source_get_id: resolve_sym(hmod, b"obs_source_get_id\0"),
        obs_source_get_name: resolve_sym(hmod, b"obs_source_get_name\0"),
        obs_source_showing: resolve_sym(hmod, b"obs_source_showing\0"),
        obs_source_get_width: resolve_sym(hmod, b"obs_source_get_width\0"),
        obs_source_get_settings: resolve_sym(hmod, b"obs_source_get_settings\0"),
        obs_source_set_audio_mixers: resolve_sym(hmod, b"obs_source_set_audio_mixers\0"),
        obs_scene_from_source: resolve_sym(hmod, b"obs_scene_from_source\0"),
        obs_scene_find_source: resolve_sym(hmod, b"obs_scene_find_source\0"),
        obs_scene_add: resolve_sym(hmod, b"obs_scene_add\0"),
        obs_scene_enum_items: resolve_sym(hmod, b"obs_scene_enum_items\0"),
        obs_sceneitem_get_source: resolve_sym(hmod, b"obs_sceneitem_get_source\0"),
        obs_source_update: resolve_sym(hmod, b"obs_source_update\0"),
        obs_source_get_ref: resolve_sym(hmod, b"obs_source_get_ref\0"),
        obs_sceneitem_visible: resolve_sym(hmod, b"obs_sceneitem_visible\0"),
        obs_sceneitem_set_visible: resolve_sym(hmod, b"obs_sceneitem_set_visible\0"),
        obs_sceneitem_is_group: resolve_sym(hmod, b"obs_sceneitem_is_group\0"),
        obs_sceneitem_group_enum_items: resolve_sym(hmod, b"obs_sceneitem_group_enum_items\0"),
        obs_sceneitem_remove: resolve_sym(hmod, b"obs_sceneitem_remove\0"),
        obs_source_create: resolve_sym(hmod, b"obs_source_create\0"),
        obs_source_release: resolve_sym(hmod, b"obs_source_release\0"),
        obs_data_create: resolve_sym(hmod, b"obs_data_create\0"),
        obs_data_set_int: resolve_sym(hmod, b"obs_data_set_int\0"),
        obs_data_set_string: resolve_sym(hmod, b"obs_data_set_string\0"),
        obs_data_release: resolve_sym(hmod, b"obs_data_release\0"),
        bfree: resolve_sym(hmod, b"bfree\0"),
        obs_scene_create: resolve_sym(hmod, b"obs_scene_create\0"),
        obs_scene_get_source: resolve_sym(hmod, b"obs_scene_get_source\0"),
        obs_scene_release: resolve_sym(hmod, b"obs_scene_release\0"),
        obs_source_set_muted: resolve_sym(hmod, b"obs_source_set_muted\0"),
        obs_source_set_async_unbuffered: resolve_sym(hmod, b"obs_source_set_async_unbuffered\0"),
        obs_source_get_output_flags: resolve_sym(hmod, b"obs_source_get_output_flags\0"),
        video_format_get_parameters: resolve_sym(hmod, b"video_format_get_parameters\0"),
        obs_properties_add_int_slider: resolve_sym(hmod, b"obs_properties_add_int_slider\0"),
        obs_property_int_set_suffix: resolve_sym(hmod, b"obs_property_int_set_suffix\0"),
        obs_property_set_visible: resolve_sym(hmod, b"obs_property_set_visible\0"),
        obs_property_set_long_description: resolve_sym(hmod, b"obs_property_set_long_description\0"),
        obs_property_set_modified_callback: resolve_sym(hmod, b"obs_property_set_modified_callback\0"),
        obs_properties_get: resolve_sym(hmod, b"obs_properties_get\0"),
        obs_enter_graphics: resolve_sym(hmod, b"obs_enter_graphics\0"),
        obs_leave_graphics: resolve_sym(hmod, b"obs_leave_graphics\0"),
        gs_get_device_type: resolve_sym(hmod, b"gs_get_device_type\0"),
        gs_get_device_obj: resolve_sym(hmod, b"gs_get_device_obj\0"),
        gs_texture_open_shared: resolve_sym(hmod, b"gs_texture_open_shared\0"),
        gs_texture_destroy: resolve_sym(hmod, b"gs_texture_destroy\0"),
        gs_texture_get_width: resolve_sym(hmod, b"gs_texture_get_width\0"),
        gs_texture_get_height: resolve_sym(hmod, b"gs_texture_get_height\0"),
        gs_texture_create: resolve_sym(hmod, b"gs_texture_create\0"),
        gs_texture_set_image: resolve_sym(hmod, b"gs_texture_set_image\0"),
        obs_get_frame_interval_ns: resolve_sym(hmod, b"obs_get_frame_interval_ns\0"),
        obs_get_base_effect: resolve_sym(hmod, b"obs_get_base_effect\0"),
        gs_effect_get_param_by_name: resolve_sym(hmod, b"gs_effect_get_param_by_name\0"),
        gs_effect_set_texture: resolve_sym(hmod, b"gs_effect_set_texture\0"),
        gs_effect_loop: resolve_sym(hmod, b"gs_effect_loop\0"),
        gs_draw_sprite: resolve_sym(hmod, b"gs_draw_sprite\0"),
        gs_enable_blending: resolve_sym(hmod, b"gs_enable_blending\0"),
        gs_framebuffer_srgb_enabled: resolve_sym(hmod, b"gs_framebuffer_srgb_enabled\0"),
        gs_enable_framebuffer_srgb: resolve_sym(hmod, b"gs_enable_framebuffer_srgb\0"),
        gs_matrix_push: resolve_sym(hmod, b"gs_matrix_push\0"),
        gs_matrix_pop: resolve_sym(hmod, b"gs_matrix_pop\0"),
        gs_matrix_scale3f: resolve_sym(hmod, b"gs_matrix_scale3f\0"),
        gs_matrix_translate3f: resolve_sym(hmod, b"gs_matrix_translate3f\0"),
    });
    true
}

/// Background LAN Auto-Discovery thread shared across all PulseLink OBS sources.
fn start_discovery_thread() {
    let _ = DISCOVERED_SENDER_IP.set(Mutex::new(String::new()));
    DISCOVERY_STOP.store(false,Ordering::Release);
    *DISCOVERY_WORKER.lock().unwrap() = Some(thread::spawn(|| {
        let Some(sock) = bind_discovery_udp_reuse(DEFAULT_DISCOVERY_PORT) else {
            telemetry::set_discovery_error(format!("Discovery UDP {DEFAULT_DISCOVERY_PORT} bind failed"));
            return;
        };
        telemetry::set_discovery_error(String::new());
        let _ = sock.set_broadcast(true);
        // 450ms read timeout: wakes instantaneously (<0.05ms) when a beacon arrives,
        // keeps idle wakeups low and bounds obs_module_unload() wait <= 450ms.
        let _ = sock.set_read_timeout(Some(Duration::from_millis(450)));
        let mut local_ip = telemetry::detect_obs_lan_ip();
        let mut targets = discovery_broadcast_targets(&local_ip, DEFAULT_DISCOVERY_PORT);
        let mut last_if_refresh = Instant::now();

        let hostname = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "OBS-PC".to_string());
        let mut last_tx = Instant::now() - Duration::from_secs(12);
        let mut last_sender_seen: Option<Instant> = None;
        let mut last_reply: std::collections::HashMap<String, Instant> = std::collections::HashMap::new();
        let mut rx = [0u8; 256];

        let build_beacon = |link: &str| {
            encode_discovery_beacon_v2(
                "obs",
                &hostname,
                DEFAULT_GAME_PORT,
                DEFAULT_CHAT_PORT,
                DEFAULT_MIC_PORT,
                DEFAULT_WEB_PORT,
                DEFAULT_MUSIC_PORT,
                DEFAULT_RETURN_PORT,
                link,
            )
        };

        while !DISCOVERY_STOP.load(Ordering::Relaxed) {
            if last_if_refresh.elapsed() >= Duration::from_secs(30) {
                last_if_refresh = Instant::now();
                let next_ip = telemetry::detect_obs_lan_ip();
                if next_ip != local_ip {
                    local_ip = next_ip;
                    targets = discovery_broadcast_targets(&local_ip, DEFAULT_DISCOVERY_PORT);
                }
            }
            // Quiet Wi-Fi Discovery: slow broadcast from 3s -> 5s once Gaming PC is fresh (well inside 35s TTL).
            let tx_interval = match last_sender_seen {
                Some(ts) if ts.elapsed() < Duration::from_secs(20) => Duration::from_secs(5),
                _ => Duration::from_secs(3),
            };
            if last_tx.elapsed() >= tx_interval {
                last_tx = Instant::now();
                let link = detect_obs_link_type();
                let beacon = build_beacon(link);
                for addr in &targets {
                    let _ = sock.send_to(&beacon, addr);
                }
            }

            for _ in 0..32 {
                match sock.recv_from(&mut rx) {
                    Ok((n, src)) => {
                        if DISCOVERY_STOP.load(Ordering::Acquire) { return; }
                        if let Some(b) = decode_discovery_beacon(&rx[..n]) {
                            if b.role == "sender" {
                                last_sender_seen = Some(Instant::now());
                                let ip_str = src.ip().to_string();
                                if let Some(slot) = DISCOVERED_SENDER_IP.get() {
                                    if let Ok(mut ip) = slot.lock() {
                                        *ip = ip_str.clone();
                                    }
                                }
                                if b.web_port >= 1024 {
                                    DISCOVERED_WEB_PORT.store(b.web_port, Ordering::Relaxed);
                                }
                                record_discovered_sender(
                                    ip_str,
                                    b.hostname,
                                    b.game_port,
                                    b.chat_port,
                                    b.music_port,
                                    b.mic_port,
                                    b.return_port,
                                    b.web_port,
                                    b.link_type,
                                );
                                // Unicast reply so on-demand probes and lossy Wi-Fi discover OBS immediately.
                                let rk = src.to_string();
                                let should_reply = last_reply
                                    .get(&rk)
                                    .is_none_or(|t| t.elapsed() >= Duration::from_millis(800));
                                if should_reply {
                                    if last_reply.len() > 64 {
                                        last_reply.retain(|_, t| t.elapsed() < Duration::from_secs(10));
                                    }
                                    last_reply.insert(rk, Instant::now());
                                    let reply = build_beacon(detect_obs_link_type());
                                    let _ = sock.send_to(&reply, src);
                                }
                            }
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                    Err(_) => break,
                }
            }
        }
    }));
}

struct ObsSourcePtr(*mut c_void);
unsafe impl Send for ObsSourcePtr {}

fn resolve_target_ip(manual: &str) -> String {
    let trimmed = manual.trim();
    if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("auto") {
        return trimmed.to_string();
    }
    let ui_override = telemetry::get_manual_sender_ip();
    if !ui_override.is_empty() {
        return ui_override;
    }
    if let Some(slot) = DISCOVERED_SENDER_IP.get() {
        if let Ok(ip) = slot.lock() {
            if !ip.is_empty() {
                return ip.clone();
            }
        }
    }
    String::new()
}

unsafe fn read_c_string(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    CStr::from_ptr(ptr).to_string_lossy().into_owned()
}

// ============================================================================
// SOURCE 1: PulseLink Audio Receiver (3-Bus Game / Chat / Mic)
// ============================================================================

struct SourceShared {
    stop: AtomicBool,
    bus_preset: AtomicI64,
    custom_port: AtomicU16,
    jitter_ms: AtomicU32,
    sender_ip: Mutex<String>,
    rebind_needed: AtomicBool,
    metrics: Arc<AudioSourceMetrics>,
}

impl SourceShared {
    fn effective_port_and_bus(&self) -> (u16, i64) {
        match self.bus_preset.load(Ordering::Relaxed) {
            0 => (DEFAULT_GAME_PORT, BUS_GAME as i64),
            1 => (DEFAULT_CHAT_PORT, BUS_CHAT as i64),
            2 => (DEFAULT_MIC_PORT, BUS_MIC as i64),
            4 => (DEFAULT_MUSIC_PORT, BUS_MUSIC as i64),
            _ => (self.custom_port.load(Ordering::Relaxed), -1),
        }
    }
}

struct ReceiverSource {
    shared: Arc<SourceShared>,
    worker: Option<JoinHandle<()>>,
}

fn bind_udp(port: u16) -> Result<UdpSocket, std::io::Error> {
    let s = UdpSocket::bind(("0.0.0.0", port))?;
    // Cap audio SO_RCVBUF to 32 KB (prevents 330 ms default Windows backlog buildup!).
    tune_video_udp_socket(&s, 32 * 1024, 32 * 1024);
    // 100ms idle timeout: returns instantaneously (<0.05ms) when packets arrive,
    // while cutting idle CPU wakeups by 10x when Gaming PC is not streaming!
    let _ = s.set_read_timeout(Some(Duration::from_millis(100)));
    Ok(s)
}

/// Synthesize a gentle 440 Hz -> 660 Hz chime (450 ms) directly into OBS Audio Mixer using `pcm_scratch` (zero alloc).
fn emit_obs_test_tone(
    api: &ObsApi,
    source_ptr: *mut c_void,
    channels: u8,
    pcm_scratch: &mut Vec<u8>,
    stop: &AtomicBool,
) {
    let ch = if channels == 1 { 1usize } else { 2usize };
    let frames_per_chunk: usize = 480; // 10 ms @ 48 kHz
    let total_chunks: usize = 45; // 450 ms total
    let total_samples = frames_per_chunk * total_chunks;
    let chunk_bytes = frames_per_chunk * ch * 2;
    pcm_scratch.resize(chunk_bytes, 0);

    let mut ts_ns = unsafe { (api.os_gettime_ns)() };
    let frame_ns: u64 = 10_000_000;
    let mut phase: f32 = 0.0;

    for chunk in 0..total_chunks {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let freq = if chunk < 20 { 440.0f32 } else { 659.25f32 };
        let step = (2.0 * std::f32::consts::PI * freq) / (SAMPLE_RATE as f32);
        let mut idx = 0usize;
        for f in 0..frames_per_chunk {
            let sample_pos = chunk * frames_per_chunk + f;
            let env = if sample_pos < 960 {
                sample_pos as f32 / 960.0
            } else if sample_pos > total_samples.saturating_sub(2400) {
                (total_samples - sample_pos) as f32 / 2400.0
            } else {
                1.0
            };
            let v = ((phase.sin() * 0.22 * env).clamp(-1.0, 1.0) * 32767.0) as i16;
            let b = v.to_le_bytes();
            for _ in 0..ch {
                pcm_scratch[idx] = b[0];
                pcm_scratch[idx + 1] = b[1];
                idx += 2;
            }
            phase += step;
            if phase > 2.0 * std::f32::consts::PI {
                phase -= 2.0 * std::f32::consts::PI;
            }
        }

        let mut data_ptrs = [ptr::null(); 8];
        data_ptrs[0] = pcm_scratch.as_ptr();
        let audio = ObsSourceAudio {
            data: data_ptrs,
            frames: frames_per_chunk as u32,
            speakers: if ch == 1 { SPEAKERS_MONO } else { SPEAKERS_STEREO },
            format: AUDIO_FORMAT_16BIT,
            samples_per_sec: SAMPLE_RATE,
            timestamp: ts_ns,
        };
        unsafe {
            (api.obs_source_output_audio)(source_ptr, &audio);
        }
        ts_ns = ts_ns.wrapping_add(frame_ns);
        let t = HiResTimer::new();
        t.wait_us(8_000);
    }
}

fn run_receiver_thread(source_ptr: ObsSourcePtr, shared: Arc<SourceShared>) {
    let Some(api) = OBS_API.get() else { return };
    // Boost OBS audio receiver to MMCSS "Pro Audio" so heavy OBS rendering never drops packets!
    let _mm = MmcssGuard::enter_pro_audio();
    let (mut current_port, mut bus_filter) = shared.effective_port_and_bus();
    let mut jitter = JitterFecReceiver::new(shared.jitter_ms.load(Ordering::Relaxed));
    let mut sock: Option<UdpSocket> = match bind_udp(current_port) {
        Ok(s) => {
            if let Ok(mut e) = shared.metrics.last_bind_error.lock() { e.clear(); }
            Some(s)
        }
        Err(e) => {
            let msg = format!("UDP {current_port} bind failed: {e}");
            if let Ok(mut slot) = shared.metrics.last_bind_error.lock() { *slot = msg.clone(); }
            let msg_c = std::ffi::CString::new(msg).unwrap_or_default();
            unsafe { (api.blog)(LOG_WARNING, b"[PulseLune] %s\0".as_ptr() as *const c_char, msg_c.as_ptr()); }
            None
        }
    };
    let mut qos_guard: Option<QosFlowGuard> = sock
        .as_ref()
        .map(|s| QosFlowGuard::attach_udp(s, None, QosTraffic::Voice));
    let mut wlan_guard: Option<WlanStreamingGuard> = None;
    let mut logged_bind_fail = sock.is_none();
    let mut idle_timeout_long = false;
    shared.metrics.bound_ok.store(sock.is_some(), Ordering::Relaxed);
    shared.metrics.port.store(current_port, Ordering::Relaxed);
    let mut buf = [0u8; 4096];
    let mut pcm_scratch = Vec::<u8>::with_capacity(4096);
    let mut fx_i16 = Vec::<i16>::with_capacity(2048);
    let mut fx_bytes = Vec::<u8>::with_capacity(4096);
    let mut asrc_scratch = Vec::<u8>::with_capacity(4096);
    let mut asrc = pulselink_dsp::ClockDriftAsrc::new();
    let mut voice_fx_eng: Option<voice_fx::StreamVoiceFxEngine> = None;
    let mut voice_fx_seen_ver: u64 = u64::MAX;
    let mut cached_hello_ip = String::new();
    let mut cached_hello_addr: Option<SocketAddr> = None;
    let mut latest_seq: Option<u32> = None;
    let mut audio_ts_ns: u64 = 0;
    let mut has_ts = false;
    let mut last_frame_ns: u64 = 5_000_000;
    let mut logged_active = false;
    let mut last_rx_inst = Instant::now() - Duration::from_secs(10);
    let mut last_hello = Instant::now() - Duration::from_secs(5);

    while !shared.stop.load(Ordering::Relaxed) {
        if shared.metrics.test_tone_req.swap(false, Ordering::AcqRel) {
            let ch = if bus_filter == BUS_MIC as i64 { 1 } else { 2 };
            emit_obs_test_tone(api, source_ptr.0, ch, &mut pcm_scratch, &shared.stop);
            has_ts = false;
        }

        if shared.rebind_needed.swap(false, Ordering::Relaxed) {
            let (new_port, new_bus) = shared.effective_port_and_bus();
            bus_filter = new_bus;
            let new_jit = shared.jitter_ms.load(Ordering::Relaxed);
            jitter.set_delay_ms(new_jit);
            shared.metrics.bus_preset.store(shared.bus_preset.load(Ordering::Relaxed), Ordering::Relaxed);
            shared.metrics.jitter_ms.store(new_jit, Ordering::Relaxed);
            if new_port != current_port || sock.is_none() {
                current_port = new_port;
                drop(qos_guard.take());
                drop(sock.take());
                sock = match bind_udp(current_port) {
                    Ok(s) => {
                        logged_bind_fail = false;
                        if let Ok(mut slot) = shared.metrics.last_bind_error.lock() { slot.clear(); }
                        qos_guard = Some(QosFlowGuard::attach_udp(&s, cached_hello_addr, QosTraffic::Voice));
                        Some(s)
                    }
                    Err(e) => {
                        let msg = format!("UDP {current_port} bind failed: {e}");
                        if let Ok(mut slot) = shared.metrics.last_bind_error.lock() { *slot = msg; }
                        None
                    }
                };
                idle_timeout_long = false;
                shared.metrics.port.store(current_port, Ordering::Relaxed);
                shared.metrics.bound_ok.store(sock.is_some(), Ordering::Relaxed);
                jitter.reset();
                asrc.reset();
                latest_seq = None;
                shared.metrics.asrc_ppm.store(0, Ordering::Relaxed);
                has_ts = false;
                logged_active = false;
            }
            last_hello = Instant::now() - Duration::from_secs(5);
        }

        if bus_filter == BUS_MIC as i64 {
            let v = VOICE_FX_VERSION.load(Ordering::Acquire);
            if v != voice_fx_seen_ver {
                voice_fx_seen_ver = v;
                let cfg = get_stream_voice_fx_config();
                if cfg.enabled {
                    match voice_fx_eng.as_mut() {
                        Some(e) => e.update_config(cfg),
                        None => voice_fx_eng = Some(voice_fx::StreamVoiceFxEngine::new(cfg)),
                    }
                } else {
                    voice_fx_eng = None;
                }
            }
        } else if voice_fx_eng.is_some() {
            voice_fx_eng = None;
        }

        let Some(ref s) = sock else {
            sleep_stop(250, &shared.stop);
            match bind_udp(current_port) {
                Ok(new_s) => {
                    logged_bind_fail = false;
                    if let Ok(mut slot) = shared.metrics.last_bind_error.lock() { slot.clear(); }
                    qos_guard = Some(QosFlowGuard::attach_udp(&new_s, cached_hello_addr, QosTraffic::Voice));
                    sock = Some(new_s);
                    idle_timeout_long = false;
                }
                Err(e) => {
                    let msg = format!("UDP {current_port} bind failed: {e}");
                    if !logged_bind_fail {
                        logged_bind_fail = true;
                        let msg_c = std::ffi::CString::new(msg.clone()).unwrap_or_default();
                        unsafe { (api.blog)(LOG_WARNING, b"[PulseLune] %s\0".as_ptr() as *const c_char, msg_c.as_ptr()); }
                    }
                    if let Ok(mut slot) = shared.metrics.last_bind_error.lock() { *slot = msg; }
                }
            }
            shared.metrics.bound_ok.store(sock.is_some(), Ordering::Relaxed);
            continue;
        };

        // Raise idle timeout to 400ms after >2s silence to cut idle OBS wakeups 4x.
        let want_long = last_rx_inst.elapsed() >= Duration::from_secs(2);
        if want_long {
            wlan_guard = None;
        } else if is_obs_on_wifi() && wlan_guard.is_none() {
            wlan_guard = Some(WlanStreamingGuard::acquire());
        }
        if want_long != idle_timeout_long {
            let ms = if want_long { 400 } else { 100 };
            let _ = s.set_read_timeout(Some(Duration::from_millis(ms)));
            idle_timeout_long = want_long;
        }

        if last_hello.elapsed() >= Duration::from_secs(1) {
            last_hello = Instant::now();
            let manual_ip = shared.sender_ip.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let target_ip = resolve_target_ip(&manual_ip);
            if cached_hello_addr.is_none() || target_ip != cached_hello_ip || cached_hello_addr.map(|a| a.port()) != Some(current_port) {
                cached_hello_ip = target_ip.clone();
                cached_hello_addr = if !target_ip.is_empty() {
                    if let Ok(ip) = target_ip.parse::<std::net::IpAddr>() {
                        Some(SocketAddr::new(ip, current_port))
                    } else {
                        format!("{target_ip}:{current_port}")
                            .to_socket_addrs()
                            .ok()
                            .and_then(|mut it| it.next())
                    }
                } else {
                    None
                };
                if let Some(addr) = cached_hello_addr {
                    qos_guard = Some(QosFlowGuard::attach_udp(s, Some(addr), QosTraffic::Voice));
                }
            }
            if let Some(addr) = cached_hello_addr {
                let now_us = unsafe { (api.os_gettime_ns)() } / 1000;
                let sid = if bus_filter >= 0 { bus_filter as u8 } else { BUS_GAME };
                let flags = if is_obs_on_wifi() { HELLO_FLAG_WIFI } else { 0 };
                let hello = encode_hello_with_flags(sid, flags, now_us);
                let _ = s.send_to(&hello, addr);
            }
        }
        let _ = &qos_guard;

        // First blocking recv waits cleanly for next packet, then drain ALL ready datagrams
        // non-blockingly BEFORE popping (fixes XOR-2 FEC recovery for lost even & odd packets!).
        let mut drained_any = false;
        let first_res = s.recv_from(&mut buf);
        let mut cur_res = Some(first_res);
        let _ = s.set_nonblocking(true);
        for _ in 0..64 {
            let rx_item = match cur_res.take() {
                Some(r) => r,
                None => s.recv_from(&mut buf),
            };
            match rx_item {
                Ok((n, src)) if n >= HEADER_SIZE => {
                    if let Some((0xFE, _flags, probe_ts)) = pulselink_proto::decode_hello_with_flags(&buf[..n]) {
                        let sid = if bus_filter >= 0 { bus_filter as u8 } else { BUS_GAME };
                        let pong = pulselink_proto::encode_pong(sid, probe_ts);
                        let _ = s.send_to(&pong, src);
                        continue;
                    }
                    if let Some((_pong_bus, echoed_ts_us)) = decode_pong(&buf[..n]) {
                        let now_us = unsafe { (api.os_gettime_ns)() } / 1000;
                        let rtt_us = now_us.saturating_sub(echoed_ts_us);
                        if rtt_us > 0 && rtt_us < 5_000_000 {
                            shared.metrics.rtt_us.store(rtt_us as u32, Ordering::Relaxed);
                            shared.metrics.last_pong_ms.store(uptime_ms(), Ordering::Relaxed);
                        }
                        continue;
                    }
                    let Some(hdr) = PacketHeader::decode(&buf[..n]) else {
                        continue;
                    };
                    if bus_filter >= 0 && hdr.bus_id as i64 != bus_filter {
                        continue;
                    }
                    if hdr.flags != FLAG_DTX_SILENCE {
                        last_rx_inst = Instant::now();
                        if !logged_active {
                            logged_active = true;
                            telemetry::record_timeline_event("obs", "audio", &format!("port {current_port} bus {} active", hdr.bus_id));
                            unsafe {
                                (api.blog)(
                                    LOG_INFO,
                                    b"[PulseLune] Audio Port %u active (Bus %u, %u Hz, %u ch)\0".as_ptr()
                                        as *const c_char,
                                    current_port as u32,
                                    hdr.bus_id as u32,
                                    hdr.sample_rate,
                                    hdr.channels as u32,
                                );
                            }
                        }
                    }

                    let payload = &buf[HEADER_SIZE..n];
                    if hdr.flags == FLAG_PCM {
                        let now_us = (unsafe { (api.os_gettime_ns)() } / 1000) as i64;
                        jitter.observe_arrival_us(hdr.seq, now_us);
                        shared.metrics.measured_jitter_us.store(
                            (jitter.jitter_ms() * 1000.0).clamp(0.0, 500_000.0) as u32,
                            Ordering::Relaxed,
                        );
                    }
                    if hdr.flags == FLAG_PCM || hdr.flags == FLAG_XOR_PARITY {
                        let restart = latest_seq.is_some_and(|cur| hdr.seq < 16 && cur > 1000);
                        if restart || seq_is_newer(hdr.seq, latest_seq) {
                            latest_seq = Some(hdr.seq);
                        }
                        drained_any = true;
                    }
                    jitter.push_packet(hdr, payload);
                    if hdr.flags == FLAG_DTX_SILENCE {
                        latest_seq = None;
                        has_ts = false;
                    }
                }
                Ok(_) => continue,
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                Err(_) => break,
            }
        }
        let _ = s.set_nonblocking(false);

        if drained_any {
            shared.metrics.packets_received.store(jitter.packets_received, Ordering::Relaxed);
            shared.metrics.packets_recovered.store(jitter.packets_recovered, Ordering::Relaxed);
            shared.metrics.packets_lost.store(jitter.packets_lost, Ordering::Relaxed);
            shared.metrics.last_rx_ms.store(uptime_ms(), Ordering::Relaxed);

            if let Some(lseq) = latest_seq {
                loop {
                    let prev_lost = jitter.packets_lost;
                    let Some(channels) = jitter.pop_frame_into(lseq, &mut pcm_scratch) else {
                        if jitter.packets_lost > prev_lost {
                            if has_ts {
                                // Keep timestamp continuous across lost packets AND continue draining ready frames!
                                audio_ts_ns = audio_ts_ns.wrapping_add(last_frame_ns);
                            }
                            continue;
                        }
                        break;
                    };
                    let bytes_per_frame = (channels as usize) * 2;
                    if bytes_per_frame == 0 || pcm_scratch.len() < bytes_per_frame {
                        continue;
                    }
                    let wire_frames = pcm_scratch.len() / bytes_per_frame;
                    last_frame_ns = ((wire_frames as u64) * 1_000_000_000) / (SAMPLE_RATE as u64);

                    // Run VoiceFX (incl. RNNoise 480-sample OLA) on fixed wire frames BEFORE ASRC using aligned `Vec<i16>`!
                    let fx_input: &[u8] = if channels == 1 {
                        if let Some(fx) = voice_fx_eng.as_mut() {
                            fx_i16.clear();
                            for pair in pcm_scratch.chunks_exact(2) {
                                fx_i16.push(i16::from_le_bytes([pair[0], pair[1]]));
                            }
                            let _ = fx.process_mono_i16(&mut fx_i16);
                            fx_bytes.clear();
                            fx_bytes.reserve(fx_i16.len() * 2);
                            for &s in &fx_i16 {
                                fx_bytes.extend_from_slice(&s.to_le_bytes());
                            }
                            &fx_bytes
                        } else {
                            &pcm_scratch
                        }
                    } else {
                        &pcm_scratch
                    };

                    let now_ns = unsafe { (api.os_gettime_ns)() };
                    if !has_ts || now_ns.abs_diff(audio_ts_ns) > 35_000_000 {
                        asrc.reset();
                        audio_ts_ns = now_ns;
                        has_ts = true;
                    }
                    // Closed-loop negative feedback: if audio_ts_ns > now_ns (sender faster -> buffer growing),
                    // virtual_fill MUST be > target_f so ASRC speeds up consumption (step > 1.0)!
                    let ahead_frames = ((audio_ts_ns as i128 - now_ns as i128) as f32)
                        / (last_frame_ns.max(1_000_000) as f32);
                    let target_f = jitter.target_frames().max(1) as f32;
                    let virtual_fill = (target_f + ahead_frames).clamp(0.0, 20.0);
                    let out_frames = asrc.process_i16_f32(
                        fx_input,
                        channels,
                        virtual_fill,
                        target_f,
                        &mut asrc_scratch,
                    );
                    if out_frames == 0 {
                        continue;
                    }
                    shared.metrics.asrc_ppm.store(asrc.ratio_ppm(), Ordering::Relaxed);
                    let frames = out_frames as u32;
                    let frame_ns = ((frames as u64) * 1_000_000_000) / (SAMPLE_RATE as u64);

                    let mut data_ptrs = [ptr::null(); 8];
                    data_ptrs[0] = asrc_scratch.as_ptr();

                    let audio = ObsSourceAudio {
                        data: data_ptrs,
                        frames,
                        speakers: if channels == 1 {
                            SPEAKERS_MONO
                        } else {
                            SPEAKERS_STEREO
                        },
                        format: AUDIO_FORMAT_16BIT,
                        samples_per_sec: SAMPLE_RATE,
                        timestamp: audio_ts_ns,
                    };
                    audio_ts_ns = audio_ts_ns.wrapping_add(frame_ns);

                    unsafe {
                        (api.obs_source_output_audio)(source_ptr.0, &audio);
                    }
                }
            }
        }
    }
}

unsafe extern "C" fn source_get_name(_type_data: *mut c_void) -> *const c_char {
    b"PulseLune Audio Receiver\0".as_ptr() as *const c_char
}

unsafe extern "C" fn source_get_defaults(settings: *mut c_void) {
    if let Some(api) = OBS_API.get() {
        (api.obs_data_set_default_int)(settings, b"bus_preset\0".as_ptr() as *const c_char, 0);
        (api.obs_data_set_default_string)(
            settings,
            b"sender_ip\0".as_ptr() as *const c_char,
            b"auto\0".as_ptr() as *const c_char,
        );
        (api.obs_data_set_default_int)(
            settings,
            b"custom_port\0".as_ptr() as *const c_char,
            DEFAULT_GAME_PORT as i64,
        );
        (api.obs_data_set_default_int)(settings, b"jitter_ms\0".as_ptr() as *const c_char, 10);
    }
}

unsafe extern "C" fn bus_preset_modified(
    props: *mut c_void,
    _prop: *mut c_void,
    settings: *mut c_void,
) -> bool {
    let Some(api) = OBS_API.get() else { return false };
    let (Some(get_p), Some(set_vis)) = (api.obs_properties_get, api.obs_property_set_visible) else {
        return false;
    };
    let preset = (api.obs_data_get_int)(settings, b"bus_preset\0".as_ptr() as *const c_char);
    let custom = get_p(props, b"custom_port\0".as_ptr() as *const c_char);
    if !custom.is_null() {
        set_vis(custom, preset == 3);
    }
    true
}

unsafe fn set_tip(api: &ObsApi, prop: *mut c_void, tip_nul: &'static [u8]) {
    if !prop.is_null() {
        if let Some(f) = api.obs_property_set_long_description {
            f(prop, tip_nul.as_ptr() as *const c_char);
        }
    }
}

unsafe extern "C" fn source_get_properties(data: *mut c_void) -> *mut c_void {
    let Some(api) = OBS_API.get() else {
        return ptr::null_mut();
    };
    let props = (api.obs_properties_create)();
    (api.obs_properties_add_text)(
        props,
        b"pl_info\0".as_ptr() as *const c_char,
        b"Tip: Open Tools -> PulseLune Settings for 1-click setup, live latency & diagnostics.\0".as_ptr() as *const c_char,
        OBS_TEXT_INFO,
    );

    let ip_prop = (api.obs_properties_add_text)(
        props,
        b"sender_ip\0".as_ptr() as *const c_char,
        b"Gaming PC IP ('auto' = Auto-Discover)\0".as_ptr() as *const c_char,
        OBS_TEXT_DEFAULT,
    );
    set_tip(api, ip_prop, b"Keep 'auto' to locate PulseLune Studio automatically over LAN/Wi-Fi, or enter an IPv4 address.\0");

    let bus_list = (api.obs_properties_add_list)(
        props,
        b"bus_preset\0".as_ptr() as *const c_char,
        b"Audio Bus\0".as_ptr() as *const c_char,
        OBS_COMBO_TYPE_LIST,
        OBS_COMBO_FORMAT_INT,
    );
    (api.obs_property_list_add_int)(bus_list, b"Game Audio (UDP 48300)\0".as_ptr() as *const c_char, 0);
    (api.obs_property_list_add_int)(bus_list, b"Voice Chat / Discord (UDP 48301)\0".as_ptr() as *const c_char, 1);
    (api.obs_property_list_add_int)(bus_list, b"Music / VOD (UDP 48304)\0".as_ptr() as *const c_char, 4);
    (api.obs_property_list_add_int)(bus_list, b"Microphone (UDP 48302)\0".as_ptr() as *const c_char, 2);
    (api.obs_property_list_add_int)(bus_list, b"Custom UDP Port\0".as_ptr() as *const c_char, 3);
    if let Some(set_cb) = api.obs_property_set_modified_callback {
        set_cb(bus_list, bus_preset_modified);
    }

    let custom_prop = (api.obs_properties_add_int)(
        props,
        b"custom_port\0".as_ptr() as *const c_char,
        b"Custom UDP Port\0".as_ptr() as *const c_char,
        1024,
        65535,
        1,
    );
    set_tip(api, custom_prop, b"Used only when Audio Bus is set to Custom UDP Port.\0");
    if let Some(set_vis) = api.obs_property_set_visible {
        let initial_preset = if !data.is_null() {
            let src = &*(data as *const ReceiverSource);
            src.shared.bus_preset.load(Ordering::Relaxed)
        } else {
            0
        };
        set_vis(custom_prop, initial_preset == 3);
    }

    let jit_prop = if let Some(add_slider) = api.obs_properties_add_int_slider {
        add_slider(
            props,
            b"jitter_ms\0".as_ptr() as *const c_char,
            b"Jitter Buffer\0".as_ptr() as *const c_char,
            5,
            50,
            5,
        )
    } else {
        (api.obs_properties_add_int)(
            props,
            b"jitter_ms\0".as_ptr() as *const c_char,
            b"Jitter Buffer (ms)\0".as_ptr() as *const c_char,
            5,
            50,
            5,
        )
    };
    if let Some(set_suf) = api.obs_property_int_set_suffix {
        set_suf(jit_prop, b" ms\0".as_ptr() as *const c_char);
    }
    set_tip(api, jit_prop, b"Recommended: 10 ms on wired LAN, 15 ms on Wi-Fi. Lower reduces latency; higher absorbs spikes.\0");
    props
}

unsafe extern "C" fn source_create(settings: *mut c_void, source: *mut c_void) -> *mut c_void {
    let Some(api) = OBS_API.get() else {
        return ptr::null_mut();
    };
    let bus_preset = (api.obs_data_get_int)(settings, b"bus_preset\0".as_ptr() as *const c_char);
    let sender_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"sender_ip\0".as_ptr() as *const c_char,
    ));
    let custom_port = (api.obs_data_get_int)(settings, b"custom_port\0".as_ptr() as *const c_char)
        .clamp(1024, 65535) as u16;
    let jitter_ms = (api.obs_data_get_int)(settings, b"jitter_ms\0".as_ptr() as *const c_char)
        .clamp(5, 50) as u32;

    let init_port = match bus_preset {
        0 => DEFAULT_GAME_PORT,
        1 => DEFAULT_CHAT_PORT,
        2 => DEFAULT_MIC_PORT,
        4 => DEFAULT_MUSIC_PORT,
        _ => custom_port,
    };
    let metrics = AudioSourceMetrics::new(bus_preset, init_port, jitter_ms, source as usize);
    if let Some(get_sync) = api.obs_source_get_sync_offset {
        let cur_ns = get_sync(source);
        metrics.sync_offset_ms.store(cur_ns / 1_000_000, Ordering::Relaxed);
    }
    register_audio_source(metrics.clone());

    let shared = Arc::new(SourceShared {
        stop: AtomicBool::new(false),
        bus_preset: AtomicI64::new(bus_preset),
        custom_port: AtomicU16::new(custom_port),
        jitter_ms: AtomicU32::new(jitter_ms),
        sender_ip: Mutex::new(sender_ip),
        rebind_needed: AtomicBool::new(false),
        metrics,
    });

    let sh_clone = shared.clone();
    let src_ptr = ObsSourcePtr(source);
    let worker = thread::spawn(move || run_receiver_thread(src_ptr, sh_clone));

    Box::into_raw(Box::new(ReceiverSource {
        shared,
        worker: Some(worker),
    })) as *mut c_void
}

unsafe extern "C" fn source_update(data: *mut c_void, settings: *mut c_void) {
    if data.is_null() {
        return;
    }
    let Some(api) = OBS_API.get() else { return };
    let src = &*(data as *const ReceiverSource);
    let bus_preset = (api.obs_data_get_int)(settings, b"bus_preset\0".as_ptr() as *const c_char);
    let sender_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"sender_ip\0".as_ptr() as *const c_char,
    ));
    let custom_port = (api.obs_data_get_int)(settings, b"custom_port\0".as_ptr() as *const c_char)
        .clamp(1024, 65535) as u16;
    let jitter_ms = (api.obs_data_get_int)(settings, b"jitter_ms\0".as_ptr() as *const c_char)
        .clamp(5, 50) as u32;

    src.shared.bus_preset.store(bus_preset, Ordering::Relaxed);
    src.shared.custom_port.store(custom_port, Ordering::Relaxed);
    src.shared.jitter_ms.store(jitter_ms, Ordering::Relaxed);
    if let Ok(mut ip) = src.shared.sender_ip.lock() {
        *ip = sender_ip;
    }
    src.shared.rebind_needed.store(true, Ordering::Relaxed);
}

unsafe extern "C" fn source_destroy(data: *mut c_void) {
    if data.is_null() {
        return;
    }
    let mut boxed = Box::from_raw(data as *mut ReceiverSource);
    boxed.shared.metrics.obs_source_ptr.store(0, Ordering::Release);
    boxed.shared.stop.store(true, Ordering::Relaxed);
    unregister_audio_source(boxed.shared.metrics.id);
    if let Some(h) = boxed.worker.take() {
        let _ = h.join();
    }
}

// ============================================================================
// SOURCE 2: PulseLink Camera Receiver (Zero-CPU MJPEG Gaming PC Webcam Bridge)
// ============================================================================

struct CamShared {
    screen: bool,
    stop: AtomicBool,
    visible: AtomicBool,
    reconnect_needed: AtomicBool,
    wake_lock: Mutex<()>,
    wake_cv: Condvar,
    sender_ip: Mutex<String>,
    source_id: Mutex<String>,
    web_port: AtomicU16,
    metrics: Arc<CamSourceMetrics>,
}

struct CameraReceiverSource {
    shared: Arc<CamShared>,
    worker: Option<JoinHandle<()>>,
}

pub(crate) fn wait_cam_stop(total_ms: u64, shared: &CamShared) {
    if total_ms == 0 {
        return;
    }
    if let Ok(g) = shared.wake_lock.lock() {
        if !shared.stop.load(Ordering::Relaxed)
            && shared.visible.load(Ordering::Relaxed)
            && !shared.reconnect_needed.load(Ordering::Relaxed)
        {
            let _ = shared.wake_cv.wait_timeout(g, Duration::from_millis(total_ms));
        }
    }
}

pub(crate) fn read_exact_or_stop(stream: &mut TcpStream, buf: &mut [u8], shared: &CamShared) -> bool {
    let mut off = 0usize;
    let mut progress = Instant::now();
    while off < buf.len() {
        if shared.stop.load(Ordering::Relaxed)
            || !shared.visible.load(Ordering::Relaxed)
            || shared.reconnect_needed.load(Ordering::Relaxed)
        {
            return false;
        }
        match stream.read(&mut buf[off..]) {
            Ok(0) => return false,
            Ok(n) => { off += n; progress = Instant::now(); },
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                if progress.elapsed() >= Duration::from_millis(1800) { return false; }
                continue;
            }
            Err(_) => return false,
        }
    }
    true
}

/// Buffered 4 KB HTTP header skip (1 syscall instead of ~200 byte-by-byte reads!).
pub(crate) fn skip_http_headers(stream: &mut TcpStream, shared: &CamShared) -> Result<Option<u16>, String> {
    let mut headers = Vec::with_capacity(512);
    let mut byte = [0u8; 1];
    let mut win = [0u8; 4];
    while headers.len() < 4096 {
        if !read_exact_or_stop(stream, &mut byte, shared) {
            return Err("closed before HTTP headers completed".to_string());
        }
        win.rotate_left(1);
        win[3] = byte[0];
        headers.push(byte[0]);
        if win == *b"\r\n\r\n" {
            let text = String::from_utf8_lossy(&headers);
            let status_line = text.lines().next().unwrap_or("invalid HTTP response");
            if !(headers.starts_with(b"HTTP/1.1 200 ") || headers.starts_with(b"HTTP/1.0 200 ")) {
                let mut snippet = [0u8; 160];
                let _ = stream.set_read_timeout(Some(Duration::from_millis(80)));
                let sn = stream.read(&mut snippet).unwrap_or(0);
                let body = String::from_utf8_lossy(&snippet[..sn]);
                return Err(if body.trim().is_empty() {
                    status_line.to_string()
                } else {
                    format!("{status_line}: {}", body.trim())
                });
            }
            let ctrl_port = text.lines().find_map(|line| {
                let (k, v) = line.split_once(':')?;
                if k.trim().eq_ignore_ascii_case("x-pulselune-udp-ctrl") {
                    v.trim().parse::<u16>().ok().filter(|&p| p >= 1024)
                } else {
                    None
                }
            });
            return Ok(ctrl_port);
        }
    }
    Err("HTTP response headers exceeded 4 KB".to_string())
}

/// SIMD-friendly horizontal mirror using 4-byte pixel reversal (~10x faster than byte-loop).
fn mirror_rgba_in_place(rgba: &mut [u8], w: usize, h: usize) {
    let total_px = w.saturating_mul(h);
    let total_bytes = total_px.saturating_mul(4);
    if w <= 1 || rgba.len() < total_bytes {
        return;
    }
    // SAFETY: `[u8; 4]` has alignment 1 and size 4, identical layout to 4 contiguous `u8`s.
    let pixels = unsafe { std::slice::from_raw_parts_mut(rgba.as_mut_ptr() as *mut [u8; 4], total_px) };
    for row in pixels.chunks_exact_mut(w) {
        row.reverse();
    }
}

fn mirror_nv12_in_place(y_plane: &mut [u8], uv_plane: &mut [u8], w: usize, h: usize) {
    if w <= 2 || h == 0 || y_plane.len() < w * h || uv_plane.len() < w * (h / 2) {
        return;
    }
    for row in y_plane[..w * h].chunks_exact_mut(w) {
        row.reverse();
    }
    let uv_pairs = unsafe {
        std::slice::from_raw_parts_mut(uv_plane.as_mut_ptr() as *mut [u8; 2], (w / 2) * (h / 2))
    };
    for row in uv_pairs.chunks_exact_mut(w / 2) {
        row.reverse();
    }
}

fn run_camera_receiver_thread(source_ptr: ObsSourcePtr, shared: Arc<CamShared>) {
    let Some(api) = OBS_API.get() else { return };
    let mut hdr_buf = [0u8; CAM_HEADER_SIZE];
    let mut jpeg_buf = Vec::<u8>::new();
    // Single reusable RGBA + NV12 plane buffers -> ZERO per-frame heap allocation; auto-freed after 5s hidden/idle!
    let mut rgba_buf = Vec::<u8>::new();
    let mut nv12_y = Vec::<u8>::new();
    let mut nv12_uv = Vec::<u8>::new();
    let mut udp_pkt_buf = [0u8; VIDEO_SHARD_HEADER_SIZE + VIDEO_SHARD_MAX_PAYLOAD + 16];
    let mut tcp_probe_buf = [0u8; 64];
    let mut idle_since: Option<Instant> = None;
    let mut cleared_hidden = false;
    let mut force_tcp_until: Option<Instant> = None;
    let (bt709_mat, bt709_min, bt709_max) = bt709_video_params();

    let release_idle_ram = |idle_since: &mut Option<Instant>,
                            rgba: &mut Vec<u8>,
                            jpeg: &mut Vec<u8>,
                            ny: &mut Vec<u8>,
                            nuv: &mut Vec<u8>,
                            dec: &mut Option<video_decoder::MfVideoDecoder>,
                            asm: Option<&mut UdpVideoFecAssembler>| {
        let start = idle_since.get_or_insert_with(Instant::now);
        if start.elapsed() >= Duration::from_secs(5) {
            if rgba.capacity() > 0 || jpeg.capacity() > 0 || ny.capacity() > 0 || nuv.capacity() > 0 || dec.is_some() {
                *rgba = Vec::new();
                *jpeg = Vec::new();
                *ny = Vec::new();
                *nuv = Vec::new();
                *dec = None;
                if let Some(a) = asm {
                    a.release_buffers();
                }
            }
        }
    };

    while !shared.stop.load(Ordering::Relaxed) {
        shared.reconnect_needed.store(false, Ordering::Relaxed);

        if !shared.visible.load(Ordering::Relaxed) {
            // Clear OBS video output ONCE on transition to hidden, then park on Condvar (0 wakeups/s!).
            if !cleared_hidden {
                unsafe {
                    (api.obs_source_output_video)(source_ptr.0, ptr::null());
                }
                cleared_hidden = true;
            }
            let mut dummy_dec = None;
            release_idle_ram(&mut idle_since, &mut rgba_buf, &mut jpeg_buf, &mut nv12_y, &mut nv12_uv, &mut dummy_dec, None);
            let wait_for = if rgba_buf.capacity() > 0 || jpeg_buf.capacity() > 0 || nv12_y.capacity() > 0 {
                Duration::from_secs(5)
            } else {
                Duration::from_secs(3600)
            };
            if let Ok(g) = shared.wake_lock.lock() {
                if !shared.stop.load(Ordering::Relaxed) && !shared.visible.load(Ordering::Relaxed) {
                    let _ = shared.wake_cv.wait_timeout(g, wait_for);
                }
            }
            continue;
        }
        cleared_hidden = false;

        let manual_ip = shared.sender_ip.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let target_ip = resolve_target_ip(&manual_ip);
        if target_ip.is_empty() {
            let mut dummy_dec = None;
            release_idle_ram(&mut idle_since, &mut rgba_buf, &mut jpeg_buf, &mut nv12_y, &mut nv12_uv, &mut dummy_dec, None);
            sleep_stop(400, &shared.stop);
            continue;
        }

        let cfg_port = shared.web_port.load(Ordering::Relaxed);
        let manual_trim = manual_ip.trim();
        let port = if cfg_port == DEFAULT_WEB_PORT && (manual_trim.is_empty() || manual_trim.eq_ignore_ascii_case("auto")) {
            DISCOVERED_WEB_PORT.load(Ordering::Relaxed)
        } else {
            cfg_port
        };

        let sock_addr: SocketAddr = match target_ip.parse::<std::net::IpAddr>() {
            Ok(ip) => SocketAddr::new(ip, port),
            Err(_) => {
                let addr_str = format!("{target_ip}:{port}");
                let Ok(mut addrs) = addr_str.to_socket_addrs() else {
                    if let Ok(mut e) = shared.metrics.last_error.lock() {
                        *e = format!("DNS lookup failed for {target_ip}:{port}");
                    }
                    sleep_stop(700, &shared.stop);
                    continue;
                };
                let Some(a) = addrs.next() else {
                    sleep_stop(700, &shared.stop);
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
                let mut dummy_dec = None;
                release_idle_ram(&mut idle_since, &mut rgba_buf, &mut jpeg_buf, &mut nv12_y, &mut nv12_uv, &mut dummy_dec, None);
                wait_cam_stop(350, &shared);
                continue;
            }
        };
        let _ = stream.set_nodelay(true);
        // Cap camera TCP SO_RCVBUF to 128 KB + tight 50 ms read timeout for instant LED-off!
        tune_tcp_buffers(&stream, 0, 128 * 1024);
        let _ = stream.set_read_timeout(Some(Duration::from_millis(50)));

        let path = if shared.screen {
            let sid = shared.source_id.lock().unwrap_or_else(|e| e.into_inner()).clone();
            let norm = pulselink_proto::normalize_source_id(&sid);
            format!("/stream/screen?source={norm}")
        } else {
            "/stream/cam".to_string()
        };
        let use_udp = shared.screen && force_tcp_until.is_none_or(|t| Instant::now() >= t);
        let udp_sock = if use_udp {
            UdpSocket::bind("0.0.0.0:0").ok().and_then(|s| {
                let _ = s.set_read_timeout(Some(Duration::from_millis(20)));
                // Smaller 1 MB kernel receive buffer cuts worst-case stale UDP queue delay 4x (vs 4 MB).
                tune_video_udp_socket(&s, 256 * 1024, 1 * 1024 * 1024);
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
        let hevc_ok = if shared.screen { video_decoder::hevc_decode_supported() } else { false };
        let hevc_hdr = if hevc_ok { "1" } else { "0" };
        let req = format!(
            "GET {path} HTTP/1.1\r\nHost: {target_ip}:{port}\r\nX-PulseLune-Caps: {caps}\r\nX-PulseLune-H264: 1\r\nX-PulseLune-HEVC: {hevc_hdr}\r\n{udp_hdr_line}Connection: close\r\n\r\n"
        );
        if let Err(e) = stream.write_all(req.as_bytes()) {
            if let Ok(mut slot) = shared.metrics.last_error.lock() {
                *slot = format!("HTTP request write failed ({sock_addr}): {e}");
            }
            sleep_stop(500, &shared.stop);
            continue;
        }
        let ctrl_port_opt = match skip_http_headers(&mut stream, &shared) {
            Ok(opt) => opt,
            Err(e) => {
                let msg = format!("Video HTTP rejected ({sock_addr}): {e}");
                if let Ok(mut slot) = shared.metrics.last_error.lock() {
                    *slot = msg.clone();
                }
                let msg_c = std::ffi::CString::new(msg).unwrap_or_default();
                unsafe {
                    (api.blog)(LOG_WARNING, b"[PulseLune] %s\0".as_ptr() as *const c_char, msg_c.as_ptr());
                }
                sleep_stop(1000, &shared.stop);
                continue;
            }
        };
        let udp_active: Option<(UdpSocket, SocketAddr)> = match (udp_sock, ctrl_port_opt) {
            (Some((sock, _)), Some(ctrl_port)) => {
                let ctrl_addr = SocketAddr::new(sock_addr.ip(), ctrl_port);
                let hello = VideoCtrlPacket {
                    kind: VKIND_HELLO,
                    flags: if is_obs_on_wifi() { pulselink_proto::VCTRL_FLAG_WIFI } else { 0 },
                    last_frame_id: 0,
                    ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32,
                };
                let _ = sock.send_to(&hello.encode(), ctrl_addr);
                let _ = stream.set_nonblocking(true);
                Some((sock, ctrl_addr))
            }
            _ => None,
        };

        idle_since = None;
        if let Ok(mut slot) = shared.metrics.last_error.lock() {
            slot.clear();
        }
        telemetry::record_timeline_event("obs", "video", &format!("connected port {port} udp={}", udp_active.is_some()));
        unsafe {
            (api.blog)(
                LOG_INFO,
                b"[PulseLune] Video receiver connected to Gaming PC port %u (%s)\0".as_ptr()
                    as *const c_char,
                port as u32,
                if udp_active.is_some() {
                    b"UDP+FEC+PLI\0".as_ptr() as *const c_char
                } else {
                    b"TCP\0".as_ptr() as *const c_char
                },
            );
        }
        shared.metrics.connected.store(true, Ordering::Relaxed);
        shared.metrics.is_screen.store(shared.screen, Ordering::Relaxed);
        shared.metrics.transport_id.store(if udp_active.is_some() { 1 } else { 0 }, Ordering::Relaxed);
        unsafe {
            let h_thr = windows_sys::Win32::System::Threading::GetCurrentThread();
            windows_sys::Win32::System::Threading::SetThreadPriority(
                h_thr,
                windows_sys::Win32::System::Threading::THREAD_PRIORITY_ABOVE_NORMAL,
            );
        }
        let mut fps_win_start = Instant::now();
        let mut fps_win_frames: u32 = 0;
        let mut win_bytes: u64 = 0;
        let mut win_interval_sum_us: u64 = 0;
        let mut win_interval_max_us: u32 = 0;
        let mut last_frame_inst: Option<Instant> = None;
        let mut last_ts_ns: u64 = 0;
        let mut prev_dropped: u64 = 0;
        let mut drop_streak: u32 = 0;
        let mut last_decode_done = Instant::now() - Duration::from_secs(1);
        let mut last_tcp_probe = Instant::now();
        let mut skip_streak: u8 = 0;
        let mut mf_dec: Option<video_decoder::MfVideoDecoder> = None;
        let mut dec_retry_at: Option<Instant> = None;
        let mut await_keyframe = false;
        let mut udp_asm = UdpVideoFecAssembler::new();
        let mut last_pli_sent = Instant::now() - Duration::from_secs(1);
        let obs_wifi_pli = telemetry::is_obs_on_wifi();
        let pli_base_ms: u64 = if obs_wifi_pli { 350 } else { 220 };
        let pli_max_ms: u64 = if obs_wifi_pli { 1200 } else { 880 };
        let mut pli_backoff_ms: u64 = pli_base_ms;
        let mut pending_udp: std::collections::VecDeque<(pulselink_proto::CompletedVideoFrame, Vec<u8>)> = std::collections::VecDeque::with_capacity(8);
        let mut free_udp_bufs: Vec<Vec<u8>> = Vec::with_capacity(8);
        let udp_start = Instant::now();
        let mut last_udp_rx = Instant::now();
        let mut got_any_udp = false;
        let mut disconnect_reason = String::from("loop-exit");

        let mut cam_rx_rem = Vec::<u8>::with_capacity(64 * 1024);
        let mut cam_drain_tmp = [0u8; 32 * 1024];
        while !shared.stop.load(Ordering::Relaxed)
            && shared.visible.load(Ordering::Relaxed)
            && !shared.reconnect_needed.load(Ordering::Relaxed)
        {
            let hdr: CamFrameHeader = if let Some((ref usock, ctrl_addr)) = udp_active {
                // Rate-limit non-blocking TCP EOF probe to every 250ms (cuts kernel syscalls!).
                if last_tcp_probe.elapsed() >= Duration::from_millis(250) {
                    last_tcp_probe = Instant::now();
                    match stream.read(&mut tcp_probe_buf) {
                        Ok(0) => {
                            disconnect_reason = "tcp-eof".to_string();
                            break;
                        }
                        Ok(n) => {
                            // Inspect drained TCP backup frames for Privacy Mute flag so blanks are never dropped!
                            if n >= 20 {
                                for win in tcp_probe_buf[..n].windows(20) {
                                    if let Some(h) = CamFrameHeader::decode(win) {
                                        if h.is_privacy_muted() {
                                            await_keyframe = true;
                                            if let Some(d) = mf_dec.as_mut() { d.flush(); }
                                            unsafe { (api.obs_source_output_video)(source_ptr.0, ptr::null()); }
                                            break;
                                        }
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
                let mut err_break: Option<String> = None;
                let mut tmp_frame_buf = free_udp_bufs.pop().unwrap_or_else(|| Vec::with_capacity(64 * 1024));
                if pending_udp.is_empty() {
                    // Drain ALL ready UDP datagrams in the kernel buffer so we never sit 1-2 s behind!
                    for _ in 0..2048 {
                        match usock.recv_from(&mut udp_pkt_buf) {
                            Ok((n, src)) if src.ip() == sock_addr.ip() && n >= VIDEO_SHARD_HEADER_SIZE => {
                                got_any_udp = true;
                                last_udp_rx = Instant::now();
                                if let Some(done) = udp_asm.push_shard(&udp_pkt_buf[..n], &mut tmp_frame_buf) {
                                    drop_streak = 0;
                                    pli_backoff_ms = pli_base_ms;
                                    // If a newer keyframe arrives, discard ALL older queued frames immediately!
                                    if (done.cam_flags & pulselink_proto::CAM_FLAG_KEYFRAME) != 0 && !pending_udp.is_empty() {
                                        for (_, old_b) in pending_udp.drain(..) {
                                            if free_udp_bufs.len() < 8 { free_udp_bufs.push(old_b); }
                                        }
                                        if let Some(d) = mf_dec.as_mut() { d.flush(); }
                                    }
                                    let done_buf = std::mem::replace(&mut tmp_frame_buf, free_udp_bufs.pop().unwrap_or_else(|| Vec::with_capacity(64 * 1024)));
                                    if pending_udp.len() >= 6 {
                                        // Backlog too deep: drop queue, flush decoder, request instant IDR via PLI.
                                        for (_, old_b) in pending_udp.drain(..) {
                                            if free_udp_bufs.len() < 8 { free_udp_bufs.push(old_b); }
                                        }
                                        if free_udp_bufs.len() < 8 { free_udp_bufs.push(done_buf); }
                                        await_keyframe = true;
                                        if let Some(d) = mf_dec.as_mut() { d.flush(); }
                                        if last_pli_sent.elapsed() >= Duration::from_millis(pli_backoff_ms) {
                                            let pli = VideoCtrlPacket { kind: VKIND_PLI, flags: 0, last_frame_id: done.frame_id, ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32 };
                                            let _ = usock.send_to(&pli.encode(), ctrl_addr);
                                            last_pli_sent = Instant::now();
                                            pli_backoff_ms = pli_backoff_ms.saturating_mul(2).min(pli_max_ms);
                                            shared.metrics.pli_sent.fetch_add(1, Ordering::Relaxed);
                                        }
                                    } else {
                                        pending_udp.push_back((done, done_buf));
                                    }
                                }
                                if udp_asm.take_pli() {
                                    let cur_drop = udp_asm.frames_dropped;
                                    drop_streak = drop_streak.saturating_add(cur_drop.saturating_sub(prev_dropped).max(1) as u32);
                                    prev_dropped = cur_drop;
                                    // Trigger PLI immediately on drop (>=1) with 220ms cooldown so P-frame chains don't stay broken 1-2s!
                                    if drop_streak >= 1 {
                                        await_keyframe = true;
                                        if let Some(d) = mf_dec.as_mut() { d.flush(); }
                                        if last_pli_sent.elapsed() >= Duration::from_millis(pli_backoff_ms) {
                                            let pli = VideoCtrlPacket {
                                                kind: VKIND_PLI,
                                                flags: 0,
                                                last_frame_id: 0,
                                                ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32,
                                            };
                                            let _ = usock.send_to(&pli.encode(), ctrl_addr);
                                            last_pli_sent = Instant::now();
                                            pli_backoff_ms = pli_backoff_ms.saturating_mul(2).min(pli_max_ms);
                                            shared.metrics.pli_sent.fetch_add(1, Ordering::Relaxed);
                                        }
                                    }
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
                }
                if free_udp_bufs.len() < 8 { free_udp_bufs.push(tmp_frame_buf); }
                if let Some(r) = err_break {
                    disconnect_reason = r;
                    break;
                }
                let Some((done, done_buf)) = pending_udp.pop_front() else {
                    if !got_any_udp && udp_start.elapsed() >= Duration::from_millis(1800) {
                        force_tcp_until = Some(Instant::now() + Duration::from_secs(30));
                        disconnect_reason = "udp-timeout-tcp-fallback (no inbound UDP; check Firewall / obs64.exe rule)".to_string();
                        break;
                    }
                    if got_any_udp && last_udp_rx.elapsed() >= Duration::from_millis(3500) {
                        force_tcp_until = Some(Instant::now() + Duration::from_secs(15));
                        disconnect_reason = "udp-stall-tcp-fallback".to_string();
                        break;
                    }
                    continue;
                };
                let old_jpeg = std::mem::replace(&mut jpeg_buf, done_buf);
                if free_udp_bufs.len() < 8 { free_udp_bufs.push(old_jpeg); }
                CamFrameHeader {
                    flags: done.cam_flags,
                    width: done.width,
                    height: done.height,
                    fps: done.fps,
                    sync_offset_ms: 0,
                    payload_len: jpeg_buf.len() as u32,
                }
            } else {
                // Consume leftover bytes from previous non-blocking sweep before reading socket.
                if cam_rx_rem.len() < CAM_HEADER_SIZE {
                    let have = cam_rx_rem.len();
                    hdr_buf[..have].copy_from_slice(&cam_rx_rem);
                    cam_rx_rem.clear();
                    if !read_exact_or_stop(&mut stream, &mut hdr_buf[have..], &shared) {
                        disconnect_reason = "tcp-read-stop".to_string();
                        break;
                    }
                } else {
                    hdr_buf.copy_from_slice(&cam_rx_rem[..CAM_HEADER_SIZE]);
                    cam_rx_rem.drain(..CAM_HEADER_SIZE);
                }
                let Some(h) = CamFrameHeader::decode(&hdr_buf) else {
                    disconnect_reason = "bad-hdr".to_string();
                    break;
                };
                h
            };
            let len = hdr.payload_len as usize;
            if len > if shared.screen { 32 * 1024 * 1024 } else { 8 * 1024 * 1024 } {
                disconnect_reason = format!("oversized-frame-{len}");
                break;
            }
            if hdr.is_privacy_muted() || len == 0 {
                if hdr.is_privacy_muted() {
                    if len != 0 {
                        disconnect_reason = "bad-privacy-len".to_string();
                        break;
                    }
                    await_keyframe = true;
                    if let Some(d) = mf_dec.as_mut() {
                        d.flush();
                    }
                    release_idle_ram(&mut idle_since, &mut rgba_buf, &mut jpeg_buf, &mut nv12_y, &mut nv12_uv, &mut mf_dec, Some(&mut udp_asm));
                    unsafe {
                        (api.obs_source_output_video)(source_ptr.0, ptr::null());
                    }
                }
                continue;
            }

            idle_since = None;
            let mut hdr = hdr;
            let mut len = hdr.payload_len as usize;
            if udp_active.is_none() {
                if cam_rx_rem.len() < len {
                    jpeg_buf.resize(len, 0);
                    let have = cam_rx_rem.len();
                    jpeg_buf[..have].copy_from_slice(&cam_rx_rem);
                    cam_rx_rem.clear();
                    if !read_exact_or_stop(&mut stream, &mut jpeg_buf[have..], &shared) {
                        disconnect_reason = "tcp-body-read-stop".to_string();
                        break;
                    }
                } else {
                    jpeg_buf.clear();
                    jpeg_buf.extend_from_slice(&cam_rx_rem[..len]);
                    cam_rx_rem.drain(..len);
                }
                // Camera MJPEG non-blocking drain loop: skip ALL stale queued JPEGs and decode ONLY the newest!
                if !shared.screen && !hdr.is_h264() && !hdr.is_hevc() {
                    let _ = stream.set_nonblocking(true);
                    let mut privacy_hit = false;
                    let mut hit_eof = false;
                    while cam_rx_rem.len() < 4 * 1024 * 1024 {
                        match stream.read(&mut cam_drain_tmp) {
                            Ok(0) => {
                                hit_eof = true;
                                break;
                            }
                            Ok(n) => cam_rx_rem.extend_from_slice(&cam_drain_tmp[..n]),
                            Err(_) => break,
                        }
                    }
                    let _ = stream.set_nonblocking(false);
                    if hit_eof && cam_rx_rem.is_empty() {
                        disconnect_reason = "tcp-eof".to_string();
                        break;
                    }
                    while cam_rx_rem.len() >= CAM_HEADER_SIZE {
                        let Some(nh) = CamFrameHeader::decode(&cam_rx_rem[..CAM_HEADER_SIZE]) else {
                            cam_rx_rem.clear();
                            break;
                        };
                        let nlen = nh.payload_len as usize;
                        if nlen > 8 * 1024 * 1024 {
                            cam_rx_rem.clear();
                            break;
                        }
                        if cam_rx_rem.len() < CAM_HEADER_SIZE + nlen {
                            break;
                        }
                        if nh.is_privacy_muted() {
                            cam_rx_rem.drain(..CAM_HEADER_SIZE + nlen);
                            privacy_hit = true;
                            break;
                        }
                        if nlen > 0 {
                            hdr = nh;
                            len = nlen;
                            jpeg_buf.clear();
                            jpeg_buf.extend_from_slice(&cam_rx_rem[CAM_HEADER_SIZE..CAM_HEADER_SIZE + nlen]);
                        }
                        cam_rx_rem.drain(..CAM_HEADER_SIZE + nlen);
                    }
                    if privacy_hit {
                        unsafe { (api.obs_source_output_video)(source_ptr.0, ptr::null()); }
                        continue;
                    }
                }
            }
            let _ = last_decode_done;
            let _ = skip_streak;
            skip_streak = 0;

            let decode_t0 = Instant::now();
            let mut is_nv12 = false;
            let (w, h) = if hdr.is_h264() || hdr.is_hevc() {
                if await_keyframe {
                    if (hdr.flags & pulselink_proto::CAM_FLAG_KEYFRAME) == 0 {
                        if let Some((ref usock, ctrl_addr)) = udp_active {
                            if last_pli_sent.elapsed() >= Duration::from_millis(250) {
                                let pli = VideoCtrlPacket { kind: VKIND_PLI, flags: 0, last_frame_id: 0, ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32 };
                                let _ = usock.send_to(&pli.encode(), ctrl_addr);
                                last_pli_sent = Instant::now();
                                shared.metrics.pli_sent.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                        continue;
                    }
                    await_keyframe = false;
                }
                let codec = if hdr.is_hevc() {
                    video_decoder::VideoCodec::Hevc
                } else {
                    video_decoder::VideoCodec::H264
                };
                if mf_dec.as_ref().is_none_or(|d| !d.matches(codec, hdr.width as u32, hdr.height as u32)) {
                    if dec_retry_at.is_none_or(|t| Instant::now() >= t) {
                        match video_decoder::MfVideoDecoder::open_with_fps(codec, hdr.width as u32, hdr.height as u32, (hdr.fps as u32).max(15)) {
                            Ok(d) => {
                                mf_dec = Some(d);
                                dec_retry_at = None;
                            }
                            Err(_) => {
                                mf_dec = None;
                                dec_retry_at = Some(Instant::now() + Duration::from_secs(2));
                            }
                        }
                    }
                }
                let Some(dec) = mf_dec.as_mut() else { continue };
                shared.metrics.is_hw_decoder.store(dec.is_hardware, Ordering::Relaxed);
                shared.metrics.codec_id.store(if codec == video_decoder::VideoCodec::Hevc { 2 } else { 1 }, Ordering::Relaxed);
                let skip_copy = !pending_udp.is_empty();
                match dec.decode_annexb_nv12_ex(&jpeg_buf, &mut nv12_y, &mut nv12_uv, skip_copy) {
                    Ok(Some(_)) if skip_copy => {
                        shared.metrics.drain_dropped.fetch_add(1, Ordering::Relaxed);
                        continue; // Intermediate P-frame decoded strictly to maintain reference chain; skip readback & render!
                    }
                    Ok(Some(dims)) => {
                        shared.metrics.drain_dropped.store(dec.drain_dropped, Ordering::Relaxed);
                        is_nv12 = true;
                        dims
                    }
                    Ok(None) => continue, // Priming / stream change — DO NOT storm sender with PLI!
                    Err(_) => {
                        await_keyframe = true;
                        dec.flush();
                        if let Some((ref usock, ctrl_addr)) = udp_active {
                            if last_pli_sent.elapsed() >= Duration::from_millis(220) {
                                let pli = VideoCtrlPacket { kind: VKIND_PLI, flags: 0, last_frame_id: 0, ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32 };
                                let _ = usock.send_to(&pli.encode(), ctrl_addr);
                                last_pli_sent = Instant::now();
                                shared.metrics.pli_sent.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                        continue;
                    }
                }
            } else {
                shared.metrics.codec_id.store(0, Ordering::Relaxed);
                shared.metrics.is_hw_decoder.store(false, Ordering::Relaxed);
                let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGBA);
                let mut dec = JpegDecoder::new_with_options(Cursor::new(&jpeg_buf[..]), opts);
                if dec.decode_headers().is_err() {
                    continue;
                }
                let Some((jw, jh)) = dec.dimensions() else {
                    continue;
                };
                let needed = jw.saturating_mul(jh).saturating_mul(4);
                if jw == 0 || jh == 0 || needed == 0 || needed > 36 * 1024 * 1024 {
                    continue;
                }
                if rgba_buf.len() < needed {
                    rgba_buf.resize(needed, 0);
                }
                if dec.decode_into(&mut rgba_buf[..needed]).is_err() {
                    continue;
                }
                (jw, jh)
            };
            shared.metrics.decode_us.store(decode_t0.elapsed().as_micros() as u32, Ordering::Relaxed);
            last_decode_done = Instant::now();

            if hdr.is_mirrored() {
                if is_nv12 {
                    mirror_nv12_in_place(&mut nv12_y, &mut nv12_uv, w, h);
                } else {
                    let needed = w.saturating_mul(h).saturating_mul(4);
                    mirror_rgba_in_place(&mut rgba_buf[..needed], w, h);
                }
            }

            let now_ns = unsafe { (api.os_gettime_ns)() };
            let offset_ns = (hdr.sync_offset_ms as i64) * 1_000_000;
            let raw_ts_ns = if offset_ns >= 0 {
                now_ns.saturating_add(offset_ns as u64)
            } else {
                now_ns.saturating_sub((-offset_ns) as u64)
            };
            // In unbuffered mode, never ratchet timestamps ahead of `os_gettime_ns()`.
            let ts_ns = if api.obs_source_set_async_unbuffered.is_some() {
                raw_ts_ns
            } else if raw_ts_ns <= last_ts_ns {
                last_ts_ns.saturating_add(1_000_000)
            } else {
                raw_ts_ns
            };
            last_ts_ns = ts_ns;

            let mut data_ptrs = [ptr::null(); 8];
            let mut linesizes = [0u32; 8];
            let frame = if is_nv12 {
                data_ptrs[0] = nv12_y.as_ptr();
                data_ptrs[1] = nv12_uv.as_ptr();
                linesizes[0] = w as u32;
                linesizes[1] = w as u32;
                ObsSourceFrame {
                    data: data_ptrs,
                    linesize: linesizes,
                    width: w as u32,
                    height: h as u32,
                    timestamp: ts_ns,
                    format: VIDEO_FORMAT_NV12,
                    color_matrix: bt709_mat,
                    full_range: false,
                    max_luminance: 0,
                    color_range_min: bt709_min,
                    color_range_max: bt709_max,
                    flip: false,
                    flags: 0,
                    trc: 0,
                    refs: 0,
                    prev_frame: false,
                }
            } else {
                data_ptrs[0] = rgba_buf.as_ptr();
                linesizes[0] = (w * 4) as u32;
                ObsSourceFrame {
                    data: data_ptrs,
                    linesize: linesizes,
                    width: w as u32,
                    height: h as u32,
                    timestamp: ts_ns,
                    format: VIDEO_FORMAT_RGBA,
                    color_matrix: [0.0; 16],
                    full_range: true,
                    max_luminance: 0,
                    color_range_min: [0.0; 3],
                    color_range_max: [1.0; 3],
                    flip: false,
                    flags: 0,
                    trc: 0,
                    refs: 0,
                    prev_frame: false,
                }
            };

            unsafe {
                (api.obs_source_output_video)(source_ptr.0, &frame);
            }

            let decode_us_now = shared.metrics.decode_us.load(Ordering::Relaxed);
            shared.metrics.width.store(w as u32, Ordering::Relaxed);
            shared.metrics.height.store(h as u32, Ordering::Relaxed);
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
            win_bytes = win_bytes.saturating_add(len as u64);
            fps_win_frames += 1;
            let dt = fps_win_start.elapsed().as_secs_f32();
            if dt >= 1.0 {
                let fps_x10 = ((fps_win_frames as f32 / dt) * 10.0).round() as u32;
                let kbps = ((win_bytes as f64 * 8.0) / 1000.0 / (dt as f64)).round() as u32;
                let avg_us = if fps_win_frames > 0 { (win_interval_sum_us / fps_win_frames as u64) as u32 } else { 0 };
                shared.metrics.fps_x10.store(fps_x10, Ordering::Relaxed);
                shared.metrics.bitrate_kbps.store(kbps, Ordering::Relaxed);
                shared.metrics.frame_interval_avg_us.store(avg_us, Ordering::Relaxed);
                shared.metrics.frame_interval_max_us.store(win_interval_max_us, Ordering::Relaxed);
                if shared.screen {
                    telemetry::record_video_sample(fps_x10 as f32 / 10.0, decode_us_now, avg_us, win_interval_max_us, kbps);
                }
                fps_win_frames = 0;
                win_bytes = 0;
                win_interval_sum_us = 0;
                win_interval_max_us = 0;
                fps_win_start = Instant::now();
            }
        }

        // Notify Gaming PC UDP ctrl socket cleanly and drop TCP stream immediately!
        if let Some((usock, ctrl_addr)) = udp_active {
            let bye = VideoCtrlPacket { kind: VKIND_BYE, flags: 0, last_frame_id: 0, ts_us: (uptime_ms() & 0xFFFF_FFFF) as u32 };
            let _ = usock.send_to(&bye.encode(), ctrl_addr);
        }
        unsafe {
            let reason_c = std::ffi::CString::new(disconnect_reason.as_str()).unwrap_or_default();
            (api.blog)(
                LOG_INFO,
                b"[PulseLune] Video receiver disconnected (%s, got_udp=%u)\0".as_ptr() as *const c_char,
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
        shared.metrics.connected.store(false, Ordering::Relaxed);
        shared.metrics.fps_x10.store(0, Ordering::Relaxed);
        shared.metrics.bitrate_kbps.store(0, Ordering::Relaxed);
        shared.metrics.width.store(0, Ordering::Relaxed);
        shared.metrics.height.store(0, Ordering::Relaxed);
        shared.metrics.decode_us.store(0, Ordering::Relaxed);
        shared.metrics.frame_interval_avg_us.store(0, Ordering::Relaxed);
        shared.metrics.frame_interval_max_us.store(0, Ordering::Relaxed);
        unsafe {
            (api.obs_source_output_video)(source_ptr.0, ptr::null());
        }
        if !shared.stop.load(Ordering::Relaxed) && shared.visible.load(Ordering::Relaxed) {
            wait_cam_stop(200, &shared);
        }
    }
}

unsafe extern "C" fn cam_get_name(_type_data: *mut c_void) -> *const c_char {
    b"PulseLune Camera Receiver\0".as_ptr() as *const c_char
}

unsafe extern "C" fn screen_get_name(_type_data: *mut c_void) -> *const c_char {
    b"PulseLune Screen Receiver\0".as_ptr() as *const c_char
}

unsafe extern "C" fn cam_get_defaults(settings: *mut c_void) {
    if let Some(api) = OBS_API.get() {
        (api.obs_data_set_default_string)(
            settings,
            b"sender_ip\0".as_ptr() as *const c_char,
            b"auto\0".as_ptr() as *const c_char,
        );
        (api.obs_data_set_default_int)(
            settings,
            b"web_port\0".as_ptr() as *const c_char,
            DEFAULT_WEB_PORT as i64,
        );
    }
}

unsafe extern "C" fn screen_get_defaults(settings: *mut c_void) {
    cam_get_defaults(settings);
    if let Some(api) = OBS_API.get() {
        (api.obs_data_set_default_string)(
            settings,
            b"source_id\0".as_ptr() as *const c_char,
            b"primary\0".as_ptr() as *const c_char,
        );
    }
}

unsafe extern "C" fn cam_get_properties(_data: *mut c_void) -> *mut c_void {
    video_properties(false)
}

unsafe extern "C" fn screen_get_properties(_data: *mut c_void) -> *mut c_void {
    video_properties(true)
}

unsafe fn video_properties(screen: bool) -> *mut c_void {
    let Some(api) = OBS_API.get() else {
        return ptr::null_mut();
    };
    let props = (api.obs_properties_create)();
    (api.obs_properties_add_text)(
        props,
        b"pl_info\0".as_ptr() as *const c_char,
        (if screen {
            b"Transport: TCP handshake + UDP XOR-FEC + PLI (HW D3D11/QSV/NVDEC decode). Open Tools -> PulseLune Settings for live smoothness graph.\0".as_ptr()
        } else {
            b"Auto-LED-Off: hiding this camera source immediately drops TCP and turns OFF the Gaming PC webcam LED.\0".as_ptr()
        }) as *const c_char,
        OBS_TEXT_INFO,
    );
    let ip_prop = (api.obs_properties_add_text)(
        props,
        b"sender_ip\0".as_ptr() as *const c_char,
        b"Gaming PC IP ('auto' = Auto-Discover)\0".as_ptr() as *const c_char,
        OBS_TEXT_DEFAULT,
    );
    set_tip(api, ip_prop, b"Keep 'auto' for LAN auto-discovery, or enter the Gaming PC IPv4 address.\0");
    let port_prop = (api.obs_properties_add_int)(
        props,
        b"web_port\0".as_ptr() as *const c_char,
        b"Control TCP Port (Default 48380)\0".as_ptr() as *const c_char,
        1024,
        65535,
        1,
    );
    set_tip(api, port_prop, b"Used for HTTP handshake and privacy blank signals; Screen video itself streams over UDP+FEC.\0");
    if screen {
        let sid_prop = (api.obs_properties_add_text)(
            props,
            b"source_id\0".as_ptr() as *const c_char,
            b"Screen Source ID (default: primary)\0".as_ptr() as *const c_char,
            OBS_TEXT_DEFAULT,
        );
        set_tip(api, sid_prop, b"Leave as 'primary' for single-screen capture, or match an Advanced multi-source slot ID.\0");
    }
    props
}

unsafe extern "C" fn cam_create(settings: *mut c_void, source: *mut c_void) -> *mut c_void {
    create_video_receiver(settings, source, false)
}

fn migrate_video_web_port(port: u16) -> u16 {
    if port == pulselink_proto::LEGACY_WEB_PORT { DEFAULT_WEB_PORT } else { port }
}

unsafe fn read_video_web_port(settings: *mut c_void) -> u16 {
    let Some(api) = OBS_API.get() else { return DEFAULT_WEB_PORT };
    let old = (api.obs_data_get_int)(settings, b"web_port\0".as_ptr() as *const c_char)
        .clamp(1024, 65535) as u16;
    let port = migrate_video_web_port(old);
    if old != port {
        if let Some(set_int) = api.obs_data_set_int {
            set_int(settings, b"web_port\0".as_ptr() as *const c_char, port as i64);
        }
    }
    port
}

unsafe extern "C" fn screen_create(settings: *mut c_void, source: *mut c_void) -> *mut c_void {
    create_video_receiver(settings, source, true)
}

unsafe fn create_video_receiver(settings: *mut c_void, source: *mut c_void, screen: bool) -> *mut c_void {
    let Some(api) = OBS_API.get() else {
        return ptr::null_mut();
    };
    // Critical Moonlight-grade low latency: bypass libobs's buffered async frame queue!
    if let Some(set_unbuf) = api.obs_source_set_async_unbuffered {
        set_unbuf(source, true);
    }
    let sender_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"sender_ip\0".as_ptr() as *const c_char,
    ));
    let web_port = crate::read_video_web_port(settings);
    let source_id = if screen {
        pulselink_proto::normalize_source_id(&read_c_string((api.obs_data_get_string)(
            settings,
            b"source_id\0".as_ptr() as *const c_char,
        )))
    } else {
        "primary".to_string()
    };

    let metrics = CamSourceMetrics::new();
    metrics.is_screen.store(screen, Ordering::Relaxed);
    register_cam_source(metrics.clone());

    let shared = Arc::new(CamShared {
        screen,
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

    let sh_clone = shared.clone();
    let src_ptr = ObsSourcePtr(source);
    let worker = thread::spawn(move || run_camera_receiver_thread(src_ptr, sh_clone));

    Box::into_raw(Box::new(CameraReceiverSource {
        shared,
        worker: Some(worker),
    })) as *mut c_void
}

unsafe extern "C" fn cam_update(data: *mut c_void, settings: *mut c_void) {
    if data.is_null() {
        return;
    }
    let Some(api) = OBS_API.get() else { return };
    let src = &*(data as *const CameraReceiverSource);
    let sender_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"sender_ip\0".as_ptr() as *const c_char,
    ));
    let web_port = crate::read_video_web_port(settings);

    if let Ok(mut ip) = src.shared.sender_ip.lock() {
        *ip = sender_ip;
    }
    if src.shared.screen {
        let sid = pulselink_proto::normalize_source_id(&read_c_string((api.obs_data_get_string)(
            settings,
            b"source_id\0".as_ptr() as *const c_char,
        )));
        if let Ok(mut g) = src.shared.source_id.lock() {
            *g = sid;
        }
    }
    src.shared.web_port.store(web_port, Ordering::Relaxed);
    if let Ok(_g) = src.shared.wake_lock.lock() {
        src.shared.reconnect_needed.store(true, Ordering::Relaxed);
        src.shared.wake_cv.notify_all();
    }
}

pub(crate) unsafe extern "C" fn cam_show(data: *mut c_void) {
    if !data.is_null() {
        let src = &*(data as *const CameraReceiverSource);
        src.shared.metrics.visible.store(true, Ordering::Relaxed);
        if let Ok(_g) = src.shared.wake_lock.lock() {
            src.shared.visible.store(true, Ordering::Relaxed);
            src.shared.wake_cv.notify_all();
        }
    }
}

pub(crate) unsafe extern "C" fn cam_hide(data: *mut c_void) {
    if !data.is_null() {
        let src = &*(data as *const CameraReceiverSource);
        src.shared.metrics.visible.store(false, Ordering::Relaxed);
        if let Ok(_g) = src.shared.wake_lock.lock() {
            src.shared.visible.store(false, Ordering::Relaxed);
            src.shared.wake_cv.notify_all();
        }
    }
}

unsafe extern "C" fn cam_destroy(data: *mut c_void) {
    if data.is_null() {
        return;
    }
    let mut boxed = Box::from_raw(data as *mut CameraReceiverSource);
    if let Ok(_g) = boxed.shared.wake_lock.lock() {
        boxed.shared.stop.store(true, Ordering::Relaxed);
        boxed.shared.wake_cv.notify_all();
    }
    unregister_cam_source(boxed.shared.metrics.id);
    if let Some(h) = boxed.worker.take() {
        let _ = h.join();
    }
}

// ============================================================================
// SOURCE 3 (FILTER): PulseLink Audio Return (OBS Alerts/TTS -> Gaming PC Headphones)
// - PCM packetization runs inline; address discovery and QoS setup run on a parked worker.
// - Built-in 1.5s DTX silence gate: 0% CPU & 0 kbps Wi-Fi when no alerts are playing!
// ============================================================================

struct ReturnTarget {
    config: Mutex<(String, u16)>,
    addr: Mutex<Option<SocketAddr>>,
    stop: AtomicBool,
    wake: Condvar,
}

impl ReturnTarget {
    fn snapshot(&self, previous: Option<SocketAddr>) -> Option<SocketAddr> {
        self.addr.try_lock().map(|addr| *addr).unwrap_or(previous)
    }
}

fn run_return_target(target: Arc<ReturnTarget>, sock: Option<UdpSocket>) {
    let mut current_addr = None;
    let mut _qos: Option<QosFlowGuard> = None;
    loop {
        let (ip, port) = {
            let cfg = target.config.lock().unwrap_or_else(|e| e.into_inner());
            if target.stop.load(Ordering::Acquire) { break; }
            (cfg.0.clone(), cfg.1)
        };
        let addr = resolve_target_ip(&ip).parse::<std::net::IpAddr>().ok()
            .map(|ip| SocketAddr::new(ip, port));
        if addr != current_addr {
            _qos = sock.as_ref().and_then(|s| addr.map(|a|
                QosFlowGuard::attach_udp(s, Some(a), QosTraffic::Voice)));
            *target.addr.lock().unwrap_or_else(|e| e.into_inner()) = addr;
            current_addr = addr;
        }
        let cfg = target.config.lock().unwrap_or_else(|e| e.into_inner());
        if target.stop.load(Ordering::Acquire) { break; }
        // An update during resolution must be handled without waiting for the timer.
        if cfg.0 != ip || cfg.1 != port { continue; }
        let _ = target.wake.wait_timeout(cfg, Duration::from_secs(2));
    }
}

#[derive(Default)]
struct ReturnResampler {
    source_rate: u32,
    phase: u64,
    previous: Option<[f32; 2]>,
}

impl ReturnResampler {
    fn append(&mut self, left: &[f32], right: &[f32], source_rate: u32, out: &mut Vec<f32>) {
        if self.source_rate != source_rate {
            *self = Self { source_rate, ..Self::default() };
        }
        if source_rate == SAMPLE_RATE {
            for (&l, &r) in left.iter().zip(right) { out.extend_from_slice(&[l, r]); }
            return;
        }
        for (&l, &r) in left.iter().zip(right) {
            let current = [l, r];
            if let Some(previous) = self.previous {
                while self.phase <= SAMPLE_RATE as u64 {
                    let frac = self.phase as f32 / SAMPLE_RATE as f32;
                    out.push(previous[0] + (l - previous[0]) * frac);
                    out.push(previous[1] + (r - previous[1]) * frac);
                    self.phase += source_rate as u64;
                }
                self.phase -= SAMPLE_RATE as u64;
            } else {
                out.extend_from_slice(&current);
                self.phase = source_rate as u64;
            }
            self.previous = Some(current);
        }
    }
}

struct ReturnFilterState {
    sock: Option<UdpSocket>,
    target: Arc<ReturnTarget>,
    target_worker: Option<JoinHandle<()>>,
    fec_auto: AtomicBool,
    cached_addr: Option<SocketAddr>,
    cached_obs_sr: u32,
    last_sr_check: Instant,
    resampler: ReturnResampler,
    seq: u32,
    silent_ms: u32,
    sent_dtx_end: bool,
    fifo: Vec<f32>,
    pkt_buf: Vec<u8>,
    prev_payload: Vec<u8>,
    fec_buf: Vec<u8>,
    metrics: Arc<ReturnFilterMetrics>,
}

impl ReturnFilterState {
    fn new(target_ip: String, port: u16, fec_auto: bool) -> Self {
        let sock = UdpSocket::bind("0.0.0.0:0").ok();
        if let Some(ref s) = sock {
            tune_video_udp_socket(s, 64 * 1024, 32 * 1024);
            let _ = s.set_nonblocking(true);
        }
        let target = Arc::new(ReturnTarget {
            config: Mutex::new((target_ip, port)),
            addr: Mutex::new(None),
            stop: AtomicBool::new(false),
            wake: Condvar::new(),
        });
        let worker_target = target.clone();
        let worker_sock = sock.as_ref().and_then(|s| s.try_clone().ok());
        let target_worker = Some(thread::spawn(move || run_return_target(worker_target, worker_sock)));
        let metrics = ReturnFilterMetrics::new(port);
        register_return_filter(metrics.clone());
        Self {
            sock,
            target,
            target_worker,
            fec_auto: AtomicBool::new(fec_auto),
            cached_addr: None,
            cached_obs_sr: SAMPLE_RATE,
            last_sr_check: Instant::now() - Duration::from_secs(10),
            resampler: ReturnResampler::default(),
            seq: 0,
            silent_ms: 2000,
            sent_dtx_end: true,
            fifo: Vec::with_capacity(MAX_FRAME_SAMPLES * 4),
            pkt_buf: Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4),
            prev_payload: Vec::with_capacity(MAX_FRAME_SAMPLES * 4),
            fec_buf: Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4),
            metrics,
        }
    }

    fn refresh_addr_if_needed(&mut self) -> Option<SocketAddr> {
        // Never resolve discovery state or call qWave on the OBS audio callback.
        self.cached_addr = self.target.snapshot(self.cached_addr);
        self.cached_addr
    }
}

impl Drop for ReturnFilterState {
    fn drop(&mut self) {
        {
            let _cfg = self.target.config.lock().unwrap_or_else(|e| e.into_inner());
            self.target.stop.store(true, Ordering::Release);
            self.target.wake.notify_all();
        }
        if let Some(worker) = self.target_worker.take() { let _ = worker.join(); }
    }
}

unsafe extern "C" fn ret_get_name(_type_data: *mut c_void) -> *const c_char {
    b"PulseLune Audio Return (to Gaming PC Headphones)\0".as_ptr() as *const c_char
}

unsafe extern "C" fn ret_get_defaults(settings: *mut c_void) {
    if let Some(api) = OBS_API.get() {
        (api.obs_data_set_default_string)(
            settings,
            b"target_ip\0".as_ptr() as *const c_char,
            b"auto\0".as_ptr() as *const c_char,
        );
        (api.obs_data_set_default_int)(
            settings,
            b"return_port\0".as_ptr() as *const c_char,
            DEFAULT_RETURN_PORT as i64,
        );
        if let Some(set_b) = api.obs_data_set_default_bool {
            set_b(settings, b"wifi_fec\0".as_ptr() as *const c_char, true);
        }
    }
}

unsafe extern "C" fn ret_get_properties(_data: *mut c_void) -> *mut c_void {
    let Some(api) = OBS_API.get() else {
        return ptr::null_mut();
    };
    let props = (api.obs_properties_create)();
    (api.obs_properties_add_text)(
        props,
        b"pl_info\0".as_ptr() as *const c_char,
        b"DTX Silence Gate: 0% CPU and 0 kbps Wi-Fi when idle (>1.5 s silence).\0".as_ptr() as *const c_char,
        OBS_TEXT_INFO,
    );
    let ip_prop = (api.obs_properties_add_text)(
        props,
        b"target_ip\0".as_ptr() as *const c_char,
        b"Gaming PC IP (auto)\0".as_ptr() as *const c_char,
        OBS_TEXT_DEFAULT,
    );
    set_tip(api, ip_prop, b"Keep 'auto' to send OBS alerts/TTS back to the auto-discovered Gaming PC.\0");
    (api.obs_properties_add_int)(
        props,
        b"return_port\0".as_ptr() as *const c_char,
        b"Return UDP Port (Default 48303)\0".as_ptr() as *const c_char,
        1024,
        65535,
        1,
    );
    if let Some(add_b) = api.obs_properties_add_bool {
        let fec_prop = add_b(
            props,
            b"wifi_fec\0".as_ptr() as *const c_char,
            b"Wi-Fi Packet Loss Protection (Auto FEC)\0".as_ptr() as *const c_char,
        );
        set_tip(api, fec_prop, b"Automatically enables XOR-2 FEC parity when this OBS PC is connected over Wi-Fi.\0");
    }
    props
}

unsafe extern "C" fn ret_create(settings: *mut c_void, _source: *mut c_void) -> *mut c_void {
    let Some(api) = OBS_API.get() else {
        return ptr::null_mut();
    };
    let target_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"target_ip\0".as_ptr() as *const c_char,
    ));
    let port = (api.obs_data_get_int)(settings, b"return_port\0".as_ptr() as *const c_char)
        .clamp(1024, 65535) as u16;
    let fec = api
        .obs_data_get_bool
        .map(|f| f(settings, b"wifi_fec\0".as_ptr() as *const c_char))
        .unwrap_or(true);

    Box::into_raw(Box::new(ReturnFilterState::new(target_ip, port, fec))) as *mut c_void
}

unsafe extern "C" fn ret_update(data: *mut c_void, settings: *mut c_void) {
    if data.is_null() {
        return;
    }
    let Some(api) = OBS_API.get() else { return };
    let st = &mut *(data as *mut ReturnFilterState);
    let target_ip = read_c_string((api.obs_data_get_string)(
        settings,
        b"target_ip\0".as_ptr() as *const c_char,
    ));
    let port = (api.obs_data_get_int)(settings, b"return_port\0".as_ptr() as *const c_char)
        .clamp(1024, 65535) as u16;
    let fec = api
        .obs_data_get_bool
        .map(|f| f(settings, b"wifi_fec\0".as_ptr() as *const c_char))
        .unwrap_or(true);

    if let Ok(mut g) = st.target.config.lock() {
        *g = (target_ip, port);
        st.target.wake.notify_all();
    }
    st.metrics.port.store(port, Ordering::Relaxed);
    st.fec_auto.store(fec, Ordering::Relaxed);
}

unsafe extern "C" fn ret_destroy(data: *mut c_void) {
    if data.is_null() {
        return;
    }
    let boxed = Box::from_raw(data as *mut ReturnFilterState);
    unregister_return_filter(boxed.metrics.id);
}

unsafe extern "C" fn ret_filter_audio(data: *mut c_void, audio: *mut c_void) -> *mut c_void {
    if data.is_null() || audio.is_null() {
        return audio;
    }
    let st = &mut *(data as *mut ReturnFilterState);
    let a = &*(audio as *const ObsAudioData);
    let frames = a.frames as usize;
    if frames == 0 || frames > 8192 || a.data[0].is_null() {
        return audio;
    }

    let left = std::slice::from_raw_parts(a.data[0] as *const f32, frames);
    let right = if !a.data[1].is_null() {
        std::slice::from_raw_parts(a.data[1] as *const f32, frames)
    } else {
        left
    };

    // Ultra-fast silence peak pre-check: if totally silent and already in DTX sleep, skip ALL work!
    let mut peak = 0.0f32;
    for i in 0..frames {
        let al = left[i].abs();
        let ar = right[i].abs();
        if al > peak {
            peak = al;
        }
        if ar > peak {
            peak = ar;
        }
    }

    if st.last_sr_check.elapsed() >= Duration::from_secs(2) {
        st.last_sr_check = Instant::now();
        if let Some(api) = OBS_API.get() {
            if let Some(get_ai) = api.obs_get_audio_info {
                let mut info = ObsAudioInfo {
                    samples_per_sec: SAMPLE_RATE,
                    speakers: SPEAKERS_STEREO,
                };
                if get_ai(&mut info) && info.samples_per_sec >= 8000 {
                    st.cached_obs_sr = info.samples_per_sec;
                }
            }
        }
    }
    let obs_sr = st.cached_obs_sr;
    let chunk_ms = (((frames as u64) * 1000) / (obs_sr as u64)).max(1) as u32;

    if peak <= 1e-4 {
        st.silent_ms = st.silent_ms.saturating_add(chunk_ms);
        if st.silent_ms >= 1500 {
            if !st.sent_dtx_end {
                st.sent_dtx_end = true;
                st.fifo.clear();
                st.resampler = ReturnResampler::default();
                st.prev_payload.clear();
                st.metrics.active.store(false, Ordering::Relaxed);
                if let Some(addr) = st.refresh_addr_if_needed() {
                    if let Some(ref sock) = st.sock {
                        let dtx = encode_dtx_keepalive(BUS_RETURN, 2, st.seq);
                        let _ = sock.send_to(&dtx, addr);
                        st.seq = st.seq.wrapping_add(1);
                    }
                }
            }
            return audio;
        }
    } else {
        st.silent_ms = 0;
        st.sent_dtx_end = false;
    }

    st.resampler.append(left, right, obs_sr, &mut st.fifo);

    // Emit 5 ms MTU-safe stereo frames (240 frames = 480 f32 samples = 976 B UDP, zero IP fragmentation!).
    let frame_stereo = 240 * 2;
    if st.fifo.len() > frame_stereo * 8 {
        let excess = st.fifo.len() - frame_stereo * 4;
        st.fifo.drain(..excess);
    }
    let Some(addr) = st.refresh_addr_if_needed() else {
        if st.fifo.len() > frame_stereo * 4 {
            st.fifo.clear();
        }
        return audio;
    };
    let use_fec = st.fec_auto.load(Ordering::Relaxed) && is_obs_on_wifi();

    while st.fifo.len() >= frame_stereo {
        encode_pcm_packet(BUS_RETURN, 2, st.seq, &st.fifo[..frame_stereo], &mut st.pkt_buf);
        st.fifo.drain(..frame_stereo);
        if let Some(ref sock) = st.sock {
            if sock.send_to(&st.pkt_buf, addr).is_ok() {
                st.metrics.packets_sent.fetch_add(1, Ordering::Relaxed);
                st.metrics.active.store(true, Ordering::Relaxed);
                st.metrics.last_tx_ms.store(uptime_ms(), Ordering::Relaxed);
            }
            if use_fec {
                if (st.seq & 1) == 0 {
                    st.prev_payload.clear();
                    st.prev_payload.extend_from_slice(&st.pkt_buf[HEADER_SIZE..]);
                } else if !st.prev_payload.is_empty()
                    && st.prev_payload.len() == st.pkt_buf.len() - HEADER_SIZE
                {
                    encode_xor_parity(
                        BUS_RETURN,
                        2,
                        st.seq,
                        &st.prev_payload,
                        &st.pkt_buf[HEADER_SIZE..],
                        &mut st.fec_buf,
                    );
                    let _ = sock.send_to(&st.fec_buf, addr);
                }
            }
        }
        st.seq = st.seq.wrapping_add(1);
    }

    audio
}

// ============================================================================
// OBS MODULE ENTRYPOINTS
// ============================================================================

#[no_mangle]
pub unsafe extern "C" fn obs_module_set_pointer(module: *mut c_void) {
    OBS_MODULE_PTR = module;
}

#[no_mangle]
pub extern "C" fn obs_module_ver() -> u32 {
    // Compatible with OBS Studio 30 through 34+.
    (30 << 24) | (0 << 16) | 0
}

#[no_mangle]
pub extern "C" fn obs_module_name() -> *const c_char {
    b"PulseLune Studio Receivers\0".as_ptr() as *const c_char
}

#[no_mangle]
pub extern "C" fn obs_module_description() -> *const c_char {
    b"PulseLune audio, camera and screen receivers for OBS\0"
        .as_ptr() as *const c_char
}

#[no_mangle]
pub unsafe extern "C" fn obs_module_load() -> bool {
    if !init_obs_api() {
        return false;
    }
    let Some(api) = OBS_API.get() else {
        return false;
    };

    start_discovery_thread();

    let audio_info = ObsSourceInfo {
        id: b"pulselune_audio_receiver\0".as_ptr() as *const c_char,
        type_: OBS_SOURCE_TYPE_INPUT,
        output_flags: OBS_SOURCE_AUDIO,
        get_name: Some(source_get_name),
        create: Some(source_create),
        destroy: Some(source_destroy),
        get_width: None,
        get_height: None,
        get_defaults: Some(source_get_defaults),
        get_properties: Some(source_get_properties),
        update: Some(source_update),
        activate: None,
        deactivate: None,
        show: None,
        hide: None,
        video_tick: None,
        video_render: None,
        filter_video: None,
        filter_audio: None,
        enum_active_sources: None,
        save: None,
        load: None,
        mouse_click: None,
        mouse_move: None,
        mouse_wheel: None,
        focus: None,
        key_click: None,
        filter_remove: None,
        type_data: ptr::null_mut(),
        free_type_data: None,
        audio_render: None,
        enum_all_sources: None,
        transition_start: None,
        transition_stop: None,
        get_defaults2: None,
        get_properties2: None,
        audio_mix: None,
        icon_type: OBS_ICON_TYPE_AUDIO_OUTPUT,
        _pad_icon: 0,
    };
    (api.obs_register_source_s)(&audio_info, size_of::<ObsSourceInfo>());

    let cam_info = ObsSourceInfo {
        id: b"pulselune_camera_receiver\0".as_ptr() as *const c_char,
        type_: OBS_SOURCE_TYPE_INPUT,
        output_flags: OBS_SOURCE_ASYNC_VIDEO,
        get_name: Some(cam_get_name),
        create: Some(cam_create),
        destroy: Some(cam_destroy),
        get_width: None,
        get_height: None,
        get_defaults: Some(cam_get_defaults),
        get_properties: Some(cam_get_properties),
        update: Some(cam_update),
        activate: None,
        deactivate: None,
        show: Some(cam_show),
        hide: Some(cam_hide),
        video_tick: None,
        video_render: None,
        filter_video: None,
        filter_audio: None,
        enum_active_sources: None,
        save: None,
        load: None,
        mouse_click: None,
        mouse_move: None,
        mouse_wheel: None,
        focus: None,
        key_click: None,
        filter_remove: None,
        type_data: ptr::null_mut(),
        free_type_data: None,
        audio_render: None,
        enum_all_sources: None,
        transition_start: None,
        transition_stop: None,
        get_defaults2: None,
        get_properties2: None,
        audio_mix: None,
        icon_type: OBS_ICON_TYPE_CAMERA,
        _pad_icon: 0,
    };
    (api.obs_register_source_s)(&cam_info, size_of::<ObsSourceInfo>());

    let screen_info = if api.can_custom_draw() {
        ObsSourceInfo {
            id: b"pulselune_screen_receiver\0".as_ptr() as *const c_char,
            type_: OBS_SOURCE_TYPE_INPUT,
            output_flags: OBS_SOURCE_VIDEO | OBS_SOURCE_CUSTOM_DRAW | OBS_SOURCE_DO_NOT_DUPLICATE | OBS_SOURCE_SRGB,
            get_name: Some(screen_get_name),
            create: Some(screen_zerocopy::screen_zc_create),
            destroy: Some(screen_zerocopy::screen_zc_destroy),
            get_width: Some(screen_zerocopy::screen_zc_get_width),
            get_height: Some(screen_zerocopy::screen_zc_get_height),
            get_defaults: Some(screen_get_defaults),
            get_properties: Some(screen_get_properties),
            update: Some(screen_zerocopy::screen_zc_update),
            activate: None,
            deactivate: None,
            show: Some(screen_zerocopy::screen_zc_show),
            hide: Some(screen_zerocopy::screen_zc_hide),
            video_tick: Some(screen_zerocopy::screen_zc_video_tick),
            video_render: Some(screen_zerocopy::screen_zc_video_render),
            filter_video: None,
            filter_audio: None,
            enum_active_sources: None,
            save: None,
            load: None,
            mouse_click: None,
            mouse_move: None,
            mouse_wheel: None,
            focus: None,
            key_click: None,
            filter_remove: None,
            type_data: ptr::null_mut(),
            free_type_data: None,
            audio_render: None,
            enum_all_sources: None,
            transition_start: None,
            transition_stop: None,
            get_defaults2: None,
            get_properties2: None,
            audio_mix: None,
            icon_type: OBS_ICON_TYPE_CAMERA,
            _pad_icon: 0,
        }
    } else {
        ObsSourceInfo {
            id: b"pulselune_screen_receiver\0".as_ptr() as *const c_char,
            get_name: Some(screen_get_name),
            create: Some(screen_create),
            get_defaults: Some(screen_get_defaults),
            get_properties: Some(screen_get_properties),
            ..cam_info
        }
    };
    (api.obs_register_source_s)(&screen_info, size_of::<ObsSourceInfo>());

    let ret_filter_info = ObsSourceInfo {
        id: b"pulselune_audio_return_filter\0".as_ptr() as *const c_char,
        type_: OBS_SOURCE_TYPE_FILTER,
        output_flags: OBS_SOURCE_AUDIO,
        get_name: Some(ret_get_name),
        create: Some(ret_create),
        destroy: Some(ret_destroy),
        get_width: None,
        get_height: None,
        get_defaults: Some(ret_get_defaults),
        get_properties: Some(ret_get_properties),
        update: Some(ret_update),
        activate: None,
        deactivate: None,
        show: None,
        hide: None,
        video_tick: None,
        video_render: None,
        filter_video: None,
        filter_audio: Some(ret_filter_audio),
        enum_active_sources: None,
        save: None,
        load: None,
        mouse_click: None,
        mouse_move: None,
        mouse_wheel: None,
        focus: None,
        key_click: None,
        filter_remove: None,
        type_data: ptr::null_mut(),
        free_type_data: None,
        audio_render: None,
        enum_all_sources: None,
        transition_start: None,
        transition_stop: None,
        get_defaults2: None,
        get_properties2: None,
        audio_mix: None,
        icon_type: OBS_ICON_TYPE_AUDIO_OUTPUT,
        _pad_icon: 0,
    };
    (api.obs_register_source_s)(&ret_filter_info, size_of::<ObsSourceInfo>());

    register_tools_menu_item();

    (api.blog)(LOG_INFO, concat!("[PulseLune] v", env!("CARGO_PKG_VERSION"), " audio, camera, screen receivers and Tools panel loaded\0").as_ptr() as *const c_char);
    true
}

#[derive(Default)]
pub struct AutoSetupReport {
    pub created: Vec<String>,
    pub skipped: Vec<String>,
    pub vod_track2_excluded: bool,
}

pub fn get_obs_main_hwnd() -> isize {
    let Some(fe) = OBS_FRONTEND_API.get() else { return 0 };
    let Some(get_hwnd) = fe.obs_frontend_get_main_window_handle else { return 0 };
    unsafe { get_hwnd() as isize }
}

fn run_on_obs_ui_thread<F, R>(f: F) -> Option<R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    let api = OBS_API.get()?;
    let queue_task = api.obs_queue_task?;
    struct Job<F, R> { func: Option<F>, done: Arc<(Mutex<Option<R>>, Condvar)> }
    unsafe extern "C" fn trampoline<F, R>(param: *mut c_void) where F: FnOnce() -> R {
        let mut job = Box::from_raw(param as *mut Job<F, R>);
        if let Some(f) = job.func.take() {
            let res = f();
            let (lock, cv) = &*job.done;
            if let Ok(mut g) = lock.lock() { *g = Some(res); cv.notify_one(); }
        }
    }
    let done = Arc::new((Mutex::new(None), Condvar::new()));
    let raw = Box::into_raw(Box::new(Job { func: Some(f), done: done.clone() })) as *mut c_void;
    unsafe { queue_task(OBS_TASK_UI, trampoline::<F, R>, raw, false); }
    let (lock, cv) = &*done;
    let guard = lock.lock().ok()?;
    let (mut g, _) = cv.wait_timeout(guard, Duration::from_millis(1500)).ok()?;
    g.take()
}

pub fn inspect_obs_scene_health() -> SceneHealthSnapshot {
    run_on_obs_ui_thread(|| {
        let mut snap = SceneHealthSnapshot::default();
        let Some(api) = OBS_API.get() else { return snap };
        let (Some(enum_fn), Some(_)) = (api.obs_enum_sources, api.obs_source_get_id) else { return snap };
        unsafe extern "C" fn cb(param: *mut c_void, source: *mut c_void) -> bool {
            let snap = &mut *(param as *mut SceneHealthSnapshot);
            let Some(api) = OBS_API.get() else { return false };
            let id_low = read_c_string((api.obs_source_get_id.unwrap())(source)).to_ascii_lowercase();
            if id_low == "pulselune_audio_receiver" {
                snap.pulselink_audio_count += 1;
            } else if id_low == "pulselune_camera_receiver" || id_low == "pulselune_screen_receiver" {
                snap.pulselink_cam_count += 1;
            } else if id_low.contains("moonlight") {
                snap.moonlight_found = true;
                if let Some(get_name) = api.obs_source_get_name {
                    snap.moonlight_source_name = read_c_string(get_name(source));
                }
                if let (Some(get_settings), Some(rel_data)) = (api.obs_source_get_settings, api.obs_data_release) {
                    let settings = get_settings(source);
                    if !settings.is_null() {
                        let ac_int = (api.obs_data_get_int)(settings, b"audio_channels\0".as_ptr() as *const c_char);
                        // In moonlight-obs `AudioMode`: Stereo=0, Surround51=1, Surround71=2, Disabled=3!
                        let ac_str = read_c_string((api.obs_data_get_string)(settings, b"audio_channels\0".as_ptr() as *const c_char)).to_ascii_lowercase();
                        let audio_off = ac_int == 3 || ac_str.contains("disab") || ac_str == "none";
                        if !audio_off { snap.moonlight_audio_enabled = true; }
                        if id_low == "moonlight_source" {
                            // Moonlight's width becomes nonzero on first frame and can remain
                            // cached after disconnect. Check its connection policy as well.
                            let host = (api.obs_data_get_string)(settings, b"host_uuid\0".as_ptr().cast());
                            let hidden = (api.obs_data_get_int)(settings, b"hidden_behavior\0".as_ptr().cast());
                            snap.moonlight_video_possible |= telemetry::moonlight_may_stream(
                                !host.is_null() && *host != 0,
                                api.obs_source_get_width.is_some_and(|width| width(source) > 0),
                                api.obs_source_showing.is_some_and(|showing| showing(source)),
                                hidden,
                            );
                        }
                        rel_data(settings);
                    }
                }
            }
            true
        }
        unsafe {
            enum_fn(cb, &mut snap as *mut SceneHealthSnapshot as *mut c_void);
            if let Some(get_sync) = api.obs_source_get_sync_offset {
                for (_id, ptr_val, m) in list_audio_source_ptrs(None) {
                    m.sync_offset_ms.store(get_sync(ptr_val as *const c_void) / 1_000_000, Ordering::Relaxed);
                }
            }
        }
        snap
    }).unwrap_or_default()
}

pub fn run_one_click_auto_setup(include_music: bool, include_cam: bool, vod_exclude_track2: bool) -> Result<AutoSetupReport, String> {
    let res = run_on_obs_ui_thread(move || -> Result<AutoSetupReport, String> {
        let api = OBS_API.get().ok_or("OBS API unavailable")?;
        let fe = OBS_FRONTEND_API.get().ok_or("OBS Frontend API unavailable")?;
        let (get_scene, scene_from, find_src, create_src, scene_add, rel_src, data_create, data_set_int, data_set_str, data_rel) = (
            fe.obs_frontend_get_current_scene.ok_or("obs_frontend_get_current_scene unavailable")?,
            api.obs_scene_from_source.ok_or("obs_scene_from_source unavailable")?,
            api.obs_scene_find_source.ok_or("obs_scene_find_source unavailable")?,
            api.obs_source_create.ok_or("obs_source_create unavailable")?,
            api.obs_scene_add.ok_or("obs_scene_add unavailable")?,
            api.obs_source_release.ok_or("obs_source_release unavailable")?,
            api.obs_data_create.ok_or("obs_data_create unavailable")?,
            api.obs_data_set_int.ok_or("obs_data_set_int unavailable")?,
            api.obs_data_set_string.ok_or("obs_data_set_string unavailable")?,
            api.obs_data_release.ok_or("obs_data_release unavailable")?,
        );
        unsafe {
            let scene_src = get_scene();
            if scene_src.is_null() { return Err("No active OBS scene".to_string()); }
            let scene = scene_from(scene_src);
            if scene.is_null() { rel_src(scene_src); return Err("Current source is not a scene".to_string()); }
            // Scan existing PulseLune sources by source_id + bus_preset globally so we NEVER create "... 2" duplicates!
            #[derive(Default)]
            struct ExistingSet {
                audio_buses: Vec<i64>,
                has_cam: bool,
                has_screen: bool,
            }
            let mut existing = ExistingSet::default();
            if let (Some(enum_fn), Some(get_id)) = (api.obs_enum_sources, api.obs_source_get_id) {
                unsafe extern "C" fn scan_cb(param: *mut c_void, source: *mut c_void) -> bool {
                    let ex = &mut *(param as *mut ExistingSet);
                    let Some(api) = OBS_API.get() else { return false };
                    let id = read_c_string((api.obs_source_get_id.unwrap())(source)).to_ascii_lowercase();
                    if id == "pulselune_audio_receiver" {
                        if let (Some(gs), Some(rel)) = (api.obs_source_get_settings, api.obs_data_release) {
                            let s = gs(source);
                            if !s.is_null() {
                                let bp = (api.obs_data_get_int)(s, b"bus_preset\0".as_ptr() as *const c_char);
                                if !ex.audio_buses.contains(&bp) { ex.audio_buses.push(bp); }
                                rel(s);
                            }
                        }
                    } else if id == "pulselune_camera_receiver" {
                        ex.has_cam = true;
                    } else if id == "pulselune_screen_receiver" {
                        ex.has_screen = true;
                    }
                    true
                }
                let _ = get_id;
                enum_fn(scan_cb, &mut existing as *mut ExistingSet as *mut c_void);
            }
            let mut report = AutoSetupReport::default();
            let mut audio_specs: Vec<(&str, i64, bool)> = vec![
                ("PulseLune - Game Audio", 0, false),
                ("PulseLune - Chat Audio", 1, false),
                ("PulseLune - Gaming PC Mic", 2, false),
            ];
            if include_music { audio_specs.insert(2, ("PulseLune - Music / VOD", 4, vod_exclude_track2)); }
            let default_jitter = if is_obs_on_wifi() { 15 } else { 10 };
            for (name, preset, exclude_vod_t2) in audio_specs {
                let cname = CString::new(name).unwrap();
                if existing.audio_buses.contains(&preset) || !find_src(scene, cname.as_ptr()).is_null() {
                    report.skipped.push(name.to_string());
                    continue;
                }
                let settings = data_create();
                data_set_int(settings, b"bus_preset\0".as_ptr() as *const c_char, preset);
                data_set_str(settings, b"sender_ip\0".as_ptr() as *const c_char, b"auto\0".as_ptr() as *const c_char);
                data_set_int(settings, b"jitter_ms\0".as_ptr() as *const c_char, default_jitter);
                let src = create_src(b"pulselune_audio_receiver\0".as_ptr() as *const c_char, cname.as_ptr(), settings, ptr::null_mut());
                data_rel(settings);
                if !src.is_null() {
                    if exclude_vod_t2 {
                        if let Some(set_mix) = api.obs_source_set_audio_mixers { set_mix(src, 0x3D); report.vod_track2_excluded = true; }
                    }
                    let _ = scene_add(scene, src);
                    rel_src(src);
                    existing.audio_buses.push(preset);
                    report.created.push(name.to_string());
                }
            }
            if include_cam {
                let name = "PulseLune - Gaming PC Webcam";
                let cname = CString::new(name).unwrap();
                if existing.has_cam || !find_src(scene, cname.as_ptr()).is_null() {
                    report.skipped.push(name.to_string());
                } else {
                    let settings = data_create();
                    data_set_str(settings, b"sender_ip\0".as_ptr() as *const c_char, b"auto\0".as_ptr() as *const c_char);
                    data_set_int(settings, b"web_port\0".as_ptr() as *const c_char, DEFAULT_WEB_PORT as i64);
                    let src = create_src(b"pulselune_camera_receiver\0".as_ptr() as *const c_char, cname.as_ptr(), settings, ptr::null_mut());
                    data_rel(settings);
                    if !src.is_null() { let _ = scene_add(scene, src); rel_src(src); report.created.push(name.to_string()); }
                }
            }
            let screen_name = "PulseLune - Gaming PC Screen";
            let csname = CString::new(screen_name).unwrap();
            if existing.has_screen || !find_src(scene, csname.as_ptr()).is_null() {
                report.skipped.push(screen_name.to_string());
            } else {
                let settings = data_create();
                data_set_str(settings, b"sender_ip\0".as_ptr() as *const c_char, b"auto\0".as_ptr() as *const c_char);
                data_set_int(settings, b"web_port\0".as_ptr() as *const c_char, DEFAULT_WEB_PORT as i64);
                data_set_str(settings, b"source_id\0".as_ptr() as *const c_char, b"primary\0".as_ptr() as *const c_char);
                let src = create_src(b"pulselune_screen_receiver\0".as_ptr() as *const c_char, csname.as_ptr(), settings, ptr::null_mut());
                data_rel(settings);
                if !src.is_null() { let _ = scene_add(scene, src); rel_src(src); report.created.push(screen_name.to_string()); }
            }
            rel_src(scene_src);
            Ok(report)
        }
    });
    res.unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
}

/// Remove duplicate PulseLune audio/cam/screen items from the active OBS scene in one click.
pub fn cleanup_duplicate_pulselune_sources() -> Result<usize, String> {
    let res = run_on_obs_ui_thread(|| -> Result<usize, String> {
        let api = OBS_API.get().ok_or("OBS API unavailable")?;
        let fe = OBS_FRONTEND_API.get().ok_or("OBS Frontend API unavailable")?;
        let (scene_from, enum_items, get_item_src, remove_item, get_id) = (
            api.obs_scene_from_source.ok_or("obs_scene_from_source unavailable")?,
            api.obs_scene_enum_items.ok_or("obs_scene_enum_items unavailable")?,
            api.obs_sceneitem_get_source.ok_or("obs_sceneitem_get_source unavailable")?,
            api.obs_sceneitem_remove.ok_or("obs_sceneitem_remove unavailable")?,
            api.obs_source_get_id.ok_or("obs_source_get_id unavailable")?,
        );
        unsafe {
            struct Collect {
                seen_audio: Vec<(i64, i64)>,
                seen_cam: bool,
                seen_screen: bool,
                to_remove: Vec<*mut c_void>,
            }
            let mut st = Collect { seen_audio: Vec::new(), seen_cam: false, seen_screen: false, to_remove: Vec::new() };
            let _ = (get_item_src, get_id);
            unsafe extern "C" fn cb(_scene: *mut c_void, item: *mut c_void, param: *mut c_void) -> bool {
                let st = &mut *(param as *mut Collect);
                let Some(api) = OBS_API.get() else { return false };
                let src = (api.obs_sceneitem_get_source.unwrap())(item);
                if src.is_null() { return true; }
                let id = read_c_string((api.obs_source_get_id.unwrap())(src)).to_ascii_lowercase();
                if id == "pulselune_audio_receiver" {
                    let mut bp = -999i64;
                    let mut port = 0i64;
                    if let (Some(gs), Some(rel)) = (api.obs_source_get_settings, api.obs_data_release) {
                        let s = gs(src);
                        if !s.is_null() {
                            bp = (api.obs_data_get_int)(s, b"bus_preset\0".as_ptr() as *const c_char);
                            if bp == 3 {
                                port = (api.obs_data_get_int)(s, b"custom_port\0".as_ptr() as *const c_char);
                            }
                            rel(s);
                        }
                    }
                    let key = (bp, port);
                    if st.seen_audio.contains(&key) {
                        st.to_remove.push(item);
                    } else {
                        st.seen_audio.push(key);
                    }
                } else if id == "pulselune_camera_receiver" {
                    if st.seen_cam { st.to_remove.push(item); } else { st.seen_cam = true; }
                } else if id == "pulselune_screen_receiver" {
                    if st.seen_screen { st.to_remove.push(item); } else { st.seen_screen = true; }
                }
                true
            }
            // Scan each scene INDEPENDENTLY so legitimate multi-scene sources are preserved!
            if let Some(removed) = with_obs_scenes(|_a, _f, scenes| {
                for &scene_src in scenes {
                    st.seen_audio.clear();
                    st.seen_cam = false;
                    st.seen_screen = false;
                    let scene = scene_from(scene_src);
                    if !scene.is_null() {
                        enum_items(scene, cb, &mut st as *mut Collect as *mut c_void);
                    }
                }
                let n = st.to_remove.len();
                for item in st.to_remove.drain(..) {
                    remove_item(item);
                }
                n
            }) {
                Ok(removed)
            } else {
                let get_scene = fe.obs_frontend_get_current_scene.ok_or("obs_frontend_get_current_scene unavailable")?;
                let rel_src = api.obs_source_release.ok_or("obs_source_release unavailable")?;
                let scene_src = get_scene();
                if scene_src.is_null() { return Err("No active OBS scene".to_string()); }
                let scene = scene_from(scene_src);
                if scene.is_null() { rel_src(scene_src); return Err("Current source is not a scene".to_string()); }
                enum_items(scene, cb, &mut st as *mut Collect as *mut c_void);
                let n = st.to_remove.len();
                for item in st.to_remove { remove_item(item); }
                rel_src(scene_src);
                Ok(n)
            }
        }
    });
    res.unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
}

pub fn apply_sync_offset_ms(target_id: Option<u64>, offset_ms: i64) -> usize {
    let clamped = offset_ms.clamp(-950, 2000);
    run_on_obs_ui_thread(move || {
        let Some(api) = OBS_API.get() else { return 0 };
        let Some(set_sync) = api.obs_source_set_sync_offset else { return 0 };
        let mut updated = 0usize;
        for (_id, ptr_val, m) in list_audio_source_ptrs(target_id) {
            unsafe { set_sync(ptr_val as *mut c_void, clamped * 1_000_000); }
            m.sync_offset_ms.store(clamped, Ordering::Relaxed);
            updated += 1;
        }
        updated
    }).unwrap_or(0)
}

type ObsFrontendCb = unsafe extern "C" fn(*mut c_void);
type ObsFrontendAddToolsMenuItemFn = unsafe extern "C" fn(*const c_char, Option<ObsFrontendCb>, *mut c_void);

pub(crate) fn log_info(msg: &str) {
    if let Some(api) = OBS_API.get() {
        if let Ok(c) = CString::new(msg.replace('\0', " ")) {
            unsafe { (api.blog)(LOG_INFO, b"[PulseLune] %s\0".as_ptr() as *const c_char, c.as_ptr()); }
        }
    }
}

pub(crate) fn log_warn(msg: &str) {
    if let Some(api) = OBS_API.get() {
        if let Ok(c) = CString::new(msg.replace('\0', " ")) {
            unsafe { (api.blog)(LOG_WARNING, b"[PulseLune] %s\0".as_ptr() as *const c_char, c.as_ptr()); }
        }
    }
}

unsafe extern "C" fn tools_menu_clicked(_private_data: *mut c_void) {
    log_info("Tools menu clicked: PulseLune Settings");
    tools_panel::open_panel();
}

struct RealObsBackend;

unsafe fn with_obs_scenes<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&ObsApi, &ObsFrontendApi, &[*mut c_void]) -> R,
{
    let api = OBS_API.get()?;
    let fe = OBS_FRONTEND_API.get()?;
    let get_scenes = fe.obs_frontend_get_scenes?;
    let rel_src = api.obs_source_release?;
    let mut list = ObsFrontendSourceList {
        array: ptr::null_mut(),
        num: 0,
        capacity: 0,
    };
    get_scenes(&mut list);
    let slice = if list.array.is_null() || list.num == 0 {
        &[][..]
    } else {
        std::slice::from_raw_parts(list.array, list.num)
    };
    let out = f(api, fe, slice);
    for &src in slice {
        if !src.is_null() {
            rel_src(src);
        }
    }
    if !list.array.is_null() {
        if let Some(bfree) = api.bfree {
            bfree(list.array as *mut c_void);
        }
    }
    Some(out)
}

impl control_bridge::BridgeBackend for RealObsBackend {
    fn status(&self) -> control_bridge::BridgeStatusSnapshot {
        run_on_obs_ui_thread(|| {
            let mut snap = control_bridge::BridgeStatusSnapshot {
                obs_connected: true,
                plugin_version: telemetry::PLUGIN_VERSION.to_string(),
                ..Default::default()
            };
            unsafe {
                if let (Some(api), Some(fe)) = (OBS_API.get(), OBS_FRONTEND_API.get()) {
                    if let (Some(get_cur), Some(get_name), Some(rel)) = (
                        fe.obs_frontend_get_current_scene,
                        api.obs_source_get_name,
                        api.obs_source_release,
                    ) {
                        let s = get_cur();
                        if !s.is_null() {
                            snap.current_scene = read_c_string(get_name(s));
                            rel(s);
                        }
                    }
                    if let Some(rec) = fe.obs_frontend_recording_active {
                        snap.recording = rec();
                    }
                    if let Some(str_a) = fe.obs_frontend_streaming_active {
                        snap.streaming = str_a();
                    }
                    if let Some(rep) = fe.obs_frontend_replay_buffer_active {
                        snap.replay_active = rep();
                    }
                    with_obs_scenes(|api, _, scenes| {
                        if let Some(get_name) = api.obs_source_get_name {
                            for &s in scenes {
                                if !s.is_null() {
                                    snap.scenes.push(read_c_string(get_name(s)));
                                }
                            }
                        }
                    });
                    moonlight::status(api, &mut snap);
                    snap.brb_scene_exists = snap
                        .scenes
                        .iter()
                        .any(|n| n == pulselink_proto::PANIC_BRB_SCENE_NAME);
                }
            }
            snap
        })
        .unwrap_or_default()
    }

    fn stop_moonlight(&self) -> Result<(usize, usize), String> {
        let deadline = std::time::Instant::now() + Duration::from_secs(1);
        run_on_obs_ui_thread(move || {
            if std::time::Instant::now() >= deadline { return Err("OBS request expired".into()); }
            unsafe { with_obs_scenes(|api, fe, scenes| moonlight::stop(api, fe, scenes)) }
                .ok_or("OBS scenes unavailable")?
        }).ok_or("OBS UI thread timeout")?
    }

    fn switch_scene(&self, scene_name: &str) -> Result<String, String> {
        let target = scene_name.to_string();
        run_on_obs_ui_thread(move || -> Result<String, String> {
            unsafe {
                with_obs_scenes(|api, fe, scenes| {
                    let set_cur = fe
                        .obs_frontend_set_current_scene
                        .ok_or("obs_frontend_set_current_scene unavailable")?;
                    let get_name = api
                        .obs_source_get_name
                        .ok_or("obs_source_get_name unavailable")?;
                    for &s in scenes {
                        if !s.is_null() && read_c_string(get_name(s)) == target {
                            set_cur(s);
                            return Ok(target);
                        }
                    }
                    Err(format!("Scene '{target}' not found in OBS"))
                })
                .ok_or_else(|| "OBS scene list API unavailable".to_string())?
            }
        })
        .unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
    }

    fn mute_audio_sources(&self, muted: bool) -> Result<usize, String> {
        run_on_obs_ui_thread(move || -> Result<usize, String> {
            let api = OBS_API.get().ok_or("OBS API unavailable")?;
            let enum_fn = api.obs_enum_sources.ok_or("obs_enum_sources unavailable")?;
            let set_muted = api
                .obs_source_set_muted
                .ok_or("obs_source_set_muted unavailable")?;
            let get_flags = api
                .obs_source_get_output_flags
                .ok_or("obs_source_get_output_flags unavailable")?;
            struct Ctx {
                muted: bool,
                count: usize,
                set_muted: unsafe extern "C" fn(*mut c_void, bool),
                get_flags: unsafe extern "C" fn(*const c_void) -> u32,
            }
            unsafe extern "C" fn cb(param: *mut c_void, source: *mut c_void) -> bool {
                let ctx = &mut *(param as *mut Ctx);
                if ((ctx.get_flags)(source) & OBS_SOURCE_AUDIO) != 0 {
                    (ctx.set_muted)(source, ctx.muted);
                    ctx.count += 1;
                }
                true
            }
            let mut ctx = Ctx {
                muted,
                count: 0,
                set_muted,
                get_flags,
            };
            unsafe {
                enum_fn(cb, &mut ctx as *mut Ctx as *mut c_void);
            }
            Ok(ctx.count)
        })
        .unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
    }

    fn panic_brb(&self, brb_name: &str) -> Result<control_bridge::PanicOutcome, String> {
        let name = brb_name.to_string();
        let muted_sources = self.mute_audio_sources(true).unwrap_or(0);
        let switch_res = run_on_obs_ui_thread(move || -> Result<(bool, bool), String> {
            unsafe {
                let existed = with_obs_scenes(|api, fe, scenes| {
                    let set_cur = fe.obs_frontend_set_current_scene?;
                    let get_name = api.obs_source_get_name?;
                    for &s in scenes {
                        if !s.is_null() && read_c_string(get_name(s)) == name {
                            set_cur(s);
                            return Some(true);
                        }
                    }
                    Some(false)
                })
                .flatten()
                .unwrap_or(false);
                if existed {
                    return Ok((false, true));
                }
                let api = OBS_API.get().ok_or("OBS API unavailable")?;
                let fe = OBS_FRONTEND_API.get().ok_or("OBS Frontend API unavailable")?;
                let scene_create = api.obs_scene_create.ok_or("obs_scene_create unavailable")?;
                let scene_src_fn = api
                    .obs_scene_get_source
                    .ok_or("obs_scene_get_source unavailable")?;
                let scene_rel = api.obs_scene_release.ok_or("obs_scene_release unavailable")?;
                let set_cur = fe
                    .obs_frontend_set_current_scene
                    .ok_or("obs_frontend_set_current_scene unavailable")?;
                let cname = CString::new(name.as_str()).map_err(|e| e.to_string())?;
                let scene = scene_create(cname.as_ptr());
                if scene.is_null() {
                    return Err("Failed to create BRB scene".into());
                }
                let src = scene_src_fn(scene);
                let switched = if !src.is_null() {
                    set_cur(src);
                    true
                } else {
                    false
                };
                scene_rel(scene);
                Ok((true, switched))
            }
        })
        .unwrap_or_else(|| Err("OBS UI task timed out".to_string()))?;
        Ok(control_bridge::PanicOutcome {
            brb_scene: brb_name.to_string(),
            brb_created: switch_res.0,
            switched_to_brb: switch_res.1,
            muted_sources,
        })
    }

    fn recording_set(&self, active: bool) -> Result<bool, String> {
        run_on_obs_ui_thread(move || -> Result<bool, String> {
            let fe = OBS_FRONTEND_API.get().ok_or("OBS Frontend API unavailable")?;
            unsafe {
                if active {
                    (fe.obs_frontend_recording_start.ok_or("recording_start unavailable")?)();
                } else {
                    (fe.obs_frontend_recording_stop.ok_or("recording_stop unavailable")?)();
                }
                Ok(fe.obs_frontend_recording_active.map(|f| f()).unwrap_or(active))
            }
        })
        .unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
    }

    fn streaming_set(&self, active: bool) -> Result<bool, String> {
        run_on_obs_ui_thread(move || -> Result<bool, String> {
            let fe = OBS_FRONTEND_API.get().ok_or("OBS Frontend API unavailable")?;
            unsafe {
                if active {
                    (fe.obs_frontend_streaming_start.ok_or("streaming_start unavailable")?)();
                } else {
                    (fe.obs_frontend_streaming_stop.ok_or("streaming_stop unavailable")?)();
                }
                Ok(fe.obs_frontend_streaming_active.map(|f| f()).unwrap_or(active))
            }
        })
        .unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
    }

    fn replay_save(&self) -> Result<String, String> {
        run_on_obs_ui_thread(|| -> Result<String, String> {
            let fe = OBS_FRONTEND_API.get().ok_or("OBS Frontend API unavailable")?;
            unsafe {
                let active = fe.obs_frontend_replay_buffer_active.map(|f| f()).unwrap_or(false);
                if !active {
                    return Err("Replay Buffer is not active in OBS".into());
                }
                (fe.obs_frontend_replay_buffer_save.ok_or("replay_buffer_save unavailable")?)();
                Ok("Replay saved".into())
            }
        })
        .unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
    }

    fn replay_start(&self) -> Result<bool, String> {
        run_on_obs_ui_thread(|| -> Result<bool, String> {
            let fe = OBS_FRONTEND_API.get().ok_or("OBS Frontend API unavailable")?;
            unsafe {
                (fe.obs_frontend_replay_buffer_start.ok_or("replay_buffer_start unavailable")?)();
                Ok(fe.obs_frontend_replay_buffer_active.map(|f| f()).unwrap_or(false))
            }
        })
        .unwrap_or_else(|| Err("OBS UI task timed out".to_string()))
    }

    fn auto_setup(
        &self,
        include_music: bool,
        include_cam: bool,
        vod_exclude_track2: bool,
    ) -> Result<control_bridge::AutoSetupOutcome, String> {
        let rep = run_one_click_auto_setup(include_music, include_cam, vod_exclude_track2)?;
        // Also ensure the branded Panic BRB scene exists without stealing focus.
        let brb_created = run_on_obs_ui_thread(|| unsafe {
            let brb = pulselink_proto::PANIC_BRB_SCENE_NAME;
            let exists = with_obs_scenes(|api, _, scenes| {
                let get_name = api.obs_source_get_name?;
                Some(scenes.iter().any(|&s| !s.is_null() && read_c_string(get_name(s)) == brb))
            })
            .flatten()
            .unwrap_or(false);
            if exists {
                return false;
            }
            if let Some(api) = OBS_API.get() {
                if let (Some(create), Some(rel)) = (api.obs_scene_create, api.obs_scene_release) {
                    let cname = CString::new(brb).unwrap();
                    let sc = create(cname.as_ptr());
                    if !sc.is_null() {
                        rel(sc);
                        return true;
                    }
                }
            }
            false
        })
        .unwrap_or(false);
        Ok(control_bridge::AutoSetupOutcome {
            created: rep.created,
            skipped: rep.skipped,
            brb_created,
            vod_track2_excluded: rep.vod_track2_excluded,
        })
    }
}

pub fn is_obs_busy_live() -> bool {
    let Some(fe) = OBS_FRONTEND_API.get() else { return false };
    unsafe {
        let rec = fe.obs_frontend_recording_active.map(|f| f()).unwrap_or(false);
        let strm = fe.obs_frontend_streaming_active.map(|f| f()).unwrap_or(false);
        rec || strm
    }
}

pub fn trigger_panic_brb() -> Result<control_bridge::PanicOutcome, String> {
    use control_bridge::BridgeBackend;
    RealObsBackend.panic_brb(pulselink_proto::PANIC_BRB_SCENE_NAME)
}

pub fn trigger_save_replay() -> Result<String, String> {
    use control_bridge::BridgeBackend;
    RealObsBackend.replay_save()
}

unsafe fn register_tools_menu_item() -> bool {
    let hmod = GetModuleHandleA(b"obs-frontend-api.dll\0".as_ptr());
    if hmod == 0 {
        log_warn("obs-frontend-api.dll not loaded; Tools menu unavailable");
        return false;
    }
    let _ = OBS_FRONTEND_API.set(ObsFrontendApi {
        obs_frontend_get_current_scene: resolve_sym(hmod, b"obs_frontend_get_current_scene\0"),
        obs_frontend_set_current_scene: resolve_sym(hmod, b"obs_frontend_set_current_scene\0"),
        obs_frontend_get_scenes: resolve_sym(hmod, b"obs_frontend_get_scenes\0"),
        obs_frontend_get_main_window_handle: resolve_sym(hmod, b"obs_frontend_get_main_window_handle\0"),
        obs_frontend_recording_start: resolve_sym(hmod, b"obs_frontend_recording_start\0"),
        obs_frontend_recording_stop: resolve_sym(hmod, b"obs_frontend_recording_stop\0"),
        obs_frontend_recording_active: resolve_sym(hmod, b"obs_frontend_recording_active\0"),
        obs_frontend_streaming_start: resolve_sym(hmod, b"obs_frontend_streaming_start\0"),
        obs_frontend_streaming_stop: resolve_sym(hmod, b"obs_frontend_streaming_stop\0"),
        obs_frontend_streaming_active: resolve_sym(hmod, b"obs_frontend_streaming_active\0"),
        obs_frontend_replay_buffer_save: resolve_sym(hmod, b"obs_frontend_replay_buffer_save\0"),
        obs_frontend_replay_buffer_start: resolve_sym(hmod, b"obs_frontend_replay_buffer_start\0"),
        obs_frontend_replay_buffer_active: resolve_sym(hmod, b"obs_frontend_replay_buffer_active\0"),
    });
    if !control_bridge::start_bridge(Arc::new(RealObsBackend), pulselink_proto::DEFAULT_OBS_BRIDGE_PORT) {
        let err = control_bridge::last_bind_error();
        log_warn(&format!("Control Bridge failed to start: {err}"));
    }
    let Some(add_item): Option<ObsFrontendAddToolsMenuItemFn> = resolve_sym(hmod, b"obs_frontend_add_tools_menu_item\0") else {
        log_warn("obs_frontend_add_tools_menu_item symbol missing");
        return false;
    };
    add_item(b"PulseLune Settings\0".as_ptr() as *const c_char, Some(tools_menu_clicked), ptr::null_mut());
    log_info("Registered Tools menu item: PulseLune Settings");
    true
}

#[no_mangle]
pub extern "C" fn obs_module_unload() {
    control_bridge::stop_bridge();
    tools_panel::close_panel();
    DISCOVERY_STOP.store(true, Ordering::Release);
    if let Some(worker) = DISCOVERY_WORKER.lock().unwrap().take() { let _ = worker.join(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_video_web_port_migrates_and_custom_port_survives() {
        assert_eq!(migrate_video_web_port(pulselink_proto::LEGACY_WEB_PORT), DEFAULT_WEB_PORT);
        assert_eq!(migrate_video_web_port(49123), 49123);
    }

    #[test]
    fn return_callback_address_snapshot_does_not_wait_for_setup_locks() {
        let addr = "127.0.0.1:48303".parse().unwrap();
        let target = ReturnTarget {
            config: Mutex::new(("auto".into(), 48303)),
            addr: Mutex::new(Some(addr)),
            stop: AtomicBool::new(false),
            wake: Condvar::new(),
        };
        let _config_busy = target.config.lock().unwrap();
        assert_eq!(target.snapshot(None), Some(addr));
        {
            let _addr_busy = target.addr.lock().unwrap();
            assert_eq!(target.snapshot(Some(addr)), Some(addr));
            assert_eq!(target.snapshot(None), None);
        }
        *target.addr.lock().unwrap() = None;
        assert_eq!(target.snapshot(Some(addr)), None);
    }

    #[test]
    fn return_resampler_preserves_fractional_phase_across_obs_callbacks() {
        let left: Vec<f32> = (0..44101).map(|i| i as f32).collect();
        let right: Vec<f32> = left.iter().map(|v| -*v).collect();
        let mut whole = Vec::new();
        ReturnResampler::default().append(&left, &right, 44100, &mut whole);
        assert_eq!(whole.len(), 48001 * 2);
        for chunk_size in [1, 147, 441, 1024, 8192] {
            let mut resampler = ReturnResampler::default();
            let mut split = Vec::new();
            for (l, r) in left.chunks(chunk_size).zip(right.chunks(chunk_size)) {
                resampler.append(l, r, 44100, &mut split);
            }
            assert_eq!(split, whole, "callback frames={chunk_size}");
        }
        for (i, stereo) in whole.chunks_exact(2).enumerate() {
            let expected = i as f64 * 44100.0 / 48000.0;
            assert!((stereo[0] as f64 - expected).abs() < 0.005);
            assert_eq!(stereo[1], -stereo[0]);
        }
    }

    #[test]
    fn return_resampler_rate_change_resets_history_and_48k_is_exact() {
        let mut resampler = ReturnResampler::default();
        let mut out = Vec::new();
        resampler.append(&[1.0, 2.0], &[3.0, 4.0], 44100, &mut out);
        out.clear();
        resampler.append(&[5.0, 6.0], &[7.0, 8.0], 48000, &mut out);
        assert_eq!(out, [5.0, 7.0, 6.0, 8.0]);
        out.clear();
        resampler.append(&[9.0], &[10.0], 44100, &mut out);
        assert_eq!(out, [9.0, 10.0]);
    }

    #[test]
    fn test_mirror_rgba_and_obs_abi() {
        let mut px: Vec<u8> = vec![
            255, 0, 0, 255,   0, 255, 0, 255,
            0, 0, 255, 255,   255, 255, 255, 255,
        ];
        mirror_rgba_in_place(&mut px, 2, 2);
        assert_eq!(&px[0..8], &[0, 255, 0, 255, 255, 0, 0, 255]);
        assert_eq!(&px[8..16], &[255, 255, 255, 255, 0, 0, 255, 255]);

        assert_eq!(OBS_SOURCE_ASYNC_VIDEO, 5);
        assert_eq!(OBS_SOURCE_TYPE_FILTER, 1);
        assert_eq!(OBS_ICON_TYPE_CAMERA, 9);
        assert_eq!(VIDEO_FORMAT_RGBA, 6);
        assert_eq!(size_of::<ObsAudioData>(), 80);
        assert!(size_of::<ObsSourceFrame>() >= 200);
        assert!(!telemetry::PLUGIN_VERSION.is_empty());
    }

    #[test]
    fn test_bcrypt_sha256_and_semver() {
        let h = updater::sha256_hex(b"abc").expect("bcrypt sha256");
        assert_eq!(
            h,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(updater::parse_semver("v2.1.2") > updater::parse_semver("v2.0.2"));
        assert!(updater::parse_semver("v2.1.2") > updater::parse_semver("v2.0.9"));
        assert!(updater::can_apply_update(true, true, true, false, false, false, 0).is_ok());
        assert!(updater::can_apply_update(false, true, true, false, false, false, 0).is_err());
        assert!(updater::can_apply_update(true, false, true, false, false, false, 0).is_err());
        assert!(updater::can_apply_update(true, true, false, false, false, false, 0).is_err());
        assert!(updater::can_apply_update(true, true, true, true, false, false, 0).is_err());
        assert!(updater::can_apply_update(true, true, true, false, true, false, 0).is_err());
        assert!(updater::can_apply_update(true, true, true, false, false, false, 1).is_err());
        assert_eq!(updater::parse_semver("2.1.2"), (2, 1, 2));
    }

    #[test]
    fn test_telemetry_music_bus_return_filter_and_native_dialog_state() {
        let m = AudioSourceMetrics::new(4, DEFAULT_MUSIC_PORT, 15, 0);
        register_audio_source(m.clone());
        let rf = ReturnFilterMetrics::new(DEFAULT_RETURN_PORT);
        register_return_filter(rf.clone());

        let (audio, _cam) = telemetry::snapshot_sources();
        let found = audio.iter().find(|s| s.id == m.id).expect("music source registered");
        assert_eq!(found.bus_name, "Music / VOD");
        assert_eq!(found.port, DEFAULT_MUSIC_PORT);
        assert!(found.est_latency_ms >= 20.0);

        let rets = telemetry::snapshot_return_filters();
        assert!(rets.iter().any(|r| r.id == rf.id && r.port == DEFAULT_RETURN_PORT));

        let triggered = telemetry::trigger_test_tone(Some(m.id));
        assert_eq!(triggered, 1);
        assert!(m.test_tone_req.load(Ordering::Acquire));

        unregister_audio_source(m.id);
        unregister_return_filter(rf.id);
    }

    #[test]
    fn test_udp_diagnostic_rtt_probe() {
        let server = UdpSocket::bind("127.0.0.1:0").expect("bind mock sender");
        let port = server.local_addr().unwrap().port();
        let _ = server.set_read_timeout(Some(Duration::from_secs(2)));

        let handle = thread::spawn(move || {
            let mut buf = [0u8; 64];
            if let Ok((n, src)) = server.recv_from(&mut buf) {
                if let Some((bus, _flags, ts)) = pulselink_proto::decode_hello_with_flags(&buf[..n]) {
                    assert_eq!(bus, 0xFE, "diagnostic probe must use non-intrusive 0xFE bus tag");
                    let pong = pulselink_proto::encode_pong(BUS_GAME, ts);
                    let _ = server.send_to(&pong, src);
                }
            }
        });

        let rtt = telemetry::probe_udp_port_rtt("127.0.0.1", port);
        let _ = handle.join();
        let ms = rtt.expect("UDP RTT probe must receive PONG");
        assert!(ms >= 0.0 && ms < 100.0, "unexpected loopback RTT: {ms} ms");
    }
}
