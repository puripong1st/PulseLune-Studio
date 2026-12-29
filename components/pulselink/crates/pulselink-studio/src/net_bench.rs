//! Adaptive LAN UDP bandwidth benchmark, 60-second dashboard ring, persistent log hook,
//! and stream profile advisor. Never auto-runs during live streaming; runs only on explicit
//! user action and supports instant cancel.

use pulselink_proto::{
    fec_overhead_ratio,
    win_rt::{query_link_for_peer, HiResTimer, LinkKind},
    NetBenchHeader, BENCH_KIND_DATA, BENCH_KIND_END, BENCH_KIND_PING, BENCH_KIND_PONG,
    NET_BENCH_HEADER_SIZE,
};
use serde::Serialize;
use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MAX_NET_SAMPLES: usize = 60;
const MAX_BENCH_HISTORY: usize = 20;
const BENCH_PACKET_BYTES: usize = 1200;
/// Adaptive stepped ladder up to 200 Mbps (stops early on congestion or adapter ceiling).
pub const ADAPTIVE_LADDER_MBPS: [u32; 9] = [10, 20, 30, 40, 60, 80, 100, 150, 200];
const CAPACITY_TTL_MS: u64 = 30 * 60 * 1000;

#[derive(Debug, Clone, Serialize)]
pub struct NetSample {
    pub ts_ms: u64,
    pub status: &'static str,
    pub reason: String,
    pub capacity_mbps: f32,
    pub used_mbps: f32,
    pub video_kbps: u32,
    pub fec_kbps: u32,
    pub audio_kbps: u32,
    pub headroom_mbps: f32,
    pub fec_k: u8,
    pub fec_overhead_pct: f32,
    pub loss_pct: f32,
    pub burst_loss: u32,
    pub ooo_packets: u32,
    pub rtt_ms: f32,
    pub jitter_ms: f32,
    pub rx_fps: f32,
    pub decode_fps: f32,
    pub queue_delay_ms: f32,
    pub fec_recovered: u32,
    pub fec_unrecoverable: u32,
    pub incomplete_frames: u32,
    pub pli_count: u64,
    pub pli_reason: &'static str,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct BenchStepResult {
    pub target_mbps: u32,
    pub sent_mbps: f32,
    pub throughput_mbps: f32,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub loss_pct: f32,
    pub max_burst_loss: u32,
    pub ooo_packets: u64,
    pub rtt_avg_ms: f32,
    pub rtt_p95_ms: f32,
    pub bufferbloat_ms: f32,
    pub jitter_ms: f32,
    pub congested: bool,
    pub stop_reason: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct NetBenchResult {
    pub running: bool,
    pub completed: bool,
    pub cancelled: bool,
    pub error: String,
    pub scope: &'static str,
    pub internet_upload_measured: bool,
    pub adaptive: bool,
    pub current_step_mbps: u32,
    pub reached_test_ceiling: bool,
    pub stop_reason: String,
    pub duration_ms: u64,
    pub target_mbps: u32,
    pub sustainable_mbps: f32,
    pub available_bw_mbps: f32,
    pub sent_mbps: f32,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub loss_pct: f32,
    pub max_burst_loss: u32,
    pub ooo_packets: u64,
    pub baseline_rtt_ms: f32,
    pub bufferbloat_ms: f32,
    pub rtt_min_ms: f32,
    pub rtt_avg_ms: f32,
    pub rtt_p95_ms: f32,
    pub jitter_ms: f32,
    pub sender_is_wifi: bool,
    pub sender_link_kind: String,
    pub sender_adapter: String,
    pub sender_link_speed_mbps: u32,
    pub sender_signal_pct: u32,
    pub sender_location_denied: bool,
    pub obs_is_wifi: bool,
    pub obs_adapter: String,
    pub obs_link_speed_mbps: u32,
    pub obs_signal_pct: u32,
    pub steps: Vec<BenchStepResult>,
    pub completed_at_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecommendedProfile {
    pub capacity_mbps: f32,
    pub capacity_source: &'static str,
    pub max_width: u32,
    pub fps: u32,
    pub bitrate_kbps: u32,
    pub fec_k: u8,
    pub audio_reserve_mbps: f32,
    pub is_wifi: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
struct CapacityCache {
    capacity_kbps: u32,
    measured_at_ms: u64,
    adapter_name: String,
    local_if_index: u32,
    link_kind: LinkKind,
    peer_ip: String,
}

static MEASURED_CAPACITY_KBPS: AtomicU32 = AtomicU32::new(0);
static BENCH_CANCEL: OnceLock<Arc<AtomicBool>> = OnceLock::new();

fn cancel_flag() -> &'static Arc<AtomicBool> {
    BENCH_CANCEL.get_or_init(|| Arc::new(AtomicBool::new(false)))
}

fn capacity_cache() -> &'static Mutex<CapacityCache> {
    static CACHE: OnceLock<Mutex<CapacityCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(CapacityCache::default()))
}

