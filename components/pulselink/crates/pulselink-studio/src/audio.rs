//! 3-Bus Per-App WASAPI Engine (Game / Chat / Private) + Pro Mic Engine (PTT/VAD/DSP/Mic Test)
//! + Bidirectional PLKH/PLKP Firewall Punch-Through + Auto-Ducking.

use crate::config::{AppRoute, AudioAppInfo, MicDeviceInfo, SharedState};
use crate::icons::extract_exe_icon_png;
use pulselink_dsp::{
    fader_pct_to_gain, synthesize_cue_48k, AutoDucker, CueKind, MicDspProcessor,
    MicInputMode,
};
use pulselink_proto::{
    decode_hello_with_flags, encode_dtx_keepalive, encode_pcm_packet, encode_pong,
    encode_xor_parity, seq_is_newer, tune_video_udp_socket,
    win_rt::{QosFlowGuard, QosTraffic, WlanStreamingGuard},
    JitterFecReceiver, PacketHeader, BUS_CHAT, BUS_GAME, BUS_MIC, BUS_MUSIC,
    BUS_RETURN, FLAG_DTX_SILENCE, FLAG_PCM, HEADER_SIZE, HELLO_FLAG_WIFI, MAX_FRAME_SAMPLES, SAMPLE_RATE,
};
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::mem::size_of;
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use windows::core::{implement, w, Interface, HSTRING, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eRender, ActivateAudioInterfaceAsync, AudioCategory_Communications,
    AudioClientProperties, AudioSessionStateActive, AudioSessionStateExpired,
    IActivateAudioInterfaceAsyncOperation, IActivateAudioInterfaceCompletionHandler,
    IActivateAudioInterfaceCompletionHandler_Impl, IAudioCaptureClient, IAudioClient,
    IAudioClient2, IAudioClient3, IAudioRenderClient, IAudioSessionControl2,
    IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, AUDCLNT_STREAMOPTIONS_RAW,
    AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0,
    AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS,
    DEVICE_STATE_ACTIVE, PROCESS_LOOPBACK_MODE,
    PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
    WAVEFORMATEX, WAVEFORMATEXTENSIBLE,
};
use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IAgileObject,
    IAgileObject_Impl, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW, CreateEventW,
    CreateWaitableTimerExW, OpenProcess, QueryFullProcessImageNameW, SetEvent, SetWaitableTimer,
    WaitForSingleObject, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, PROCESS_NAME_FORMAT,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;

const WAVE_FORMAT_EXTENSIBLE_TAG: u16 = 0xFFFE;
const TIMER_ALL_ACCESS: u32 = 0x001F_0003;

/// Kernel High-Resolution Waitable Timer (Win10 1803+ / Win11):
/// ~0.5 ms wake precision with 0.00% CPU busy-spinning (replaces spin_loop & timeBeginPeriod!).
struct HiResTimer(Option<HANDLE>);

impl HiResTimer {
    fn new() -> Self {
        let h = unsafe {
            CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            )
            .ok()
        };
        Self(h)
    }

    #[inline]
    fn wait_until(&self, deadline: Instant) {
        let now = Instant::now();
        if deadline <= now {
            return;
        }
        let rem = deadline - now;
        if let Some(h) = self.0 {
            // Negative relative time in 100-ns units
            let due_100ns = -((rem.as_nanos() / 100).max(1) as i64);
            unsafe {
                if SetWaitableTimer(h, &due_100ns, 0, None, None, false).is_ok() {
                    let _ = WaitForSingleObject(h, 50);
                    return;
                }
            }
        }
        thread::sleep(rem);
    }
}

impl Drop for HiResTimer {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            unsafe {
                let _ = CloseHandle(h);
            }
        }
    }
}

fn parse_target_addr(ip: &str, port: u16) -> Option<SocketAddr> {
    let trimmed = ip.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("auto") {
        return None;
    }
    format!("{trimmed}:{port}")
        .to_socket_addrs()
        .ok()
        .and_then(|mut it| it.next())
}

struct ComGuard;
impl ComGuard {
    fn new() -> Self {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        Self
    }
}
impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}

struct ProAudioGuard(Option<HANDLE>);
impl ProAudioGuard {
    fn enter() -> Self {
        unsafe {
            let mut idx = 0u32;
            let h = AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut idx).ok();
            Self(h)
        }
    }
}
impl Drop for ProAudioGuard {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            unsafe {
                let _ = AvRevertMmThreadCharacteristics(h);
            }
        }
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler, IAgileObject)]
struct ActivationHandler {
    event: HANDLE,
}

impl IAgileObject_Impl for ActivationHandler_Impl {}

impl IActivateAudioInterfaceCompletionHandler_Impl for ActivationHandler_Impl {
    fn ActivateCompleted(
        &self,
        _activateoperation: Option<&IActivateAudioInterfaceAsyncOperation>,
    ) -> windows::core::Result<()> {
        unsafe {
            let _ = SetEvent(self.event);
        }
        Ok(())
    }
}

fn build_float_wfex(channels: u16) -> WAVEFORMATEX {
    let bits: u16 = 32;
    let block_align = channels * (bits / 8);
    WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
        nChannels: channels,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * block_align as u32,
        nBlockAlign: block_align,
        wBitsPerSample: bits,
        cbSize: 0,
    }
}

#[inline]
fn is_vk_down(vk: u32) -> bool {
    if vk == 0 {
        return false;
    }
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn process_info_from_pid(pid: u32) -> Option<(String, String)> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            h,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(h);
        if ok.is_err() || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        let name = full.rsplit('\\').next().unwrap_or(&full).to_string();
        if name.is_empty() {
            None
        } else {
            Some((name, full))
        }
    }
}

unsafe fn session_process(info: &IAudioSessionControl2) -> (u32, bool) {
    let mut pid = 0;
    // The high-level binding accepts success statuses including
    // AUDCLNT_S_NO_SINGLE_PROCESS. Never change a shared session as one app.
    let status = (Interface::vtable(info).GetProcessId)(Interface::as_raw(info), &mut pid);
    if status.is_err() { return (0, false); }
    (pid, status.0 == 0)
}

pub fn enumerate_audio_apps(state: &SharedState, seen: &mut HashSet<String>) -> Vec<AudioAppInfo> {
    let _com = ComGuard::new();
    let mut map: HashMap<String, AudioAppInfo> = HashMap::new();
    let self_pid = std::process::id();
    let controls = state.config.lock().unwrap().app_controls.clone();
    let mut live_sessions = HashSet::new();

    unsafe {
        let Ok(enumerator) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return Vec::new();
        };
        let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) else {
            return Vec::new();
        };
        let Ok(mgr) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else {
            return Vec::new();
        };
        let Ok(session_enum) = mgr.GetSessionEnumerator() else {
            return Vec::new();
        };
        let count = session_enum.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(ctrl) = session_enum.GetSession(i) else {
                continue;
            };
            let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let state_enum = ctrl.GetState().unwrap_or(AudioSessionStateExpired);
            if state_enum == AudioSessionStateExpired {
                continue;
            }
            let (pid, single_process) = session_process(&ctrl2);
            if pid == 0 || pid == self_pid {
                continue;
            }
            let Some((exe_name, exe_path)) = process_info_from_pid(pid) else {
                continue;
            };
            let key = exe_name.to_lowercase();
            let volume = if single_process { ctrl.cast::<ISimpleAudioVolume>().ok() } else { None };
            if let Ok(id) = ctrl2.GetSessionInstanceIdentifier() {
                let id_text = id.to_string().unwrap_or_default();
                CoTaskMemFree(Some(id.0 as *const _));
                if !id_text.is_empty() && live_sessions.len() < 512 {
                    if !seen.contains(&id_text) {
                        if let (Some(control), Some(volume)) = (controls.get(&key).filter(|c| c.headphone_level_managed || c.headphone_mute_managed), volume.as_ref()) {
                            let level = control.headphone_pct / 100.0;
                            let level_result = if !control.headphone_level_managed || volume.GetMasterVolume().is_ok_and(|v| (v - level).abs() < 0.0001) { Ok(()) } else { volume.SetMasterVolume(level, std::ptr::null()) };
                            let mute_result = if !control.headphone_mute_managed || volume.GetMute().is_ok_and(|v| v.as_bool() == control.headphone_muted) { Ok(()) } else { volume.SetMute(control.headphone_muted, std::ptr::null()) };
                            if level_result.is_err() || mute_result.is_err() {
                                *state.last_error.lock().unwrap() = "Could not restore remembered Windows app volume".into();
                            }
                        }
                    }
                    live_sessions.insert(id_text);
                }
            }
            let headphone_pct = volume.as_ref().and_then(|v| v.GetMasterVolume().ok()).map(|v| v * 100.0);
            let headphone_muted = volume.as_ref().and_then(|v| v.GetMute().ok()).map(|v| v.as_bool());

            // Cache real .exe icon PNG once per executable WITHOUT holding lock across GDI/disk read!
            let has_icon = {
                let (cached, under_cap) = {
                    let cache = state.icon_cache.lock().unwrap();
                    (cache.contains_key(&key), cache.len() < 64)
                };
                if cached {
                    true
                } else if under_cap {
                    if let Some(png) = extract_exe_icon_png(&exe_path) {
                        let mut cache = state.icon_cache.lock().unwrap();
                        if cache.len() < 64 {
                            cache.insert(key.clone(), png);
                        }
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            };

            let playing = state_enum == AudioSessionStateActive;
            let entry = map.entry(key).or_insert_with(|| AudioAppInfo {
                exe_name: exe_name.clone(),
                exe_path: exe_path.clone(),
                pids: Vec::new(),
                is_playing: false,
                has_icon,
                headphone_pct,
                headphone_muted,
            });
            if entry.headphone_pct != headphone_pct { entry.headphone_pct = None; }
            if entry.headphone_muted != headphone_muted { entry.headphone_muted = None; }
            if !entry.pids.contains(&pid) {
                entry.pids.push(pid);
            }
            if playing {
                entry.is_playing = true;
            }
        }
    }

    let mut list: Vec<AudioAppInfo> = map.into_values().collect();
    *seen = live_sessions;
    list.sort_by(|a, b| {
        b.is_playing
            .cmp(&a.is_playing)
            .then_with(|| a.exe_name.to_lowercase().cmp(&b.exe_name.to_lowercase()))
    });
    list
}

/// Apply only an explicitly requested per-app Windows volume change. Keep COM
/// interfaces on this request thread, and restore native state if persistence fails.
impl crate::mixer::VolumeSession for ISimpleAudioVolume {
    fn level(&self) -> Result<f32, String> { unsafe { self.GetMasterVolume().map_err(|e| e.to_string()) } }
    fn muted(&self) -> Result<bool, String> { unsafe { self.GetMute().map(|v| v.as_bool()).map_err(|e| e.to_string()) } }
    fn set_level(&self, value: f32) -> Result<(), String> { unsafe { self.SetMasterVolume(value, std::ptr::null()).map_err(|e| e.to_string()) } }
    fn set_muted(&self, value: bool) -> Result<(), String> { unsafe { self.SetMute(value, std::ptr::null()).map_err(|e| e.to_string()) } }
}

pub fn with_headphone_change(control: &crate::mixer::AppControls, key: &str, change: &crate::mixer::MixChange, commit: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    let _com = ComGuard::new();
    let mut targets: Vec<ISimpleAudioVolume> = Vec::new();
    unsafe {
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
            .map_err(|e| format!("Enumerate playback endpoints: {e}"))?;
        let devices = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE).map_err(|e| e.to_string())?;
        for i in 0..devices.GetCount().map_err(|e| e.to_string())? {
            let device = devices.Item(i).map_err(|e| e.to_string())?;
            let manager = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None).map_err(|e| e.to_string())?;
            let sessions = manager.GetSessionEnumerator().map_err(|e| e.to_string())?;
            for j in 0..sessions.GetCount().map_err(|e| e.to_string())? {
                let session = sessions.GetSession(j).map_err(|e| e.to_string())?;
                let info = session.cast::<IAudioSessionControl2>().map_err(|e| e.to_string())?;
                let (pid, single_process) = session_process(&info);
                if pid == 0 || pid == std::process::id() || session.GetState().ok() == Some(AudioSessionStateExpired) { continue; }
                if !process_info_from_pid(pid).is_some_and(|(name, _)| name.eq_ignore_ascii_case(key)) { continue; }
                if !single_process { return Err("This Windows audio session is shared across processes; individual headphone control is unavailable".into()); }
                targets.push(session.cast::<ISimpleAudioVolume>().map_err(|e| e.to_string())?);
            }
        }
    }
    let mute_only = matches!(change, crate::mixer::MixChange::HeadphoneMuted(_));
    crate::mixer::transact_volume(&targets, (!mute_only).then_some(control.headphone_pct / 100.0), mute_only.then_some(control.headphone_muted), commit)
}

pub fn enumerate_microphones() -> Vec<MicDeviceInfo> {
    let _com = ComGuard::new();
    let mut out = Vec::new();
    unsafe {
        let Ok(enumerator) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        else {
            return out;
        };
        let Ok(collection) = enumerator.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE) else {
            return out;
        };
        let count = collection.GetCount().unwrap_or(0);
        for i in 0..count {
            let Ok(dev) = collection.Item(i) else {
                continue;
            };
            let id_str = match dev.GetId() {
                Ok(pwstr) => {
                    let s = pwstr.to_string().unwrap_or_default();
                    CoTaskMemFree(Some(pwstr.0 as *const _));
                    s
                }
                Err(_) => continue,
            };
            let name = match dev.OpenPropertyStore(STGM_READ) {
                Ok(store) => match store.GetValue(&PKEY_Device_FriendlyName) {
                    Ok(pv) => pv.to_string(),
                    Err(_) => id_str.clone(),
                },
                Err(_) => id_str.clone(),
            };
            out.push(MicDeviceInfo { id: id_str, name });
        }
    }
    out
}

