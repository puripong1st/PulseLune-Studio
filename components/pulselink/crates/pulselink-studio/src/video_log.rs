//! Shared, redacted, bounded persistent logger for Gaming PC Sender diagnostics.
//! Only the single background writer thread touches the filesystem (`BufWriter`, 3 s flush,
//! explicit flush barrier for exports, 4 MB active + 2 rotated files = 12 MB max per stream).
use serde_json::{json, Value};
use std::{
    cell::Cell,
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        mpsc::{sync_channel, RecvTimeoutError, SyncSender},
        Mutex, OnceLock,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LIMIT: u64 = 4 * 1024 * 1024;
const STREAM_VIDEO: &str = "sender-video";
const STREAM_NETWORK: &str = "network";
const STREAM_AUDIO: &str = "audio";
const STREAM_EVENTS: &str = "sender-events";

static FILES: Mutex<()> = Mutex::new(());
static LOST: AtomicU64 = AtomicU64::new(0);
static LOG_SEQ: AtomicU64 = AtomicU64::new(1);
static WRITER: OnceLock<Option<SyncSender<LogMsg>>> = OnceLock::new();
static PROGRESS: AtomicU64 = AtomicU64::new(0);
static UDP_TX_PROGRESS: AtomicU64 = AtomicU64::new(0);
static MONO_EPOCH: OnceLock<Instant> = OnceLock::new();

pub const IDLE: u64 = 0;
pub const CAPTURE: u64 = 1;
pub const ENCODE: u64 = 2;
pub const SEND: u64 = 3;
pub const OPEN: u64 = 4;
pub const POLL: u64 = 5;
const STAGES: [&str; 6] = ["idle", "capture", "encode", "send", "open", "poll"];

enum LogMsg {
    Row {
        stream: &'static str,
        row: Value,
    },
    Flush(SyncSender<()>),
}

#[inline]
pub fn mono_ms() -> u64 {
    MONO_EPOCH.get_or_init(Instant::now).elapsed().as_millis() as u64
}

#[inline]
pub fn unix_ms_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[inline]
pub fn lost_log_records() -> u64 {
    LOST.load(Relaxed)
}

#[inline]
pub fn note_udp_tx_progress() {
    UDP_TX_PROGRESS.fetch_add(1, Relaxed);
}

fn logs_dir() -> Option<PathBuf> {
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("PulseLune Studio")
            .join("logs"),
    )
}

/// Best-effort redaction of secrets, tokens, PINs, Wi-Fi SSIDs, and Windows usernames.
pub fn redact_text(s: &str) -> String {
    let mut out = s.to_string();
    for marker in ["C:\\Users\\", "c:\\Users\\", "C:/Users/", "c:/Users/"] {
        while let Some(pos) = out.find(marker) {
            let start = pos + marker.len();
            let rest = &out[start..];
            let sep = rest.find(['\\', '/']).unwrap_or(rest.len());
            if sep > 0 && &rest[..sep] != "%USER%" {
                out.replace_range(pos..start + sep, "%USERPROFILE%");
            } else {
                break;
            }
        }
    }
    let lower = out.to_ascii_lowercase();
    for key in ["token=", "pin=", "password=", "stream_key=", "ssid=", "authorization:"] {
        if lower.contains(key) {
            return "[redacted]".into();
        }
    }
    out
}

fn redact_value(v: &mut Value) {
    match v {
        Value::String(s) => {
            if s.contains(":\\Users\\")
                || s.contains(":/Users/")
                || s.len() > 24 && s.bytes().all(|b| b.is_ascii_hexdigit())
            {
                *s = redact_text(s);
            }
        }
        Value::Array(arr) => {
            for item in arr {
                redact_value(item);
            }
        }
        Value::Object(map) => {
            let sensitive = [
                "token",
                "obs_bridge_token",
                "update_token",
                "pin",
                "password",
                "stream_key",
                "ssid",
                "bssid",
                "profile_name",
                "strProfileName",
                "window_title",
                "private_audio_apps",
                "private_video_apps",
            ];
            for (k, val) in map.iter_mut() {
                if sensitive.iter().any(|sk| k.eq_ignore_ascii_case(sk)) {
                    *val = json!("[redacted]");
                } else {
                    redact_value(val);
                }
            }
        }
        _ => {}
    }
}