fn samples_ring() -> &'static Mutex<VecDeque<NetSample>> {
    static RING: OnceLock<Mutex<VecDeque<NetSample>>> = OnceLock::new();
    RING.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_NET_SAMPLES)))
}

fn bench_state() -> &'static Mutex<NetBenchResult> {
    static ST: OnceLock<Mutex<NetBenchResult>> = OnceLock::new();
    ST.get_or_init(|| {
        Mutex::new(NetBenchResult {
            scope: "lan_internal_only",
            ..Default::default()
        })
    })
}

fn bench_history() -> &'static Mutex<VecDeque<NetBenchResult>> {
    static HIST: OnceLock<Mutex<VecDeque<NetBenchResult>>> = OnceLock::new();
    HIST.get_or_init(|| Mutex::new(VecDeque::with_capacity(MAX_BENCH_HISTORY)))
}

#[inline]
pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn parse_peer_v4(peer_ip: &str) -> Option<Ipv4Addr> {
    peer_ip.trim().parse::<Ipv4Addr>().ok()
}

/// Invalidate cached throughput when adapter, interface index, link kind, peer IP, or TTL changes.
pub fn validate_capacity_context(peer_ip: &str) {
    let info = query_link_for_peer(parse_peer_v4(peer_ip));
    let now = now_unix_ms();
    if let Ok(mut c) = capacity_cache().lock() {
        if c.capacity_kbps == 0 {
            return;
        }
        let expired = now.saturating_sub(c.measured_at_ms) > CAPACITY_TTL_MS;
        let peer_changed = !peer_ip.is_empty() && !c.peer_ip.is_empty() && c.peer_ip != peer_ip;
        let adapter_changed = (!c.adapter_name.is_empty() && !info.adapter_name.is_empty() && c.adapter_name != info.adapter_name)
            || (c.local_if_index != 0 && info.local_if_index != 0 && c.local_if_index != info.local_if_index)
            || (c.link_kind != LinkKind::Unknown && info.link_kind != LinkKind::Unknown && c.link_kind != info.link_kind);
        if expired || peer_changed || adapter_changed {
            c.capacity_kbps = 0;
            MEASURED_CAPACITY_KBPS.store(0, Ordering::Relaxed);
            crate::video_log::log_network_event(
                "capacity_invalidated",
                serde_json::json!({
                    "expired": expired,
                    "peer_changed": peer_changed,
                    "adapter_changed": adapter_changed,
                    "new_link_kind": info.link_kind.as_str(),
                }),
            );
        }
    }
}

#[allow(dead_code)]
pub fn invalidate_capacity_cache() {
    if let Ok(mut c) = capacity_cache().lock() {
        c.capacity_kbps = 0;
        c.measured_at_ms = 0;
    }
    MEASURED_CAPACITY_KBPS.store(0, Ordering::Relaxed);
}

pub fn measured_capacity_bps() -> u32 {
    MEASURED_CAPACITY_KBPS.load(Ordering::Relaxed).saturating_mul(1000)
}

pub fn push_net_sample(sample: NetSample) {
    crate::video_log::log_network_event("net_sample", serde_json::to_value(&sample).unwrap_or_default());
    if let Ok(mut ring) = samples_ring().lock() {
        if ring.len() >= MAX_NET_SAMPLES {
            ring.pop_front();
        }
        ring.push_back(sample);
    }
}

fn push_bench_history(res: &NetBenchResult) {
    crate::video_log::log_network_event("benchmark", serde_json::to_value(res).unwrap_or_default());
    if let Ok(mut h) = bench_history().lock() {
        if h.len() >= MAX_BENCH_HISTORY {
            h.pop_front();
        }
        h.push_back(res.clone());
    }
}

pub fn classify_network_status(
    used_mbps: f32,
    capacity_mbps: f32,
    loss_pct: f32,
    queue_delay_ms: f32,
    local_drops: u64,
) -> &'static str {
    let util = if capacity_mbps > 1.0 { used_mbps / capacity_mbps } else { 0.0 };
    if local_drops > 0 || loss_pct >= 2.0 || queue_delay_ms >= 45.0 || util >= 0.95 {
        "overloaded"
    } else if loss_pct >= 0.5 || queue_delay_ms >= 22.0 || util >= 0.80 {
        "congested"
    } else {
        "good"
    }
}

/// Choose ladder steps bounded by requested ceiling and known adapter link speed (without treating
/// link speed as real throughput).
pub fn plan_adaptive_steps(max_mbps: u32, link_speed_mbps: u32) -> Vec<u32> {
    let cap = max_mbps.clamp(10, 200);
    let safe_adapter_cap = if link_speed_mbps > 0 {
        // Real UDP rarely exceeds ~85% of raw PHY link speed (lower on Wi-Fi).
        cap.min(((link_speed_mbps as f32) * 0.85) as u32).max(10)
    } else {
        cap
    };
    let mut steps: Vec<u32> = ADAPTIVE_LADDER_MBPS
        .iter()
        .copied()
        .filter(|&s| s <= safe_adapter_cap)
        .collect();
    if steps.is_empty() {
        steps.push(10);
    } else if *steps.last().unwrap() < safe_adapter_cap && safe_adapter_cap <= 200 {
        steps.push(safe_adapter_cap);
    }
    steps
}