fn activate_process_loopback(
    pid: u32,
    mode: PROCESS_LOOPBACK_MODE,
) -> Result<IAudioClient, String> {
    unsafe {
        let event =
            CreateEventW(None, false, false, None).map_err(|e| format!("CreateEvent: {e}"))?;
        let handler: IActivateAudioInterfaceCompletionHandler = ActivationHandler { event }.into();

        let mut params = AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                    TargetProcessId: pid,
                    ProcessLoopbackMode: mode,
                },
            },
        };

        #[repr(C)]
        struct RawBlobPropVariant {
            vt: u16,
            r1: u16,
            r2: u16,
            r3: u16,
            cb_size: u32,
            _pad: u32,
            p_blob_data: *mut u8,
        }

        let raw_pv = RawBlobPropVariant {
            vt: 65,
            r1: 0,
            r2: 0,
            r3: 0,
            cb_size: size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>() as u32,
            _pad: 0,
            p_blob_data: &mut params as *mut _ as *mut u8,
        };

        let op_res = ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&raw_pv as *const RawBlobPropVariant as *const windows_core::PROPVARIANT),
            &handler,
        );

        let op = match op_res {
            Ok(op) => op,
            Err(e) => {
                let _ = CloseHandle(event);
                return Err(format!("ActivateAudioInterfaceAsync: {e}"));
            }
        };

        let wait = WaitForSingleObject(event, 3000);
        if wait != WAIT_OBJECT_0 {
            // Do NOT close `event` while Windows' async activation handler may still call SetEvent.
            return Err("ActivateAudioInterfaceAsync timeout".to_string());
        }
        let _ = CloseHandle(event);

        let mut hr = windows::core::HRESULT(0);
        let mut unk = None;
        op.GetActivateResult(&mut hr, &mut unk)
            .map_err(|e| format!("GetActivateResult: {e}"))?;
        hr.ok().map_err(|e| format!("ProcessLoopback HR: {e}"))?;
        let unk = unk.ok_or_else(|| "Activated interface is null".to_string())?;
        unk.cast::<IAudioClient>()
            .map_err(|e| format!("Cast IAudioClient: {e}"))
    }
}

fn activate_default_render() -> Result<IAudioClient, String> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("MMDeviceEnumerator: {e}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|e| format!("DefaultRender: {e}"))?;
        device
            .Activate::<IAudioClient>(CLSCTX_ALL, None)
            .map_err(|e| format!("Activate Render IAudioClient: {e}"))
    }
}

fn activate_mic_device(device_id: &str) -> Result<IAudioClient, String> {
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .map_err(|e| format!("MMDeviceEnumerator: {e}"))?;
        if device_id.is_empty() { return Err("Select an allowed microphone first".into()); }
        let device = {
            let hstr = HSTRING::from(device_id);
            enumerator
                .GetDevice(&hstr)
                .map_err(|e| format!("GetMicDevice: {e}"))?
        };
        device
            .Activate::<IAudioClient>(CLSCTX_ALL, None)
            .map_err(|e| format!("Activate Mic IAudioClient: {e}"))
    }
}

struct CapturedFormat {
    channels: usize,
    sample_rate: u32,
    is_float: bool,
    bits_per_sample: u16,
}

fn inspect_wfex(ptr: *const WAVEFORMATEX) -> CapturedFormat {
    unsafe {
        let w = &*ptr;
        let is_float = if w.wFormatTag == WAVE_FORMAT_IEEE_FLOAT as u16 {
            true
        } else if w.wFormatTag == WAVE_FORMAT_EXTENSIBLE_TAG && w.cbSize >= 22 {
            let ext = &*(ptr as *const WAVEFORMATEXTENSIBLE);
            ext.SubFormat.data1 == 3
        } else {
            false
        };
        CapturedFormat {
            channels: w.nChannels as usize,
            sample_rate: w.nSamplesPerSec,
            is_float,
            bits_per_sample: w.wBitsPerSample,
        }
    }
}

fn convert_to_48k_stereo_stateful(
    raw: *const u8,
    num_frames: usize,
    fmt: &CapturedFormat,
    scratch: &mut Vec<f32>,
    out: &mut Vec<f32>,
    phase: &mut f64,
    prev_lr: &mut [f32; 2],
) {
    out.clear();
    if raw.is_null() || num_frames == 0 {
        return;
    }
    let ch = fmt.channels.max(1);
    let need_resample = fmt.sample_rate != SAMPLE_RATE && fmt.sample_rate != 0;
    {
        let dst: &mut Vec<f32> = if need_resample {
            scratch.clear();
            scratch.reserve(num_frames * 2);
            scratch
        } else {
            out.reserve(num_frames * 2);
            out
        };

        unsafe {
            if fmt.is_float && fmt.bits_per_sample == 32 {
                let slice = std::slice::from_raw_parts(raw as *const f32, num_frames * ch);
                for f in 0..num_frames {
                    let l = slice[f * ch];
                    let r = if ch >= 2 { slice[f * ch + 1] } else { l };
                    dst.push(l);
                    dst.push(r);
                }
            } else if !fmt.is_float && fmt.bits_per_sample == 16 {
                let slice = std::slice::from_raw_parts(raw as *const i16, num_frames * ch);
                for f in 0..num_frames {
                    let l = slice[f * ch] as f32 / 32768.0;
                    let r = if ch >= 2 {
                        slice[f * ch + 1] as f32 / 32768.0
                    } else {
                        l
                    };
                    dst.push(l);
                    dst.push(r);
                }
            } else if !fmt.is_float && fmt.bits_per_sample == 24 {
                let bytes = std::slice::from_raw_parts(raw, num_frames * ch * 3);
                let rd24 = |off: usize| -> f32 {
                    let v = ((bytes[off] as i32)
                        | ((bytes[off + 1] as i32) << 8)
                        | ((bytes[off + 2] as i8 as i32) << 16)) as f32;
                    v / 8_388_608.0
                };
                for f in 0..num_frames {
                    let l = rd24(f * ch * 3);
                    let r = if ch >= 2 { rd24((f * ch + 1) * 3) } else { l };
                    dst.push(l);
                    dst.push(r);
                }
            } else if !fmt.is_float && fmt.bits_per_sample == 32 {
                let slice = std::slice::from_raw_parts(raw as *const i32, num_frames * ch);
                for f in 0..num_frames {
                    let l = slice[f * ch] as f32 / 2_147_483_648.0;
                    let r = if ch >= 2 { slice[f * ch + 1] as f32 / 2_147_483_648.0 } else { l };
                    dst.push(l);
                    dst.push(r);
                }
            } else {
                let out_n = if need_resample {
                    ((num_frames as f64) * (SAMPLE_RATE as f64) / (fmt.sample_rate as f64)).round().max(1.0) as usize
                } else {
                    num_frames
                };
                dst.resize(num_frames * 2, 0.0);
                if need_resample {
                    out.resize(out_n * 2, 0.0);
                }
                return;
            }
        }
    }

    if !need_resample {
        return;
    }
    // Stateful fractional-phase resampler (zero -1875 ppm drift & zero chunk-boundary clicks at 44.1 kHz!)
    let step = fmt.sample_rate as f64 / SAMPLE_RATE as f64;
    let est = ((num_frames as f64) / step).ceil() as usize + 2;
    out.reserve(est * 2);
    let max_pos = num_frames as f64;
    while *phase < max_pos {
        let p = *phase;
        let (l0, r0, l1, r1, frac) = if p < 0.0 {
            (prev_lr[0], prev_lr[1], scratch[0], scratch[1], (p + 1.0) as f32)
        } else {
            let i0 = (p.floor() as usize).min(num_frames - 1);
            let i1 = (i0 + 1).min(num_frames - 1);
            (scratch[i0 * 2], scratch[i0 * 2 + 1], scratch[i1 * 2], scratch[i1 * 2 + 1], (p - i0 as f64) as f32)
        };
        out.push(l0 + (l1 - l0) * frac);
        out.push(r0 + (r1 - r0) * frac);
        *phase += step;
    }
    *phase -= max_pos;
    prev_lr[0] = scratch[(num_frames - 1) * 2];
    prev_lr[1] = scratch[(num_frames - 1) * 2 + 1];
}

struct CaptureRing {
    samples: VecDeque<f32>,
    gain: f32,
}

impl CaptureRing {
    fn new(gain: f32) -> Self {
        Self {
            samples: VecDeque::with_capacity(MAX_FRAME_SAMPLES * 2 * 3),
            gain,
        }
    }

    fn push_stereo(&mut self, data: &[f32]) {
        // Keep complete stereo frames, including when a delayed capture wake delivers a large batch.
        let data = &data[..data.len() & !1];
        let max_len = (SAMPLE_RATE as usize * 30 / 1000) * 2;
        let trim_to = (SAMPLE_RATE as usize * 10 / 1000) * 2;
        if self.samples.len() + data.len() > max_len {
            let drop_count = (self.samples.len() + data.len()).saturating_sub(trim_to);
            let actual = drop_count.min(self.samples.len());
            self.samples.drain(..actual);
            // The newest batch can exceed the entire cap; discard its stale prefix too.
            self.samples.extend(data[drop_count - actual..].iter().copied());
        } else {
            self.samples.extend(data.iter().copied());
        }
    }
}

struct CaptureWorker {
    stop: Arc<AtomicBool>,
    ring: Arc<Mutex<CaptureRing>>,
    pid: u32,
    is_exclude: bool,
    exe_key: String,
    bus: u8, // BUS_GAME, BUS_CHAT, or BUS_MUSIC
    _handle: Option<thread::JoinHandle<()>>,
}

impl CaptureWorker {
    /// Non-blocking stop: signals worker and detaches join onto a short-lived reaper thread
    /// so tearing down one app never stalls live Game/Chat/Music buses for 15-3000 ms!
    fn stop_now(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self._handle.take() {
            let _ = thread::Builder::new()
                .name("pl-cap-reap".into())
                .spawn(move || {
                    let _ = h.join();
                });
        }
    }
}

impl Drop for CaptureWorker {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self._handle.take() {
            let _ = h.join();
        }
    }
}

#[derive(Clone, Copy)]
enum LoopbackKind {
    ExcludePid(u32),
    IncludePid(u32),
}

fn spawn_loopback_worker(
    kind: LoopbackKind,
    exe_key: String,
    bus: u8,
    gain: f32,
    state: Arc<SharedState>,
    wake: Arc<(Mutex<u64>, Condvar)>,
) -> CaptureWorker {
    let stop = Arc::new(AtomicBool::new(false));
    let ring = Arc::new(Mutex::new(CaptureRing::new(gain)));
    let stop_c = stop.clone();
    let ring_c = ring.clone();
    let exe_label = exe_key.clone();

    let handle = thread::spawn(move || {
        let _com = ComGuard::new();
        let _mm = ProAudioGuard::enter();

        let (client, is_process_loopback) = match kind {
            LoopbackKind::ExcludePid(pid) => {
                match activate_process_loopback(
                    pid,
                    PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
                ) {
                    Ok(c) => (c, true),
                    Err(e) => {
                        // Fail closed instead of falling back to full default render loopback,
                        // which would leak PulseLune cues, Audio Return, and Mic Test to OBS.
                        if let Ok(mut err) = state.last_error.lock() {
                            *err = format!("Process-exclusion loopback unavailable (capture held to prevent audio leak): {e}");
                        }
                        return;
                    }
                }
            }
            LoopbackKind::IncludePid(pid) => {
                match activate_process_loopback(
                    pid,
                    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
                ) {
                    Ok(c) => (c, true),
                    Err(e) => {
                        if let Ok(mut err) = state.last_error.lock() {
                            if err.is_empty() {
                                *err = format!("Per-app audio loopback unavailable for '{exe_label}' (PID {pid}): {e}");
                            }
                        }
                        return;
                    }
                }
            }
        };

        let wfex_48k = build_float_wfex(2);

        unsafe {
            let mut use_event = false;
            let mut cap_fmt = CapturedFormat {
                channels: 2,
                sample_rate: SAMPLE_RATE,
                is_float: true,
                bits_per_sample: 32,
            };

            let init_ok = if is_process_loopback {
                let f1 = AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK;
                // Prefer 10 ms buffer to keep audio tightly synced with low-latency NVENC video;
                // fall back to 20 ms / polling if the driver rejects it.
                if client
                    .Initialize(AUDCLNT_SHAREMODE_SHARED, f1, 100_000, 0, &wfex_48k, None)
                    .is_ok()
                {
                    use_event = true;
                    true
                } else if client
                    .Initialize(AUDCLNT_SHAREMODE_SHARED, f1, 200_000, 0, &wfex_48k, None)
                    .is_ok()
                {
                    use_event = true;
                    true
                } else {
                    client
                        .Initialize(
                            AUDCLNT_SHAREMODE_SHARED,
                            AUDCLNT_STREAMFLAGS_LOOPBACK,
                            100_000,
                            0,
                            &wfex_48k,
                            None,
                        )
                        .is_ok()
                        || client
                            .Initialize(
                                AUDCLNT_SHAREMODE_SHARED,
                                AUDCLNT_STREAMFLAGS_LOOPBACK,
                                200_000,
                                0,
                                &wfex_48k,
                                None,
                            )
                            .is_ok()
                }
            } else {
                // Standard Render Loopback: ALWAYS polling mode (works on 100% of Windows drivers!)
                let f_auto = AUDCLNT_STREAMFLAGS_LOOPBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
                if client
                    .Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        f_auto,
                        200_000,
                        0,
                        &wfex_48k,
                        None,
                    )
                    .is_ok()
                {
                    true
                } else if let Ok(mix_ptr) = client.GetMixFormat() {
                    cap_fmt = inspect_wfex(mix_ptr);
                    let ok = client
                        .Initialize(
                            AUDCLNT_SHAREMODE_SHARED,
                            AUDCLNT_STREAMFLAGS_LOOPBACK,
                            200_000,
                            0,
                            mix_ptr,
                            None,
                        )
                        .is_ok();
                    CoTaskMemFree(Some(mix_ptr as *const _));
                    ok
                } else {
                    false
                }
            };

            if !init_ok {
                if let Ok(mut err) = state.last_error.lock() {
                    *err =
                        "WASAPI Loopback Initialize failed on active playback device".to_string();
                }
                return;
            }

            let event = if use_event {
                match CreateEventW(None, false, false, None) {
                    Ok(ev) => {
                        if client.SetEventHandle(ev).is_err() {
                            let _ = CloseHandle(ev);
                            use_event = false;
                            HANDLE(std::ptr::null_mut())
                        } else {
                            ev
                        }
                    }
                    Err(_) => {
                        use_event = false;
                        HANDLE(std::ptr::null_mut())
                    }
                }
            } else {
                HANDLE(std::ptr::null_mut())
            };

            let Ok(cap) = client.GetService::<IAudioCaptureClient>() else {
                if use_event {
                    let _ = CloseHandle(event);
                }
                return;
            };
            if client.Start().is_err() {
                if use_event {
                    let _ = CloseHandle(event);
                }
                return;
            }
            if let Ok(mut err) = state.last_error.lock() {
                err.clear();
            }

            let mut temp = Vec::<f32>::with_capacity(2048);
            let mut conv_scratch = Vec::<f32>::with_capacity(2048);
            let mut rs_phase = 0.0f64;
            let mut rs_prev = [0.0f32; 2];
            let poll_timer = HiResTimer::new();

            while !stop_c.load(Ordering::Relaxed) {
                if use_event {
                    let _ = WaitForSingleObject(event, 15);
                } else {
                    // High-res 4 ms poll (avoids 15.6 ms default Windows sleep tick!).
                    poll_timer.wait_until(Instant::now() + Duration::from_millis(4));
                }
                if stop_c.load(Ordering::Relaxed) {
                    break;
                }
                let mut dev_lost = false;
                let mut pushed_any = false;
                loop {
                    match cap.GetNextPacketSize() {
                        Ok(n) if n > 0 => {}
                        Ok(_) => break,
                        Err(_) => {
                            dev_lost = true;
                            break;
                        }
                    }
                    let mut ptr: *mut u8 = std::ptr::null_mut();
                    let mut num_frames = 0u32;
                    let mut buf_flags = 0u32;
                    if cap
                        .GetBuffer(&mut ptr, &mut num_frames, &mut buf_flags, None, None)
                        .is_err()
                    {
                        break;
                    }
                    if (buf_flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || ptr.is_null() {
                        let out_frames =
                            if cap_fmt.sample_rate == SAMPLE_RATE || cap_fmt.sample_rate == 0 {
                                num_frames as usize
                            } else {
                                // Advance fractional phase cleanly on silent packets to avoid drift/clicks on resume.
                                let step = (cap_fmt.sample_rate as f64) / (SAMPLE_RATE as f64);
                                let avail = num_frames as f64;
                                let mut produced = 0usize;
                                while rs_phase < avail {
                                    rs_phase += step;
                                    produced += 1;
                                }
                                rs_phase = (rs_phase - avail).max(0.0);
                                rs_prev = [0.0, 0.0];
                                produced
                            };
                        temp.clear();
                        temp.resize(out_frames * 2, 0.0);
                    } else {
                        convert_to_48k_stereo_stateful(
                            ptr,
                            num_frames as usize,
                            &cap_fmt,
                            &mut conv_scratch,
                            &mut temp,
                            &mut rs_phase,
                            &mut rs_prev,
                        );
                    }
                    let _ = cap.ReleaseBuffer(num_frames);

                    if !temp.is_empty() {
                        if let Ok(mut r) = ring_c.lock() {
                            r.push_stereo(&temp);
                            pushed_any = true;
                        }
                    }
                }
                if pushed_any {
                    if let Ok(mut seq) = wake.0.lock() {
                        *seq = seq.wrapping_add(1);
                        wake.1.notify_all();
                    }
                }
                if dev_lost {
                    if let Ok(mut err) = state.last_error.lock() {
                        *err = "Audio loopback device disconnected".to_string();
                    }
                    break;
                }
            }

            let _ = client.Stop();
            if use_event {
                let _ = CloseHandle(event);
            }
        }
    });

    let (pid_tag, is_exclude) = match kind {
        LoopbackKind::ExcludePid(p) => (p, true),
        LoopbackKind::IncludePid(p) => (p, false),
    };
    CaptureWorker {
        stop,
        ring,
        pid: pid_tag,
        is_exclude,
        exe_key,
        bus,
        _handle: Some(handle),
    }
}

