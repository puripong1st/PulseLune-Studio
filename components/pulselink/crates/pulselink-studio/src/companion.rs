//! Moonlight / Sunshine Companion Monitor + LAN Auto-Discovery Beacon (UDP 48209).
//! Zero child-process spawns: inspects running executables from in-memory ToolHelp snapshot.

use crate::config::{DiscoveredPeer, SharedState};
use pulselink_proto::{
    bind_discovery_udp_reuse, decode_discovery_beacon, discovery_broadcast_targets,
    encode_discovery_beacon_v2, DEFAULT_DISCOVERY_PORT,
};
use std::collections::HashMap;
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::NetworkManagement::IpHelper::{GetBestInterface, GetIfEntry, MIB_IFROW};

const IF_TYPE_ETHERNET_CSMACD: u32 = 6;
const IF_TYPE_IEEE80211: u32 = 71;
const MAX_DISCOVERED_PEERS: usize = 32;
static DISCOVERY_STOP: AtomicBool = AtomicBool::new(false);

pub fn stop_discovery() {
    DISCOVERY_STOP.store(true, Ordering::Release);
}

/// Pure-Win32 zero-spawn detection of whether the Gaming PC's active interface is wired LAN or Wi-Fi.
pub fn detect_link_type() -> String {
    unsafe {
        // Fallback through common LAN gateways so air-gapped Ethernet setups still detect link type.
        for dest in [0x0808_0808u32, 0x0101_A8C0u32, 0x0100_000Au32] {
            let mut if_idx = 0u32;
            if GetBestInterface(dest, &mut if_idx) == 0 {
                let mut row = MIB_IFROW {
                    dwIndex: if_idx,
                    ..Default::default()
                };
                if GetIfEntry(&mut row) == 0 {
                    return match row.dwType {
                        IF_TYPE_IEEE80211 => "wifi".to_string(),
                        IF_TYPE_ETHERNET_CSMACD => "lan".to_string(),
                        _ => continue,
                    };
                }
            }
        }
    }
    "unknown".to_string()
}

pub fn detect_lan_ip() -> String {
    for probe in ["8.8.8.8:80", "192.168.1.1:80", "10.0.0.1:80"] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
            if sock.connect(probe).is_ok() {
                if let Ok(addr) = sock.local_addr() {
                    if !addr.ip().is_loopback() && !addr.ip().is_unspecified() {
                        return addr.ip().to_string();
                    }
                }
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

    DISCOVERY_STOP.store(false, Ordering::Release);
    // Thread 2: LAN Auto-Discovery UDP Beacon (broadcasts sender + discovers OBS peers)
    {
        let st = state.clone();
        let host_c = hostname;
        let mut lan_ip_c = lan_ip;
        thread::spawn(move || {
            let Some(sock) = bind_discovery_udp_reuse(DEFAULT_DISCOVERY_PORT) else { return };
            let _ = sock.set_broadcast(true);
            let _ = sock.set_read_timeout(Some(Duration::from_millis(800)));
            let mut targets = discovery_broadcast_targets(&lan_ip_c, DEFAULT_DISCOVERY_PORT);
            let mut last_if_refresh = Instant::now();

            let mut peers: HashMap<String, (String, String, Instant)> = HashMap::new();
            let mut last_tx = Instant::now() - Duration::from_secs(10);
            let mut last_peer_ips: Vec<String> = Vec::new();
            let mut rx = [0u8; 256];

            while !DISCOVERY_STOP.load(Ordering::Acquire) {
                // Refresh NIC IP / link type every 30s so Wi-Fi <-> Ethernet switches stay accurate.
                if last_if_refresh.elapsed() >= Duration::from_secs(30) {
                    last_if_refresh = Instant::now();
                    let next_ip = detect_lan_ip();
                    let next_link = detect_link_type();
                    if next_ip != lan_ip_c {
                        lan_ip_c = next_ip.clone();
                        targets = discovery_broadcast_targets(&lan_ip_c, DEFAULT_DISCOVERY_PORT);
                    }
                    if let Ok(mut comp) = st.companion.lock() {
                        if comp.lan_ip != next_ip || comp.detected_link_type != next_link {
                            comp.lan_ip = next_ip;
                            comp.detected_link_type = next_link;
                        }
                    }
                }

                // Quiet Wi-Fi Discovery: slow broadcast from 2s -> 8s once OBS is actively connected!
                let tx_interval = if st.obs_audio_active.load(Ordering::Relaxed) {
                    Duration::from_secs(8)
                } else {
                    Duration::from_secs(2)
                };
                if last_tx.elapsed() >= tx_interval {
                    last_tx = Instant::now();
                    let (gp, cp, mp, musp, retp, wp) = {
                        let c = st.config.lock().unwrap_or_else(|e| e.into_inner());
                        (
                            c.game_port,
                            c.chat_port,
                            c.mic_port,
                            c.music_port,
                            c.return_port,
                            c.web_port,
                        )
                    };
                    let link_str = st
                        .companion
                        .lock()
                        .map(|c| c.detected_link_type.clone())
                        .unwrap_or_else(|_| "unknown".into());
                    let beacon = encode_discovery_beacon_v2(
                        "sender", &host_c, gp, cp, mp, wp, musp, retp, &link_str,
                    );
                    for addr in &targets {
                        let _ = sock.send_to(&beacon, addr);
                    }
                }

                // Cap packets per tick so a LAN UDP flood cannot starve peer pruning/TX.
                for _ in 0..32 {
                    match sock.recv_from(&mut rx) {
                        Ok((n, src)) => {
                            if let Some(b) = decode_discovery_beacon(&rx[..n]) {
                                if b.role == "obs" {
                                    let ip_str = src.ip().to_string();
                                    if peers.contains_key(&ip_str) || peers.len() < MAX_DISCOVERED_PEERS {
                                        peers.insert(ip_str, (b.hostname, b.link_type, Instant::now()));
                                    }
                                }
                            }
                        }
                        Err(_) => break,
                    }
                }

                peers.retain(|_, (_, _, ts)| ts.elapsed() < Duration::from_secs(15));
                let any_wifi = peers.values().any(|(_, lt, _)| lt == "wifi");
                let prev_wifi = st.obs_peer_is_wifi.swap(any_wifi, Ordering::Relaxed);
                let mut sorted_ips: Vec<String> = peers.keys().cloned().collect();
                sorted_ips.sort();

                let list_changed = sorted_ips != last_peer_ips;
                if list_changed || !sorted_ips.is_empty() {
                    let list: Vec<DiscoveredPeer> = sorted_ips
                        .iter()
                        .filter_map(|ip| {
                            let (h, _, ts) = peers.get(ip)?;
                            Some(DiscoveredPeer {
                                hostname: h.clone(),
                                ip: ip.clone(),
                                last_seen_secs: ts.elapsed().as_secs(),
                            })
                        })
                        .collect();
                    if let Ok(mut comp) = st.companion.lock() {
                        comp.discovered_obs = list;
                    }
                } else if !last_peer_ips.is_empty() {
                    if let Ok(mut comp) = st.companion.lock() {
                        comp.discovered_obs.clear();
                    }
                }

                if list_changed || any_wifi != prev_wifi {
                    last_peer_ips = sorted_ips;
                    st.bump_config_version();
                }
            }
        });
    }
}
