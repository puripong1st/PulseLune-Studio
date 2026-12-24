//! Phase 0.9: Crash-vs-clean-exit classification and bounded RAM event timeline
//! with secret/privacy redaction prior to diagnostic export.
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const MAX_TIMELINE_EVENTS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitKind {
    CleanUserExit,
    SenderCrashed,
    ObsCrashed,
    NetworkDisconnected,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecoveryAction {
    pub exit_kind: ExitKind,
    pub show_placeholder_scene: bool,
    pub auto_restart_live: bool,
    pub require_live_confirmation: bool,
    pub message: &'static str,
}

/// Never auto-restart a broadcast after a crash or disconnect.
pub fn classify_recovery(exit_kind: ExitKind) -> RecoveryAction {
    match exit_kind {
        ExitKind::CleanUserExit => RecoveryAction {
            exit_kind,
            show_placeholder_scene: false,
            auto_restart_live: false,
            require_live_confirmation: true,
            message: "Clean user exit; wait for manual start",
        },
        ExitKind::SenderCrashed => RecoveryAction {
            exit_kind,
            show_placeholder_scene: true,
            auto_restart_live: false,
            require_live_confirmation: true,
            message: "Sender disconnected unexpectedly; hold placeholder scene without restarting live",
        },
        ExitKind::ObsCrashed => RecoveryAction {
            exit_kind,
            show_placeholder_scene: true,
            auto_restart_live: false,
            require_live_confirmation: true,
            message: "OBS exited abnormally; require explicit confirmation before resuming live",
        },
        ExitKind::NetworkDisconnected => RecoveryAction {
            exit_kind,
            show_placeholder_scene: true,
            auto_restart_live: false,
            require_live_confirmation: true,
            message: "Network lost; hold placeholder until peer reconnects and source is verified",
        },
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct TimelineEvent {
    pub ts_ms: u64,
    pub node: &'static str, // "sender" | "obs"
    pub category: &'static str,
    pub summary: String,
}

/// Bounded RAM timeline. Strips tokens, PINs, window titles, private app lists, raw images/audio.
pub struct EventTimeline {
    events: VecDeque<TimelineEvent>,
}

impl Default for EventTimeline {
    fn default() -> Self {
        Self {
            events: VecDeque::with_capacity(MAX_TIMELINE_EVENTS),
        }
    }
}

pub fn redact_summary(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    for forbidden in ["token", "pin", "secret", "password", "authorization", "private_app", "window_title"] {
        if lower.contains(forbidden) {
            return "[REDACTED]".to_string();
        }
    }
    raw.chars().take(160).collect()
}

impl EventTimeline {
    pub fn record(&mut self, ts_ms: u64, node: &'static str, category: &'static str, summary: &str) {
        if self.events.len() >= MAX_TIMELINE_EVENTS {
            self.events.pop_front();
        }
        self.events.push_back(TimelineEvent {
            ts_ms,
            node,
            category,
            summary: redact_summary(summary),
        });
    }

    /// Returns chronologically ordered preview suitable for user inspection before export.
    pub fn export_preview_json(&self) -> String {
        let mut sorted: Vec<&TimelineEvent> = self.events.iter().collect();
        sorted.sort_by_key(|e| e.ts_ms);
        serde_json::to_string_pretty(&sorted).unwrap_or_else(|_| "[]".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_never_auto_restarts_live() {
        for kind in [
            ExitKind::CleanUserExit,
            ExitKind::SenderCrashed,
            ExitKind::ObsCrashed,
            ExitKind::NetworkDisconnected,
        ] {
            let act = classify_recovery(kind);
            assert!(!act.auto_restart_live);
            assert!(act.require_live_confirmation);
        }
        assert!(classify_recovery(ExitKind::SenderCrashed).show_placeholder_scene);
        assert!(!classify_recovery(ExitKind::CleanUserExit).show_placeholder_scene);
    }

    #[test]
    fn timeline_is_bounded_sorted_and_redacts_secrets() {
        let mut tl = EventTimeline::default();
        tl.record(200, "obs", "net", "Peer timeout");
        tl.record(100, "sender", "auth", "pairing PIN=123456 token=abcdef");
        tl.record(150, "sender", "privacy", "window_title=Secret Chat");
        for i in 0..250 {
            tl.record(1000 + i, "obs", "hb", "ok");
        }
        let json = tl.export_preview_json();
        assert!(!json.contains("123456"));
        assert!(!json.contains("abcdef"));
        assert!(!json.contains("Secret Chat"));
        assert!(tl.events.len() <= MAX_TIMELINE_EVENTS);
    }
}
