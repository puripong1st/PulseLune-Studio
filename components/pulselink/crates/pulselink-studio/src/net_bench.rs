//! Real LAN UDP bandwidth benchmark, 60-second network telemetry ring, and profile advisor.
//! Never auto-runs during live streaming; runs only on explicit user action and supports cancel.

use pulselink_proto::{
    fec_overhead_ratio,
    win_rt::{query_wifi_link_info, HiResTimer},
    NetBenchHeader, BENCH_KIND_DATA, BENCH_KIND_END, BENCH_KIND_PING, BENCH_KIND_PONG,
    NET_BENCH_HEADER_SIZE,
};
use serde::Serialize;
use std::collections::VecDeque;
use std::net::{SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MAX_NET_SAMPLES: usize = 60;
const BENCH_PACKET_BYTES: usize = 1200;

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
pub struct NetBenchResult {
    pub running: bool,
    pub completed: bool,
    pub cancelled: bool,
    pub error: String,
    pub scope: &'static str,
    pub internet_upload_measured: bool,
    pub duration_ms: u64,
    pub target_mbps: u32,
    pub sustainable_mbps: f32,
    pub sent_mbps: f32,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub loss_pct: f32,
    pub max_burst_loss: u32,
    pub ooo_packets: u64,
    pub rtt_min_ms: f32,
    pub rtt_avg_ms: f32,
    pub rtt_p95_ms: f32,
    pub jitter_ms: f32,
    pub sender_is_wifi: bool,
    pub sender_adapter: String,
    pub sender_link_speed_mbps: u32,
    pub sender_signal_pct: u32,
    pub obs_is_wifi: bool,
    pub obs_adapter: String,
    pub obs_link_speed_mbps: u32,
    pub obs_signal_pct: u32,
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

static MEASURED_CAPACITY_KBPS: AtomicU32 = AtomicU32::new(0);
static BENCH_CANCEL: OnceLock<Arc<AtomicBool>> = OnceLock::new();

fn cancel_flag() -> &'static Arc<AtomicBool> {
    BENCH_CANCEL.get_or_init(|| Arc::new(AtomicBool::new(false)))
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

#[inline]
pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn measured_capacity_bps() -> u32 {
    MEASURED_CAPACITY_KBPS.load(Ordering::Relaxed).saturating_mul(1000)
}

pub fn push_net_sample(sample: NetSample) {
    if let Ok(mut ring) = samples_ring().lock() {
        if ring.len() >= MAX_NET_SAMPLES {
            ring.pop_front();
        }
        ring.push_back(sample);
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

/// Compute a safe stream profile from measured LAN capacity while reserving Audio + FEC + protocol headroom.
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
    // Reserve 20% headroom on Wi-Fi (15% LAN) for spikes/jitter.
    let usable_mbps = (eff_cap * if is_wifi { 0.80 } else { 0.85 } - audio_reserve_mbps).max(4.0);
    let safe_video_mbps = (usable_mbps / ovh).clamp(4.0, if is_wifi { 30.0 } else { 55.0 });
    let hevc_bonus = if is_hevc { 1.2 } else { 1.0 };
    let eff_quality_mbps = safe_video_mbps * hevc_bonus;

    let (max_width, fps, reason) = if eff_quality_mbps >= 18.0 {
        (1920, if is_wifi { 120 } else { 120 }, "Capacity supports 1080p120 with headroom")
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
    let wifi = query_wifi_link_info();
    let history: Vec<NetSample> = samples_ring()
        .lock()
        .map(|r| r.iter().cloned().collect())
        .unwrap_or_default();
    let latest = history.last().cloned();
    let bench = bench_state().lock().map(|b| b.clone()).unwrap_or_default();
    let rec = current_recommend(is_wifi || wifi.is_wifi, is_hevc);
    serde_json::json!({
        "ok": true,
        "streaming": streaming,
        "scope": "lan_internal_only",
        "internet_upload_measured": false,
        "adapter": {
            "is_wifi": wifi.is_wifi,
            "name": wifi.adapter_name,
            "link_speed_mbps": wifi.link_speed_mbps,
            "signal_pct": wifi.signal_pct,
            "rx_rate_mbps": wifi.rx_rate_mbps,
            "tx_rate_mbps": wifi.tx_rate_mbps,
        },
        "measured_capacity_mbps": (MEASURED_CAPACITY_KBPS.load(Ordering::Relaxed) as f32) / 1000.0,
        "latest": latest,
        "history": history,
        "bench": bench,
        "recommended": rec,
    })
}

pub fn export_network_jsonl() -> Vec<u8> {
    let mut out = String::new();
    if let Ok(b) = bench_state().lock() {
        if b.completed {
            out.push_str(&serde_json::json!({ "event": "benchmark", "data": *b }).to_string());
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

pub fn start_network_benchmark(
    bridge_host: String,
    bridge_port: u16,
    bridge_token: String,
    duration_ms: u64,
    target_mbps: u32,
) -> Result<(), String> {
    if bridge_host.trim().is_empty() {
        return Err("OBS Bridge host not configured".into());
    }
    if bridge_token.trim().is_empty() {
        return Err("OBS Control Bridge not paired; pair OBS PC first to run UDP speed test".into());
    }
    {
        let mut st = bench_state().lock().unwrap_or_else(|e| e.into_inner());
        if st.running {
            return Err("Benchmark already running".into());
        }
        cancel_flag().store(false, Ordering::Release);
        *st = NetBenchResult {
            running: true,
            scope: "lan_internal_only",
            duration_ms: duration_ms.clamp(1500, 5000),
            target_mbps: target_mbps.clamp(5, 80),
            ..Default::default()
        };
    }

    let dur_ms = duration_ms.clamp(1500, 5000);
    let tgt_mbps = target_mbps.clamp(5, 80);
    let cancel = cancel_flag().clone();

    thread::Builder::new()
        .name("pulselune-net-bench-tx".into())
        .spawn(move || {
            let sender_wifi = query_wifi_link_info();
            let start_res = crate::obs_bridge::call_bridge(
                &bridge_host,
                bridge_port,
                serde_json::json!({
                    "op": "net_bench_start",
                    "token": bridge_token,
                    "request_id": format!("nb-start-{}", now_unix_ms()),
                    "issued_at_ms": now_unix_ms(),
                    "bench_duration_ms": dur_ms,
                }),
            );
            let start_val = match start_res {
                Ok(v) if v["ok"].as_bool() == Some(true) => v,
                Ok(v) => {
                    finish_bench_err(v["error"].as_str().unwrap_or("OBS rejected net_bench_start").to_string(), &sender_wifi);
                    return;
                }
                Err(e) => {
                    finish_bench_err(format!("OBS Bridge unreachable: {e}"), &sender_wifi);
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
                finish_bench_err("Invalid benchmark target address".into(), &sender_wifi);
                return;
            };
            let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
                finish_bench_err("Failed to bind benchmark UDP socket".into(), &sender_wifi);
                return;
            };
            pulselink_proto::tune_video_udp_socket(&sock, 512 * 1024, 128 * 1024);
            let _ = sock.set_read_timeout(Some(Duration::from_millis(5)));

            let pacer = HiResTimer::new();
            let session_id = (now_unix_ms() & 0xFFFF_FFFF) as u32;
            let mut pkt = vec![0x5Au8; BENCH_PACKET_BYTES];
            let mut rtts_us: Vec<u64> = Vec::with_capacity(64);
            let mut rx_buf = [0u8; 64];

            let bytes_per_sec = (tgt_mbps as f64 * 1_000_000.0) / 8.0;
            let pkt_interval_us = ((BENCH_PACKET_BYTES as f64 / bytes_per_sec) * 1_000_000.0).max(80.0) as u64;
            let t0 = Instant::now();
            let deadline = t0 + Duration::from_millis(dur_ms);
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
                    if n >= NET_BENCH_HEADER_SIZE {
                        if let Some(rh) = NetBenchHeader::decode(&rx_buf[..n]) {
                            if rh.kind == BENCH_KIND_PONG && rh.session_id == session_id {
                                let now_us = t0.elapsed().as_micros() as u64;
                                if now_us >= rh.ts_us {
                                    rtts_us.push(now_us - rh.ts_us);
                                }
                            }
                        }
                    }
                }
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
                next_send += Duration::from_micros(pkt_interval_us);
                let after = Instant::now();
                if next_send > after {
                    pacer.wait_until(next_send);
                } else if after.duration_since(next_send) > Duration::from_millis(20) {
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
            for _ in 0..3 {
                let _ = sock.send_to(&end_hdr.encode(), dest);
                pacer.wait_us(15_000);
            }
            let cancelled = cancel.load(Ordering::Acquire);
            let status_res = crate::obs_bridge::call_bridge(
                &bridge_host,
                bridge_port,
                serde_json::json!({
                    "op": if cancelled { "net_bench_stop" } else { "net_bench_status" },
                    "token": bridge_token,
                    "request_id": format!("nb-st-{}", now_unix_ms()),
                    "issued_at_ms": now_unix_ms(),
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
                let actual_lost = (seq as u64).saturating_sub(rx_pkts).max(lost_pkts);
                ((actual_lost as f64 / seq as f64) * 100.0).min(100.0) as f32
            } else {
                0.0
            };
            rtts_us.sort_unstable();
            let (rtt_min, rtt_avg, rtt_p95) = if !rtts_us.is_empty() {
                let min_v = rtts_us[0] as f32 / 1000.0;
                let avg_v = (rtts_us.iter().sum::<u64>() as f64 / rtts_us.len() as f64 / 1000.0) as f32;
                let p95_idx = ((rtts_us.len() * 95) / 100).min(rtts_us.len() - 1);
                let p95_v = rtts_us[p95_idx] as f32 / 1000.0;
                (min_v, avg_v, p95_v)
            } else {
                (0.0, 0.0, 0.0)
            };

            if !cancelled && rx_mbps > 1.0 {
                MEASURED_CAPACITY_KBPS.store((rx_mbps * 1000.0) as u32, Ordering::Relaxed);
            }
            if let Ok(mut st) = bench_state().lock() {
                *st = NetBenchResult {
                    running: false,
                    completed: !cancelled && rx_pkts > 0,
                    cancelled,
                    error: if !cancelled && rx_pkts == 0 {
                        "No benchmark UDP packets received by OBS (check firewall)".into()
                    } else {
                        String::new()
                    },
                    scope: "lan_internal_only",
                    internet_upload_measured: false,
                    duration_ms: (elapsed_s * 1000.0) as u64,
                    target_mbps: tgt_mbps,
                    sustainable_mbps: (rx_mbps * 100.0).round() / 100.0,
                    sent_mbps: (sent_mbps * 100.0).round() / 100.0,
                    packets_sent: seq as u64,
                    packets_received: rx_pkts,
                    loss_pct: (loss_pct * 100.0).round() / 100.0,
                    max_burst_loss: max_burst,
                    ooo_packets: ooo_pkts,
                    rtt_min_ms: (rtt_min * 100.0).round() / 100.0,
                    rtt_avg_ms: (rtt_avg * 100.0).round() / 100.0,
                    rtt_p95_ms: (rtt_p95 * 100.0).round() / 100.0,
                    jitter_ms: (jit_ms * 100.0).round() / 100.0,
                    sender_is_wifi: sender_wifi.is_wifi,
                    sender_adapter: sender_wifi.adapter_name,
                    sender_link_speed_mbps: sender_wifi.link_speed_mbps,
                    sender_signal_pct: sender_wifi.signal_pct,
                    obs_is_wifi,
                    obs_adapter,
                    obs_link_speed_mbps: obs_link_speed,
                    obs_signal_pct: obs_signal,
                    completed_at_ms: now_unix_ms(),
                };
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn finish_bench_err(err: String, sender_wifi: &pulselink_proto::win_rt::WifiLinkInfo) {
    if let Ok(mut st) = bench_state().lock() {
        *st = NetBenchResult {
            running: false,
            completed: false,
            cancelled: false,
            error: err,
            scope: "lan_internal_only",
            sender_is_wifi: sender_wifi.is_wifi,
            sender_adapter: sender_wifi.adapter_name.clone(),
            sender_link_speed_mbps: sender_wifi.link_speed_mbps,
            sender_signal_pct: sender_wifi.signal_pct,
            completed_at_ms: now_unix_ms(),
            ..Default::default()
        };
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
        assert!(r_hi.bitrate_kbps <= 30_000);

        assert_eq!(classify_network_status(8.0, 20.0, 0.0, 5.0, 0), "good");
        assert_eq!(classify_network_status(17.0, 20.0, 0.0, 5.0, 0), "congested");
        assert_eq!(classify_network_status(10.0, 20.0, 2.5, 5.0, 0), "overloaded");
        assert_eq!(classify_network_status(10.0, 20.0, 0.0, 50.0, 0), "overloaded");
        assert_eq!(classify_network_status(5.0, 20.0, 0.0, 2.0, 1), "overloaded");
    }
}
