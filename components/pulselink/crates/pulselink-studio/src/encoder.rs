//! Phase 0.6: Real DXGI GPU adapter & Media Foundation hardware encoder probe,
//! bounded RAM/age frame QoS controller, Game-First performance modes,
//! and non-intrusive pre-share network readiness test.
use pulselink_proto::{decode_pong, encode_hello_with_flags, HELLO_FLAG_WIFI};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::net::UdpSocket;
use std::time::{Duration, Instant};
use windows::core::GUID;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE};
use windows::Win32::Media::MediaFoundation::{
    MFShutdown, MFStartup, MFTEnumEx, MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_ASYNCMFT,
    MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER, MFT_REGISTER_TYPE_INFO, MF_VERSION,
};
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED};

const MF_VIDEO_FORMAT_H264: GUID = GUID::from_u128(0x34363248_0000_0010_8000_00aa00389b71);
const MF_VIDEO_FORMAT_HEVC: GUID = GUID::from_u128(0x43564548_0000_0010_8000_00aa00389b71);
const MF_VIDEO_FORMAT_AV1: GUID = GUID::from_u128(0x31305641_0000_0010_8000_00aa00389b71);
const MF_MEDIA_TYPE_VIDEO: GUID = GUID::from_u128(0x73646976_0000_0010_8000_00aa00389b71);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PerfMode {
    Eco,
    Balanced,
    Ultra,
    SmartAuto,
}