#[derive(PartialEq, Eq, Clone)]
enum BusTopology {
    Idle,
    ExcludeSingleGame(u32),
    PerAppRouted(Vec<(u32, String, u8)>),
}

fn compute_bus_topology(state: &SharedState) -> (BusTopology, String) {
    let cfg = state.config.lock().unwrap().clone();
    // Process-tree capture cannot enforce per-executable privacy on audio
    // already mixed with future children. Scanning is not an isolation boundary.
    if cfg.requires_isolated_app_capture() {
        return (BusTopology::Idle, "App audio held: strict privacy needs isolated app inputs; native Windows source includes child processes".into());
    }
    let apps = state.apps.lock().unwrap().clone();

    let mut has_split_bus = false;
    let mut blocked_pids: Vec<u32> = Vec::new();
    let mut blocked_names: Vec<String> = Vec::new();
    let mut routed: Vec<(u32, String, u8)> = Vec::new();

    for app in &apps {
        let key = app.exe_name.to_lowercase();
        let route = cfg.route_for(&key);
        match route {
            AppRoute::Private => {
                blocked_names.push(app.exe_name.clone());
                blocked_pids.extend(app.pids.iter().copied());
            }
            AppRoute::Chat => {
                has_split_bus = true;
                for &pid in &app.pids {
                    routed.push((pid, key.clone(), BUS_CHAT));
                }
            }
            AppRoute::Music => {
                has_split_bus = true;
                for &pid in &app.pids {
                    routed.push((pid, key.clone(), BUS_MUSIC));
                }
            }
            AppRoute::Game => {
                for &pid in &app.pids {
                    routed.push((pid, key.clone(), BUS_GAME));
                }
            }
        }
    }

    // Also check if any app has a non-100% custom volume or muted control so per-app routing works accurately
    let any_custom_vol = cfg.has_custom_obs_mix(&apps);

    // Never capture the whole desktop while a private app might start between scans.
    if !cfg.private_new_apps && cfg.private_audio_apps.is_empty()
        && !cfg.app_routes.values().any(|r| *r == AppRoute::Private)
        && !has_split_bus && !any_custom_vol && blocked_pids.is_empty() {
        // Always exclude PulseLinkStudio.exe's own PID so local headphone cues, Audio Return & Mic Test NEVER leak to OBS!
        return (
            BusTopology::ExcludeSingleGame(std::process::id()),
            "All Desktop -> Game Bus (Self-Excluded Loopback)".to_string(),
        );
    }

    routed.sort_by_key(|x| x.0);
    let desc = format!(
        "4-Bus Per-App Router ({} active streams, {} private)",
        routed.len(),
        blocked_names.len()
    );
    (BusTopology::PerAppRouted(routed), desc)
}

#[cfg(test)]
mod privacy_gate_tests {
    use super::*;

