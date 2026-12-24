//! Phase 2.3: Offloaded VoiceFX / RNNoise / EQ / Compressor / Soundboard running on Streaming PC.
//!
//! Frees the Gaming PC from running RNNoise/EQ/Compression/SFX so gaming FPS stays untouched.
//! Gaming PC sends lightweight 10 ms raw PCM + DTX silence skip; Streaming PC polishes audio here.

use pulselink_dsp::{CueKind, MicDspConfig, MicDspProcessor, MicInputMode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamVoiceFxConfig {
    pub enabled: bool,
    pub voice_preset: String, // "raw" | "broadcast" | "crisp" | "custom"
    pub rnnoise_enabled: bool,
    pub hpf_enabled: bool,
    pub eq_enabled: bool,
    pub eq_low_db: f32,
    pub eq_mid_db: f32,
    pub eq_high_db: f32,
    pub comp_enabled: bool,
    pub limiter_enabled: bool,
}

impl Default for StreamVoiceFxConfig {
    fn default() -> Self {
        Self {
            // Opt-in on Streaming PC (0% CPU when disabled).
            enabled: false,
            voice_preset: "broadcast".into(),
            rnnoise_enabled: true,
            hpf_enabled: true,
            eq_enabled: true,
            eq_low_db: 3.0,
            eq_mid_db: -1.5,
            eq_high_db: 2.0,
            comp_enabled: true,
            limiter_enabled: true,
        }
    }
}

impl StreamVoiceFxConfig {
    pub fn to_dsp_config(&self) -> MicDspConfig {
        let mut cfg = MicDspConfig::default();
        if matches!(self.voice_preset.as_str(), "raw" | "broadcast" | "crisp") {
            cfg.apply_voice_preset(&self.voice_preset);
        } else {
            cfg.voice_preset = "custom".into();
        }
        // Apply user toggles/EQ AFTER preset so custom adjustments are never silently discarded.
        cfg.input_mode = MicInputMode::AlwaysOpen;
        cfg.rnnoise_enabled = self.rnnoise_enabled;
        cfg.hpf_enabled = self.hpf_enabled;
        cfg.eq_enabled = self.eq_enabled;
        cfg.eq_low_db = if self.eq_low_db.is_finite() { self.eq_low_db.clamp(-12.0, 12.0) } else { 0.0 };
        cfg.eq_mid_db = if self.eq_mid_db.is_finite() { self.eq_mid_db.clamp(-12.0, 12.0) } else { 0.0 };
        cfg.eq_high_db = if self.eq_high_db.is_finite() { self.eq_high_db.clamp(-12.0, 12.0) } else { 0.0 };
        cfg.comp_enabled = self.comp_enabled;
        cfg.limiter_enabled = self.limiter_enabled;
        cfg
    }
}

pub struct StreamVoiceFxEngine {
    pub cfg: StreamVoiceFxConfig,
    cached_dsp: MicDspConfig,
    scratch: Vec<f32>,
    processor: MicDspProcessor,
}

impl StreamVoiceFxEngine {
    pub fn new(cfg: StreamVoiceFxConfig) -> Self {
        let cached_dsp = cfg.to_dsp_config();
        Self {
            cfg,
            cached_dsp,
            scratch: Vec::with_capacity(960),
            processor: MicDspProcessor::new(48_000),
        }
    }

    pub fn update_config(&mut self, cfg: StreamVoiceFxConfig) {
        if cfg.enabled != self.cfg.enabled {
            self.processor.reset_privacy_state();
        }
        self.cached_dsp = cfg.to_dsp_config();
        self.cfg = cfg;
    }

    /// Processes mono 48 kHz i16 PCM in place on the Streaming PC (zero heap allocations).
    /// Returns `(gate_open, peak_db)`.
    pub fn process_mono_i16(&mut self, samples: &mut [i16]) -> (bool, f32) {
        if samples.is_empty() {
            return (false, -60.0);
        }
        if !self.cfg.enabled {
            let peak = samples
                .iter()
                .map(|&s| (s as i32).unsigned_abs())
                .max()
                .unwrap_or(0) as f32
                / 32768.0;
            return (true, pulselink_dsp::linear_to_db(peak));
        }
        self.scratch.clear();
        self.scratch.extend(samples.iter().map(|&s| s as f32 / 32768.0));
        let metrics = self.processor.process_frame(
            &mut self.scratch,
            &self.cached_dsp,
            1.0,
            false,
            false,
            false,
        );
        for (dst, &src) in samples.iter_mut().zip(self.scratch.iter()) {
            *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
        }
        (metrics.gate_open, metrics.input_db)
    }

    /// Synthesizes a clean click-free cue chime (mono 48 kHz i16) using shared DSP synthesizer.
    pub fn render_soundboard_cue(kind: &str, volume_pct: f32) -> Vec<i16> {
        let cue = match kind {
            "muted" => CueKind::MicMuted,
            "unmuted" => CueKind::MicUnmuted,
            "cam_off" => CueKind::CamMuted,
            "cam_on" => CueKind::CamUnmuted,
            "ptt_down" => CueKind::PttDown,
            "ptt_up" => CueKind::PttUp,
            _ => return Vec::new(),
        };
        pulselink_dsp::synthesize_cue_48k(cue, volume_pct)
            .into_iter()
            .map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offloaded_voicefx_processes_pcm_and_renders_cues() {
        let cfg = StreamVoiceFxConfig {
            enabled: true,
            eq_low_db: -4.0,
            eq_mid_db: 1.5,
            eq_high_db: 4.0,
            ..StreamVoiceFxConfig::default()
        };
        // Verify preset does not silently discard custom EQ edits.
        let dsp = cfg.to_dsp_config();
        assert!((dsp.eq_low_db - (-4.0)).abs() < 1e-4);
        assert!((dsp.eq_high_db - 4.0).abs() < 1e-4);

        let mut eng = StreamVoiceFxEngine::new(cfg);
        let mut pcm: Vec<i16> = (0..480)
            .map(|i| ((i as f32 * 0.08).sin() * 12000.0) as i16)
            .collect();
        let (open, db) = eng.process_mono_i16(&mut pcm);
        assert!(open);
        assert!(db > -40.0);

        let cue = StreamVoiceFxEngine::render_soundboard_cue("unmuted", 60.0);
        assert!(cue.len() >= 4000);
        assert!(cue.iter().any(|&s| s.abs() > 500));
        assert!(cue[0].abs() < 300);
        assert!(StreamVoiceFxEngine::render_soundboard_cue("unknown", 60.0).is_empty());
    }
}