/// Compute a safe stream profile from measured LAN capacity while reserving Audio + FEC + headroom.
pub fn recommend_stream_profile(
    capacity_mbps: f32,
    capacity_source: &'static str,
    is_wifi: bool,
    is_hevc: bool,
) -> RecommendedProfile {
    let eff_cap = capacity_mbps.max(5.0);
    let audio_reserve_mbps = 2.5f32;
    let fec_k: u8 = if is_wifi { 8 } else { 16 };
    let ovh = fec_overhead_ratio(fec_k);
    let usable_mbps = (eff_cap * if is_wifi { 0.80 } else { 0.85 } - audio_reserve_mbps).max(4.0);
    let safe_video_mbps = (usable_mbps / ovh).clamp(4.0, if is_wifi { 32.0 } else { 60.0 });
    let hevc_bonus = if is_hevc { 1.2 } else { 1.0 };
    let eff_quality_mbps = safe_video_mbps * hevc_bonus;

    let (max_width, fps, reason) = if eff_quality_mbps >= 18.0 {
        (1920, 120, "Capacity supports 1080p120 with headroom")
    } else if eff_quality_mbps >= 10.0 {
        (1920, 60, "Capacity supports 1080p60 smoothly; 120 FPS needs >=18 Mbps video headroom")
    } else if eff_quality_mbps >= 6.0 {
        (1280, 60, "Limited link capacity; 720p60 preserves frame pacing")
    } else {
        (1280, 30, "Very tight capacity; 720p30 avoids severe loss")
    };
    RecommendedProfile {
        capacity_mbps: (eff_cap * 100.0).round() / 100.0,
        capacity_source,
        max_width,
        fps,
        bitrate_kbps: (safe_video_mbps * 1000.0).round() as u32,
        fec_k,
        audio_reserve_mbps,
        is_wifi,
        reason: reason.to_string(),
    }
}

pub fn current_recommend(is_wifi: bool, is_hevc: bool) -> RecommendedProfile {
    let meas_kbps = MEASURED_CAPACITY_KBPS.load(Ordering::Relaxed);
    if meas_kbps > 0 {
        recommend_stream_profile(meas_kbps as f32 / 1000.0, "benchmark", is_wifi, is_hevc)
    } else {
        let est = if is_wifi { 24.0 } else { 60.0 };
        recommend_stream_profile(est, "link_estimate", is_wifi, is_hevc)
    }
}

pub fn net_metrics_json(streaming: bool, is_wifi: bool, is_hevc: bool) -> serde_json::Value {
    let peer_ip = bench_state()
        .lock()
        .ok()
        .and_then(|_| capacity_cache().lock().ok().map(|c| c.peer_ip.clone()))
        .unwrap_or_default();
    let link = query_link_for_peer(parse_peer_v4(&peer_ip));
    let history: Vec<NetSample> = samples_ring()
        .lock()
        .map(|r| r.iter().cloned().collect())
        .unwrap_or_default();
    let latest = history.last().cloned();
    let bench = bench_state().lock().map(|b| b.clone()).unwrap_or_default();
    let meas_mbps = (MEASURED_CAPACITY_KBPS.load(Ordering::Relaxed) as f32) / 1000.0;
    let rec = current_recommend(is_wifi || link.is_wifi, is_hevc);
    serde_json::json!({
        "ok": true,
        "streaming": streaming,
        "scope": "lan_internal_only",
        "internet_upload_measured": false,
        "adapter": {
            "is_wifi": link.is_wifi,
            "link_kind": link.link_kind.as_str(),
            "name": link.adapter_name,
            "link_speed_mbps": link.link_speed_mbps,
            "signal_pct": link.signal_pct,
            "rx_rate_mbps": link.rx_rate_mbps,
            "tx_rate_mbps": link.tx_rate_mbps,
            "location_services_denied": link.location_services_denied,
        },
        "measured_capacity_mbps": if meas_mbps > 0.0 { serde_json::json!(meas_mbps) } else { serde_json::Value::Null },
        "available_bw_mbps": if bench.completed { serde_json::json!(bench.available_bw_mbps) } else { serde_json::Value::Null },
        "latest": latest,
        "history": history,
        "bench": bench,
        "recommended": rec,
        "lost_log_records": crate::video_log::lost_log_records(),
    })
}

