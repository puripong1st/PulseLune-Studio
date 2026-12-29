//! Zero-dependency Win32 real-time helpers shared by Gaming PC Sender and OBS Receiver:
//! - `HiResTimer`: `CREATE_WAITABLE_TIMER_HIGH_RESOLUTION` wrapper (avoids 15.6 ms sleep ticks
//!   without setting global `timeBeginPeriod(1)`).
//! - `WlanStreamingGuard`: active-only `wlan_intf_opcode_media_streaming_mode` via `wlanapi.dll`
//!   (stops 50-300 ms background Wi-Fi AP scan spikes; auto-reverts when dropped).
//! - `QosFlowGuard`: non-admin `qwave.dll` DSCP/WMM tagging (`AC_VO` EF for audio, `AC_VI` AF41 for video).
//! - `MmcssGuard`: `avrt.dll` `"Pro Audio"` thread boost.
//! - `set_thread_above_normal`: lightweight `THREAD_PRIORITY_ABOVE_NORMAL` boost.

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkKind {
    Ethernet,
    Wifi,
    Vpn,
    Virtual,
    Loopback,
    #[default]
    Unknown,
}

impl LinkKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Ethernet => "ethernet",
            Self::Wifi => "wifi",
            Self::Vpn => "vpn",
            Self::Virtual => "virtual",
            Self::Loopback => "loopback",
            Self::Unknown => "unknown",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct WifiLinkInfo {
    pub is_wifi: bool,
    pub link_kind: LinkKind,
    pub adapter_name: String,
    pub link_speed_mbps: u32,
    pub signal_pct: u32,
    pub rx_rate_mbps: u32,
    pub tx_rate_mbps: u32,
    pub location_services_denied: bool,
    pub local_if_index: u32,
}