struct RotatingWriter {
    dir: PathBuf,
    name: &'static str,
    writer: Option<BufWriter<File>>,
    len: u64,
    dirty: bool,
}

impl RotatingWriter {
    fn new(dir: PathBuf, name: &'static str) -> Self {
        Self {
            dir,
            name,
            writer: None,
            len: 0,
            dirty: false,
        }
    }

    fn active_path(&self) -> PathBuf {
        self.dir.join(format!("{}.jsonl", self.name))
    }
    fn prev1_path(&self) -> PathBuf {
        self.dir.join(format!("{}.previous.jsonl", self.name))
    }
    fn prev2_path(&self) -> PathBuf {
        self.dir.join(format!("{}.previous2.jsonl", self.name))
    }

    fn ensure_open(&mut self) -> io::Result<()> {
        if self.writer.is_some() {
            return Ok(());
        }
        fs::create_dir_all(&self.dir)?;
        let path = self.active_path();
        let len = path.metadata().map(|m| m.len()).unwrap_or(0);
        let f = OpenOptions::new().create(true).append(true).open(path)?;
        self.writer = Some(BufWriter::with_capacity(16 * 1024, f));
        self.len = len;
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        self.flush()?;
        self.writer = None;
        let p0 = self.active_path();
        let p1 = self.prev1_path();
        let p2 = self.prev2_path();
        if p1.exists() {
            let _ = fs::remove_file(&p2);
            let _ = fs::rename(&p1, &p2);
        }
        if p0.exists() {
            let _ = fs::rename(&p0, &p1);
        }
        self.len = 0;
        self.ensure_open()
    }

    fn write_row(&mut self, mut row: Value, limit: u64) -> io::Result<()> {
        let _guard = FILES.lock().unwrap_or_else(|e| e.into_inner());
        redact_value(&mut row);
        if row.get("version").is_none() {
            row["version"] = json!(env!("CARGO_PKG_VERSION"));
        }
        if row.get("unix_ms").is_none() {
            row["unix_ms"] = json!(unix_ms_now());
        }
        let mut bytes = serde_json::to_vec(&row)?;
        bytes.push(b'\n');
        self.ensure_open()?;
        if self.len + bytes.len() as u64 > limit {
            self.rotate()?;
        }
        if let Some(ref mut w) = self.writer {
            w.write_all(&bytes)?;
            self.len += bytes.len() as u64;
            self.dirty = true;
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.dirty {
            return Ok(());
        }
        let _guard = FILES.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref mut w) = self.writer {
            w.flush()?;
        }
        self.dirty = false;
        Ok(())
    }
}

fn append_stream(dir: &Path, name: &'static str, row: Value, limit: u64) -> io::Result<()> {
    let mut rw = RotatingWriter::new(dir.to_path_buf(), name);
    rw.write_row(row, limit)?;
    rw.flush()
}

