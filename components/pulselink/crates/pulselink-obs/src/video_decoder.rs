//! Real Windows Media Foundation Hardware/Software H.264 & HEVC Video Decoder for OBS.
//!
//! v3.4.0 Hardware-First Zero-Stutter Upgrades:
//! - Creates a D3D11 device + `IMFDXGIDeviceManager` and sends `MFT_MESSAGE_SET_D3D_MANAGER`
//!   so `MSH264DecoderMFT` (sync DXVA2/D3D11VA) and vendor Async HW MFTs (Intel QSV / NVDEC / AMF)
//!   actually decode on the GPU instead of falling back to pure CPU software decode!
//! - Supports BOTH sync HW MFTs and `MFT_ENUM_FLAG_ASYNCMFT` (with `MF_TRANSFORM_ASYNC_UNLOCK=1`
//!   + `IMFMediaEventGenerator` + high-res 500 us wait timer, zero coarse 15.6 ms sleeps).
//! - Reads output buffer via `GetBufferByIndex(0)` (avoiding `ConvertToContiguousBuffer` 12.4 MB copy).
//! - Supports `IMFDXGIBuffer` GPU surface -> reusable staging texture readback + `IMF2DBuffer::Lock2D`.
//! - Fast-path full-plane `memcpy` when `pitch == display_w` (eliminating 3,240 row loops at 4K).
//! - Counts `drain_dropped` so telemetry reports decoder backlog honestly.

use std::time::{Duration, Instant};
use windows::core::Interface;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread, ID3D11Texture2D,
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_VIDEO_SUPPORT,
    D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING,
};
use windows::Win32::Media::MediaFoundation::{
    ICodecAPI, IMF2DBuffer, IMFActivate, IMFDXGIBuffer, IMFDXGIDeviceManager, IMFMediaBuffer,
    IMFMediaEventGenerator, IMFMediaType, IMFSample, IMFTransform, CODECAPI_AVLowLatencyMode,
    MFCreateDXGIDeviceManager,
    MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample, MFMediaType_Video, MFShutdown,
    MFStartup, MFTEnumEx, MFVideoFormat_H264, MFVideoFormat_HEVC, MFVideoFormat_NV12,
    MFVideoInterlace_Progressive, MEError, METransformHaveOutput, METransformNeedInput,
    MFT_CATEGORY_VIDEO_DECODER, MFT_ENUM_FLAG_ASYNCMFT, MFT_ENUM_FLAG_HARDWARE,
    MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT, MFT_MESSAGE_COMMAND_FLUSH,
    MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_START_OF_STREAM,
    MFT_MESSAGE_SET_D3D_MANAGER, MFT_OUTPUT_DATA_BUFFER, MFT_OUTPUT_STREAM_INFO,
    MFT_REGISTER_TYPE_INFO, MF_EVENT_FLAG_NO_WAIT, MF_E_NO_EVENTS_AVAILABLE, MF_E_NOTACCEPTING,
    MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE, MF_LOW_LATENCY,
    MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE,
    MF_MT_MAJOR_TYPE, MF_MT_MINIMUM_DISPLAY_APERTURE, MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE,
    MF_TRANSFORM_ASYNC_UNLOCK, MF_VERSION,
};
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, SetWaitableTimer, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
};

const MAX_DECODER_INPUT_TOKENS: u32 = 8;