    #[test]
    fn native_tree_capture_is_held_before_any_app_pcm_can_leave() {
        let mut cfg = crate::config::StudioConfig::default();
        // Default now allows immediate self-excluded game/desktop audio.
        assert!(!cfg.requires_isolated_app_capture());
        let def_state = SharedState::new(cfg.clone());
        assert!(matches!(compute_bus_topology(&def_state).0, BusTopology::ExcludeSingleGame(_)));
        // Opt-in Strict Privacy holds all app audio until isolated inputs exist.
        cfg.private_new_apps = true;
        cfg.app_routes.insert("allowed-parent.exe".into(), AppRoute::Game);
        let state = SharedState::new(cfg.clone());
        let (topology, _) = compute_bus_topology(&state);
        assert!(matches!(topology, BusTopology::Idle));
        state.set_audio_streaming(true).unwrap();
        let receiver = UdpSocket::bind("127.0.0.1:0").unwrap();
        receiver.set_nonblocking(true).unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut packet = Vec::new();
        encode_pcm_packet(BUS_GAME, 2, 0, &[0.2; 960], &mut packet);
        assert!(!send_bus_packet_cached(&state, &sender, &packet, Some(receiver.local_addr().unwrap()), None));
        assert_eq!(receiver.recv(&mut [0u8; 4096]).unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        // Privacy hold is specific to app capture; the approved mic is separate.
        encode_pcm_packet(BUS_MIC, 1, 0, &[0.1; 480], &mut packet);
        assert!(send_bus_packet_cached(&state, &sender, &packet, Some(receiver.local_addr().unwrap()), None));
        assert!(receiver.recv(&mut [0u8; 4096]).unwrap() > HEADER_SIZE);
        cfg.private_new_apps = false;
        cfg.private_audio_apps.insert("private-child.exe".into());
        assert!(cfg.requires_isolated_app_capture());
        state.sync_hot_atomics_from_cfg(&cfg);
        assert!(!state.app_audio_allowed.load(Ordering::Acquire));
    }

    #[test]
    fn mic_muted_atomic_blocks_pcm_packets_even_with_stale_cache() {
        let mut cfg = crate::config::StudioConfig::default();
        cfg.mic_muted = true;
        let state = SharedState::new(cfg);
        state.set_audio_streaming(true).unwrap();
        let receiver = UdpSocket::bind("127.0.0.1:0").unwrap();
        receiver.set_nonblocking(true).unwrap();
        let sender = UdpSocket::bind("127.0.0.1:0").unwrap();
        let mut packet = Vec::new();
        encode_pcm_packet(BUS_MIC, 1, 0, &[0.2; 480], &mut packet);
        assert!(!send_bus_packet_cached(&state, &sender, &packet, Some(receiver.local_addr().unwrap()), None));
        assert_eq!(receiver.recv(&mut [0u8; 4096]).unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
        // DTX silence keepalive is still permitted so receiver jitter state stays clean.
        let dtx = encode_dtx_keepalive(BUS_MIC, 1, 1);
        assert!(send_bus_packet_cached(&state, &sender, &dtx, Some(receiver.local_addr().unwrap()), None));
        assert_eq!(receiver.recv(&mut [0u8; 4096]).unwrap(), HEADER_SIZE);
    }

    #[test]
    fn default_app_controls_do_not_force_per_app_workers() {
        let mut cfg = crate::config::StudioConfig::default();
        cfg.private_new_apps = false;
        cfg.app_controls.insert("game.exe".into(), crate::mixer::AppControls::default());
        let state = SharedState::new(cfg);
        let (topo, _) = compute_bus_topology(&state);
        assert!(matches!(topo, BusTopology::ExcludeSingleGame(_)));
    }
}

#[cfg(test)]
mod audio_queue_tests {
    use super::*;

    #[test]
    fn capture_ring_oversized_batch_retains_only_newest_ten_ms() {
        let mut ring = CaptureRing::new(1.0);
        let old: Vec<f32> = (0..480).map(|i| i as f32).collect();
        let batch: Vec<f32> = (480..4320).map(|i| i as f32).collect();
        ring.push_stereo(&old);
        ring.push_stereo(&batch);
        let trim_to = (SAMPLE_RATE as usize * 10 / 1000) * 2;
        assert_eq!(ring.samples.len(), trim_to);
        assert_eq!(ring.samples.iter().copied().collect::<Vec<_>>(), batch[batch.len() - trim_to..]);
    }

    #[test]
    fn capture_ring_preserves_stereo_at_cap_and_trims_oldest_on_overflow() {
        let mut ring = CaptureRing::new(1.0);
        let max_len = (SAMPLE_RATE as usize * 30 / 1000) * 2;
        let trim_to = (SAMPLE_RATE as usize * 10 / 1000) * 2;
        let data: Vec<f32> = (0..max_len + 2).map(|i| i as f32).collect();
        ring.push_stereo(&data[..max_len]);
        assert_eq!(ring.samples.len(), max_len);
        ring.push_stereo(&data[max_len..]);
        assert_eq!(ring.samples.len(), trim_to);
        assert_eq!(ring.samples.front().copied(), Some((max_len + 2 - trim_to) as f32));
        assert_eq!(ring.samples.back().copied(), Some((max_len + 1) as f32));
        assert_eq!(ring.samples.len() % 2, 0);
        ring.push_stereo(&[5000.0, 5001.0, 5002.0]);
        assert_eq!(ring.samples.back().copied(), Some(5001.0));
        assert_eq!(ring.samples.len() % 2, 0);
    }

    fn push_return_pcm(jitter: &mut JitterFecReceiver, seq: u32) {
        let mut packet = Vec::new();
        encode_pcm_packet(BUS_RETURN, 2, seq, &[0.25; 480], &mut packet);
        let header = PacketHeader::decode(&packet).unwrap();
        jitter.push_packet(header, &packet[HEADER_SIZE..]);
    }

    #[test]
    fn return_drain_continues_past_lost_packet_without_new_datagram() {
        let mut jitter = JitterFecReceiver::new(5);
        for seq in [0, 2, 3] {
            push_return_pcm(&mut jitter, seq);
        }
        let mut pcm = Vec::new();
        assert_eq!(pop_ready_return_frame(&mut jitter, 3, &mut pcm), Some(2));
        assert_eq!(jitter.packets_lost, 0);
        assert_eq!(pop_ready_return_frame(&mut jitter, 3, &mut pcm), Some(2));
        assert_eq!(jitter.packets_lost, 1);
        assert_eq!(pcm.len(), 960);
        assert_eq!(pop_ready_return_frame(&mut jitter, 3, &mut pcm), None);
        assert_eq!(jitter.packets_lost, 1);
    }

    #[test]
    fn return_drain_handles_loss_across_sequence_wrap_and_keeps_target_delay() {
        let mut jitter = JitterFecReceiver::new(5);
        for seq in [u32::MAX - 1, 0, 1] {
            push_return_pcm(&mut jitter, seq);
        }
        let mut pcm = Vec::new();
        assert_eq!(pop_ready_return_frame(&mut jitter, 1, &mut pcm), Some(2));
        assert_eq!(pop_ready_return_frame(&mut jitter, 1, &mut pcm), Some(2));
        assert_eq!(jitter.packets_lost, 1);
        assert_eq!(pop_ready_return_frame(&mut jitter, 1, &mut pcm), None);
        assert_eq!(jitter.buffered_frames(1), 0);
        push_return_pcm(&mut jitter, 2);
        assert_eq!(pop_ready_return_frame(&mut jitter, 2, &mut pcm), Some(2));
        assert_eq!(pop_ready_return_frame(&mut jitter, 2, &mut pcm), None);
    }
}

fn bind_udp(preferred_port: u16, state: Option<&SharedState>, label: &str) -> Option<(UdpSocket, u16)> {
    let (s, actual) = match UdpSocket::bind(("0.0.0.0", preferred_port)) {
        Ok(sock) => {
            let p = sock.local_addr().ok().map(|a| a.port()).unwrap_or(preferred_port);
            (sock, p)
        }
        Err(e) => {
            if let Some(st) = state {
                if let Ok(mut err) = st.last_error.lock() {
                    if err.is_empty() {
                        *err = format!("{label} UDP {preferred_port} in use ({e}); using ephemeral port");
                    }
                }
            }
            let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
            let p = sock.local_addr().ok().map(|a| a.port()).unwrap_or(0);
            (sock, p)
        }
    };
    pulselink_proto::disable_udp_connreset(&s);
    // Bound kernel audio UDP buffers to 64 KB (absorbs microbursts without 330 ms backlog bloat).
    tune_video_udp_socket(&s, 64 * 1024, 64 * 1024);
    let _ = s.set_nonblocking(true);
    Some((s, actual))
}

fn poll_obs_hello_and_reply_pong(
    sock: &UdpSocket,
    bus_id: u8,
    peer: &mut Option<(SocketAddr, Instant)>,
    state: &SharedState,
    expected_ip: Option<std::net::IpAddr>,
) {
    let mut rx = [0u8; 32];
    for _ in 0..32 {
        match sock.recv_from(&mut rx) {
            Ok((n, src)) => {
                if let Some((req_bus, flags, ts_us)) = decode_hello_with_flags(&rx[..n]) {
                    // Bus 0xFE = non-intrusive OBS Diagnostics RTT probe; reply PONG without redirecting live audio peer
                    if req_bus != 0xFE {
                        // When an explicit target IP is configured, prevent unrelated LAN peers from hijacking audio.
                        if expected_ip.is_some_and(|e| e != src.ip() && !src.ip().is_loopback()) {
                            continue;
                        }
                        *peer = Some((src, Instant::now()));
                        let peer_wifi = (flags & HELLO_FLAG_WIFI) != 0;
                        let prev = state.obs_peer_is_wifi.swap(peer_wifi, Ordering::Relaxed);
                        if prev != peer_wifi {
                            state.bump_config_version();
                        }
                    }
                    let pong = encode_pong(bus_id, ts_us);
                    let _ = sock.send_to(&pong, src);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::ConnectionReset => continue,
            Err(_) => break,
        }
    }
    if let Some((_, ts)) = peer {
        if ts.elapsed() > Duration::from_secs(12) {
            *peer = None;
            if state.obs_peer_is_wifi.swap(false, Ordering::Relaxed) {
                state.bump_config_version();
            }
        }
    }
}

/// Zero-allocation UDP packet dispatch using pre-parsed SocketAddr.
#[inline]
fn send_bus_packet_cached(
    state: &SharedState,
    sock: &UdpSocket,
    buf: &[u8],
    manual_addr: Option<SocketAddr>,
    obs_peer: Option<(SocketAddr, Instant)>,
) -> bool {
    if !state.streaming.load(Ordering::Acquire) { return false; }
    if buf.get(4) == Some(&BUS_MIC) {
        if buf.get(6) != Some(&FLAG_DTX_SILENCE) && state.mic_muted_atomic.load(Ordering::Acquire) {
            return false;
        }
    } else if !state.app_audio_allowed.load(Ordering::Acquire) {
        return false;
    }
    let mut sent = false;
    if let Some((peer_addr, _)) = obs_peer {
        if sock.send_to(buf, peer_addr).is_ok() {
            sent = true;
        }
    } else if let Some(m) = manual_addr {
        if sock.send_to(buf, m).is_ok() {
            sent = true;
        }
    }
    sent
}

pub fn start_audio_engine(state: Arc<SharedState>) {
    // 1. UI & OBS-activity-gated App & Mic Scanner (true 0.000% COM overhead in Standby even with custom routes!)
    {
        let st = state.clone();
        thread::spawn(move || {
            let mut last_mic_scan = Instant::now() - Duration::from_secs(10);
            let mut seen_sessions = HashSet::new();
            loop {
                let ui_active = st.is_ui_active();
                let obs_active = st.obs_audio_active.load(Ordering::Relaxed);
                let need_app_scan = ui_active
                    || (st.streaming.load(Ordering::Relaxed) && {
                        let c = st.config.lock().unwrap();
                        (obs_active || !c.obs_auto_standby)
                            && (!c.app_routes.is_empty() || !c.private_audio_apps.is_empty() || !c.app_controls.is_empty()
                                || c.app_volumes_pct.values().any(|&v| (v - 100.0).abs() > 0.2))
                    });

                if need_app_scan {
                    let apps = enumerate_audio_apps(&st, &mut seen_sessions);
                    if let Ok(mut g) = st.apps.lock() {
                        *g = apps;
                    }
                }
                let need_mic_scan = st.needs_microphone_devices(ui_active, obs_active);
                if need_mic_scan && last_mic_scan.elapsed() >= Duration::from_secs(4) {
                    last_mic_scan = Instant::now();
                    let mics = enumerate_microphones();
                    if let Ok(mut g) = st.mics.lock() {
                        let changed = g.iter().map(|m| &m.id).collect::<Vec<_>>() != mics.iter().map(|m| &m.id).collect::<Vec<_>>();
                        *g = mics;
                        if changed { st.bump_config_version(); }
                    }
                }
                thread::sleep(Duration::from_millis(if st.streaming.load(Ordering::Relaxed) { 3500 } else if ui_active { 1500 } else { 4000 }));
            }
        });
    }

    // 2. Game + Chat + Music 3-Desktop-Bus Per-App Mixer & UDP+FEC Transmitter (0 extra threads!)
    {
        let st = state.clone();
        thread::spawn(move || run_desktop_buses_loop(st));
    }

    // 3. Dedicated Gaming PC Mic Engine (WASAPI Capture + DSP/RNNoise + PTT/VAD + Mic Test + UDP+FEC)
    {
        let st = state.clone();
        thread::spawn(move || run_mic_loop(st));
    }

    // 4. Local-Only Headphone Audio Cue Player (never leaks to OBS Game Bus)
    {
        let st = state.clone();
        thread::spawn(move || run_cue_player_loop(st));
    }

    // 5. Audio Return Receiver (Streaming PC OBS Alerts/TTS -> Gaming PC Headphones, on-demand WASAPI, 0% idle)
    {
        let st = state.clone();
        thread::spawn(move || run_audio_return_loop(st));
    }

    // 6. Global Hotkey Watcher (Mic Mute + Camera Privacy) + User-Defined Game Auto-Profile Switcher
    {
        let st = state.clone();
        thread::spawn(move || run_hotkey_and_game_watcher(st));
    }
}

fn enumerate_user_exes() -> Vec<String> {
    const IGNORED: &[&str] = &[
        "system",
        "registry",
        "smss.exe",
        "csrss.exe",
        "wininit.exe",
        "services.exe",
        "lsass.exe",
        "svchost.exe",
        "fontdrvhost.exe",
        "dwm.exe",
        "conhost.exe",
        "sihost.exe",
        "taskhostw.exe",
        "explorer.exe",
        "runtimebroker.exe",
        "searchhost.exe",
        "startmenuexperiencehost.exe",
        "shellexperiencehost.exe",
        "ctfmon.exe",
        "dllhost.exe",
        "audiodg.exe",
        "spoolsv.exe",
        "wmiprvse.exe",
        "searchindexer.exe",
        "msmpeng.exe",
        "securityhealthservice.exe",
        "pulselinkstudio.exe",
        "msedge.exe",
        "msedgewebview2.exe",
    ];
    let mut set = BTreeSet::new();
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return Vec::new();
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                let lower = name.to_lowercase();
                if lower.ends_with(".exe") && !IGNORED.contains(&lower.as_str()) {
                    set.insert(name);
                }
                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }
    set.into_iter().collect()
}

fn run_cue_player_loop(state: Arc<SharedState>) {
    let _com = ComGuard::new();
    let (lock, cv) = &*state.cue_queue;
    let mut player: Option<LocalMicMonitor> = None;

    loop {
        let next_kind = {
            let mut q = lock.lock().unwrap();
            if let Some(k) = q.pop_front() {
                Some(k)
            } else {
                let (mut q2, _) = cv.wait_timeout(q, Duration::from_secs(2)).unwrap();
                q2.pop_front()
            }
        };

        let Some(kind) = next_kind else {
            // Release WASAPI render endpoint after 2s idle (0% idle CPU)
            player = None;
            continue;
        };

        let vol_pct = state.config.lock().unwrap().cues.volume_pct;
        let samples = synthesize_cue_48k(kind, vol_pct);
        if samples.is_empty() {
            continue;
        }
        if player.is_none() {
            player = LocalMicMonitor::open();
        }
        if let Some(ref mon) = player {
            let mut offset = 0usize;
            let deadline = Instant::now() + Duration::from_millis(600);
            while offset < samples.len() && Instant::now() < deadline {
                let end = (offset + 480).min(samples.len());
                let written = mon.write_mono_as_stereo(&samples[offset..end]);
                offset += written;
                thread::sleep(Duration::from_millis(if written == 0 { 4 } else { 8 }));
            }
            // Brief tail so WASAPI finishes rendering the final samples cleanly
            thread::sleep(Duration::from_millis(45));
        }
    }
}

fn run_hotkey_and_game_watcher(state: Arc<SharedState>) {
    let mut prev_mic_hk = false;
    let mut prev_cam_hk = false;
    let mut last_mic_vk = 0u32;
    let mut last_cam_vk = 0u32;
    let mut last_proc_scan = Instant::now() - Duration::from_secs(5);
    let mut active_auto_game: Option<String> = None;

    loop {
        // 1. Lock-free atomic read of configured hotkeys (0 mutex locks in idle loop!)
        let mic_hk_vk = state.mic_mute_vk_atomic.load(Ordering::Relaxed);
        let cam_hk_vk = state.cam_privacy_vk_atomic.load(Ordering::Relaxed);

        let mic_down = is_vk_down(mic_hk_vk);
        if mic_hk_vk != last_mic_vk {
            last_mic_vk = mic_hk_vk;
            prev_mic_hk = mic_down;
        } else if mic_down && !prev_mic_hk {
            let muted = !state.config.lock().unwrap().mic_muted;
            if let Err(error) = state.set_mic_muted(muted) {
                eprintln!("[PulseLune] Failed to set mic mute: {error}");
            } else {
                state.trigger_cue(if muted { CueKind::MicMuted } else { CueKind::MicUnmuted });
            }
            prev_mic_hk = true;
        } else {
            prev_mic_hk = mic_down;
        }

        let cam_down = is_vk_down(cam_hk_vk);
        if cam_hk_vk != last_cam_vk {
            last_cam_vk = cam_hk_vk;
            prev_cam_hk = cam_down;
        } else if cam_down && !prev_cam_hk {
            let cam_muted = {
                let mut c = state.config.lock().unwrap();
                c.camera.privacy_muted = !c.camera.privacy_muted;
                if let Err(error) = c.save() {
                    eprintln!("[PulseLink] Failed to save settings: {error}");
                }
                state.bump_config_version();
                c.camera.privacy_muted
            };
            state.camera_dirty.store(true, Ordering::Relaxed);
            crate::camera::notify_camera_config_changed();
            state.trigger_cue(if cam_muted {
                CueKind::CamMuted
            } else {
                CueKind::CamUnmuted
            });
            prev_cam_hk = true;
        } else {
            prev_cam_hk = cam_down;
        }

        // 2. Scan running processes ONLY when user actually configured game profile rules (0% ToolHelp churn otherwise!)
        let need_proc_scan = state.has_game_rules_atomic.load(Ordering::Relaxed);
        if need_proc_scan && last_proc_scan.elapsed() >= Duration::from_millis(1600) {
            last_proc_scan = Instant::now();
            let running = enumerate_user_exes();
            let running_lower: Vec<String> = running.iter().map(|s| s.to_lowercase()).collect();
            if let Ok(mut g) = state.running_exes.lock() {
                *g = running;
            }

            let mut switched_dirty = false;
            let matched_rule = {
                let c = state.config.lock().unwrap();
                c.game_profile_rules
                    .iter()
                    .find(|r| running_lower.iter().any(|exe| exe == &r.exe_name))
                    .cloned()
            };

            // Automatic detection must not replace the locked game/mix while
            // sharing. Explicit local profile commands only change the mix.
            if !state.streaming.load(Ordering::Acquire) && !crate::screen::is_active() {
            match matched_rule {
                Some(rule) => {
                    if active_auto_game.as_deref() != Some(rule.exe_name.as_str()) {
                        let mut c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                        let mut ok = true;
                        if c.active_profile != rule.profile_id {
                            match c.apply_profile(&rule.profile_id) {
                                Ok(true) => {
                                    state.sync_hot_atomics_from_cfg(&c);
                                    switched_dirty = true;
                                }
                                Ok(false) => ok = false,
                                Err(error) => {
                                    eprintln!("[PulseLune] Failed to apply profile: {error}");
                                    ok = false;
                                }
                            }
                        }
                        if ok {
                            active_auto_game = Some(rule.exe_name.clone());
                            if let Ok(mut ag) = state.auto_profile_game.lock() {
                                *ag = rule.exe_name;
                            }
                        }
                    }
                }
                None => {
                    if active_auto_game.take().is_some() {
                        let mut c = state.config.lock().unwrap_or_else(|e| e.into_inner());
                        let fallback = c.default_profile_id.clone();
                        let mut ok = true;
                        if c.active_profile != fallback {
                            match c.apply_profile(&fallback) {
                                Ok(true) => {
                                    state.sync_hot_atomics_from_cfg(&c);
                                    switched_dirty = true;
                                }
                                Ok(false) => ok = false,
                                Err(error) => {
                                    eprintln!("[PulseLune] Failed to apply profile: {error}");
                                    ok = false;
                                }
                            }
                        }
                        if ok {
                            if let Ok(mut ag) = state.auto_profile_game.lock() {
                                ag.clear();
                            }
                        }
                    }
                }
            }
            }
            if switched_dirty {
                state.config_dirty.store(true, Ordering::Relaxed);
            }
        }

        // Tighter 10 ms poll when a hotkey is bound (150 ms zero-overhead when unbound).
        let sleep_ms = if mic_hk_vk == 0 && cam_hk_vk == 0 {
            150
        } else {
            10
        };
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}

fn run_desktop_buses_loop(state: Arc<SharedState>) {
    let _mm = ProAudioGuard::enter();
    let timer = HiResTimer::new();

    let (mut bound_game_port, mut bound_chat_port, mut bound_music_port) = {
        let c = state.config.lock().unwrap();
        (c.game_port, c.chat_port, c.music_port)
    };
    let Some((mut game_sock, _)) = bind_udp(bound_game_port, Some(&state), "Game Audio") else {
        return;
    };
    let Some((mut chat_sock, _)) = bind_udp(bound_chat_port, Some(&state), "Chat Audio") else {
        return;
    };
    let Some((mut music_sock, _)) = bind_udp(bound_music_port, Some(&state), "Music Audio") else {
        return;
    };

    let mut game_peer: Option<(SocketAddr, Instant)> = None;
    let mut chat_peer: Option<(SocketAddr, Instant)> = None;
    let mut music_peer: Option<(SocketAddr, Instant)> = None;
    let mut last_peer_ip: Option<std::net::IpAddr> = None;
    let mut last_peer_label = String::new();

    let mut workers: Vec<CaptureWorker> = Vec::new();
    let mut active_topo = BusTopology::Idle;
    let mut last_topo_check = Instant::now() - Duration::from_secs(5);
    let mut ducker = AutoDucker::new();

    // Cached hot-path config refreshed ONLY when config_version changes (0 mutex locks/sec steady state!)
    let mut cached_ver = 0u64;
    let mut cached_eff_ip = String::new();
    let mut cached_game_addr: Option<SocketAddr> = None;
    let mut cached_chat_addr: Option<SocketAddr> = None;
    let mut cached_music_addr: Option<SocketAddr> = None;
    let mut cached_game_port = bound_game_port;
    let mut cached_chat_port = bound_chat_port;
    let mut cached_music_port = bound_music_port;
    let mut cached_game_muted = false;
    let mut cached_chat_muted = false;
    let mut cached_music_muted = false;
    let mut cached_game_pct = 100.0f32;
    let mut cached_chat_pct = 100.0f32;
    let mut cached_music_pct = 100.0f32;
    let mut cached_fec = false;
    let mut cached_frame_ms = 10u32;
    let mut cached_auto_standby = true;
    let mut cached_dtx = true;
    let mut cached_duck = pulselink_dsp::AutoDuckConfig::default();

    let mut game_seq: u32 = 0;
    let mut chat_seq: u32 = 0;
    let mut music_seq: u32 = 0;
    let mut game_silent_ms: u32 = 0;
    let mut chat_silent_ms: u32 = 0;
    let mut music_silent_ms: u32 = 0;
    let mut game_dtx_keepalive_ms: u32 = 0;
    let mut chat_dtx_keepalive_ms: u32 = 0;
    let mut music_dtx_keepalive_ms: u32 = 0;

    let mut game_mix = vec![0.0f32; MAX_FRAME_SAMPLES * 2];
    let mut chat_mix = vec![0.0f32; MAX_FRAME_SAMPLES * 2];
    let mut music_mix = vec![0.0f32; MAX_FRAME_SAMPLES * 2];

    let mut g_pkt = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4);
    let mut g_prev = Vec::with_capacity(MAX_FRAME_SAMPLES * 4);
    let mut g_fec = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4);

    let mut c_pkt = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4);
    let mut c_prev = Vec::with_capacity(MAX_FRAME_SAMPLES * 4);
    let mut c_fec = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4);