fn writer_tx() -> Option<&'static SyncSender<LogMsg>> {
    WRITER
        .get_or_init(|| {
            let dir = logs_dir()?;
            let (tx, rx) = sync_channel::<LogMsg>(256);
            std::thread::Builder::new()
                .name("sender-diag-log".into())
                .spawn(move || {
                    let mut writers: HashMap<&'static str, RotatingWriter> = HashMap::new();
                    let mut prev_cap = 0u64;
                    let mut prev_udp = 0u64;
                    let mut stalled = 0u32;
                    let mut last_flush = Instant::now();
                    loop {
                        let wait = if PROGRESS.load(Relaxed) == 0 {
                            Duration::from_secs(3)
                        } else {
                            Duration::from_secs(2)
                        };
                        match rx.recv_timeout(wait) {
                            Ok(LogMsg::Row { stream, mut row }) => {
                                let lost = LOST.swap(0, Relaxed);
                                row["lost_log_records"] = json!(lost);
                                let w = writers
                                    .entry(stream)
                                    .or_insert_with(|| RotatingWriter::new(dir.clone(), stream));
                                if w.write_row(row, LIMIT).is_err() {
                                    LOST.fetch_add(lost + 1, Relaxed);
                                }
                                if last_flush.elapsed() >= Duration::from_secs(3) {
                                    for wr in writers.values_mut() {
                                        let _ = wr.flush();
                                    }
                                    last_flush = Instant::now();
                                }
                            }
                            Ok(LogMsg::Flush(ack)) => {
                                for wr in writers.values_mut() {
                                    let _ = wr.flush();
                                }
                                last_flush = Instant::now();
                                let _ = ack.try_send(());
                            }
                            Err(RecvTimeoutError::Disconnected) => {
                                for wr in writers.values_mut() {
                                    let _ = wr.flush();
                                }
                                return;
                            }
                            Err(RecvTimeoutError::Timeout) => {
                                for wr in writers.values_mut() {
                                    let _ = wr.flush();
                                }
                                last_flush = Instant::now();
                                let current = PROGRESS.load(Relaxed);
                                let udp_cur = UDP_TX_PROGRESS.load(Relaxed);
                                if current == 0 {
                                    prev_cap = 0;
                                    prev_udp = udp_cur;
                                    stalled = 0;
                                    continue;
                                }
                                if current != prev_cap {
                                    prev_cap = current;
                                    prev_udp = udp_cur;
                                    stalled = 0;
                                    continue;
                                }
                                stalled = stalled.saturating_add(2);
                                if stalled == 2 || stalled % 10 == 0 {
                                    let lost = LOST.swap(0, Relaxed);
                                    let udp_stalled = udp_cur == prev_udp;
                                    let row = json!({
                                        "event": "primary_stall",
                                        "stage": STAGES[(current & 7) as usize],
                                        "udp_tx_stalled": udp_stalled,
                                        "observed_stall_seconds": stalled,
                                        "unix_ms": unix_ms_now(),
                                        "mono_ms": mono_ms(),
                                        "log_seq": LOG_SEQ.fetch_add(1, Relaxed),
                                        "lost_log_records": lost,
                                    });
                                    let w = writers
                                        .entry(STREAM_VIDEO)
                                        .or_insert_with(|| RotatingWriter::new(dir.clone(), STREAM_VIDEO));
                                    if w.write_row(row, LIMIT).is_err() {
                                        LOST.fetch_add(lost + 1, Relaxed);
                                    }
                                    let _ = w.flush();
                                }
                            }
                        }
                    }
                })
                .ok()?;
            Some(tx)
        })
        .as_ref()
}

fn enqueue(stream: &'static str, mut row: Value) {
    if row.get("unix_ms").is_none() {
        row["unix_ms"] = json!(unix_ms_now());
    }
    if row.get("mono_ms").is_none() {
        row["mono_ms"] = json!(mono_ms());
    }
    if row.get("log_seq").is_none() {
        row["log_seq"] = json!(LOG_SEQ.fetch_add(1, Relaxed));
    }
    match writer_tx() {
        Some(tx) => {
            if tx.try_send(LogMsg::Row { stream, row }).is_err() {
                LOST.fetch_add(1, Relaxed);
            }
        }
        None => {
            LOST.fetch_add(1, Relaxed);
        }
    }
}

pub fn flush_all(timeout: Duration) {
    if let Some(tx) = writer_tx() {
        let (ack_tx, ack_rx) = sync_channel::<()>(1);
        if tx.try_send(LogMsg::Flush(ack_tx)).is_ok() {
            let _ = ack_rx.recv_timeout(timeout);
        }
    }
}

fn log(row: Value) {
    enqueue(STREAM_VIDEO, row);
}