#[inline]
fn decoder_should_break_on_no_events(
    got_buf: bool,
    fed: bool,
    skip_copy: bool,
    need_input_tokens: u32,
) -> bool {
    got_buf || (fed && (skip_copy || need_input_tokens > 0))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoCodec {
    H264,
    Hevc,
}

#[inline]
fn unpack_u32_pair(v: u64) -> (usize, usize) {
    (((v >> 32) & 0xFFFF_FFFF) as usize, (v & 0xFFFF_FFFF) as usize)
}

#[inline]
fn pack_u32_pair(hi: u32, lo: u32) -> u64 {
    ((hi as u64) << 32) | (lo as u64)
}

/// Fast 2x2-block integer BT.709 limited-range NV12 -> RGBA conversion (for fallback/tests).
pub fn nv12_to_rgba(nv12: &[u8], w: usize, h: usize, stride: usize, rgba: &mut Vec<u8>) {
    nv12_planes_to_rgba(nv12, &nv12[stride.saturating_mul(h).min(nv12.len())..], w, h, stride, rgba);
}

pub fn nv12_planes_to_rgba(
    y_plane: &[u8],
    uv_plane: &[u8],
    w: usize,
    h: usize,
    stride: usize,
    rgba: &mut Vec<u8>,
) {
    let needed = w.saturating_mul(h).saturating_mul(4);
    if rgba.len() < needed {
        rgba.resize(needed, 255);
    }
    if y_plane.len() < stride.saturating_mul(h) || uv_plane.len() < stride.saturating_mul(h / 2) {
        return;
    }
    #[inline(always)]
    fn put_px(dst: &mut [u8], idx: usize, y_val: u8, r_off: i32, g_off: i32, b_off: i32) {
        let cy = 298 * (y_val as i32 - 16) + 128;
        dst[idx] = ((cy + r_off) >> 8).clamp(0, 255) as u8;
        dst[idx + 1] = ((cy + g_off) >> 8).clamp(0, 255) as u8;
        dst[idx + 2] = ((cy + b_off) >> 8).clamp(0, 255) as u8;
        dst[idx + 3] = 255;
    }
    let row_bytes = w * 4;
    let h_even = h & !1;
    let w_even = w & !1;
    for y in (0..h_even).step_by(2) {
        let y_row0 = y * stride;
        let y_row1 = y_row0 + stride;
        let uv_row = (y >> 1) * stride;
        let out0 = y * row_bytes;
        let out1 = out0 + row_bytes;
        for x in (0..w_even).step_by(2) {
            let cu = uv_plane[uv_row + x] as i32 - 128;
            let cv = uv_plane[uv_row + x + 1] as i32 - 128;
            let r_off = 459 * cv;
            let g_off = -55 * cu - 136 * cv;
            let b_off = 541 * cu;
            let ox0 = out0 + x * 4;
            let ox1 = out1 + x * 4;
            put_px(rgba, ox0, y_plane[y_row0 + x], r_off, g_off, b_off);
            put_px(rgba, ox0 + 4, y_plane[y_row0 + x + 1], r_off, g_off, b_off);
            put_px(rgba, ox1, y_plane[y_row1 + x], r_off, g_off, b_off);
            put_px(rgba, ox1 + 4, y_plane[y_row1 + x + 1], r_off, g_off, b_off);
        }
        if w_even < w {
            let cu = uv_plane[uv_row + (w_even & !1)] as i32 - 128;
            let cv = uv_plane[uv_row + (w_even & !1) + 1] as i32 - 128;
            let (r_off, g_off, b_off) = (459 * cv, -55 * cu - 136 * cv, 541 * cu);
            put_px(rgba, out0 + w_even * 4, y_plane[y_row0 + w_even], r_off, g_off, b_off);
            put_px(rgba, out1 + w_even * 4, y_plane[y_row1 + w_even], r_off, g_off, b_off);
        }
    }
    if h_even < h {
        let y_row = h_even * stride;
        let uv_row = (h_even >> 1) * stride;
        let out = h_even * row_bytes;
        for x in 0..w {
            let uv_idx = uv_row + (x & !1);
            let cu = uv_plane[uv_idx] as i32 - 128;
            let cv = uv_plane[uv_idx + 1] as i32 - 128;
            put_px(rgba, out + x * 4, y_plane[y_row + x], 459 * cv, -55 * cu - 136 * cv, 541 * cu);
        }
    }
}

/// Extract display dimensions (aperture), coded dimensions, and default stride (signed).
unsafe fn read_nv12_geometry(mt: &IMFMediaType, fallback_w: usize, fallback_h: usize) -> (usize, usize, usize, usize, bool) {
    let (cw, ch) = mt
        .GetUINT64(&MF_MT_FRAME_SIZE)
        .map(unpack_u32_pair)
        .unwrap_or((fallback_w, fallback_h));
    let coded_w = if cw > 0 { cw } else { fallback_w };
    let coded_h = if ch > 0 { ch } else { fallback_h };

    let mut disp_w = coded_w;
    let mut disp_h = coded_h;
    let mut area_buf = [0u8; 16];
    if mt.GetBlob(&MF_MT_MINIMUM_DISPLAY_APERTURE, &mut area_buf, None).is_ok() {
        let aw = i32::from_le_bytes([area_buf[8], area_buf[9], area_buf[10], area_buf[11]]);
        let ah = i32::from_le_bytes([area_buf[12], area_buf[13], area_buf[14], area_buf[15]]);
        if aw > 0 && ah > 0 && (aw as usize) <= coded_w && (ah as usize) <= coded_h {
            disp_w = aw as usize;
            disp_h = ah as usize;
        }
    }
    let raw_stride = mt.GetUINT32(&MF_MT_DEFAULT_STRIDE).ok().map(|v| v as i32);
    let bottom_up = raw_stride.map(|s| s < 0).unwrap_or(false);
    let stride = raw_stride
        .map(|raw| raw.unsigned_abs() as usize)
        .filter(|&s| s >= coded_w)
        .unwrap_or(coded_w);
    (disp_w, disp_h, coded_h, stride, bottom_up)
}

unsafe fn create_d3d11_for_decode(
    obs_adapter: Option<&windows::Win32::Graphics::Dxgi::IDXGIAdapter1>,
) -> Option<(ID3D11Device, ID3D11DeviceContext, IMFDXGIDeviceManager)> {
    let flags = D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT;
    let levels = [D3D_FEATURE_LEVEL_11_0];
    let mut dev = None;
    let mut ctx = None;
    let hr = if let Some(ad) = obs_adapter {
        D3D11CreateDevice(
            ad,
            windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN,
            None,
            flags,
            Some(&levels),
            D3D11_SDK_VERSION,
            Some(&mut dev),
            None,
            Some(&mut ctx),
        )
    } else {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            None,
            flags,
            Some(&levels),
            D3D11_SDK_VERSION,
            Some(&mut dev),
            None,
            Some(&mut ctx),
        )
    };
    hr.ok()?;
    let dev = dev?;
    let ctx = ctx?;
    if let Ok(mt) = dev.cast::<ID3D11Multithread>() {
        let _ = mt.SetMultithreadProtected(true);
    }
    let mut token = 0u32;
    let mut mgr = None;
    MFCreateDXGIDeviceManager(&mut token, &mut mgr).ok()?;
    let mgr = mgr?;
    mgr.ResetDevice(&dev, token).ok()?;
    Some((dev, ctx, mgr))
}

struct DecHiResTimer(Option<HANDLE>);
impl DecHiResTimer {
    fn new() -> Self {
        let h = unsafe {
            CreateWaitableTimerExW(None, None, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, 0x001F_0003).ok()
        };
        Self(h)
    }
    #[inline]
    fn wait_us(&self, us: u64) {
        if let Some(h) = self.0 {
            let due_100ns = -((us as i64).saturating_mul(10).max(1));
            unsafe {
                if SetWaitableTimer(h, &due_100ns, 0, None, None, false).is_ok() {
                    let _ = WaitForSingleObject(h, 20);
                    return;
                }
            }
        }
        std::thread::yield_now();
    }
}
impl Drop for DecHiResTimer {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            unsafe {
                let _ = CloseHandle(h);
            }
        }
    }
}

struct MfComGuard {
    mf_started: bool,
    com_inited: bool,
}

impl Drop for MfComGuard {
    fn drop(&mut self) {
        unsafe {
            if self.mf_started {
                let _ = MFShutdown();
            }
            if self.com_inited {
                CoUninitialize();
            }
        }
    }
}

#[inline]
unsafe fn copy_nv12_plane(src: *const u8, src_pitch: usize, dst: &mut [u8], dst_w: usize, rows: usize, bottom_up: bool) {
    if !bottom_up && src_pitch == dst_w {
        std::ptr::copy_nonoverlapping(src, dst.as_mut_ptr(), dst_w * rows);
    } else {
        for row in 0..rows {
            let sr = if bottom_up { rows - 1 - row } else { row };
            std::ptr::copy_nonoverlapping(src.add(sr * src_pitch), dst.as_mut_ptr().add(row * dst_w), dst_w);
        }
    }
}

