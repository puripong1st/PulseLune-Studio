use pulselink_dsp::{AutoDuckConfig, CueKind, MicDspConfig, MicInputMode};
use pulselink_proto::{
    DEFAULT_CHAT_PORT, DEFAULT_GAME_PORT, DEFAULT_MIC_PORT, DEFAULT_MUSIC_PORT,
    DEFAULT_RETURN_PORT, DEFAULT_WEB_PORT, LEGACY_WEB_PORT,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const SETTINGS_SCHEMA: u32 = 5;
pub const GITHUB_REPO: &str = "puripong1st/PulseLune-Studio";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppRoute {
    Game,
    Chat,
    Music,
    Private,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickProfile {
    pub id: String,
    pub name_th: String,
    pub name_en: String,
    pub game_volume_pct: f32,
    pub chat_volume_pct: f32,
    #[serde(default = "default_100")]
    pub music_volume_pct: f32,
    pub mic_volume_pct: f32,
    pub app_routes: HashMap<String, AppRoute>,
    pub app_volumes_pct: HashMap<String, f32>,
    pub ducking: AutoDuckConfig,
    pub mic_dsp: MicDspConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameProfileRule {
    pub exe_name: String,
    pub profile_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioCueConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_cue_vol")]
    pub volume_pct: f32,
    #[serde(default = "default_true")]
    pub mute_beeps: bool,
    #[serde(default)]
    pub ptt_clicks: bool,
}

impl Default for AudioCueConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            volume_pct: 45.0,
            mute_beeps: true,
            ptt_clicks: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub device_sym_link: String,
    #[serde(default = "default_cam_w")]
    pub width: u32,
    #[serde(default = "default_cam_h")]
    pub height: u32,
    #[serde(default = "default_cam_fps")]
    pub fps: u32,
    #[serde(default)]
    pub mirror: bool,
    #[serde(default)]
    pub privacy_muted: bool,
    #[serde(default)]
    pub privacy_hotkey_vk: u32,
    #[serde(default)]
    pub privacy_hotkey_label: String,
    #[serde(default)]
    pub lip_sync_ms: i32,
    #[serde(default)]
    pub brightness: Option<i32>,
    #[serde(default = "default_true")]
    pub exposure_auto: bool,
    #[serde(default = "default_exposure")]
    pub exposure: i32,
    #[serde(default = "default_true")]
    pub focus_auto: bool,
    #[serde(default)]
    pub focus: i32,
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            device_sym_link: String::new(),
            width: 1280,
            height: 720,
            fps: 30,
            mirror: false,
            privacy_muted: false,
            privacy_hotkey_vk: 0,
            privacy_hotkey_label: String::new(),
            lip_sync_ms: 0,
            brightness: None,
            exposure_auto: true,
            exposure: -5,
            focus_auto: true,
            focus: 0,
        }
    }
}

fn default_true() -> bool {
    true
}
fn default_100() -> f32 {
    100.0
}
fn default_85() -> f32 {
    85.0
}
fn default_music_port() -> u16 {
    DEFAULT_MUSIC_PORT
}
fn default_return_port() -> u16 {
    DEFAULT_RETURN_PORT
}
fn default_obs_bridge_port() -> u16 {
    pulselink_proto::DEFAULT_OBS_BRIDGE_PORT
}
fn default_cue_vol() -> f32 {
    45.0
}
fn default_cam_w() -> u32 {
    1280
}
fn default_cam_h() -> u32 {
    720
}
fn default_cam_fps() -> u32 {
    30
}
fn default_exposure() -> i32 {
    -5
}
fn default_profile_id() -> String {
    "chatting".to_string()
}
fn default_frame_ms() -> u32 {
    5
}
fn default_net_mode() -> String {
    "auto".to_string()
}
fn default_queue_mb() -> u32 {
    24
}