pub fn log_network_event(event: &'static str, mut row: Value) {
    row["event"] = json!(event);
    enqueue(STREAM_NETWORK, row);
}

#[allow(dead_code)]
pub fn log_audio_event(event: &'static str, mut row: Value) {
    row["event"] = json!(event);
    enqueue(STREAM_AUDIO, row);
}

#[allow(dead_code)]
pub fn log_sender_event(event: &'static str, mut row: Value) {
    row["event"] = json!(event);
    enqueue(STREAM_EVENTS, row);
}

pub struct Timing {
    bins: [Cell<u32>; 32],
    sub_ms_bins: [Cell<u32>; 64],
    total: Cell<u64>,
    max: Cell<u64>,
}
impl Default for Timing {
    fn default() -> Self {
        Self {
            bins: std::array::from_fn(|_| Cell::new(0)),
            sub_ms_bins: std::array::from_fn(|_| Cell::new(0)),
            total: Cell::new(0),
            max: Cell::new(0),
        }
    }
}
impl Timing {
    pub fn add(&self, started: Instant) {
        self.add_us(started.elapsed().as_micros() as u64);
    }
    pub fn add_us(&self, us: u64) {
        let bin = &self.bins[(us / 1000).min(31) as usize];
        bin.set(bin.get() + 1);
        let sbin = &self.sub_ms_bins[(us / 250).min(63) as usize];
        sbin.set(sbin.get() + 1);
        self.total.set(self.total.get() + us);
        self.max.set(self.max.get().max(us));
    }
    pub fn take(&self) -> Value {
        let count: u32 = self.bins.iter().map(Cell::get).sum();
        let mut cumulative = 0;
        let mut p95 = None;
        for (i, bin) in self.bins.iter().enumerate() {
            cumulative += bin.replace(0);
            if count > 0 && cumulative >= (95 * count).div_ceil(100) && p95.is_none() {
                p95 = Some(i);
            }
        }
        let mut sc = 0u32;
        let mut p50_us = None;
        let mut p95_us = None;
        let mut p99_us = None;
        for (i, bin) in self.sub_ms_bins.iter().enumerate() {
            sc += bin.replace(0);
            let us = (i as u32) * 250;
            if count > 0 && p50_us.is_none() && sc >= (50 * count).div_ceil(100) {
                p50_us = Some(us);
            }
            if count > 0 && p95_us.is_none() && sc >= (95 * count).div_ceil(100) {
                p95_us = Some(us);
            }
            if count > 0 && p99_us.is_none() && sc >= (99 * count).div_ceil(100) {
                p99_us = Some(us);
            }
        }
        json!({
            "count": count,
            "avg_us": self.total.replace(0) / u64::from(count.max(1)),
            "p50_us": p50_us,
            "p95_us": p95_us,
            "p99_us": p99_us,
            "p95_ms_bucket_31_plus": p95,
            "max_us": self.max.replace(0),
        })
    }
}