unsafe fn enum_first_mft(
    subtype: &windows::core::GUID,
    flags: windows::Win32::Media::MediaFoundation::MFT_ENUM_FLAG,
) -> Option<IMFTransform> {
    let in_info = MFT_REGISTER_TYPE_INFO {
        guidMajorType: MFMediaType_Video,
        guidSubtype: *subtype,
    };
    let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
    let mut count: u32 = 0;
    let hr = MFTEnumEx(
        MFT_CATEGORY_VIDEO_DECODER,
        flags,
        Some(&in_info),
        None,
        &mut activates,
        &mut count,
    );
    if hr.is_err() || activates.is_null() || count == 0 {
        if !activates.is_null() {
            CoTaskMemFree(Some(activates as *const _));
        }
        return None;
    }
    let slice = std::slice::from_raw_parts_mut(activates, count as usize);
    let mut chosen = None;
    for act_opt in slice.iter_mut() {
        if let Some(act) = act_opt.take() {
            if chosen.is_none() {
                if let Ok(mft) = act.ActivateObject::<IMFTransform>() {
                    chosen = Some(mft);
                }
            }
        }
    }
    CoTaskMemFree(Some(activates as *const _));
    chosen
}

pub struct MfVideoDecoder {
    mft: IMFTransform,
    event_gen: Option<IMFMediaEventGenerator>,
    d3d_device: Option<ID3D11Device>,
    d3d_context: Option<ID3D11DeviceContext>,
    _dxgi_mgr: Option<IMFDXGIDeviceManager>,
    staging_tex: Option<ID3D11Texture2D>,
    staging_desc: (u32, u32, u32),
    pub codec: VideoCodec,
    pub display_width: usize,
    pub display_height: usize,
    pub is_hardware: bool,
    pub drain_dropped: u64,
    req_width: usize,
    req_height: usize,
    coded_height: usize,
    stride: usize,
    bottom_up: bool,
    out_buf_size: u32,
    out_provides_samples: bool,
    need_input_tokens: u32,
    in_sample: Option<IMFSample>,
    in_buf: Option<IMFMediaBuffer>,
    in_buf_cap: u32,
    out_sample: Option<IMFSample>,
    out_buf: Option<IMFMediaBuffer>,
    out_buf_cap: u32,
    frame_idx: u64,
    fps_hint: u32,
    wait_timer: DecHiResTimer,
    // Must stay LAST so all MF/COM/D3D interfaces release BEFORE `MFShutdown()` / `CoUninitialize()`!
    _teardown: MfComGuard,
}

/// Probe HEVC hardware decode on OBS's actual DXGI adapter (never permanently caches a transient
/// failure; retries after 30 s if false, caches true permanently) and returns an explicit reason.
pub fn hevc_decode_probe_on_adapter(
    obs_adapter: Option<&windows::Win32::Graphics::Dxgi::IDXGIAdapter1>,
) -> (bool, String) {
    use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
    static STATE: AtomicU8 = AtomicU8::new(0); // 0=unknown, 1=ok, 2=failed
    static LAST_FAIL_MS: AtomicU64 = AtomicU64::new(0);
    static LAST_REASON: std::sync::OnceLock<std::sync::Mutex<String>> = std::sync::OnceLock::new();
    let reason_slot = LAST_REASON.get_or_init(|| std::sync::Mutex::new(String::new()));
    let now_ms = crate::telemetry::uptime_ms();
    match STATE.load(Ordering::Acquire) {
        1 => return (true, String::new()),
        2 if now_ms.saturating_sub(LAST_FAIL_MS.load(Ordering::Relaxed)) < 30_000 => {
            let r = reason_slot.lock().map(|g| g.clone()).unwrap_or_default();
            return (false, r);
        }
        _ => {}
    }
    let (ok, reason) = unsafe {
        match create_d3d11_for_decode(obs_adapter) {
            Some((dev, _, _)) => {
                if !crate::d3d11_zerocopy::probe_hevc_dxva_on_device(&dev) {
                    (false, "dxva_hevc_main_missing".to_string())
                } else {
                    match MfVideoDecoder::open_with_adapter(VideoCodec::Hevc, 1920, 1080, 60, obs_adapter) {
                        Ok(_) => (true, String::new()),
                        Err(e) => (false, format!("hevc_mft_open_failed: {e}")),
                    }
                }
            }
            None => (false, "d3d11_decode_device_failed".to_string()),
        }
    };
    if ok {
        if let Ok(mut g) = reason_slot.lock() {
            g.clear();
        }
        STATE.store(1, Ordering::Release);
    } else {
        if let Ok(mut g) = reason_slot.lock() {
            *g = reason.clone();
        }
        LAST_FAIL_MS.store(now_ms.max(1), Ordering::Relaxed);
        STATE.store(2, Ordering::Release);
    }
    (ok, reason)
}

/// Fast lazy check whether this PC supports HEVC hardware decode (DXVA probe first, then MF check).
pub fn hevc_decode_supported() -> bool {
    hevc_decode_probe_on_adapter(None).0
}

/// Zero-readback GPU frame returned directly from `IMFDXGIBuffer` (for `D3D11ZeroCopy`).
pub struct D3D11DecodedFrame {
    pub tex: ID3D11Texture2D,
    pub subresource_idx: u32,
    pub width: u32,
    pub height: u32,
}

pub enum DecodeD3dResult {
    Gpu(D3D11DecodedFrame),
    CpuNv12(usize, usize),
    None,
}

impl MfVideoDecoder {
    pub fn open(codec: VideoCodec, width: u32, height: u32) -> Result<Self, String> {
        Self::open_with_fps(codec, width, height, 60)
    }

    pub fn open_with_fps(codec: VideoCodec, width: u32, height: u32, fps: u32) -> Result<Self, String> {
        Self::open_with_adapter(codec, width, height, fps, None)
    }

