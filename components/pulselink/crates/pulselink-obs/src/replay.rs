//! Phase 0.8: Stream-side bounded RAM Replay buffer, pre-broadcast readiness check,
//! independent output privacy gates, Stream-First backpressure ladder, and Panic-safe macro runner.
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

pub const PRESET_REPLAY_SECS: &[u32] = &[15, 30, 60, 120, 300];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayConfig {
    pub enabled: bool,
    pub duration_secs: u32,
    pub max_ram_bytes: usize,
    pub min_disk_free_bytes: u64,
    /// Never auto-delete saved clips by default.
    pub auto_delete_old: bool,
}

impl Default for ReplayConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            duration_secs: 30,
            max_ram_bytes: 256 * 1024 * 1024, // 256 MiB RAM cap on streaming PC
            min_disk_free_bytes: 2 * 1024 * 1024 * 1024, // 2 GiB reserve
            auto_delete_old: false,
        }
    }
}

impl ReplayConfig {
    pub fn normalized_duration(&self) -> u32 {
        self.duration_secs.clamp(5, 600)
    }
}

#[derive(Debug, Clone)]
pub struct ReplayChunk {
    pub timestamp_ms: u64,
    pub privacy_muted: bool,
    pub mic_muted: bool,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReplaySaveResult {
    pub path: String,
    pub bytes_written: usize,
    pub duration_covered_ms: u64,
    pub partial: bool,
    pub chunks_saved: usize,
}

/// Phase 2.3: Vertical 9:16 Replay Clip metadata (TikTok / YouTube Shorts / Reels).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerticalClipMeta {
    pub id: String,
    pub title: String,
    pub source_path: String,
    pub duration_secs: u32,
    /// Horizontal center offset in [0.0, 1.0] (0.5 = center crop).
    pub crop_center_x: f32,
    pub privacy_clean: bool,
    pub created_unix_ms: u64,
}

impl VerticalClipMeta {
    /// Computes `(crop_x, crop_y, crop_w, crop_h)` for a 9:16 vertical export from `src_w x src_h`.
    pub fn compute_9x16_crop(&self, src_w: u32, src_h: u32) -> (u32, u32, u32, u32) {
        let crop_w = ((src_h.saturating_mul(9)) / 16).min(src_w).max(2) & !1;
        let max_x = src_w.saturating_sub(crop_w);
        let center = (self.crop_center_x.clamp(0.0, 1.0) * src_w as f32) as i64;
        let crop_x = (center - (crop_w as i64 / 2)).clamp(0, max_x as i64) as u32 & !1;
        (crop_x, 0, crop_w, src_h & !1)
    }
}

/// Bounded in-memory Replay Clip Wall metadata store (Streaming PC only, zero Gaming PC cost).
pub struct ClipWall {
    clips: VecDeque<VerticalClipMeta>,
    max_items: usize,
}

impl Default for ClipWall {
    fn default() -> Self {
        Self { clips: VecDeque::new(), max_items: 50 }
    }
}

impl ClipWall {
    pub fn push(&mut self, meta: VerticalClipMeta) {
        if !meta.privacy_clean {
            return; // Never expose privacy-tainted clips on Clip Wall.
        }
        if self.clips.len() >= self.max_items {
            self.clips.pop_front();
        }
        self.clips.push_back(meta);
    }

    pub fn list(&self) -> Vec<VerticalClipMeta> {
        self.clips.iter().cloned().collect()
    }
}

/// Zero-disk-I/O bounded RAM ring buffer. Writes to disk only on explicit `save_to_file`.
pub struct ReplayBuffer {
    cfg: ReplayConfig,
    used_bytes: usize,
    chunks: VecDeque<ReplayChunk>,
}

impl ReplayBuffer {
    pub fn new(cfg: ReplayConfig) -> Self {
        Self {
            cfg,
            used_bytes: 0,
            chunks: VecDeque::new(),
        }
    }