    let mut m_pkt = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4);
    let mut m_prev = Vec::with_capacity(MAX_FRAME_SAMPLES * 4);
    let mut m_fec = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 4);

    let mut next_tick = Instant::now();
    let ring_wake = Arc::new((Mutex::new(0u64), Condvar::new()));
    let mut last_wake_seq = 0u64;
    let mut wlan_guard: Option<WlanStreamingGuard> = None;
    let mut _game_qos = QosFlowGuard::attach_udp(&game_sock, None, QosTraffic::Voice);
    let mut _chat_qos = QosFlowGuard::attach_udp(&chat_sock, None, QosTraffic::Voice);
    let mut _music_qos = QosFlowGuard::attach_udp(&music_sock, None, QosTraffic::Voice);
    let mut qos_dest_ip: Option<std::net::IpAddr> = None;
    let mut cached_link_wifi = false;
    let mut g_env = 0.0f32;
    let mut c_env = 0.0f32;
    let mut m_env = 0.0f32;

    loop {
        // Poll PLKH -> PLKP every single wake (~1 us non-blocking) so RTT telemetry stays sub-ms accurate!
        {
            let expected_ip = cached_game_addr.map(|a| a.ip());
            poll_obs_hello_and_reply_pong(&game_sock, BUS_GAME, &mut game_peer, &state, expected_ip);
            poll_obs_hello_and_reply_pong(&chat_sock, BUS_CHAT, &mut chat_peer, &state, expected_ip);
            poll_obs_hello_and_reply_pong(&music_sock, BUS_MUSIC, &mut music_peer, &state, expected_ip);
        }

        let cur_ver = state.config_version.load(Ordering::Acquire);
        if cur_ver != cached_ver {
            cached_ver = cur_ver;
            let prev_eff_ip = cached_eff_ip.clone();
            cached_eff_ip = state.effective_target_ip();
            if !prev_eff_ip.is_empty() && !cached_eff_ip.is_empty() && prev_eff_ip != cached_eff_ip {
                // Drop stale UDP peers immediately so audio never keeps leaking to the old Streaming PC for 12 s.
                game_peer = None;
                chat_peer = None;
                music_peer = None;
                last_peer_ip = None;
            }
            let link = state.companion.lock().unwrap().detected_link_type.clone();
            let obs_wifi = state.obs_peer_is_wifi.load(Ordering::Relaxed);
            cached_link_wifi = link == "wifi" || obs_wifi;
            {
                let c = state.config.lock().unwrap();
                cached_game_port = c.game_port;
                cached_chat_port = c.chat_port;
                cached_music_port = c.music_port;
                cached_game_muted = c.game_muted;
                cached_chat_muted = c.chat_muted;
                cached_music_muted = c.music_muted;
                cached_game_pct = c.game_volume_pct;
                cached_chat_pct = c.chat_volume_pct;
                cached_music_pct = c.music_volume_pct;
                cached_fec = c.effective_fec(&link, obs_wifi);
                cached_frame_ms = c.normalized_frame_ms();
                cached_auto_standby = c.obs_auto_standby;
                cached_dtx = c.dtx_silence_skip;
                cached_duck = c.ducking.clone();
            }
            cached_game_addr = parse_target_addr(&cached_eff_ip, cached_game_port);
            cached_chat_addr = parse_target_addr(&cached_eff_ip, cached_chat_port);
            cached_music_addr = parse_target_addr(&cached_eff_ip, cached_music_port);
            if let Some(ip) = cached_game_addr.map(|a| a.ip()) {
                if qos_dest_ip != Some(ip) {
                    qos_dest_ip = Some(ip);
                    _game_qos = QosFlowGuard::attach_udp(&game_sock, cached_game_addr, QosTraffic::Voice);
                    _chat_qos = QosFlowGuard::attach_udp(&chat_sock, cached_chat_addr, QosTraffic::Voice);
                    _music_qos = QosFlowGuard::attach_udp(&music_sock, cached_music_addr, QosTraffic::Voice);
                }
            }
        }

        if cached_game_port != bound_game_port {
            if let Some((s, actual)) = bind_udp(cached_game_port, Some(&state), "Game Audio") {
                game_sock = s;
                bound_game_port = if actual == cached_game_port { cached_game_port } else { actual };
                qos_dest_ip = None;
            }
        }
        if cached_chat_port != bound_chat_port {
            if let Some((s, actual)) = bind_udp(cached_chat_port, Some(&state), "Chat Audio") {
                chat_sock = s;
                bound_chat_port = if actual == cached_chat_port { cached_chat_port } else { actual };
                qos_dest_ip = None;
            }
        }
        if cached_music_port != bound_music_port {
            if let Some((s, actual)) = bind_udp(cached_music_port, Some(&state), "Music Audio") {
                music_sock = s;
                bound_music_port = if actual == cached_music_port { cached_music_port } else { actual };
                qos_dest_ip = None;
            }
        }

        let obs_connected = game_peer.is_some() || chat_peer.is_some() || music_peer.is_some();
        state
            .obs_audio_active
            .store(obs_connected, Ordering::Relaxed);

        let any_peer = game_peer.or(chat_peer).or(music_peer);
        let any_ip = any_peer.map(|(a, _)| a.ip());
        let peer_changed = match any_ip {
            Some(ip) => last_peer_ip != Some(ip) || !last_peer_label.starts_with("OBS Connected"),
            None => {
                if cached_eff_ip.is_empty() {
                    last_peer_label != "Searching LAN for OBS…"
                } else if cached_auto_standby {
                    !last_peer_label.starts_with("Standby (Waiting OBS")
                } else {
                    last_peer_ip.is_some()
                        || !last_peer_label.ends_with(&cached_eff_ip)
                        || !last_peer_label.starts_with("Auto -> ")
                }
            }
        };
        if peer_changed {
            last_peer_ip = any_ip;
            last_peer_label = if let Some(ip) = any_ip {
                format!("OBS Connected ({ip})")
            } else if cached_eff_ip.is_empty() {
                "Searching LAN for OBS…".to_string()
            } else if cached_auto_standby {
                format!("Standby (Waiting OBS • {cached_eff_ip})")
            } else {
                format!("Auto -> {cached_eff_ip}")
            };
            if let Ok(mut pt) = state.obs_peer_text.lock() {
                *pt = last_peer_label.clone();
            }
        }

        let streaming = state.streaming.load(Ordering::Relaxed);
        // Keep desktop capture & meters live while the Studio UI window is open so users immediately
        // see real-time VU meters and punch outbound UDP through firewall; drop to 0% Eco Standby once hidden!
        let in_standby = streaming && cached_auto_standby && !obs_connected && !state.is_ui_active();

        if !streaming || in_standby {
            wlan_guard = None;
            g_env = 0.0;
            c_env = 0.0;
            m_env = 0.0;
            if !workers.is_empty() {
                for w in workers.drain(..) {
                    w.stop_now();
                }
                active_topo = BusTopology::Idle;
                SharedState::set_f32(&state.game_peak_bits, 0.0);
                SharedState::set_f32(&state.chat_peak_bits, 0.0);
                SharedState::set_f32(&state.music_peak_bits, 0.0);
            }
            let target_mode = if in_standby {
                "Eco Standby (0.00% CPU — Waiting for OBS)"
            } else {
                "Idle"
            };
            if let Ok(mut m) = state.capture_mode_text.lock() {
                if *m != target_mode {
                    *m = target_mode.to_string();
                }
            }
            // Block kernel-side on game_sock (wakes <1 ms on OBS PLKH instead of 0-120 ms polling sleep!).
            let _ = game_sock.set_nonblocking(false);
            let _ = game_sock.set_read_timeout(Some(Duration::from_millis(120)));
            let expected_ip = cached_game_addr.map(|a| a.ip());
            let mut sb_buf = [0u8; 32];
            if let Ok((n, src)) = game_sock.recv_from(&mut sb_buf) {
                if let Some((req_bus, flags, ts_us)) = decode_hello_with_flags(&sb_buf[..n]) {
                    if req_bus != 0xFE {
                        if expected_ip.is_none_or(|e| e == src.ip() || src.ip().is_loopback()) {
                            let is_wifi = (flags & HELLO_FLAG_WIFI) != 0;
                            state.obs_peer_is_wifi.store(is_wifi, Ordering::Relaxed);
                            game_peer = Some((src, Instant::now()));
                            state.bump_config_version();
                        }
                    }
                    let pong = encode_pong(BUS_GAME, ts_us);
                    let _ = game_sock.send_to(&pong, src);
                }
            }
            let _ = game_sock.set_nonblocking(true);
            next_tick = Instant::now();
            game_silent_ms = 0;
            chat_silent_ms = 0;
            music_silent_ms = 0;
            continue;
        }
        if cached_link_wifi && wlan_guard.is_none() {
            wlan_guard = Some(WlanStreamingGuard::acquire());
        } else if !cached_link_wifi && wlan_guard.is_some() {
            wlan_guard = None;
        }

        let dirty = state.config_dirty.swap(false, Ordering::Relaxed);
        let topo_interval = if state.is_ui_active() {
            Duration::from_millis(1500)
        } else {
            Duration::from_millis(3500)
        };
        if dirty || last_topo_check.elapsed() >= topo_interval {
            last_topo_check = Instant::now();
            let (new_topo, desc) = compute_bus_topology(&state);
            if let Ok(mut m) = state.capture_mode_text.lock() {
                if *m != desc {
                    *m = desc;
                }
            }

            let mix_config = state.config.lock().unwrap().clone();
            if new_topo != active_topo {
                // Incremental WASAPI Worker Diff: keep untouched Game/Chat/Music streams alive with ZERO audio glitch!
                match &new_topo {
                    BusTopology::Idle => {
                        for w in workers.drain(..) {
                            w.stop_now();
                        }
                    }
                    BusTopology::ExcludeSingleGame(pid) => {
                        let already = workers.len() == 1
                            && workers[0].is_exclude
                            && workers[0].pid == *pid
                            && workers[0].bus == BUS_GAME;
                        if !already {
                            for w in workers.drain(..) {
                                w.stop_now();
                            }
                            workers.push(spawn_loopback_worker(
                                LoopbackKind::ExcludePid(*pid),
                                String::new(),
                                BUS_GAME,
                                1.0,
                                state.clone(),
                                ring_wake.clone(),
                            ));
                        }
                    }
                    BusTopology::PerAppRouted(items) => {
                        let mut kept: Vec<CaptureWorker> = Vec::with_capacity(items.len());
                        for w in workers.drain(..) {
                            if !w.is_exclude
                                && items
                                    .iter()
                                    .any(|(pid, _, bus)| *pid == w.pid && *bus == w.bus)
                            {
                                kept.push(w);
                            } else {
                                w.stop_now();
                            }
                        }
                        for (pid, exe_key, bus) in items {
                            if !kept.iter().any(|w| w.pid == *pid && w.bus == *bus) {
                                let gain = mix_config.app_obs_gain(exe_key);
                                kept.push(spawn_loopback_worker(
                                    LoopbackKind::IncludePid(*pid),
                                    exe_key.clone(),
                                    *bus,
                                    gain,
                                    state.clone(),
                                    ring_wake.clone(),
                                ));
                            }
                        }
                        workers = kept;
                    }
                }
                active_topo = new_topo;
            }
            for w in &workers {
                if !w.exe_key.is_empty() {
                    let gain = mix_config.app_obs_gain(&w.exe_key);
                    if let Ok(mut r) = w.ring.lock() {
                        r.gain = gain;
                    }
                }
            }
        }

        let frame_samples = ((SAMPLE_RATE as usize) * (cached_frame_ms as usize)) / 1000;
        let frame_stereo = frame_samples * 2;
        let single_worker_event = workers.len() == 1 && workers[0].is_exclude;
        if single_worker_event {
            // Wake instantaneously when WASAPI delivers audio (eliminates decoupled ring lag & beat drift!).
            let has_ready = workers[0]
                .ring
                .lock()
                .map(|r| r.samples.len() >= frame_stereo)
                .unwrap_or(false);
            if !has_ready {
                let guard = ring_wake.0.lock().unwrap_or_else(|e| e.into_inner());
                let (guard, _) = ring_wake
                    .1
                    .wait_timeout_while(guard, Duration::from_millis(12), |s| *s == last_wake_seq)
                    .unwrap_or_else(|e| e.into_inner());
                last_wake_seq = *guard;
            }
            next_tick = Instant::now();
        } else {
            let frame_dur = Duration::from_millis(cached_frame_ms as u64);
            next_tick += frame_dur;
            let now = Instant::now();
            if next_tick > now {
                timer.wait_until(next_tick);
            } else if now - next_tick > Duration::from_millis(25) {
                next_tick = now;
            }
        }

        // Flush ready frames immediately so neither single-bus nor multi-bus Per-App routing
        // accumulates a 20-30 ms CaptureRing backlog behind low-latency NVENC video.
        let max_drain_iters: usize = if single_worker_event {
            let avail_len = workers[0]
                .ring
                .lock()
                .map(|r| r.samples.len())
                .unwrap_or(0);
            (avail_len / frame_stereo).clamp(1, 6)
        } else {
            let max_avail = workers
                .iter()
                .filter_map(|w| w.ring.lock().ok().map(|r| r.samples.len()))
                .max()
                .unwrap_or(0);
            if max_avail >= frame_stereo * 2 {
                (max_avail / frame_stereo).clamp(1, 4)
            } else {
                1
            }
        };

        for _drain_i in 0..max_drain_iters {
        let mic_active = state.mic_gate_open.load(Ordering::Relaxed);
        let duck_mult = ducker.step_ms(&cached_duck, mic_active, cached_frame_ms as f32);
        SharedState::set_f32(&state.duck_gain_bits, duck_mult);
        let [game_duck, chat_duck, music_duck] = cached_duck.target.gains(duck_mult);

        let game_gain = if cached_game_muted {
            0.0
        } else {
            fader_pct_to_gain(cached_game_pct) * game_duck
        };
        let chat_gain = if cached_chat_muted {
            0.0
        } else {
            fader_pct_to_gain(cached_chat_pct) * chat_duck
        };
        let music_gain = if cached_music_muted {
            0.0
        } else {
            fader_pct_to_gain(cached_music_pct) * music_duck
        };

        let g_slice = &mut game_mix[..frame_stereo];
        g_slice.fill(0.0);
        let mut has_chat_worker = false;
        let mut has_music_worker = false;
        for w in &workers {
            if w.bus == BUS_CHAT {
                has_chat_worker = true;
            } else if w.bus == BUS_MUSIC {
                has_music_worker = true;
            }
        }
        let c_slice = &mut chat_mix[..frame_stereo];
        if has_chat_worker {
            c_slice.fill(0.0);
        }
        let m_slice = &mut music_mix[..frame_stereo];
        if has_music_worker {
            m_slice.fill(0.0);
        }
        for w in &workers {
            if let Ok(mut r) = w.ring.lock() {
                // Only drain FULL frames (zero partial-frame zero-pad crackles!).
                if r.samples.len() < frame_stereo {
                    continue;
                }
                let avail = frame_stereo;
                let g = r.gain;
                let dst: &mut [f32] = match w.bus {
                    BUS_CHAT => &mut c_slice[..],
                    BUS_MUSIC => &mut m_slice[..],
                    _ => &mut g_slice[..],
                };
                let (s1, s2) = r.samples.as_slices();
                let n1 = avail.min(s1.len());
                for i in 0..n1 {
                    dst[i] += s1[i] * g;
                }
                let rem = avail - n1;
                for i in 0..rem {
                    dst[n1 + i] += s2[i] * g;
                }
                r.samples.drain(..avail);
            }
        }

        // Transmit Game Bus (48200) — with 2s-hangover DTX silence skip & 65 ms peak envelope!
        let env_rel = (-(cached_frame_ms as f32) / 65.0).exp();
        let mut g_peak = 0.0f32;
        for s in g_slice.iter_mut() {
            let v = (*s * game_gain).clamp(-1.0, 1.0);
            *s = v;
            if v.abs() > g_peak {
                g_peak = v.abs();
            }
        }
        g_env = g_peak.max(g_env * env_rel);
        SharedState::set_f32(&state.game_peak_bits, if g_env < 1e-4 { 0.0 } else { g_env });

        if g_peak > 1e-4 {
            game_silent_ms = 0;
            game_dtx_keepalive_ms = 0;
        } else {
            game_silent_ms = game_silent_ms.saturating_add(cached_frame_ms);
        }

        if cached_dtx && game_silent_ms >= 2000 {
            game_dtx_keepalive_ms = game_dtx_keepalive_ms.saturating_add(cached_frame_ms);
            if game_dtx_keepalive_ms >= 500 {
                game_dtx_keepalive_ms = 0;
                let dtx = encode_dtx_keepalive(BUS_GAME, 2, game_seq);
                let _ = send_bus_packet_cached(&state, &game_sock, &dtx, cached_game_addr, game_peer);
                game_seq = game_seq.wrapping_add(1);
                g_prev.clear();
            }
        } else {
            encode_pcm_packet(BUS_GAME, 2, game_seq, g_slice, &mut g_pkt);
            if send_bus_packet_cached(&state, &game_sock, &g_pkt, cached_game_addr, game_peer) {
                state.game_packets_sent.fetch_add(1, Ordering::Relaxed);
            }
            if cached_fec {
                if (game_seq & 1) == 0 {
                    g_prev.clear();
                    g_prev.extend_from_slice(&g_pkt[HEADER_SIZE..]);
                } else if !g_prev.is_empty() && g_prev.len() == g_pkt.len() - HEADER_SIZE {
                    encode_xor_parity(
                        BUS_GAME,
                        2,
                        game_seq,
                        &g_prev,
                        &g_pkt[HEADER_SIZE..],
                        &mut g_fec,
                    );
                    let _ = send_bus_packet_cached(&state, &game_sock, &g_fec, cached_game_addr, game_peer);
                }
            }
            game_seq = game_seq.wrapping_add(1);
        }

        // Transmit Chat Bus (48201) ONLY if apps are routed to Chat OR OBS Chat source is connected!
        if has_chat_worker || chat_peer.is_some() {
            if !has_chat_worker {
                c_slice.fill(0.0);
            }
            let mut c_peak = 0.0f32;
            for s in c_slice.iter_mut() {
                let v = (*s * chat_gain).clamp(-1.0, 1.0);
                *s = v;
                if v.abs() > c_peak {
                    c_peak = v.abs();
                }
            }
            c_env = c_peak.max(c_env * env_rel);
            SharedState::set_f32(&state.chat_peak_bits, if c_env < 1e-4 { 0.0 } else { c_env });

            if c_peak > 1e-4 {
                chat_silent_ms = 0;
                chat_dtx_keepalive_ms = 0;
            } else {
                chat_silent_ms = chat_silent_ms.saturating_add(cached_frame_ms);
            }

            if cached_dtx && chat_silent_ms >= 2000 {
                chat_dtx_keepalive_ms = chat_dtx_keepalive_ms.saturating_add(cached_frame_ms);
                if chat_dtx_keepalive_ms >= 500 {
                    chat_dtx_keepalive_ms = 0;
                    let dtx = encode_dtx_keepalive(BUS_CHAT, 2, chat_seq);
                    let _ = send_bus_packet_cached(&state, &chat_sock, &dtx, cached_chat_addr, chat_peer);
                    chat_seq = chat_seq.wrapping_add(1);
                    c_prev.clear();
                }
            } else {
                encode_pcm_packet(BUS_CHAT, 2, chat_seq, c_slice, &mut c_pkt);
                if send_bus_packet_cached(&state, &chat_sock, &c_pkt, cached_chat_addr, chat_peer) {
                    state.chat_packets_sent.fetch_add(1, Ordering::Relaxed);
                }
                if cached_fec {
                    if (chat_seq & 1) == 0 {
                        c_prev.clear();
                        c_prev.extend_from_slice(&c_pkt[HEADER_SIZE..]);
                    } else if !c_prev.is_empty() && c_prev.len() == c_pkt.len() - HEADER_SIZE {
                        encode_xor_parity(
                            BUS_CHAT,
                            2,
                            chat_seq,
                            &c_prev,
                            &c_pkt[HEADER_SIZE..],
                            &mut c_fec,
                        );
                        let _ =
                            send_bus_packet_cached(&state, &chat_sock, &c_fec, cached_chat_addr, chat_peer);
                    }
                }
                chat_seq = chat_seq.wrapping_add(1);
            }
        } else {
            c_env = 0.0;
            SharedState::set_f32(&state.chat_peak_bits, 0.0);
        }

        // Transmit Music / VOD Bus (48204) ONLY if apps are routed to Music OR OBS Music source is connected!
        if has_music_worker || music_peer.is_some() {
            if !has_music_worker {
                m_slice.fill(0.0);
            }
            let mut m_peak = 0.0f32;
            for s in m_slice.iter_mut() {
                let v = (*s * music_gain).clamp(-1.0, 1.0);
                *s = v;
                if v.abs() > m_peak {
                    m_peak = v.abs();
                }
            }
            m_env = m_peak.max(m_env * env_rel);
            SharedState::set_f32(&state.music_peak_bits, if m_env < 1e-4 { 0.0 } else { m_env });

            if m_peak > 1e-4 {
                music_silent_ms = 0;
                music_dtx_keepalive_ms = 0;
            } else {
                music_silent_ms = music_silent_ms.saturating_add(cached_frame_ms);
            }

            if cached_dtx && music_silent_ms >= 2000 {
                music_dtx_keepalive_ms = music_dtx_keepalive_ms.saturating_add(cached_frame_ms);
                if music_dtx_keepalive_ms >= 500 {
                    music_dtx_keepalive_ms = 0;
                    let dtx = encode_dtx_keepalive(BUS_MUSIC, 2, music_seq);
                    let _ =
                        send_bus_packet_cached(&state, &music_sock, &dtx, cached_music_addr, music_peer);
                    music_seq = music_seq.wrapping_add(1);
                    m_prev.clear();
                }
            } else {
                encode_pcm_packet(BUS_MUSIC, 2, music_seq, m_slice, &mut m_pkt);
                if send_bus_packet_cached(&state, &music_sock, &m_pkt, cached_music_addr, music_peer) {
                    state.music_packets_sent.fetch_add(1, Ordering::Relaxed);
                }
                if cached_fec {
                    if (music_seq & 1) == 0 {
                        m_prev.clear();
                        m_prev.extend_from_slice(&m_pkt[HEADER_SIZE..]);
                    } else if !m_prev.is_empty() && m_prev.len() == m_pkt.len() - HEADER_SIZE {
                        encode_xor_parity(
                            BUS_MUSIC,
                            2,
                            music_seq,
                            &m_prev,
                            &m_pkt[HEADER_SIZE..],
                            &mut m_fec,
                        );
                        let _ = send_bus_packet_cached(&state, 
                            &music_sock,
                            &m_fec,
                            cached_music_addr,
                            music_peer,
                        );
                    }
                }
                music_seq = music_seq.wrapping_add(1);
            }
        } else {
            m_env = 0.0;
            SharedState::set_f32(&state.music_peak_bits, 0.0);
        }
        } // end _drain_i
    }
}

