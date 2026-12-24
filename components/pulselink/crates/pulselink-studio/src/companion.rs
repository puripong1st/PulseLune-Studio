//! Moonlight / Sunshine Companion Monitor + LAN Auto-Discovery Beacon (UDP 48209).
//! Zero child-process spawns: inspects running executables from in-memory ToolHelp snapshot.

use crate::config::{DiscoveredPeer, SharedState};
use pulselink_proto::{
    bind_discovery_udp_reuse, decode_discovery_beacon, discovery_broadcast_targets,
    encode_discovery_beacon_v2, DEFAULT_DISCOVERY_PORT,
};
use std::collections::HashMap;
use std::net::UdpSocket;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry, MIB_IFROW};

const IF_TYPE_ETHERNET_CSMACD: u32 = 6;
const IF_TYPE_IEEE80211: u32 = 71;

/// Pure-Win32 zero-spawn detection of whether the Gaming PC's active interface is wired LAN or Wi-Fi.
pub fn detect_link_type() -> String {
    unsafe {
        let mut if_idx = 0u32;
        // 8.8.8.8 in network byte order = 0x08080808 -> resolves default outbound interface
        if GetBestInterface(0x0808_0808, &mut if_idx) == 0 {
            let mut row = MIB_IFROW {
                dwIndex: if_idx,
                ..Default::default()
            };
            if GetIfEntry(&mut row) == 0 {
                return match row.dwType {
                    IF_TYPE_IEEE80211 => "wifi".to_string(),
                    IF_TYPE_ETHERNET_CSMACD => "lan".to_string(),
                    _ => "unknown".to_string(),
                };
            }
        }
    }
    "unknown".to_string()
}

pub fn detect_lan_ip() -> String {
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

pub fn detect_hostname() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Gaming-PC".to_string())
}

pub fn start_companion_and_discovery(state: Arc<SharedState>) {
    let lan_ip = detect_lan_ip();
    let hostname = detect_hostname();
    let link_type = detect_link_type();
    if let Ok(mut comp) = state.companion.lock() {
        comp.lan_ip = lan_ip.clone();
        comp.hostname = hostname.clone();
        comp.detected_link_type = link_type.clone();
    }
    state.bump_config_version();

    // Thread 2: LAN Auto-Discovery UDP Beacon (broadcasts sender + discovers OBS peers)
    {
        let st = state.clone();
        let host_c = hostname;
        let lan_ip_c = lan_ip.clone();
        thread::spawn(move || {
            let Some(sock) = bind_discovery_udp_reuse(DEFAULT_DISCOVERY_PORT) else { return };
            let _ = sock.set_broadcast(true);
            let _ = sock.set_read_timeout(Some(Duration::from_millis(800)));
            let targets = discovery_broadcast_targets(&lan_ip_c, DEFAULT_DISCOVERY_PORT);

            let mut peers: HashMap<String, (String, Instant)> = HashMap::new();
            let mut last_tx = Instant::now() - Duration::from_secs(10);
            let mut last_primary_ip = String::new();
            let mut rx = [0u8; 256];

            loop {
                // Quiet Wi-Fi Discovery: slow broadcast from 2s -> 8s once OBS is actively connected!
                let tx_interval = if st.obs_audio_active.load(Ordering::Relaxed) {
                    Duration::from_secs(8)
                } else {
                    Duration::from_secs(2)
                };
                if last_tx.elapsed() >= tx_interval {
                    last_tx = Instant::now();
                    let (gp, cp, mp, musp, retp, wp) = {
                        let c = st.config.lock().unwrap();
                        (
                            c.game_port,
                            c.chat_port,
                            c.mic_port,
                            c.music_port,
                            c.return_port,
                            c.web_port,
                        )
                    };
                    let link_str = st.companion.lock().unwrap().detected_link_type.clone();
                    let beacon = encode_discovery_beacon_v2(
                        "sender", &host_c, gp, cp, mp, wp, musp, retp, &link_str,
                    );
                    for addr in &targets {
                        let _ = sock.send_to(&beacon, addr);
                    }
                }

                while let Ok((n, src)) = sock.recv_from(&mut rx) {
                    if let Some(b) = decode_discovery_beacon(&rx[..n]) {
                        if b.role == "obs" {
                            peers.insert(src.ip().to_string(), (b.hostname, Instant::now()));
                            if b.link_type == "wifi" {
                                if !st.obs_peer_is_wifi.swap(true, Ordering::Relaxed) {
                                    st.bump_config_version();
                                }
                            } else if b.link_type == "lan" {
                                if st.obs_peer_is_wifi.swap(false, Ordering::Relaxed) {
                                    st.bump_config_version();
                                }
                            }
                        }
                    }
                }

                peers.retain(|_, (_, ts)| ts.elapsed() < Duration::from_secs(15));
                let list: Vec<DiscoveredPeer> = peers
                    .iter()
                    .map(|(ip, (h, ts))| DiscoveredPeer {
                        hostname: h.clone(),
                        ip: ip.clone(),
                        last_seen_secs: ts.elapsed().as_secs(),
                    })
                    .collect();

                let primary_ip = list.first().map(|p| p.ip.clone()).unwrap_or_default();
                if let Ok(mut comp) = st.companion.lock() {
                    comp.discovered_obs = list;
                }
                if primary_ip != last_primary_ip {
                    last_primary_ip = primary_ip;
                    st.bump_config_version();
                }
            }
        });
    }
}
