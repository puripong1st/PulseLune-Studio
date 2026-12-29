//! PulseLink ultra-low-latency LAN audio wire protocol.
//!
//! - `PLK1`: 48 kHz 16-bit PCM (5.0 ms = 240 samples/frame) + optional XOR-2 FEC parity
//! - `PLKH`: Outbound OBS -> Sender heartbeat + RTT timestamp echo (punches Public Wi-Fi Firewall)
//! - `PLKP`: Sender -> OBS pong carrying echoed timestamp for millisecond RTT calculation
//! - `PLKD`: LAN Auto-Discovery UDP broadcast beacon (port 48309)

pub const MAGIC_AUDIO: [u8; 4] = *b"PLK1";
pub const MAGIC_HELLO: [u8; 4] = *b"PLKH";
pub const MAGIC_PONG: [u8; 4] = *b"PLKP";
pub const MAGIC_DISCOVER: [u8; 4] = *b"PLKD";
pub const MAGIC_CAM: [u8; 4] = *b"PLKC";

pub const HEADER_SIZE: usize = 16;
pub const HELLO_SIZE: usize = 16;
pub const CAM_HEADER_SIZE: usize = 20;

pub const CAM_FLAG_PRIVACY_MUTED: u8 = 1 << 0;
pub const CAM_FLAG_MIRROR: u8 = 1 << 1;
pub const CAM_FLAG_H264: u8 = 1 << 2;
pub const CAM_FLAG_HEVC: u8 = 1 << 3;
pub const CAM_FLAG_KEYFRAME: u8 = 1 << 4;

/// Optional flags in `VideoCtrlPacket::flags` (`PLKR HELLO`).
pub const VCTRL_FLAG_WIFI: u16 = 1 << 0;

// Video capability & multi-source negotiation flags (Phase 0.5+)
pub const VIDEO_CAP_SINGLE: u32 = 1 << 0;
pub const VIDEO_CAP_MULTI_SCREEN: u32 = 1 << 1;
pub const VIDEO_CAP_PRIVACY_MASK: u32 = 1 << 2;
pub const VIDEO_CAP_WINDOW_LOCK: u32 = 1 << 3;
pub const VIDEO_CAP_REGION: u32 = 1 << 4;
pub const MAX_MULTI_SCREEN_SLOTS: usize = 4;

/// Normalize a screen/video source identifier (`[a-z0-9_-]{1,24}`, default `"primary"`).
pub fn normalize_source_id(raw: &str) -> String {
    let clean: String = raw
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(24)
        .collect();
    if clean.is_empty() {
        "primary".to_string()
    } else {
        clean
    }
}

/// Extract a query parameter value from a URL query string without allocating.
pub fn extract_query_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        if k == key { Some(v) } else { None }
    })
}

/// Bitmask of supported video capture capabilities advertised to OBS receivers.
pub fn video_capabilities_flags(multi_enabled: bool) -> u32 {
    let mut caps = VIDEO_CAP_SINGLE | VIDEO_CAP_PRIVACY_MASK | VIDEO_CAP_WINDOW_LOCK | VIDEO_CAP_REGION;
    if multi_enabled {
        caps |= VIDEO_CAP_MULTI_SCREEN;
    }
    caps
}
pub const SAMPLE_RATE: u32 = 48_000;
pub const FRAME_SAMPLES: usize = 240; // 5.0 ms @ 48 kHz
pub const MAX_FRAME_SAMPLES: usize = 960; // 20.0 ms @ 48 kHz

pub const BUS_GAME: u8 = 0;
pub const BUS_CHAT: u8 = 1;
pub const BUS_MIC: u8 = 2;
pub const BUS_MUSIC: u8 = 3;
pub const BUS_RETURN: u8 = 4;

pub const FLAG_PCM: u8 = 0;
pub const FLAG_XOR_PARITY: u8 = 1;
pub const FLAG_DTX_SILENCE: u8 = 2;

/// Optional flags in byte 5 of `PLKH` hello packets (backward-compatible with v2.0.x where byte 5 == 0).
pub const HELLO_FLAG_WIFI: u8 = 1 << 0;

// Dedicated PulseLune port range (48300-48309) — never collides with PulseLink (48200-48209)!
pub const DEFAULT_GAME_PORT: u16 = 48300;
pub const DEFAULT_CHAT_PORT: u16 = 48301;
pub const DEFAULT_MIC_PORT: u16 = 48302;
pub const DEFAULT_RETURN_PORT: u16 = 48303;
pub const DEFAULT_MUSIC_PORT: u16 = 48304;
pub const DEFAULT_DISCOVERY_PORT: u16 = 48309;
/// Reserved by the original PulseLink UI. PulseLune uses its own HTTP port.
pub const LEGACY_WEB_PORT: u16 = 48280;
pub const DEFAULT_WEB_PORT: u16 = 48380;
pub const DEFAULT_OBS_BRIDGE_PORT: u16 = 48286;
pub const PANIC_BRB_SCENE_NAME: &str = "PulseLune BRB";

/// Build all LAN + loopback UDP discovery destinations so virtual adapters / multi-NIC
/// Windows machines and single-PC tests always see beacons reliably.
pub fn discovery_broadcast_targets(lan_ip: &str, port: u16) -> Vec<std::net::SocketAddr> {
    use std::net::{IpAddr, Ipv4Addr, SocketAddr};
    let mut out = vec![
        SocketAddr::new(IpAddr::V4(Ipv4Addr::BROADCAST), port),
        SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port),
    ];
    if let Ok(ip) = lan_ip.trim().parse::<Ipv4Addr>() {
        let o = ip.octets();
        if !ip.is_loopback() && !ip.is_unspecified() {
            let directed = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(o[0], o[1], o[2], 255)), port);
            if !out.contains(&directed) {
                out.push(directed);
            }
        }
    }
    out
}

/// Bind a UDP discovery socket with `SO_REUSEADDR` and `SO_BROADCAST` on Windows so multiple
/// local processes (OBS + Sender + tests) all receive broadcast beacons on the same port.
#[cfg(windows)]
pub fn bind_discovery_udp_reuse(port: u16) -> Option<std::net::UdpSocket> {
    use std::os::windows::io::FromRawSocket;
    // Trigger std's one-time WSAStartup safely before calling raw ws2_32 APIs.
    let _init = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    #[repr(C)]
    struct SockAddrIn {
        sin_family: u16,
        sin_port: u16,
        sin_addr: u32,
        sin_zero: [u8; 8],
    }
    #[link(name = "ws2_32")]
    extern "system" {
        fn socket(af: i32, typ: i32, protocol: i32) -> usize;
        fn setsockopt(s: usize, level: i32, optname: i32, optval: *const u8, optlen: i32) -> i32;
        fn bind(s: usize, addr: *const SockAddrIn, namelen: i32) -> i32;
        fn closesocket(s: usize) -> i32;
    }
    const AF_INET: i32 = 2;
    const SOCK_DGRAM: i32 = 2;
    const IPPROTO_UDP: i32 = 17;
    const SOL_SOCKET: i32 = 0xFFFF;
    const SO_REUSEADDR: i32 = 0x0004;
    const SO_BROADCAST: i32 = 0x0020;
    const INVALID_SOCKET: usize = !0usize;

    unsafe {
        let raw = socket(AF_INET, SOCK_DGRAM, IPPROTO_UDP);
        if raw != INVALID_SOCKET {
            let one: i32 = 1;
            let _ = setsockopt(
                raw,
                SOL_SOCKET,
                SO_REUSEADDR,
                (&one as *const i32).cast(),
                std::mem::size_of::<i32>() as i32,
            );
            let _ = setsockopt(
                raw,
                SOL_SOCKET,
                SO_BROADCAST,
                (&one as *const i32).cast(),
                std::mem::size_of::<i32>() as i32,
            );
            let addr = SockAddrIn {
                sin_family: AF_INET as u16,
                sin_port: port.to_be(),
                sin_addr: 0,
                sin_zero: [0; 8],
            };
            if bind(raw, &addr, std::mem::size_of::<SockAddrIn>() as i32) == 0 {
                let sock = std::net::UdpSocket::from_raw_socket(raw as u64);
                disable_udp_connreset(&sock);
                return Some(sock);
            }
            let _ = closesocket(raw);
        }
    }
    let sock = std::net::UdpSocket::bind(("0.0.0.0", port)).ok()?;
    disable_udp_connreset(&sock);
    Some(sock)
}

#[cfg(not(windows))]
pub fn bind_discovery_udp_reuse(port: u16) -> Option<std::net::UdpSocket> {
    std::net::UdpSocket::bind(("0.0.0.0", port)).ok()
}

/// Disable Windows `WSAECONNRESET` (10054) on UDP sockets so ICMP Port Unreachable
/// from an offline peer or loopback probe never aborts `recv_from` drain loops.
#[cfg(windows)]
pub fn disable_udp_connreset(sock: &std::net::UdpSocket) {
    use std::os::windows::io::AsRawSocket;
    #[link(name = "ws2_32")]
    extern "system" {
        fn WSAIoctl(
            s: usize,
            dw_io_control_code: u32,
            lpv_in_buffer: *const u8,
            cb_in_buffer: u32,
            lpv_out_buffer: *mut u8,
            cb_out_buffer: u32,
            lpcb_bytes_returned: *mut u32,
            lp_overlapped: *mut std::ffi::c_void,
            lp_completion_routine: *mut std::ffi::c_void,
        ) -> i32;
    }
    const SIO_UDP_CONNRESET: u32 = 0x9800_000C;
    let enable: i32 = 0;
    let mut returned: u32 = 0;
    let raw = sock.as_raw_socket() as usize;
    unsafe {
        let _ = WSAIoctl(
            raw,
            SIO_UDP_CONNRESET,
            (&enable as *const i32).cast(),
            std::mem::size_of::<i32>() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
    }
}

#[cfg(not(windows))]
pub fn disable_udp_connreset(_sock: &std::net::UdpSocket) {}

/// Enlarge UDP kernel socket send/receive buffers (critical for 1080p/1440p IDR keyframes
/// so bursty video shards never drop or trigger `WSAEWOULDBLOCK` disconnects on Windows).
#[cfg(windows)]
pub fn tune_video_udp_socket(sock: &std::net::UdpSocket, snd_bytes: i32, rcv_bytes: i32) {
    use std::os::windows::io::AsRawSocket;
    #[link(name = "ws2_32")]
    extern "system" {
        fn setsockopt(s: usize, level: i32, optname: i32, optval: *const u8, optlen: i32) -> i32;
    }
    const SOL_SOCKET: i32 = 0xFFFF;
    const SO_SNDBUF: i32 = 0x1001;
    const SO_RCVBUF: i32 = 0x1002;
    let raw = sock.as_raw_socket() as usize;
    unsafe {
        if snd_bytes > 0 {
            let _ = setsockopt(raw, SOL_SOCKET, SO_SNDBUF, (&snd_bytes as *const i32).cast(), 4);
        }
        if rcv_bytes > 0 {
            let _ = setsockopt(raw, SOL_SOCKET, SO_RCVBUF, (&rcv_bytes as *const i32).cast(), 4);
        }
    }
    disable_udp_connreset(sock);
}

pub mod win_rt;

/// Return true if `candidate` sequence is strictly newer than `current` (handles u32 wraparound).
#[inline]
pub fn seq_is_newer(candidate: u32, current: Option<u32>) -> bool {
    match current {
        None => true,
        Some(cur) => (candidate.wrapping_sub(cur) as i32) > 0,
    }
}

/// Enable TCP `SIO_KEEPALIVE_VALS` (2 s idle, 1 s probe) on Windows stream sockets.
#[cfg(windows)]
pub fn enable_tcp_keepalive(stream: &std::net::TcpStream, idle_ms: u32, interval_ms: u32) {
    use std::os::windows::io::AsRawSocket;
    #[repr(C)]
    struct TcpKeepalive {
        onoff: u32,
        keepalivetime: u32,
        keepaliveinterval: u32,
    }
    #[link(name = "ws2_32")]
    extern "system" {
        fn WSAIoctl(
            s: usize,
            code: u32,
            in_buf: *const u8,
            in_len: u32,
            out_buf: *mut u8,
            out_len: u32,
            returned: *mut u32,
            overlapped: *mut std::ffi::c_void,
            completion: *mut std::ffi::c_void,
        ) -> i32;
    }
    const SIO_KEEPALIVE_VALS: u32 = 0x9800_0004;
    let ka = TcpKeepalive {
        onoff: 1,
        keepalivetime: idle_ms,
        keepaliveinterval: interval_ms,
    };
    let mut returned = 0u32;
    unsafe {
        let _ = WSAIoctl(
            stream.as_raw_socket() as usize,
            SIO_KEEPALIVE_VALS,
            (&ka as *const TcpKeepalive).cast(),
            std::mem::size_of::<TcpKeepalive>() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
    }
}

#[cfg(not(windows))]
pub fn enable_tcp_keepalive(_stream: &std::net::TcpStream, _idle_ms: u32, _interval_ms: u32) {}

/// Cap TCP kernel send/receive buffers (prevents Windows 256 KB-2 MB autotune bloat on `/stream/cam`).
#[cfg(windows)]
pub fn tune_tcp_buffers(stream: &std::net::TcpStream, snd_bytes: i32, rcv_bytes: i32) {
    use std::os::windows::io::AsRawSocket;
    #[link(name = "ws2_32")]
    extern "system" {
        fn setsockopt(s: usize, level: i32, optname: i32, optval: *const u8, optlen: i32) -> i32;
    }
    const SOL_SOCKET: i32 = 0xFFFF;
    const SO_SNDBUF: i32 = 0x1001;
    const SO_RCVBUF: i32 = 0x1002;
    let raw = stream.as_raw_socket() as usize;
    unsafe {
        if snd_bytes > 0 {
            let _ = setsockopt(raw, SOL_SOCKET, SO_SNDBUF, (&snd_bytes as *const i32).cast(), 4);
        }
        if rcv_bytes > 0 {
            let _ = setsockopt(raw, SOL_SOCKET, SO_RCVBUF, (&rcv_bytes as *const i32).cast(), 4);
        }
    }
}

#[cfg(not(windows))]
pub fn tune_tcp_buffers(_stream: &std::net::TcpStream, _snd_bytes: i32, _rcv_bytes: i32) {}

#[cfg(not(windows))]
pub fn tune_video_udp_socket(_sock: &std::net::UdpSocket, _snd_bytes: i32, _rcv_bytes: i32) {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketHeader {
    pub bus_id: u8,
    pub channels: u8,
    pub flags: u8,
    pub sample_rate: u32,
    pub seq: u32,
}

impl PacketHeader {
    #[inline]
    pub fn encode(&self, out: &mut [u8]) {
        debug_assert!(out.len() >= HEADER_SIZE);
        out[0..4].copy_from_slice(&MAGIC_AUDIO);
        out[4] = self.bus_id;
        out[5] = self.channels;
        out[6] = self.flags;
        out[7] = 0;
        out[8..12].copy_from_slice(&self.sample_rate.to_le_bytes());
        out[12..16].copy_from_slice(&self.seq.to_le_bytes());
    }

    #[inline]
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < HEADER_SIZE || buf[0..4] != MAGIC_AUDIO {
            return None;
        }
        let channels = buf[5];
        if channels != 1 && channels != 2 {
            return None;
        }
        let flags = buf[6];
        if flags > FLAG_DTX_SILENCE || buf[7] != 0 {
            return None;
        }
        let sample_rate = u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]);
        if sample_rate != SAMPLE_RATE {
            return None;
        }
        let seq = u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]);
        Some(Self {
            bus_id: buf[4],
            channels,
            flags,
            sample_rate,
            seq,
        })
    }
}

