//! Zero-algorithmic-latency Rust DSP chain for PulseLink Studio (48 kHz).
//!
//! Includes:
//! - Logarithmic perceptual volume fader curve (% <-> dB <-> linear gain)
//! - 80 Hz 2nd-order Butterworth High-Pass Filter (desk rumble / fan / plosives)
//! - 3-Band Biquad EQ (Low Shelf 120 Hz, Mid Peak 1.2 kHz, High Shelf 6.5 kHz)
//! - Voice Activity / Input Threshold Gate (-60..0 dB) + PTT / Push-to-Mute smooth envelope
//! - Soft-Knee Compressor with live Gain Reduction telemetry
//! - Peak Limiter (-1.5 dB ceiling)
//! - Optional Auto-Ducking Sidechain Envelope (default OFF)

use nnnoiseless::{DenoiseState, RnnModel};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::PI;
use std::sync::OnceLock;

/// Shared immutable RNNoise weights (initialized lazily once; never cloned per PTT press!).
fn shared_rnn_model() -> &'static RnnModel {
    static MODEL: OnceLock<RnnModel> = OnceLock::new();
    MODEL.get_or_init(RnnModel::default)
}

/// Algorithmic OLA delay added by RNNoise (`FRAME_SIZE = 480` = 10 ms) for a given `frame_ms`.
#[inline]
pub fn rnnoise_delay_ms(frame_ms: u32, enabled: bool) -> u32 {
    if !enabled {
        return 0;
    }
    if frame_ms <= 5 {
        15
    } else {
        10
    }
}

#[inline]
fn sanitize_clamp(v: f32, min: f32, max: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v.clamp(min, max)
    } else {
        fallback
    }
}

/// Convert linear amplitude [0..inf] to dB (clamped at -60 dB floor).
#[inline]
pub fn linear_to_db(amp: f32) -> f32 {
    if !amp.is_finite() || amp <= 1e-3 {
        -60.0
    } else {
        (20.0 * amp.log10()).clamp(-60.0, 12.0)
    }
}

/// Convert dB to linear gain (returns 0.0 when <= -59.9 dB or non-finite).
#[inline]
pub fn db_to_linear(db: f32) -> f32 {
    if !db.is_finite() || db <= -59.9 {
        0.0
    } else {
        10.0f32.powf(db.clamp(-60.0, 36.0) / 20.0)
    }
}

/// Perceptual logarithmic fader curve:
/// - `0%`   -> 0.000 (-inf dB)
/// - `50%`  -> ~0.25 (-12 dB — feels perceptually half as loud)
/// - `100%` -> 1.000 (0.0 dB unity)
/// - `200%` -> 2.000 (+6.0 dB boost)
#[inline]
pub fn fader_pct_to_gain(pct: f32) -> f32 {
    let p = sanitize_clamp(pct, 0.0, 200.0, 0.0);
    if p <= 0.05 {
        return 0.0;
    }
    if p <= 100.0 {
        let norm = p / 100.0;
        norm * norm // smooth perceptual quadratic/log curve (50% = -12 dB, 100% = 0 dB)
    } else {
        // 100%..200% maps smoothly from 0 dB to +6.02 dB (1.0..2.0 linear)
        1.0 + ((p - 100.0) / 100.0)
    }
}

#[inline]
pub fn fader_pct_to_db(pct: f32) -> f32 {
    linear_to_db(fader_pct_to_gain(pct))
}