    pub fn push(&mut self, chunk: ReplayChunk) {
        if !self.cfg.enabled || chunk.data.is_empty() {
            return;
        }
        // Never retain privacy-muted frames inside Replay RAM.
        if chunk.privacy_muted {
            return;
        }
        let max_bytes = self.cfg.max_ram_bytes.max(1024);
        if chunk.data.len() > max_bytes {
            return;
        }
        let max_age_ms = (self.cfg.normalized_duration() as u64) * 1000;
        let newest_ts = chunk.timestamp_ms;
        self.used_bytes += chunk.data.len();
        self.chunks.push_back(chunk);

        while self.used_bytes > max_bytes {
            if let Some(old) = self.chunks.pop_front() {
                self.used_bytes = self.used_bytes.saturating_sub(old.data.len());
            } else {
                break;
            }
        }
        while let Some(front) = self.chunks.front() {
            if newest_ts.saturating_sub(front.timestamp_ms) > max_age_ms {
                if let Some(old) = self.chunks.pop_front() {
                    self.used_bytes = self.used_bytes.saturating_sub(old.data.len());
                }
            } else {
                break;
            }
        }
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn duration_covered_ms(&self) -> u64 {
        match (self.chunks.front(), self.chunks.back()) {
            (Some(a), Some(b)) => b.timestamp_ms.saturating_sub(a.timestamp_ms),
            _ => 0,
        }
    }

    /// Save buffered chunks without overwriting or deleting existing clips.
    /// Rejects cleanly if free disk space is below the configured reserve.
    pub fn save_to_file(&self, dest: &Path, disk_free_bytes: u64) -> Result<ReplaySaveResult, String> {
        if self.chunks.is_empty() {
            return Err("Replay buffer is empty".into());
        }
        if disk_free_bytes < self.cfg.min_disk_free_bytes.saturating_add(self.used_bytes as u64) {
            return Err("Insufficient disk space on streaming PC; existing clips preserved".into());
        }
        if let Some(parent) = dest.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                return Err("Replay output directory does not exist".into());
            }
        }
        // Use create_new so old clips are never silently overwritten.
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dest)
            .map_err(|e| format!("Cannot create replay clip (old clips preserved): {e}"))?;
        let mut written = 0usize;
        let mut saved = 0usize;
        for c in &self.chunks {
            if c.privacy_muted {
                continue;
            }
            if let Err(e) = file.write_all(&c.data) {
                drop(file);
                let _ = std::fs::remove_file(dest);
                return Err(format!("Disk write failed during replay save: {e}"));
            }
            written += c.data.len();
            saved += 1;
        }
        file.sync_all().map_err(|e| format!("Sync replay clip failed: {e}"))?;
        let covered = self.duration_covered_ms();
        let target_ms = (self.cfg.normalized_duration() as u64) * 1000;
        Ok(ReplaySaveResult {
            path: dest.display().to_string(),
            bytes_written: written,
            duration_covered_ms: covered,
            partial: covered + 1000 < target_ms,
            chunks_saved: saved,
        })
    }
}

/// Independent output flags (0.8-3). Privacy/Panic always overrides file writes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OutputFlags {
    pub clean_game: bool,
    pub split_audio_tracks: bool,
    pub iso_sources: bool,
    pub vertical_9_16: bool,
}

impl OutputFlags {
    pub fn may_emit_video(&self, panic_active: bool, source_privacy_muted: bool) -> bool {
        !panic_active && !source_privacy_muted
    }

    pub fn may_emit_mic_track(&self, panic_active: bool, mic_muted: bool) -> bool {
        !panic_active && !mic_muted
    }
}