pub fn export_benchmark_history_json() -> Vec<u8> {
    let items: Vec<NetBenchResult> = bench_history()
        .lock()
        .map(|h| h.iter().cloned().collect())
        .unwrap_or_default();
    serde_json::to_vec_pretty(&items).unwrap_or_else(|_| b"[]".to_vec())
}

/// Export persistent rotated `network.jsonl` (falls back to RAM ring if file is empty).
pub fn export_network_jsonl() -> Vec<u8> {
    if let Ok(disk) = crate::video_log::export_network() {
        if !disk.is_empty() {
            return disk;
        }
    }
    let mut out = String::new();
    if let Ok(h) = bench_history().lock() {
        for b in h.iter() {
            out.push_str(&serde_json::json!({ "event": "benchmark", "data": b }).to_string());
            out.push('\n');
        }
    }
    if let Ok(ring) = samples_ring().lock() {
        for s in ring.iter() {
            out.push_str(&serde_json::json!({ "event": "net_sample", "data": s }).to_string());
            out.push('\n');
        }
    }
    out.into_bytes()
}

pub fn bench_status_json() -> serde_json::Value {
    let st = bench_state().lock().map(|b| b.clone()).unwrap_or_default();
    serde_json::to_value(st).unwrap_or_default()
}

pub fn cancel_network_benchmark() {
    cancel_flag().store(true, Ordering::Release);
}

fn evaluate_step_congestion(
    step_target: u32,
    sent_mbps: f32,
    loss_pct: f32,
    max_burst_loss: u32,
    ooo_pct: f32,
    bufferbloat_ms: f32,
) -> (bool, String) {
    if loss_pct >= 1.0 {
        return (true, format!("loss {loss_pct:.2}% >= 1.0%"));
    }
    if max_burst_loss >= 3 {
        return (true, format!("burst loss {max_burst_loss} >= 3"));
    }
    if bufferbloat_ms >= 30.0 {
        return (true, format!("bufferbloat +{bufferbloat_ms:.1} ms >= 30 ms"));
    }
    if ooo_pct >= 2.0 {
        return (true, format!("out-of-order {ooo_pct:.2}% >= 2.0%"));
    }
    if sent_mbps < (step_target as f32) * 0.80 {
        return (true, format!("sender tx limited ({sent_mbps:.1} / {step_target} Mbps)"));
    }
    (false, String::new())
}

#[allow(dead_code)]
pub fn start_network_benchmark(
    bridge_host: String,
    bridge_port: u16,
    bridge_token: String,
    duration_ms: u64,
    target_mbps: u32,
) -> Result<(), String> {
    start_network_benchmark_ex(bridge_host, bridge_port, bridge_token, duration_ms, target_mbps, true)
}