#[derive(Default)]
pub struct Stats {
    pub acquire: Timing,
    pub encode: Timing,
    pub send: Timing,
    pub enqueue: Timing,
    pub processing: Timing,
    pub work: Timing,
    pub last_acquire_us: Cell<u64>,
    pub merged: Cell<u64>,
    pub waits: Cell<u64>,
    pub drops: Cell<u64>,
    pub pending: Cell<u64>,
    pub idle: Cell<u64>,
    pub cursor_emitted: Cell<u64>,
    pub cursor_skipped: Cell<u64>,
    pub encoded: Cell<u64>,
    pub sent: Cell<u64>,
    pub pli: Cell<u64>,
    pub pli_suppressed: Cell<u64>,
    pub retries: Cell<u64>,
    pub packets: Cell<u64>,
    pub resets: Cell<u64>,
    pub late: Cell<u64>,
    pub captured: Cell<u64>,
    pub keyframes: Cell<u64>,
}
pub fn inc(c: &Cell<u64>, n: u64) {
    c.set(c.get().saturating_add(n));
}
pub struct Trace {
    pub stats: Stats,
    id: u64,
    primary: bool,
    seq: Cell<u64>,
    last_event: Cell<Option<Instant>>,
}
impl Trace {
    pub fn new(id: u64, primary: bool) -> Self {
        let trace = Self {
            stats: Stats::default(),
            id,
            primary,
            seq: Cell::new(0),
            last_event: Cell::new(None),
        };
        trace.emit("connected", json!({}));
        trace
    }
    #[allow(dead_code)]
    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn stage(&self, stage: u64) {
        if self.primary {
            let next = self.seq.get().wrapping_add(1);
            self.seq.set(next);
            PROGRESS.store(if stage == IDLE { 0 } else { next << 3 | stage }, Relaxed);
        }
    }
    pub fn emit(&self, event: &'static str, mut row: Value) {
        row["event"] = json!(event);
        row["session"] = json!(self.id);
        row["primary"] = json!(self.primary);
        log(row);
    }
    pub fn fault(&self, code: &'static str) {
        inc(&self.stats.resets, 1);
        if self
            .last_event
            .get()
            .is_none_or(|t| t.elapsed() >= Duration::from_secs(1))
        {
            self.last_event.set(Some(Instant::now()));
            self.emit("fault", json!({"code":code}));
        }
    }
    pub fn sample(&self, mut row: Value) {
        let s = &self.stats;
        let window_s = row["window_ms"].as_f64().unwrap_or(1000.0).max(1.0) / 1000.0;
        let captured = s.captured.replace(0);
        let merged = s.merged.replace(0);
        let waits = s.waits.replace(0);
        let idle = s.idle.replace(0);
        let cursor_emitted = s.cursor_emitted.replace(0);
        let cursor_skipped = s.cursor_skipped.replace(0);
        let encoded = s.encoded.replace(0);
        let sent = s.sent.replace(0);
        let late = s.late.replace(0);
        let drops = s.drops.replace(0);
        let pending = s.pending.replace(0);
        let pli = s.pli.replace(0);
        let pli_suppressed = s.pli_suppressed.replace(0);
        let source_updates = captured.saturating_add(merged);
        let source_fps = ((source_updates as f64 / window_s) * 10.0).round() / 10.0;
        let capture_fps = ((captured as f64 / window_s) * 10.0).round() / 10.0;
        let encode_fps = ((encoded as f64 / window_s) * 10.0).round() / 10.0;
        let send_fps = ((sent as f64 / window_s) * 10.0).round() / 10.0;
        let cursor_emitted_fps = ((cursor_emitted as f64 / window_s) * 10.0).round() / 10.0;
        row["timing"] = json!({
            "dxgi_wait": s.acquire.take(),
            "encoder_call": s.encode.take(),
            "enqueue_wait": s.enqueue.take(),
            "transport": s.send.take(),
            "processing": s.processing.take(),
            "tick_before_sleep": s.work.take(),
        });
        row["counts"] = json!({
            "captured": captured,
            "dxgi_merged": merged,
            "dxgi_timeout": waits,
            "cursor_only": idle,
            "cursor_only_emitted": cursor_emitted,
            "cursor_only_skipped": cursor_skipped,
            "encoded": encoded,
            "sent": sent,
            "encoder_pending": pending,
            "udp_sent": s.packets.replace(0),
            "udp_local_drop": drops,
            "udp_retry": s.retries.replace(0),
            "pli": pli,
            "pli_suppressed": pli_suppressed,
            "faults": s.resets.replace(0),
            "over_budget": late,
            "udp_keyframes": s.keyframes.replace(0),
        });
        row["fps_detail"] = json!({
            "source_fps": source_fps,
            "capture_fps": capture_fps,
            "encode_fps": encode_fps,
            "send_fps": send_fps,
            "cursor_emitted_fps": cursor_emitted_fps,
        });
        let target_fps = row["target_fps"].as_f64().unwrap_or(60.0);
        let monitor_hz = row["monitor_hz"].as_f64().unwrap_or(0.0);
        row["cadence_state"] = json!(classify_cadence_ex(
            target_fps,
            monitor_hz,
            source_fps,
            capture_fps,
            encode_fps,
            send_fps,
            cursor_emitted,
            waits,
            late,
            pending,
            drops,
        ));
        self.emit("sample", row);
    }
}
impl Drop for Trace {
    fn drop(&mut self) {
        self.stage(IDLE);
        self.emit("disconnected", json!({}));
    }
}