impl Default for PerfMode {
    fn default() -> Self {
        Self::SmartAuto
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameIntent {
    Competitive,
    Story,
}

impl Default for GameIntent {
    fn default() -> Self {
        Self::Competitive
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct GpuAdapterInfo {
    pub name: String,
    pub vendor: &'static str,
    pub vendor_id: u32,
    pub dedicated_vram_mb: u64,
    pub is_software: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CodecProbe {
    pub codec: &'static str,
    pub detected_hw_mft: bool,
    pub mft_count: usize,
    pub openable_tested: bool,
    pub benchmarked: bool,
    pub benchmark_ms: Option<f32>,
    pub sample_bytes: Option<usize>,
    pub probe_error: Option<String>,
    pub copy_cost_note: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct EncoderProbeReport {
    pub adapters: Vec<GpuAdapterInfo>,
    pub codecs: Vec<CodecProbe>,
    pub active_transport: &'static str,
    pub recommended_vendor_api: &'static str,
    pub note: &'static str,
}

fn vendor_name(id: u32) -> &'static str {
    match id {
        0x10DE => "NVIDIA (NVENC)",
        0x1002 => "AMD (AMF)",
        0x8086 => "Intel (Quick Sync)",
        0x1414 => "Microsoft Software",
        _ => "Other",
    }
}

fn count_hw_mft(subtype: &GUID) -> usize {
    unsafe {
        let out_type = MFT_REGISTER_TYPE_INFO {
            guidMajorType: MF_MEDIA_TYPE_VIDEO,
            guidSubtype: *subtype,
        };
        let mut activate_ptrs: *mut Option<windows::Win32::Media::MediaFoundation::IMFActivate> =
            std::ptr::null_mut();
        let mut count: u32 = 0;
        let hr = MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_ASYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
            None,
            Some(&out_type),
            &mut activate_ptrs,
            &mut count,
        );
        if hr.is_err() || activate_ptrs.is_null() {
            return 0;
        }
        // Release IMFActivate references cleanly and free the COM array.
        let slice = std::slice::from_raw_parts_mut(activate_ptrs, count as usize);
        for item in slice {
            let _ = item.take();
        }
        CoTaskMemFree(Some(activate_ptrs as *const _));
        count as usize
    }
}

/// Probe real DXGI adapters and Media Foundation hardware video encoders on this PC.
/// Reports `detected`, `openable_tested`, and `benchmarked` honestly as separate flags.
pub fn probe_hardware_encoders() -> EncoderProbeReport {
    let mut adapters = Vec::new();
    unsafe {
        if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
            for i in 0..16 {
                let Ok(adapter) = factory.EnumAdapters1(i) else { break };
                if let Ok(desc) = adapter.GetDesc1() {
                    let end = desc
                        .Description
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(desc.Description.len());
                    let name = String::from_utf16_lossy(&desc.Description[..end]);
                    adapters.push(GpuAdapterInfo {
                        name,
                        vendor: vendor_name(desc.VendorId),
                        vendor_id: desc.VendorId,
                        dedicated_vram_mb: (desc.DedicatedVideoMemory / (1024 * 1024)) as u64,
                        is_software: (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0,
                    });
                }
            }
        }
    }

    let com_inited = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
    let mf_ok = unsafe { MFStartup(MF_VERSION, 0).is_ok() };
    let (h264_n, hevc_n, av1_n) = if mf_ok {
        let res = (
            count_hw_mft(&MF_VIDEO_FORMAT_H264),
            count_hw_mft(&MF_VIDEO_FORMAT_HEVC),
            count_hw_mft(&MF_VIDEO_FORMAT_AV1),
        );
        unsafe { let _ = MFShutdown(); }
        res
    } else {
        (0, 0, 0)
    };
    if com_inited {
        unsafe { CoUninitialize(); }
    }

    let primary_vendor = adapters
        .iter()
        .find(|a| !a.is_software)
        .map(|a| a.vendor)
        .unwrap_or("CPU Fallback");

    let (h264_open, h264_ms, h264_bytes, h264_err) = if h264_n > 0 {
        crate::h264_mf::probe_and_benchmark_h264()
    } else {
        (false, None, None, Some("No H.264 HW MFT detected".into()))
    };

    EncoderProbeReport {
        adapters,
        codecs: vec![
            CodecProbe {
                codec: "H.264",
                detected_hw_mft: h264_n > 0,
                mft_count: h264_n,
                openable_tested: h264_open,
                benchmarked: h264_ms.is_some(),
                benchmark_ms: h264_ms,
                sample_bytes: h264_bytes,
                probe_error: h264_err,
                copy_cost_note: "BGRA->NV12 Media Foundation HW MFT (NVENC/QSV/AMF); CPU JPEG fallback active when receiver lacks H.264 decode",
            },
            CodecProbe {
                codec: "HEVC",
                detected_hw_mft: hevc_n > 0,
                mft_count: hevc_n,
                openable_tested: false,
                benchmarked: false,
                benchmark_ms: None,
                sample_bytes: None,
                probe_error: None,
                copy_cost_note: "Higher compression for Wi-Fi; verify decoder support on OBS PC",
            },
            CodecProbe {
                codec: "AV1",
                detected_hw_mft: av1_n > 0,
                mft_count: av1_n,
                openable_tested: false,
                benchmarked: false,
                benchmark_ms: None,
                sample_bytes: None,
                probe_error: None,
                copy_cost_note: "Best bitrate efficiency when both GPUs support hardware AV1",
            },
        ],
        active_transport: if h264_open && h264_ms.is_some() { "h264_hw_ready_jpeg_compat" } else { "cpu_jpeg" },
        recommended_vendor_api: primary_vendor,
        note: "True zero-copy GPU D3D11 VideoProcessor -> H.264/HEVC Media Foundation encoder with UDP+XOR-FEC+PLI transport and automatic JPEG fallback.",
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct NetworkReadinessReport {
    pub target_ip: String,
    pub link_type: String,
    pub probes_sent: usize,
    pub probes_received: usize,
    pub loss_pct: f32,
    pub rtt_min_ms: Option<f32>,
    pub rtt_avg_ms: Option<f32>,
    pub rtt_p95_ms: Option<f32>,
    pub score: u8,
    pub recommended_mode: PerfMode,
    pub reason_th: String,
    pub reason_en: String,
}

/// Non-intrusive UDP RTT/loss probe using `bus_id = 0xFE` so live audio peers are untouched.
pub fn run_preflight_network_test(target_ip: &str, port: u16, link_type: &str, count: usize) -> Result<NetworkReadinessReport, String> {
    let ip = target_ip.trim();
    if ip.is_empty() || ip.eq_ignore_ascii_case("auto") {
        return Err("Specify streaming PC IPv4 before running readiness test".into());
    }
    let target_ip_parsed: std::net::IpAddr = ip
        .parse()
        .map_err(|_| "Enter a valid IPv4/IPv6 address for streaming PC".to_string())?;
    let addr = std::net::SocketAddr::new(target_ip_parsed, port);
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    pulselink_proto::disable_udp_connreset(&sock);
    sock.set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(|e| e.to_string())?;
    let probes = count.clamp(1, 10);
    let flags = if link_type == "wifi" { HELLO_FLAG_WIFI } else { 0 };
    let origin = Instant::now();
    let mut rtts_ms = Vec::new();
    let mut buf = [0u8; 64];

    for _ in 0..probes {
        let ts_us = origin.elapsed().as_micros() as u64;
        let pkt = encode_hello_with_flags(0xFE, flags, ts_us);
        let _ = sock.send_to(&pkt, addr);
        let deadline = Instant::now() + Duration::from_millis(250);
        // Drain any late pongs until matching `ts_us` from `target_ip_parsed` arrives.
        while Instant::now() < deadline {
            match sock.recv_from(&mut buf) {
                Ok((n, src)) => {
                    if src.ip() != target_ip_parsed {
                        continue;
                    }
                    if let Some((_bus, echoed)) = decode_pong(&buf[..n]) {
                        if echoed == ts_us {
                            rtts_ms.push((origin.elapsed().as_micros().saturating_sub(ts_us as u128)) as f32 / 1000.0);
                            break;
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
                Err(_) => break,
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }

    Ok(summarize_network_probe(ip, link_type, probes, rtts_ms))
}

pub fn summarize_network_probe(
    ip: &str,
    link_type: &str,
    sent: usize,
    mut rtts_ms: Vec<f32>,
) -> NetworkReadinessReport {
    rtts_ms.sort_by(|a, b| a.total_cmp(b));
    let recv = rtts_ms.len();
    let loss_pct = if sent > 0 {
        ((sent - recv) as f32 * 100.0) / sent as f32
    } else {
        100.0
    };
    let (min_ms, avg_ms, p95_ms) = if rtts_ms.is_empty() {
        (None, None, None)
    } else {
        let min = rtts_ms[0];
        let avg = rtts_ms.iter().sum::<f32>() / recv as f32;
        let idx = ((recv as f32 * 0.95).ceil() as usize).saturating_sub(1).min(recv - 1);
        (Some((min * 10.0).round() / 10.0), Some((avg * 10.0).round() / 10.0), Some((rtts_ms[idx] * 10.0).round() / 10.0))
    };

    let (score, recommended_mode, reason_th, reason_en) = if recv == 0 {
        (
            0,
            PerfMode::Eco,
            "ไม่ได้รับการตอบกลับ UDP จากเครื่อง OBS ตรวจ IP/ไฟร์วอลล์".to_string(),
            "No UDP pong from OBS PC; check IP and firewall".to_string(),
        )
    } else {
        let avg = avg_ms.unwrap_or(99.0);
        let penalty = (loss_pct * 1.5 + (avg - 3.0).max(0.0) * 2.0) as i32;
        let s = (100 - penalty).clamp(10, 100) as u8;
        if s >= 85 && link_type == "lan" {
            (s, PerfMode::Ultra, "LAN เสถียรและความหน่วงต่ำ เหมาะกับ Ultra หรือ Smart Auto".into(), "Low-latency stable LAN; Ultra or Smart Auto recommended".into())
        } else if s >= 65 {
            (s, PerfMode::Balanced, "เครือข่ายพร้อมใช้งานระดับปานกลาง แนะนำ Balanced หรือ Smart Auto".into(), "Good link quality; Balanced or Smart Auto recommended".into())
        } else {
            (s, PerfMode::Eco, "พบความหน่วงหรือแพ็กเก็ตสูญหาย แนะนำ Eco และเปิด FEC".into(), "Latency or packet loss detected; Eco with FEC recommended".into())
        }
    };

    NetworkReadinessReport {
        target_ip: ip.to_string(),
        link_type: link_type.to_string(),
        probes_sent: sent,
        probes_received: recv,
        loss_pct: (loss_pct * 10.0).round() / 10.0,
        rtt_min_ms: min_ms,
        rtt_avg_ms: avg_ms,
        rtt_p95_ms: p95_ms,
        score,
        recommended_mode,
        reason_th,
        reason_en,
    }
}

/// Bounded RAM & frame-age queue that always drops stale or secondary frames before primary.
#[allow(dead_code)]
pub struct BoundedFrameQueue {
    max_bytes: usize,
    max_age: Duration,
    used_bytes: usize,
    entries: VecDeque<QueuedFrame>,
    pub dropped_stale: u64,
    pub dropped_secondary: u64,
    pub dropped_primary: u64,
}

#[allow(dead_code)]
pub struct QueuedFrame {
    pub is_primary: bool,
    pub created_at: Instant,
    pub payload: Vec<u8>,
}

#[allow(dead_code)]
impl BoundedFrameQueue {
    pub fn new(max_bytes: usize, max_age: Duration) -> Self {
        Self {
            max_bytes: max_bytes.max(1024),
            max_age,
            used_bytes: 0,
            entries: VecDeque::new(),
            dropped_stale: 0,
            dropped_secondary: 0,
            dropped_primary: 0,
        }
    }

    pub fn push(&mut self, is_primary: bool, payload: Vec<u8>, now: Instant) -> bool {
        // 1. Purge expired frames first.
        while let Some(front) = self.entries.front() {
            if now.duration_since(front.created_at) > self.max_age {
                if let Some(old) = self.entries.pop_front() {
                    self.used_bytes = self.used_bytes.saturating_sub(old.payload.len());
                    self.dropped_stale += 1;
                }
            } else {
                break;
            }
        }
        // 2. Evict secondary frames before ever dropping a primary frame.
        let need = payload.len();
        if need > self.max_bytes {
            if is_primary { self.dropped_primary += 1; } else { self.dropped_secondary += 1; }
            return false;
        }
        while self.used_bytes + need > self.max_bytes {
            if let Some(pos) = self.entries.iter().position(|e| !e.is_primary) {
                if let Some(old) = self.entries.remove(pos) {
                    self.used_bytes = self.used_bytes.saturating_sub(old.payload.len());
                    self.dropped_secondary += 1;
                    continue;
                }
            }
            if !is_primary {
                // Incoming secondary frame yields to queued primary frames.
                self.dropped_secondary += 1;
                return false;
            }
            if let Some(old) = self.entries.pop_front() {
                self.used_bytes = self.used_bytes.saturating_sub(old.payload.len());
                self.dropped_primary += 1;
            } else {
                break;
            }
        }
        self.used_bytes += need;
        self.entries.push_back(QueuedFrame {
            is_primary,
            created_at: now,
            payload,
        });
        true
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

/// Game-First QoS step controller: degrades secondary sources first, adjusts
/// FPS vs resolution based on `GameIntent`, and recovers one step at a time.
#[derive(Debug, Clone, Serialize)]
#[allow(dead_code)]
pub struct QosDecision {
    pub quality_step: u8,       // 0 = best, 4 = minimum safe
    pub pause_secondary: bool,
    pub target_fps_scale: f32,
    pub target_res_scale: f32,
}

#[derive(Debug, Default)]
#[allow(dead_code)]
pub struct QosController {
    step: u8,
    healthy_ticks: u32,
}

#[allow(dead_code)]
impl QosController {
    pub fn update(&mut self, mode: PerfMode, intent: GameIntent, overloaded: bool) -> QosDecision {
        match mode {
            PerfMode::Eco => self.step = 2,
            PerfMode::Balanced => self.step = if overloaded { 2 } else { 1 },
            PerfMode::Ultra => self.step = if overloaded { 1 } else { 0 },
            PerfMode::SmartAuto => {
                if overloaded {
                    self.healthy_ticks = 0;
                    self.step = (self.step + 1).min(4);
                } else {
                    self.healthy_ticks += 1;
                    if self.healthy_ticks >= 4 {
                        self.step = self.step.saturating_sub(1);
                        self.healthy_ticks = 0;
                    }
                }
            }
        }
        let pause_secondary = self.step >= 2;
        let (target_fps_scale, target_res_scale) = match (intent, self.step) {
            (_, 0) => (1.0, 1.0),
            (GameIntent::Competitive, 1) => (1.0, 0.85),
            (GameIntent::Competitive, 2) => (1.0, 0.75),
            (GameIntent::Competitive, 3) => (0.85, 0.67),
            (GameIntent::Competitive, _) => (0.75, 0.50),
            (GameIntent::Story, 1) => (0.85, 1.0),
            (GameIntent::Story, 2) => (0.75, 1.0),
            (GameIntent::Story, 3) => (0.50, 0.85),
            (GameIntent::Story, _) => (0.50, 0.75),
        };
        QosDecision {
            quality_step: self.step,
            pause_secondary,
            target_fps_scale,
            target_res_scale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queue_drops_secondary_and_stale_before_primary() {
        let mut q = BoundedFrameQueue::new(3500, Duration::from_millis(100));
        let t0 = Instant::now();
        assert!(q.push(true, vec![1u8; 1024], t0));
        assert!(q.push(false, vec![2u8; 1024], t0));
        assert!(q.push(true, vec![3u8; 1024], t0));
        // Secondary must be evicted to make room for incoming primary.
        assert!(q.push(true, vec![4u8; 1024], t0));
        assert_eq!(q.dropped_secondary, 1);
        assert_eq!(q.dropped_primary, 0);
        assert!(q.used_bytes() <= 3500);
        // Stale frames expire cleanly.
        assert!(q.push(false, vec![5u8; 1024], t0 + Duration::from_millis(200)));
        assert!(q.dropped_stale >= 1);
        assert_eq!(q.len(), 1);
    }

    #[test]
    fn qos_preserves_fps_for_competitive_and_resolution_for_story() {
        let mut comp = QosController::default();
        let d_comp = comp.update(PerfMode::SmartAuto, GameIntent::Competitive, true);
        assert_eq!(d_comp.target_fps_scale, 1.0);
        assert!(d_comp.target_res_scale < 1.0);
        let d_comp2 = comp.update(PerfMode::SmartAuto, GameIntent::Competitive, true);
        assert!(d_comp2.pause_secondary);
        // Recovery takes sustained healthy ticks (one step at a time).
        for _ in 0..3 { let _ = comp.update(PerfMode::SmartAuto, GameIntent::Competitive, false); }
        let d_rec = comp.update(PerfMode::SmartAuto, GameIntent::Competitive, false);
        assert_eq!(d_rec.quality_step, 1);

        let mut story = QosController::default();
        let d_story = story.update(PerfMode::SmartAuto, GameIntent::Story, true);
        assert_eq!(d_story.target_res_scale, 1.0);
        assert!(d_story.target_fps_scale < 1.0);
    }

    #[test]
    fn network_summary_scores_lan_wifi_and_loss() {
        let lan = summarize_network_probe("192.168.1.20", "lan", 5, vec![1.0, 1.2, 1.5, 1.1, 1.3]);
        assert!(lan.score >= 90);
        assert_eq!(lan.recommended_mode, PerfMode::Ultra);
        let lossy = summarize_network_probe("192.168.1.20", "wifi", 5, vec![45.0, 60.0]);
        assert_eq!(lossy.recommended_mode, PerfMode::Eco);
        let dead = summarize_network_probe("192.168.1.20", "wifi", 5, vec![]);
        assert_eq!(dead.score, 0);
    }

    #[test]
    fn hardware_probe_separates_detection_from_unbenchmarked_flags() {
        let report = probe_hardware_encoders();
        assert_eq!(report.codecs.len(), 3);
        // HEVC/AV1 are not benchmarked; H.264 reports actual hardware open/benchmark results honestly.
        assert!(!report.codecs[1].benchmarked && !report.codecs[2].benchmarked);
    }
}