/// 16-byte DTX silence keepalive packet (0-byte payload). Signals receiver to cleanly reset
/// jitter sequence without packet-loss penalty so the next sound frame plays instantaneously!
#[inline]
pub fn encode_dtx_keepalive(bus_id: u8, channels: u8, seq: u32) -> [u8; HEADER_SIZE] {
    let mut out = [0u8; HEADER_SIZE];
    PacketHeader {
        bus_id,
        channels,
        flags: FLAG_DTX_SILENCE,
        sample_rate: SAMPLE_RATE,
        seq,
    }
    .encode(&mut out);
    out
}

/// 16-byte OBS -> Sender heartbeat with sender-monotonic timestamp (us) for RTT calculation.
#[inline]
pub fn encode_hello(bus_id: u8, client_ts_us: u64) -> [u8; HELLO_SIZE] {
    encode_hello_with_flags(bus_id, 0, client_ts_us)
}

/// 16-byte OBS -> Sender heartbeat with optional link-capability flags (e.g. `HELLO_FLAG_WIFI`).
#[inline]
pub fn encode_hello_with_flags(bus_id: u8, flags: u8, client_ts_us: u64) -> [u8; HELLO_SIZE] {
    let mut out = [0u8; HELLO_SIZE];
    out[0..4].copy_from_slice(&MAGIC_HELLO);
    out[4] = bus_id;
    out[5] = flags;
    out[8..16].copy_from_slice(&client_ts_us.to_le_bytes());
    out
}

#[inline]
pub fn decode_hello(buf: &[u8]) -> Option<(u8, u64)> {
    let (bus, _flags, ts) = decode_hello_with_flags(buf)?;
    Some((bus, ts))
}

#[inline]
pub fn decode_hello_with_flags(buf: &[u8]) -> Option<(u8, u8, u64)> {
    if buf.len() < HELLO_SIZE || buf[0..4] != MAGIC_HELLO {
        return None;
    }
    let ts = u64::from_le_bytes(buf[8..16].try_into().ok()?);
    Some((buf[4], buf[5], ts))
}

/// 16-byte Sender -> OBS pong echoing the OBS timestamp for RTT measurement.
#[inline]
pub fn encode_pong(bus_id: u8, echoed_ts_us: u64) -> [u8; HELLO_SIZE] {
    let mut out = [0u8; HELLO_SIZE];
    out[0..4].copy_from_slice(&MAGIC_PONG);
    out[4] = bus_id;
    out[8..16].copy_from_slice(&echoed_ts_us.to_le_bytes());
    out
}

#[inline]
pub fn decode_pong(buf: &[u8]) -> Option<(u8, u64)> {
    if buf.len() < HELLO_SIZE || buf[0..4] != MAGIC_PONG {
        return None;
    }
    let ts = u64::from_le_bytes(buf[8..16].try_into().ok()?);
    Some((buf[4], ts))
}

/// LAN Auto-Discovery UDP beacon payload:
/// `PLKD|<role>|<hostname>|<game_port>|<chat_port>|<mic_port>|<web_port>`
/// Extended v2.1+ payload appends `|<music_port>|<return_port>|<link_type>` (backward-compatible).
pub fn encode_discovery_beacon(
    role: &str,
    hostname: &str,
    game_port: u16,
    chat_port: u16,
    mic_port: u16,
    web_port: u16,
) -> Vec<u8> {
    encode_discovery_beacon_v2(
        role,
        hostname,
        game_port,
        chat_port,
        mic_port,
        web_port,
        DEFAULT_MUSIC_PORT,
        DEFAULT_RETURN_PORT,
        "unknown",
    )
}

fn sanitize_beacon_field(s: &str, max_len: usize) -> String {
    s.chars()
        .filter(|c| *c != '|' && !c.is_control())
        .take(max_len)
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn encode_discovery_beacon_v2(
    role: &str,
    hostname: &str,
    game_port: u16,
    chat_port: u16,
    mic_port: u16,
    web_port: u16,
    music_port: u16,
    return_port: u16,
    link_type: &str,
) -> Vec<u8> {
    let role_c = if matches!(role, "sender" | "obs") { role } else { "sender" };
    let host_c = sanitize_beacon_field(hostname, 64);
    let link_c = if matches!(link_type, "lan" | "wifi" | "unknown") {
        link_type
    } else {
        "unknown"
    };
    format!(
        "PLKD|{role_c}|{host_c}|{game_port}|{chat_port}|{mic_port}|{web_port}|{music_port}|{return_port}|{link_c}"
    )
    .into_bytes()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryBeacon {
    pub role: String,
    pub hostname: String,
    pub game_port: u16,
    pub chat_port: u16,
    pub mic_port: u16,
    pub web_port: u16,
    pub music_port: u16,
    pub return_port: u16,
    pub link_type: String,
}

pub fn decode_discovery_beacon(buf: &[u8]) -> Option<DiscoveryBeacon> {
    if buf.len() < 8 || buf.len() > 256 || &buf[0..4] != MAGIC_DISCOVER {
        return None;
    }
    let text = std::str::from_utf8(buf).ok()?;
    let mut p = text.split('|');
    if p.next()? != "PLKD" {
        return None;
    }
    let role = p.next()?;
    if role != "sender" && role != "obs" {
        return None;
    }
    let hostname = sanitize_beacon_field(p.next()?, 64);
    let game_port = p.next()?.parse().ok()?;
    let chat_port = p.next()?.parse().ok()?;
    let mic_port = p.next()?.parse().ok()?;
    let web_port = p.next()?.parse().ok()?;
    let music_port = p
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_MUSIC_PORT);
    let return_port = p
        .next()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_RETURN_PORT);
    let link_raw = p.next().unwrap_or("unknown");
    let link_type = match link_raw {
        "lan" | "wifi" | "unknown" => link_raw.to_string(),
        _ => "unknown".to_string(),
    };
    Some(DiscoveryBeacon {
        role: role.to_string(),
        hostname,
        game_port,
        chat_port,
        mic_port,
        web_port,
        music_port,
        return_port,
        link_type,
    })
}

pub fn encode_pcm_packet(
    bus_id: u8,
    channels: u8,
    seq: u32,
    samples_f32: &[f32],
    out_buf: &mut Vec<u8>,
) {
    let payload_bytes = samples_f32.len() * 2;
    out_buf.clear();
    out_buf.resize(HEADER_SIZE + payload_bytes, 0);
    PacketHeader {
        bus_id,
        channels,
        flags: FLAG_PCM,
        sample_rate: SAMPLE_RATE,
        seq,
    }
    .encode(&mut out_buf[..HEADER_SIZE]);

    let mut idx = HEADER_SIZE;
    for &s in samples_f32 {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        let b = v.to_le_bytes();
        out_buf[idx] = b[0];
        out_buf[idx + 1] = b[1];
        idx += 2;
    }
}

pub fn encode_xor_parity(
    bus_id: u8,
    channels: u8,
    odd_seq: u32,
    payload_a: &[u8],
    payload_b: &[u8],
    out_buf: &mut Vec<u8>,
) {
    let len = payload_a.len().min(payload_b.len());
    out_buf.clear();
    out_buf.resize(HEADER_SIZE + len, 0);
    PacketHeader {
        bus_id,
        channels,
        flags: FLAG_XOR_PARITY,
        sample_rate: SAMPLE_RATE,
        seq: odd_seq,
    }
    .encode(&mut out_buf[..HEADER_SIZE]);
    for i in 0..len {
        out_buf[HEADER_SIZE + i] = payload_a[i] ^ payload_b[i];
    }
}

/// Bounded zero-drift jitter buffer with XOR-2 packet loss recovery.
pub struct JitterFecReceiver {
    slots: [Slot; 64],
    parities: [ParitySlot; 32],
    next_play_seq: Option<u32>,
    target_delay_ms: u32,
    frame_ms: u32,
    target_delay_frames: u32,
    max_delay_frames: u32,
    pub packets_received: u64,
    pub packets_recovered: u64,
    pub packets_lost: u64,
    pub underruns: u64,
    pub overruns: u64,
    pub resync_count: u64,
    // RFC 3550 smoothed inter-arrival jitter (microseconds)
    prev_transit_us: Option<i64>,
    jitter_us: f64,
}

#[derive(Clone)]
struct Slot {
    seq: u32,
    valid: bool,
    channels: u8,
    data: Vec<u8>,
}

#[derive(Clone)]
struct ParitySlot {
    odd_seq: u32,
    valid: bool,
    channels: u8,
    data: Vec<u8>,
}

impl JitterFecReceiver {
    pub fn new(target_delay_ms: u32) -> Self {
        let clamped_ms = target_delay_ms.clamp(5, 60);
        let target_frames = ((clamped_ms + 2) / 5).max(1);
        let max_frames = (target_frames + 2).max(3);
        Self {
            slots: std::array::from_fn(|_| Slot {
                seq: 0,
                valid: false,
                channels: 2,
                data: Vec::with_capacity(MAX_FRAME_SAMPLES * 4),
            }),
            parities: std::array::from_fn(|_| ParitySlot {
                odd_seq: 0,
                valid: false,
                channels: 2,
                data: Vec::with_capacity(MAX_FRAME_SAMPLES * 4),
            }),
            next_play_seq: None,
            target_delay_ms: clamped_ms,
            frame_ms: 5,
            target_delay_frames: target_frames,
            max_delay_frames: max_frames,
            packets_received: 0,
            packets_recovered: 0,
            packets_lost: 0,
            underruns: 0,
            overruns: 0,
            resync_count: 0,
            prev_transit_us: None,
            jitter_us: 0.0,
        }
    }