/// Stream-First backpressure ladder (0.8-4):
/// sheds preview/vertical -> ISO -> replay -> primary recording last.
#[derive(Debug, Clone, Serialize)]
pub struct ClipGap {
    pub start_ms: u64,
    pub end_ms: u64,
    pub paused_task: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct BackpressureState {
    pub level: u8, // 0=all ok, 1=pause vertical/preview, 2=pause ISO, 3=pause replay, 4=pause primary record
    pub active_vertical: bool,
    pub active_iso: bool,
    pub active_replay: bool,
    pub active_primary_record: bool,
    pub gaps: Vec<ClipGap>,
}

impl BackpressureState {
    pub fn evaluate(
        level: u8,
        permitted_vertical: bool,
        permitted_iso: bool,
        permitted_replay: bool,
        permitted_record: bool,
    ) -> Self {
        let clamped = level.min(4);
        Self {
            level: clamped,
            active_vertical: permitted_vertical && clamped < 1,
            active_iso: permitted_iso && clamped < 2,
            active_replay: permitted_replay && clamped < 3,
            active_primary_record: permitted_record && clamped < 4,
            gaps: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PreflightCheck {
    pub name: &'static str,
    pub ok: bool,
    pub severity: &'static str, // "ok" | "warn" | "fail"
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct PreflightInput {
    pub video_active: bool,
    pub camera_ok: bool,
    pub mic_active: bool,
    pub moonlight_duplicate_audio: bool,
    pub av_sync_offset_ms: i64,
    pub encoder_ready: bool,
    pub network_loss_pct: f32,
    pub disk_free_bytes: u64,
    pub min_disk_bytes: u64,
    pub panic_active: bool,
}

/// Pre-broadcast readiness audit (0.8-1).
pub fn run_preflight_check(input: &PreflightInput) -> Vec<PreflightCheck> {
    let mut checks = vec![
        PreflightCheck {
            name: "video_signal",
            ok: input.video_active,
            severity: if input.video_active { "ok" } else { "fail" },
            detail: if input.video_active { "Video source receiving frames".into() } else { "No active video frames".into() },
        },
        PreflightCheck {
            name: "camera",
            ok: input.camera_ok,
            severity: if input.camera_ok { "ok" } else { "warn" },
            detail: if input.camera_ok { "Camera ready".into() } else { "Camera inactive or hidden".into() },
        },
        PreflightCheck {
            name: "microphone",
            ok: input.mic_active,
            severity: if input.mic_active { "ok" } else { "warn" },
            detail: if input.mic_active { "Mic signal active".into() } else { "Mic silent or disconnected".into() },
        },
        PreflightCheck {
            name: "duplicate_audio",
            ok: !input.moonlight_duplicate_audio,
            severity: if input.moonlight_duplicate_audio { "fail" } else { "ok" },
            detail: if input.moonlight_duplicate_audio { "Duplicate Moonlight audio detected — mute Moonlight audio".into() } else { "No duplicate audio source detected".into() },
        },
        PreflightCheck {
            name: "av_sync",
            ok: input.av_sync_offset_ms.abs() <= 150,
            severity: if input.av_sync_offset_ms.abs() <= 150 { "ok" } else { "warn" },
            detail: format!("Sync offset {} ms", input.av_sync_offset_ms),
        },
        PreflightCheck {
            name: "encoder",
            ok: input.encoder_ready,
            severity: if input.encoder_ready { "ok" } else { "warn" },
            detail: if input.encoder_ready { "Encoder ready".into() } else { "Hardware encoder unavailable; fallback active".into() },
        },
        PreflightCheck {
            name: "network",
            ok: input.network_loss_pct < 2.0,
            severity: if input.network_loss_pct < 2.0 { "ok" } else { "warn" },
            detail: format!("Packet loss {:.1}%", input.network_loss_pct),
        },
        PreflightCheck {
            name: "disk_space",
            ok: input.disk_free_bytes >= input.min_disk_bytes,
            severity: if input.disk_free_bytes >= input.min_disk_bytes { "ok" } else { "fail" },
            detail: format!("{} MiB free (min {} MiB)", input.disk_free_bytes / 1_048_576, input.min_disk_bytes / 1_048_576),
        },
        PreflightCheck {
            name: "privacy_panic",
            ok: !input.panic_active,
            severity: if input.panic_active { "fail" } else { "ok" },
            detail: if input.panic_active { "Panic Mode active; exit explicitly before broadcast".into() } else { "Not in Panic Mode".into() },
        },
    ];
    checks.shrink_to_fit();
    checks
}

/// Execute macro steps sequentially, aborting immediately if Panic activates mid-run.
pub fn run_macro_steps<F>(steps: &[&str], mut is_panic: impl FnMut() -> bool, mut exec: F) -> Result<usize, String>
where
    F: FnMut(&str) -> Result<(), String>,
{
    let mut done = 0usize;
    for step in steps {
        if is_panic() {
            return Err(format!("Macro aborted at step {done} due to Panic Mode"));
        }
        exec(step)?;
        done += 1;
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertical_clip_wall_computes_9x16_and_blocks_private_clips() {
        let mut wall = ClipWall::default();
        let priv_clip = VerticalClipMeta {
            id: "c1".into(), title: "Private".into(), source_path: "a.mkv".into(),
            duration_secs: 30, crop_center_x: 0.5, privacy_clean: false, created_unix_ms: 1,
        };
        wall.push(priv_clip);
        assert!(wall.list().is_empty());

        let clean = VerticalClipMeta {
            id: "c2".into(), title: "Clutch!".into(), source_path: "b.mkv".into(),
            duration_secs: 30, crop_center_x: 0.5, privacy_clean: true, created_unix_ms: 2,
        };
        let (x, y, w, h) = clean.compute_9x16_crop(1920, 1080);
        assert_eq!((y, h), (0, 1080));
        assert!(w >= 606 && w <= 608);
        assert!(x + w <= 1920);
        wall.push(clean);
        assert_eq!(wall.list().len(), 1);
    }

    #[test]
    fn replay_buffer_respects_ram_duration_privacy_and_disk_guards() {
        let cfg = ReplayConfig {
            enabled: true,
            duration_secs: 15,
            max_ram_bytes: 1000,
            min_disk_free_bytes: 5000,
            auto_delete_old: false,
        };
        let mut rb = ReplayBuffer::new(cfg);
        rb.push(ReplayChunk { timestamp_ms: 0, privacy_muted: false, mic_muted: false, data: vec![1u8; 400] });
        rb.push(ReplayChunk { timestamp_ms: 1000, privacy_muted: true, mic_muted: false, data: vec![9u8; 400] }); // dropped!
        rb.push(ReplayChunk { timestamp_ms: 2000, privacy_muted: false, mic_muted: false, data: vec![2u8; 400] });
        assert_eq!(rb.used_bytes(), 800);

        let tmp = std::env::temp_dir().join(format!("pulselune-replay-test-{}.bin", std::process::id()));
        let _ = std::fs::remove_file(&tmp);
        // Disk full must fail cleanly.
        assert!(rb.save_to_file(&tmp, 1000).is_err());
        assert!(!tmp.exists());
        // Valid save reports partial=true because buffer covered only 2s < 15s.
        let res = rb.save_to_file(&tmp, 100_000).unwrap();
        assert!(res.partial);
        assert_eq!(res.chunks_saved, 2);
        assert_eq!(res.bytes_written, 800);
        // Existing clip must never be overwritten!
        assert!(rb.save_to_file(&tmp, 100_000).is_err());
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn stream_first_ladder_and_output_privacy_gates() {
        let b1 = BackpressureState::evaluate(1, true, true, true, true);
        assert!(!b1.active_vertical && b1.active_iso && b1.active_replay && b1.active_primary_record);
        let b2 = BackpressureState::evaluate(2, true, true, true, true);
        assert!(!b2.active_iso && b2.active_replay && b2.active_primary_record);
        let b3 = BackpressureState::evaluate(3, true, true, true, true);
        assert!(!b3.active_replay && b3.active_primary_record);
        // Unpermitted task stays OFF even at level 0.
        let b0 = BackpressureState::evaluate(0, false, true, true, true);
        assert!(!b0.active_vertical);

        let flags = OutputFlags { clean_game: true, split_audio_tracks: true, iso_sources: true, vertical_9_16: true };
        assert!(!flags.may_emit_video(true, false));
        assert!(!flags.may_emit_video(false, true));
        assert!(!flags.may_emit_mic_track(false, true));
        assert!(flags.may_emit_mic_track(false, false));
    }

    #[test]
    fn preflight_flags_duplicate_audio_silent_mic_and_disk_full() {
        let res = run_preflight_check(&PreflightInput {
            video_active: true,
            camera_ok: true,
            mic_active: false,
            moonlight_duplicate_audio: true,
            av_sync_offset_ms: 0,
            encoder_ready: true,
            network_loss_pct: 0.2,
            disk_free_bytes: 500,
            min_disk_bytes: 1000,
            panic_active: false,
        });
        assert_eq!(res.iter().find(|c| c.name == "duplicate_audio").unwrap().severity, "fail");
        assert_eq!(res.iter().find(|c| c.name == "microphone").unwrap().severity, "warn");
        assert_eq!(res.iter().find(|c| c.name == "disk_space").unwrap().severity, "fail");
    }

    #[test]
    fn macro_aborts_immediately_on_panic() {
        use std::cell::{Cell, RefCell};
        let panic_now = Cell::new(false);
        let ran = RefCell::new(Vec::new());
        let err = run_macro_steps(
            &["step1", "step2", "step3"],
            || panic_now.get(),
            |s| {
                ran.borrow_mut().push(s.to_string());
                panic_now.set(true);
                Ok(())
            },
        )
        .unwrap_err();
        assert!(err.contains("Panic"));
        assert_eq!(*ran.borrow(), vec!["step1"]);
    }
}