    pub fn open_with_adapter(
        codec: VideoCodec,
        width: u32,
        height: u32,
        fps: u32,
        obs_adapter: Option<&windows::Win32::Graphics::Dxgi::IDXGIAdapter1>,
    ) -> Result<Self, String> {
        let w = (width & !1).max(16);
        let h = (height & !1).max(16);
        let fps_hint = fps.clamp(1, 240);
        let subtype = match codec {
            VideoCodec::H264 => MFVideoFormat_H264,
            VideoCodec::Hevc => MFVideoFormat_HEVC,
        };
        unsafe {
            let com_hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let com_inited = com_hr.is_ok();
            if let Err(e) = MFStartup(MF_VERSION, 0) {
                if com_inited {
                    CoUninitialize();
                }
                return Err(format!("MFStartup: {e}"));
            }

            let d3d_triple = create_d3d11_for_decode(obs_adapter);
            // Order:
            // 1. Vendor HW Sync MFT
            // 2. Vendor HW Async MFT (QSV / NVDEC / AMF lowest-latency D3D11VA)
            // 3. Microsoft Sync MFT (DXVA/D3D11VA accelerated when bound to IMFDXGIDeviceManager)
            let mut candidates: Vec<(IMFTransform, bool)> = Vec::with_capacity(3);
            if let Some(m) = enum_first_mft(&subtype, MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER) {
                candidates.push((m, false));
            }
            if let Some(m) = enum_first_mft(&subtype, MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_ASYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER) {
                candidates.push((m, true));
            }
            if let Some(m) = enum_first_mft(&subtype, MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER) {
                candidates.push((m, false));
            }

            let mut last_err = format!("No {codec:?} decoder MFT found");
            for (mft, is_async) in candidates {
                let d3d_mgr = d3d_triple.as_ref().map(|(_, _, m)| m.clone());
                let res = Self::configure_mft(&mft, &subtype, w, h, fps_hint, is_async, d3d_mgr.as_ref());
                match res {
                    Ok((out_buf_size, out_provides_samples, dw, dh, ch, stride, bottom_up, d3d_bound)) => {
                        let event_gen = if is_async { mft.cast::<IMFMediaEventGenerator>().ok() } else { None };
                        let (d3d_device, d3d_context, dxgi_mgr) = if d3d_bound {
                            if let Some((d, c, m)) = d3d_triple.as_ref() {
                                (Some(d.clone()), Some(c.clone()), Some(m.clone()))
                            } else {
                                (None, None, None)
                            }
                        } else {
                            (None, None, None)
                        };
                        return Ok(Self {
                            mft,
                            event_gen,
                            d3d_device,
                            d3d_context,
                            _dxgi_mgr: dxgi_mgr,
                            staging_tex: None,
                            staging_desc: (0, 0, 0),
                            codec,
                            display_width: dw,
                            display_height: dh,
                            is_hardware: d3d_bound,
                            drain_dropped: 0,
                            req_width: w as usize,
                            req_height: h as usize,
                            coded_height: ch,
                            stride,
                            bottom_up,
                            out_buf_size,
                            out_provides_samples,
                            need_input_tokens: 0,
                            in_sample: None,
                            in_buf: None,
                            in_buf_cap: 0,
                            out_sample: None,
                            out_buf: None,
                            out_buf_cap: 0,
                            frame_idx: 0,
                            fps_hint,
                            wait_timer: DecHiResTimer::new(),
                            _teardown: MfComGuard { mf_started: true, com_inited },
                        });
                    }
                    Err(e) => {
                        last_err = e;
                        drop(mft);
                    }
                }
            }
            drop(d3d_triple);
            let _ = MFShutdown();
            if com_inited {
                CoUninitialize();
            }
            Err(last_err)
        }
    }