/// Classify why observed output FPS differs from target FPS (no fake frames).
pub fn classify_cadence(
    target_fps: f64,
    source_fps: f64,
    capture_fps: f64,
    cursor_emitted: u64,
    dxgi_timeout: u64,
    over_budget: u64,
) -> &'static str {
    classify_cadence_ex(
        target_fps,
        0.0,
        source_fps,
        capture_fps,
        capture_fps,
        capture_fps,
        cursor_emitted,
        dxgi_timeout,
        over_budget,
        0,
        0,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn classify_cadence_ex(
    target_fps: f64,
    monitor_hz: f64,
    source_fps: f64,
    capture_fps: f64,
    encode_fps: f64,
    send_fps: f64,
    cursor_emitted: u64,
    dxgi_timeout: u64,
    over_budget: u64,
    encoder_pending: u64,
    udp_drops: u64,
) -> &'static str {
    let tgt = target_fps.max(1.0);
    if udp_drops > 0 || (encode_fps >= tgt * 0.9 && send_fps < encode_fps * 0.85) {
        return "network_bottleneck";
    }
    if encoder_pending > 3 || (capture_fps >= tgt * 0.9 && encode_fps < capture_fps * 0.85) {
        return "encoder_bottleneck";
    }
    if capture_fps >= tgt * 0.95 {
        return "on_target";
    }
    if over_budget > 0 {
        return "capture_bottleneck";
    }
    if dxgi_timeout > 0 && source_fps < 5.0 {
        return "static_desktop";
    }
    if cursor_emitted as f64 > capture_fps.max(1.0) && source_fps < tgt * 0.65 {
        return "cursor_driven";
    }
    if monitor_hz > 0.0 && monitor_hz + 1.0 < tgt && source_fps <= monitor_hz + 1.5 {
        return "monitor_hz_limited";
    }
    if source_fps < tgt * 0.95 {
        return "source_limited";
    }
    "on_target"
}