    fn recompute_delay_frames(&mut self) {
        let fms = self.frame_ms.clamp(5, 20);
        let target_frames = ((self.target_delay_ms + fms / 2) / fms).max(1);
        self.target_delay_frames = target_frames;
        // Tight upper cap: prevents 60-120 ms queue buildup on LAN/Wi-Fi stalls.
        self.max_delay_frames = (target_frames + 2).max(3);
    }

    /// Current RFC 3550 smoothed inter-arrival jitter in milliseconds.
    #[inline]
    pub fn jitter_ms(&self) -> f32 {
        (self.jitter_us / 1000.0) as f32
    }

    /// Update RFC 3550 jitter estimator from packet sequence and receiver monotonic arrival time.
    #[inline]
    pub fn observe_arrival_us(&mut self, seq: u32, arrival_us: i64) {
        let expected_us = (seq as i64).wrapping_mul(self.frame_ms as i64 * 1000);
        let transit = arrival_us.wrapping_sub(expected_us);
        if let Some(prev) = self.prev_transit_us {
            let d = transit.wrapping_sub(prev).unsigned_abs() as f64;
            if d < 500_000.0 {
                self.jitter_us += (d - self.jitter_us) / 16.0;
            }
        }
        self.prev_transit_us = Some(transit);
    }

    pub fn set_delay_ms(&mut self, target_delay_ms: u32) {
        self.target_delay_ms = target_delay_ms.clamp(5, 60);
        self.recompute_delay_frames();
    }

    pub fn reset(&mut self) {
        for s in &mut self.slots {
            s.valid = false;
        }
        for p in &mut self.parities {
            p.valid = false;
        }
        self.next_play_seq = None;
        self.prev_transit_us = None;
    }

    pub fn push_packet(&mut self, hdr: PacketHeader, payload: &[u8]) {
        if hdr.flags == FLAG_DTX_SILENCE {
            // Reject stale/reordered DTX so old keepalives cannot wipe a live jitter buffer.
            if let Some(play) = self.next_play_seq {
                let diff = hdr.seq.wrapping_sub(play) as i32;
                if diff < -2 {
                    return;
                }
            }
            self.reset();
            return;
        }
        let bpf = (hdr.channels as usize) * 2;
        if payload.is_empty() || payload.len() > MAX_FRAME_SAMPLES * 4 || bpf == 0 || payload.len() % bpf != 0 {
            return;
        }
        if hdr.flags == FLAG_PCM {
            // Do not resurrect already-played slots for late duplicates inside the replay window.
            if let Some(play) = self.next_play_seq {
                let ahead = hdr.seq.wrapping_sub(play) as i32;
                if (-40..0).contains(&ahead) {
                    return;
                }
            }
            // Dynamically adapt jitter frame count to 5 / 10 / 20 ms packets
            let samples = payload.len() / bpf;
            if samples >= 120 {
                let detected_ms = ((samples as u32 * 1000) / SAMPLE_RATE).clamp(5, 20);
                if detected_ms != self.frame_ms {
                    self.frame_ms = detected_ms;
                    self.recompute_delay_frames();
                }
            }

            self.packets_received += 1;
            let idx = (hdr.seq as usize) & 63;
            let slot = &mut self.slots[idx];
            slot.seq = hdr.seq;
            slot.valid = true;
            slot.channels = hdr.channels;
            slot.data.clear();
            slot.data.extend_from_slice(payload);

            self.try_recover_pair(hdr.seq | 1);

            match self.next_play_seq {
                None => self.next_play_seq = Some(hdr.seq),
                Some(play) => {
                    let ahead = hdr.seq.wrapping_sub(play) as i32;
                    if ahead < -40 || ahead > 60 {
                        self.resync_count += 1;
                        self.next_play_seq = Some(hdr.seq);
                    } else if ahead > self.max_delay_frames as i32 {
                        let skipped = (ahead - self.target_delay_frames as i32).max(0) as u64;
                        self.overruns += skipped;
                        self.next_play_seq = Some(hdr.seq.wrapping_sub(self.target_delay_frames));
                    }
                }
            }
        } else if hdr.flags == FLAG_XOR_PARITY {
            let odd_seq = hdr.seq;
            let pidx = ((odd_seq >> 1) as usize) & 31;
            let pslot = &mut self.parities[pidx];
            pslot.odd_seq = odd_seq;
            pslot.valid = true;
            pslot.channels = hdr.channels;
            pslot.data.clear();
            pslot.data.extend_from_slice(payload);

            self.try_recover_pair(odd_seq);
        }
    }

    fn try_recover_pair(&mut self, odd_seq: u32) {
        if odd_seq == 0 {
            return;
        }
        let even_seq = odd_seq - 1;
        let pidx = ((odd_seq >> 1) as usize) & 31;
        if !self.parities[pidx].valid || self.parities[pidx].odd_seq != odd_seq {
            return;
        }
        let eidx = (even_seq as usize) & 63;
        let oidx = (odd_seq as usize) & 63;
        let has_even = self.slots[eidx].valid && self.slots[eidx].seq == even_seq;
        let has_odd = self.slots[oidx].valid && self.slots[oidx].seq == odd_seq;
        let pch = self.parities[pidx].channels;
        let plen = self.parities[pidx].data.len();

        if has_even && !has_odd {
            if self.slots[eidx].channels != pch || self.slots[eidx].data.len() != plen {
                return;
            }
            let (left, right) = if oidx > eidx {
                let (a, b) = self.slots.split_at_mut(oidx);
                (&a[eidx].data, &mut b[0])
            } else {
                let (a, b) = self.slots.split_at_mut(eidx);
                (&b[0].data, &mut a[oidx])
            };
            let pdata = &self.parities[pidx].data;
            right.data.clear();
            right.data.reserve(plen.saturating_sub(right.data.capacity()));
            for i in 0..plen {
                right.data.push(pdata[i] ^ left[i]);
            }
            right.seq = odd_seq;
            right.valid = true;
            right.channels = pch;
            self.packets_recovered += 1;
        } else if !has_even && has_odd {
            if self.slots[oidx].channels != pch || self.slots[oidx].data.len() != plen {
                return;
            }
            let (left, right) = if eidx > oidx {
                let (a, b) = self.slots.split_at_mut(eidx);
                (&a[oidx].data, &mut b[0])
            } else {
                let (a, b) = self.slots.split_at_mut(oidx);
                (&b[0].data, &mut a[eidx])
            };
            let pdata = &self.parities[pidx].data;
            right.data.clear();
            right.data.reserve(plen.saturating_sub(right.data.capacity()));
            for i in 0..plen {
                right.data.push(pdata[i] ^ left[i]);
            }
            right.seq = even_seq;
            right.valid = true;
            right.channels = pch;
            self.packets_recovered += 1;
        }
    }

    pub fn pop_frame(&mut self, latest_rx_seq: u32) -> Option<(u8, Vec<u8>)> {
        let mut out = Vec::new();
        let ch = self.pop_frame_into(latest_rx_seq, &mut out)?;
        Some((ch, out))
    }

    /// Zero-allocation hot-path frame pop reusing caller's buffer.
    pub fn pop_frame_into(&mut self, latest_rx_seq: u32, out: &mut Vec<u8>) -> Option<u8> {
        let play = self.next_play_seq?;
        let ahead = latest_rx_seq.wrapping_sub(play) as i32;
        if ahead < self.target_delay_frames as i32 {
            self.underruns += 1;
            return None;
        }
        let idx = (play as usize) & 63;
        self.next_play_seq = Some(play.wrapping_add(1));

        if self.slots[idx].valid && self.slots[idx].seq == play {
            self.slots[idx].valid = false;
            out.clear();
            out.extend_from_slice(&self.slots[idx].data);
            Some(self.slots[idx].channels)
        } else {
            self.packets_lost += 1;
            None
        }
    }

    /// Current jitter-buffer fill depth (in frames) relative to playhead, for ASRC clock-drift tracking.
    #[inline]
    pub fn buffered_frames(&self, latest_rx_seq: u32) -> u32 {
        match self.next_play_seq {
            Some(play) => {
                let ahead = latest_rx_seq.wrapping_sub(play) as i32;
                ahead.max(0) as u32
            }
            None => 0,
        }
    }

    #[inline]
    pub fn target_delay_frames(&self) -> u32 {
        self.target_delay_frames
    }

    #[inline]
    pub fn frame_ms(&self) -> u32 {
        self.frame_ms
    }

    #[inline]
    pub fn buffer_fill_ms(&self, latest_rx_seq: u32) -> f32 {
        (self.buffered_frames(latest_rx_seq) * self.frame_ms) as f32
    }

    #[inline]
    pub fn target_frames(&self) -> u32 {
        self.target_delay_frames
    }
}

// ============================================================================
// Phase 2.2B: UDP Video Shards + XOR-FEC + PLI Keyframe Recovery
// ============================================================================

pub const MAGIC_VIDEO_SHARD: [u8; 4] = *b"PLKV";
pub const MAGIC_VIDEO_CTRL: [u8; 4] = *b"PLKR";
pub const VIDEO_SHARD_HEADER_SIZE: usize = 24;
pub const VIDEO_CTRL_SIZE: usize = 16;
pub const VIDEO_SHARD_MAX_PAYLOAD: usize = 1200;
pub const VIDEO_SHARD_MAX_PAYLOAD_LAN: usize = 1392;

pub const VSHARD_FLAG_PARITY: u8 = 1 << 0;
pub const VSHARD_FLAG_KEYFRAME: u8 = 1 << 1;
pub const VSHARD_FLAG_H264: u8 = 1 << 2;
pub const VSHARD_FLAG_HEVC: u8 = 1 << 3;
pub const VSHARD_FLAG_PRIVACY_MUTED: u8 = 1 << 4;
pub const VSHARD_FLAG_MIRROR: u8 = 1 << 5;
pub const VSHARD_FLAG_INTERLEAVED: u8 = 1 << 6;
pub const VSHARD_FLAG_MTU_1392: u8 = 1 << 7;

pub const VCTRL_FLAG_INTERLEAVED: u16 = 1 << 1;
pub const VCTRL_FLAG_MTU_1392: u16 = 1 << 2;

#[inline]
pub fn vshard_max_payload_for_flags(flags: u8) -> usize {
    if (flags & VSHARD_FLAG_MTU_1392) != 0 {
        VIDEO_SHARD_MAX_PAYLOAD_LAN
    } else {
        VIDEO_SHARD_MAX_PAYLOAD
    }
}

pub const MAGIC_VIDEO_STATS: [u8; 4] = *b"PLKS";
pub const MAGIC_NET_BENCH: [u8; 4] = *b"PLKB";
pub const VIDEO_STATS_SIZE: usize = 64;
pub const NET_BENCH_HEADER_SIZE: usize = 24;

pub const VKIND_HELLO: u8 = 1;
pub const VKIND_PLI: u8 = 2;
pub const VKIND_BYE: u8 = 3;
pub const VKIND_PING: u8 = 4;
pub const VKIND_PONG: u8 = 5;

pub const PLI_REASON_NONE: u8 = 0;
pub const PLI_REASON_SHARD_LOSS: u8 = 1;
pub const PLI_REASON_STALE_TIMEOUT: u8 = 2;
pub const PLI_REASON_QUEUE_OVERFLOW: u8 = 3;
pub const PLI_REASON_DECODER_ERROR: u8 = 4;
pub const PLI_REASON_STARTUP: u8 = 5;

pub const VSTAT_FLAG_WIFI: u16 = 1 << 0;
pub const VSTAT_FLAG_HW_DECODE: u16 = 1 << 1;
pub const VSTAT_FLAG_PING_ECHO: u16 = 1 << 2;

pub const BENCH_KIND_DATA: u8 = 1;
pub const BENCH_KIND_PING: u8 = 2;
pub const BENCH_KIND_PONG: u8 = 3;
pub const BENCH_KIND_END: u8 = 4;

pub fn pli_reason_name(reason: u8) -> &'static str {
    match reason {
        PLI_REASON_SHARD_LOSS => "shard_loss",
        PLI_REASON_STALE_TIMEOUT => "stale_timeout",
        PLI_REASON_QUEUE_OVERFLOW => "queue_overflow",
        PLI_REASON_DECODER_ERROR => "decoder_error",
        PLI_REASON_STARTUP => "startup",
        _ => "none",
    }
}