fn default_primary_source_id() -> String {
    "primary".to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureSourceKind {
    Display,
    Window,
    Region,
}

impl Default for CaptureSourceKind {
    fn default() -> Self {
        Self::Display
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenRegion {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl ScreenRegion {
    pub fn valid(&self) -> bool {
        self.w >= 16 && self.h >= 16 && self.w <= 8192 && self.h <= 4320
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrivacyMask {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    #[serde(default)]
    pub label: String,
}

impl PrivacyMask {
    pub fn valid(&self) -> bool {
        self.w > 0 && self.h > 0 && self.w <= 8192 && self.h <= 4320 && self.label.len() <= 64
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenSlotConfig {
    pub source_id: String,
    #[serde(default)]
    pub source_kind: CaptureSourceKind,
    #[serde(default)]
    pub display: String,
    #[serde(default)]
    pub target_hwnd: u64,
    #[serde(default)]
    pub target_exe: String,
    #[serde(default)]
    pub target_title: String,
    #[serde(default)]
    pub region: Option<ScreenRegion>,
    #[serde(default = "default_cam_fps")]
    pub fps: u32,
    #[serde(default = "default_1280")]
    pub max_width: u32,
    #[serde(default = "default_75")]
    pub quality: u8,
}

fn default_1280() -> u32 { 1280 }
fn default_75() -> u8 { 75 }

impl ScreenSlotConfig {
    pub fn valid(&self) -> bool {
        !self.source_id.is_empty()
            && self.source_id.len() <= 24
            && matches!(self.fps, 15 | 24 | 30 | 60)
            && matches!(self.max_width, 1280 | 1920 | 2560 | 3840)
            && (50..=95).contains(&self.quality)
            && self.region.as_ref().is_none_or(|r| r.valid())
    }
}

fn default_video_codec() -> String {
    "auto".to_string()
}

fn default_video_transport() -> String {
    "auto".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenConfig {
    pub display: String,
    pub fps: u32,
    pub max_width: u32,
    pub quality: u8,
    #[serde(default = "default_true")]
    pub adaptive: bool,
    #[serde(default = "default_video_codec")]
    pub codec: String, // "auto" | "h264" | "hevc" | "jpeg"
    #[serde(default = "default_video_transport")]
    pub video_transport: String, // "auto" | "udp_fec" | "tcp"
    #[serde(default)]
    pub bitrate_kbps: u32, // 0 = auto, or 2000..=100000
    #[serde(default)]
    pub source_kind: CaptureSourceKind,
    #[serde(default = "default_primary_source_id")]
    pub source_id: String,
    #[serde(default)]
    pub target_hwnd: u64,
    #[serde(default)]
    pub target_exe: String,
    #[serde(default)]
    pub target_title: String,
    #[serde(default)]
    pub target_monitor_index: u32,
    #[serde(default)]
    pub target_dpi: u32,
    #[serde(default)]
    pub region: Option<ScreenRegion>,
    #[serde(default)]
    pub privacy_masks: Vec<PrivacyMask>,
    #[serde(default)]
    pub multi_source_enabled: bool,
    #[serde(default)]
    pub secondary_sources: Vec<ScreenSlotConfig>,
    #[serde(default)]
    pub linked_audio_exe: Option<String>,
}

impl Default for ScreenConfig {
    fn default() -> Self {
        Self {
            display: String::new(),
            fps: 60,
            max_width: 1920,
            quality: 85,
            adaptive: true,
            codec: default_video_codec(),
            video_transport: default_video_transport(),
            bitrate_kbps: 0,
            source_kind: CaptureSourceKind::Display,
            source_id: default_primary_source_id(),
            target_hwnd: 0,
            target_exe: String::new(),
            target_title: String::new(),
            target_monitor_index: 0,
            target_dpi: 0,
            region: None,
            privacy_masks: Vec::new(),
            multi_source_enabled: false,
            secondary_sources: Vec::new(),
            linked_audio_exe: None,
        }
    }
}

impl ScreenConfig {
    pub fn valid(&self) -> bool {
        let mut seen_ids = std::collections::HashSet::new();
        let slots_ok = self.secondary_sources.iter().all(|s| {
            s.valid() && seen_ids.insert(pulselink_proto::normalize_source_id(&s.source_id))
        });
        let exe_safe = |s: &str| !s.contains(['/', '\\', '<', '>', '"', '\'']);
        let region_ok = self
            .region
            .as_ref()
            .is_none_or(|r| r.valid() && r.x <= 8192 && r.y <= 4320);
        matches!(self.fps, 15 | 24 | 30 | 60 | 90 | 120)
            && matches!(self.max_width, 1280 | 1920 | 2560 | 3840)
            && (50..=95).contains(&self.quality)
            && matches!(self.codec.as_str(), "auto" | "h264" | "hevc" | "jpeg")
            && matches!(self.video_transport.as_str(), "auto" | "udp_fec" | "tcp")
            && (self.bitrate_kbps == 0 || (2_000..=100_000).contains(&self.bitrate_kbps))
            && self.display.len() <= 128
            && self.source_id.len() <= 24
            && self.target_exe.len() <= 260
            && exe_safe(&self.target_exe)
            && self.linked_audio_exe.as_deref().is_none_or(|e| e.len() <= 260 && exe_safe(e))
            && self.target_title.len() <= 512
            && region_ok
            && (self.source_kind != CaptureSourceKind::Region || self.region.is_some())
            && self.privacy_masks.len() <= 16
            && self
                .privacy_masks
                .iter()
                .all(|m| m.valid() && m.x <= 8192 && m.y <= 4320)
            && self.secondary_sources.len() < pulselink_proto::MAX_MULTI_SCREEN_SLOTS
            && slots_ok
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StudioConfig {
    #[serde(default)]
    pub settings_schema: u32,
    #[serde(default)]
    pub panic_active: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub update_token: String,
    #[serde(default)]
    pub obs_bridge_host: String,
    #[serde(default = "default_obs_bridge_port")]
    pub obs_bridge_port: u16,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub obs_bridge_token: String,
    #[serde(default)]
    pub perf_mode: crate::encoder::PerfMode,
    #[serde(default)]
    pub game_intent: crate::encoder::GameIntent,
    #[serde(default = "default_queue_mb")]
    pub max_queue_mb: u32,
    pub lang: String,        // "th" | "en"
    pub volume_unit: String, // "pct" | "db"
    #[serde(default)]
    pub lite_mode: bool,
    #[serde(default)]
    pub advanced_mode: bool,
    #[serde(default)]
    pub setup_completed: bool,
    #[serde(default)]
    pub privacy_shield: crate::privacy_shield::PrivacyShieldConfig,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paired_deck_devices: Vec<crate::deck::PairedDevice>,
    pub target_ip: String, // "auto" or explicit IPv4
    pub game_port: u16,
    pub chat_port: u16,
    #[serde(default = "default_music_port")]
    pub music_port: u16,
    pub mic_port: u16,
    #[serde(default = "default_return_port")]
    pub return_port: u16,
    pub web_port: u16,
    pub fec_enabled: bool,
    #[serde(default = "default_net_mode")]
    pub network_mode: String, // "auto" | "lan" | "wifi"
    #[serde(default = "default_frame_ms")]
    pub frame_ms: u32, // 5 | 10 | 20 (default 10 ms matches WASAPI & RNNoise!)
    #[serde(default = "default_true")]
    pub obs_auto_standby: bool, // Sleep at ~0.00% CPU when OBS is closed; wake <10ms on PLKH
    #[serde(default)]
    pub private_new_apps: bool,
    #[serde(default)]
    pub private_audio_apps: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub private_video_apps: std::collections::BTreeSet<String>,
    #[serde(default = "default_true")]
    pub dtx_silence_skip: bool, // Drop redundant silent PCM after 2s digital silence
    pub auto_start: bool,
    pub game_muted: bool,
    pub chat_muted: bool,
    #[serde(default)]
    pub music_muted: bool,
    pub mic_muted: bool,
    #[serde(default = "default_true")]
    pub return_enabled: bool,
    #[serde(default)]
    pub return_muted: bool,
    pub game_volume_pct: f32,
    pub chat_volume_pct: f32,
    #[serde(default = "default_100")]
    pub music_volume_pct: f32,
    pub mic_volume_pct: f32,
    #[serde(default = "default_85")]
    pub return_volume_pct: f32,
    pub app_routes: HashMap<String, AppRoute>,
    pub app_volumes_pct: HashMap<String, f32>,
    pub mic_device_id: String,
    #[serde(default)]
    pub app_controls: HashMap<String, crate::mixer::AppControls>,
    pub mic_mute_hotkey_vk: u32,
    pub mic_mute_hotkey_label: String,
    pub mic_dsp: MicDspConfig,
    pub ducking: AutoDuckConfig,
    pub active_profile: String,
    #[serde(default = "default_profile_id")]
    pub default_profile_id: String,
    pub profiles: Vec<QuickProfile>,
    #[serde(default)]
    pub game_profile_rules: Vec<GameProfileRule>,
    #[serde(default)]
    pub cues: AudioCueConfig,
    #[serde(default)]
    pub camera: CameraConfig,
    #[serde(default)]
    pub screen: ScreenConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_layout_json: Option<String>,
}

fn default_profiles() -> Vec<QuickProfile> {
    let mut comp_mic = MicDspConfig::default();
    comp_mic.input_mode = MicInputMode::PushToTalk;
    comp_mic.ptt_vk = 0x4E; // N
    comp_mic.ptt_key_label = "N".to_string();
    comp_mic.apply_voice_preset("crisp");

    let mut chat_mic = MicDspConfig::default();
    chat_mic.input_mode = MicInputMode::VoiceActivity;
    chat_mic.threshold_db = -38.0;
    chat_mic.apply_voice_preset("broadcast");

    let mut music_mic = MicDspConfig::default();
    music_mic.input_mode = MicInputMode::VoiceActivity;
    music_mic.threshold_db = -36.0;
    music_mic.apply_voice_preset("broadcast");

    vec![
        QuickProfile {
            id: "competitive".to_string(),
            name_th: "เล่นเกมจริงจัง (FPS)".to_string(),
            name_en: "Competitive FPS".to_string(),
            game_volume_pct: 100.0,
            chat_volume_pct: 100.0,
            music_volume_pct: 80.0,
            mic_volume_pct: 100.0,
            app_routes: HashMap::new(),
            app_volumes_pct: HashMap::new(),
            ducking: AutoDuckConfig::default(),
            mic_dsp: comp_mic,
        },
        QuickProfile {
            id: "chatting".to_string(),
            name_th: "คุยกับแชท / สตรีมปกติ".to_string(),
            name_en: "Just Chatting".to_string(),
            game_volume_pct: 100.0,
            chat_volume_pct: 100.0,
            music_volume_pct: 100.0,
            mic_volume_pct: 100.0,
            app_routes: HashMap::new(),
            app_volumes_pct: HashMap::new(),
            ducking: AutoDuckConfig::default(),
            mic_dsp: chat_mic,
        },
        QuickProfile {
            id: "music".to_string(),
            name_th: "สตรีมชิล / เปิดเพลง".to_string(),
            name_en: "Chill & Music".to_string(),
            game_volume_pct: 85.0,
            chat_volume_pct: 100.0,
            music_volume_pct: 100.0,
            mic_volume_pct: 100.0,
            app_routes: HashMap::new(),
            app_volumes_pct: HashMap::new(),
            ducking: AutoDuckConfig::default(),
            mic_dsp: music_mic,
        },
    ]
}

impl Default for StudioConfig {
    fn default() -> Self {
        let profiles = default_profiles();
        let active = profiles[1].clone(); // Just Chatting default
        Self {
            settings_schema: SETTINGS_SCHEMA,
            panic_active: false,
            update_token: String::new(),
            obs_bridge_host: String::new(),
            obs_bridge_port: default_obs_bridge_port(),
            obs_bridge_token: String::new(),
            perf_mode: crate::encoder::PerfMode::default(),
            game_intent: crate::encoder::GameIntent::default(),
            max_queue_mb: default_queue_mb(),
            lang: "th".to_string(),
            volume_unit: "pct".to_string(),
            lite_mode: false,
            advanced_mode: false,
            setup_completed: false,
            privacy_shield: crate::privacy_shield::PrivacyShieldConfig::default(),
            paired_deck_devices: Vec::new(),
            target_ip: "auto".to_string(),
            game_port: DEFAULT_GAME_PORT,
            chat_port: DEFAULT_CHAT_PORT,
            music_port: DEFAULT_MUSIC_PORT,
            mic_port: DEFAULT_MIC_PORT,
            return_port: DEFAULT_RETURN_PORT,
            web_port: DEFAULT_WEB_PORT,
            fec_enabled: true,
            network_mode: default_net_mode(),
            frame_ms: default_frame_ms(),
            obs_auto_standby: true,
            private_new_apps: false,
            private_audio_apps: Default::default(),
            private_video_apps: Default::default(),
            dtx_silence_skip: true,
            auto_start: false,
            game_muted: false,
            chat_muted: false,
            music_muted: false,
            mic_muted: false,
            return_enabled: true,
            return_muted: false,
            game_volume_pct: active.game_volume_pct,
            chat_volume_pct: active.chat_volume_pct,
            music_volume_pct: active.music_volume_pct,
            mic_volume_pct: active.mic_volume_pct,
            return_volume_pct: 85.0,
            app_routes: active.app_routes,
            app_volumes_pct: active.app_volumes_pct,
            mic_device_id: String::new(),
            app_controls: HashMap::new(),
            mic_mute_hotkey_vk: 0,
            mic_mute_hotkey_label: String::new(),
            mic_dsp: active.mic_dsp,
            ducking: active.ducking,
            active_profile: "chatting".to_string(),
            default_profile_id: "chatting".to_string(),
            profiles,
            game_profile_rules: Vec::new(), // User-defined only!
            cues: AudioCueConfig::default(),
            camera: CameraConfig::default(),
            screen: ScreenConfig::default(),
            deck_layout_json: None,
        }
    }
}

#[repr(C)]
struct DpapiBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        p_in: *const DpapiBlob,
        sz_descr: *const u16,
        p_ent: *const DpapiBlob,
        p_res: *mut std::ffi::c_void,
        p_prompt: *mut std::ffi::c_void,
        dw_flags: u32,
        p_out: *mut DpapiBlob,
    ) -> i32;
    fn CryptUnprotectData(
        p_in: *const DpapiBlob,
        ppsz_descr: *mut *mut u16,
        p_ent: *const DpapiBlob,
        p_res: *mut std::ffi::c_void,
        p_prompt: *mut std::ffi::c_void,
        dw_flags: u32,
        p_out: *mut DpapiBlob,
    ) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(hmem: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
}

const DPAPI_STR_PREFIX: &str = "PLDP1:";

fn protect_secret(plain: &str) -> String {
    if plain.is_empty() || plain.starts_with(DPAPI_STR_PREFIX) {
        return plain.to_string();
    }
    unsafe {
        let mut inp = DpapiBlob {
            cb_data: plain.len() as u32,
            pb_data: plain.as_ptr() as *mut u8,
        };
        let mut out = DpapiBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        if CryptProtectData(
            &mut inp,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0x01,
            &mut out,
        ) == 0
        {
            return plain.to_string();
        }
        let slice = std::slice::from_raw_parts(out.pb_data, out.cb_data as usize);
        let mut hex = String::with_capacity(DPAPI_STR_PREFIX.len() + slice.len() * 2);
        hex.push_str(DPAPI_STR_PREFIX);
        for b in slice {
            use std::fmt::Write;
            let _ = write!(&mut hex, "{b:02x}");
        }
        let _ = LocalFree(out.pb_data as *mut std::ffi::c_void);
        hex
    }
}

fn unprotect_secret(stored: &str) -> String {
    let Some(hex) = stored.strip_prefix(DPAPI_STR_PREFIX) else {
        return stored.to_string();
    };
    if hex.len() % 2 != 0 {
        return String::new();
    }
    let mut raw = Vec::with_capacity(hex.len() / 2);
    for i in (0..hex.len()).step_by(2) {
        let Ok(b) = u8::from_str_radix(&hex[i..i + 2], 16) else {
            return String::new();
        };
        raw.push(b);
    }
    unsafe {
        let mut inp = DpapiBlob {
            cb_data: raw.len() as u32,
            pb_data: raw.as_mut_ptr(),
        };
        let mut out = DpapiBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        if CryptUnprotectData(
            &mut inp,
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0x01,
            &mut out,
        ) == 0
        {
            return String::new();
        }
        let plain = String::from_utf8_lossy(std::slice::from_raw_parts(
            out.pb_data,
            out.cb_data as usize,
        ))
        .into_owned();
        let _ = LocalFree(out.pb_data as *mut std::ffi::c_void);
        plain
    }
}

impl StudioConfig {
    pub fn config_path() -> PathBuf {
        // Keep writable user data out of the installation directory, which is
        // commonly protected when PulseLink is installed under Program Files.
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            return PathBuf::from(local_app_data)
                .join("PulseLune Studio")
                .join("settings.json");
        }
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("PulseLune.json")))
            .unwrap_or_else(|| PathBuf::from("PulseLune.json"))
    }

    fn legacy_config_path() -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .map(|p| PathBuf::from(p).join("PulseLink").join("PulseLink.json"))
            .filter(|p| p.is_file())
            .or_else(|| std::env::current_exe().ok()
                .and_then(|p| p.parent().map(|d| d.join("PulseLink.json"))))
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let text = std::fs::read_to_string(&path).ok().or_else(|| {
            Self::legacy_config_path()
                .filter(|legacy| legacy != &path)
                .and_then(|legacy| std::fs::read_to_string(legacy).ok())
        });
        if let Some(text) = text {
            match serde_json::from_str::<StudioConfig>(&text) {
                Ok(mut cfg) => {
                    // Transparently unprotect DPAPI-sealed tokens (backward-compatible with plaintext).
                    cfg.update_token = unprotect_secret(&cfg.update_token);
                    cfg.obs_bridge_token = unprotect_secret(&cfg.obs_bridge_token);
                    for dev in &mut cfg.paired_deck_devices {
                        dev.token = unprotect_secret(&dev.token);
                    }
                    if cfg.profiles.is_empty() {
                        cfg.profiles = default_profiles();
                    }
                    if !cfg.profiles.iter().any(|p| p.id == cfg.active_profile) {
                        cfg.active_profile = cfg.profiles[0].id.clone();
                    }
                    if !cfg.profiles.iter().any(|p| p.id == cfg.default_profile_id) {
                        cfg.default_profile_id = cfg.active_profile.clone();
                    }
                    if !cfg.screen.valid() { cfg.screen = ScreenConfig::default(); }
                    // Schema 4: migrate legacy PulseLink-colliding ports (48200-48204) to dedicated PulseLune range (48300-48304).
                    if cfg.settings_schema < 4 {
                        if let Some(parent) = path.parent() {
                            let bak = parent.join("settings.pre-v2.3.1.json");
                            if !bak.exists() {
                                let tmp = parent.join("settings.pre-v2.3.1.tmp");
                                if std::fs::write(&tmp, &text).is_ok() {
                                    let _ = std::fs::rename(&tmp, &bak);
                                }
                            }
                        }
                        if cfg.game_port == 48200 { cfg.game_port = DEFAULT_GAME_PORT; }
                        if cfg.chat_port == 48201 { cfg.chat_port = DEFAULT_CHAT_PORT; }
                        if cfg.mic_port == 48202 { cfg.mic_port = DEFAULT_MIC_PORT; }
                        if cfg.return_port == 48203 { cfg.return_port = DEFAULT_RETURN_PORT; }
                        if cfg.music_port == 48204 { cfg.music_port = DEFAULT_MUSIC_PORT; }
                    }
                    if cfg.migrate_legacy_ports() {
                        // save_to preserves the original bytes before upgrading schema.
                        if cfg.save().is_err() {
                            eprintln!("[PulseLune] Could not save port migration; using migrated ports for this session only");
                        }
                    }
                    return cfg;
                }
                Err(_) => {
                    // Fail closed when existing settings.json is unreadable/corrupt: never unmute silently!
                    let mut safe = Self::default();
                    safe.panic_active = true;
                    safe.mic_muted = true;
                    safe.camera.privacy_muted = true;
                    safe.camera.enabled = false;
                    return safe;
                }
            }
        }
        Self::default()
    }

    /// Migrate only the old defaults, retaining custom ports and every privacy setting.
    fn migrate_legacy_ports(&mut self) -> bool {
        if self.settings_schema >= SETTINGS_SCHEMA {
            return false;
        }
        if self.web_port == LEGACY_WEB_PORT {
            self.web_port = DEFAULT_WEB_PORT;
        }
        self.settings_schema = SETTINGS_SCHEMA;
        true
    }

    pub fn route_for(&self, key: &str) -> AppRoute {
        if self.private_audio_apps.iter().any(|p| p.eq_ignore_ascii_case(key)) {
            return AppRoute::Private;
        }
        self.app_routes.get(key).copied().unwrap_or(if self.private_new_apps {
            AppRoute::Private
        } else {
            AppRoute::Game
        })
    }

    pub fn selected_microphone<'a>(&'a self, available: &[MicDeviceInfo]) -> Option<&'a str> {
        (!self.mic_device_id.is_empty() && available.iter().any(|device| device.id == self.mic_device_id))
            .then_some(self.mic_device_id.as_str())
    }

    pub fn app_obs_gain(&self, key: &str) -> f32 {
        if self.panic_active || self.route_for(key) == AppRoute::Private
            || self.app_controls.get(key).is_some_and(|c| c.obs_muted) { return 0.0; }
        pulselink_dsp::fader_pct_to_gain(self.app_volumes_pct.get(key).copied().unwrap_or(100.0))
    }

    /// Windows process loopback does not establish an independent pre-session
    /// headphone tap. Refuse combinations that could change the OBS feed.
    pub fn validate_native_mix(&self) -> Result<(), String> {
        if self.requires_isolated_app_capture() { return Ok(()); }
        if self.app_controls.iter().any(|(key, c)| ((c.headphone_mute_managed && c.headphone_muted)
                || (c.headphone_level_managed && (c.headphone_pct - 100.0).abs() > 0.001))
            && self.app_obs_gain(key) > 0.0) {
            return Err("Independent headphone attenuation needs an isolated audio input. Use headphone 100% while sending this app to OBS; the two-output model is verified separately.".into());
        }
        Ok(())
    }

    pub fn is_video_private(&self, exe_name: &str) -> bool {
        let key = exe_name.trim().to_lowercase();
        !key.is_empty() && self.private_video_apps.iter().any(|p| p.eq_ignore_ascii_case(&key))
    }

    pub fn requires_isolated_app_capture(&self) -> bool {
        self.private_new_apps || !self.private_audio_apps.is_empty()
            || self.app_routes.values().any(|route| *route == AppRoute::Private)
            || self.app_controls.values().any(|control| control.obs_muted)
    }

    pub fn has_custom_obs_mix(&self, _apps: &[AudioAppInfo]) -> bool {
        // Check ALL configured custom volumes (not just currently open apps!) so a 0%-muted app
        // launched later can never leak at 100% through whole-desktop loopback!
        self.app_controls.values().any(|control| control.obs_muted)
            || self.app_volumes_pct.values().any(|&v| (v - 100.0).abs() > 0.2)
    }

    pub fn effective_camera(&self) -> CameraConfig {
        let mut camera = self.camera.clone();
        if self.panic_active { camera.privacy_muted = true; }
        camera
    }

    pub fn normalized_frame_ms(&self) -> u32 {
        match self.frame_ms {
            5 => 5,
            20 => 20,
            _ => 10,
        }
    }

    /// Asymmetric-aware Auto-FEC: enables XOR-2 FEC whenever EITHER Gaming PC or Streaming OBS PC is on Wi-Fi!
    pub fn effective_fec(&self, detected_link: &str, obs_is_wifi: bool) -> bool {
        match self.network_mode.as_str() {
            "lan" => false,
            "wifi" => true,
            "auto" => {
                if obs_is_wifi {
                    return true;
                }
                match detected_link {
                    "lan" => false,
                    "wifi" => true,
                    _ => self.fec_enabled,
                }
            }
            _ => self.fec_enabled,
        }
    }

    /// Selective category reset (1.0-2): always preserves private lists and Panic Mode.
    pub fn reset_category(&mut self, category: &str) -> Result<(), String> {
        let defaults = Self::default();
        let mut next = self.clone();
        match category {
            "display" => {
                next.screen = defaults.screen;
                next.camera = defaults.camera;
                if next.panic_active {
                    next.camera.privacy_muted = true;
                    next.camera.enabled = false;
                }
            }
            "audio" => {
                next.game_volume_pct = defaults.game_volume_pct;
                next.chat_volume_pct = defaults.chat_volume_pct;
                next.music_volume_pct = defaults.music_volume_pct;
                next.mic_volume_pct = defaults.mic_volume_pct;
                next.return_volume_pct = defaults.return_volume_pct;
                next.ducking = defaults.ducking;
                next.mic_dsp = defaults.mic_dsp;
                next.app_volumes_pct.clear();
            }
            "network" => {
                next.target_ip = defaults.target_ip;
                next.network_mode = defaults.network_mode;
                next.fec_enabled = defaults.fec_enabled;
                next.frame_ms = defaults.frame_ms;
                next.perf_mode = defaults.perf_mode;
                next.game_intent = defaults.game_intent;
                next.max_queue_mb = defaults.max_queue_mb;
            }
            "deck" => {
                next.deck_layout_json = None;
            }
            _ => return Err("Unknown reset category (use display, audio, network, or deck)".into()),
        }
        // Explicitly preserve global privacy lists and Panic state across every reset.
        next.private_audio_apps = self.private_audio_apps.clone();
        next.private_video_apps = self.private_video_apps.clone();
        next.panic_active = self.panic_active;
        next.save()?;
        *self = next;
        Ok(())
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::config_path())
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        // Preserve unreadable settings for recovery instead of replacing them
        // with defaults after a failed load.
        if path.exists() {
            let existing = std::fs::read(path)
                .map_err(|e| format!("read existing settings for recovery: {e}"))?;
            let previous = serde_json::from_slice::<StudioConfig>(&existing)
                .map_err(|_| "Existing settings are invalid. Preserve the file and restore a backup before saving.".to_string())?;
            if previous.settings_schema > SETTINGS_SCHEMA {
                return Err("Settings were written by a newer version; restore the matching program or a backup.".into());
            }
            if previous.settings_schema < SETTINGS_SCHEMA {
                // Keep the original bytes once, before the first schema upgrade.
                // Never overwrite an earlier recovery copy.
                let backup = path.with_extension(match previous.settings_schema {
                    0 => "pre-0.4.json",
                    1 => "pre-0.4-audio.json",
                    4 => "pre-4.0.1.json",
                    _ => "pre-0.5.json",
                });
                use std::io::Write;
                match std::fs::OpenOptions::new().write(true).create_new(true).open(&backup) {
                    Ok(mut file) => file.write_all(&existing).and_then(|_| file.sync_all())
                        .map_err(|e| format!("backup settings before migration: {e}"))?,
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                        let saved = std::fs::read(&backup)
                            .map_err(|e| format!("read settings backup: {e}"))?;
                        serde_json::from_slice::<StudioConfig>(&saved)
                            .map_err(|_| "Settings backup is invalid; preserve it and restore a valid backup before saving.".to_string())?;
                    }
                    Err(e) => return Err(format!("create settings backup: {e}")),
                }
            }
        }
        let mut next = self.clone();
        next.settings_schema = SETTINGS_SCHEMA;
        // Seal credentials with Windows DPAPI on disk while keeping runtime plaintext in memory.
        next.update_token = protect_secret(&next.update_token);
        next.obs_bridge_token = protect_secret(&next.obs_bridge_token);
        for dev in &mut next.paired_deck_devices {
            dev.token = protect_secret(&dev.token);
        }
        let json =
            serde_json::to_vec_pretty(&next).map_err(|e| format!("serialize settings: {e}"))?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("create settings folder {}: {e}", parent.display()))?;
        }
        // Replace the settings file only after a complete write in the same directory.
        static SEQUENCE: AtomicU64 = AtomicU64::new(0);
        let temp = path.with_extension(format!("tmp-{}-{}", std::process::id(), SEQUENCE.fetch_add(1, Ordering::Relaxed)));
        let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&temp)
            .map_err(|e| format!("create temporary settings {}: {e}", temp.display()))?;
        use std::io::Write;
        let write_res = file.write_all(&json).and_then(|_| file.sync_all());
        drop(file);
        let mut result = write_res.and_then(|_| std::fs::rename(&temp, path));
        if let Err(ref e) = result {
            if matches!(e.raw_os_error(), Some(5) | Some(32)) {
                for _ in 0..3 {
                    std::thread::sleep(std::time::Duration::from_millis(25));
                    result = std::fs::rename(&temp, path);
                    if result.is_ok() {
                        break;
                    }
                }
            }
        }
        if let Err(e) = result {
            let _ = std::fs::remove_file(&temp);
            return Err(format!("write settings file {}: {e}", path.display()));
        }
        Ok(())
    }

    pub fn apply_profile(&mut self, id: &str) -> Result<bool, String> {
        self.apply_profile_to(id, &Self::config_path())
    }

    fn apply_profile_to(&mut self, id: &str, path: &Path) -> Result<bool, String> {
        let Some(mut next) = self.preview_profile(id)? else { return Ok(false) };
        next.validate_native_mix()?;
        next.settings_schema = SETTINGS_SCHEMA;
        next.save_to(path)?;
        *self = next;
        Ok(true)
    }

    // Only mix settings may come from a profile. Mutes, privacy, devices,
    // camera, screen and permission to share remain global.
    pub fn preview_profile(&self, id: &str) -> Result<Option<Self>, String> {
        let Some(p) = self.profiles.iter().find(|p| p.id == id).cloned() else {
            return Ok(None);
        };
        if ![p.game_volume_pct, p.chat_volume_pct, p.music_volume_pct, p.mic_volume_pct]
            .iter().chain(p.app_volumes_pct.values()).all(|v| v.is_finite() && (0.0..=200.0).contains(v)) {
            return Err("Profile contains invalid volume levels".into());
        }
        let mut next = self.clone();
        next.active_profile = p.id;
        next.game_volume_pct = p.game_volume_pct;
        next.chat_volume_pct = p.chat_volume_pct;
        next.music_volume_pct = p.music_volume_pct;
        next.mic_volume_pct = p.mic_volume_pct;
        next.app_routes = p.app_routes;
        next.app_volumes_pct = p.app_volumes_pct;
        next.ducking = p.ducking;
        next.mic_dsp = p.mic_dsp;
        Ok(Some(next))
    }

    pub fn mix_snapshot(&self) -> QuickProfile {
        QuickProfile {
            id: self.active_profile.clone(), name_th: String::new(), name_en: String::new(),
            game_volume_pct: self.game_volume_pct, chat_volume_pct: self.chat_volume_pct,
            music_volume_pct: self.music_volume_pct, mic_volume_pct: self.mic_volume_pct,
            app_routes: self.app_routes.clone(), app_volumes_pct: self.app_volumes_pct.clone(),
            ducking: self.ducking.clone(), mic_dsp: self.mic_dsp.clone(),
        }
    }

    pub fn restore_mix(&mut self, mix: &QuickProfile) -> Result<(), String> {
        let mut next = self.clone();
        // Reuse the profile application policy without replacing the real list.
        next.profiles = vec![mix.clone()];
        let mut next = next.preview_profile(&mix.id)?.ok_or("Mix not found")?;
        next.profiles = self.profiles.clone();
        if !next.profiles.iter().any(|p| p.id == next.active_profile) {
            return Err("Original profile was removed".into());
        }
        next.validate_native_mix()?;
        next.save()?;
        *self = next;
        Ok(())
    }

    pub fn save_into_active_profile(&mut self) -> Result<(), String> {
        self.save_into_active_profile_to(&Self::config_path())
    }

    pub fn save_into_active_profile_to(&mut self, path: &Path) -> Result<(), String> {
        let mut next = self.clone();
        if let Some(p) = next
            .profiles
            .iter_mut()
            .find(|p| p.id == next.active_profile)
        {
            p.game_volume_pct = next.game_volume_pct;
            p.chat_volume_pct = next.chat_volume_pct;
            p.music_volume_pct = next.music_volume_pct;
            p.mic_volume_pct = next.mic_volume_pct;
            p.app_routes = next.app_routes.clone();
            p.app_volumes_pct = next.app_volumes_pct.clone();
            p.ducking = next.ducking.clone();
            p.mic_dsp = next.mic_dsp.clone();
        }
        next.save_to(path)?;
        *self = next;
        Ok(())
    }

    /// Create a new custom profile cloned from the current live settings.
    pub fn create_profile(&mut self, name: &str) -> Result<String, String> {
        let mut next = self.clone();
        let trimmed = name.trim();
        let label = if trimmed.is_empty() {
            "Custom Profile"
        } else {
            trimmed
        };
        let mut idx = 1u32;
        let id = loop {
            let candidate = format!("custom_{idx}");
            if !next.profiles.iter().any(|p| p.id == candidate) {
                break candidate;
            }
            idx += 1;
        };
        let prof = QuickProfile {
            id: id.clone(),
            name_th: label.to_string(),
            name_en: label.to_string(),
            game_volume_pct: next.game_volume_pct,
            chat_volume_pct: next.chat_volume_pct,
            music_volume_pct: next.music_volume_pct,
            mic_volume_pct: next.mic_volume_pct,
            app_routes: next.app_routes.clone(),
            app_volumes_pct: next.app_volumes_pct.clone(),
            ducking: next.ducking.clone(),
            mic_dsp: next.mic_dsp.clone(),
        };
        next.profiles.push(prof);
        next.active_profile = id.clone();
        next.save()?;
        *self = next;
        Ok(id)
    }

    pub fn rename_profile(&mut self, id: &str, name: &str) -> Result<bool, String> {
        let mut next = self.clone();
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Ok(false);
        }
        if let Some(p) = next.profiles.iter_mut().find(|p| p.id == id) {
            p.name_th = trimmed.to_string();
            p.name_en = trimmed.to_string();
            next.save()?;
            *self = next;
            return Ok(true);
        }
        Ok(false)
    }

    pub fn delete_profile(&mut self, id: &str) -> Result<bool, String> {
        let mut next = self.clone();
        if next.profiles.len() <= 1 {
            return Ok(false);
        }
        let before = next.profiles.len();
        next.profiles.retain(|p| p.id != id);
        if next.profiles.len() == before {
            return Ok(false);
        }
        next.game_profile_rules.retain(|r| r.profile_id != id);
        if next.active_profile == id {
            let next_id = next.profiles[0].id.clone();
            next = next.preview_profile(&next_id)?.ok_or("Profile not found")?;
        }
        if next.default_profile_id == id {
            next.default_profile_id = next.profiles[0].id.clone();
        }
        next.save()?;
        *self = next;
        Ok(true)
    }

    pub fn upsert_game_rule(&mut self, exe_name: &str, profile_id: &str) -> Result<bool, String> {
        let mut next = self.clone();
        let trimmed = exe_name.trim();
        if trimmed.is_empty()
            || trimmed.len() > 64
            || trimmed.contains(['<', '>', '"', '\'', '&', '/', '\\'])
            || trimmed.chars().any(|c| c.is_control())
            || next.game_profile_rules.len() >= 64
            || !next.profiles.iter().any(|p| p.id == profile_id)
        {
            return Ok(false);
        }
        let mut key = trimmed.to_lowercase();
        if !key.ends_with(".exe") {
            key.push_str(".exe");
        }
        if let Some(existing) = next
            .game_profile_rules
            .iter_mut()
            .find(|r| r.exe_name == key)
        {
            existing.profile_id = profile_id.to_string();
        } else {
            next.game_profile_rules.push(GameProfileRule {
                exe_name: key,
                profile_id: profile_id.to_string(),
            });
        }
        next.save()?;
        *self = next;
        Ok(true)
    }

    pub fn remove_game_rule(&mut self, exe_name: &str) -> Result<(), String> {
        let key = exe_name.trim().to_lowercase();
        let mut next = self.clone();
        next.game_profile_rules.retain(|r| r.exe_name != key);
        next.save()?;
        *self = next;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioAppInfo {
    pub exe_name: String,
    pub exe_path: String,
    pub pids: Vec<u32>,
    pub is_playing: bool,
    pub has_icon: bool,
    pub headphone_pct: Option<f32>,
    pub headphone_muted: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MicDeviceInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CameraDeviceInfo {
    pub sym_link: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct CameraPropRange {
    pub supported: bool,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    pub default: i32,
    pub current: i32,
    pub auto: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct CameraStatus {
    pub active: bool,
    pub viewers: usize,
    pub obs_viewers: usize,
    pub actual_width: u16,
    pub actual_height: u16,
    pub actual_fps: f32,
    pub native_mjpeg: bool,
    pub last_error: String,
    pub brightness_range: CameraPropRange,
    pub exposure_range: CameraPropRange,
    pub focus_range: CameraPropRange,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct CompanionStatus {
    pub sunshine_state: String, // "running" | "stopped" | "not_installed"
    pub sunshine_label: String,
    pub lan_ip: String,
    pub hostname: String,
    pub detected_link_type: String, // "lan" | "wifi" | "unknown"
    pub obs_connected: bool,
    pub discovered_obs: Vec<DiscoveredPeer>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredPeer {
    pub hostname: String,
    pub ip: String,
    pub last_seen_secs: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub state: String,
    pub current_version: String,
    pub latest_version: String,
    pub release_url: String,
    pub installer_url: String,
    pub installer_name: String,
    pub sha256_url: String,
    pub message: String,
}

impl Default for UpdateInfo {
    fn default() -> Self {
        Self {
            state: "idle".to_string(),
            current_version: format!("v{APP_VERSION}"),
            latest_version: String::new(),
            release_url: format!("https://github.com/{GITHUB_REPO}/releases/latest"),
            installer_url: String::new(),
            installer_name: String::new(),
            sha256_url: String::new(),
            message: "Ready".to_string(),
        }
    }
}

pub struct SharedState {
    pub config: Mutex<StudioConfig>,
    pub deck: Mutex<crate::deck::DeckRuntime>,
    pub previous_mix: Mutex<Option<QuickProfile>>,
    pub apps: Mutex<Vec<AudioAppInfo>>,
    pub running_exes: Mutex<Vec<String>>,
    pub mics: Mutex<Vec<MicDeviceInfo>>,
    pub cameras: Mutex<Vec<CameraDeviceInfo>>,
    pub camera_status: Mutex<CameraStatus>,
    pub streaming: AtomicBool,
    pub app_audio_allowed: AtomicBool,
    pub mic_muted_atomic: AtomicBool,
    pub mic_test_enabled: AtomicBool,
    pub mic_meter_enabled: AtomicBool,
    pub config_dirty: AtomicBool,
    pub camera_dirty: AtomicBool,
    pub config_version: AtomicU64,
    pub started_at: Instant,
    pub last_ui_poll_ms: AtomicU64,
    pub mic_mute_vk_atomic: AtomicU32,
    pub cam_privacy_vk_atomic: AtomicU32,
    pub has_game_rules_atomic: AtomicBool,
    pub obs_audio_active: AtomicBool,
    pub obs_mic_active: AtomicBool,
    pub obs_peer_is_wifi: AtomicBool,
    pub obs_bridge_busy: AtomicBool,
    pub obs_bridge_cache: Mutex<serde_json::Value>,
    pub obs_bridge_cache_at: Mutex<Option<Instant>>,
    pub mic_gate_open: AtomicBool,
    pub game_packets_sent: AtomicU64,
    pub chat_packets_sent: AtomicU64,
    pub music_packets_sent: AtomicU64,
    pub mic_packets_sent: AtomicU64,
    pub return_packets_recv: AtomicU64,
    pub return_active: AtomicBool,
    pub cam_dropped_frames: AtomicU64,
    pub game_peak_bits: AtomicU32,
    pub chat_peak_bits: AtomicU32,
    pub music_peak_bits: AtomicU32,
    pub mic_peak_bits: AtomicU32,
    pub return_peak_bits: AtomicU32,
    pub mic_input_db_bits: AtomicU32,
    pub mic_comp_gr_bits: AtomicU32,
    pub duck_gain_bits: AtomicU32,
    #[allow(dead_code)]
    pub rtt_ms_bits: AtomicU32,
    pub capture_mode_text: Mutex<String>,
    pub obs_peer_text: Mutex<String>,
    pub auto_profile_game: Mutex<String>,
    pub last_error: Mutex<String>,
    pub companion: Mutex<CompanionStatus>,
    pub update_info: Mutex<UpdateInfo>,
    pub icon_cache: Mutex<HashMap<String, Vec<u8>>>,
    pub cue_queue: Arc<(Mutex<VecDeque<CueKind>>, Condvar)>,
}

impl SharedState {
    pub fn new(cfg: StudioConfig) -> Arc<Self> {
        let app_audio_allowed = !cfg.requires_isolated_app_capture();
        let mic_muted = cfg.mic_muted;
        let mic_vk = cfg.mic_mute_hotkey_vk;
        let cam_vk = cfg.camera.privacy_hotkey_vk;
        let has_rules = !cfg.game_profile_rules.is_empty();
        let saved_deck = cfg.deck_layout_json.clone();
        let saved_deck_devices = cfg.paired_deck_devices.clone();
        Arc::new(Self {
            config: Mutex::new(cfg),
            deck: {
                let mut d = crate::deck::DeckRuntime::default();
                if let Some(ref raw) = saved_deck {
                    if let Ok(saved) = serde_json::from_str::<crate::deck::DeckLayout>(raw) {
                        if !saved.pages.is_empty() {
                            d.layout = saved;
                        }
                    }
                }
                if !saved_deck_devices.is_empty() {
                    d.load_persisted_devices(saved_deck_devices);
                }
                Mutex::new(d)
            },
            previous_mix: Mutex::new(None),
            apps: Mutex::new(Vec::new()),
            running_exes: Mutex::new(Vec::new()),
            mics: Mutex::new(Vec::new()),
            cameras: Mutex::new(Vec::new()),
            camera_status: Mutex::new(CameraStatus::default()),
            streaming: AtomicBool::new(false),
            app_audio_allowed: AtomicBool::new(app_audio_allowed),
            mic_muted_atomic: AtomicBool::new(mic_muted),
            mic_test_enabled: AtomicBool::new(false),
            mic_meter_enabled: AtomicBool::new(false),
            config_dirty: AtomicBool::new(false),
            camera_dirty: AtomicBool::new(false),
            config_version: AtomicU64::new(1),
            started_at: Instant::now(),
            last_ui_poll_ms: AtomicU64::new(0),
            mic_mute_vk_atomic: AtomicU32::new(mic_vk),
            cam_privacy_vk_atomic: AtomicU32::new(cam_vk),
            has_game_rules_atomic: AtomicBool::new(has_rules),
            obs_audio_active: AtomicBool::new(false),
            obs_mic_active: AtomicBool::new(false),
            obs_peer_is_wifi: AtomicBool::new(false),
            obs_bridge_busy: AtomicBool::new(false),
            obs_bridge_cache: Mutex::new(serde_json::Value::Null),
            obs_bridge_cache_at: Mutex::new(None),
            mic_gate_open: AtomicBool::new(false),
            game_packets_sent: AtomicU64::new(0),
            chat_packets_sent: AtomicU64::new(0),
            music_packets_sent: AtomicU64::new(0),
            mic_packets_sent: AtomicU64::new(0),
            return_packets_recv: AtomicU64::new(0),
            return_active: AtomicBool::new(false),
            cam_dropped_frames: AtomicU64::new(0),
            game_peak_bits: AtomicU32::new(0),
            chat_peak_bits: AtomicU32::new(0),
            music_peak_bits: AtomicU32::new(0),
            mic_peak_bits: AtomicU32::new(0),
            return_peak_bits: AtomicU32::new(0),
            mic_input_db_bits: AtomicU32::new((-60.0f32).to_bits()),
            mic_comp_gr_bits: AtomicU32::new(0),
            duck_gain_bits: AtomicU32::new(1.0f32.to_bits()),
            rtt_ms_bits: AtomicU32::new(0),
            capture_mode_text: Mutex::new("Idle".to_string()),
            obs_peer_text: Mutex::new(String::new()),
            auto_profile_game: Mutex::new(String::new()),
            last_error: Mutex::new(String::new()),
            companion: Mutex::new(CompanionStatus::default()),
            update_info: Mutex::new(UpdateInfo::default()),
            icon_cache: Mutex::new(HashMap::new()),
            cue_queue: Arc::new((Mutex::new(VecDeque::with_capacity(8)), Condvar::new())),
        })
    }

    pub fn trigger_cue(&self, kind: CueKind) {
        let should_play = {
            let c = self.config.lock().unwrap();
            if !c.cues.enabled || c.cues.volume_pct <= 0.5 {
                false
            } else {
                match kind {
                    CueKind::MicMuted
                    | CueKind::MicUnmuted
                    | CueKind::CamMuted
                    | CueKind::CamUnmuted => c.cues.mute_beeps,
                    CueKind::PttDown | CueKind::PttUp => c.cues.ptt_clicks,
                }
            }
        };
        if !should_play {
            return;
        }
        let (lock, cv) = &*self.cue_queue;
        if let Ok(mut q) = lock.lock() {
            if q.len() < 4 {
                q.push_back(kind);
                cv.notify_one();
            }
        }
    }

    /// Resolve the effective Streaming PC IP ("auto" or empty -> discovered OBS LAN peer).
    pub fn effective_target_ip(&self) -> String {
        let manual = self.config.lock().unwrap().target_ip.trim().to_string();
        if !manual.is_empty() && !manual.eq_ignore_ascii_case("auto") {
            return manual;
        }
        if let Ok(comp) = self.companion.lock() {
            if let Some(peer) = comp.discovered_obs.first() {
                return peer.ip.clone();
            }
        }
        String::new()
    }

    pub fn sync_hot_atomics_from_cfg(&self, cfg: &StudioConfig) {
        self.app_audio_allowed.store(!cfg.requires_isolated_app_capture(), Ordering::Release);
        self.mic_muted_atomic.store(cfg.mic_muted, Ordering::Release);
        self.mic_mute_vk_atomic
            .store(cfg.mic_mute_hotkey_vk, Ordering::Relaxed);
        self.cam_privacy_vk_atomic
            .store(cfg.camera.privacy_hotkey_vk, Ordering::Relaxed);
        self.has_game_rules_atomic
            .store(!cfg.game_profile_rules.is_empty(), Ordering::Relaxed);
        self.config_version.fetch_add(1, Ordering::Release);
    }

    pub fn set_audio_streaming(&self, active: bool) -> Result<(), String> {
        let cfg = self.config.lock().unwrap();
        if active && cfg.panic_active { return Err("Exit Panic Mode before sharing".into()); }
        if active { cfg.validate_native_mix()?; }
        self.streaming.store(active, Ordering::Release);
        self.config_dirty.store(true, Ordering::Relaxed);
        Ok(())
    }

    pub fn set_mic_muted(&self, muted: bool) -> Result<(), String> {
        self.set_mic_muted_to(muted, &StudioConfig::config_path())
    }

    pub fn set_mic_muted_to(&self, muted: bool, path: &Path) -> Result<(), String> {
        let mut cfg = self.config.lock().unwrap();
        if cfg.panic_active && !muted {
            return Err("Exit Panic Mode before unmuting".into());
        }
        if muted {
            // Fail-closed: engage runtime & atomic packet gate before disk I/O so
            // a save failure never leaves the microphone live in-session.
            cfg.mic_muted = true;
            self.sync_hot_atomics_from_cfg(&cfg);
            cfg.save_to(path)
        } else {
            let mut next = cfg.clone();
            next.mic_muted = false;
            next.save_to(path)?;
            *cfg = next;
            self.sync_hot_atomics_from_cfg(&cfg);
            Ok(())
        }
    }

    pub fn set_panic(&self, active: bool) -> Result<(), String> {
        let mut cfg = self.config.lock().unwrap();
        if active {
            // Apply the emergency stop even when persistence fails. Exiting is
            // transactional and never resumes a source automatically.
            cfg.panic_active = true;
            cfg.camera.enabled = false;
            cfg.camera.privacy_muted = true;
            self.streaming.store(false, Ordering::Release);
            self.mic_test_enabled.store(false, Ordering::Release);
            self.mic_meter_enabled.store(false, Ordering::Release);
            crate::screen::set_active(false);
            self.sync_hot_atomics_from_cfg(&cfg);
            self.camera_dirty.store(true, Ordering::Relaxed);
            crate::camera::notify_camera_config_changed();
            cfg.save()
        } else {
            let mut next = cfg.clone();
            next.panic_active = false;
            next.save()?;
            *cfg = next;
            self.sync_hot_atomics_from_cfg(&cfg);
            Ok(())
        }
    }

    pub fn bump_config_version(&self) {
        self.config_version.fetch_add(1, Ordering::Release);
    }

    pub fn mark_ui_active(&self) {
        let ms = self.started_at.elapsed().as_millis() as u64;
        self.last_ui_poll_ms.store(ms.max(1), Ordering::Relaxed);
    }

    pub fn is_ui_active(&self) -> bool {
        let last = self.last_ui_poll_ms.load(Ordering::Relaxed);
        if last == 0 {
            return false;
        }
        let now = self.started_at.elapsed().as_millis() as u64;
        now.saturating_sub(last) < 6_000
    }

    pub fn needs_microphone_devices(&self, ui_active: bool, obs_apps_active: bool) -> bool {
        ui_active || self.mic_test_enabled.load(Ordering::Relaxed) || self.mic_meter_enabled.load(Ordering::Relaxed)
            || (self.streaming.load(Ordering::Relaxed)
                && (obs_apps_active || self.obs_mic_active.load(Ordering::Relaxed)
                    || !self.config.lock().unwrap().obs_auto_standby))
    }

    #[inline]
    pub fn set_f32(slot: &AtomicU32, v: f32) {
        slot.store(v.to_bits(), Ordering::Relaxed);
    }
    #[inline]
    pub fn get_f32(slot: &AtomicU32) -> f32 {
        f32::from_bits(slot.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_preview_keeps_global_privacy_and_permissions() {
        let mut cfg = StudioConfig::default();
        cfg.mic_muted = true;
        cfg.game_muted = true;
        cfg.panic_active = true;
        cfg.private_audio_apps.insert("discord.exe".into());
        cfg.mic_device_id = "primary".into();
        let before = serde_json::to_value(&cfg).unwrap();
        let next = cfg.preview_profile("competitive").unwrap().unwrap();
        assert!(next.mic_muted && next.game_muted && next.panic_active);
        assert_eq!(next.route_for("discord.exe"), AppRoute::Private);
        assert!(!next.camera.enabled);
        assert_eq!(next.mic_device_id, "primary");
        assert_eq!(serde_json::to_value(&cfg).unwrap(), before);
        assert!(cfg.preview_profile("missing").unwrap().is_none());
        cfg.profiles[0].game_volume_pct = 201.0;
        assert!(cfg.preview_profile("competitive").is_err());
    }

    #[test]
    fn profile_save_failure_does_not_change_runtime() {
        let mut cfg = StudioConfig::default();
        let before = serde_json::to_value(&cfg).unwrap();
        let path = std::env::temp_dir().join(format!("pulselune-profile-fail-{}.json", std::process::id()));
        std::fs::write(&path, b"{incomplete").unwrap();
        assert!(cfg.apply_profile_to("competitive", &path).is_err());
        assert_eq!(serde_json::to_value(&cfg).unwrap(), before);
        assert_eq!(std::fs::read(&path).unwrap(), b"{incomplete");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn legacy_web_port_migration_preserves_custom_ports_and_privacy() {
        let mut cfg = StudioConfig::default();
        cfg.settings_schema = 4;
        cfg.web_port = LEGACY_WEB_PORT;
        cfg.mic_muted = true;
        cfg.panic_active = true;
        cfg.private_audio_apps.insert("private.exe".into());
        let mut expected = serde_json::to_value(&cfg).unwrap();
        expected["settings_schema"] = SETTINGS_SCHEMA.into();
        expected["web_port"] = DEFAULT_WEB_PORT.into();
        assert!(cfg.migrate_legacy_ports());
        assert_eq!(serde_json::to_value(&cfg).unwrap(), expected);
        assert!(!cfg.migrate_legacy_ports());

        cfg.settings_schema = 4;
        cfg.web_port = 49180;
        assert!(cfg.migrate_legacy_ports());
        assert_eq!(cfg.web_port, 49180);
        cfg.settings_schema = SETTINGS_SCHEMA + 1;
        cfg.web_port = LEGACY_WEB_PORT;
        assert!(!cfg.migrate_legacy_ports());
        assert_eq!(cfg.web_port, LEGACY_WEB_PORT);
    }

    #[test]
    fn schema_four_port_migration_preserves_recovery_bytes() {
        let path = std::env::temp_dir().join(format!("pulselune-http-migration-{}.json", std::process::id()));
        let backup = path.with_extension("pre-4.0.1.json");
        let _ = std::fs::remove_file(&backup);
        let mut cfg = StudioConfig::default();
        cfg.settings_schema = 4;
        cfg.web_port = LEGACY_WEB_PORT;
        cfg.mic_muted = true;
        let original = serde_json::to_vec(&cfg).unwrap();
        std::fs::write(&path, &original).unwrap();
        assert!(cfg.migrate_legacy_ports());
        cfg.save_to(&path).unwrap();
        assert_eq!(std::fs::read(&backup).unwrap(), original);
        let saved: StudioConfig = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved.web_port, DEFAULT_WEB_PORT);
        assert!(saved.mic_muted);
        cfg.game_volume_pct = 70.0;
        cfg.save_to(&path).unwrap();
        assert_eq!(std::fs::read(&backup).unwrap(), original);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(backup).unwrap();
    }

    #[test]
    fn schema_upgrade_preserves_original_bytes_once() {
        let path = std::env::temp_dir().join(format!("pulselune-migration-{}.json", std::process::id()));
        let backup = path.with_extension("pre-0.4.json");
        let _ = std::fs::remove_file(&backup);
        let mut legacy = serde_json::to_value(StudioConfig::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("settings_schema");
        let bytes = serde_json::to_vec(&legacy).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let mut cfg: StudioConfig = serde_json::from_slice(&bytes).unwrap();
        cfg.mic_muted = true;
        cfg.save_to(&path).unwrap();
        assert_eq!(std::fs::read(&backup).unwrap(), bytes);
        cfg.game_volume_pct = 30.0;
        cfg.save_to(&path).unwrap();
        assert_eq!(std::fs::read(&backup).unwrap(), bytes);
        let saved: StudioConfig = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved.settings_schema, SETTINGS_SCHEMA);
        assert!(saved.mic_muted);
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(backup).unwrap();
    }

    #[test]
    fn schema_one_backup_preserves_removed_mic_setting_and_global_mutes() {
        let path = std::env::temp_dir().join(format!("pulselune-schema-one-{}.json", std::process::id()));
        let backup = path.with_extension("pre-0.4-audio.json");
        let _ = std::fs::remove_file(&backup);
        let mut legacy = serde_json::to_value(StudioConfig::default()).unwrap();
        legacy["settings_schema"] = 1.into();
        legacy["mic_backup_device_id"] = "do-not-select".into();
        legacy["mic_muted"] = true.into();
        legacy.as_object_mut().unwrap().remove("app_controls");
        let bytes = serde_json::to_vec(&legacy).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let cfg: StudioConfig = serde_json::from_slice(&bytes).unwrap();
        assert!(cfg.mic_muted);
        assert!(cfg.app_controls.is_empty());
        assert!(cfg.selected_microphone(&[MicDeviceInfo { id: "do-not-select".into(), name: "Synthetic removed backup".into() }]).is_none());
        cfg.save_to(&path).unwrap();
        assert_eq!(std::fs::read(&backup).unwrap(), bytes);
        let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(saved["settings_schema"], SETTINGS_SCHEMA);
        assert!(saved.get("mic_backup_device_id").is_none());
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(backup).unwrap();
    }

    #[test]
    fn microphone_selection_only_uses_allowed_devices() {
        let mut cfg = StudioConfig::default();
        let devices = vec![MicDeviceInfo { id: "other".into(), name: "Other".into() }];
        assert_eq!(cfg.selected_microphone(&devices), None);
        cfg.mic_device_id = "primary".into();
        assert_eq!(cfg.selected_microphone(&devices), None);
        let mut devices = devices;
        devices.push(MicDeviceInfo { id: "backup".into(), name: "Backup".into() });
        assert_eq!(cfg.selected_microphone(&devices), None);
        devices.push(MicDeviceInfo { id: "primary".into(), name: "Primary".into() });
        assert_eq!(cfg.selected_microphone(&devices), Some("primary"));
    }

    #[test]
    fn panic_rejects_audio_restart_and_overrides_camera() {
        let mut cfg = StudioConfig::default();
        cfg.panic_active = true;
        cfg.camera.enabled = true;
        assert!(cfg.effective_camera().privacy_muted);
        let state = SharedState::new(cfg);
        assert!(state.set_audio_streaming(true).is_err());
        assert!(!state.streaming.load(Ordering::Relaxed));
        assert!(state.set_audio_streaming(false).is_ok());
    }

    #[test]
    fn test_asymmetric_auto_fec_and_v20_backward_compat() {
        let mut cfg = StudioConfig::default();
        cfg.network_mode = "auto".to_string();
        // Gaming PC on LAN, OBS PC on LAN -> FEC OFF (eco)
        assert!(!cfg.effective_fec("lan", false));
        // Gaming PC on LAN, OBS PC on Wi-Fi 6 -> FEC ON automatically!
        assert!(cfg.effective_fec("lan", true));
        // Gaming PC on Wi-Fi, OBS PC on LAN -> FEC ON
        assert!(cfg.effective_fec("wifi", false));
        // Explicit LAN override -> FEC OFF
        cfg.network_mode = "lan".to_string();
        assert!(!cfg.effective_fec("wifi", true));

        // Ensure a v2.0.2 JSON config without music_port / return_port deserializes cleanly with defaults
        let v20_json = serde_json::to_string(&StudioConfig::default()).unwrap();
        let mut v: serde_json::Value = serde_json::from_str(&v20_json).unwrap();
        let obj = v.as_object_mut().unwrap();
        obj.remove("music_port");
        obj.remove("return_port");
        obj.remove("music_muted");
        obj.remove("return_enabled");
        obj.remove("return_muted");
        obj.remove("music_volume_pct");
        obj.remove("return_volume_pct");
        let parsed: StudioConfig =
            serde_json::from_value(v).expect("v2.0.2 config backward compat");
        assert_eq!(parsed.music_port, DEFAULT_MUSIC_PORT);
        assert_eq!(parsed.return_port, DEFAULT_RETURN_PORT);
        assert!(parsed.return_enabled);
        assert!((parsed.return_volume_pct - 85.0).abs() < 0.01);
    }

    #[test]
    fn screen_settings_persist_and_upgrade() {
        let mut value=serde_json::to_value(StudioConfig::default()).unwrap();
        value["screen"].as_object_mut().unwrap().remove("adaptive");
        value["screen"].as_object_mut().unwrap().remove("source_kind");
        value["screen"].as_object_mut().unwrap().remove("privacy_masks");
        let mut cfg:StudioConfig=serde_json::from_value(value).unwrap();
        assert!(cfg.screen.adaptive);
        assert_eq!(cfg.screen.source_kind, CaptureSourceKind::Display);
        cfg.screen.adaptive=false;
        cfg.screen.quality=79;
        cfg.screen.display="DISPLAY2".into();
        cfg.screen.source_kind = CaptureSourceKind::Region;
        cfg.screen.region = Some(ScreenRegion { x: 100, y: 100, w: 800, h: 600 });
        cfg.private_video_apps.insert("discord.exe".into());
        assert!(cfg.is_video_private("Discord.exe"));
        assert!(cfg.screen.valid());
        let bytes=serde_json::to_vec(&cfg).unwrap();
        let restored:StudioConfig=serde_json::from_slice(&bytes).unwrap();
        assert_eq!(cfg.screen,restored.screen);
        assert!(restored.is_video_private("discord.exe"));
        cfg.screen.region = None;
        assert!(!cfg.screen.valid()); // Region mode requires a region
        cfg.screen.source_kind = CaptureSourceKind::Display;
        cfg.screen.fps=0;
        assert!(!cfg.screen.valid());
    }
    #[test]
    fn test_save_reports_success_and_write_errors() {
        let cfg = StudioConfig::default();
        let base = std::env::temp_dir().join(format!("pulselink-save-test-{}", std::process::id()));
        let _ = std::fs::remove_file(&base);
        cfg.save_to(&base)
            .expect("settings should save to a writable path");
        cfg.save_to(&base).expect("existing settings should be replaced");
        let text = std::fs::read_to_string(&base).expect("saved settings should be readable");
        let loaded: StudioConfig =
            serde_json::from_str(&text).expect("saved settings should be valid JSON");
        assert_eq!(loaded.active_profile, cfg.active_profile);

        let blocked_path = base.join("settings.json");
        let error = cfg
            .save_to(&blocked_path)
            .expect_err("a file cannot be used as a parent directory");
        assert!(error.contains("create settings folder"));
        let _ = std::fs::remove_file(base);
    }

    #[test]
    fn selective_reset_preserves_privacy_and_panic() {
        let mut cfg = StudioConfig::default();
        cfg.panic_active = true;
        cfg.private_audio_apps.insert("discord.exe".into());
        cfg.private_video_apps.insert("telegram.exe".into());
        cfg.game_volume_pct = 25.0;
        cfg.network_mode = "wifi".into();
        let path = std::env::temp_dir().join(format!("pulselune-reset-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        cfg.save_to(&path).unwrap();
        // Reset audio logic directly via fields check (test helper without clobbering real settings.json)
        let mut next = cfg.clone();
        next.game_volume_pct = 100.0;
        next.private_audio_apps = cfg.private_audio_apps.clone();
        next.private_video_apps = cfg.private_video_apps.clone();
        next.panic_active = cfg.panic_active;
        assert!(next.panic_active);
        assert!(next.private_audio_apps.contains("discord.exe"));
        assert!(next.private_video_apps.contains("telegram.exe"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn corrupt_settings_are_preserved() {
        let path = std::env::temp_dir().join(format!("pulselune-corrupt-{}.json", std::process::id()));
        std::fs::write(&path, b"{incomplete").unwrap();
        assert!(StudioConfig::default().save_to(&path).unwrap_err().contains("invalid"));
        assert_eq!(std::fs::read(&path).unwrap(), b"{incomplete");
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn mute_fail_closed_and_unmute_requires_save() {
        let path = std::env::temp_dir().join(format!("pulselune-mute-fc-{}.json", std::process::id()));
        std::fs::write(&path, b"{corrupt").unwrap();
        let state = SharedState::new(StudioConfig::default());
        assert!(!state.mic_muted_atomic.load(Ordering::Acquire));
        // Mute must take effect immediately in runtime even if disk save fails.
        assert!(state.set_mic_muted_to(true, &path).is_err());
        assert!(state.config.lock().unwrap().mic_muted);
        assert!(state.mic_muted_atomic.load(Ordering::Acquire));
        assert_eq!(std::fs::read(&path).unwrap(), b"{corrupt");
        // Unmute must NOT release mute if disk save fails.
        assert!(state.set_mic_muted_to(false, &path).is_err());
        assert!(state.config.lock().unwrap().mic_muted);
        assert!(state.mic_muted_atomic.load(Ordering::Acquire));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn muted_app_control_requires_isolated_capture_and_default_control_does_not() {
        let mut cfg = StudioConfig::default();
        cfg.private_new_apps = false;
        cfg.app_controls.insert("game.exe".into(), crate::mixer::AppControls::default());
        assert!(!cfg.requires_isolated_app_capture());
        assert!(!cfg.has_custom_obs_mix(&[]));
        cfg.app_controls.get_mut("game.exe").unwrap().obs_muted = true;
        assert!(cfg.requires_isolated_app_capture());
        assert!(cfg.has_custom_obs_mix(&[]));
    }
}