fn export_stream_from(dir: &Path, name: &str) -> io::Result<Vec<u8>> {
    let _guard = FILES.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    for suffix in [".previous2.jsonl", ".previous.jsonl", ".jsonl"] {
        let path = dir.join(format!("{name}{suffix}"));
        match fs::symlink_metadata(&path) {
            Ok(m) if !m.is_file() || m.len() > LIMIT => {
                return Err(io::ErrorKind::InvalidData.into());
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
            _ => {}
        }
        File::open(path)?.take(LIMIT).read_to_end(&mut out)?;
        if !out.is_empty() && !out.ends_with(b"\n") {
            out.push(b'\n');
        }
    }
    Ok(out)
}

pub fn export() -> io::Result<Vec<u8>> {
    flush_all(Duration::from_millis(400));
    let dir = logs_dir().ok_or(io::ErrorKind::NotFound)?;
    export_stream_from(&dir, STREAM_VIDEO)
}

pub fn export_sender_events() -> io::Result<Vec<u8>> {
    flush_all(Duration::from_millis(400));
    let dir = logs_dir().ok_or(io::ErrorKind::NotFound)?;
    export_stream_from(&dir, STREAM_EVENTS)
}

pub fn export_network() -> io::Result<Vec<u8>> {
    flush_all(Duration::from_millis(400));
    let dir = logs_dir().ok_or(io::ErrorKind::NotFound)?;
    export_stream_from(&dir, STREAM_NETWORK)
}

pub fn export_audio() -> io::Result<Vec<u8>> {
    flush_all(Duration::from_millis(400));
    let dir = logs_dir().ok_or(io::ErrorKind::NotFound)?;
    export_stream_from(&dir, STREAM_AUDIO)
}

/// Zero-dependency IEEE CRC-32 + uncompressed ZIP (`STORE`) archive builder for diagnostic bundles.
fn crc32_ieee(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

pub fn build_zip_store(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let nb = name.as_bytes();
        let crc = crc32_ieee(data);
        let len = data.len() as u32;
        let offset = out.len() as u32;
        // Local file header
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // STORE
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(nb);
        out.extend_from_slice(data);
        // Central directory header
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&len.to_le_bytes());
        central.extend_from_slice(&(nb.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(nb);
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    let count = entries.len() as u16;
    out.extend_from_slice(&central);
    // End of central directory
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cadence_classification_separates_source_static_cursor_and_bottleneck() {
        assert_eq!(classify_cadence(120.0, 165.0, 120.0, 0, 0, 0), "on_target");
        assert_eq!(classify_cadence(120.0, 62.0, 62.0, 0, 57, 0), "source_limited");
        assert_eq!(classify_cadence(120.0, 2.0, 2.0, 20, 90, 0), "static_desktop");
        assert_eq!(classify_cadence(120.0, 20.0, 20.0, 80, 18, 0), "cursor_driven");
        assert_eq!(classify_cadence(120.0, 140.0, 85.0, 0, 0, 12), "capture_bottleneck");
        assert_eq!(classify_cadence_ex(120.0, 60.0, 60.0, 60.0, 60.0, 60.0, 0, 60, 0, 0, 0), "monitor_hz_limited");
        assert_eq!(classify_cadence_ex(120.0, 165.0, 120.0, 120.0, 60.0, 60.0, 0, 0, 0, 0, 0), "encoder_bottleneck");
        assert_eq!(classify_cadence_ex(120.0, 165.0, 120.0, 120.0, 120.0, 70.0, 0, 0, 0, 0, 2), "network_bottleneck");
    }
    #[test]
    fn timing_resets_between_windows() {
        let t = Timing::default();
        t.add(Instant::now() - Duration::from_millis(45));
        let v = t.take();
        assert_eq!(v["p95_ms_bucket_31_plus"], 31);
        assert!(v["p50_us"].is_number());
        assert!(v["p99_us"].is_number());
        let empty = t.take();
        assert_eq!(empty["count"], 0);
        assert!(empty["p95_ms_bucket_31_plus"].is_null());
    }
    #[test]
    fn rotation_preserves_three_valid_records_with_tiny_limit() {
        let dir = std::env::temp_dir().join(format!(
            "pl-log-{}-{}",
            std::process::id(),
            unix_ms_now()
        ));
        for n in 0..4 {
            append_stream(&dir, STREAM_VIDEO, json!({"n": n}), 1).unwrap();
        }
        let combined = String::from_utf8(export_stream_from(&dir, STREAM_VIDEO).unwrap()).unwrap();
        let nums: Vec<_> = combined
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap()["n"].as_u64().unwrap())
            .collect();
        assert_eq!(nums, [1, 2, 3]);
        for file in [
            "sender-video.previous2.jsonl",
            "sender-video.previous.jsonl",
            "sender-video.jsonl",
        ] {
            let _ = fs::remove_file(dir.join(file));
        }
        let _ = fs::remove_dir(dir);
    }
    #[test]
    fn redacts_paths_and_tokens() {
        assert_eq!(redact_text("C:\\Users\\alice\\AppData\\foo"), "%USERPROFILE%\\AppData\\foo");
        assert_eq!(redact_text("token=secret123"), "[redacted]");
    }
    #[test]
    fn zip_store_creates_valid_header_and_eocd() {
        let z = build_zip_store(&[("a.txt", b"hello"), ("b.json", b"{}")]);
        assert_eq!(&z[0..4], b"PK\x03\x04");
        assert_eq!(&z[z.len() - 22..z.len() - 18], b"PK\x05\x06");
    }
}