/// 64-byte OBS -> Sender receiver feedback packet (`PLKS`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReceiverFeedbackPacket {
    pub pli_reason: u8,
    pub flags: u16,
    pub rx_kbps: u32,
    pub rx_fps_x10: u16,
    pub decode_fps_x10: u16,
    pub loss_ppm: u32,
    pub burst_loss: u32,
    pub ooo_packets: u32,
    pub jitter_us: u32,
    pub rtt_us: u32,
    pub fec_recovered: u32,
    pub fec_unrecoverable: u32,
    pub incomplete_frames: u32,
    pub decode_queue_delay_us: u32,
    pub echo_ts_us: u32,
    pub seq: u32,
    /// Optional stream session identifier (bytes `60..64`; `0` = legacy peer).
    pub session_id: u32,
}

impl ReceiverFeedbackPacket {
    #[inline]
    pub fn encode(&self) -> [u8; VIDEO_STATS_SIZE] {
        let mut b = [0u8; VIDEO_STATS_SIZE];
        b[0..4].copy_from_slice(&MAGIC_VIDEO_STATS);
        b[4] = 1;
        b[5] = self.pli_reason;
        b[6..8].copy_from_slice(&self.flags.to_le_bytes());
        b[8..12].copy_from_slice(&self.rx_kbps.to_le_bytes());
        b[12..14].copy_from_slice(&self.rx_fps_x10.to_le_bytes());
        b[14..16].copy_from_slice(&self.decode_fps_x10.to_le_bytes());
        b[16..20].copy_from_slice(&self.loss_ppm.min(1_000_000).to_le_bytes());
        b[20..24].copy_from_slice(&self.burst_loss.to_le_bytes());
        b[24..28].copy_from_slice(&self.ooo_packets.to_le_bytes());
        b[28..32].copy_from_slice(&self.jitter_us.to_le_bytes());
        b[32..36].copy_from_slice(&self.rtt_us.to_le_bytes());
        b[36..40].copy_from_slice(&self.fec_recovered.to_le_bytes());
        b[40..44].copy_from_slice(&self.fec_unrecoverable.to_le_bytes());
        b[44..48].copy_from_slice(&self.incomplete_frames.to_le_bytes());
        b[48..52].copy_from_slice(&self.decode_queue_delay_us.to_le_bytes());
        b[52..56].copy_from_slice(&self.echo_ts_us.to_le_bytes());
        b[56..60].copy_from_slice(&self.seq.to_le_bytes());
        b[60..64].copy_from_slice(&self.session_id.to_le_bytes());
        b
    }

    #[inline]
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < VIDEO_STATS_SIZE || buf[0..4] != MAGIC_VIDEO_STATS || buf[4] != 1 {
            return None;
        }
        let u32_at = |i: usize| u32::from_le_bytes([buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]);
        let u16_at = |i: usize| u16::from_le_bytes([buf[i], buf[i + 1]]);
        let loss_ppm = u32_at(16);
        if loss_ppm > 1_000_000 {
            return None;
        }
        Some(Self {
            pli_reason: buf[5],
            flags: u16_at(6),
            rx_kbps: u32_at(8),
            rx_fps_x10: u16_at(12),
            decode_fps_x10: u16_at(14),
            loss_ppm,
            burst_loss: u32_at(20),
            ooo_packets: u32_at(24),
            jitter_us: u32_at(28),
            rtt_us: u32_at(32),
            fec_recovered: u32_at(36),
            fec_unrecoverable: u32_at(40),
            incomplete_frames: u32_at(44),
            decode_queue_delay_us: u32_at(48),
            echo_ts_us: u32_at(52),
            seq: u32_at(56),
            session_id: u32_at(60),
        })
    }

    #[inline]
    pub fn loss_pct(&self) -> f32 {
        (self.loss_ppm as f32) / 10_000.0
    }
}

/// 24-byte bounded LAN UDP benchmark header (`PLKB`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetBenchHeader {
    pub kind: u8,
    pub session_id: u32,
    pub seq: u32,
    pub ts_us: u64,
    pub payload_len: u16,
}

impl NetBenchHeader {
    #[inline]
    pub fn encode(&self) -> [u8; NET_BENCH_HEADER_SIZE] {
        let mut b = [0u8; NET_BENCH_HEADER_SIZE];
        b[0..4].copy_from_slice(&MAGIC_NET_BENCH);
        b[4] = self.kind;
        b[5] = 1;
        b[6..8].copy_from_slice(&self.payload_len.to_le_bytes());
        b[8..12].copy_from_slice(&self.session_id.to_le_bytes());
        b[12..16].copy_from_slice(&self.seq.to_le_bytes());
        b[16..24].copy_from_slice(&self.ts_us.to_le_bytes());
        b
    }

    #[inline]
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < NET_BENCH_HEADER_SIZE || buf[0..4] != MAGIC_NET_BENCH || buf[5] != 1 {
            return None;
        }
        let kind = buf[4];
        if !matches!(kind, BENCH_KIND_DATA | BENCH_KIND_PING | BENCH_KIND_PONG | BENCH_KIND_END) {
            return None;
        }
        let payload_len = u16::from_le_bytes([buf[6], buf[7]]);
        if kind == BENCH_KIND_DATA && buf.len() < NET_BENCH_HEADER_SIZE + payload_len as usize {
            return None;
        }
        Some(Self {
            kind,
            payload_len,
            session_id: u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]),
            seq: u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]),
            ts_us: u64::from_le_bytes([
                buf[16], buf[17], buf[18], buf[19], buf[20], buf[21], buf[22], buf[23],
            ]),
        })
    }
}

/// Choose adaptive FEC group size `k` (1 XOR parity shard per `k` data shards).
/// Clean Wi-Fi drops from ~33% overhead (`k=4`) to ~12.5% (`k=8`); congested links
/// avoid ramping FEC down unless loss is genuinely high, preventing FEC amplification spirals.
#[inline]
pub fn adaptive_fec_k(any_wifi: bool, loss_pct: f32, burst_loss: u32, congested: bool) -> u8 {
    let loss = if loss_pct.is_finite() && loss_pct > 0.0 {
        loss_pct
    } else {
        0.0
    };
    if any_wifi {
        // Under active congestion without severe loss, hold k=8 to avoid an FEC amplification spiral.
        if loss >= 1.5 || (!congested && burst_loss >= 2) || burst_loss >= 4 {
            4
        } else if loss >= 0.25 {
            if congested && loss < 0.8 { 8 } else { 6 }
        } else {
            8
        }
    } else if loss >= 1.5 || (!congested && burst_loss >= 3) || burst_loss >= 5 {
        4
    } else if loss >= 0.25 || burst_loss >= 2 {
        8
    } else {
        16
    }
}

/// Approximate wire overhead multiplier for a given FEC group size (parity + header margin).
#[inline]
pub fn fec_overhead_ratio(k: u8) -> f32 {
    let kf = k.clamp(2, 32) as f32;
    (1.0 + (1.0 / kf)) * 1.03
}

/// Convert `CAM_FLAG_*` bits to matching `VSHARD_FLAG_*` bits.
#[inline]
pub fn cam_flags_to_vshard(cam_flags: u8, is_keyframe: bool) -> u8 {
    let mut f = 0u8;
    if (cam_flags & CAM_FLAG_PRIVACY_MUTED) != 0 {
        f |= VSHARD_FLAG_PRIVACY_MUTED;
    }
    if (cam_flags & CAM_FLAG_MIRROR) != 0 {
        f |= VSHARD_FLAG_MIRROR;
    }
    if (cam_flags & CAM_FLAG_H264) != 0 {
        f |= VSHARD_FLAG_H264;
    }
    if (cam_flags & CAM_FLAG_HEVC) != 0 {
        f |= VSHARD_FLAG_HEVC;
    }
    if is_keyframe {
        f |= VSHARD_FLAG_KEYFRAME;
    }
    f
}

/// Convert `VSHARD_FLAG_*` bits back to `CAM_FLAG_*` bits for decoder reuse.
#[inline]
pub fn vshard_flags_to_cam(vflags: u8) -> u8 {
    let mut f = 0u8;
    if (vflags & VSHARD_FLAG_PRIVACY_MUTED) != 0 {
        f |= CAM_FLAG_PRIVACY_MUTED;
    }
    if (vflags & VSHARD_FLAG_MIRROR) != 0 {
        f |= CAM_FLAG_MIRROR;
    }
    if (vflags & VSHARD_FLAG_H264) != 0 {
        f |= CAM_FLAG_H264;
    }
    if (vflags & VSHARD_FLAG_HEVC) != 0 {
        f |= CAM_FLAG_HEVC;
    }
    if (vflags & VSHARD_FLAG_KEYFRAME) != 0 {
        f |= CAM_FLAG_KEYFRAME;
    }
    f
}

/// 24-byte MTU-safe UDP video shard header (`PLKV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoShardHeader {
    pub flags: u8,
    pub fec_group_k: u8,
    pub shard_idx: u16,
    pub data_shards: u16,
    pub payload_len: u16,
    pub frame_id: u32,
    pub width: u16,
    pub height: u16,
    pub fps: u16,
    pub last_shard_len: u16,
}

impl VideoShardHeader {
    #[inline]
    pub fn encode(&self) -> [u8; VIDEO_SHARD_HEADER_SIZE] {
        let mut b = [0u8; VIDEO_SHARD_HEADER_SIZE];
        b[0..4].copy_from_slice(&MAGIC_VIDEO_SHARD);
        b[4] = self.flags;
        b[5] = self.fec_group_k;
        b[6..8].copy_from_slice(&self.shard_idx.to_le_bytes());
        b[8..10].copy_from_slice(&self.data_shards.to_le_bytes());
        b[10..12].copy_from_slice(&self.payload_len.to_le_bytes());
        b[12..16].copy_from_slice(&self.frame_id.to_le_bytes());
        b[16..18].copy_from_slice(&self.width.to_le_bytes());
        b[18..20].copy_from_slice(&self.height.to_le_bytes());
        b[20..22].copy_from_slice(&self.fps.to_le_bytes());
        b[22..24].copy_from_slice(&self.last_shard_len.to_le_bytes());
        b
    }

    #[inline]
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < VIDEO_SHARD_HEADER_SIZE || buf[0..4] != MAGIC_VIDEO_SHARD {
            return None;
        }
        let fec_raw = buf[5];
        if fec_raw == 0 {
            return None;
        }
        let fec_group_k = fec_raw.clamp(2, 32);
        let max_payload = vshard_max_payload_for_flags(buf[4]);
        let data_shards = u16::from_le_bytes([buf[8], buf[9]]);
        let payload_len = u16::from_le_bytes([buf[10], buf[11]]);
        let last_shard_len = u16::from_le_bytes([buf[22], buf[23]]);
        if payload_len as usize > max_payload || last_shard_len as usize > max_payload {
            return None;
        }
        if (data_shards == 0 && payload_len != 0) || (data_shards > 0 && last_shard_len == 0) {
            return None;
        }
        Some(Self {
            flags: buf[4],
            fec_group_k,
            shard_idx: u16::from_le_bytes([buf[6], buf[7]]),
            data_shards,
            payload_len,
            frame_id: u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]),
            width: u16::from_le_bytes([buf[16], buf[17]]),
            height: u16::from_le_bytes([buf[18], buf[19]]),
            fps: u16::from_le_bytes([buf[20], buf[21]]),
            last_shard_len,
        })
    }

    #[inline]
    pub fn is_parity(&self) -> bool {
        (self.flags & VSHARD_FLAG_PARITY) != 0
    }
}

/// 16-byte OBS -> Sender UDP video feedback packet (`PLKR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoCtrlPacket {
    pub kind: u8,
    pub flags: u16,
    pub last_frame_id: u32,
    pub ts_us: u32,
}

impl VideoCtrlPacket {
    #[inline]
    pub fn encode(&self) -> [u8; VIDEO_CTRL_SIZE] {
        let mut b = [0u8; VIDEO_CTRL_SIZE];
        b[0..4].copy_from_slice(&MAGIC_VIDEO_CTRL);
        b[4] = self.kind;
        b[5] = 0;
        b[6..8].copy_from_slice(&self.flags.to_le_bytes());
        b[8..12].copy_from_slice(&self.last_frame_id.to_le_bytes());
        b[12..16].copy_from_slice(&self.ts_us.to_le_bytes());
        b
    }

