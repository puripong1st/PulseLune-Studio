//! Phase 0.7: Native PulseLune Deck engine (zero UR-DECK dependency).
//! Provides CSPRNG one-time pairing PIN/QR payloads, strict per-device permission scopes,
//! request-ID idempotency, command TTL expiry, secret-free layout export/import,
//! and dual-target (Sender + OBS) execution reporting.
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::Win32::Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG};

const MAX_REMEMBERED_DEVICES: usize = 16;
const MAX_REQUEST_IDS: usize = 256;
const PAIR_CODE_TTL_SECS: u64 = 120;
const PAIR_LOCKOUT_MS: u64 = 30_000;
const MAX_PIN_ATTEMPTS: u32 = 5;
const DEFAULT_CMD_TTL_MS: u64 = 10_000;

pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn csprng_bytes(out: &mut [u8]) -> Result<(), String> {
    unsafe {
        BCryptGenRandom(None, out, BCRYPT_USE_SYSTEM_PREFERRED_RNG)
            .ok()
            .map_err(|e| format!("BCryptGenRandom failed: {e}"))
    }
}

pub fn generate_pin() -> Result<String, String> {
    let mut b = [0u8; 4];
    // Rejection sampling eliminates modulo bias.
    loop {
        csprng_bytes(&mut b)?;
        let v = u32::from_le_bytes(b);
        if v < 4_294_000_000 {
            return Ok(format!("{:06}", v % 1_000_000));
        }
    }
}