fn pop_ready_return_frame(
    jitter: &mut JitterFecReceiver,
    latest_seq: u32,
    pcm: &mut Vec<u8>,
) -> Option<u8> {
    loop {
        let lost_before = jitter.packets_lost;
        if let Some(channels) = jitter.pop_frame_into(latest_seq, pcm) {
            return Some(channels);
        }
        // A missing frame advances the playhead; keep draining ready audio in this wake.
        if jitter.packets_lost == lost_before {
            return None;
        }
    }
}

/// Zero-idle Audio Return Receiver (UDP 48203): plays OBS Alerts / TTS / Browser Source audio
/// directly into Gaming PC headphones via on-demand WASAPI render.
/// - Sleeps in kernel `recv_from` when silent (`0.000%` CPU).
/// - Opens WASAPI render on first packet, closes cleanly after 2s silence.
/// - Self-PID exclusion guarantees OBS Alerts NEVER loop back into OBS Game/Chat/Music buses!
fn run_audio_return_loop(state: Arc<SharedState>) {
    let _com = ComGuard::new();
    let _mm = ProAudioGuard::enter();

    let mut bound_port = state.config.lock().unwrap().return_port;
    let bind_blocking = |port: u16| -> Option<UdpSocket> {
        let s = UdpSocket::bind(("0.0.0.0", port)).ok()?;
        pulselink_proto::disable_udp_connreset(&s);
        let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
        Some(s)
    };
    let mut sock = bind_blocking(bound_port);
    let mut jitter = JitterFecReceiver::new(15);
    let mut player: Option<LocalMicMonitor> = None;
    let mut last_player_try = Instant::now() - Duration::from_secs(5);
    let mut last_audio_at = Instant::now() - Duration::from_secs(10);
    let mut latest_seq: Option<u32> = None;
    let mut _qos_guard: Option<pulselink_proto::win_rt::QosFlowGuard> = None;

    let mut rx_buf = [0u8; 4096];
    let mut pcm_scratch = Vec::<u8>::with_capacity(4096);
    let mut stereo_f32 = Vec::<f32>::with_capacity(MAX_FRAME_SAMPLES * 2);

    let mut cached_ver = 0u64;
    let mut cached_enabled = true;
    let mut cached_muted = false;
    let mut cached_vol_pct = 85.0f32;
    let mut cached_port = bound_port;
    let mut cached_peer_ip: Option<std::net::IpAddr> = None;

    loop {
        let cur_ver = state.config_version.load(Ordering::Acquire);
        if cur_ver != cached_ver {
            cached_ver = cur_ver;
            let c = state.config.lock().unwrap();
            cached_enabled = c.return_enabled;
            cached_muted = c.return_muted;
            cached_vol_pct = c.return_volume_pct;
            cached_port = c.return_port;
            cached_peer_ip = c.target_ip.trim().parse::<std::net::IpAddr>().ok()
                .or_else(|| c.obs_bridge_host.trim().parse::<std::net::IpAddr>().ok());
        }
        if cached_port != bound_port || sock.is_none() {
            bound_port = cached_port;
            sock = bind_blocking(bound_port);
            jitter.reset();
            latest_seq = None;
            _qos_guard = sock.as_ref().map(|s| {
                pulselink_proto::win_rt::QosFlowGuard::attach_udp(s, None, pulselink_proto::win_rt::QosTraffic::Voice)
            });
            if sock.is_none() {
                thread::sleep(Duration::from_millis(500));
                continue;
            }
        }

        // Release WASAPI render endpoint after 2s silence -> 0.000% idle CPU
        if player.is_some() && last_audio_at.elapsed() >= Duration::from_secs(2) {
            player = None;
            jitter.reset();
            latest_seq = None;
            state.return_active.store(false, Ordering::Relaxed);
            SharedState::set_f32(&state.return_peak_bits, 0.0);
        }

        let Some(ref s) = sock else {
            continue;
        };
        let want_rt = if player.is_some() { 50 } else { 500 };
        let _ = s.set_read_timeout(Some(Duration::from_millis(want_rt)));

        match s.recv_from(&mut rx_buf) {
            Ok((n, src)) if n >= HEADER_SIZE => {
                // Reject unsolicited LAN audio when Streaming PC IP is explicitly configured.
                if let Some(exp) = cached_peer_ip {
                    if src.ip() != exp && !src.ip().is_loopback() {
                        continue;
                    }
                }
                if let Some((_req_bus, _flags, ts_us)) = decode_hello_with_flags(&rx_buf[..n]) {
                    let pong = encode_pong(BUS_RETURN, ts_us);
                    let _ = s.send_to(&pong, src);
                    continue;
                }
                let Some(hdr) = PacketHeader::decode(&rx_buf[..n]) else {
                    continue;
                };
                if hdr.bus_id != BUS_RETURN {
                    continue;
                }
                if !cached_enabled {
                    continue;
                }

                let payload = &rx_buf[HEADER_SIZE..n];
                if hdr.flags == FLAG_PCM || hdr.flags == pulselink_proto::FLAG_XOR_PARITY {
                    let restart = matches!(latest_seq, Some(prev) if hdr.seq < 16 && prev > 16);
                    if latest_seq.is_none() || seq_is_newer(hdr.seq, latest_seq) || restart {
                        latest_seq = Some(hdr.seq);
                    }
                    if hdr.flags == FLAG_PCM {
                        state.return_packets_recv.fetch_add(1, Ordering::Relaxed);
                        state.return_active.store(true, Ordering::Relaxed);
                        last_audio_at = Instant::now();
                    }
                }
                jitter.push_packet(hdr, payload);
                let lseq = latest_seq.unwrap_or(hdr.seq);

                while let Some(ch) = pop_ready_return_frame(&mut jitter, lseq, &mut pcm_scratch) {
                    let gain = if cached_muted {
                        0.0
                    } else {
                        fader_pct_to_gain(cached_vol_pct)
                    };
                    stereo_f32.clear();
                    let mut peak = 0.0f32;
                    if ch == 1 {
                        for pair in pcm_scratch.chunks_exact(2) {
                            let v = (i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.0
                                * gain)
                                .clamp(-1.0, 1.0);
                            if v.abs() > peak {
                                peak = v.abs();
                            }
                            stereo_f32.push(v);
                            stereo_f32.push(v);
                        }
                    } else {
                        for pair in pcm_scratch.chunks_exact(2) {
                            let v = (i16::from_le_bytes([pair[0], pair[1]]) as f32 / 32768.0
                                * gain)
                                .clamp(-1.0, 1.0);
                            if v.abs() > peak {
                                peak = v.abs();
                            }
                            stereo_f32.push(v);
                        }
                    }
                    SharedState::set_f32(&state.return_peak_bits, peak);

                    if gain > 0.0 && !stereo_f32.is_empty() {
                        if player.is_none() && last_player_try.elapsed() >= Duration::from_secs(2) {
                            last_player_try = Instant::now();
                            player = LocalMicMonitor::open();
                        }
                        if let Some(ref mon) = player {
                            let _ = mon.write_stereo(&stereo_f32);
                        }
                    }
                }
            }
            _ => {
                if player.is_some() {
                    let prev = SharedState::get_f32(&state.return_peak_bits);
                    let next = prev * 0.55;
                    SharedState::set_f32(&state.return_peak_bits, if next < 1e-3 { 0.0 } else { next });
                }
            }
        }
    }
}