    #[inline]
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < VIDEO_CTRL_SIZE || buf[0..4] != MAGIC_VIDEO_CTRL {
            return None;
        }
        let kind = buf[4];
        if !matches!(kind, VKIND_HELLO | VKIND_PLI | VKIND_BYE | VKIND_PING | VKIND_PONG) {
            return None;
        }
        Some(Self {
            kind,
            flags: u16::from_le_bytes([buf[6], buf[7]]),
            last_frame_id: u32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]),
            ts_us: u32::from_le_bytes([buf[12], buf[13], buf[14], buf[15]]),
        })
    }
}

/// Split an encoded video frame into MTU-safe `PLKV` data shards plus 1 XOR parity shard per `fec_group_k` shards.
/// Reuses `out_shards` to eliminate per-frame heap allocations on the Gaming PC hot path.
/// Returns number of shards populated in `out_shards`.
#[inline]
fn xor_slice_u64(dst: &mut [u8], src: &[u8]) {
    let n = dst.len().min(src.len());
    let mut i = 0;
    while i + 8 <= n {
        let a = u64::from_ne_bytes(dst[i..i + 8].try_into().unwrap());
        let b = u64::from_ne_bytes(src[i..i + 8].try_into().unwrap());
        dst[i..i + 8].copy_from_slice(&(a ^ b).to_ne_bytes());
        i += 8;
    }
    while i < n {
        dst[i] ^= src[i];
        i += 1;
    }
}

pub fn encode_video_fec_shards(
    frame_id: u32,
    vshard_flags: u8,
    width: u16,
    height: u16,
    fps: u16,
    fec_group_k: u8,
    payload: &[u8],
    out_shards: &mut Vec<Vec<u8>>,
) -> usize {
    encode_video_fec_shards_ex(
        frame_id,
        vshard_flags & !(VSHARD_FLAG_INTERLEAVED | VSHARD_FLAG_MTU_1392),
        width,
        height,
        fps,
        fec_group_k,
        VIDEO_SHARD_MAX_PAYLOAD,
        false,
        payload,
        out_shards,
    )
}

/// Extended shard encoder supporting interleaved XOR-1 (`si % groups`, recovers burst losses
/// of up to `groups` consecutive packets!) and confirmed-LAN 1392-byte MTU payloads.
#[allow(clippy::too_many_arguments)]
pub fn encode_video_fec_shards_ex(
    frame_id: u32,
    vshard_flags: u8,
    width: u16,
    height: u16,
    fps: u16,
    fec_group_k: u8,
    max_payload: usize,
    interleaved: bool,
    payload: &[u8],
    out_shards: &mut Vec<Vec<u8>>,
) -> usize {
    let k = fec_group_k.clamp(2, 32) as usize;
    let use_1392 = max_payload >= VIDEO_SHARD_MAX_PAYLOAD_LAN;
    let shard_max = if use_1392 {
        VIDEO_SHARD_MAX_PAYLOAD_LAN
    } else {
        VIDEO_SHARD_MAX_PAYLOAD
    };
    let mut base_flags = vshard_flags & !(VSHARD_FLAG_PARITY | VSHARD_FLAG_INTERLEAVED | VSHARD_FLAG_MTU_1392);
    if use_1392 {
        base_flags |= VSHARD_FLAG_MTU_1392;
    }
    if interleaved {
        base_flags |= VSHARD_FLAG_INTERLEAVED;
    }

    // Privacy-muted / heartbeat frame: single 0-byte packet, no parity needed.
    if payload.is_empty() {
        if out_shards.is_empty() {
            out_shards.push(Vec::with_capacity(VIDEO_SHARD_HEADER_SIZE));
        }
        let s = &mut out_shards[0];
        s.clear();
        let hdr = VideoShardHeader {
            flags: base_flags,
            fec_group_k: k as u8,
            shard_idx: 0,
            data_shards: 0,
            payload_len: 0,
            frame_id,
            width,
            height,
            fps,
            last_shard_len: 0,
        };
        s.extend_from_slice(&hdr.encode());
        return 1;
    }

    let data_shards = payload.len().div_ceil(shard_max);
    if data_shards > u16::MAX as usize {
        return 0;
    }
    let last_len = payload.len() - (data_shards - 1) * shard_max;
    let groups = data_shards.div_ceil(k);
    let mut emitted = 0usize;

    let mut push_pkt = |idx: usize, pkt_hdr: VideoShardHeader, body: &[u8]| {
        if out_shards.len() <= idx {
            out_shards.push(Vec::with_capacity(VIDEO_SHARD_HEADER_SIZE + VIDEO_SHARD_MAX_PAYLOAD_LAN));
        }
        let s = &mut out_shards[idx];
        s.clear();
        s.extend_from_slice(&pkt_hdr.encode());
        s.extend_from_slice(body);
    };

    if !interleaved {
        let mut parity_buf = [0u8; VIDEO_SHARD_MAX_PAYLOAD_LAN];
        let mut parity_len = 0usize;
        let mut group_idx = 0u16;
        for si in 0..data_shards {
            let start = si * shard_max;
            let end = (start + shard_max).min(payload.len());
            let chunk = &payload[start..end];
            let hdr = VideoShardHeader {
                flags: base_flags,
                fec_group_k: k as u8,
                shard_idx: si as u16,
                data_shards: data_shards as u16,
                payload_len: chunk.len() as u16,
                frame_id,
                width,
                height,
                fps,
                last_shard_len: last_len as u16,
            };
            push_pkt(emitted, hdr, chunk);
            emitted += 1;

            if si % k == 0 {
                parity_buf[..chunk.len()].copy_from_slice(chunk);
                parity_len = chunk.len();
            } else {
                if chunk.len() > parity_len {
                    parity_buf[parity_len..chunk.len()].fill(0);
                    parity_len = chunk.len();
                }
                xor_slice_u64(&mut parity_buf[..chunk.len()], chunk);
            }

            if ((si + 1) % k == 0) || (si + 1 == data_shards) {
                let phdr = VideoShardHeader {
                    flags: base_flags | VSHARD_FLAG_PARITY,
                    fec_group_k: k as u8,
                    shard_idx: group_idx,
                    data_shards: data_shards as u16,
                    payload_len: parity_len as u16,
                    frame_id,
                    width,
                    height,
                    fps,
                    last_shard_len: last_len as u16,
                };
                push_pkt(emitted, phdr, &parity_buf[..parity_len]);
                emitted += 1;
                group_idx = group_idx.wrapping_add(1);
            }
        }
        return emitted;
    }

    // Interleaved XOR-1: shard `si` belongs to group `si % groups`.
    // Emit all data shards first, then all parity shards so a burst loss of up to
    // `groups` consecutive packets spreads 1-loss-per-group and recovers 100%.
    let mut parities = vec![[0u8; VIDEO_SHARD_MAX_PAYLOAD_LAN]; groups];
    let mut plen = vec![0usize; groups];
    let mut pinit = vec![false; groups];
    for si in 0..data_shards {
        let start = si * shard_max;
        let end = (start + shard_max).min(payload.len());
        let chunk = &payload[start..end];
        let hdr = VideoShardHeader {
            flags: base_flags,
            fec_group_k: k as u8,
            shard_idx: si as u16,
            data_shards: data_shards as u16,
            payload_len: chunk.len() as u16,
            frame_id,
            width,
            height,
            fps,
            last_shard_len: last_len as u16,
        };
        push_pkt(emitted, hdr, chunk);
        emitted += 1;

        let g = si % groups;
        if !pinit[g] {
            parities[g][..chunk.len()].copy_from_slice(chunk);
            plen[g] = chunk.len();
            pinit[g] = true;
        } else {
            if chunk.len() > plen[g] {
                parities[g][plen[g]..chunk.len()].fill(0);
                plen[g] = chunk.len();
            }
            xor_slice_u64(&mut parities[g][..chunk.len()], chunk);
        }
    }
    for g in 0..groups {
        let phdr = VideoShardHeader {
            flags: base_flags | VSHARD_FLAG_PARITY,
            fec_group_k: k as u8,
            shard_idx: g as u16,
            data_shards: data_shards as u16,
            payload_len: plen[g] as u16,
            frame_id,
            width,
            height,
            fps,
            last_shard_len: last_len as u16,
        };
        push_pkt(emitted, phdr, &parities[g][..plen[g]]);
        emitted += 1;
    }
    emitted
}

/// Bounded zero-HoL-blocking UDP video frame assembler with XOR-FEC recovery.
/// Keeps at most 4 in-flight frames; if a newer frame completes or arrives far ahead,
/// stale incomplete frames are dropped immediately and `needs_pli` is flagged so OBS
/// requests an instant IDR keyframe from the Gaming PC.
pub struct UdpVideoFecAssembler {
    frames: Vec<InFlightFrame>,
    shard_pool: Vec<Vec<u8>>,
    last_completed_id: Option<u32>,
    last_seen_frame_id: Option<u32>,
    last_seen_shard_idx: u16,
    pub frames_completed: u64,
    pub shards_recovered: u64,
    pub frames_dropped: u64,
    pub shards_received: u64,
    pub shards_ooo: u64,
    pub frames_unrecoverable: u64,
    pub max_burst_loss: u32,
    pub last_pli_reason: u8,
    win_shards_rx: u32,
    win_shards_lost: u32,
    win_shards_ooo: u32,
    win_fec_recovered: u32,
    win_unrecoverable: u32,
    win_burst_loss: u32,
    win_frames_completed: u32,
    win_frame_gaps: u32,
    win_pli_reason: u8,
    pub needs_pli: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FecWindowStats {
    pub shards_rx: u32,
    pub shards_lost: u32,
    pub shards_ooo: u32,
    pub fec_recovered: u32,
    pub unrecoverable: u32,
    pub max_burst_loss: u32,
    pub incomplete_frames: u32,
    pub frames_completed: u32,
    pub frame_gaps: u32,
    pub pli_reason: u8,
}

struct InFlightFrame {
    frame_id: u32,
    flags: u8,
    width: u16,
    height: u16,
    fps: u16,
    k: usize,
    groups: usize,
    shard_max: usize,
    interleaved: bool,
    data_shards: usize,
    last_shard_len: usize,
    data: Vec<Option<Vec<u8>>>,
    parity: Vec<Option<Vec<u8>>>,
    present_data: usize,
    created_at: std::time::Instant,
}

impl InFlightFrame {
    fn new(hdr: &VideoShardHeader) -> Self {
        let k = hdr.fec_group_k.clamp(2, 32) as usize;
        let ds = hdr.data_shards as usize;
        let groups = ds.div_ceil(k);
        let shard_max = vshard_max_payload_for_flags(hdr.flags);
        let interleaved = (hdr.flags & VSHARD_FLAG_INTERLEAVED) != 0;
        Self {
            frame_id: hdr.frame_id,
            flags: hdr.flags & !VSHARD_FLAG_PARITY,
            width: hdr.width,
            height: hdr.height,
            fps: hdr.fps,
            k,
            groups,
            shard_max,
            interleaved,
            data_shards: ds,
            last_shard_len: hdr.last_shard_len as usize,
            data: vec![None; ds],
            parity: vec![None; groups],
            present_data: 0,
            created_at: std::time::Instant::now(),
        }
    }

    #[inline]
    fn group_of(&self, si: usize) -> usize {
        if self.interleaved {
            si % self.groups
        } else {
            si / self.k
        }
    }

    fn expected_len(&self, shard_idx: usize) -> usize {
        if shard_idx + 1 == self.data_shards {
            self.last_shard_len.min(self.shard_max)
        } else {
            self.shard_max
        }
    }

    fn expected_parity_len(&self, group: usize) -> usize {
        if self.interleaved {
            // In group `g`, members are `g, g+groups, ...`. Only a singleton last-shard group is shorter.
            if group + self.groups >= self.data_shards {
                self.expected_len(group)
            } else {
                self.shard_max
            }
        } else {
            let g_start = group * self.k;
            let g_end = (g_start + self.k).min(self.data_shards);
            if g_end - g_start == 1 {
                self.expected_len(g_start)
            } else {
                self.shard_max
            }
        }
    }