pub fn classify_adapter_kind(dw_type: u32, name: &str) -> LinkKind {
    if dw_type == 24 {
        return LinkKind::Loopback;
    }
    let lower = name.to_ascii_lowercase();
    if ["wireguard", "tailscale", "zerotier", "openvpn", "tap-", "wintun", "vpn", "nordlynx", "proton", "radmin", "hamachi"]
        .iter()
        .any(|k| lower.contains(k))
        || dw_type == 53
        || dw_type == 131
    {
        return LinkKind::Vpn;
    }
    if ["vethernet", "hyper-v", "vmware", "virtualbox", "wsl", "virtual adapter", "loopback"]
        .iter()
        .any(|k| lower.contains(k))
    {
        return LinkKind::Virtual;
    }
    if dw_type == 71 || lower.contains("wi-fi") || lower.contains("wireless") || lower.contains("wlan") {
        return LinkKind::Wifi;
    }
    if dw_type == 6 {
        return LinkKind::Ethernet;
    }
    LinkKind::Unknown
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QosTraffic {
    Voice,
    AudioVideo,
}

#[cfg(windows)]
mod imp {
    use super::*;
    use std::ffi::c_void;
    use std::os::windows::io::AsRawSocket;
    use std::ptr;

    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryA(name: *const u8) -> isize;
        fn GetProcAddress(module: isize, name: *const u8) -> *const c_void;
        fn CreateWaitableTimerExW(
            sec: *const c_void,
            name: *const u16,
            flags: u32,
            access: u32,
        ) -> isize;
        fn SetWaitableTimer(
            timer: isize,
            due_time: *const i64,
            period: i32,
            completion: *const c_void,
            arg: *const c_void,
            resume: i32,
        ) -> i32;
        fn WaitForSingleObject(handle: isize, ms: u32) -> u32;
        fn CloseHandle(handle: isize) -> i32;
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    }

    const CREATE_WAITABLE_TIMER_HIGH_RESOLUTION: u32 = 0x0000_0002;
    const TIMER_ALL_ACCESS: u32 = 0x001F_0003;
    const THREAD_PRIORITY_ABOVE_NORMAL: i32 = 1;

    pub fn set_thread_above_normal() {
        unsafe {
            let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
        }
    }

    pub struct HiResTimer {
        handle: isize,
    }

    unsafe impl Send for HiResTimer {}

    impl Default for HiResTimer {
        fn default() -> Self {
            Self::new()
        }
    }

    impl HiResTimer {
        pub fn new() -> Self {
            let h = unsafe {
                CreateWaitableTimerExW(
                    ptr::null(),
                    ptr::null(),
                    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                    TIMER_ALL_ACCESS,
                )
            };
            Self { handle: h }
        }

        pub fn wait_us(&self, us: u64) {
            if us == 0 {
                return;
            }
            let clamped = us.min(10_000_000);
            if self.handle != 0 {
                let due_100ns = -((clamped as i64).saturating_mul(10));
                let ok = unsafe {
                    SetWaitableTimer(self.handle, &due_100ns, 0, ptr::null(), ptr::null(), 0)
                };
                if ok != 0 {
                    let max_ms = ((clamped / 1000) + 50).min(15_000) as u32;
                    unsafe {
                        WaitForSingleObject(self.handle, max_ms);
                    }
                    return;
                }
            }
            if clamped <= 1000 {
                std::thread::yield_now();
            } else {
                std::thread::sleep(std::time::Duration::from_micros(clamped));
            }
        }

        pub fn wait_until(&self, target: Instant) {
            let now = Instant::now();
            if target <= now {
                return;
            }
            let us = target.duration_since(now).as_micros() as u64;
            self.wait_us(us);
        }
    }

    impl Drop for HiResTimer {
        fn drop(&mut self) {
            if self.handle != 0 {
                unsafe {
                    CloseHandle(self.handle);
                }
            }
        }
    }

    // ---- MMCSS ("Pro Audio") ----
    type AvSetMmFn = unsafe extern "system" fn(*const u16, *mut u32) -> isize;
    type AvRevertMmFn = unsafe extern "system" fn(isize) -> i32;

    pub struct MmcssGuard {
        handle: isize,
        revert: Option<AvRevertMmFn>,
    }

    impl MmcssGuard {
        pub fn enter_pro_audio() -> Self {
            set_thread_above_normal();
            unsafe {
                let m = LoadLibraryA(b"avrt.dll\0".as_ptr());
                if m == 0 {
                    return Self {
                        handle: 0,
                        revert: None,
                    };
                }
                let set_p = GetProcAddress(m, b"AvSetMmThreadCharacteristicsW\0".as_ptr());
                let rev_p = GetProcAddress(m, b"AvRevertMmThreadCharacteristics\0".as_ptr());
                if set_p.is_null() || rev_p.is_null() {
                    return Self {
                        handle: 0,
                        revert: None,
                    };
                }
                let set_fn: AvSetMmFn = std::mem::transmute(set_p);
                let rev_fn: AvRevertMmFn = std::mem::transmute(rev_p);
                // "Pro Audio\0" in UTF-16
                let task: [u16; 10] = [
                    b'P' as u16, b'r' as u16, b'o' as u16, b' ' as u16, b'A' as u16,
                    b'u' as u16, b'd' as u16, b'i' as u16, b'o' as u16, 0,
                ];
                let mut idx: u32 = 0;
                let h = set_fn(task.as_ptr(), &mut idx);
                Self {
                    handle: h,
                    revert: if h != 0 { Some(rev_fn) } else { None },
                }
            }
        }
    }

    impl Drop for MmcssGuard {
        fn drop(&mut self) {
            if self.handle != 0 {
                if let Some(rev) = self.revert {
                    unsafe {
                        rev(self.handle);
                    }
                }
            }
        }
    }

    // ---- WLAN Media Streaming Mode (active-only Wi-Fi anti-scan-spike) ----
    #[repr(C)]
    struct WlanInterfaceInfo {
        interface_guid: [u8; 16],
        description: [u16; 256],
        is_state: u32,
    }

    #[repr(C)]
    struct WlanInterfaceInfoList {
        num_items: u32,
        index: u32,
        items: [WlanInterfaceInfo; 1],
    }

    type WlanOpenHandleFn = unsafe extern "system" fn(u32, *mut c_void, *mut u32, *mut isize) -> u32;
    type WlanCloseHandleFn = unsafe extern "system" fn(isize, *mut c_void) -> u32;
    type WlanEnumInterfacesFn =
        unsafe extern "system" fn(isize, *mut c_void, *mut *mut WlanInterfaceInfoList) -> u32;
    type WlanSetInterfaceFn =
        unsafe extern "system" fn(isize, *const [u8; 16], u32, u32, *const c_void, *mut c_void) -> u32;
    type WlanFreeMemoryFn = unsafe extern "system" fn(*mut c_void);

    // Verified in windows-0.58.0 `NetworkManagement/WiFi`:
    // wlan_intf_opcode_background_scan_enabled = 2, wlan_intf_opcode_media_streaming_mode = 3.
    const WLAN_INTF_OPCODE_BACKGROUND_SCAN_ENABLED: u32 = 2;
    const WLAN_INTF_OPCODE_MEDIA_STREAMING_MODE: u32 = 3;
    const WLAN_INTERFACE_STATE_CONNECTED: u32 = 1;

    /// Holds an open `wlanapi.dll` client handle with `media_streaming_mode = TRUE` and
    /// `background_scan_enabled = FALSE` on connected Wi-Fi adapters. Dropping restores defaults.
    pub struct WlanStreamingGuard {
        handle: isize,
        close: Option<WlanCloseHandleFn>,
        set: Option<WlanSetInterfaceFn>,
        scan_disabled_guids: Vec<[u8; 16]>,
        enabled_count: u32,
    }

    unsafe impl Send for WlanStreamingGuard {}

    impl WlanStreamingGuard {
        pub fn acquire() -> Self {
            unsafe {
                let m = LoadLibraryA(b"wlanapi.dll\0".as_ptr());
                if m == 0 {
                    return Self {
                        handle: 0,
                        close: None,
                        set: None,
                        scan_disabled_guids: Vec::new(),
                        enabled_count: 0,
                    };
                }
                let p_open = GetProcAddress(m, b"WlanOpenHandle\0".as_ptr());
                let p_close = GetProcAddress(m, b"WlanCloseHandle\0".as_ptr());
                let p_enum = GetProcAddress(m, b"WlanEnumInterfaces\0".as_ptr());
                let p_set = GetProcAddress(m, b"WlanSetInterface\0".as_ptr());
                let p_free = GetProcAddress(m, b"WlanFreeMemory\0".as_ptr());
                if p_open.is_null()
                    || p_close.is_null()
                    || p_enum.is_null()
                    || p_set.is_null()
                    || p_free.is_null()
                {
                    return Self {
                        handle: 0,
                        close: None,
                        set: None,
                        scan_disabled_guids: Vec::new(),
                        enabled_count: 0,
                    };
                }
                let open_fn: WlanOpenHandleFn = std::mem::transmute(p_open);
                let close_fn: WlanCloseHandleFn = std::mem::transmute(p_close);
                let enum_fn: WlanEnumInterfacesFn = std::mem::transmute(p_enum);
                let set_fn: WlanSetInterfaceFn = std::mem::transmute(p_set);
                let free_fn: WlanFreeMemoryFn = std::mem::transmute(p_free);

                let mut neg = 0u32;
                let mut h = 0isize;
                if open_fn(2, ptr::null_mut(), &mut neg, &mut h) != 0 || h == 0 {
                    return Self {
                        handle: 0,
                        close: None,
                        set: None,
                        scan_disabled_guids: Vec::new(),
                        enabled_count: 0,
                    };
                }
                let mut list_ptr: *mut WlanInterfaceInfoList = ptr::null_mut();
                let mut enabled = 0u32;
                let mut scan_disabled_guids = Vec::new();
                if enum_fn(h, ptr::null_mut(), &mut list_ptr) == 0 && !list_ptr.is_null() {
                    let count = (*list_ptr).num_items as usize;
                    let first = (*list_ptr).items.as_ptr();
                    let enable: u32 = 1;
                    let disable: u32 = 0;
                    for i in 0..count.min(16) {
                        let info = &*first.add(i);
                        if info.is_state == WLAN_INTERFACE_STATE_CONNECTED {
                            if set_fn(
                                h,
                                &info.interface_guid,
                                WLAN_INTF_OPCODE_MEDIA_STREAMING_MODE,
                                4,
                                (&enable as *const u32).cast(),
                                ptr::null_mut(),
                            ) == 0
                            {
                                enabled += 1;
                            }
                            // Suppress periodic 60-180s OS background AP scans while actively streaming.
                            if set_fn(
                                h,
                                &info.interface_guid,
                                WLAN_INTF_OPCODE_BACKGROUND_SCAN_ENABLED,
                                4,
                                (&disable as *const u32).cast(),
                                ptr::null_mut(),
                            ) == 0
                            {
                                scan_disabled_guids.push(info.interface_guid);
                            }
                        }
                    }
                    free_fn(list_ptr.cast());
                }
                if enabled == 0 && scan_disabled_guids.is_empty() {
                    close_fn(h, ptr::null_mut());
                    return Self {
                        handle: 0,
                        close: None,
                        set: None,
                        scan_disabled_guids: Vec::new(),
                        enabled_count: 0,
                    };
                }
                Self {
                    handle: h,
                    close: Some(close_fn),
                    set: if scan_disabled_guids.is_empty() { None } else { Some(set_fn) },
                    scan_disabled_guids,
                    enabled_count: enabled,
                }
            }
        }

        pub fn enabled_adapters(&self) -> u32 {
            self.enabled_count
        }
    }

    impl Drop for WlanStreamingGuard {
        fn drop(&mut self) {
            if self.handle != 0 {
                if let Some(set) = self.set {
                    let enable: u32 = 1;
                    for guid in &self.scan_disabled_guids {
                        unsafe {
                            let _ = set(
                                self.handle,
                                guid,
                                WLAN_INTF_OPCODE_BACKGROUND_SCAN_ENABLED,
                                4,
                                (&enable as *const u32).cast(),
                                ptr::null_mut(),
                            );
                        }
                    }
                }
                if let Some(close) = self.close {
                    unsafe {
                        close(self.handle, ptr::null_mut());
                    }
                }
            }
        }
    }

    /// Query active link info (`link_kind`, `is_wifi`, `signal_pct`, `link_speed_mbps`, adapter name)
    /// routed toward `peer_ip` when known, using cached `iphlpapi.dll` + `wlanapi.dll` pointers.
    /// Zero admin rights, zero subprocess spawns, never reads SSID/BSSID/profile names.
    pub fn query_link_for_peer(peer_ip: Option<Ipv4Addr>) -> WifiLinkInfo {
        use std::sync::OnceLock;
        type GetBestInterfaceFn = unsafe extern "system" fn(u32, *mut u32) -> u32;
        type GetIfEntryFn = unsafe extern "system" fn(*mut u8) -> u32;
        type WlanQueryInterfaceFn = unsafe extern "system" fn(
            isize,
            *const [u8; 16],
            u32,
            *mut c_void,
            *mut u32,
            *mut *mut c_void,
            *mut u32,
        ) -> u32;
        const WLAN_INTF_OPCODE_CURRENT_CONNECTION: u32 = 7;
        const ERROR_ACCESS_DENIED: u32 = 5;

        struct IpApi {
            best: GetBestInterfaceFn,
            entry: GetIfEntryFn,
        }
        struct WlanApi {
            open: WlanOpenHandleFn,
            close: WlanCloseHandleFn,
            enum_if: WlanEnumInterfacesFn,
            query: WlanQueryInterfaceFn,
            free: WlanFreeMemoryFn,
        }
        static IP_API: OnceLock<Option<IpApi>> = OnceLock::new();
        static WLAN_API: OnceLock<Option<WlanApi>> = OnceLock::new();

        let mut out = WifiLinkInfo::default();
        unsafe {
            // Step 1: resolve actual OS route toward `peer_ip` (never hardcode 1.1.1.1 when peer is known).
            let mut route_is_wifi = false;
            let mut route_found = false;
            if let Some(api) = IP_API.get_or_init(|| {
                let ip = LoadLibraryA(b"iphlpapi.dll\0".as_ptr());
                if ip == 0 {
                    return None;
                }
                let p_best = GetProcAddress(ip, b"GetBestInterface\0".as_ptr());
                let p_ent = GetProcAddress(ip, b"GetIfEntry\0".as_ptr());
                if p_best.is_null() || p_ent.is_null() {
                    return None;
                }
                Some(IpApi {
                    best: std::mem::transmute(p_best),
                    entry: std::mem::transmute(p_ent),
                })
            }) {
                let dest = peer_ip.unwrap_or(Ipv4Addr::new(1, 1, 1, 1));
                let dest_ip = u32::from_ne_bytes(dest.octets());
                let mut idx = 0u32;
                if (api.best)(dest_ip, &mut idx) == 0 && idx > 0 {
                    out.local_if_index = idx;
                    let mut row = [0u8; 1024];
                    row[512..516].copy_from_slice(&idx.to_le_bytes());
                    if (api.entry)(row.as_mut_ptr()) == 0 {
                        route_found = true;
                        let dw_type = u32::from_le_bytes([row[516], row[517], row[518], row[519]]);
                        let dw_speed_bps = u32::from_le_bytes([row[524], row[525], row[526], row[527]]);
                        let desc_len = u32::from_le_bytes([row[604], row[605], row[606], row[607]]) as usize;
                        let desc_end = (608 + desc_len.min(256)).min(row.len());
                        let raw_desc = &row[608..desc_end];
                        let nul = raw_desc.iter().position(|&b| b == 0).unwrap_or(raw_desc.len());
                        let desc = String::from_utf8_lossy(&raw_desc[..nul]).trim().to_string();
                        if !desc.is_empty() {
                            out.adapter_name = desc;
                        }
                        let kind = classify_adapter_kind(dw_type, &out.adapter_name);
                        out.link_kind = kind;
                        out.is_wifi = kind == LinkKind::Wifi;
                        route_is_wifi = out.is_wifi;
                        let mbps = dw_speed_bps / 1_000_000;
                        if mbps > 0 {
                            out.link_speed_mbps = mbps;
                            out.rx_rate_mbps = mbps;
                            out.tx_rate_mbps = mbps;
                        }
                    }
                }
            }

            // Step 2: query WLAN attributes ONLY when routed via Wi-Fi (or no IP route found).
            if route_is_wifi || !route_found {
                if let Some(wapi) = WLAN_API.get_or_init(|| {
                    let m = LoadLibraryA(b"wlanapi.dll\0".as_ptr());
                    if m == 0 {
                        return None;
                    }
                    let p_open = GetProcAddress(m, b"WlanOpenHandle\0".as_ptr());
                    let p_close = GetProcAddress(m, b"WlanCloseHandle\0".as_ptr());
                    let p_enum = GetProcAddress(m, b"WlanEnumInterfaces\0".as_ptr());
                    let p_query = GetProcAddress(m, b"WlanQueryInterface\0".as_ptr());
                    let p_free = GetProcAddress(m, b"WlanFreeMemory\0".as_ptr());
                    if p_open.is_null() || p_close.is_null() || p_enum.is_null() || p_query.is_null() || p_free.is_null() {
                        return None;
                    }
                    Some(WlanApi {
                        open: std::mem::transmute(p_open),
                        close: std::mem::transmute(p_close),
                        enum_if: std::mem::transmute(p_enum),
                        query: std::mem::transmute(p_query),
                        free: std::mem::transmute(p_free),
                    })
                }) {
                    let mut neg = 0u32;
                    let mut h = 0isize;
                    if (wapi.open)(2, ptr::null_mut(), &mut neg, &mut h) == 0 && h != 0 {
                        let mut list_ptr: *mut WlanInterfaceInfoList = ptr::null_mut();
                        if (wapi.enum_if)(h, ptr::null_mut(), &mut list_ptr) == 0 && !list_ptr.is_null() {
                            let count = (*list_ptr).num_items as usize;
                            let first = (*list_ptr).items.as_ptr();
                            for i in 0..count.min(16) {
                                let info = &*first.add(i);
                                if info.is_state == WLAN_INTERFACE_STATE_CONNECTED {
                                    out.is_wifi = true;
                                    out.link_kind = LinkKind::Wifi;
                                    let nul = info.description.iter().position(|&c| c == 0).unwrap_or(info.description.len());
                                    let wlan_desc = String::from_utf16_lossy(&info.description[..nul]);
                                    if out.adapter_name.is_empty() || route_is_wifi {
                                        out.adapter_name = wlan_desc;
                                    }
                                    let mut sz = 0u32;
                                    let mut data: *mut c_void = ptr::null_mut();
                                    let mut opcode_type = 0u32;
                                    let rc = (wapi.query)(
                                        h,
                                        &info.interface_guid,
                                        WLAN_INTF_OPCODE_CURRENT_CONNECTION,
                                        ptr::null_mut(),
                                        &mut sz,
                                        &mut data,
                                        &mut opcode_type,
                                    );
                                    if rc == ERROR_ACCESS_DENIED {
                                        out.location_services_denied = true;
                                    } else if rc == 0 && !data.is_null() && sz as usize >= 588 {
                                        let bytes = std::slice::from_raw_parts(data as *const u8, sz as usize);
                                        let sig = u32::from_le_bytes([bytes[576], bytes[577], bytes[578], bytes[579]]);
                                        let rx_kbps = u32::from_le_bytes([bytes[580], bytes[581], bytes[582], bytes[583]]);
                                        let tx_kbps = u32::from_le_bytes([bytes[584], bytes[585], bytes[586], bytes[587]]);
                                        out.signal_pct = sig.min(100);
                                        out.rx_rate_mbps = rx_kbps / 1000;
                                        out.tx_rate_mbps = tx_kbps / 1000;
                                        out.link_speed_mbps = out.rx_rate_mbps.max(out.tx_rate_mbps);
                                        (wapi.free)(data);
                                    } else if !data.is_null() {
                                        (wapi.free)(data);
                                    }
                                    break;
                                }
                            }
                            (wapi.free)(list_ptr.cast());
                        }
                        (wapi.close)(h, ptr::null_mut());
                    }
                }
            }
        }
        out
    }

    pub fn query_wifi_link_info() -> WifiLinkInfo {
        query_link_for_peer(None)
    }

    // ---- qWave DSCP / WMM QoS (non-admin supported API) ----
    #[repr(C)]
    struct QosVersion {
        major: u16,
        minor: u16,
    }

    #[repr(C)]
    struct SockAddrIn {
        sin_family: u16,
        sin_port: u16,
        sin_addr: [u8; 4],
        sin_zero: [u8; 8],
    }

    type QosCreateHandleFn = unsafe extern "system" fn(*const QosVersion, *mut isize) -> i32;
    type QosCloseHandleFn = unsafe extern "system" fn(isize) -> i32;
    type QosAddSocketToFlowFn =
        unsafe extern "system" fn(isize, usize, *const c_void, u32, u32, *mut u32) -> i32;

    const QOS_NON_ADAPTIVE_FLOW: u32 = 2;
    const QOS_TRAFFIC_TYPE_AUDIO_VIDEO: u32 = 3;
    const QOS_TRAFFIC_TYPE_VOICE: u32 = 4;
    const AF_INET: u16 = 2;

    pub struct QosFlowGuard {
        handle: isize,
        close: Option<QosCloseHandleFn>,
        pub flow_id: u32,
    }

    unsafe impl Send for QosFlowGuard {}

    impl QosFlowGuard {
        pub fn attach_udp(sock: &UdpSocket, dest: Option<SocketAddr>, traffic: QosTraffic) -> Self {
            unsafe {
                let m = LoadLibraryA(b"qwave.dll\0".as_ptr());
                if m == 0 {
                    return Self {
                        handle: 0,
                        close: None,
                        flow_id: 0,
                    };
                }
                let p_create = GetProcAddress(m, b"QOSCreateHandle\0".as_ptr());
                let p_close = GetProcAddress(m, b"QOSCloseHandle\0".as_ptr());
                let p_add = GetProcAddress(m, b"QOSAddSocketToFlow\0".as_ptr());
                if p_create.is_null() || p_close.is_null() || p_add.is_null() {
                    return Self {
                        handle: 0,
                        close: None,
                        flow_id: 0,
                    };
                }
                let create_fn: QosCreateHandleFn = std::mem::transmute(p_create);
                let close_fn: QosCloseHandleFn = std::mem::transmute(p_close);
                let add_fn: QosAddSocketToFlowFn = std::mem::transmute(p_add);

                let ver = QosVersion { major: 1, minor: 0 };
                let mut h = 0isize;
                if create_fn(&ver, &mut h) == 0 || h == 0 {
                    return Self {
                        handle: 0,
                        close: None,
                        flow_id: 0,
                    };
                }
                let tt = match traffic {
                    QosTraffic::Voice => QOS_TRAFFIC_TYPE_VOICE,
                    QosTraffic::AudioVideo => QOS_TRAFFIC_TYPE_AUDIO_VIDEO,
                };
                let sa = dest.and_then(|d| match d {
                    SocketAddr::V4(v4) => Some(SockAddrIn {
                        sin_family: AF_INET,
                        sin_port: v4.port().to_be(),
                        sin_addr: v4.ip().octets(),
                        sin_zero: [0; 8],
                    }),
                    SocketAddr::V6(_) => None,
                });
                let dest_ptr = match sa {
                    Some(ref s) => (s as *const SockAddrIn).cast(),
                    None => ptr::null(),
                };
                let mut flow_id = 0u32;
                let ok = add_fn(
                    h,
                    sock.as_raw_socket() as usize,
                    dest_ptr,
                    tt,
                    QOS_NON_ADAPTIVE_FLOW,
                    &mut flow_id,
                );
                if ok == 0 {
                    close_fn(h);
                    return Self {
                        handle: 0,
                        close: None,
                        flow_id: 0,
                    };
                }
                Self {
                    handle: h,
                    close: Some(close_fn),
                    flow_id,
                }
            }
        }
    }

    impl Drop for QosFlowGuard {
        fn drop(&mut self) {
            if self.handle != 0 {
                if let Some(close) = self.close {
                    unsafe {
                        close(self.handle);
                    }
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn set_thread_above_normal() {}

    #[derive(Default)]
    pub struct HiResTimer;
    impl HiResTimer {
        pub fn new() -> Self {
            Self
        }
        pub fn wait_us(&self, us: u64) {
            if us > 0 {
                std::thread::sleep(std::time::Duration::from_micros(us));
            }
        }
        pub fn wait_until(&self, target: Instant) {
            let now = Instant::now();
            if target > now {
                std::thread::sleep(target.duration_since(now));
            }
        }
    }

    pub struct MmcssGuard;
    impl MmcssGuard {
        pub fn enter_pro_audio() -> Self {
            Self
        }
    }

    pub struct WlanStreamingGuard;
    impl WlanStreamingGuard {
        pub fn acquire() -> Self {
            Self
        }
        pub fn enabled_adapters(&self) -> u32 {
            0
        }
    }

    pub struct QosFlowGuard {
        pub flow_id: u32,
    }
    impl QosFlowGuard {
        pub fn attach_udp(_sock: &UdpSocket, _dest: Option<SocketAddr>, _traffic: QosTraffic) -> Self {
            Self { flow_id: 0 }
        }
    }
    pub fn query_link_for_peer(_peer_ip: Option<Ipv4Addr>) -> WifiLinkInfo {
        WifiLinkInfo::default()
    }
    pub fn query_wifi_link_info() -> WifiLinkInfo {
        WifiLinkInfo::default()
    }
}

pub use imp::{
    query_link_for_peer, query_wifi_link_info, set_thread_above_normal, HiResTimer, MmcssGuard,
    QosFlowGuard, WlanStreamingGuard,
};