    unsafe fn configure_mft(
        mft: &IMFTransform,
        subtype: &windows::core::GUID,
        w: u32,
        h: u32,
        fps_hint: u32,
        is_async: bool,
        d3d_mgr: Option<&IMFDXGIDeviceManager>,
    ) -> Result<(u32, bool, usize, usize, usize, usize, bool, bool), String> {
        if let Ok(attrs) = mft.GetAttributes() {
            if is_async {
                let _ = attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
            }
            let _ = attrs.SetUINT32(&MF_LOW_LATENCY, 1);
        }
        // Enable ICodecAPI low-latency mode BEFORE SetInputType so vendor HW MFTs disable DPB reorder queues.
        if let Ok(api) = mft.cast::<ICodecAPI>() {
            let _ = api.SetValue(&CODECAPI_AVLowLatencyMode, &windows::core::VARIANT::from(true));
        }
        let mut d3d_bound = false;
        if let Some(mgr) = d3d_mgr {
            if mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, mgr.as_raw() as usize).is_ok() {
                d3d_bound = true;
            }
        }
        let in_type: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
        in_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
        in_type.SetGUID(&MF_MT_SUBTYPE, subtype).map_err(|e| e.to_string())?;
        in_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
        in_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps_hint, 1)).map_err(|e| e.to_string())?;
        in_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1)).map_err(|e| e.to_string())?;
        in_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
        mft.SetInputType(0, &in_type, 0).map_err(|e| format!("SetInputType: {e}"))?;
        if let Ok(api) = mft.cast::<ICodecAPI>() {
            let _ = api.SetValue(&CODECAPI_AVLowLatencyMode, &windows::core::VARIANT::from(true));
        }

        let mut geom = (w as usize, h as usize, h as usize, w as usize, false);
        let mut nv12_set = false;
        for i in 0..16u32 {
            let Ok(avail) = mft.GetOutputAvailableType(0, i) else { break };
            if avail.GetGUID(&MF_MT_SUBTYPE).ok() == Some(MFVideoFormat_NV12) {
                if mft.SetOutputType(0, &avail, 0).is_ok() {
                    let cur = mft.GetOutputCurrentType(0).unwrap_or(avail);
                    geom = read_nv12_geometry(&cur, w as usize, h as usize);
                    nv12_set = true;
                    break;
                }
            }
        }
        if !nv12_set {
            return Err("Decoder does not offer NV12 output".into());
        }
        let info: MFT_OUTPUT_STREAM_INFO = mft.GetOutputStreamInfo(0).unwrap_or_default();
        let provides = (info.dwFlags & 0x100) != 0;
        let buf_size = info.cbSize.max((geom.3 * geom.2 * 3 / 2) as u32);
        let _ = mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
        let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
        let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
        Ok((buf_size, provides, geom.0, geom.1, geom.2, geom.3, geom.4, d3d_bound))
    }

    pub fn matches(&self, codec: VideoCodec, width: u32, height: u32) -> bool {
        let w = (width & !1).max(16) as usize;
        let h = (height & !1).max(16) as usize;
        self.codec == codec
            && ((self.req_width == w && self.req_height == h)
                || (self.display_width == w && self.display_height == h))
    }

    pub fn flush(&mut self) {
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
            self.need_input_tokens = 0;
        }
    }

    unsafe fn copy_buf_to_nv12(&mut self, buf: &IMFMediaBuffer, y_out: &mut Vec<u8>, uv_out: &mut Vec<u8>) -> bool {
        let dw = self.display_width & !1;
        let dh = self.display_height & !1;
        let uv_h = dh / 2;
        y_out.resize(dw * dh, 0);
        uv_out.resize(dw * uv_h, 0);

        // 1. Prefer IMF2DBuffer::Lock2D (exact hardware pitch, zero contiguous memcpy!).
        if let Ok(buf2d) = buf.cast::<IMF2DBuffer>() {
            let mut scan0: *mut u8 = std::ptr::null_mut();
            let mut pitch: i32 = 0;
            if buf2d.Lock2D(&mut scan0, &mut pitch).is_ok() {
                if !scan0.is_null() && pitch > 0 && (pitch as usize) >= dw {
                    let p = pitch as usize;
                    copy_nv12_plane(scan0, p, y_out, dw, dh, false);
                    copy_nv12_plane(scan0.add(self.coded_height * p), p, uv_out, dw, uv_h, false);
                    let _ = buf2d.Unlock2D();
                    return true;
                }
                let _ = buf2d.Unlock2D();
            }
        }

        // 2. DXGI GPU texture buffer (D3D11VA hardware decode!) -> reusable staging texture readback.
        if let (Some(dev), Some(ctx)) = (self.d3d_device.clone(), self.d3d_context.clone()) {
            if let Ok(dxgi_buf) = buf.cast::<IMFDXGIBuffer>() {
                let mut raw_tex: *mut std::ffi::c_void = std::ptr::null_mut();
                if dxgi_buf.GetResource(&ID3D11Texture2D::IID, &mut raw_tex).is_ok() && !raw_tex.is_null() {
                    let tex = ID3D11Texture2D::from_raw(raw_tex);
                    let sub_idx = dxgi_buf.GetSubresourceIndex().unwrap_or(0);
                    let mut desc = D3D11_TEXTURE2D_DESC::default();
                    tex.GetDesc(&mut desc);
                    let key = (desc.Width, desc.Height, desc.Format.0 as u32);
                    if self.staging_tex.is_none() || self.staging_desc != key {
                        let st_desc = D3D11_TEXTURE2D_DESC {
                            Width: desc.Width,
                            Height: desc.Height,
                            MipLevels: 1,
                            ArraySize: 1,
                            Format: desc.Format,
                            SampleDesc: desc.SampleDesc,
                            Usage: D3D11_USAGE_STAGING,
                            BindFlags: 0,
                            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                            MiscFlags: 0,
                        };
                        let mut st = None;
                        if dev.CreateTexture2D(&st_desc, None, Some(&mut st)).is_ok() {
                            self.staging_tex = st;
                            self.staging_desc = key;
                        }
                    }
                    if let Some(ref st) = self.staging_tex {
                        ctx.CopySubresourceRegion(st, 0, 0, 0, 0, &tex, sub_idx, None);
                        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                        if ctx.Map(st, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).is_ok() {
                            let p = mapped.RowPitch as usize;
                            let base = mapped.pData as *const u8;
                            if !base.is_null() && p >= dw && (desc.Height as usize) >= dh {
                                let ch = desc.Height as usize;
                                copy_nv12_plane(base, p, y_out, dw, dh, false);
                                copy_nv12_plane(base.add(ch * p), p, uv_out, dw, uv_h, false);
                                ctx.Unmap(st, 0);
                                return true;
                            }
                            ctx.Unmap(st, 0);
                        }
                    }
                }
            }
        }

        // 3. Linear Lock() fallback with full-plane memcpy fast path.
        let mut p: *mut u8 = std::ptr::null_mut();
        let mut cur_len: u32 = 0;
        if buf.Lock(&mut p, None, Some(&mut cur_len)).is_ok() {
            let s = self.stride.max(dw);
            let uv_off = s.saturating_mul(self.coded_height);
            if !p.is_null() && (cur_len as usize) >= uv_off + s.saturating_mul(uv_h) {
                copy_nv12_plane(p, s, y_out, dw, dh, self.bottom_up);
                copy_nv12_plane(p.add(uv_off), s, uv_out, dw, uv_h, self.bottom_up);
                let _ = buf.Unlock();
                return true;
            }
            let _ = buf.Unlock();
        }
        false
    }

    pub fn decode_annexb_nv12(
        &mut self,
        nal: &[u8],
        y_out: &mut Vec<u8>,
        uv_out: &mut Vec<u8>,
    ) -> Result<Option<(usize, usize)>, String> {
        self.decode_annexb_nv12_ex(nal, y_out, uv_out, false)
    }

    pub fn d3d_pair(&self) -> Option<(ID3D11Device, ID3D11DeviceContext)> {
        Some((self.d3d_device.clone()?, self.d3d_context.clone()?))
    }

    /// Decode returning raw `IMFDXGIBuffer` GPU texture directly (0 CPU copies!) when available,
    /// falling back to CPU NV12 planes only for non-DXGI software MFT outputs.
    pub fn decode_annexb_d3d11_or_nv12(
        &mut self,
        nal: &[u8],
        is_keyframe: bool,
        skip_output: bool,
        y_out: &mut Vec<u8>,
        uv_out: &mut Vec<u8>,
    ) -> Result<DecodeD3dResult, String> {
        if nal.is_empty() {
            return Ok(DecodeD3dResult::None);
        }
        unsafe {
            let Some(buf) = self.feed_and_pull_buf(nal, is_keyframe, skip_output)? else {
                return Ok(DecodeD3dResult::None);
            };
            if skip_output {
                return Ok(DecodeD3dResult::None);
            }
            if let Ok(dxgi_buf) = buf.cast::<IMFDXGIBuffer>() {
                let mut raw_tex: *mut std::ffi::c_void = std::ptr::null_mut();
                if dxgi_buf.GetResource(&ID3D11Texture2D::IID, &mut raw_tex).is_ok()
                    && !raw_tex.is_null()
                {
                    let tex = ID3D11Texture2D::from_raw(raw_tex);
                    let subresource_idx = dxgi_buf.GetSubresourceIndex().unwrap_or(0);
                    let dw = (self.display_width & !1) as u32;
                    let dh = (self.display_height & !1) as u32;
                    return Ok(DecodeD3dResult::Gpu(D3D11DecodedFrame {
                        tex,
                        subresource_idx,
                        width: dw,
                        height: dh,
                    }));
                }
            }
            if self.copy_buf_to_nv12(&buf, y_out, uv_out) {
                Ok(DecodeD3dResult::CpuNv12(self.display_width & !1, self.display_height & !1))
            } else {
                Ok(DecodeD3dResult::None)
            }
        }
    }

    pub fn decode_annexb_nv12_ex(
        &mut self,
        nal: &[u8],
        y_out: &mut Vec<u8>,
        uv_out: &mut Vec<u8>,
        skip_copy: bool,
    ) -> Result<Option<(usize, usize)>, String> {
        if nal.is_empty() {
            return Ok(None);
        }
        unsafe {
            let Some(buf) = self.feed_and_pull_buf(nal, false, skip_copy)? else {
                return Ok(None);
            };
            if skip_copy {
                let dw = self.display_width & !1;
                let dh = self.display_height & !1;
                return Ok(Some((dw, dh)));
            }
            if self.copy_buf_to_nv12(&buf, y_out, uv_out) {
                let dw = self.display_width & !1;
                let dh = self.display_height & !1;
                Ok(Some((dw, dh)))
            } else {
                Ok(None)
            }
        }
    }

    unsafe fn feed_and_pull_buf(
        &mut self,
        nal: &[u8],
        is_keyframe: bool,
        skip_copy: bool,
    ) -> Result<Option<IMFMediaBuffer>, String> {
        let need = nal.len() as u32;
        if self.in_buf.is_none() || self.in_buf_cap < need {
            let cap = need.max(64 * 1024).next_power_of_two().min(16 * 1024 * 1024);
            let mem = MFCreateMemoryBuffer(cap).map_err(|e| e.to_string())?;
            let sample: IMFSample = MFCreateSample().map_err(|e| e.to_string())?;
            sample.AddBuffer(&mem).map_err(|e| e.to_string())?;
            self.in_buf = Some(mem);
            self.in_sample = Some(sample);
            self.in_buf_cap = cap;
        }
        let mem = self.in_buf.as_ref().unwrap().clone();
        let sample = self.in_sample.as_ref().unwrap().clone();
        let mut ptr: *mut u8 = std::ptr::null_mut();
        mem.Lock(&mut ptr, None, None).map_err(|e| e.to_string())?;
        std::ptr::copy_nonoverlapping(nal.as_ptr(), ptr, nal.len());
        mem.Unlock().map_err(|e| e.to_string())?;
        mem.SetCurrentLength(need).map_err(|e| e.to_string())?;

        let dur = 10_000_000i64 / (self.fps_hint.max(1) as i64);
        let _ = sample.SetSampleTime((self.frame_idx as i64) * dur);
        let _ = sample.SetSampleDuration(dur);
        const MF_CLEAN_POINT: windows::core::GUID =
            windows::core::GUID::from_u128(0x9cdf01d8_a0f0_43ba_b077_eaa06cbd728a);
        let _ = sample.SetUINT32(&MF_CLEAN_POINT, if is_keyframe { 1 } else { 0 });
        self.frame_idx += 1;

        let newest_buf: Option<IMFMediaBuffer> = if let Some(ev_gen) = self.event_gen.clone() {
            let mut fed = false;
            if self.need_input_tokens > 0 {
                self.need_input_tokens -= 1;
                self.mft.ProcessInput(0, &sample, 0).map_err(|e| format!("ProcessInput: {e}"))?;
                fed = true;
            }
            let mut got_buf: Option<IMFMediaBuffer> = None;
            let base_wait_ms = (1000u64 / self.fps_hint.max(1) as u64).clamp(6, 20);
            // Give keyframes enough headroom for Intel QSV/D3D11VA IDR re-prime after flush/reset.
            let wait_ms = if is_keyframe { base_wait_ms.max(80) } else { base_wait_ms };
            let deadline = Instant::now() + Duration::from_millis(wait_ms);
            let mut spins = 0u32;
            while Instant::now() < deadline {
                match ev_gen.GetEvent(MF_EVENT_FLAG_NO_WAIT) {
                    Ok(ev) => {
                        spins = 0;
                        let Ok(ev_type) = ev.GetType() else { continue };
                        if ev_type == METransformNeedInput.0 as u32 {
                            if !fed {
                                self.mft.ProcessInput(0, &sample, 0).map_err(|e| format!("ProcessInput: {e}"))?;
                                fed = true;
                            } else {
                                self.need_input_tokens = self.need_input_tokens.saturating_add(1).min(MAX_DECODER_INPUT_TOKENS);
                            }
                        } else if ev_type == METransformHaveOutput.0 as u32 {
                            // Always drain EVERY output surface even when skip_copy=true!
                            if let Some(b) = self.pull_one_output()? {
                                if got_buf.is_some() {
                                    self.drain_dropped += 1;
                                }
                                got_buf = Some(b);
                            }
                        } else if ev_type == MEError.0 as u32 {
                            return Err("HW decoder reported MEError".into());
                        }
                    }
                    Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => {
                        if decoder_should_break_on_no_events(
                            got_buf.is_some(),
                            fed,
                            skip_copy,
                            self.need_input_tokens,
                        ) {
                            break;
                        }
                        if spins < 16 {
                            spins += 1;
                            std::hint::spin_loop();
                        } else if spins < 28 {
                            spins += 1;
                            std::thread::yield_now();
                        } else {
                            self.wait_timer.wait_us(350);
                        }
                    }
                    Err(e) => return Err(format!("GetEvent: {e}")),
                }
            }
            if !fed {
                return Err("decoder_input_timeout".into());
            }
            got_buf
        } else {
            let mut out = None;
            let mut pi = self.mft.ProcessInput(0, &sample, 0);
            if let Err(ref e) = pi {
                if e.code() == MF_E_NOTACCEPTING {
                    out = self.drain_outputs()?;
                    pi = self.mft.ProcessInput(0, &sample, 0);
                }
            }
            pi.map_err(|e| format!("ProcessInput: {e}"))?;
            if let Some(b) = self.drain_outputs()? {
                if out.is_some() {
                    self.drain_dropped += 1;
                }
                out = Some(b);
            }
            out
        };
        Ok(newest_buf)
    }

    /// Legacy RGBA helper (used by unit tests and optional callers).
    pub fn decode_annexb(&mut self, nal: &[u8], rgba_out: &mut Vec<u8>) -> Result<Option<(usize, usize)>, String> {
        let mut y = Vec::new();
        let mut uv = Vec::new();
        let Some((w, h)) = self.decode_annexb_nv12(nal, &mut y, &mut uv)? else {
            return Ok(None);
        };
        nv12_planes_to_rgba(&y, &uv, w, h, w, rgba_out);
        Ok(Some((w, h)))
    }

    pub fn copy_gpu_tex_to_nv12_pub(
        &mut self,
        tex: &ID3D11Texture2D,
        sub_idx: u32,
        y_out: &mut Vec<u8>,
        uv_out: &mut Vec<u8>,
    ) -> bool {
        let (Some(dev), Some(ctx)) = (self.d3d_device.clone(), self.d3d_context.clone()) else {
            return false;
        };
        unsafe {
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            tex.GetDesc(&mut desc);
            let dw = self.display_width & !1;
            let dh = self.display_height & !1;
            let uv_h = dh / 2;
            y_out.resize(dw * dh, 0);
            uv_out.resize(dw * uv_h, 0);
            let key = (desc.Width, desc.Height, desc.Format.0 as u32);
            if self.staging_tex.is_none() || self.staging_desc != key {
                let st_desc = D3D11_TEXTURE2D_DESC {
                    Width: desc.Width,
                    Height: desc.Height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: desc.Format,
                    SampleDesc: desc.SampleDesc,
                    Usage: D3D11_USAGE_STAGING,
                    BindFlags: 0,
                    CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                    MiscFlags: 0,
                };
                let mut st = None;
                if dev.CreateTexture2D(&st_desc, None, Some(&mut st)).is_ok() {
                    self.staging_tex = st;
                    self.staging_desc = key;
                }
            }
            if let Some(ref st) = self.staging_tex {
                ctx.CopySubresourceRegion(st, 0, 0, 0, 0, tex, sub_idx, None);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                if ctx.Map(st, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).is_ok() {
                    let p = mapped.RowPitch as usize;
                    let base = mapped.pData as *const u8;
                    if !base.is_null() && p >= dw && (desc.Height as usize) >= dh {
                        let ch = desc.Height as usize;
                        copy_nv12_plane(base, p, y_out, dw, dh, false);
                        copy_nv12_plane(base.add(ch * p), p, uv_out, dw, uv_h, false);
                        ctx.Unmap(st, 0);
                        return true;
                    }
                    ctx.Unmap(st, 0);
                }
            }
        }
        false
    }

    unsafe fn pull_one_output(&mut self) -> Result<Option<IMFMediaBuffer>, String> {
        let mut odb = MFT_OUTPUT_DATA_BUFFER::default();
        let manual = if !self.out_provides_samples {
            if self.out_buf.is_none() || self.out_buf_cap < self.out_buf_size {
                let s = MFCreateSample().map_err(|e| e.to_string())?;
                let b = MFCreateMemoryBuffer(self.out_buf_size).map_err(|e| e.to_string())?;
                s.AddBuffer(&b).map_err(|e| e.to_string())?;
                self.out_buf_cap = self.out_buf_size;
                self.out_buf = Some(b);
                self.out_sample = Some(s);
            }
            let s = self.out_sample.as_ref().unwrap().clone();
            if let Some(ref b) = self.out_buf {
                let _ = b.SetCurrentLength(0);
            }
            odb.pSample = std::mem::ManuallyDrop::new(Some(s));
            true
        } else {
            false
        };
        let mut status = 0u32;
        let res = self.mft.ProcessOutput(0, std::slice::from_mut(&mut odb), &mut status);
        let _events = std::mem::ManuallyDrop::into_inner(odb.pEvents);
        match res {
            Ok(()) => {
                if let Some(os) = std::mem::ManuallyDrop::into_inner(odb.pSample) {
                    // Use GetBufferByIndex(0) only when sample has a single buffer (avoids truncating multi-buffer samples!).
                    let buf = if os.GetBufferCount().ok() == Some(1) {
                        os.GetBufferByIndex(0)
                            .or_else(|_| os.ConvertToContiguousBuffer())
                    } else {
                        os.ConvertToContiguousBuffer()
                    };
                    if let Ok(b) = buf {
                        return Ok(Some(b));
                    }
                }
                Ok(None)
            }
            Err(e) => {
                if manual {
                    let _ = std::mem::ManuallyDrop::into_inner(odb.pSample);
                }
                if e.code() == MF_E_TRANSFORM_STREAM_CHANGE {
                    self.renegotiate_output();
                    return self.pull_one_output_retry(1);
                }
                Ok(None)
            }
        }
    }

    unsafe fn pull_one_output_retry(&mut self, depth: u8) -> Result<Option<IMFMediaBuffer>, String> {
        if depth > 2 {
            return Ok(None);
        }
        self.pull_one_output()
    }

    unsafe fn drain_outputs(&mut self) -> Result<Option<IMFMediaBuffer>, String> {
        let mut newest_buf: Option<IMFMediaBuffer> = None;
        for _ in 0..32 {
            let mut odb = MFT_OUTPUT_DATA_BUFFER::default();
            let manual = if !self.out_provides_samples {
                if self.out_buf.is_none() || self.out_buf_cap < self.out_buf_size {
                    let s = MFCreateSample().map_err(|e| e.to_string())?;
                    let b = MFCreateMemoryBuffer(self.out_buf_size).map_err(|e| e.to_string())?;
                    s.AddBuffer(&b).map_err(|e| e.to_string())?;
                    self.out_buf_cap = self.out_buf_size;
                    self.out_buf = Some(b);
                    self.out_sample = Some(s);
                }
                let s = self.out_sample.as_ref().unwrap().clone();
                if let Some(ref b) = self.out_buf {
                    let _ = b.SetCurrentLength(0);
                }
                odb.pSample = std::mem::ManuallyDrop::new(Some(s));
                true
            } else {
                false
            };
            let mut status = 0u32;
            let res = self.mft.ProcessOutput(0, std::slice::from_mut(&mut odb), &mut status);
            let _events = std::mem::ManuallyDrop::into_inner(odb.pEvents);
            match res {
                Ok(()) => {
                    if let Some(os) = std::mem::ManuallyDrop::into_inner(odb.pSample) {
                        let buf = if os.GetBufferCount().ok() == Some(1) {
                            os.GetBufferByIndex(0)
                                .or_else(|_| os.ConvertToContiguousBuffer())
                        } else {
                            os.ConvertToContiguousBuffer()
                        };
                        if let Ok(b) = buf {
                            if newest_buf.is_some() {
                                self.drain_dropped += 1;
                            }
                            newest_buf = Some(b);
                        }
                    }
                }
                Err(e) => {
                    if manual {
                        let _ = std::mem::ManuallyDrop::into_inner(odb.pSample);
                    }
                    if e.code() == MF_E_TRANSFORM_STREAM_CHANGE {
                        self.renegotiate_output();
                        continue;
                    }
                    if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT {
                        break;
                    }
                    break;
                }
            }
        }
        Ok(newest_buf)
    }

    unsafe fn renegotiate_output(&mut self) {
        for i in 0..16u32 {
            let Ok(avail) = self.mft.GetOutputAvailableType(0, i) else { break };
            if avail.GetGUID(&MF_MT_SUBTYPE).ok() == Some(MFVideoFormat_NV12) {
                if self.mft.SetOutputType(0, &avail, 0).is_ok() {
                    let cur = self.mft.GetOutputCurrentType(0).unwrap_or(avail);
                    let (dw, dh, ch, stride, bottom_up) = read_nv12_geometry(&cur, self.display_width, self.display_height);
                    self.display_width = dw;
                    self.display_height = dh;
                    self.coded_height = ch;
                    self.stride = stride;
                    self.bottom_up = bottom_up;
                    if let Ok(info) = self.mft.GetOutputStreamInfo(0) {
                        self.out_provides_samples = (info.dwFlags & 0x100) != 0;
                        self.out_buf_size = info.cbSize.max((self.stride * self.coded_height * 3 / 2) as u32);
                    }
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nv12_to_rgba_converts_cleanly() {
        let w = 4;
        let h = 4;
        let mut nv12 = vec![16u8; w * h];
        nv12.extend(vec![128u8; w * h / 2]);
        let mut rgba = Vec::new();
        nv12_to_rgba(&nv12, w, h, w, &mut rgba);
        assert_eq!(rgba.len(), w * h * 4);
        assert_eq!(rgba[3], 255);
        assert!(rgba[0] <= 2 && rgba[1] <= 2 && rgba[2] <= 2);
    }

    #[test]
    fn h264_decoder_opens_on_windows() {
        let dec = MfVideoDecoder::open(VideoCodec::H264, 640, 360).expect("H.264 decoder failed");
        println!("OPENED_DECODER: codec=H264 is_hardware={}", dec.is_hardware);
    }

    #[test]
    fn decoder_breaks_on_no_events_when_mft_requests_next_input() {
        assert!(!decoder_should_break_on_no_events(false, false, false, 0));
        assert!(!decoder_should_break_on_no_events(false, true, false, 0));
        assert!(decoder_should_break_on_no_events(false, true, false, 1));
        assert!(decoder_should_break_on_no_events(false, true, true, 0));
        assert!(decoder_should_break_on_no_events(true, false, false, 0));
    }

    fn pct(sorted: &[f64], p: f64) -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        let idx = (((sorted.len() - 1) as f64) * p).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    #[test]
    #[ignore]
    fn bench_decode_matrix() {
        let dir = match std::env::var("PL_BENCH_DUMP").ok().filter(|s| !s.is_empty()) {
            Some(d) => std::path::PathBuf::from(d),
            None => {
                println!("BENCH_DEC SKIP: set PL_BENCH_DUMP to directory written by bench_encode_matrix");
                return;
            }
        };
        let mut entries: Vec<_> = match std::fs::read_dir(&dir) {
            Ok(rd) => rd.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|x| x.to_str()) == Some("bin")).collect(),
            Err(e) => {
                println!("BENCH_DEC SKIP: cannot read dir {dir:?}: {e}");
                return;
            }
        };
        entries.sort();
        for path in entries {
            let tag = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown").to_string();
            let parts: Vec<&str> = tag.split('_').collect();
            if parts.len() != 3 {
                continue;
            }
            let codec = if parts[0] == "hevc" { VideoCodec::Hevc } else { VideoCodec::H264 };
            let wh: Vec<u32> = parts[1].split('x').filter_map(|v| v.parse().ok()).collect();
            let fps: u32 = parts[2].parse().unwrap_or(60);
            if wh.len() != 2 {
                continue;
            }
            let (w, h) = (wh[0], wh[1]);
            let raw = match std::fs::read(&path) {
                Ok(b) => b,
                Err(_) => continue,
            };
            let mut frames: Vec<&[u8]> = Vec::new();
            let mut off = 0usize;
            while off + 4 <= raw.len() {
                let n = u32::from_le_bytes([raw[off], raw[off + 1], raw[off + 2], raw[off + 3]]) as usize;
                off += 4;
                if off + n > raw.len() {
                    break;
                }
                frames.push(&raw[off..off + n]);
                off += n;
            }
            if frames.is_empty() {
                continue;
            }
            let mut dec = match MfVideoDecoder::open_with_fps(codec, w, h, fps) {
                Ok(d) => d,
                Err(e) => {
                    println!("BENCH_DEC {{\"tag\":\"{tag}\",\"status\":\"OPEN_FAIL\",\"err\":\"{}\"}}", e.replace('"', "'"));
                    continue;
                }
            };
            let mut y = Vec::new();
            let mut uv = Vec::new();
            let mut dec_ms = Vec::with_capacity(frames.len());
            let mut errs = 0usize;
            let wall_t0 = Instant::now();
            for nal in &frames {
                let t0 = Instant::now();
                match dec.decode_annexb_nv12(nal, &mut y, &mut uv) {
                    Ok(Some(_)) => dec_ms.push(t0.elapsed().as_secs_f64() * 1000.0),
                    Ok(None) => {}
                    Err(_) => errs += 1,
                }
            }
            let wall_s = wall_t0.elapsed().as_secs_f64().max(0.001);
            let dec_fps = dec_ms.len() as f64 / wall_s;
            dec_ms.sort_by(|a, b| a.total_cmp(b));
            let p50 = pct(&dec_ms, 0.50);
            let p95 = pct(&dec_ms, 0.95);
            let p99 = pct(&dec_ms, 0.99);
            let mx = dec_ms.last().copied().unwrap_or(0.0);
            let status = if errs == 0 && dec_fps >= (fps as f64) * 0.90 { "PASS" } else { "HW-CAPPED" };
            println!(
                "BENCH_DEC {{\"tag\":\"{tag}\",\"is_hw\":{},\"decoded\":{},\"total\":{},\"errs\":{errs},\"drain_dropped\":{},\"dec_fps\":{dec_fps:.1},\"dec_p50_ms\":{p50:.2},\"dec_p95_ms\":{p95:.2},\"dec_p99_ms\":{p99:.2},\"dec_max_ms\":{mx:.2},\"status\":\"{status}\"}}",
                dec.is_hardware,
                dec_ms.len(),
                frames.len(),
                dec.drain_dropped
            );
        }
    }
}