    fn try_recover_group(&mut self, group: usize, shards_recovered: &mut u64, pool: &mut Vec<Vec<u8>>) {
        let Some(Some(pbuf)) = self.parity.get(group) else {
            return;
        };
        let mut missing: Option<usize> = None;
        if self.interleaved {
            let mut si = group;
            while si < self.data_shards {
                if self.data[si].is_none() {
                    if missing.is_some() {
                        return;
                    }
                    missing = Some(si);
                }
                si += self.groups;
            }
        } else {
            let start = group * self.k;
            let end = (start + self.k).min(self.data_shards);
            for si in start..end {
                if self.data[si].is_none() {
                    if missing.is_some() {
                        return; // 2+ missing in same group -> unrecoverable by single XOR parity
                    }
                    missing = Some(si);
                }
            }
        }
        let Some(miss_idx) = missing else { return };
        let exact = self.expected_len(miss_idx);
        if pbuf.len() < exact {
            return; // Guard against truncated/spoofed parity shards
        }
        let mut recovered = pool.pop().unwrap_or_else(|| Vec::with_capacity(self.shard_max));
        recovered.clear();
        recovered.extend_from_slice(pbuf);
        if self.interleaved {
            let mut si = group;
            while si < self.data_shards {
                if si != miss_idx {
                    if let Some(ref existing) = self.data[si] {
                        xor_slice_u64(&mut recovered, existing);
                    }
                }
                si += self.groups;
            }
        } else {
            let start = group * self.k;
            let end = (start + self.k).min(self.data_shards);
            for si in start..end {
                if si == miss_idx {
                    continue;
                }
                if let Some(ref existing) = self.data[si] {
                    xor_slice_u64(&mut recovered, existing);
                }
            }
        }
        recovered.truncate(exact);
        self.data[miss_idx] = Some(recovered);
        self.present_data += 1;
        *shards_recovered += 1;
    }

    fn max_consecutive_missing(&self) -> u32 {
        let mut cur = 0u32;
        let mut best = 0u32;
        for slot in &self.data {
            if slot.is_none() {
                cur += 1;
                if cur > best {
                    best = cur;
                }
            } else {
                cur = 0;
            }
        }
        best
    }

    fn missing_count(&self) -> u32 {
        self.data_shards.saturating_sub(self.present_data) as u32
    }

    fn recycle_into(&mut self, pool: &mut Vec<Vec<u8>>) {
        const MAX_POOL: usize = 2048;
        for slot in &mut self.data {
            if let Some(mut v) = slot.take() {
                if pool.len() < MAX_POOL {
                    v.clear();
                    pool.push(v);
                }
            }
        }
        for slot in &mut self.parity {
            if let Some(mut v) = slot.take() {
                if pool.len() < MAX_POOL {
                    v.clear();
                    pool.push(v);
                }
            }
        }
    }

    fn assemble_into(&self, out: &mut Vec<u8>) {
        out.clear();
        let cap = (self.data_shards.saturating_sub(1)) * self.shard_max + self.last_shard_len;
        out.reserve(cap.saturating_sub(out.capacity()));
        for si in 0..self.data_shards {
            if let Some(ref chunk) = self.data[si] {
                out.extend_from_slice(chunk);
            }
        }
    }
}

/// Completed video frame returned by `UdpVideoFecAssembler::push_shard`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompletedVideoFrame {
    pub frame_id: u32,
    pub cam_flags: u8,
    pub width: u16,
    pub height: u16,
    pub fps: u16,
}

impl Default for UdpVideoFecAssembler {
    fn default() -> Self {
        Self::new()
    }
}

impl UdpVideoFecAssembler {
    pub fn new() -> Self {
        Self {
            frames: Vec::with_capacity(4),
            shard_pool: Vec::with_capacity(256),
            last_completed_id: None,
            last_seen_frame_id: None,
            last_seen_shard_idx: 0,
            frames_completed: 0,
            shards_recovered: 0,
            frames_dropped: 0,
            shards_received: 0,
            shards_ooo: 0,
            frames_unrecoverable: 0,
            max_burst_loss: 0,
            last_pli_reason: PLI_REASON_NONE,
            win_shards_rx: 0,
            win_shards_lost: 0,
            win_shards_ooo: 0,
            win_fec_recovered: 0,
            win_unrecoverable: 0,
            win_burst_loss: 0,
            win_frames_completed: 0,
            win_frame_gaps: 0,
            win_pli_reason: PLI_REASON_NONE,
            needs_pli: false,
        }
    }

    pub fn in_flight_incomplete(&self) -> u32 {
        self.frames.len() as u32
    }

    pub fn peek_window_stats(&self) -> FecWindowStats {
        FecWindowStats {
            shards_rx: self.win_shards_rx,
            shards_lost: self.win_shards_lost,
            shards_ooo: self.win_shards_ooo,
            fec_recovered: self.win_fec_recovered,
            unrecoverable: self.win_unrecoverable,
            max_burst_loss: self.win_burst_loss,
            incomplete_frames: self.frames.len() as u32,
            frames_completed: self.win_frames_completed,
            frame_gaps: self.win_frame_gaps,
            pli_reason: self.win_pli_reason,
        }
    }

    pub fn take_window_stats(&mut self) -> FecWindowStats {
        let s = self.peek_window_stats();
        self.win_shards_rx = 0;
        self.win_shards_lost = 0;
        self.win_shards_ooo = 0;
        self.win_fec_recovered = 0;
        self.win_unrecoverable = 0;
        self.win_burst_loss = 0;
        self.win_frames_completed = 0;
        self.win_frame_gaps = 0;
        self.win_pli_reason = PLI_REASON_NONE;
        s
    }

    fn note_dropped_frame(&mut self, frame: &InFlightFrame, reason: u8) {
        let miss = frame.missing_count();
        let burst = frame.max_consecutive_missing();
        self.frames_dropped += 1;
        self.frames_unrecoverable += 1;
        self.win_unrecoverable = self.win_unrecoverable.saturating_add(1);
        self.win_shards_lost = self.win_shards_lost.saturating_add(miss);
        if burst > self.max_burst_loss {
            self.max_burst_loss = burst;
        }
        if burst > self.win_burst_loss {
            self.win_burst_loss = burst;
        }
        self.last_pli_reason = reason;
        self.win_pli_reason = reason;
        self.needs_pli = true;
    }

    pub fn take_pli(&mut self) -> bool {
        std::mem::replace(&mut self.needs_pli, false)
    }

    pub fn release_buffers(&mut self) {
        self.frames.clear();
        self.shard_pool.clear();
        self.shard_pool.shrink_to_fit();
        self.last_completed_id = None;
        self.last_seen_frame_id = None;
        self.last_seen_shard_idx = 0;
        let _ = self.take_window_stats();
        self.needs_pli = false;
    }

    /// Expire stalled incomplete frames (e.g. static screen after a double-loss) and flag PLI.
    pub fn expire_stale(&mut self, max_age: std::time::Duration) -> usize {
        if self.frames.is_empty() {
            return 0;
        }
        let now = std::time::Instant::now();
        let mut dropped = 0usize;
        let mut i = 0;
        while i < self.frames.len() {
            if now.duration_since(self.frames[i].created_at) > max_age {
                let mut old = self.frames.swap_remove(i);
                self.note_dropped_frame(&old, PLI_REASON_STALE_TIMEOUT);
                old.recycle_into(&mut self.shard_pool);
                dropped += 1;
            } else {
                i += 1;
            }
        }
        dropped
    }

    pub fn push_shard(
        &mut self,
        pkt: &[u8],
        out_payload: &mut Vec<u8>,
    ) -> Option<CompletedVideoFrame> {
        let hdr = VideoShardHeader::decode(pkt)?;
        let body = pkt.get(VIDEO_SHARD_HEADER_SIZE..VIDEO_SHARD_HEADER_SIZE + hdr.payload_len as usize)?;

        if let Some(last) = self.last_completed_id {
            let diff = hdr.frame_id.wrapping_sub(last) as i32;
            // Allow genuine sender restart (frame_id restarts near 1); block all other old/reordered shards.
            let restart = hdr.frame_id < 16 && last > 1000;
            if restart {
                self.last_completed_id = None;
                self.last_seen_frame_id = None;
                self.last_seen_shard_idx = 0;
                for f in &mut self.frames {
                    f.recycle_into(&mut self.shard_pool);
                }
                self.frames.clear();
            } else if diff <= 0 {
                return None;
            }
        }

        // Control/privacy-muted empty frame completes immediately.
        if hdr.data_shards == 0 && !hdr.is_parity() {
            out_payload.clear();
            let mut i = 0;
            while i < self.frames.len() {
                if (self.frames[i].frame_id.wrapping_sub(hdr.frame_id) as i32) > 0 {
                    i += 1;
                } else {
                    let mut old = self.frames.swap_remove(i);
                    self.note_dropped_frame(&old, PLI_REASON_STALE_TIMEOUT);
                    old.recycle_into(&mut self.shard_pool);
                }
            }
            self.last_completed_id = Some(hdr.frame_id);
            self.frames_completed += 1;
            self.win_frames_completed = self.win_frames_completed.saturating_add(1);
            return Some(CompletedVideoFrame {
                frame_id: hdr.frame_id,
                cam_flags: vshard_flags_to_cam(hdr.flags),
                width: hdr.width,
                height: hdr.height,
                fps: hdr.fps,
            });
        }

        // Guard memory against malicious/corrupted shard_total (8192 * 1392 ~= 11.4 MB max frame)
        if hdr.data_shards as usize > 8_192 {
            return None;
        }

        // Locate or insert bounded in-flight frame (max 3 for rapid loss detection).
        let base_flags = hdr.flags & !VSHARD_FLAG_PARITY;
        let pos = match self.frames.iter().position(|f| f.frame_id == hdr.frame_id) {
            Some(i) => {
                let existing = &self.frames[i];
                // Consistency check across shards of the same frame_id.
                if existing.data_shards != hdr.data_shards as usize
                    || existing.k != hdr.fec_group_k.clamp(2, 32) as usize
                    || existing.last_shard_len != hdr.last_shard_len as usize
                    || existing.flags != base_flags
                {
                    return None;
                }
                i
            }
            None => {
                if self.frames.len() >= 3 {
                    // Reject delayed shards older than every live in-flight frame so they cannot
                    // evict newer frames or double-count losses.
                    let min_pos = self
                        .frames
                        .iter()
                        .enumerate()
                        .min_by_key(|(_, f)| f.frame_id.wrapping_sub(hdr.frame_id) as i32)
                        .map(|(idx, f)| (idx, hdr.frame_id.wrapping_sub(f.frame_id) as i32));
                    if let Some((min_i, diff_vs_oldest)) = min_pos {
                        if diff_vs_oldest <= 0 {
                            return None;
                        }
                        let mut old = self.frames.remove(min_i);
                        self.note_dropped_frame(&old, PLI_REASON_SHARD_LOSS);
                        old.recycle_into(&mut self.shard_pool);
                    }
                }
                self.frames.push(InFlightFrame::new(&hdr));
                self.frames.len() - 1
            }
        };

        let is_duplicate = if hdr.is_parity() {
            let g = hdr.shard_idx as usize;
            g < self.frames[pos].parity.len() && self.frames[pos].parity[g].is_some()
        } else {
            let si = hdr.shard_idx as usize;
            si < self.frames[pos].data_shards && self.frames[pos].data[si].is_some()
        };
        if !is_duplicate {
            self.shards_received += 1;
            self.win_shards_rx = self.win_shards_rx.saturating_add(1);
            if let Some(prev_fid) = self.last_seen_frame_id {
                let fdiff = hdr.frame_id.wrapping_sub(prev_fid) as i32;
                if fdiff < 0 || (fdiff == 0 && !hdr.is_parity() && hdr.shard_idx < self.last_seen_shard_idx) {
                    self.shards_ooo += 1;
                    self.win_shards_ooo = self.win_shards_ooo.saturating_add(1);
                } else if fdiff > 0 {
                    self.last_seen_frame_id = Some(hdr.frame_id);
                    self.last_seen_shard_idx = if hdr.is_parity() { 0 } else { hdr.shard_idx };
                } else if !hdr.is_parity() {
                    self.last_seen_shard_idx = hdr.shard_idx;
                }
            } else {
                self.last_seen_frame_id = Some(hdr.frame_id);
                self.last_seen_shard_idx = if hdr.is_parity() { 0 } else { hdr.shard_idx };
            }
        }

        let frame = &mut self.frames[pos];
        let rec_before = self.shards_recovered;
        if hdr.is_parity() {
            let g = hdr.shard_idx as usize;
            if g >= frame.parity.len() {
                return None;
            }
            let expected_plen = frame.expected_parity_len(g);
            if body.len() != expected_plen {
                return None;
            }
            if frame.parity[g].is_none() {
                let mut buf = self.shard_pool.pop().unwrap_or_else(|| Vec::with_capacity(frame.shard_max));
                buf.clear();
                buf.extend_from_slice(body);
                frame.parity[g] = Some(buf);
                frame.try_recover_group(g, &mut self.shards_recovered, &mut self.shard_pool);
            }
        } else {
            let si = hdr.shard_idx as usize;
            if si >= frame.data_shards || body.len() != frame.expected_len(si) {
                return None;
            }
            if frame.data[si].is_none() {
                let mut buf = self.shard_pool.pop().unwrap_or_else(|| Vec::with_capacity(frame.shard_max));
                buf.clear();
                buf.extend_from_slice(body);
                frame.data[si] = Some(buf);
                frame.present_data += 1;
                let g = frame.group_of(si);
                frame.try_recover_group(g, &mut self.shards_recovered, &mut self.shard_pool);
            }
        }
        let rec_delta = self.shards_recovered.saturating_sub(rec_before);
        if rec_delta > 0 {
            self.win_fec_recovered = self.win_fec_recovered.saturating_add(rec_delta as u32);
            self.win_shards_lost = self.win_shards_lost.saturating_add(rec_delta as u32);
        }

        if frame.present_data == frame.data_shards {
            let mut done = self.frames.swap_remove(pos);
            // Drop any older incomplete frames immediately (zero HoL blocking!).
            let mut i = 0;
            while i < self.frames.len() {
                if (self.frames[i].frame_id.wrapping_sub(done.frame_id) as i32) <= 0 {
                    let mut old = self.frames.swap_remove(i);
                    self.note_dropped_frame(&old, PLI_REASON_SHARD_LOSS);
                    old.recycle_into(&mut self.shard_pool);
                } else {
                    i += 1;
                }
            }
            done.assemble_into(out_payload);
            done.recycle_into(&mut self.shard_pool);
            if let Some(prev) = self.last_completed_id {
                let step = done.frame_id.wrapping_sub(prev) as i32;
                if step > 1 && step < 1000 {
                    self.win_frame_gaps = self.win_frame_gaps.saturating_add((step - 1) as u32);
                }
            }
            self.last_completed_id = Some(done.frame_id);
            self.frames_completed += 1;
            self.win_frames_completed = self.win_frames_completed.saturating_add(1);
            return Some(CompletedVideoFrame {
                frame_id: done.frame_id,
                cam_flags: vshard_flags_to_cam(done.flags),
                width: done.width,
                height: done.height,
                fps: done.fps,
            });
        }
        None
    }
}

