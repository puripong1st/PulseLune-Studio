//! Phase 2.2: Dual-PC Sync & Network Self-Heal controller on the Streaming PC.
//!
//! Computes smooth, hysteresis-guarded adjustments to audio jitter buffer, FEC enablement,
//! and A/V sync offset without ever cutting or restarting the live stream.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkMetrics {
    pub rtt_ms: f32,
    pub jitter_ms: f32,
    pub loss_pct: f32,
    pub audio_video_drift_ms: i64,
    pub current_jitter_buf_ms: u32,
    pub current_sync_offset_ms: i64,
    pub fec_enabled: bool,
    pub is_wifi: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SelfHealAction {
    pub recommended_jitter_buf_ms: u32,
    pub recommended_fec: bool,
    pub recommended_sync_offset_ms: i64,
    pub health_score: u8,
    pub changed: bool,
    pub summary: String,
}

/// Smoothly adapts jitter/FEC/lip-sync offset with bounded steps to prevent audible pops.
pub fn compute_heal(m: &LinkMetrics) -> SelfHealAction {
    // Target jitter buffer: floor 10 ms (LAN) or 15 ms (Wi-Fi), scale with observed jitter & loss.
    let floor_ms = if m.is_wifi { 15.0 } else { 10.0 };
    let loss_pad = if m.loss_pct >= 2.0 {
        20.0
    } else if m.loss_pct >= 0.5 {
        10.0
    } else {
        0.0
    };
    let ideal_jitter = (floor_ms + m.jitter_ms * 2.0 + loss_pad).round().clamp(10.0, 60.0) as u32;

    // Step by at most +10ms up (fast protection) or -2ms down (slow hysteresis).
    let next_jitter = if ideal_jitter > m.current_jitter_buf_ms {
        ideal_jitter.min(m.current_jitter_buf_ms.saturating_add(10))
    } else if ideal_jitter + 4 < m.current_jitter_buf_ms {
        m.current_jitter_buf_ms.saturating_sub(2).max(ideal_jitter)
    } else {
        m.current_jitter_buf_ms
    };

    // Keep FEC enabled on Wi-Fi or whenever loss >= 0.3%.
    let next_fec = m.is_wifi || m.loss_pct >= 0.3 || m.fec_enabled && m.loss_pct >= 0.1;

    // Ignore micro-drift < 8 ms; slew sync offset by at most +/-10 ms per cycle.
    let next_sync = if m.audio_video_drift_ms.abs() >= 8 {
        let step = m.audio_video_drift_ms.clamp(-10, 10);
        (m.current_sync_offset_ms + step).clamp(-500, 500)
    } else {
        m.current_sync_offset_ms
    };

    let penalty = (m.loss_pct * 15.0) + (m.rtt_ms * 0.4) + (m.jitter_ms * 0.8);
    let score = (100.0 - penalty).round().clamp(0.0, 100.0) as u8;
    let changed = next_jitter != m.current_jitter_buf_ms
        || next_fec != m.fec_enabled
        || next_sync != m.current_sync_offset_ms;

    let summary = if !changed {
        format!("Link healthy (score {score}/100)")
    } else {
        format!(
            "Self-heal: jitter {}->{next_jitter} ms, FEC {next_fec}, sync {}->{next_sync} ms",
            m.current_jitter_buf_ms, m.current_sync_offset_ms
        )
    };

    SelfHealAction {
        recommended_jitter_buf_ms: next_jitter,
        recommended_fec: next_fec,
        recommended_sync_offset_ms: next_sync,
        health_score: score,
        changed,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_heal_ramps_up_fast_and_relaxes_slowly_without_pops() {
        let bad = LinkMetrics {
            rtt_ms: 28.0,
            jitter_ms: 9.0,
            loss_pct: 2.5,
            audio_video_drift_ms: 45,
            current_jitter_buf_ms: 10,
            current_sync_offset_ms: 0,
            fec_enabled: false,
            is_wifi: true,
        };
        let a = compute_heal(&bad);
        assert!(a.changed);
        assert_eq!(a.recommended_jitter_buf_ms, 20); // capped +10ms step
        assert!(a.recommended_fec);
        assert_eq!(a.recommended_sync_offset_ms, 10); // capped +10ms step
        assert!(a.health_score < 60);

        let clean = LinkMetrics {
            rtt_ms: 1.5,
            jitter_ms: 0.4,
            loss_pct: 0.0,
            audio_video_drift_ms: 3, // below 8ms deadband
            current_jitter_buf_ms: 30,
            current_sync_offset_ms: 10,
            fec_enabled: true,
            is_wifi: false,
        };
        let b = compute_heal(&clean);
        assert_eq!(b.recommended_jitter_buf_ms, 28); // relaxed gently by -2ms
        assert!(!b.recommended_fec);
        assert_eq!(b.recommended_sync_offset_ms, 10); // unchanged inside deadband
        assert!(b.health_score >= 95);
    }
}