pub fn start_network_benchmark_ex(
    bridge_host: String,
    bridge_port: u16,
    bridge_token: String,
    duration_ms: u64,
    target_mbps: u32,
    adaptive: bool,
) -> Result<(), String> {
    if bridge_host.trim().is_empty() {
        return Err("OBS Bridge host not configured".into());
    }
    if bridge_token.trim().is_empty() {
        return Err("OBS Control Bridge not paired; pair OBS PC first to run UDP speed test".into());
    }
    let req_ceiling = target_mbps.clamp(10, 200);
    let step_ms = if adaptive {
        duration_ms.clamp(1000, 1800)
    } else {
        duration_ms.clamp(1500, 5000)
    };
    {
        let mut st = bench_state().lock().unwrap_or_else(|e| e.into_inner());
        if st.running {
            return Err("Benchmark already running".into());
        }
        cancel_flag().store(false, Ordering::Release);
        *st = NetBenchResult {
            running: true,
            scope: "lan_internal_only",
            adaptive,
            duration_ms: step_ms,
            target_mbps: req_ceiling,
            ..Default::default()
        };
    }

    let cancel = cancel_flag().clone();
    thread::Builder::new()
        .name("pulselune-net-bench-tx".into())
        .spawn(move || {
            let sender_link = query_link_for_peer(parse_peer_v4(&bridge_host));
            let steps = if adaptive {
                plan_adaptive_steps(req_ceiling, sender_link.link_speed_mbps)
            } else {
                vec![req_ceiling]
            };
            let total_bridge_ms = ((steps.len() as u64) * (step_ms + 350) + 4000).clamp(4000, 60_000);
            let run_id = ((now_unix_ms() & 0x00FF_FFFF) as u32).max(1);
            let start_res = crate::obs_bridge::call_bridge(
                &bridge_host,
                bridge_port,
                serde_json::json!({
                    "op": "net_bench_start",
                    "token": bridge_token,
                    "request_id": format!("nb-start-{}", now_unix_ms()),
                    "issued_at_ms": now_unix_ms(),
                    "bench_duration_ms": total_bridge_ms,
                    "bench_session_id": run_id << 8,
                }),
            );
            let start_val = match start_res {
                Ok(v) if v["ok"].as_bool() == Some(true) => v,
                Ok(v) => {
                    finish_bench_err(v["error"].as_str().unwrap_or("OBS rejected net_bench_start").to_string(), &sender_link);
                    return;
                }
                Err(e) => {
                    finish_bench_err(format!("OBS Bridge unreachable: {e}"), &sender_link);
                    return;
                }
            };
            let udp_port = start_val["udp_port"].as_u64().unwrap_or(0) as u16;
            let obs_is_wifi = start_val["obs_wifi"].as_bool().unwrap_or(false);
            let obs_adapter = start_val["obs_adapter"].as_str().unwrap_or("").to_string();
            let obs_link_speed = start_val["obs_link_speed_mbps"].as_u64().unwrap_or(0) as u32;
            let obs_signal = start_val["obs_signal_pct"].as_u64().unwrap_or(0) as u32;
            let dest_ip = bridge_host.trim().to_string();
            let Ok(dest) = format!("{dest_ip}:{udp_port}").parse::<SocketAddr>() else {
                finish_bench_err("Invalid benchmark target address".into(), &sender_link);
                return;
            };
            let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
                finish_bench_err("Failed to bind benchmark UDP socket".into(), &sender_link);
                return;
            };
            pulselink_proto::tune_video_udp_socket(&sock, 2 * 1024 * 1024, 256 * 1024);
            let _ = sock.set_read_timeout(Some(Duration::from_millis(3)));

            let pacer = HiResTimer::new();
            let mut pkt = vec![0x5Au8; BENCH_PACKET_BYTES];
            let mut rx_buf = [0u8; 64];

            // Quiet baseline RTT measurement before injecting traffic.
            let base_t0 = Instant::now();
            let mut base_rtts: Vec<u64> = Vec::with_capacity(8);
            let ping_sid = (run_id << 8) | 0;
            for pseq in 0..5u32 {
                if cancel.load(Ordering::Acquire) {
                    break;
                }
                let ph = NetBenchHeader {
                    kind: BENCH_KIND_PING,
                    session_id: ping_sid,
                    seq: pseq,
                    ts_us: base_t0.elapsed().as_micros() as u64,
                    payload_len: 0,
                };
                let _ = sock.send_to(&ph.encode(), dest);
                let wait_until = Instant::now() + Duration::from_millis(35);
                while Instant::now() < wait_until {
                    if let Ok((n, _)) = sock.recv_from(&mut rx_buf) {
                        if let Some(rh) = NetBenchHeader::decode(&rx_buf[..n]) {
                            if rh.kind == BENCH_KIND_PONG && rh.session_id == ping_sid {
                                let now_us = base_t0.elapsed().as_micros() as u64;
                                if now_us >= rh.ts_us {
                                    base_rtts.push(now_us - rh.ts_us);
                                }
                                break;
                            }
                        }
                    }
                }
            }
            let baseline_rtt_ms = if !base_rtts.is_empty() {
                base_rtts.sort_unstable();
                base_rtts[base_rtts.len() / 2] as f32 / 1000.0
            } else {
                0.0
            };

            let all_t0 = Instant::now();
            let mut step_results: Vec<BenchStepResult> = Vec::new();
            let mut best_clean_mbps = 0.0f32;
            let mut reached_ceiling = false;
            let mut final_stop_reason = String::new();
            let mut agg_sent_pkts = 0u64;
            let mut agg_rx_pkts = 0u64;
            let mut agg_burst = 0u32;
            let mut agg_ooo = 0u64;
            let mut all_rtts: Vec<u64> = Vec::new();

            for (idx, &tgt_mbps) in steps.iter().enumerate() {
                if cancel.load(Ordering::Acquire) {
                    final_stop_reason = "cancelled".into();
                    break;
                }
                if let Ok(mut st) = bench_state().lock() {
                    st.current_step_mbps = tgt_mbps;
                    st.steps = step_results.clone();
                }
                let step_id = ((idx + 1) as u32).min(254);
                let session_id = (run_id << 8) | step_id;
                let mut rtts_us: Vec<u64> = Vec::with_capacity(32);

                // Micro-batch high rates (>=100 Mbps) to avoid Windows waitable timer floor (no 80 us cap!).
                let wire_bytes = (BENCH_PACKET_BYTES + 42) as f64;
                let bytes_per_sec = (tgt_mbps as f64 * 1_000_000.0) / 8.0;
                let raw_interval_us = (wire_bytes / bytes_per_sec) * 1_000_000.0;
                let batch = if raw_interval_us < 120.0 {
                    (120.0 / raw_interval_us).ceil().clamp(2.0, 8.0) as u32
                } else {
                    1
                };
                let tick_interval_us = (raw_interval_us * batch as f64).max(40.0) as u64;

                let t0 = Instant::now();
                let deadline = t0 + Duration::from_millis(step_ms);
                let mut next_send = t0;
                let mut next_ping = t0;
                let mut seq: u32 = 0;
                let mut ping_seq: u32 = 0;
                let mut bytes_sent: u64 = 0;

                while Instant::now() < deadline && !cancel.load(Ordering::Acquire) {
                    let now = Instant::now();
                    if now >= next_ping {
                        let ph = NetBenchHeader {
                            kind: BENCH_KIND_PING,
                            session_id,
                            seq: ping_seq,
                            ts_us: t0.elapsed().as_micros() as u64,
                            payload_len: 0,
                        };
                        let _ = sock.send_to(&ph.encode(), dest);
                        ping_seq = ping_seq.wrapping_add(1);
                        next_ping = now + Duration::from_millis(120);
                    }
                    while let Ok((n, _)) = sock.recv_from(&mut rx_buf) {
                        if let Some(rh) = NetBenchHeader::decode(&rx_buf[..n]) {
                            if rh.kind == BENCH_KIND_PONG && rh.session_id == session_id {
                                let now_us = t0.elapsed().as_micros() as u64;
                                if now_us >= rh.ts_us {
                                    rtts_us.push(now_us - rh.ts_us);
                                }
                            }
                        }
                    }
                    for _ in 0..batch {
                        let dh = NetBenchHeader {
                            kind: BENCH_KIND_DATA,
                            session_id,
                            seq,
                            ts_us: t0.elapsed().as_micros() as u64,
                            payload_len: (BENCH_PACKET_BYTES - NET_BENCH_HEADER_SIZE) as u16,
                        };
                        pkt[..NET_BENCH_HEADER_SIZE].copy_from_slice(&dh.encode());
                        if let Ok(sz) = sock.send_to(&pkt, dest) {
                            bytes_sent += sz as u64;
                            seq = seq.wrapping_add(1);
                        }
                    }
                    next_send += Duration::from_micros(tick_interval_us);
                    let after = Instant::now();
                    if next_send > after {
                        pacer.wait_until(next_send);
                    } else if after.duration_since(next_send) > Duration::from_millis(2) {
                        // Reset early to prevent catch-up bursts that cause artificial loss.
                        next_send = after;
                    }
                }

                let elapsed_s = t0.elapsed().as_secs_f64().max(0.05);
                let sent_mbps = ((bytes_sent as f64 * 8.0) / elapsed_s / 1_000_000.0) as f32;
                let end_hdr = NetBenchHeader {
                    kind: BENCH_KIND_END,
                    session_id,
                    seq,
                    ts_us: bytes_sent,
                    payload_len: 0,
                };
                // Wait briefly for in-flight packets to drain, send END with retries.
                let mut end_acked = false;
                for _ in 0..4 {
                    let _ = sock.send_to(&end_hdr.encode(), dest);
                    let w = Instant::now() + Duration::from_millis(25);
                    while Instant::now() < w {
                        if let Ok((n, _)) = sock.recv_from(&mut rx_buf) {
                            if let Some(rh) = NetBenchHeader::decode(&rx_buf[..n]) {
                                if rh.kind == BENCH_KIND_PONG && rh.session_id == session_id {
                                    end_acked = true;
                                    break;
                                }
                            }
                        }
                    }
                    if end_acked {
                        break;
                    }
                }

                let status_res = crate::obs_bridge::call_bridge(
                    &bridge_host,
                    bridge_port,
                    serde_json::json!({
                        "op": "net_bench_status",
                        "token": bridge_token,
                        "request_id": format!("nb-st-{step_id}-{}", now_unix_ms()),
                        "issued_at_ms": now_unix_ms(),
                        "bench_session_id": session_id,
                    }),
                )
                .ok();
                let (rx_pkts, rx_mbps, lost_pkts, ooo_pkts, max_burst, jit_ms) = match status_res {
                    Some(v) if v["ok"].as_bool() == Some(true) => (
                        v["packets_rx"].as_u64().unwrap_or(0),
                        v["throughput_mbps"].as_f64().unwrap_or(0.0) as f32,
                        v["lost_packets"].as_u64().unwrap_or(0),
                        v["ooo_packets"].as_u64().unwrap_or(0),
                        v["max_burst_loss"].as_u64().unwrap_or(0) as u32,
                        v["jitter_ms"].as_f64().unwrap_or(0.0) as f32,
                    ),
                    _ => (0, 0.0, 0, 0, 0, 0.0),
                };

                let loss_pct = if seq > 0 {
                    let denom = rx_pkts.saturating_add(lost_pkts).max(1) as f64;
                    let actual_lost = lost_pkts.max((seq as u64).saturating_sub(rx_pkts));
                    ((actual_lost as f64 / denom.max(seq as f64)) * 100.0).min(100.0) as f32
                } else {
                    0.0
                };
                let ooo_pct = if rx_pkts > 0 {
                    ((ooo_pkts as f64 / rx_pkts as f64) * 100.0).min(100.0) as f32
                } else {
                    0.0
                };
                rtts_us.sort_unstable();
                let (rtt_avg, rtt_p95) = if !rtts_us.is_empty() {
                    let avg_v = (rtts_us.iter().sum::<u64>() as f64 / rtts_us.len() as f64 / 1000.0) as f32;
                    let p95_idx = ((rtts_us.len() * 95) / 100).min(rtts_us.len() - 1);
                    (avg_v, rtts_us[p95_idx] as f32 / 1000.0)
                } else {
                    (0.0, 0.0)
                };
                all_rtts.extend_from_slice(&rtts_us);
                let bloat = (rtt_p95 - baseline_rtt_ms).max(0.0);
                let (congested, stop_reason) = if rx_pkts == 0 {
                    (true, "no_rx_packets".to_string())
                } else {
                    evaluate_step_congestion(tgt_mbps, sent_mbps, loss_pct, max_burst, ooo_pct, bloat)
                };

                let step_rec = BenchStepResult {
                    target_mbps: tgt_mbps,
                    sent_mbps: (sent_mbps * 100.0).round() / 100.0,
                    throughput_mbps: (rx_mbps * 100.0).round() / 100.0,
                    packets_sent: seq as u64,
                    packets_received: rx_pkts,
                    loss_pct: (loss_pct * 100.0).round() / 100.0,
                    max_burst_loss: max_burst,
                    ooo_packets: ooo_pkts,
                    rtt_avg_ms: (rtt_avg * 100.0).round() / 100.0,
                    rtt_p95_ms: (rtt_p95 * 100.0).round() / 100.0,
                    bufferbloat_ms: (bloat * 100.0).round() / 100.0,
                    jitter_ms: (jit_ms * 100.0).round() / 100.0,
                    congested,
                    stop_reason: stop_reason.clone(),
                };
                agg_sent_pkts += seq as u64;
                agg_rx_pkts += rx_pkts;
                agg_burst = agg_burst.max(max_burst);
                agg_ooo += ooo_pkts;
                if !congested && rx_mbps > best_clean_mbps && loss_pct < 0.5 && max_burst < 2 && bloat < 20.0 {
                    best_clean_mbps = rx_mbps;
                }
                step_results.push(step_rec);

                if congested {
                    final_stop_reason = stop_reason;
                    break;
                }
                if idx + 1 == steps.len() {
                    reached_ceiling = true;
                    final_stop_reason = format!("reached_ceiling_{tgt_mbps}_mbps");
                }
                pacer.wait_us(120_000);
            }

            let _ = crate::obs_bridge::call_bridge(
                &bridge_host,
                bridge_port,
                serde_json::json!({
                    "op": "net_bench_stop",
                    "token": bridge_token,
                    "request_id": format!("nb-stop-{}", now_unix_ms()),
                    "issued_at_ms": now_unix_ms(),
                }),
            );

            let cancelled = cancel.load(Ordering::Acquire);
            all_rtts.sort_unstable();
            let (rtt_min, rtt_avg, rtt_p95) = if !all_rtts.is_empty() {
                let min_v = all_rtts[0] as f32 / 1000.0;
                let avg_v = (all_rtts.iter().sum::<u64>() as f64 / all_rtts.len() as f64 / 1000.0) as f32;
                let p95_idx = ((all_rtts.len() * 95) / 100).min(all_rtts.len() - 1);
                (min_v, avg_v, all_rtts[p95_idx] as f32 / 1000.0)
            } else {
                (0.0, 0.0, 0.0)
            };
            let last_step = step_results.last().cloned().unwrap_or_default();
            let sustainable = best_clean_mbps;
            let safety = if sender_link.is_wifi || obs_is_wifi { 0.80 } else { 0.85 };
            let avail_bw = (sustainable * safety).max(0.0);
            let completed = !cancelled && agg_rx_pkts > 0 && sustainable >= 1.0;

            // Only store valid, uncancelled, low-loss sustainable throughput!
            if completed {
                let kbps = (sustainable * 1000.0) as u32;
                MEASURED_CAPACITY_KBPS.store(kbps, Ordering::Relaxed);
                if let Ok(mut c) = capacity_cache().lock() {
                    *c = CapacityCache {
                        capacity_kbps: kbps,
                        measured_at_ms: now_unix_ms(),
                        adapter_name: sender_link.adapter_name.clone(),
                        local_if_index: sender_link.local_if_index,
                        link_kind: sender_link.link_kind,
                        peer_ip: dest_ip,
                    };
                }
            }

            let res = NetBenchResult {
                running: false,
                completed,
                cancelled,
                error: if !cancelled && agg_rx_pkts == 0 {
                    "No benchmark UDP packets received by OBS (check firewall)".into()
                } else if !cancelled && sustainable < 1.0 {
                    "Link congested even at lowest test step (10 Mbps)".into()
                } else {
                    String::new()
                },
                scope: "lan_internal_only",
                internet_upload_measured: false,
                adaptive,
                current_step_mbps: 0,
                reached_test_ceiling: reached_ceiling && !cancelled,
                stop_reason: final_stop_reason,
                duration_ms: all_t0.elapsed().as_millis() as u64,
                target_mbps: req_ceiling,
                sustainable_mbps: (sustainable * 100.0).round() / 100.0,
                available_bw_mbps: (avail_bw * 100.0).round() / 100.0,
                sent_mbps: last_step.sent_mbps,
                packets_sent: agg_sent_pkts,
                packets_received: agg_rx_pkts,
                loss_pct: last_step.loss_pct,
                max_burst_loss: agg_burst,
                ooo_packets: agg_ooo,
                baseline_rtt_ms: (baseline_rtt_ms * 100.0).round() / 100.0,
                bufferbloat_ms: (rtt_p95 - baseline_rtt_ms).max(0.0),
                rtt_min_ms: (rtt_min * 100.0).round() / 100.0,
                rtt_avg_ms: (rtt_avg * 100.0).round() / 100.0,
                rtt_p95_ms: (rtt_p95 * 100.0).round() / 100.0,
                jitter_ms: last_step.jitter_ms,
                sender_is_wifi: sender_link.is_wifi,
                sender_link_kind: sender_link.link_kind.as_str().to_string(),
                sender_adapter: sender_link.adapter_name,
                sender_link_speed_mbps: sender_link.link_speed_mbps,
                sender_signal_pct: sender_link.signal_pct,
                sender_location_denied: sender_link.location_services_denied,
                obs_is_wifi,
                obs_adapter,
                obs_link_speed_mbps: obs_link_speed,
                obs_signal_pct: obs_signal,
                steps: step_results,
                completed_at_ms: now_unix_ms(),
            };
            push_bench_history(&res);
            if let Ok(mut st) = bench_state().lock() {
                *st = res;
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn finish_bench_err(err: String, sender_link: &pulselink_proto::win_rt::WifiLinkInfo) {
    let res = NetBenchResult {
        running: false,
        completed: false,
        cancelled: false,
        error: err,
        scope: "lan_internal_only",
        sender_is_wifi: sender_link.is_wifi,
        sender_link_kind: sender_link.link_kind.as_str().to_string(),
        sender_adapter: sender_link.adapter_name.clone(),
        sender_link_speed_mbps: sender_link.link_speed_mbps,
        sender_signal_pct: sender_link.signal_pct,
        sender_location_denied: sender_link.location_services_denied,
        completed_at_ms: now_unix_ms(),
        ..Default::default()
    };
    push_bench_history(&res);
    if let Ok(mut st) = bench_state().lock() {
        *st = res;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recommend_and_status_respect_overhead_and_thresholds() {
        let r_low = recommend_stream_profile(12.0, "benchmark", true, false);
        assert_eq!(r_low.max_width, 1280);
        assert_eq!(r_low.fps, 60);
        assert!(r_low.bitrate_kbps < 7_000, "must reserve audio+FEC+headroom");
        let r_mid = recommend_stream_profile(20.0, "benchmark", true, false);
        assert_eq!(r_mid.max_width, 1920);
        assert_eq!(r_mid.fps, 60);
        let r_hi = recommend_stream_profile(40.0, "benchmark", true, false);
        assert_eq!(r_hi.max_width, 1920);
        assert_eq!(r_hi.fps, 120);
        assert!(r_hi.bitrate_kbps <= 32_000);

        assert_eq!(classify_network_status(8.0, 20.0, 0.0, 5.0, 0), "good");
        assert_eq!(classify_network_status(17.0, 20.0, 0.0, 5.0, 0), "congested");
        assert_eq!(classify_network_status(10.0, 20.0, 2.5, 5.0, 0), "overloaded");
        assert_eq!(classify_network_status(10.0, 20.0, 0.0, 50.0, 0), "overloaded");
        assert_eq!(classify_network_status(5.0, 20.0, 0.0, 2.0, 1), "overloaded");
    }

    #[test]
    fn adaptive_ladder_steps_up_to_200_and_stops_on_congestion() {
        assert_eq!(plan_adaptive_steps(200, 1000), vec![10, 20, 30, 40, 60, 80, 100, 150, 200]);
        assert_eq!(plan_adaptive_steps(200, 100), vec![10, 20, 30, 40, 60, 80, 85]);
        assert_eq!(evaluate_step_congestion(40, 39.5, 0.1, 0, 0.0, 5.0).0, false);
        assert!(evaluate_step_congestion(40, 39.5, 1.2, 0, 0.0, 5.0).0);
        assert!(evaluate_step_congestion(60, 59.0, 0.0, 3, 0.0, 5.0).0);
        assert!(evaluate_step_congestion(60, 59.0, 0.0, 0, 0.0, 35.0).0);
        assert!(evaluate_step_congestion(150, 100.0, 0.0, 0, 0.0, 2.0).0);
    }
}