/// Binary frame header for TCP camera bridge (`GET /stream/cam` on `:48280`).
/// Total 20 bytes, followed immediately by `payload_len` bytes of MJPEG (or 0 bytes when privacy muted).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CamFrameHeader {
    pub flags: u8,
    pub width: u16,
    pub height: u16,
    pub fps: u16,
    pub sync_offset_ms: i16,
    pub payload_len: u32,
}

impl CamFrameHeader {
    #[inline]
    pub fn encode(&self) -> [u8; CAM_HEADER_SIZE] {
        let mut out = [0u8; CAM_HEADER_SIZE];
        out[0..4].copy_from_slice(&MAGIC_CAM);
        out[4] = self.flags;
        out[5] = 0;
        out[6..8].copy_from_slice(&self.width.to_le_bytes());
        out[8..10].copy_from_slice(&self.height.to_le_bytes());
        out[10..12].copy_from_slice(&self.fps.to_le_bytes());
        out[12..14].copy_from_slice(&self.sync_offset_ms.to_le_bytes());
        out[14..16].copy_from_slice(&0u16.to_le_bytes());
        out[16..20].copy_from_slice(&self.payload_len.to_le_bytes());
        out
    }

    #[inline]
    pub fn decode(buf: &[u8]) -> Option<Self> {
        if buf.len() < CAM_HEADER_SIZE || buf[0..4] != MAGIC_CAM {
            return None;
        }
        let payload_len = u32::from_le_bytes([buf[16], buf[17], buf[18], buf[19]]);
        if payload_len > 16 * 1024 * 1024 {
            return None;
        }
        Some(Self {
            flags: buf[4],
            width: u16::from_le_bytes([buf[6], buf[7]]),
            height: u16::from_le_bytes([buf[8], buf[9]]),
            fps: u16::from_le_bytes([buf[10], buf[11]]),
            sync_offset_ms: i16::from_le_bytes([buf[12], buf[13]]),
            payload_len,
        })
    }

    #[inline]
    pub fn is_privacy_muted(&self) -> bool {
        (self.flags & CAM_FLAG_PRIVACY_MUTED) != 0
    }

    #[inline]
    pub fn is_mirrored(&self) -> bool {
        (self.flags & CAM_FLAG_MIRROR) != 0
    }

    #[inline]
    pub fn is_h264(&self) -> bool {
        (self.flags & CAM_FLAG_H264) != 0
    }