/// Optional lightweight WASAPI local monitor player for the 1-click "Mic Test" feature.
struct LocalMicMonitor {
    client: IAudioClient,
    render: IAudioRenderClient,
    buf_frames: u32,
}

impl LocalMicMonitor {
    fn open() -> Option<Self> {
        let client = activate_default_render().ok()?;
        let wfex = build_float_wfex(2);
        let flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        unsafe {
            // Low-latency 12 ms monitor buffer (was 40 ms slapback echo!).
            client
                .Initialize(AUDCLNT_SHAREMODE_SHARED, flags, 120_000, 0, &wfex, None)
                .ok()?;
            let buf_frames = client.GetBufferSize().ok()?;
            let render = client.GetService::<IAudioRenderClient>().ok()?;
            client.Start().ok()?;
            Some(Self {
                client,
                render,
                buf_frames,
            })
        }
    }

    fn write_stereo(&self, stereo: &[f32]) -> usize {
        unsafe {
            let Ok(pad) = self.client.GetCurrentPadding() else {
                return 0;
            };
            let avail = self.buf_frames.saturating_sub(pad) as usize;
            let req_frames = stereo.len() / 2;
            let to_write = req_frames.min(avail);
            if to_write == 0 {
                return 0;
            }
            if let Ok(ptr) = self.render.GetBuffer(to_write as u32) {
                let dst = std::slice::from_raw_parts_mut(ptr as *mut f32, to_write * 2);
                dst.copy_from_slice(&stereo[..to_write * 2]);
                let _ = self.render.ReleaseBuffer(to_write as u32, 0);
                return to_write;
            }
            0
        }
    }

    fn write_mono_as_stereo(&self, mono: &[f32]) -> usize {
        unsafe {
            let Ok(pad) = self.client.GetCurrentPadding() else {
                return 0;
            };
            let avail = self.buf_frames.saturating_sub(pad) as usize;
            let to_write = mono.len().min(avail);
            if to_write == 0 {
                return 0;
            }
            if let Ok(ptr) = self.render.GetBuffer(to_write as u32) {
                let dst = std::slice::from_raw_parts_mut(ptr as *mut f32, to_write * 2);
                for (i, &s) in mono[..to_write].iter().enumerate() {
                    dst[i * 2] = s;
                    dst[i * 2 + 1] = s;
                }
                let _ = self.render.ReleaseBuffer(to_write as u32, 0);
                return to_write;
            }
            0
        }
    }
}

impl Drop for LocalMicMonitor {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

fn run_mic_loop(state: Arc<SharedState>) {
    let _com = ComGuard::new();
    let _mm = ProAudioGuard::enter();

    let mut bound_port = state.config.lock().unwrap().mic_port;
    let Some((mut sock, _)) = bind_udp(bound_port, Some(&state), "Mic Audio") else {
        return;
    };
    let mut mic_peer: Option<(SocketAddr, Instant)> = None;
    let mut dsp = MicDspProcessor::new(SAMPLE_RATE);
    let mut monitor: Option<LocalMicMonitor> = None;

    let mut seq: u32 = 0;
    let mut fifo = VecDeque::<f32>::with_capacity(MAX_FRAME_SAMPLES * 4);
    let mut frame = vec![0.0f32; MAX_FRAME_SAMPLES];
    let mut pkt_buf = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 2);
    let mut prev_payload = Vec::with_capacity(MAX_FRAME_SAMPLES * 2);
    let mut fec_buf = Vec::with_capacity(HEADER_SIZE + MAX_FRAME_SAMPLES * 2);
    let mut prev_ptt_down = false;