#[inline]
pub fn db_to_fader_pct(db: f32) -> f32 {
    if db <= -59.9 {
        return 0.0;
    }
    let g = db_to_linear(db);
    if g <= 1.0 {
        (g.sqrt() * 100.0).clamp(0.0, 100.0)
    } else {
        (100.0 + (g - 1.0) * 100.0).clamp(100.0, 200.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MicInputMode {
    /// Hold key (default N, or Mouse4/5) to open mic
    PushToTalk,
    /// Always open mic (optional Push-to-Mute hold key)
    AlwaysOpen,
    /// Open mic triggered when input exceeds `threshold_db`
    VoiceActivity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MicDspConfig {
    pub input_mode: MicInputMode,
    /// Virtual-key code for Push-to-Talk (default 0x4E = 'N')
    pub ptt_vk: u32,
    pub ptt_key_label: String,
    pub ptt_release_ms: f32,
    /// Optional Push-to-Mute virtual-key code (0 = disabled)
    pub ptm_vk: u32,
    pub ptm_key_label: String,
    /// Voice Activity threshold in dB (-60.0 .. 0.0)
    pub threshold_db: f32,
    pub gate_hold_ms: f32,
    pub gate_release_ms: f32,
    /// Pre-DSP input gain in dB (UI range -12 .. +18, DSP clamped -18 .. +24)
    pub gain_db: f32,
    /// 80 Hz High-Pass Filter
    pub hpf_enabled: bool,
    /// 3-Band EQ (-12 .. +12 dB)
    pub eq_enabled: bool,
    pub eq_low_db: f32,
    pub eq_mid_db: f32,
    pub eq_high_db: f32,
    /// Soft-Knee Compressor
    pub comp_enabled: bool,
    pub comp_threshold_db: f32,
    pub comp_ratio: f32,
    pub comp_makeup_db: f32,
    /// Peak Limiter
    pub limiter_enabled: bool,
    pub limiter_ceiling_db: f32,
    /// Optional Pure-Rust AI Noise Suppression (RNNoise 48 kHz, ~10ms frame)
    #[serde(default)]
    pub rnnoise_enabled: bool,
    /// 1-Click Voice Preset ID ("raw" | "broadcast" | "crisp" | "custom")
    #[serde(default = "default_voice_preset")]
    pub voice_preset: String,
}

fn default_voice_preset() -> String {
    "broadcast".to_string()
}

impl MicDspConfig {
    /// Apply a 1-click streamer voice preset while preserving input mode / hotkeys / RNNoise toggle.
    pub fn apply_voice_preset(&mut self, preset: &str) {
        match preset {
            "raw" => {
                self.voice_preset = "raw".to_string();
                self.hpf_enabled = true;
                self.eq_enabled = false;
                self.eq_low_db = 0.0;
                self.eq_mid_db = 0.0;
                self.eq_high_db = 0.0;
                self.comp_enabled = false;
                self.limiter_enabled = true;
                self.limiter_ceiling_db = -1.5;
            }
            "broadcast" => {
                self.voice_preset = "broadcast".to_string();
                self.hpf_enabled = true;
                self.eq_enabled = true;
                self.eq_low_db = 3.0;
                self.eq_mid_db = -1.5;
                self.eq_high_db = 2.0;
                self.comp_enabled = true;
                self.comp_threshold_db = -18.0;
                self.comp_ratio = 3.0;
                self.comp_makeup_db = 2.5;
                self.limiter_enabled = true;
                self.limiter_ceiling_db = -1.5;
            }
            "crisp" => {
                self.voice_preset = "crisp".to_string();
                self.hpf_enabled = true;
                self.eq_enabled = true;
                self.eq_low_db = -1.5;
                self.eq_mid_db = 2.0;
                self.eq_high_db = 3.5;
                self.comp_enabled = true;
                self.comp_threshold_db = -20.0;
                self.comp_ratio = 3.5;
                self.comp_makeup_db = 3.0;
                self.limiter_enabled = true;
                self.limiter_ceiling_db = -1.5;
            }
            _ => {
                self.voice_preset = "custom".to_string();
            }
        }
    }
}

impl Default for MicDspConfig {
    fn default() -> Self {
        let mut cfg = Self {
            input_mode: MicInputMode::VoiceActivity,
            ptt_vk: 0x4E, // 'N'
            ptt_key_label: "N".to_string(),
            ptt_release_ms: 180.0,
            ptm_vk: 0,
            ptm_key_label: String::new(),
            threshold_db: -38.0,
            gate_hold_ms: 180.0,
            gate_release_ms: 160.0,
            gain_db: 0.0,
            hpf_enabled: true,
            eq_enabled: true,
            eq_low_db: 3.0,
            eq_mid_db: -1.5,
            eq_high_db: 2.0,
            comp_enabled: true,
            comp_threshold_db: -18.0,
            comp_ratio: 3.0,
            comp_makeup_db: 2.5,
            limiter_enabled: true,
            limiter_ceiling_db: -1.5,
            rnnoise_enabled: false,
            voice_preset: default_voice_preset(),
        };
        cfg.apply_voice_preset("broadcast");
        cfg
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuckTarget {
    GameOnly,
    GameAndChat,
    ChatOnly,
    MusicOnly,
    GameAndMusic,
    ChatAndMusic,
    All,
}

impl DuckTarget {
    pub fn gains(self, duck: f32) -> [f32; 3] {
        let channels = match self {
            Self::GameOnly => [true, false, false],
            Self::GameAndChat => [true, true, false],
            Self::ChatOnly => [false, true, false],
            Self::MusicOnly => [false, false, true],
            Self::GameAndMusic => [true, false, true],
            Self::ChatAndMusic => [false, true, true],
            Self::All => [true, true, true],
        };
        channels.map(|selected| if selected { duck } else { 1.0 })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoDuckConfig {
    pub enabled: bool, // Default OFF per user requirement
    pub target: DuckTarget,
    pub amount_db: f32,   // e.g. -6.0 dB
    pub attack_ms: f32,   // e.g. 25 ms
    pub release_ms: f32,  // e.g. 380 ms
}

impl Default for AutoDuckConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            target: DuckTarget::GameOnly,
            amount_db: -6.0,
            attack_ms: 25.0,
            release_ms: 380.0,
        }
    }
}

#[derive(Clone, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            ..Default::default()
        }
    }

    fn set_highpass(&mut self, sr: f32, freq: f32, q: f32) {
        let w0 = 2.0 * PI * freq / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 + cos_w0) * 0.5) / a0;
        self.b1 = -(1.0 + cos_w0) / a0;
        self.b2 = ((1.0 + cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn set_low_shelf(&mut self, sr: f32, freq: f32, gain_db: f32) {
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / 2.0 * ((a + 1.0 / a) * (1.0 / 0.9 - 1.0) + 2.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (-2.0 * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    fn set_peak(&mut self, sr: f32, freq: f32, q: f32, gain_db: f32) {
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sr;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    fn set_high_shelf(&mut self, sr: f32, freq: f32, gain_db: f32) {
        let a = 10.0f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / 2.0 * ((a + 1.0 / a) * (1.0 / 0.9 - 1.0) + 2.0).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    #[inline]
    fn reset_state(&mut self) {
        self.z1 = 0.0;
        self.z2 = 0.0;
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let inp = if x.is_finite() { x } else { 0.0 };
        let y = self.b0 * inp + self.z1;
        let mut z1 = self.b1 * inp - self.a1 * y + self.z2;
        let mut z2 = self.b2 * inp - self.a2 * y;
        if !z1.is_finite() || z1.abs() < 1e-20 {
            z1 = 0.0;
        }
        if !z2.is_finite() || z2.abs() < 1e-20 {
            z2 = 0.0;
        }
        self.z1 = z1;
        self.z2 = z2;
        if y.is_finite() { y } else { 0.0 }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct MicTelemetry {
    /// Pre-gate raw input level in dB (-60..0) — powers the live Input Threshold bar
    pub input_db: f32,
    /// Post-DSP output peak [0..1] — powers the Mic Bus VU meter
    pub output_peak: f32,
    /// True when mic audio is actively transmitting (PTT pressed or VAD open & not muted)
    pub gate_open: bool,
    /// Compressor gain reduction in dB (0..-24)
    pub comp_gr_db: f32,
}

pub struct MicDspProcessor {
    sr: f32,
    hpf: Biquad,
    eq_low: Biquad,
    eq_mid: Biquad,
    eq_high: Biquad,
    last_eq: (f32, f32, f32),
    gate_gain: f32,
    gate_hold_samples: u32,
    ptt_hold_samples: u32,
    comp_env: f32,
    lim_env: f32,
    hpf_was_enabled: bool,
    eq_was_enabled: bool,
    rnnoise: Option<Box<DenoiseState<'static>>>,
    rn_in: Vec<f32>,
    rn_out: VecDeque<f32>,
    rn_was_enabled: bool,
}

impl MicDspProcessor {
    pub fn new(sample_rate: u32) -> Self {
        let sr = (sample_rate as f32).max(8000.0);
        let mut hpf = Biquad::identity();
        hpf.set_highpass(sr, 80.0, 0.7071);
        Self {
            sr,
            hpf,
            eq_low: Biquad::identity(),
            eq_mid: Biquad::identity(),
            eq_high: Biquad::identity(),
            last_eq: (0.0, 0.0, 0.0),
            gate_gain: 0.0,
            gate_hold_samples: 0,
            ptt_hold_samples: 0,
            comp_env: 0.0,
            lim_env: 1.0,
            hpf_was_enabled: false,
            eq_was_enabled: false,
            // Lazy allocation: zero neural-net RAM/init cost when RNNoise is disabled!
            rnnoise: None,
            rn_in: Vec::new(),
            rn_out: VecDeque::new(),
            rn_was_enabled: false,
        }
    }

    /// Clear all buffered audio/filter/RNNoise GRU state so pre-mute speech can never leak on unmute.
    pub fn reset_privacy_state(&mut self) {
        self.gate_hold_samples = 0;
        self.ptt_hold_samples = 0;
        self.gate_gain = 0.0;
        self.comp_env = 0.0;
        self.lim_env = 1.0;
        self.hpf.reset_state();
        self.eq_low.reset_state();
        self.eq_mid.reset_state();
        self.eq_high.reset_state();
        self.rn_in.clear();
        self.rn_out.clear();
        self.rnnoise = None;
        self.rn_was_enabled = false;
    }

    fn apply_rnnoise_in_place(&mut self, samples: &mut [f32]) {
        const FS: usize = DenoiseState::FRAME_SIZE; // 480 samples (10 ms @ 48 kHz)
        let rn = self.rnnoise.get_or_insert_with(|| {
            self.rn_in.reserve(FS * 2);
            self.rn_out.reserve(FS * 2);
            DenoiseState::with_model(shared_rnn_model())
        });
        // Scale [-1.0..1.0] -> i16 range [-32768..32767] required by RNNoise
        for &s in samples.iter() {
            let safe = if s.is_finite() { s } else { 0.0 };
            self.rn_in.push((safe * 32767.0).clamp(-32768.0, 32767.0));
        }
        let mut out_chunk = [0.0f32; FS];
        while self.rn_in.len() >= FS {
            let _vad = rn.process_frame(&mut out_chunk, &self.rn_in[..FS]);
            self.rn_in.drain(..FS);
            for &y in &out_chunk {
                let sy = if y.is_finite() { y / 32767.0 } else { 0.0 };
                self.rn_out.push_back(sy.clamp(-1.0, 1.0));
            }
        }
        for s in samples.iter_mut() {
            *s = self.rn_out.pop_front().unwrap_or(0.0);
        }
    }

    pub fn rnnoise_delay_samples(&self) -> usize {
        self.rn_out.len()
    }

    pub fn rnnoise_delay_ms(&self) -> f32 {
        (self.rn_out.len() as f32 * 1000.0) / (self.sr.max(1.0))
    }

    fn sync_eq(&mut self, low: f32, mid: f32, high: f32) {
        let low = sanitize_clamp(low, -12.0, 12.0, 0.0);
        let mid = sanitize_clamp(mid, -12.0, 12.0, 0.0);
        let high = sanitize_clamp(high, -12.0, 12.0, 0.0);
        if (low - self.last_eq.0).abs() > 0.05 {
            self.eq_low.set_low_shelf(self.sr, 120.0, low);
            self.last_eq.0 = low;
        }
        if (mid - self.last_eq.1).abs() > 0.05 {
            self.eq_mid.set_peak(self.sr, 1200.0, 1.0, mid);
            self.last_eq.1 = mid;
        }
        if (high - self.last_eq.2).abs() > 0.05 {
            self.eq_high.set_high_shelf(self.sr, 6500.0, high);
            self.last_eq.2 = high;
        }
    }

    /// Process one frame in-place.
    pub fn process_frame(
        &mut self,
        samples: &mut [f32],
        cfg: &MicDspConfig,
        bus_gain: f32,
        muted: bool,
        ptt_down: bool,
        ptm_down: bool,
    ) -> MicTelemetry {
        let bus_gain = sanitize_clamp(bus_gain, 0.0, 4.0, 1.0);
        let frame_len = samples.len() as u32;

        // Zero-FLOP, zero-leak fast-path when muted, PTM held, or PTT idle!
        if muted || ptm_down {
            if self.rn_was_enabled
                || self.gate_gain > 0.0
                || self.gate_hold_samples > 0
                || self.ptt_hold_samples > 0
            {
                self.reset_privacy_state();
            }
            samples.fill(0.0);
            return MicTelemetry {
                input_db: -60.0,
                output_peak: 0.0,
                gate_open: false,
                comp_gr_db: 0.0,
            };
        }
        if cfg.input_mode == MicInputMode::PushToTalk
            && !ptt_down
            && self.ptt_hold_samples == 0
            && self.gate_gain < 1e-4
        {
            if self.rn_was_enabled || self.gate_gain > 0.0 {
                self.reset_privacy_state();
            }
            samples.fill(0.0);
            return MicTelemetry {
                input_db: -60.0,
                output_peak: 0.0,
                gate_open: false,
                comp_gr_db: 0.0,
            };
        }

        if cfg.hpf_enabled != self.hpf_was_enabled {
            self.hpf.reset_state();
            self.hpf_was_enabled = cfg.hpf_enabled;
        }
        if cfg.eq_enabled != self.eq_was_enabled {
            self.eq_low.reset_state();
            self.eq_mid.reset_state();
            self.eq_high.reset_state();
            self.eq_was_enabled = cfg.eq_enabled;
        }

        self.sync_eq(cfg.eq_low_db, cfg.eq_mid_db, cfg.eq_high_db);
        let pre_gain = db_to_linear(sanitize_clamp(cfg.gain_db, -18.0, 24.0, 0.0));
        let comp_thresh = db_to_linear(sanitize_clamp(cfg.comp_threshold_db, -40.0, -2.0, -18.0));
        let comp_ratio = sanitize_clamp(cfg.comp_ratio, 1.0, 12.0, 3.0);
        let comp_makeup = db_to_linear(sanitize_clamp(cfg.comp_makeup_db, -6.0, 18.0, 0.0));
        let lim_ceil = db_to_linear(sanitize_clamp(cfg.limiter_ceiling_db, -12.0, -0.1, -1.5));

        let gate_att = (-1.0 / (0.005 * self.sr)).exp(); // 5 ms smooth click-free attack
        let gate_rel_ms = sanitize_clamp(cfg.gate_release_ms, 20.0, 800.0, 160.0);
        let gate_rel = (-1.0 / ((gate_rel_ms / 1000.0) * self.sr)).exp();
        let comp_att = (-1.0 / (0.006 * self.sr)).exp();
        let comp_rel = (-1.0 / (0.075 * self.sr)).exp();
        let lim_rel = (-1.0 / (0.025 * self.sr)).exp();

        // Apply pre-gain + HPF first, then optional RNNoise AI suppression before measuring VAD peak
        for s in samples.iter_mut() {
            let safe = if s.is_finite() { *s } else { 0.0 };
            let mut x = safe * pre_gain;
            if cfg.hpf_enabled {
                x = self.hpf.process(x);
            }
            *s = x;
        }

        if cfg.rnnoise_enabled {
            if !self.rn_was_enabled {
                self.rn_in.clear();
                self.rn_out.clear();
                self.rn_was_enabled = true;
            }
            self.apply_rnnoise_in_place(samples);
        } else if self.rn_was_enabled {
            self.rn_in.clear();
            self.rn_out.clear();
            self.rnnoise = None;
            self.rn_was_enabled = false;
        }

        // Measure pre-gate frame peak after input gain + HPF (+ RNNoise if enabled)
        let mut pre_peak = 0.0f32;
        for &x in samples.iter() {
            if x.is_finite() && x.abs() > pre_peak {
                pre_peak = x.abs();
            }
        }
        let input_db = linear_to_db(pre_peak);

        // Determine gate target based on selected MicInputMode
        let should_open = match cfg.input_mode {
            MicInputMode::AlwaysOpen => true,
            MicInputMode::PushToTalk => {
                if ptt_down {
                    self.ptt_hold_samples =
                        ((sanitize_clamp(cfg.ptt_release_ms, 0.0, 600.0, 180.0) / 1000.0) * self.sr) as u32;
                    true
                } else if self.ptt_hold_samples > 0 {
                    self.ptt_hold_samples = self.ptt_hold_samples.saturating_sub(frame_len);
                    true
                } else {
                    false
                }
            }
            MicInputMode::VoiceActivity => {
                // 3 dB hysteresis prevents chatter around threshold boundary
                let open_th = sanitize_clamp(cfg.threshold_db, -60.0, 0.0, -38.0);
                let close_th = (open_th - 3.0).max(-60.0);
                if input_db >= open_th {
                    self.gate_hold_samples =
                        ((sanitize_clamp(cfg.gate_hold_ms, 20.0, 800.0, 180.0) / 1000.0) * self.sr) as u32;
                    true
                } else if self.gate_hold_samples > 0 {
                    self.gate_hold_samples = self.gate_hold_samples.saturating_sub(frame_len);
                    true
                } else {
                    input_db >= close_th && self.gate_gain > 0.5
                }
            }
        };

        let mut out_peak = 0.0f32;
        let mut max_gr_db = 0.0f32;

        for s in samples.iter_mut() {
            let mut x = if s.is_finite() { *s } else { 0.0 };

            // Smooth gate / PTT envelope (prevents pops/clicks)
            let target_g = if should_open { 1.0 } else { 0.0 };
            let coeff = if target_g > self.gate_gain { gate_att } else { gate_rel };
            self.gate_gain = coeff * self.gate_gain + (1.0 - coeff) * target_g;
            if !self.gate_gain.is_finite() || self.gate_gain < 1e-5 {
                self.gate_gain = 0.0;
                self.comp_env = 0.0;
                self.lim_env = 1.0;
                *s = 0.0;
                continue;
            }
            x *= self.gate_gain;

            // 3-Band EQ
            if cfg.eq_enabled {
                x = self.eq_low.process(x);
                x = self.eq_mid.process(x);
                x = self.eq_high.process(x);
            }

            // Compressor
            if cfg.comp_enabled {
                let abs_x = x.abs();
                let c_coeff = if abs_x > self.comp_env { comp_att } else { comp_rel };
                self.comp_env = c_coeff * self.comp_env + (1.0 - c_coeff) * abs_x;
                if !self.comp_env.is_finite() {
                    self.comp_env = 0.0;
                }
                if self.comp_env > comp_thresh && comp_thresh > 1e-6 && comp_ratio > 1.01 {
                    let over_db = 20.0 * (self.comp_env / comp_thresh).log10();
                    let gr_db = over_db * (1.0 - 1.0 / comp_ratio);
                    if gr_db.is_finite() && gr_db > max_gr_db {
                        max_gr_db = gr_db;
                    }
                    x *= db_to_linear(-gr_db);
                }
                x *= comp_makeup;
            }

            // Apply Mic Bus Fader Gain
            x *= bus_gain;

            // Peak Limiter (sample-rate-aware release)
            if cfg.limiter_enabled {
                let abs_x = x.abs();
                let needed = if abs_x > lim_ceil && abs_x > 1e-6 {
                    lim_ceil / abs_x
                } else {
                    1.0
                };
                if needed < self.lim_env {
                    self.lim_env = needed;
                } else {
                    self.lim_env = self.lim_env * lim_rel + (1.0 - lim_rel);
                }
                if !self.lim_env.is_finite() {
                    self.lim_env = 1.0;
                }
                x *= self.lim_env;
            }

            x = if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 };
            if x.abs() > out_peak {
                out_peak = x.abs();
            }
            *s = x;
        }

        MicTelemetry {
            input_db,
            output_peak: out_peak,
            gate_open: should_open && self.gate_gain > 0.15,
            comp_gr_db: -max_gr_db,
        }
    }
}

/// Smooth Auto-Ducking sidechain envelope (default OFF).
pub struct AutoDucker {
    current_gain: f32,
}

impl AutoDucker {
    pub fn new() -> Self {
        Self { current_gain: 1.0 }
    }

    /// Compute the ducking multiplier for a 5 ms frame based on whether the mic is active.
    pub fn step_5ms(&mut self, cfg: &AutoDuckConfig, mic_active: bool) -> f32 {
        self.step_ms(cfg, mic_active, 5.0)
    }

    /// Compute the ducking multiplier for a frame of duration `dt_ms` (e.g. 5, 10, or 20 ms).
    pub fn step_ms(&mut self, cfg: &AutoDuckConfig, mic_active: bool, dt_ms: f32) -> f32 {
        if !self.current_gain.is_finite() {
            self.current_gain = 1.0;
        }
        let target = if cfg.enabled && mic_active {
            db_to_linear(sanitize_clamp(cfg.amount_db, -24.0, 0.0, -6.0))
        } else {
            1.0
        };
        let dt = sanitize_clamp(dt_ms, 1.0, 50.0, 5.0) / 1000.0;
        let tau = if target < self.current_gain {
            sanitize_clamp(cfg.attack_ms, 5.0, 200.0, 25.0) / 1000.0
        } else {
            sanitize_clamp(cfg.release_ms, 50.0, 1500.0, 380.0) / 1000.0
        };
        let alpha = (-dt / tau).exp();
        self.current_gain = alpha * self.current_gain + (1.0 - alpha) * target;
        if !self.current_gain.is_finite() {
            self.current_gain = 1.0;
        }
        self.current_gain
    }
}

/// Subtle local-only headphone audio cues (excluded from OBS Game Bus).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CueKind {
    MicMuted,
    MicUnmuted,
    CamMuted,
    CamUnmuted,
    PttDown,
    PttUp,
}

/// Pure-Rust 48 kHz sine/envelope cue synthesizer (zero external audio assets).
pub fn synthesize_cue_48k(kind: CueKind, volume_pct: f32) -> Vec<f32> {
    let gain = (volume_pct.clamp(0.0, 100.0) / 100.0) * 0.22;
    if gain <= 0.0005 {
        return Vec::new();
    }
    let sr = 48_000.0f32;
    let push_tone = |out: &mut Vec<f32>, freq_hz: f32, dur_ms: f32, amp: f32| {
        let n = ((dur_ms / 1000.0) * sr) as usize;
        for i in 0..n {
            let t = i as f32 / sr;
            // Smooth Hann window prevents clicks/pops in headphones
            let env = 0.5 * (1.0 - (2.0 * PI * i as f32 / n.max(1) as f32).cos());
            out.push((2.0 * PI * freq_hz * t).sin() * env * amp);
        }
    };
    let push_gap = |out: &mut Vec<f32>, dur_ms: f32| {
        let n = ((dur_ms / 1000.0) * sr) as usize;
        out.resize(out.len() + n, 0.0);
    };

    let mut out = Vec::with_capacity(8192);
    match kind {
        CueKind::MicMuted => {
            push_tone(&mut out, 660.0, 52.0, gain);
            push_gap(&mut out, 16.0);
            push_tone(&mut out, 440.0, 72.0, gain);
        }
        CueKind::MicUnmuted => {
            push_tone(&mut out, 440.0, 52.0, gain);
            push_gap(&mut out, 16.0);
            push_tone(&mut out, 660.0, 72.0, gain);
        }
        CueKind::CamMuted => {
            push_tone(&mut out, 523.25, 55.0, gain * 0.95);
            push_gap(&mut out, 18.0);
            push_tone(&mut out, 349.23, 75.0, gain * 0.95);
        }
        CueKind::CamUnmuted => {
            push_tone(&mut out, 349.23, 55.0, gain * 0.95);
            push_gap(&mut out, 18.0);
            push_tone(&mut out, 523.25, 75.0, gain * 0.95);
        }
        CueKind::PttDown => {
            push_tone(&mut out, 880.0, 18.0, gain * 0.65);
        }
        CueKind::PttUp => {
            push_tone(&mut out, 620.0, 18.0, gain * 0.55);
        }
    }
    out
}

/// Phase 2.2C: Ultra-lightweight PI-controlled Asynchronous Sample Rate Converter (ASRC)
/// for eliminating quartz clock drift between Gaming PC and Streaming PC across 8+ hr streams.
///
/// - Deadband around target jitter fill keeps steady matched clocks at exact `1.000000x` (zero resampling).
/// - Clamped to `+/- 2000 ppm` (`+/- 0.2%`, ~0.03 semitone — completely inaudible).
/// - Zero per-frame heap allocations; reuses caller's `out` buffer.
pub struct ClockDriftAsrc {
    prev_sample: [i16; 2],
    has_prev: bool,
    phase: f64,
    err_smooth: f64,
    integrator: f64,
    ratio: f64,
    drift_corrections: u64,
    resampled_frames: u64,
}

impl Default for ClockDriftAsrc {
    fn default() -> Self {
        Self::new()
    }
}

impl ClockDriftAsrc {
    pub fn new() -> Self {
        Self {
            prev_sample: [0; 2],
            has_prev: false,
            phase: 0.0,
            err_smooth: 0.0,
            integrator: 0.0,
            ratio: 1.0,
            drift_corrections: 0,
            resampled_frames: 0,
        }
    }

    pub fn reset(&mut self) {
        self.prev_sample = [0; 2];
        self.has_prev = false;
        self.phase = 0.0;
        self.err_smooth = 0.0;
        self.integrator = 0.0;
        self.ratio = 1.0;
    }

    /// Current applied rate adjustment in parts-per-million (`+ppm` = consuming input slightly faster).
    #[inline]
    pub fn ratio_ppm(&self) -> i32 {
        ((self.ratio - 1.0) * 1_000_000.0).round() as i32
    }

    #[inline]
    pub fn stats(&self) -> (i32, u64, u64) {
        (self.ratio_ppm(), self.drift_corrections, self.resampled_frames)
    }

    /// Process one interleaved `i16` PCM chunk (`mono` or `stereo`) into `out`,
    /// returning the adjusted frame count written to `out`.
    pub fn process_i16(
        &mut self,
        input: &[u8],
        channels: u8,
        buffered_frames: u32,
        target_frames: u32,
        out: &mut Vec<u8>,
    ) -> usize {
        self.process_i16_f32(input, channels, buffered_frames as f32, target_frames as f32, out)
    }

    /// Smooth fractional-frame ASRC variant to avoid integer quantization jumps on Wi-Fi bursts.
    pub fn process_i16_f32(
        &mut self,
        input: &[u8],
        channels: u8,
        buffered_frames: f32,
        target_frames: f32,
        out: &mut Vec<u8>,
    ) -> usize {
        let ch = if channels == 1 { 1usize } else { 2usize };
        let bpf = ch * 2;
        let in_frames = input.len() / bpf;
        if in_frames == 0 {
            out.clear();
            return 0;
        }

        // Smooth jitter fill error (positive = buffer growing / Gaming PC clock faster -> speed up consumption).
        let raw_err = (buffered_frames - target_frames) as f64;
        self.err_smooth = self.err_smooth * 0.985 + raw_err * 0.015;

        // Deadband +/- 0.45 frame keeps matched clocks untouched at exact 1.000000x
        // and gently relaxes residual integrator back to zero without snapping phase.
        if self.err_smooth.abs() <= 0.45 {
            self.integrator *= 0.995;
            if self.integrator.abs() < 1e-6 && self.phase.abs() < 1e-6 {
                self.integrator = 0.0;
                self.ratio = 1.0;
                self.phase = 0.0;
                let last_off = (in_frames - 1) * bpf;
                for c in 0..ch {
                    self.prev_sample[c] =
                        i16::from_le_bytes([input[last_off + c * 2], input[last_off + c * 2 + 1]]);
                }
                self.has_prev = true;
                out.clear();
                out.extend_from_slice(&input[..in_frames * bpf]);
                return in_frames;
            }
        }

        // PI controller (gentle, click-free): step clamped to +/- 2000 ppm.
        const KP: f64 = 0.000_25;
        const KI: f64 = 0.000_002;
        const MAX_DRIFT: f64 = 0.002;
        if self.err_smooth.abs() > 0.45 {
            self.integrator = (self.integrator + self.err_smooth * KI).clamp(-MAX_DRIFT, MAX_DRIFT);
        }
        let step = (1.0 + self.err_smooth * KP + self.integrator).clamp(1.0 - MAX_DRIFT, 1.0 + MAX_DRIFT);
        self.ratio = step;
        if (step - 1.0).abs() > 1e-6 {
            self.drift_corrections += 1;
        }

        let read_s = |idx: isize, c: usize| -> f32 {
            if idx < 0 && self.has_prev {
                return self.prev_sample[c] as f32;
            }
            let ui = idx.max(0).min(in_frames as isize - 1) as usize;
            let off = ui * bpf + c * 2;
            i16::from_le_bytes([input[off], input[off + 1]]) as f32
        };

        out.clear();
        let est_out = ((in_frames as f64) / step).ceil() as usize + 2;
        if out.capacity() < est_out * bpf {
            out.reserve(est_out * bpf - out.capacity());
        }

        let mut out_frames = 0usize;
        let max_pos = in_frames as f64;
        while self.phase < max_pos {
            // Interpolate continuously across the previous frame's tail when `has_prev` is set.
            let pos_shifted = if self.has_prev { self.phase - 1.0 } else { self.phase };
            let i0 = pos_shifted.floor() as isize;
            let frac = (pos_shifted - i0 as f64) as f32;
            for c in 0..ch {
                let s0 = read_s(i0, c);
                let s1 = read_s(i0 + 1, c);
                let sample = (s0 + (s1 - s0) * frac).round().clamp(-32768.0, 32767.0) as i16;
                out.extend_from_slice(&sample.to_le_bytes());
            }
            out_frames += 1;
            self.phase += step;
        }
        self.phase -= max_pos;
        if self.phase < 0.0 {
            self.phase = 0.0;
        }

        let last_off = (in_frames - 1) * bpf;
        for c in 0..ch {
            self.prev_sample[c] =
                i16::from_le_bytes([input[last_off + c * 2], input[last_off + c * 2 + 1]]);
        }
        self.has_prev = true;
        self.resampled_frames += out_frames as u64;
        out_frames
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duck_targets_do_not_attenuate_unselected_channels() {
        for (target, expected) in [
            (DuckTarget::GameOnly, [0.3, 1.0, 1.0]),
            (DuckTarget::ChatOnly, [1.0, 0.3, 1.0]),
            (DuckTarget::MusicOnly, [1.0, 1.0, 0.3]),
            (DuckTarget::GameAndChat, [0.3, 0.3, 1.0]),
            (DuckTarget::GameAndMusic, [0.3, 1.0, 0.3]),
            (DuckTarget::ChatAndMusic, [1.0, 0.3, 0.3]),
            (DuckTarget::All, [0.3, 0.3, 0.3]),
        ] { assert_eq!(target.gains(0.3), expected); assert_eq!(target.gains(1.0), [1.0; 3]); }
    }

    #[test]
    fn test_logarithmic_fader_curve() {
        assert_eq!(fader_pct_to_gain(0.0), 0.0);
        assert!((fader_pct_to_gain(50.0) - 0.25).abs() < 1e-5);
        assert!((fader_pct_to_gain(100.0) - 1.0).abs() < 1e-5);
        assert!((fader_pct_to_gain(200.0) - 2.0).abs() < 1e-5);
        assert!((db_to_fader_pct(0.0) - 100.0).abs() < 0.2);
    }

    #[test]
    fn test_ptt_and_threshold_and_limiter() {
        let mut dsp = MicDspProcessor::new(48000);
        let mut cfg = MicDspConfig::default();
        cfg.input_mode = MicInputMode::PushToTalk;
        cfg.ptt_release_ms = 20.0;

        // Key NOT pressed -> silence
        let mut buf = vec![0.4f32; 240];
        let t1 = dsp.process_frame(&mut buf, &cfg, 1.0, false, false, false);
        assert!(!t1.gate_open);
        assert!(t1.output_peak < 0.02);

        // Key pressed -> opens cleanly and clamps under limiter ceiling
        let mut loud = vec![0.95f32; 240];
        let t2 = dsp.process_frame(&mut loud, &cfg, 1.5, false, true, false);
        assert!(t2.gate_open);
        assert!(t2.output_peak <= db_to_linear(cfg.limiter_ceiling_db) + 0.02);
    }

    #[test]
    fn test_auto_ducking_off_by_default() {
        let mut ducker = AutoDucker::new();
        let mut cfg = AutoDuckConfig::default();
        assert!(!cfg.enabled);
        assert!((ducker.step_5ms(&cfg, true) - 1.0).abs() < 1e-4);

        cfg.enabled = true;
        cfg.amount_db = -6.0;
        let mut g = 1.0;
        for _ in 0..30 {
            g = ducker.step_5ms(&cfg, true);
        }
        assert!(g < 0.6 && g > 0.45);
    }

    #[test]
    fn test_rnnoise_and_voice_presets_and_cues() {
        let mut cfg = MicDspConfig::default();
        cfg.apply_voice_preset("broadcast");
        assert!(cfg.eq_enabled && cfg.comp_enabled);
        cfg.apply_voice_preset("crisp");
        assert!(cfg.eq_enabled && cfg.eq_high_db > 2.0);
        cfg.apply_voice_preset("raw");
        assert!(!cfg.eq_enabled && !cfg.comp_enabled);

        // 1. Verify true 0-sample bypass latency when RNNoise is OFF
        cfg.input_mode = MicInputMode::AlwaysOpen;
        cfg.rnnoise_enabled = false;
        cfg.hpf_enabled = false;
        cfg.limiter_enabled = false;
        let mut dsp_bypass = MicDspProcessor::new(48000);
        // Warm up gate open
        let mut warm = vec![0.1f32; 240];
        for _ in 0..5 {
            dsp_bypass.process_frame(&mut warm, &cfg, 1.0, false, false, false);
        }
        let mut impulse = vec![0.0f32; 240];
        impulse[0] = 0.5;
        dsp_bypass.process_frame(&mut impulse, &cfg, 1.0, false, false, false);
        assert!(impulse[0] > 0.45, "Expected 0-sample latency impulse, got {}", impulse[0]);

        // 2. Verify RNNoise actually suppresses steady broadband fan/hiss noise
        cfg.rnnoise_enabled = true;
        let mut dsp = MicDspProcessor::new(48000);
        let mut seed: u32 = 0x1234_5678;
        let mut out_rms_acc = 0.0f32;
        let mut in_rms_acc = 0.0f32;
        for iter in 0..80 {
            let mut frame = vec![0.0f32; 240];
            for s in &mut frame {
                // Deterministic LCG white noise (~-28 dB) simulating steady fan hiss
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let n = ((seed >> 8) as f32 / 16777216.0) * 2.0 - 1.0;
                *s = n * 0.04;
            }
            if iter >= 50 {
                in_rms_acc += frame.iter().map(|x| x * x).sum::<f32>();
            }
            let telem = dsp.process_frame(&mut frame, &cfg, 1.0, false, false, false);
            assert!(telem.input_db.is_finite());
            assert!(frame.iter().all(|s| s.is_finite()));
            if iter >= 50 {
                out_rms_acc += frame.iter().map(|x| x * x).sum::<f32>();
            }
        }
        assert!(
            out_rms_acc < in_rms_acc * 0.35,
            "Expected RNNoise to attenuate steady hiss (in={in_rms_acc}, out={out_rms_acc})"
        );

        // 3. Verify all 6 cue waveforms are finite, non-empty, and click-free
        for kind in [
            CueKind::MicMuted,
            CueKind::MicUnmuted,
            CueKind::CamMuted,
            CueKind::CamUnmuted,
            CueKind::PttDown,
            CueKind::PttUp,
        ] {
            let cue = synthesize_cue_48k(kind, 50.0);
            assert!(cue.len() >= 800, "Cue {:?} too short", kind);
            assert!(cue.iter().all(|s| s.is_finite() && s.abs() <= 0.25));
            assert!(cue[0].abs() < 0.01 && cue[cue.len() - 1].abs() < 0.01);
        }
    }

    #[test]
    fn clock_drift_asrc_locks_across_extended_drift() {
        for ppm in [150.0f64, -150.0f64] {
            let mut asrc = ClockDriftAsrc::new();
            let target_frames_u32 = 2u32; // 2 frames = 20 ms target buffer
            let mut buf_frames = 2.0f64;
            let frame_len = 480usize; // 10 ms @ 48 kHz stereo
            let mut input = vec![0u8; frame_len * 4];
            let mut phase = 0.0f64;
            let mut out = Vec::with_capacity(frame_len * 4 + 32);
            let mut max_err_ms = 0.0f64;

            // 15,000 chunks (150 s real time at +/-150 ppm = 22.5 ms raw drift without ASRC!)
            for step in 0..15_000 {
                for i in 0..frame_len {
                    let s = ((phase * 2.0 * std::f64::consts::PI).sin() * 12000.0) as i16;
                    let b = s.to_le_bytes();
                    let off = i * 4;
                    input[off] = b[0];
                    input[off + 1] = b[1];
                    input[off + 2] = b[0];
                    input[off + 3] = b[1];
                    phase += 440.0 / 48_000.0;
                    if phase >= 1.0 {
                        phase -= 1.0;
                    }
                }
                buf_frames += ppm / 1_000_000.0;
                let observed = buf_frames.round().max(0.0) as u32;
                let out_n = asrc.process_i16(&input, 2, observed, target_frames_u32, &mut out);
                assert!(out_n > 0);
                // Larger output means we consumed slower; adjust simulated fill accordingly.
                buf_frames += (out_n as f64 - frame_len as f64) / frame_len as f64;
                if step > 4000 {
                    let err_ms = (buf_frames - target_frames_u32 as f64).abs() * 10.0;
                    if err_ms > max_err_ms {
                        max_err_ms = err_ms;
                    }
                }
            }
            let (final_ppm, corrections, _) = asrc.stats();
            assert!(corrections > 1000, "Expected active drift corrections for ppm={ppm}");
            assert!(
                max_err_ms < 8.0,
                "Drift exceeded bound for ppm={ppm}: max_err_ms={max_err_ms:.3}, final_ppm={final_ppm}"
            );
            if ppm > 0.0 {
                assert!(final_ppm >= 0, "Expected >=0 ppm correction, got {final_ppm}");
            } else {
                assert!(final_ppm <= 0, "Expected <=0 ppm correction, got {final_ppm}");
            }
        }

        // Steady clock inside deadband stays exact 1.000000x passthrough.
        let mut clean = ClockDriftAsrc::new();
        let src = vec![0x11u8; 480 * 4];
        let mut dst = Vec::new();
        let n = clean.process_i16(&src, 2, 2, 2, &mut dst);
        assert_eq!(n, 480);
        assert_eq!(clean.ratio_ppm(), 0);
        assert_eq!(dst, src);
    }

    #[test]
    fn test_rnnoise_shared_model_reset_and_delay_ms() {
        assert_eq!(rnnoise_delay_ms(5, false), 0);
        assert_eq!(rnnoise_delay_ms(5, true), 15);
        assert_eq!(rnnoise_delay_ms(10, true), 10);
        let mut dsp = MicDspProcessor::new(48_000);
        let mut cfg = MicDspConfig::default();
        cfg.rnnoise_enabled = true;
        cfg.input_mode = MicInputMode::AlwaysOpen;
        let mut buf = vec![0.1f32; 240];
        let _ = dsp.process_frame(&mut buf, &cfg, 1.0, false, false, false);
        dsp.reset_privacy_state();
        buf.fill(0.05);
        let _ = dsp.process_frame(&mut buf, &cfg, 1.0, false, false, false);
    }

    #[test]
    fn test_asrc_boundary_interpolation_smooth() {
        let mut asrc = ClockDriftAsrc::new();
        let mut frame1 = Vec::with_capacity(480 * 2);
        let mut frame2 = Vec::with_capacity(480 * 2);
        for i in 0..480i16 {
            let v1 = i * 20;
            let v2 = 9600 + i * 20;
            frame1.extend_from_slice(&v1.to_le_bytes());
            frame2.extend_from_slice(&v2.to_le_bytes());
        }
        let mut out = Vec::new();
        let _ = asrc.process_i16(&frame1, 1, 5, 2, &mut out);
        let n2 = asrc.process_i16(&frame2, 1, 5, 2, &mut out);
        assert!(n2 >= 475 && n2 <= 485);
        let first_s2 = i16::from_le_bytes([out[0], out[1]]);
        assert!((first_s2 - 9580).abs() < 80, "expected smooth boundary sample near 9580, got {first_s2}");
    }
}