    #[inline]
    pub fn is_hevc(&self) -> bool {
        (self.flags & CAM_FLAG_HEVC) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pcm_roundtrip_and_xor_fec_recovery() {
        let mut p0 = Vec::new();
        let mut p1 = Vec::new();
        let mut pf = Vec::new();
        let s0 = vec![0.25f32; FRAME_SAMPLES * 2];
        let s1 = vec![-0.5f32; FRAME_SAMPLES * 2];
        encode_pcm_packet(BUS_GAME, 2, 10, &s0, &mut p0);
        encode_pcm_packet(BUS_GAME, 2, 11, &s1, &mut p1);
        encode_xor_parity(BUS_GAME, 2, 11, &p0[HEADER_SIZE..], &p1[HEADER_SIZE..], &mut pf);

        let mut rx = JitterFecReceiver::new(10);
        // Simulate packet 10 lost! Push only packet 11 + parity + packet 12 + packet 13
        let h1 = PacketHeader::decode(&p1).unwrap();
        let hf = PacketHeader::decode(&pf).unwrap();
        rx.push_packet(h1, &p1[HEADER_SIZE..]);
        rx.push_packet(hf, &pf[HEADER_SIZE..]);
        assert_eq!(rx.packets_recovered, 1);

        // Verify packet 10 was recovered accurately
        let idx10 = 10usize & 63;
        assert!(rx.slots[idx10].valid && rx.slots[idx10].seq == 10);
        assert_eq!(rx.slots[idx10].data, p0[HEADER_SIZE..]);
    }

    #[test]
    fn test_hello_pong_and_discovery() {
        let h = encode_hello(BUS_MIC, 123_456_789);
        assert_eq!(decode_hello(&h), Some((BUS_MIC, 123_456_789)));
        let hw = encode_hello_with_flags(BUS_MUSIC, HELLO_FLAG_WIFI, 999_888);
        assert_eq!(
            decode_hello_with_flags(&hw),
            Some((BUS_MUSIC, HELLO_FLAG_WIFI, 999_888))
        );
        let p = encode_pong(BUS_RETURN, 123_456_789);
        assert_eq!(decode_pong(&p), Some((BUS_RETURN, 123_456_789)));

        // Legacy v2.0.x 7-field beacon remains backward-compatible
        let legacy = b"PLKD|sender|OLD-PC|48200|48201|48202|48280";
        let dl = decode_discovery_beacon(legacy).unwrap();
        assert_eq!(dl.hostname, "OLD-PC");
        assert_eq!(dl.music_port, DEFAULT_MUSIC_PORT);
        assert_eq!(dl.return_port, DEFAULT_RETURN_PORT);
        assert_eq!(dl.link_type, "unknown");

        // v2.1.0 10-field beacon carries Music/Return ports and Wi-Fi/LAN link type
        let b = encode_discovery_beacon_v2(
            "sender",
            "GAMING-PC",
            48200,
            48201,
            48202,
            48280,
            48204,
            48203,
            "lan",
        );
        let d = decode_discovery_beacon(&b).unwrap();
        assert_eq!(d.role, "sender");
        assert_eq!(d.hostname, "GAMING-PC");
        assert_eq!(d.game_port, 48200);
        assert_eq!(d.web_port, 48280);
        assert_eq!(d.music_port, 48204);
        assert_eq!(d.return_port, 48203);
        assert_eq!(d.link_type, "lan");
        assert!(DEFAULT_GAME_PORT == 48300 && DEFAULT_DISCOVERY_PORT == 48309);
        let targets = discovery_broadcast_targets("192.168.1.39", DEFAULT_DISCOVERY_PORT);
        assert!(targets.iter().any(|a| a.to_string() == "255.255.255.255:48309"));
        assert!(targets.iter().any(|a| a.to_string() == "192.168.1.255:48309"));
        assert!(targets.iter().any(|a| a.to_string() == "127.0.0.1:48309"));
        let s1 = bind_discovery_udp_reuse(48399).expect("bind s1");
        let s2 = bind_discovery_udp_reuse(48399).expect("bind s2 with SO_REUSEADDR");
        assert_eq!(s1.local_addr().unwrap().port(), 48399);
        assert_eq!(s2.local_addr().unwrap().port(), 48399);
    }

    #[test]
    fn test_cam_frame_header_roundtrip() {
        let hdr = CamFrameHeader {
            flags: CAM_FLAG_MIRROR,
            width: 1280,
            height: 720,
            fps: 30,
            sync_offset_ms: -45,
            payload_len: 42_310,
        };
        let enc = hdr.encode();
        let dec = CamFrameHeader::decode(&enc).unwrap();
        assert_eq!(dec, hdr);
        assert!(dec.is_mirrored());
        assert!(!dec.is_privacy_muted());
    }

    #[test]
    fn test_10ms_20ms_frames_and_dtx_wakeup() {
        let mut rx = JitterFecReceiver::new(10);
        let mut pkt = Vec::new();
        // 10 ms stereo = 480 frames * 2 ch = 960 floats -> 1920 bytes
        let s10 = vec![0.3f32; 480 * 2];
        encode_pcm_packet(BUS_GAME, 2, 100, &s10, &mut pkt);
        let h1 = PacketHeader::decode(&pkt).unwrap();
        rx.push_packet(h1, &pkt[HEADER_SIZE..]);
        encode_pcm_packet(BUS_GAME, 2, 101, &s10, &mut pkt);
        let h2 = PacketHeader::decode(&pkt).unwrap();
        rx.push_packet(h2, &pkt[HEADER_SIZE..]);
        let mut out = Vec::new();
        assert_eq!(rx.pop_frame_into(101, &mut out), Some(2));
        assert_eq!(out.len(), 1920);

        // Send DTX silence keepalive -> resets playhead cleanly, next frame after gap has 0 lost packets!
        let dtx = encode_dtx_keepalive(BUS_GAME, 2, 102);
        let hd = PacketHeader::decode(&dtx).unwrap();
        rx.push_packet(hd, &[]);
        encode_pcm_packet(BUS_GAME, 2, 500, &s10, &mut pkt);
        let h3 = PacketHeader::decode(&pkt).unwrap();
        rx.push_packet(h3, &pkt[HEADER_SIZE..]);
        encode_pcm_packet(BUS_GAME, 2, 501, &s10, &mut pkt);
        let h4 = PacketHeader::decode(&pkt).unwrap();
        rx.push_packet(h4, &pkt[HEADER_SIZE..]);
        assert_eq!(rx.pop_frame_into(501, &mut out), Some(2));
        assert_eq!(rx.packets_lost, 0);
    }

    #[test]
    fn test_video_source_id_and_capabilities() {
        assert_eq!(normalize_source_id(""), "primary");
        assert_eq!(normalize_source_id("  Slot_2!@#  "), "slot_2");
        assert_eq!(normalize_source_id("cam/../../evil"), "camevil");
        assert_eq!(extract_query_param("a=1&source=slot2&b=3", "source"), Some("slot2"));
        assert_eq!(extract_query_param("a=1", "source"), None);
        let single = video_capabilities_flags(false);
        let multi = video_capabilities_flags(true);
        assert_ne!(single & VIDEO_CAP_PRIVACY_MASK, 0);
        assert_eq!(single & VIDEO_CAP_MULTI_SCREEN, 0);
        assert_ne!(multi & VIDEO_CAP_MULTI_SCREEN, 0);
    }

    #[test]
    fn test_udp_video_fec_recovers_single_loss_including_last_partial_shard() {
        let payload: Vec<u8> = (0..6733).map(|i| ((i * 37) & 0xFF) as u8).collect();
        let mut shards = Vec::new();
        let n = encode_video_fec_shards(
            42,
            VSHARD_FLAG_H264 | VSHARD_FLAG_KEYFRAME,
            1920,
            1080,
            60,
            4,
            &payload,
            &mut shards,
        );
        // 6733 bytes -> 6 data shards (5*1200 + 733) + 2 parity shards (group 0 of 4, group 1 of 2)
        assert_eq!(n, 8);

        let mut asm = UdpVideoFecAssembler::new();
        let mut out = Vec::new();
        // Drop shard index 1 (in group 0) AND shard index 5 (the partial LAST shard in group 1!)
        let mut done = None;
        for (i, s) in shards.iter().enumerate() {
            if i == 1 || i == 6 {
                // i=6 is data shard 5 (since parity 0 was emitted at i=4)
                continue;
            }
            if let Some(f) = asm.push_shard(s, &mut out) {
                done = Some(f);
            }
        }
        let f = done.expect("Expected XOR-FEC to recover both missing shards");
        assert_eq!(f.frame_id, 42);
        assert_eq!(f.cam_flags, CAM_FLAG_H264 | CAM_FLAG_KEYFRAME);
        assert_eq!(asm.shards_recovered, 2);
        assert_eq!(out, payload);
        assert!(!asm.take_pli());
    }

    #[test]
    fn test_udp_video_fec_double_loss_triggers_pli_no_hol_block() {
        let p1 = vec![0xAAu8; 3000];
        let p2 = vec![0x55u8; 1000];
        let mut s1 = Vec::new();
        let mut s2 = Vec::new();
        let n1 = encode_video_fec_shards(1, VSHARD_FLAG_H264, 1280, 720, 60, 4, &p1, &mut s1);
        let n2 = encode_video_fec_shards(2, VSHARD_FLAG_H264 | VSHARD_FLAG_KEYFRAME, 1280, 720, 60, 4, &p2, &mut s2);

        let mut asm = UdpVideoFecAssembler::new();
        let mut out = Vec::new();
        // Drop two shards from frame 1 -> unrecoverable
        for s in &s1[2..n1] {
            assert!(asm.push_shard(s, &mut out).is_none());
        }
        // Frame 2 arrives completely -> must immediately complete and flag PLI (no HoL blocking!)
        let mut done = None;
        for s in &s2[..n2] {
            if let Some(f) = asm.push_shard(s, &mut out) {
                done = Some(f);
            }
        }
        assert_eq!(done.unwrap().frame_id, 2);
        assert_eq!(out, p2);
        assert_eq!(asm.frames_dropped, 1);
        assert!(asm.take_pli());
        assert!(!asm.take_pli());
    }

    #[test]
    fn test_video_ctrl_packet_roundtrip() {
        let c = VideoCtrlPacket {
            kind: VKIND_PLI,
            flags: 0x0003,
            last_frame_id: 9876,
            ts_us: 123_456,
        };
        let enc = c.encode();
        assert_eq!(VideoCtrlPacket::decode(&enc), Some(c));
    }

    #[test]
    fn test_interleaved_video_fec_recovers_burst_loss() {
        // 16 full 1200 B data shards, k=4 -> 4 groups; drop 4 CONSECUTIVE shards (burst loss!)
        let payload: Vec<u8> = (0..(15 * 1200 + 777)).map(|i| ((i * 53) & 0xFF) as u8).collect();
        let mut shards = Vec::new();
        let n = encode_video_fec_shards_ex(
            77,
            VSHARD_FLAG_H264 | VSHARD_FLAG_KEYFRAME,
            1920,
            1080,
            60,
            4,
            VIDEO_SHARD_MAX_PAYLOAD,
            true,
            &payload,
            &mut shards,
        );
        assert_eq!(n, 20);
        let mut asm = UdpVideoFecAssembler::new();
        let mut out = Vec::new();
        let mut done = None;
        for (i, s) in shards[..n].iter().enumerate() {
            if (4..8).contains(&i) {
                continue; // 4 consecutive shards lost!
            }
            if let Some(f) = asm.push_shard(s, &mut out) {
                done = Some(f);
            }
        }
        let f = done.expect("Interleaved XOR-1 must recover 4 consecutive lost shards");
        assert_eq!(f.frame_id, 77);
        assert_eq!(asm.shards_recovered, 4);
        assert_eq!(out, payload);
    }

    #[test]
    fn test_mtu_1392_video_fec_roundtrip_and_recovery() {
        let payload: Vec<u8> = (0..(1392 * 7 + 511)).map(|i| ((i * 29) & 0xFF) as u8).collect();
        let mut shards = Vec::new();
        let n = encode_video_fec_shards_ex(
            88,
            VSHARD_FLAG_H264,
            2560,
            1440,
            60,
            4,
            VIDEO_SHARD_MAX_PAYLOAD_LAN,
            true,
            &payload,
            &mut shards,
        );
        assert_eq!(n, 10); // 8 data + 2 parity
        let mut asm = UdpVideoFecAssembler::new();
        let mut out = Vec::new();
        let mut done = None;
        for (i, s) in shards[..n].iter().enumerate() {
            if i == 0 || i == 7 {
                continue; // drop first full 1392 B shard + partial last shard
            }
            if let Some(f) = asm.push_shard(s, &mut out) {
                done = Some(f);
            }
        }
        assert_eq!(done.expect("MTU-1392 recovery").frame_id, 88);
        assert_eq!(out, payload);
    }

    #[test]
    fn test_video_fec_expire_stale_and_empty_heartbeat_pli() {
        let p = vec![0x77u8; 4000];
        let mut s = Vec::new();
        let n = encode_video_fec_shards(10, VSHARD_FLAG_H264, 1280, 720, 60, 4, &p, &mut s);
        let mut asm = UdpVideoFecAssembler::new();
        let mut out = Vec::new();
        assert!(asm.push_shard(&s[0], &mut out).is_none());
        let mut hb = Vec::new();
        encode_video_fec_shards(11, VSHARD_FLAG_H264, 1280, 720, 60, 4, &[], &mut hb);
        let _ = asm.push_shard(&hb[0], &mut out);
        assert!(asm.take_pli(), "empty heartbeat clearing incomplete frame must trigger PLI");

        assert!(asm.push_shard(&s[0], &mut out).is_none()); // old id ignored
        let mut s2 = Vec::new();
        let _ = encode_video_fec_shards(12, VSHARD_FLAG_H264, 1280, 720, 60, 4, &p, &mut s2);
        let _ = asm.push_shard(&s2[0], &mut out);
        std::thread::sleep(std::time::Duration::from_millis(15));
        assert_eq!(asm.expire_stale(std::time::Duration::from_millis(5)), 1);
        assert!(asm.take_pli(), "expire_stale must flag PLI");
        let _ = n;
    }

    #[test]
    fn test_jitter_rfc3550_and_tight_max_cap_5ms() {
        let mut rx = JitterFecReceiver::new(10);
        assert_eq!(rx.target_frames(), 2);
        assert_eq!(rx.max_delay_frames, 4); // 20 ms ceiling, not 60-120 ms!
        rx.observe_arrival_us(0, 0);
        rx.observe_arrival_us(1, 5_000);
        rx.observe_arrival_us(2, 13_000); // +3 ms jitter
        rx.observe_arrival_us(3, 15_000);
        assert!(rx.jitter_ms() > 0.1);
        assert!(seq_is_newer(10, Some(9)));
        assert!(!seq_is_newer(8, Some(9)));
        assert!(seq_is_newer(1, Some(u32::MAX - 2)));
    }

    #[test]
    fn receiver_feedback_bench_and_adaptive_fec_roundtrip() {
        let fb = ReceiverFeedbackPacket {
            pli_reason: PLI_REASON_SHARD_LOSS,
            flags: VSTAT_FLAG_WIFI | VSTAT_FLAG_HW_DECODE,
            rx_kbps: 14_250,
            rx_fps_x10: 1185,
            decode_fps_x10: 1180,
            loss_ppm: 7_500,
            burst_loss: 2,
            ooo_packets: 3,
            jitter_us: 4_100,
            rtt_us: 6_200,
            fec_recovered: 9,
            fec_unrecoverable: 1,
            incomplete_frames: 1,
            decode_queue_delay_us: 8_400,
            echo_ts_us: 99_123,
            seq: 42,
            session_id: 7,
        };
        let dec = ReceiverFeedbackPacket::decode(&fb.encode()).unwrap();
        assert_eq!(dec, fb);
        assert!((dec.loss_pct() - 0.75).abs() < 0.001);
        assert_eq!(pli_reason_name(dec.pli_reason), "shard_loss");

        let bh = NetBenchHeader {
            kind: BENCH_KIND_DATA,
            session_id: 77,
            seq: 1234,
            ts_us: 55_667_788,
            payload_len: 1200,
        };
        assert_eq!(NetBenchHeader::decode(&bh.encode()), None, "truncated BENCH_KIND_DATA must be rejected");
        let mut full_bh = vec![0u8; NET_BENCH_HEADER_SIZE + 1200];
        full_bh[..NET_BENCH_HEADER_SIZE].copy_from_slice(&bh.encode());
        assert_eq!(NetBenchHeader::decode(&full_bh), Some(bh));
        // Anti-spiral: congested Wi-Fi with moderate burst keeps k=8 instead of ramping FEC to k=4.
        assert_eq!(adaptive_fec_k(true, 0.0, 2, true), 8);
        assert_eq!(win_rt::classify_adapter_kind(6, "Realtek PCIe 2.5GbE"), win_rt::LinkKind::Ethernet);
        assert_eq!(win_rt::classify_adapter_kind(71, "Intel(R) Wi-Fi 6 AX201"), win_rt::LinkKind::Wifi);
        assert_eq!(win_rt::classify_adapter_kind(53, "WireGuard Tunnel"), win_rt::LinkKind::Vpn);
        assert_eq!(win_rt::classify_adapter_kind(6, "Hyper-V Virtual Ethernet"), win_rt::LinkKind::Virtual);
        assert_eq!(win_rt::classify_adapter_kind(24, "Software Loopback"), win_rt::LinkKind::Loopback);

        assert_eq!(adaptive_fec_k(true, 0.0, 0, false), 8);
        assert_eq!(adaptive_fec_k(true, 0.5, 1, false), 6);
        assert_eq!(adaptive_fec_k(true, 0.5, 1, true), 8);
        assert_eq!(adaptive_fec_k(true, 2.0, 1, true), 4);
        assert_eq!(adaptive_fec_k(false, 0.0, 0, false), 16);
        assert_eq!(adaptive_fec_k(false, 0.8, 1, false), 8);
        assert!(fec_overhead_ratio(8) < fec_overhead_ratio(4));
    }

    #[test]
    #[ignore]
    fn bench_udp_fec_burst() {
        let sizes = [50_000usize, 150_000, 350_000, 500_000];
        let ks = [4u8, 8u8];
        let losses_x10 = [0u32, 5, 10, 20]; // 0%, 0.5%, 1%, 2%
        for &sz in &sizes {
            let payload: Vec<u8> = (0..sz).map(|i| ((i.wrapping_mul(131)) ^ (i >> 3)) as u8).collect();
            for &k in &ks {
                for &loss_x10 in &losses_x10 {
                    let mut shards = Vec::new();
                    let t_enc = std::time::Instant::now();
                    let total_shards = encode_video_fec_shards(
                        10,
                        VSHARD_FLAG_H264 | VSHARD_FLAG_KEYFRAME,
                        2560,
                        1440,
                        60,
                        k,
                        &payload,
                        &mut shards,
                    );
                    let enc_us = t_enc.elapsed().as_micros();

                    let mut asm = UdpVideoFecAssembler::new();
                    let mut out = Vec::with_capacity(sz);
                    let t_rx = std::time::Instant::now();
                    let mut done = false;
                    let stride = if loss_x10 == 0 { usize::MAX } else { (1000 / loss_x10 as usize).max(2) };
                    for (i, s) in shards[..total_shards].iter().enumerate() {
                        if loss_x10 > 0 && i % stride == 1 {
                            continue;
                        }
                        if asm.push_shard(s, &mut out).is_some() {
                            done = true;
                        }
                    }
                    let rx_us = t_rx.elapsed().as_micros();
                    let ok_exact = done && out == payload;
                    println!(
                        "BENCH_FEC {{\"bytes\":{sz},\"fec_k\":{k},\"loss_pct\":{:.1},\"shards\":{total_shards},\"enc_us\":{enc_us},\"rx_us\":{rx_us},\"recovered\":{},\"ok\":{ok_exact}}}",
                        loss_x10 as f64 / 10.0,
                        asm.shards_recovered
                    );
                }
            }
        }
    }
}