    loop {
        let expected_mic_ip = {
            let eff = state.effective_target_ip();
            eff.parse::<std::net::IpAddr>().ok()
        };
        poll_obs_hello_and_reply_pong(&sock, BUS_MIC, &mut mic_peer, &state, expected_mic_ip);
        state.obs_mic_active.store(mic_peer.is_some(), Ordering::Relaxed);

        let streaming = state.streaming.load(Ordering::Relaxed);
        let mic_test = state.mic_test_enabled.load(Ordering::Relaxed);
        let mic_meter = state.mic_meter_enabled.load(Ordering::Relaxed);
        let auto_standby = state.config.lock().unwrap().obs_auto_standby;
        let obs_needs_mic =
            !auto_standby || mic_peer.is_some() || state.obs_audio_active.load(Ordering::Relaxed);

        let active_want = (streaming && (obs_needs_mic || state.is_ui_active())) || mic_test || mic_meter;
        if !active_want {
            monitor = None;
            state.mic_gate_open.store(false, Ordering::Relaxed);
            SharedState::set_f32(&state.mic_peak_bits, 0.0);
            SharedState::set_f32(&state.mic_input_db_bits, -60.0);
            SharedState::set_f32(&state.mic_comp_gr_bits, 0.0);
            // Block kernel-side on mic UDP socket (0.00% CPU, <1 ms PLKH->PLKP & standby wake vs 120 ms sleep!).
            let _ = sock.set_nonblocking(false);
            let _ = sock.set_read_timeout(Some(Duration::from_millis(120)));
            let mut sb_buf = [0u8; 32];
            if let Ok((n, src)) = sock.recv_from(&mut sb_buf) {
                if let Some((req_bus, flags, ts_us)) = decode_hello_with_flags(&sb_buf[..n]) {
                    if req_bus != 0xFE {
                        if expected_mic_ip.is_none_or(|e| e == src.ip() || src.ip().is_loopback()) {
                            let peer_wifi = (flags & HELLO_FLAG_WIFI) != 0;
                            let prev = state.obs_peer_is_wifi.swap(peer_wifi, Ordering::Relaxed);
                            if prev != peer_wifi {
                                state.bump_config_version();
                            }
                            mic_peer = Some((src, Instant::now()));
                        }
                    }
                    let pong = encode_pong(BUS_MIC, ts_us);
                    let _ = sock.send_to(&pong, src);
                }
            }
            let _ = sock.set_nonblocking(true);
            continue;
        }

        let available_mics = state.mics.lock().unwrap().clone();
        let (selected_dev, mic_port_cfg) = {
            let c = state.config.lock().unwrap();
            (c.selected_microphone(&available_mics).unwrap_or("").to_string(), c.mic_port)
        };
        if mic_port_cfg != bound_port {
            if let Some((s, actual)) = bind_udp(mic_port_cfg, Some(&state), "Mic Audio") {
                sock = s;
                bound_port = actual;
            }
        }

        let mut client = match activate_mic_device(&selected_dev) {
            Ok(c) => c,
            Err(e) => {
                if let Ok(mut err) = state.last_error.lock() {
                    if err.is_empty() {
                        *err = format!("Mic activate: {e}");
                    }
                }
                thread::sleep(Duration::from_millis(500));
                continue;
            }
        };

        let wfex_mono = build_float_wfex(1);
        let mut cap_fmt = CapturedFormat {
            channels: 1,
            sample_rate: SAMPLE_RATE,
            is_float: true,
            bits_per_sample: 32,
        };

        unsafe {
            // Request RAW mode (bypasses Windows vendor APO/AGC/AEC/NS -> cuts 10-60+ ms & cleaner audio!).
            let apply_raw_mode = |cl: &IAudioClient| {
                if let Ok(c2) = cl.cast::<IAudioClient2>() {
                    let props = AudioClientProperties {
                        cbSize: size_of::<AudioClientProperties>() as u32,
                        bIsOffload: false.into(),
                        eCategory: AudioCategory_Communications,
                        Options: AUDCLNT_STREAMOPTIONS_RAW,
                    };
                    let _ = c2.SetClientProperties(&props);
                }
            };
            apply_raw_mode(&client);

            // Try IAudioClient3 ultra-low-latency shared mode (~2.67-5 ms hardware period) first on a clean client.
            let mut use_event = false;
            let mut init_err = String::new();
            let mut init_ok = false;
            if let Ok(c3) = client.cast::<IAudioClient3>() {
                let (mut def_p, mut fund_p, mut min_p, mut max_p) = (0u32, 0u32, 0u32, 0u32);
                if c3
                    .GetSharedModeEnginePeriod(&wfex_mono, &mut def_p, &mut fund_p, &mut min_p, &mut max_p)
                    .is_ok()
                    && min_p > 0
                    && min_p <= def_p
                {
                    if c3
                        .InitializeSharedAudioStream(
                            AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                            min_p,
                            &wfex_mono,
                            None,
                        )
                        .is_ok()
                    {
                        use_event = true;
                        init_ok = true;
                    }
                }
            }
            if !init_ok {
                // Always grab a fresh IAudioClient if IAudioClient3 init failed (never double-init a poisoned client!).
                client = match activate_mic_device(&selected_dev) {
                    Ok(fresh) => {
                        apply_raw_mode(&fresh);
                        fresh
                    }
                    Err(e) => {
                        if let Ok(mut err) = state.last_error.lock() {
                            if err.is_empty() {
                                *err = format!("Mic re-activate: {e}");
                            }
                        }
                        thread::sleep(Duration::from_millis(500));
                        continue;
                    }
                };
                let f_auto_ev = AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
                let f_auto =
                    AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
                init_ok = match client.Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    f_auto_ev,
                    150_000,
                    0,
                    &wfex_mono,
                    None,
                ) {
                    Ok(()) => {
                        use_event = true;
                        true
                    }
                    Err(_) => match client.Initialize(
                        AUDCLNT_SHAREMODE_SHARED,
                        f_auto,
                        150_000,
                        0,
                        &wfex_mono,
                        None,
                    ) {
                        Ok(()) => true,
                        Err(e1) => match client.GetMixFormat() {
                            Ok(mix_ptr) => {
                                cap_fmt = inspect_wfex(mix_ptr);
                                let res = client.Initialize(
                                    AUDCLNT_SHAREMODE_SHARED,
                                    AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                                    150_000,
                                    0,
                                    mix_ptr,
                                    None,
                                );
                                let res = match res {
                                    Ok(()) => {
                                        use_event = true;
                                        Ok(())
                                    }
                                    Err(_) => client.Initialize(
                                        AUDCLNT_SHAREMODE_SHARED,
                                        0,
                                        150_000,
                                        0,
                                        mix_ptr,
                                        None,
                                    ),
                                };
                                CoTaskMemFree(Some(mix_ptr as *const _));
                                match res {
                                    Ok(()) => true,
                                    Err(e2) => {
                                        let s = format!("{e1}");
                                        if s.contains("0x80070005")
                                            || format!("{e2}").contains("0x80070005")
                                        {
                                            init_err = "Mic blocked by Windows Privacy (0x80070005): enable Settings > Privacy & security > Microphone > Let desktop apps access your microphone".to_string();
                                        } else {
                                            init_err = format!("Mic init failed: {e2}");
                                        }
                                        false
                                    }
                                }
                            }
                            Err(e2) => {
                                init_err = format!("Mic init auto={e1} / GetMixFormat={e2}");
                                false
                            }
                        },
                    },
                };
            }

            if !init_ok {
                // Final fallback: fresh IAudioClient WITHOUT RAW mode for USB/virtual mics that reject RAW APO bypass.
                if let Ok(plain_client) = activate_mic_device(&selected_dev) {
                    if let Ok(mix_ptr) = plain_client.GetMixFormat() {
                        let plain_fmt = inspect_wfex(mix_ptr);
                        let res = match plain_client.Initialize(
                            AUDCLNT_SHAREMODE_SHARED,
                            AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                            150_000,
                            0,
                            mix_ptr,
                            None,
                        ) {
                            Ok(()) => {
                                use_event = true;
                                Ok(())
                            }
                            Err(_) => plain_client.Initialize(
                                AUDCLNT_SHAREMODE_SHARED,
                                0,
                                150_000,
                                0,
                                mix_ptr,
                                None,
                            ),
                        };
                        CoTaskMemFree(Some(mix_ptr as *const _));
                        if res.is_ok() {
                            client = plain_client;
                            cap_fmt = plain_fmt;
                            init_ok = true;
                        }
                    }
                }
            }

            if !init_ok {
                if let Ok(mut err) = state.last_error.lock() {
                    if err.is_empty() {
                        *err = init_err;
                    }
                }
                thread::sleep(Duration::from_millis(500));
                continue;
            }

            let mic_event = if use_event {
                match CreateEventW(None, false, false, None) {
                    Ok(ev) => {
                        if client.SetEventHandle(ev).is_err() {
                            let _ = CloseHandle(ev);
                            use_event = false;
                            HANDLE(std::ptr::null_mut())
                        } else {
                            ev
                        }
                    }
                    Err(_) => {
                        use_event = false;
                        HANDLE(std::ptr::null_mut())
                    }
                }
            } else {
                HANDLE(std::ptr::null_mut())
            };

            let Ok(cap) = client.GetService::<IAudioCaptureClient>() else {
                if use_event {
                    let _ = CloseHandle(mic_event);
                }
                thread::sleep(Duration::from_millis(500));
                continue;
            };
            if let Err(e) = client.Start() {
                if use_event {
                    let _ = CloseHandle(mic_event);
                }
                if let Ok(mut err) = state.last_error.lock() {
                    if err.is_empty() {
                        *err = format!("Mic Start: {e}");
                    }
                }
                thread::sleep(Duration::from_millis(500));
                continue;
            }
            if let Ok(mut err) = state.last_error.lock() {
                if err.starts_with("Mic ") {
                    err.clear();
                }
            }

            fifo.clear();
            let mut conv_stereo = Vec::<f32>::with_capacity(MAX_FRAME_SAMPLES * 2);
            let mut conv_scratch = Vec::<f32>::with_capacity(MAX_FRAME_SAMPLES * 2);

            // Lock-free config_version cache for mic hot path (0 mutex locks/sec steady state!)
            let mut cached_ver = 0u64;
            let mut cached_dev = selected_dev.clone();
            let mut cached_mic_port = bound_port;
            let mut cached_mic_addr: Option<SocketAddr> = None;
            let mut cached_mic_muted = false;
            let mut cached_mic_pct = 100.0f32;
            let mut cached_fec = false;
            let mut cached_frame_ms = 5u32;
            let mut cached_auto_standby = true;
            let mut cached_dtx = true;
            let mut cached_dsp = pulselink_dsp::MicDspConfig::default();
            let mut mic_silent_ms: u32 = 0;
            let mut mic_dtx_keepalive_ms: u32 = 0;
            let mut mic_rs_phase = 0.0f64;
            let mut mic_rs_prev = [0.0f32; 2];
            let mic_poll_timer = HiResTimer::new();
            let mut _mic_qos = QosFlowGuard::attach_udp(&sock, None, QosTraffic::Voice);
            let mut mic_qos_ip: Option<std::net::IpAddr> = None;
            let mut mic_env = 0.0f32;
            let mut mic_db_env = -60.0f32;

            while state.streaming.load(Ordering::Relaxed)
                || state.mic_test_enabled.load(Ordering::Relaxed)
                || state.mic_meter_enabled.load(Ordering::Relaxed)
            {
                // Poll PLKH -> PLKP every mic wake (~1 us non-blocking) so RTT stays sub-ms accurate!
                {
                    let expected_mic_ip = cached_mic_addr.map(|a| a.ip());
                    poll_obs_hello_and_reply_pong(&sock, BUS_MIC, &mut mic_peer, &state, expected_mic_ip);
                    state.obs_mic_active.store(mic_peer.is_some(), Ordering::Relaxed);
                }

                let want_mon = state.mic_test_enabled.load(Ordering::Relaxed);
                if want_mon && monitor.is_none() {
                    monitor = LocalMicMonitor::open();
                } else if !want_mon && monitor.is_some() {
                    monitor = None;
                }

                let cur_ver = state.config_version.load(Ordering::Acquire);
                if cur_ver != cached_ver {
                    cached_ver = cur_ver;
                    let available_mics = state.mics.lock().unwrap().clone();
                    let eff_ip = state.effective_target_ip();
                    let link = state.companion.lock().unwrap().detected_link_type.clone();
                    let obs_wifi = state.obs_peer_is_wifi.load(Ordering::Relaxed);
                    {
                        let c = state.config.lock().unwrap();
                        cached_dev = c.selected_microphone(&available_mics).unwrap_or("").to_string();
                        cached_mic_port = c.mic_port;
                        cached_mic_muted = c.mic_muted;
                        cached_mic_pct = c.mic_volume_pct;
                        cached_fec = c.effective_fec(&link, obs_wifi);
                        cached_frame_ms = c.normalized_frame_ms();
                        cached_auto_standby = c.obs_auto_standby;
                        cached_dtx = c.dtx_silence_skip;
                        cached_dsp = c.mic_dsp.clone();
                    }
                    cached_mic_addr = parse_target_addr(&eff_ip, cached_mic_port);
                    if let Some(ip) = cached_mic_addr.map(|a| a.ip()) {
                        if mic_qos_ip != Some(ip) {
                            mic_qos_ip = Some(ip);
                            _mic_qos = QosFlowGuard::attach_udp(&sock, cached_mic_addr, QosTraffic::Voice);
                        }
                    }
                }
                if cached_dev != selected_dev || cached_mic_port != bound_port {
                    break;
                }
                if !want_mon
                    && !state.mic_meter_enabled.load(Ordering::Relaxed)
                    && !state.is_ui_active()
                    && cached_auto_standby
                    && mic_peer.is_none()
                    && !state.obs_audio_active.load(Ordering::Relaxed)
                {
                    break;
                }

                if use_event {
                    let _ = WaitForSingleObject(mic_event, 15);
                } else {
                    mic_poll_timer.wait_until(Instant::now() + Duration::from_millis(4));
                }

                let mut dev_invalidated = false;
                loop {
                    match cap.GetNextPacketSize() {
                        Ok(n) if n > 0 => {}
                        Ok(_) => break,
                        Err(_) => {
                            dev_invalidated = true;
                            break;
                        }
                    }
                    let mut ptr: *mut u8 = std::ptr::null_mut();
                    let mut num_frames = 0u32;
                    let mut buf_flags = 0u32;
                    if cap
                        .GetBuffer(&mut ptr, &mut num_frames, &mut buf_flags, None, None)
                        .is_err()
                    {
                        dev_invalidated = true;
                        break;
                    }
                    let count = num_frames as usize;
                    if count == 0 {
                        let _ = cap.ReleaseBuffer(num_frames);
                        break;
                    }
                    if (buf_flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32) != 0 || ptr.is_null() {
                        let out_n =
                            if cap_fmt.sample_rate == SAMPLE_RATE || cap_fmt.sample_rate == 0 {
                                count
                            } else {
                                ((count as f64) * (SAMPLE_RATE as f64 / cap_fmt.sample_rate as f64))
                                    .round() as usize
                            };
                        for _ in 0..out_n {
                            fifo.push_back(0.0);
                        }
                    } else if cap_fmt.channels == 1
                        && cap_fmt.sample_rate == SAMPLE_RATE
                        && cap_fmt.is_float
                        && cap_fmt.bits_per_sample == 32
                    {
                        let slice = std::slice::from_raw_parts(ptr as *const f32, count);
                        fifo.extend(slice.iter().copied());
                    } else {
                        convert_to_48k_stereo_stateful(
                            ptr,
                            count,
                            &cap_fmt,
                            &mut conv_scratch,
                            &mut conv_stereo,
                            &mut mic_rs_phase,
                            &mut mic_rs_prev,
                        );
                        for pair in conv_stereo.chunks_exact(2) {
                            fifo.push_back(0.5 * (pair[0] + pair[1]));
                        }
                    }
                    // Tight 30 ms mic FIFO cap (trims to 10 ms) — prevents 40-80 ms burst buildup!
                    let max_fifo = (SAMPLE_RATE as usize * 30) / 1000;
                    if fifo.len() > max_fifo {
                        let excess = fifo.len() - ((SAMPLE_RATE as usize * 10) / 1000);
                        fifo.drain(..excess);
                    }
                    let _ = cap.ReleaseBuffer(num_frames);
                }
                if dev_invalidated {
                    thread::sleep(Duration::from_millis(300));
                    break;
                }

                let bus_gain = fader_pct_to_gain(cached_mic_pct);
                let ptt_down = is_vk_down(cached_dsp.ptt_vk);
                let ptm_down = is_vk_down(cached_dsp.ptm_vk);
                let eff_muted_for_cue = cached_mic_muted || state.mic_muted_atomic.load(Ordering::Acquire);
                if cached_dsp.input_mode == MicInputMode::PushToTalk && !eff_muted_for_cue {
                    if ptt_down && !prev_ptt_down {
                        state.trigger_cue(CueKind::PttDown);
                    } else if !ptt_down && prev_ptt_down {
                        state.trigger_cue(CueKind::PttUp);
                    }
                }
                prev_ptt_down = ptt_down;
                let is_streaming_now = state.streaming.load(Ordering::Relaxed);

                let frame_samples = ((SAMPLE_RATE as usize) * (cached_frame_ms as usize)) / 1000;
                while fifo.len() >= frame_samples {
                    let f_slice = &mut frame[..frame_samples];
                    for slot in f_slice.iter_mut() {
                        *slot = fifo.pop_front().unwrap_or(0.0);
                    }
                    let effective_mic_muted = cached_mic_muted || state.mic_muted_atomic.load(Ordering::Acquire);
                    let telem = dsp.process_frame(
                        f_slice,
                        &cached_dsp,
                        bus_gain,
                        effective_mic_muted,
                        ptt_down,
                        ptm_down,
                    );
                    let env_rel = (-(cached_frame_ms as f32) / 65.0).exp();
                    if effective_mic_muted {
                        mic_env = 0.0;
                        mic_db_env = -60.0;
                    } else {
                        mic_env = telem.output_peak.max(mic_env * env_rel);
                        mic_db_env = telem
                            .input_db
                            .max(mic_db_env - (cached_frame_ms as f32) * 0.12)
                            .clamp(-60.0, 12.0);
                    }
                    SharedState::set_f32(&state.mic_input_db_bits, mic_db_env);
                    SharedState::set_f32(&state.mic_peak_bits, if mic_env < 1e-4 { 0.0 } else { mic_env });
                    SharedState::set_f32(&state.mic_comp_gr_bits, telem.comp_gr_db);
                    state
                        .mic_gate_open
                        .store(telem.gate_open, Ordering::Relaxed);

                    if let Some(ref mon) = monitor {
                        mon.write_mono_as_stereo(f_slice);
                    }

                    if is_streaming_now {
                        if telem.output_peak > 1e-4 {
                            mic_silent_ms = 0;
                            mic_dtx_keepalive_ms = 0;
                        } else {
                            mic_silent_ms = mic_silent_ms.saturating_add(cached_frame_ms);
                        }

                        if cached_dtx && mic_silent_ms >= 2000 {
                            mic_dtx_keepalive_ms =
                                mic_dtx_keepalive_ms.saturating_add(cached_frame_ms);
                            if mic_dtx_keepalive_ms >= 500 {
                                mic_dtx_keepalive_ms = 0;
                                let dtx = encode_dtx_keepalive(BUS_MIC, 1, seq);
                                let _ =
                                    send_bus_packet_cached(&state, &sock, &dtx, cached_mic_addr, mic_peer);
                                seq = seq.wrapping_add(1);
                                prev_payload.clear();
                            }
                        } else {
                            encode_pcm_packet(BUS_MIC, 1, seq, f_slice, &mut pkt_buf);
                            if send_bus_packet_cached(&state, &sock, &pkt_buf, cached_mic_addr, mic_peer) {
                                state.mic_packets_sent.fetch_add(1, Ordering::Relaxed);
                            }
                            if cached_fec {
                                if (seq & 1) == 0 {
                                    prev_payload.clear();
                                    prev_payload.extend_from_slice(&pkt_buf[HEADER_SIZE..]);
                                } else if !prev_payload.is_empty()
                                    && prev_payload.len() == pkt_buf.len() - HEADER_SIZE
                                {
                                    encode_xor_parity(
                                        BUS_MIC,
                                        1,
                                        seq,
                                        &prev_payload,
                                        &pkt_buf[HEADER_SIZE..],
                                        &mut fec_buf,
                                    );
                                    let _ = send_bus_packet_cached(&state, 
                                        &sock,
                                        &fec_buf,
                                        cached_mic_addr,
                                        mic_peer,
                                    );
                                }
                            }
                            seq = seq.wrapping_add(1);
                        }
                    }
                }
            }

            let _ = client.Stop();
            state.mic_gate_open.store(false, Ordering::Relaxed);
            SharedState::set_f32(&state.mic_peak_bits, 0.0);
            SharedState::set_f32(&state.mic_input_db_bits, -60.0);
            SharedState::set_f32(&state.mic_comp_gr_bits, 0.0);
            if use_event {
                let _ = CloseHandle(mic_event);
            }
        }
    }
}