pub fn generate_token() -> Result<String, String> {
    let mut b = [0u8; 32];
    csprng_bytes(&mut b)?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckPermissions {
    #[serde(default = "yes")]
    pub audio: bool,
    #[serde(default = "yes")]
    pub mixer: bool,
    #[serde(default)]
    pub scene: bool,
    #[serde(default)]
    pub camera: bool,
    #[serde(default)]
    pub obs_control: bool,
    #[serde(default)]
    pub layout: bool,
    /// Launching PC-allowlisted apps, folders, URLs, and system macros is OFF by default.
    #[serde(default)]
    pub apps: bool,
    /// Broadcast (start/stop live stream) is always OFF by default for new paired devices.
    #[serde(default)]
    pub broadcast: bool,
}

fn yes() -> bool { true }

impl Default for DeckPermissions {
    fn default() -> Self {
        Self {
            audio: true,
            mixer: true,
            scene: false,
            camera: false,
            obs_control: false,
            layout: false,
            apps: false,
            broadcast: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairedDevice {
    pub device_id: String,
    pub name: String,
    pub token: String,
    pub permissions: DeckPermissions,
    pub paired_at_ms: u64,
    pub last_seen_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicDeviceInfo {
    pub device_id: String,
    pub name: String,
    pub permissions: DeckPermissions,
    pub paired_at_ms: u64,
    pub last_seen_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairingChallenge {
    pub pin: String,
    pub nonce: String,
    pub expires_at_ms: u64,
    pub used: bool,
    #[serde(default)]
    pub failed_attempts: u32,
    pub granted_permissions: DeckPermissions,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeckTarget {
    Sender,
    Obs,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckButton {
    pub id: String,
    pub label_th: String,
    pub label_en: String,
    pub icon: String,
    pub color: String,
    pub target: DeckTarget,
    pub action: String,
    pub required_perm: String,
    #[serde(default)]
    pub confirm_required: bool,
    /// PC-owned allowlisted executable path, folder path, URL, or target page/folder ID.
    #[serde(default)]
    pub param: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckPage {
    pub id: String,
    pub title_th: String,
    pub title_en: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub columns: u8,
    #[serde(default)]
    pub rows: u8,
    pub buttons: Vec<DeckButton>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckChatChannel {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub platform: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckLayout {
    pub schema: u32,
    pub name: String,
    pub pages: Vec<DeckPage>,
    /// User-configured stream chat popout URLs (empty by default).
    #[serde(default)]
    pub chat_channels: Vec<DeckChatChannel>,
}

pub fn is_safe_http_url(url: &str) -> bool {
    let t = url.trim();
    if t.is_empty() || t.len() > 512 || t.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return false;
    }
    let low = t.to_ascii_lowercase();
    (low.starts_with("https://") && t.len() > 8) || (low.starts_with("http://") && t.len() > 7)
}

pub fn is_valid_sys_action(key: &str) -> bool {
    matches!(
        key,
        "media_play_pause"
            | "media_next"
            | "media_prev"
            | "media_mute"
            | "show_desktop"
            | "task_manager"
            | "screenshot"
            | "emoji_panel"
            | "clipboard_history"
    )
}

impl DeckLayout {
    pub fn find_button(&self, id: &str) -> Option<&DeckButton> {
        self.pages
            .iter()
            .flat_map(|p| p.buttons.iter())
            .find(|b| b.id == id)
    }

    pub fn find_chat(&self, id: &str) -> Option<&DeckChatChannel> {
        self.chat_channels.iter().find(|c| c.id == id)
    }
}

impl Default for DeckLayout {
    fn default() -> Self {
        Self {
            schema: 3,
            name: "PulseLune Smart Deck".into(),
            chat_channels: Vec::new(),
            pages: vec![
                DeckPage {
                    id: "control".into(),
                    title_th: "คุมสตรีม".into(),
                    title_en: "Controls".into(),
                    kind: "pulselune".into(),
                    folder: String::new(),
                    columns: 0,
                    rows: 0,
                    buttons: vec![
                        DeckButton {
                            id: "mic_mute_toggle".into(), label_th: "สลับไมค์".into(), label_en: "Mic Toggle".into(),
                            icon: "mic".into(), color: "#38bdf8".into(), target: DeckTarget::Sender,
                            action: "toggle_mic_mute".into(), required_perm: "audio".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "cam_privacy_toggle".into(), label_th: "สลับกล้อง".into(), label_en: "Cam Privacy".into(),
                            icon: "cam".into(), color: "#38bdf8".into(), target: DeckTarget::Sender,
                            action: "toggle_cam_privacy".into(), required_perm: "camera".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "obs_replay_save".into(), label_th: "บันทึก Replay".into(), label_en: "Save Replay".into(),
                            icon: "replay".into(), color: "#22c55e".into(), target: DeckTarget::Obs,
                            action: "obs_replay_save".into(), required_perm: "obs_control".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "obs_rec_toggle".into(), label_th: "อัดคลิป".into(), label_en: "Record".into(),
                            icon: "rec".into(), color: "#f87171".into(), target: DeckTarget::Obs,
                            action: "obs_record_toggle".into(), required_perm: "obs_control".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "obs_brb_scene".into(), label_th: "ฉาก BRB".into(), label_en: "BRB Scene".into(),
                            icon: "layers".into(), color: "#f59e0b".into(), target: DeckTarget::Obs,
                            action: format!("obs_scene:{}", pulselink_proto::PANIC_BRB_SCENE_NAME),
                            required_perm: "scene".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "obs_live_toggle".into(), label_th: "ไลฟ์สด".into(), label_en: "Go Live".into(),
                            icon: "radio".into(), color: "#22c55e".into(), target: DeckTarget::Obs,
                            action: "live_toggle".into(), required_perm: "broadcast".into(), confirm_required: true, param: String::new(),
                        },
                    ],
                },
                DeckPage {
                    id: "presets".into(),
                    title_th: "โปรไฟล์".into(),
                    title_en: "Presets".into(),
                    kind: "pulselune".into(),
                    folder: String::new(),
                    columns: 0,
                    rows: 0,
                    buttons: vec![
                        DeckButton {
                            id: "prof_fps".into(), label_th: "โหมดเล่นเกม".into(), label_en: "Gaming".into(),
                            icon: "gamepad".into(), color: "#38bdf8".into(), target: DeckTarget::Sender,
                            action: "profile:competitive".into(), required_perm: "mixer".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "prof_chat".into(), label_th: "โหมดคุยแชท".into(), label_en: "Chatting".into(),
                            icon: "chat".into(), color: "#38bdf8".into(), target: DeckTarget::Sender,
                            action: "profile:chatting".into(), required_perm: "mixer".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "mute_game".into(), label_th: "ปิดเสียงเกม".into(), label_en: "Mute Game".into(),
                            icon: "volume-x".into(), color: "#f59e0b".into(), target: DeckTarget::Sender,
                            action: "set_bus_muted:game:true".into(), required_perm: "mixer".into(), confirm_required: false, param: String::new(),
                        },
                        DeckButton {
                            id: "stop_share".into(), label_th: "หยุดแชร์ภาพ".into(), label_en: "Stop Share".into(),
                            icon: "stop".into(), color: "#f87171".into(), target: DeckTarget::Sender,
                            action: "stop_screen".into(), required_perm: "obs_control".into(), confirm_required: true, param: String::new(),
                        },
                    ],
                },
            ],
        }
    }
}

/// Export layout strictly without any device tokens, PINs, or credentials.
pub fn export_layout_sanitized(layout: &DeckLayout) -> Result<String, String> {
    serde_json::to_string_pretty(layout).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeckCommandRequest {
    pub request_id: String,
    pub issued_at_ms: u64,
    #[serde(default = "default_ttl")]
    pub ttl_ms: u64,
    pub action: String,
    #[serde(default)]
    pub confirmed: bool,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
}

fn default_ttl() -> u64 { DEFAULT_CMD_TTL_MS }

#[derive(Debug, Clone, Serialize)]
pub struct TargetOutcome {
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeckCommandResult {
    pub ok: bool,
    pub request_id: String,
    pub sender: TargetOutcome,
    pub obs: TargetOutcome,
}

pub struct DeckRuntime {
    pub layout: DeckLayout,
    pub devices: Vec<PairedDevice>,
    pub active_challenge: Option<PairingChallenge>,
    pin_lockout_until_ms: u64,
    seen_req_order: VecDeque<String>,
    seen_req_set: HashSet<String>,
}

impl Default for DeckRuntime {
    fn default() -> Self {
        Self {
            layout: DeckLayout::default(),
            devices: Vec::new(),
            active_challenge: None,
            pin_lockout_until_ms: 0,
            seen_req_order: VecDeque::with_capacity(MAX_REQUEST_IDS),
            seen_req_set: HashSet::with_capacity(MAX_REQUEST_IDS),
        }
    }
}

fn validate_single_action(perms: &DeckPermissions, action: &str, confirmed: bool) -> Result<(), String> {
    let a = action.trim();
    match a {
        "panic_on" => Ok(()),
        "panic_off" => Err("Exiting Panic requires a trusted local controller".into()),
        "toggle_mic_mute" | "set_mic_muted:true" | "set_mic_muted:false" => {
            if perms.audio { Ok(()) } else { Err("Audio permission is disabled".into()) }
        }
        x if x.starts_with("set_bus_muted:") => {
            let mut it = x.split(':');
            let _ = it.next();
            let bus = it.next().unwrap_or("");
            let val = it.next().unwrap_or("");
            if !matches!(bus, "game" | "chat" | "music" | "mic")
                || !matches!(val, "true" | "false")
                || it.next().is_some()
            {
                return Err("Invalid set_bus_muted syntax".into());
            }
            if bus == "mic" {
                if !perms.audio {
                    return Err("Audio permission is disabled".into());
                }
            } else if !perms.mixer && !perms.audio {
                return Err("Mixer permission is disabled".into());
            }
            Ok(())
        }
        x if x.starts_with("set_bus_vol:") => {
            if !perms.mixer {
                return Err("Mixer permission is disabled".into());
            }
            let mut it = x.split(':');
            let _ = it.next();
            let bus = it.next().unwrap_or("");
            let raw = it.next().unwrap_or("");
            let val = raw.parse::<f32>().ok().filter(|v| v.is_finite() && (0.0..=200.0).contains(v));
            if !matches!(bus, "game" | "chat" | "music" | "mic") || val.is_none() || it.next().is_some() {
                return Err("Invalid set_bus_vol value (must be finite 0..200)".into());
            }
            Ok(())
        }
        x if x.starts_with("profile:") => {
            if !perms.mixer {
                return Err("Mixer permission is disabled".into());
            }
            if x["profile:".len()..].trim().is_empty() {
                return Err("Profile ID required".into());
            }
            Ok(())
        }
        "camera_on" | "camera_off" | "camera_privacy_toggle" | "toggle_cam_privacy" => {
            if perms.camera { Ok(()) } else { Err("Camera permission is disabled".into()) }
        }
        "scene_switch" => {
            if perms.scene { Ok(()) } else { Err("Scene permission is disabled".into()) }
        }
        x if x.starts_with("obs_scene:") => {
            if !perms.scene {
                return Err("Scene permission is disabled".into());
            }
            if x["obs_scene:".len()..].trim().is_empty() {
                return Err("Scene name required".into());
            }
            Ok(())
        }
        "stop_screen" | "obs_record_start" | "obs_replay_save" | "obs_replay_start" => {
            if perms.obs_control { Ok(()) } else { Err("OBS control permission is disabled".into()) }
        }
        "obs_record_stop" => {
            if !perms.obs_control {
                return Err("OBS control permission is disabled for this device".into());
            }
            if !confirmed {
                return Err("Explicit confirmation required to stop recording".into());
            }
            Ok(())
        }
        "live_start" | "live_stop" => {
            if !perms.broadcast {
                return Err("Broadcast permission is disabled for this device".into());
            }
            if !confirmed {
                return Err("Explicit confirmation required for live start/stop".into());
            }
            Ok(())
        }
        x if x.starts_with("launch_btn:") || x.starts_with("open_chat_pc:") => {
            if !perms.apps {
                return Err("Apps/launcher permission is disabled for this device".into());
            }
            let id = x.split_once(':').map(|(_, r)| r.trim()).unwrap_or("");
            if id.is_empty() || id.len() > 80 {
                return Err("Invalid button/chat ID".into());
            }
            Ok(())
        }
        x if x.starts_with("sys:") => {
            if !perms.apps {
                return Err("Apps/launcher permission is disabled for this device".into());
            }
            if !is_valid_sys_action(&x["sys:".len()..]) {
                return Err("Unknown system action".into());
            }
            Ok(())
        }
        _ => Err("Unknown Deck action".into()),
    }
}

impl DeckRuntime {
    pub fn start_pairing(&mut self, permissions: DeckPermissions, now_ms: u64) -> Result<PairingChallenge, String> {
        self.pin_lockout_until_ms = 0;
        let challenge = PairingChallenge {
            pin: generate_pin()?,
            nonce: generate_token()?,
            expires_at_ms: now_ms.saturating_add(PAIR_CODE_TTL_SECS * 1000),
            used: false,
            failed_attempts: 0,
            granted_permissions: permissions,
        };
        self.active_challenge = Some(challenge.clone());
        Ok(challenge)
    }

    pub fn complete_pairing(&mut self, pin: &str, device_name: &str, now_ms: u64) -> Result<PairedDevice, String> {
        if now_ms < self.pin_lockout_until_ms {
            return Err("Too many wrong PIN attempts. Wait 30s and generate a new PIN.".into());
        }
        // Check device limit BEFORE consuming the pairing PIN.
        if self.devices.len() >= MAX_REMEMBERED_DEVICES {
            return Err("Maximum paired devices reached; revoke an unused device first".into());
        }
        let Some(ch) = self.active_challenge.as_mut() else {
            return Err("No active pairing challenge".into());
        };
        if ch.used {
            return Err("Pairing code was already used".into());
        }
        if now_ms > ch.expires_at_ms {
            self.active_challenge = None;
            return Err("Pairing code expired".into());
        }
        if !constant_time_eq(ch.pin.as_bytes(), pin.trim().as_bytes()) {
            ch.failed_attempts = ch.failed_attempts.saturating_add(1);
            if ch.failed_attempts >= MAX_PIN_ATTEMPTS {
                self.active_challenge = None;
                self.pin_lockout_until_ms = now_ms.saturating_add(PAIR_LOCKOUT_MS);
                return Err("Pairing PIN locked after 5 wrong attempts. Generate a new PIN.".into());
            }
            return Err("Invalid pairing PIN".into());
        }
        ch.used = true;
        let permissions = ch.granted_permissions.clone();
        self.active_challenge = None;

        let clean_name = device_name.trim();
        let name = if clean_name.is_empty() { "Mobile Deck" } else { clean_name }.chars().take(48).collect();
        let dev = PairedDevice {
            device_id: format!("dev-{}", &generate_token()?[..12]),
            name,
            token: generate_token()?,
            permissions,
            paired_at_ms: now_ms,
            last_seen_ms: now_ms,
        };
        self.devices.push(dev.clone());
        Ok(dev)
    }

    pub fn load_persisted_devices(&mut self, devs: Vec<PairedDevice>) {
        self.devices = devs
            .into_iter()
            .filter(|d| !d.device_id.is_empty() && d.token.len() >= 32)
            .take(MAX_REMEMBERED_DEVICES)
            .collect();
    }

    pub fn revoke_device(&mut self, device_id: &str) -> bool {
        let before = self.devices.len();
        self.devices.retain(|d| d.device_id != device_id);
        self.devices.len() < before
    }

    pub fn list_public_devices(&self) -> Vec<PublicDeviceInfo> {
        self.devices
            .iter()
            .map(|d| PublicDeviceInfo {
                device_id: d.device_id.clone(),
                name: d.name.clone(),
                permissions: d.permissions.clone(),
                paired_at_ms: d.paired_at_ms,
                last_seen_ms: d.last_seen_ms,
            })
            .collect()
    }

    pub fn authenticate(&mut self, token: &str, now_ms: u64) -> Option<DeckPermissions> {
        for dev in &mut self.devices {
            if constant_time_eq(dev.token.as_bytes(), token.as_bytes()) {
                dev.last_seen_ms = now_ms;
                return Some(dev.permissions.clone());
            }
        }
        None
    }

    /// Rejects expired, future-dated, replayed, or unauthorized commands before any side effects run.
    pub fn validate_command(
        &mut self,
        perms: &DeckPermissions,
        req: &DeckCommandRequest,
        now_ms: u64,
    ) -> Result<(), String> {
        let req_id = req.request_id.trim();
        if req_id.is_empty() || req_id.len() > 80 {
            return Err("Invalid request_id".into());
        }
        if self.seen_req_set.contains(req_id) {
            return Err("Duplicate request_id ignored".into());
        }
        let ttl = req.ttl_ms.clamp(1000, 30_000);
        // abs_diff blocks future-dated replay timestamps (e.g. u64::MAX).
        if req.issued_at_ms == 0 || now_ms.abs_diff(req.issued_at_ms) > ttl {
            return Err("Command expired; refresh state and try again".into());
        }
        let action = req.action.trim();
        if action == "macro" {
            let steps: Vec<String> = req
                .value
                .as_ref()
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            if steps.is_empty() || steps.len() > 12 {
                return Err("Macro must contain 1..12 valid steps".into());
            }
            for step in &steps {
                if step.trim() == "macro" {
                    return Err("Nested macros are not permitted".into());
                }
                validate_single_action(perms, step, req.confirmed)
                    .map_err(|e| format!("Macro step '{step}' denied: {e}"))?;
            }
        } else {
            validate_single_action(perms, action, req.confirmed)?;
        }
        // Record trimmed request_id in bounded deduplication ring.
        if self.seen_req_order.len() >= MAX_REQUEST_IDS {
            if let Some(old) = self.seen_req_order.pop_front() {
                self.seen_req_set.remove(&old);
            }
        }
        self.seen_req_order.push_back(req_id.to_string());
        self.seen_req_set.insert(req_id.to_string());
        Ok(())
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_is_single_use_expiring_and_revocable() {
        let mut deck = DeckRuntime::default();
        let ch = deck.start_pairing(DeckPermissions::default(), 1_000).unwrap();
        assert!(!ch.granted_permissions.broadcast);
        assert!(!ch.granted_permissions.camera);
        // Wrong PIN rejected
        assert!(deck.complete_pairing("000000", "Phone", 2_000).is_err() || ch.pin == "000000");
        // Valid pair succeeds once
        let dev = deck.complete_pairing(&ch.pin, "My Phone", 5_000).unwrap();
        assert!(deck.authenticate(&dev.token, 6_000).is_some());
        // Reuse rejected
        assert!(deck.complete_pairing(&ch.pin, "Other Phone", 6_000).is_err());
        // Revoke immediately blocks token
        assert!(deck.revoke_device(&dev.device_id));
        assert!(deck.authenticate(&dev.token, 7_000).is_none());
        // Expired challenge rejected and cleared
        let ch2 = deck.start_pairing(DeckPermissions::default(), 10_000).unwrap();
        assert!(deck.complete_pairing(&ch2.pin, "Phone", 200_000).is_err());
        assert!(deck.complete_pairing(&ch2.pin, "Phone", 11_000).is_err());
        // 5 wrong PIN attempts lock pairing for 30s
        let ch3 = deck.start_pairing(DeckPermissions::default(), 300_000).unwrap();
        let wrong = if ch3.pin == "111111" { "222222" } else { "111111" };
        for i in 0..5u64 {
            assert!(deck.complete_pairing(wrong, "Attacker", 300_100 + i).is_err());
        }
        assert!(deck.complete_pairing(&ch3.pin, "Legit", 301_000).unwrap_err().contains("Wait 30s"));
    }

    #[test]
    fn future_timestamp_and_nan_vol_are_rejected() {
        let mut deck = DeckRuntime::default();
        let perms = DeckPermissions::default();
        let now = 100_000;
        let future_cmd = DeckCommandRequest {
            request_id: "fut1".into(),
            issued_at_ms: u64::MAX,
            ttl_ms: 5_000,
            action: "set_mic_muted:true".into(),
            confirmed: false,
            value: None,
        };
        assert!(deck.validate_command(&perms, &future_cmd, now).is_err());
        let nan_cmd = DeckCommandRequest {
            request_id: "nan1".into(),
            issued_at_ms: now,
            ttl_ms: 5_000,
            action: "set_bus_vol:game:NaN".into(),
            confirmed: false,
            value: None,
        };
        assert!(deck.validate_command(&perms, &nan_cmd, now).is_err());
    }

    #[test]
    fn permissions_replay_ttl_and_macro_enforced() {
        let mut deck = DeckRuntime::default();
        let perms = DeckPermissions::default(); // audio+mixer only, no camera/broadcast/scene
        let now = 100_000;
        let cmd = |id: &str, action: &str, age: u64, confirmed: bool| DeckCommandRequest {
            request_id: id.into(),
            issued_at_ms: now - age,
            ttl_ms: 5_000,
            action: action.into(),
            confirmed,
            value: None,
        };
        // Allowed idempotent mute
        assert!(deck.validate_command(&perms, &cmd("r1", "set_mic_muted:true", 100, false), now).is_ok());
        // Replayed request_id rejected
        assert!(deck.validate_command(&perms, &cmd("r1", "set_mic_muted:true", 100, false), now).is_err());
        // Stale command rejected
        assert!(deck.validate_command(&perms, &cmd("r2", "set_mic_muted:false", 9_000, false), now).is_err());
        // Denied camera & broadcast & panic_off
        assert!(deck.validate_command(&perms, &cmd("r3", "camera_on", 100, false), now).is_err());
        assert!(deck.validate_command(&perms, &cmd("r4", "live_start", 100, true), now).is_err());
        assert!(deck.validate_command(&perms, &cmd("r5", "panic_off", 100, true), now).is_err());
        // Panic ON always allowed even with minimal perms
        assert!(deck.validate_command(&perms, &cmd("r6", "panic_on", 100, false), now).is_ok());
        // Broadcast permission still requires explicit confirmation
        let host = DeckPermissions { broadcast: true, ..Default::default() };
        assert!(deck.validate_command(&host, &cmd("r7", "live_start", 100, false), now).is_err());
        assert!(deck.validate_command(&host, &cmd("r8", "live_start", 100, true), now).is_ok());
        // Macro cannot sneak in camera enable
        let sneaky = DeckCommandRequest {
            request_id: "r9".into(),
            issued_at_ms: now,
            ttl_ms: 5_000,
            action: "macro".into(),
            confirmed: true,
            value: Some(serde_json::json!(["set_mic_muted:true", "camera_on"])),
        };
        assert!(deck.validate_command(&perms, &sneaky, now).is_err());
    }

    #[test]
    fn layout_export_contains_no_tokens_or_secrets() {
        let mut deck = DeckRuntime::default();
        let ch = deck.start_pairing(DeckPermissions::default(), 1_000).unwrap();
        let dev = deck.complete_pairing(&ch.pin, "SecretPhone", 2_000).unwrap();
        let json = export_layout_sanitized(&deck.layout).unwrap();
        assert!(!json.contains(&dev.token));
        assert!(!json.contains(&ch.pin));
        // Layout export check
        assert!(json.contains("mic_mute"));
    }

    #[test]
    fn obs_bridge_actions_require_permissions_and_confirmation() {
        let mut deck = DeckRuntime::default();
        let basic = DeckPermissions::default();
        let now = 50_000;
        let cmd = |id: &str, action: &str, confirmed: bool| DeckCommandRequest {
            request_id: id.into(),
            issued_at_ms: now,
            ttl_ms: 5_000,
            action: action.into(),
            confirmed,
            value: None,
        };
        assert!(deck.validate_command(&basic, &cmd("b1", "obs_replay_save", false), now).is_err());
        assert!(deck.validate_command(&basic, &cmd("b2", "obs_scene:Gaming", false), now).is_err());

        let ctrl = DeckPermissions {
            obs_control: true,
            scene: true,
            ..Default::default()
        };
        assert!(deck.validate_command(&ctrl, &cmd("b3", "obs_replay_save", false), now).is_ok());
        assert!(deck.validate_command(&ctrl, &cmd("b4", "obs_scene:Gaming", false), now).is_ok());
        assert!(deck.validate_command(&ctrl, &cmd("b5", "obs_record_start", false), now).is_ok());
        assert!(deck.validate_command(&ctrl, &cmd("b6", "obs_record_stop", false), now).is_err());
        assert!(deck.validate_command(&ctrl, &cmd("b7", "obs_record_stop", true), now).is_ok());
        assert!(deck.validate_command(&ctrl, &cmd("b8", "live_stop", true), now).is_err());
    }

    #[test]
    fn deck_mixer_fader_and_mute_actions_respect_permissions() {
        let mut deck = DeckRuntime::default();
        let no_perms = DeckPermissions { audio: false, mixer: false, ..Default::default() };
        let now = 60_000;
        let cmd = |id: &str, action: &str| DeckCommandRequest {
            request_id: id.into(), issued_at_ms: now, ttl_ms: 5_000,
            action: action.into(), confirmed: false, value: None,
        };
        assert!(deck.validate_command(&no_perms, &cmd("m1", "set_bus_vol:game:75"), now).is_err());
        assert!(deck.validate_command(&no_perms, &cmd("m2", "set_bus_muted:music:true"), now).is_err());

        let mixer_perms = DeckPermissions::default(); // audio + mixer enabled
        assert!(deck.validate_command(&mixer_perms, &cmd("m3", "set_bus_vol:game:75"), now).is_ok());
        assert!(deck.validate_command(&mixer_perms, &cmd("m4", "set_bus_muted:music:true"), now).is_ok());

        let mixer_only = DeckPermissions { audio: false, mixer: true, ..Default::default() };
        assert!(deck.validate_command(&mixer_only, &cmd("m5", "set_bus_muted:game:true"), now).is_ok());
        assert!(deck.validate_command(&mixer_only, &cmd("m6", "set_bus_muted:mic:true"), now).is_err());
    }

    #[test]
    fn apps_permission_gates_launch_chat_and_sys_actions() {
        let mut deck = DeckRuntime::default();
        let def = DeckPermissions::default();
        assert!(!def.apps);
        let now = 70_000;
        let cmd = |id: &str, action: &str| DeckCommandRequest {
            request_id: id.into(), issued_at_ms: now, ttl_ms: 5_000,
            action: action.into(), confirmed: false, value: None,
        };
        assert!(deck.validate_command(&def, &cmd("a1", "launch_btn:app1"), now).is_err());
        assert!(deck.validate_command(&def, &cmd("a2", "open_chat_pc:ch1"), now).is_err());
        assert!(deck.validate_command(&def, &cmd("a3", "sys:media_play_pause"), now).is_err());

        let app_perm = DeckPermissions { apps: true, ..Default::default() };
        assert!(deck.validate_command(&app_perm, &cmd("a4", "launch_btn:app1"), now).is_ok());
        assert!(deck.validate_command(&app_perm, &cmd("a5", "open_chat_pc:ch1"), now).is_ok());
        assert!(deck.validate_command(&app_perm, &cmd("a6", "sys:media_play_pause"), now).is_ok());
        assert!(deck.validate_command(&app_perm, &cmd("a7", "sys:unknown_cmd"), now).is_err());
        assert!(deck.validate_command(&app_perm, &cmd("a8", "launch_btn:  "), now).is_err());
    }

    #[test]
    fn safe_http_url_and_schema_2_compat() {
        assert!(is_safe_http_url("https://www.twitch.tv/embed/test/chat"));
        assert!(is_safe_http_url("http://127.0.0.1:8080/chat"));
        assert!(!is_safe_http_url(""));
        assert!(!is_safe_http_url("javascript:alert(1)"));
        assert!(!is_safe_http_url("file:///C:/secret.txt"));
        assert!(!is_safe_http_url("https://bad url.com"));
        assert!(!is_safe_http_url("https://"));

        // Schema 2 JSON without apps/param/kind/folder/columns/rows/chat_channels must parse safely.
        let v2_perm: DeckPermissions = serde_json::from_str(r#"{"audio":true,"mixer":true}"#).unwrap();
        assert!(!v2_perm.apps);
        let v2_layout: DeckLayout = serde_json::from_str(r##"{
            "schema": 2,
            "name": "Old Deck",
            "pages": [{
                "id": "main",
                "title_th": "หลัก",
                "title_en": "Main",
                "buttons": [{
                    "id": "b1", "label_th": "ไมค์", "label_en": "Mic",
                    "icon": "mic", "color": "#38bdf8", "target": "sender",
                    "action": "toggle_mic_mute", "required_perm": "audio"
                }]
            }]
        }"##).unwrap();
        assert!(v2_layout.chat_channels.is_empty());
        assert_eq!(v2_layout.pages[0].columns, 0);
        assert_eq!(v2_layout.pages[0].buttons[0].param, "");
        assert!(v2_layout.find_button("b1").is_some());
    }
}
