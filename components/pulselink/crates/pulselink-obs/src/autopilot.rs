//! Phase 2.2: Smart Stream Auto-Pilot engine on the Streaming PC.
//!
//! Zero cost on the Gaming PC. Evaluates scene/activity signals and emits safe,
//! reversible recommendations or automatic actions (scene switch, VOD music ducking,
//! and emergency BRB protection).

use pulselink_proto::PANIC_BRB_SCENE_NAME;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StreamActivity {
    Gaming,
    Chatting,
    DesktopIdle,
    PrivacyHold,
    EmergencyBrb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoPilotInput {
    pub enabled: bool,
    pub panic_active: bool,
    pub privacy_shield_active: bool,
    pub game_running: bool,
    pub gaming_scene: String,
    pub chatting_scene: String,
    pub idle_scene: String,
    pub current_scene: String,
    pub idle_secs: u64,
    pub idle_switch_after_secs: u64,
    pub vod_music_duck_enabled: bool,
}

impl Default for AutoPilotInput {
    fn default() -> Self {
        Self {
            enabled: true,
            panic_active: false,
            privacy_shield_active: false,
            game_running: false,
            gaming_scene: "Gaming".into(),
            chatting_scene: "Chatting".into(),
            idle_scene: PANIC_BRB_SCENE_NAME.into(),
            current_scene: String::new(),
            idle_secs: 0,
            idle_switch_after_secs: 180,
            vod_music_duck_enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoPilotDecision {
    pub activity: StreamActivity,
    pub target_scene: Option<String>,
    pub duck_vod_music: bool,
    pub reason: String,
}

/// Pure, deterministic state transition evaluated on demand or low-rate tick.
pub fn evaluate(input: &AutoPilotInput) -> AutoPilotDecision {
    if input.panic_active {
        let target = (input.current_scene != PANIC_BRB_SCENE_NAME)
            .then(|| PANIC_BRB_SCENE_NAME.to_string());
        return AutoPilotDecision {
            activity: StreamActivity::EmergencyBrb,
            target_scene: target,
            duck_vod_music: true,
            reason: "Panic BRB override active".into(),
        };
    }

    if !input.enabled {
        return AutoPilotDecision {
            activity: if input.game_running {
                StreamActivity::Gaming
            } else {
                StreamActivity::Chatting
            },
            target_scene: None,
            duck_vod_music: false,
            reason: "Auto-Pilot paused".into(),
        };
    }

    if input.privacy_shield_active {
        let target = (input.current_scene != PANIC_BRB_SCENE_NAME)
            .then(|| PANIC_BRB_SCENE_NAME.to_string());
        return AutoPilotDecision {
            activity: StreamActivity::PrivacyHold,
            target_scene: target,
            duck_vod_music: input.vod_music_duck_enabled,
            reason: "Sensitive window detected — holding on Privacy/BRB scene".into(),
        };
    }

    if input.idle_switch_after_secs > 0 && input.idle_secs >= input.idle_switch_after_secs {
        let desired = if input.idle_scene.is_empty() {
            PANIC_BRB_SCENE_NAME
        } else {
            input.idle_scene.as_str()
        };
        let target = (input.current_scene != desired).then(|| desired.to_string());
        return AutoPilotDecision {
            activity: StreamActivity::DesktopIdle,
            target_scene: target,
            duck_vod_music: input.vod_music_duck_enabled,
            reason: format!("Idle {}s >= {}s threshold", input.idle_secs, input.idle_switch_after_secs),
        };
    }

    if input.game_running {
        let target = (!input.gaming_scene.is_empty() && input.current_scene != input.gaming_scene)
            .then(|| input.gaming_scene.clone());
        return AutoPilotDecision {
            activity: StreamActivity::Gaming,
            target_scene: target,
            duck_vod_music: input.vod_music_duck_enabled,
            reason: "Active game detected".into(),
        };
    }

    let target = (!input.chatting_scene.is_empty() && input.current_scene != input.chatting_scene)
        .then(|| input.chatting_scene.clone());
    AutoPilotDecision {
        activity: StreamActivity::Chatting,
        target_scene: target,
        duck_vod_music: false,
        reason: "No active game — chatting mode".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_and_privacy_override_even_when_autopilot_disabled() {
        let mut inp = AutoPilotInput {
            enabled: false,
            panic_active: true,
            current_scene: "Gaming".into(),
            ..Default::default()
        };
        let d = evaluate(&inp);
        assert_eq!(d.activity, StreamActivity::EmergencyBrb);
        assert_eq!(d.target_scene.as_deref(), Some(PANIC_BRB_SCENE_NAME));
        assert!(d.duck_vod_music);

        inp.panic_active = false;
        inp.enabled = true;
        inp.privacy_shield_active = true;
        let d2 = evaluate(&inp);
        assert_eq!(d2.activity, StreamActivity::PrivacyHold);
        assert_eq!(d2.target_scene.as_deref(), Some(PANIC_BRB_SCENE_NAME));
    }

    #[test]
    fn switches_smoothly_between_gaming_chatting_and_idle() {
        let mut inp = AutoPilotInput {
            game_running: true,
            current_scene: "Chatting".into(),
            ..Default::default()
        };
        assert_eq!(evaluate(&inp).target_scene.as_deref(), Some("Gaming"));

        inp.current_scene = "Gaming".into();
        assert_eq!(evaluate(&inp).target_scene, None);

        inp.game_running = false;
        assert_eq!(evaluate(&inp).target_scene.as_deref(), Some("Chatting"));

        inp.idle_secs = 200;
        assert_eq!(evaluate(&inp).activity, StreamActivity::DesktopIdle);
        assert_eq!(evaluate(&inp).target_scene.as_deref(), Some(PANIC_BRB_SCENE_NAME));
    }
}
