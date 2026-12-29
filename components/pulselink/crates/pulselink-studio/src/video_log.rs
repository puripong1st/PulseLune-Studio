//! Anonymous, bounded sender diagnostics. Only the writer touches the filesystem.
use serde_json::{json, Value};
use std::{
    cell::Cell,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    sync::{
        atomic::{AtomicU64, Ordering::Relaxed},
        mpsc::{sync_channel, RecvTimeoutError, SyncSender},
        OnceLock,
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const LIMIT: u64 = 4 * 1024 * 1024;
static FILES: std::sync::Mutex<()> = std::sync::Mutex::new(());
static LOST: AtomicU64 = AtomicU64::new(0);
static WRITER: OnceLock<Option<SyncSender<Value>>> = OnceLock::new();
static PROGRESS: AtomicU64 = AtomicU64::new(0);
pub const IDLE: u64 = 0;
pub const CAPTURE: u64 = 1;
pub const ENCODE: u64 = 2;
pub const SEND: u64 = 3;
pub const OPEN: u64 = 4;
pub const POLL: u64 = 5;
const STAGES: [&str; 6] = ["idle", "capture", "encode", "send", "open", "poll"];

fn append(dir: &Path, mut row: Value, limit: u64) -> io::Result<()> {
    let _guard = FILES.lock().unwrap_or_else(|e| e.into_inner());
    fs::create_dir_all(dir)?;
    row["version"] = json!(env!("CARGO_PKG_VERSION"));
    row["unix_ms"] = json!(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis());
    let mut bytes = serde_json::to_vec(&row)?;
    bytes.push(b'\n');
    let file = dir.join("sender-video.jsonl");
    if file
        .metadata()
        .is_ok_and(|m| m.len() + bytes.len() as u64 > limit)
    {
        fs::rename(&file, dir.join("sender-video.previous.jsonl"))?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)?
        .write_all(&bytes)
}

fn log(row: Value) {
    let writer =
        WRITER.get_or_init(|| {
            let dir = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("PulseLune Studio")
                .join("logs");
            let (tx, rx) = sync_channel::<Value>(16);
            std::thread::Builder::new().name("sender-video-log".into()).spawn(move || {
            let mut previous = 0;
            let mut stalled = 0u32;
            loop {
                let message = if PROGRESS.load(Relaxed) == 0 {
                    rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
                } else { rx.recv_timeout(Duration::from_secs(2)) };
                let mut row = match message {
                    Ok(row) => row,
                    Err(RecvTimeoutError::Disconnected) => return,
                    Err(RecvTimeoutError::Timeout) => {
                        let current = PROGRESS.load(Relaxed);
                        if current != previous || current == 0 {
                            previous = current;
                            stalled = 0;
                            continue;
                        }
                        stalled = stalled.saturating_add(2);
                        if stalled != 2 && stalled % 10 != 0 { continue; }
                        json!({"event":"primary_stall","stage":STAGES[(current & 7) as usize],
                            "observed_stall_seconds":stalled})
                    }
                };
                let lost = LOST.swap(0, Relaxed);
                row["lost_log_records"] = json!(lost);
                if append(&dir, row, LIMIT).is_err() { LOST.fetch_add(lost + 1, Relaxed); }
            }
        }).ok()?;
            Some(tx)
        });
    if writer.as_ref().is_none_or(|w| w.try_send(row).is_err()) {
        LOST.fetch_add(1, Relaxed);
    }
}

#[derive(Default)]
pub struct Timing {
    bins: [Cell<u32>; 32],
    total: Cell<u64>,
    max: Cell<u64>,
}
impl Timing {
    pub fn add(&self, started: Instant) {
        self.add_us(started.elapsed().as_micros() as u64);
    }
    pub fn add_us(&self, us: u64) {
        let bin = &self.bins[(us / 1000).min(31) as usize];
        bin.set(bin.get() + 1);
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
        json!({"count":count,"avg_us":self.total.replace(0)/u64::from(count.max(1)),
            "p95_ms_bucket_31_plus":p95,"max_us":self.max.replace(0)})
    }
}

#[derive(Default)]
pub struct Stats {
    pub acquire: Timing,
    pub encode: Timing,
    pub send: Timing,
    pub work: Timing,
    pub merged: Cell<u64>,
    pub waits: Cell<u64>,
    pub drops: Cell<u64>,
    pub pending: Cell<u64>,
    pub idle: Cell<u64>,
    pub pli: Cell<u64>,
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
        row["timing"] = json!({"dxgi_wait":s.acquire.take(),"encoder_call":s.encode.take(),
            "transport":s.send.take(),"tick_before_sleep":s.work.take()});
        row["counts"] = json!({"captured":s.captured.replace(0),"dxgi_merged":s.merged.replace(0),
            "dxgi_timeout":s.waits.replace(0),"cursor_only":s.idle.replace(0),"encoder_pending":s.pending.replace(0),
            "udp_sent":s.packets.replace(0),"udp_local_drop":s.drops.replace(0),"udp_retry":s.retries.replace(0),
            "pli":s.pli.replace(0),"faults":s.resets.replace(0),"over_budget":s.late.replace(0),
            "udp_keyframes":s.keyframes.replace(0)});
        self.emit("sample", row);
    }
}
impl Drop for Trace {
    fn drop(&mut self) {
        self.stage(IDLE);
        self.emit("disconnected", json!({}));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timing_resets_between_windows() {
        let t = Timing::default();
        t.add(Instant::now() - Duration::from_millis(45));
        assert_eq!(t.take()["p95_ms_bucket_31_plus"], 31);
        let empty = t.take();
        assert_eq!(empty["count"], 0);
        assert!(empty["p95_ms_bucket_31_plus"].is_null());
    }
    #[test]
    fn rotation_preserves_only_two_valid_records_with_tiny_limit() {
        let dir = std::env::temp_dir().join(format!(
            "pl-log-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        for n in 0..3 {
            append(&dir, json!({"n":n}), 1).unwrap();
        }
        let combined = String::from_utf8(export_from(&dir).unwrap()).unwrap();
        let nums: Vec<_> = combined
            .lines()
            .map(|line| {
                serde_json::from_str::<Value>(line).unwrap()["n"]
                    .as_u64()
                    .unwrap()
            })
            .collect();
        assert_eq!(nums, [1, 2]);
        for (file, n) in [
            ("sender-video.previous.jsonl", 1),
            ("sender-video.jsonl", 2),
        ] {
            let path = dir.join(file);
            let row: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            assert_eq!(row["n"], n);
            fs::remove_file(path).unwrap();
        }
        fs::remove_dir(dir).unwrap();
    }
}

pub fn export() -> io::Result<Vec<u8>> {
    let dir =
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?)
            .join("PulseLune Studio")
            .join("logs");
    export_from(&dir)
}

fn export_from(dir: &Path) -> io::Result<Vec<u8>> {
    use std::io::Read;
    let _guard = FILES.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    for name in ["sender-video.previous.jsonl", "sender-video.jsonl"] {
        let path = dir.join(name);
        match fs::symlink_metadata(&path) {
            Ok(m) if !m.is_file() || m.len() > LIMIT => {
                return Err(io::ErrorKind::InvalidData.into())
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e),
            _ => {}
        }
        fs::File::open(path)?.take(LIMIT).read_to_end(&mut out)?;
        if !out.is_empty() && !out.ends_with(b"\n") {
            out.push(b'\n');
        }
    }
    Ok(out)
}
