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
            enabled: true,
            voice_preset: "broadcast".into(),
            rnnoise_enabled: true,
            hpf_enabled: true,
            eq_enabled: true,
            eq_low_db: 2.0,
            eq_mid_db: -0.5,
            eq_high_db: 2.5,
            comp_enabled: true,
            limiter_enabled: true,
        }
    }
}

impl StreamVoiceFxConfig {
    pub fn to_dsp_config(&self) -> MicDspConfig {
        let mut cfg = MicDspConfig::default();
        cfg.input_mode = MicInputMode::AlwaysOpen;
        cfg.rnnoise_enabled = self.rnnoise_enabled;
        cfg.hpf_enabled = self.hpf_enabled;
        cfg.eq_enabled = self.eq_enabled;
        cfg.eq_low_db = self.eq_low_db.clamp(-12.0, 12.0);
        cfg.eq_mid_db = self.eq_mid_db.clamp(-12.0, 12.0);
        cfg.eq_high_db = self.eq_high_db.clamp(-12.0, 12.0);
        cfg.comp_enabled = self.comp_enabled;
        cfg.limiter_enabled = self.limiter_enabled;
        if matches!(self.voice_preset.as_str(), "raw" | "broadcast" | "crisp") {
            cfg.apply_voice_preset(&self.voice_preset);
        }
        cfg
    }
}

pub struct StreamVoiceFxEngine {
    pub cfg: StreamVoiceFxConfig,
    processor: MicDspProcessor,
}

impl StreamVoiceFxEngine {
    pub fn new(cfg: StreamVoiceFxConfig) -> Self {
        Self { cfg, processor: MicDspProcessor::new(48_000) }
    }

    pub fn update_config(&mut self, cfg: StreamVoiceFxConfig) {
        self.cfg = cfg;
    }

    /// Processes mono 48 kHz i16 PCM in place on the Streaming PC.
    /// Returns `(gate_open, rms_db)`.
    pub fn process_mono_i16(&mut self, samples: &mut [i16]) -> (bool, f32) {
        if !self.cfg.enabled || samples.is_empty() {
            return (true, -60.0);
        }
        let dsp = self.cfg.to_dsp_config();
        let mut float_buf: Vec<f32> = samples.iter().map(|&s| s as f32 / 32768.0).collect();
        let metrics = self.processor.process_frame(&mut float_buf, &dsp, 1.0, false, false, false);
        for (dst, &src) in samples.iter_mut().zip(float_buf.iter()) {
            *dst = (src.clamp(-1.0, 1.0) * 32767.0) as i16;
        }
        (metrics.gate_open, metrics.input_db)
    }

    /// Synthesizes a clean zero-file soundboard/cue chime (mono 48 kHz i16).
    pub fn render_soundboard_cue(kind: &str, volume_pct: f32) -> Vec<i16> {
        let cue = match kind {
            "muted" => CueKind::MicMuted,
            "unmuted" => CueKind::MicUnmuted,
            "cam_off" => CueKind::CamMuted,
            _ => CueKind::CamUnmuted,
        };
        let gain = (volume_pct.clamp(0.0, 100.0) / 100.0) * 0.25;
        let (f1, f2, len) = match cue {
            CueKind::MicMuted => (520.0f32, 340.0f32, 4800usize),
            CueKind::MicUnmuted => (440.0, 660.0, 4800),
            CueKind::CamMuted => (380.0, 260.0, 5600),
            CueKind::CamUnmuted => (520.0, 780.0, 5600),
            CueKind::PttDown => (620.0, 620.0, 1800),
            CueKind::PttUp => (420.0, 420.0, 1800),
        };
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            let t = i as f32 / 48_000.0;
            let f = if i < len / 2 { f1 } else { f2 };
            let env = (1.0 - (i as f32 / len as f32)).max(0.0);
            let s = (2.0 * std::f32::consts::PI * f * t).sin() * gain * env;
            out.push((s * 32767.0) as i16);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offloaded_voicefx_processes_pcm_and_renders_cues() {
        let mut eng = StreamVoiceFxEngine::new(StreamVoiceFxConfig::default());
        let mut pcm: Vec<i16> = (0..480)
            .map(|i| ((i as f32 * 0.08).sin() * 12000.0) as i16)
            .collect();
        let (open, db) = eng.process_mono_i16(&mut pcm);
        assert!(open);
        assert!(db > -40.0);

        let cue = StreamVoiceFxEngine::render_soundboard_cue("unmuted", 60.0);
        assert!(cue.len() >= 4000);
        assert!(cue.iter().any(|&s| s.abs() > 500));
    }
}
