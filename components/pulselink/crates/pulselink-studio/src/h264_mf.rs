//! Real Windows Media Foundation Hardware H.264 / HEVC Encoder (NVENC / Intel QSV / AMD AMF).
//!
//! v2.2.0 True Zero-Copy GPU Video Pipeline:
//! - `GpuColorConverter` uses D3D11 Video (`ID3D11VideoProcessor`) to convert BGRA -> NV12
//!   directly on the GPU fixed-function video engine (zero CPU readback, zero 3D shader hit).
//! - `encode_d3d11_texture` wraps the GPU NV12 texture with `MFCreateDXGISurfaceBuffer`
//!   straight into the `IMFDXGIDeviceManager`-bound hardware encoder (single-GPU zero-copy).
//! - `encode_bgra` remains available for frames carrying CPU-side privacy masks so private
//!   content never leaves the Gaming PC unmasked.

use std::time::Instant;

const MAX_PENDING_OUTPUTS: usize = 8;
const MAX_INPUT_TOKENS: u32 = 8;
const MAX_CONSECUTIVE_UNFED: u32 = 4;
pub(crate) const MIN_HW_BITRATE_BPS: u32 = 1_000_000;

fn dynamic_bitrate_value(bitrate_bps: u32) -> Option<u32> {
    (MIN_HW_BITRATE_BPS..=100_000_000).contains(&bitrate_bps).then_some(bitrate_bps)
}

fn queue_encoded_output(
    pending: &mut std::collections::VecDeque<(Vec<u8>, bool)>,
    output: Vec<u8>,
    keyframe: bool,
) -> Result<(), String> {
    if pending.len() >= MAX_PENDING_OUTPUTS {
        // Encoded P frames are references. Restart the encoder at the caller instead of
        // silently discarding one and corrupting every dependent frame until the next IDR.
        return Err("Hardware encoder output backlog; restart required".into());
    }
    pending.push_back((output, keyframe));
    Ok(())
}

fn classify_submission(fed: bool, produced: bool, consecutive_unfed: &mut u32) -> Result<bool, String> {
    if fed {
        *consecutive_unfed = 0;
        Ok(produced)
    } else {
        *consecutive_unfed = consecutive_unfed.saturating_add(1);
        if *consecutive_unfed >= MAX_CONSECUTIVE_UNFED {
            Err("Hardware encoder stalled accepting input; restart required".into())
        } else {
            Ok(produced)
        }
    }
}

fn should_exit_submit_wait(
    fed: bool,
    produced: bool,
    frame_idx: u64,
    need_input_tokens: u32,
    async_pipeline: bool,
    waited_full_frame: bool,
) -> bool {
    if !fed {
        return false;
    }
    produced || ((async_pipeline || frame_idx <= 2) && need_input_tokens > 0) || waited_full_frame
}

fn on_encoder_input_ready(
    fed: &mut bool,
    tokens: &mut u32,
    submit: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    if !*fed {
        submit()?;
        *fed = true;
    } else {
        *tokens = tokens.saturating_add(1).min(MAX_INPUT_TOKENS);
    }
    Ok(())
}
use windows::core::Interface;
use windows::Win32::Foundation::{CloseHandle, HANDLE, RECT};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11DeviceContext1, ID3D11Multithread,
    ID3D11RenderTargetView, ID3D11Texture2D, ID3D11VideoContext, ID3D11VideoContext1,
    ID3D11VideoDevice, ID3D11VideoProcessor, ID3D11VideoProcessorEnumerator,
    ID3D11VideoProcessorInputView, ID3D11VideoProcessorOutputView, D3D11_BIND_RENDER_TARGET,
    D3D11_BIND_SHADER_RESOURCE, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_DEFAULT, D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
    D3D11_VIDEO_PROCESSOR_CONTENT_DESC, D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0, D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0, D3D11_VIDEO_PROCESSOR_STREAM,
    D3D11_VIDEO_USAGE_OPTIMAL_SPEED, D3D11_VPIV_DIMENSION_TEXTURE2D,
    D3D11_VPOV_DIMENSION_TEXTURE2D,
};
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, SetWaitableTimer, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709, DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709,
    DXGI_FORMAT_NV12, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::Media::MediaFoundation::{
    eAVEncCommonRateControlMode_CBR, eAVEncH264VProfile_High, eAVEncH264VProfile_Main, ICodecAPI,
    IMFActivate, IMFDXGIDeviceManager, IMFMediaBuffer, IMFMediaEventGenerator, IMFMediaType,
    IMFSample, IMFTransform, MFCreateDXGIDeviceManager, MFCreateDXGISurfaceBuffer,
    MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample, MFMediaType_Video,
    MFNominalRange_16_235, MFShutdown, MFStartup, MFTEnumEx, MFVideoFormat_H264,
    MFVideoFormat_HEVC, MFVideoFormat_NV12, MFVideoInterlace_Progressive, MFVideoPrimaries_BT709,
    MFVideoTransFunc_709, MFVideoTransferMatrix_BT709, CODECAPI_AVEncCommonBufferSize,
    CODECAPI_AVEncCommonLowLatency, CODECAPI_AVEncCommonMeanBitRate,
    CODECAPI_AVEncCommonQualityVsSpeed, CODECAPI_AVEncCommonRateControlMode,
    CODECAPI_AVEncCommonRealTime, CODECAPI_AVEncH264CABACEnable,
    CODECAPI_AVEncMPVDefaultBPictureCount, CODECAPI_AVEncMPVGOPSize,
    CODECAPI_AVEncVideoForceKeyFrame, CODECAPI_AVEncVideoMaxNumRefFrame,
    CODECAPI_AVLowLatencyMode, MEError, METransformHaveOutput,
    METransformNeedInput, MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_ASYNCMFT,
    MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT,
    MFT_MESSAGE_COMMAND_DRAIN,
    MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_SET_D3D_MANAGER, MFT_OUTPUT_DATA_BUFFER,
    MFT_OUTPUT_STREAM_INFO, MFT_REGISTER_TYPE_INFO, MF_EVENT_FLAG_NO_WAIT,
    MF_E_NO_EVENTS_AVAILABLE, MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE,
    MF_LOW_LATENCY, MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE,
    MF_MT_MAJOR_TYPE, MF_MT_MPEG2_LEVEL, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO,
    MF_MT_SUBTYPE,
    MF_MT_TRANSFER_FUNCTION, MF_MT_VIDEO_NOMINAL_RANGE, MF_MT_VIDEO_PRIMARIES, MF_MT_YUV_MATRIX,
    MF_TRANSFORM_ASYNC_UNLOCK, MF_VERSION,
};
use windows::Win32::System::Com::CoTaskMemFree;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HwCodec {
    H264,
    Hevc,
}

impl HwCodec {
    pub fn flag_bit(self) -> u8 {
        match self {
            Self::H264 => pulselink_proto::CAM_FLAG_H264,
            Self::Hevc => pulselink_proto::CAM_FLAG_HEVC,
        }
    }

    pub fn as_str(self, zero_copy: bool) -> &'static str {
        match (self, zero_copy) {
            (Self::H264, true) => "h264-gpu-0copy",
            (Self::Hevc, true) => "hevc-gpu-0copy",
            (Self::H264, false) => "h264-hw",
            (Self::Hevc, false) => "hevc-hw",
        }
    }
}

#[inline]
fn pack_u32_pair(hi: u32, lo: u32) -> u64 {
    ((hi as u64) << 32) | (lo as u64)
}

/// Fast integer BT.709 limited-range BGRA -> NV12 conversion with 2x2 quad-averaged chroma
/// (eliminates color fringing on sharp desktop text in the CPU-masked fallback path).
pub fn bgra_to_nv12(bgra: &[u8], w: usize, h: usize, out: &mut Vec<u8>) {
    let w_even = w & !1;
    let h_even = h & !1;
    let y_size = w_even * h_even;
    let uv_size = y_size / 2;
    out.resize(y_size + uv_size, 0);
    if bgra.len() < w.saturating_mul(h).saturating_mul(4) {
        out.fill(16);
        return;
    }
    let (y_plane, uv_plane) = out.split_at_mut(y_size);

    for y in 0..h_even {
        let row_in = y * w * 4;
        let row_y = y * w_even;
        for x in 0..w_even {
            let p = row_in + x * 4;
            let b = bgra[p] as i32;
            let g = bgra[p + 1] as i32;
            let r = bgra[p + 2] as i32;
            let yv = ((47 * r + 157 * g + 16 * b + 128) >> 8) + 16;
            y_plane[row_y + x] = yv.clamp(16, 235) as u8;
        }
    }
    for y in (0..h_even).step_by(2) {
        let row0 = y * w * 4;
        let row1 = row0 + w * 4;
        let row_uv = (y / 2) * w_even;
        for x in (0..w_even).step_by(2) {
            let p0 = row0 + x * 4;
            let p1 = row1 + x * 4;
            let b = (bgra[p0] as i32 + bgra[p0 + 4] as i32 + bgra[p1] as i32 + bgra[p1 + 4] as i32 + 2) >> 2;
            let g = (bgra[p0 + 1] as i32 + bgra[p0 + 5] as i32 + bgra[p1 + 1] as i32 + bgra[p1 + 5] as i32 + 2) >> 2;
            let r = (bgra[p0 + 2] as i32 + bgra[p0 + 6] as i32 + bgra[p1 + 2] as i32 + bgra[p1 + 6] as i32 + 2) >> 2;
            let u = ((-26 * r - 87 * g + 112 * b + 128) >> 8) + 128;
            let v = ((112 * r - 102 * g - 10 * b + 128) >> 8) + 128;
            uv_plane[row_uv + x] = u.clamp(16, 240) as u8;
            uv_plane[row_uv + x + 1] = v.clamp(16, 240) as u8;
        }
    }
}

/// Hardware D3D11 VideoProcessor converting & scaling BGRA -> NV12 (BT.709 limited) on the GPU.
/// Uses a 6-surface NV12 ring buffer so async HW MFTs never race against overwriting textures.
struct GpuColorConverter {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    video_dev: ID3D11VideoDevice,
    video_ctx: ID3D11VideoContext,
    vp_enum: ID3D11VideoProcessorEnumerator,
    vp: ID3D11VideoProcessor,
    bgra_copy_ring: Vec<(ID3D11Texture2D, ID3D11VideoProcessorInputView, Option<ID3D11RenderTargetView>)>,
    bgra_ring_idx: usize,
    nv12_ring: [ID3D11Texture2D; 8],
    ov_ring: [ID3D11VideoProcessorOutputView; 8],
    ring_idx: usize,
    in_w: u32,
    in_h: u32,
    out_w: u32,
    out_h: u32,
    src_rect: Option<RECT>,
}

impl GpuColorConverter {
    pub fn new(
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        in_w: u32,
        in_h: u32,
        out_w: u32,
        out_h: u32,
        fps: u32,
    ) -> Result<Self, String> {
        let ow = (out_w & !1).max(16);
        let oh = (out_h & !1).max(16);
        unsafe {
            let video_dev: ID3D11VideoDevice = device
                .cast()
                .map_err(|e| format!("ID3D11VideoDevice unavailable: {e}"))?;
            let video_ctx: ID3D11VideoContext = context
                .cast()
                .map_err(|e| format!("ID3D11VideoContext unavailable: {e}"))?;
            let rate = DXGI_RATIONAL {
                Numerator: fps.max(1),
                Denominator: 1,
            };
            let content_desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: rate,
                InputWidth: in_w,
                InputHeight: in_h,
                OutputFrameRate: rate,
                OutputWidth: ow,
                OutputHeight: oh,
                Usage: D3D11_VIDEO_USAGE_OPTIMAL_SPEED,
            };
            let vp_enum = video_dev
                .CreateVideoProcessorEnumerator(&content_desc)
                .map_err(|e| format!("CreateVideoProcessorEnumerator: {e}"))?;
            let vp = video_dev
                .CreateVideoProcessor(&vp_enum, 0)
                .map_err(|e| format!("CreateVideoProcessor: {e}"))?;

            let tex_desc = D3D11_TEXTURE2D_DESC {
                Width: ow,
                Height: oh,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_NV12,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let ov_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                    Texture2D: windows::Win32::Graphics::Direct3D11::D3D11_TEX2D_VPOV {
                        MipSlice: 0,
                    },
                },
            };
            let mut texs = Vec::with_capacity(8);
            let mut ovs = Vec::with_capacity(8);
            for _ in 0..8 {
                let mut t = None;
                device
                    .CreateTexture2D(&tex_desc, None, Some(&mut t))
                    .map_err(|e| format!("CreateTexture2D NV12: {e}"))?;
                let t = t.ok_or("Missing NV12 GPU texture")?;
                let mut ov: Option<ID3D11VideoProcessorOutputView> = None;
                video_dev
                    .CreateVideoProcessorOutputView(&t, &vp_enum, &ov_desc, Some(&mut ov))
                    .map_err(|e| format!("CreateVideoProcessorOutputView: {e}"))?;
                ovs.push(ov.ok_or("Missing NV12 output view")?);
                texs.push(t);
            }
            let nv12_ring: [ID3D11Texture2D; 8] = texs.try_into().map_err(|_| "NV12 ring init")?;
            let ov_ring: [ID3D11VideoProcessorOutputView; 8] = ovs.try_into().map_err(|_| "OV ring init")?;

            let src_rect = RECT { left: 0, top: 0, right: in_w as i32, bottom: in_h as i32 };
            let dst_rect = RECT { left: 0, top: 0, right: ow as i32, bottom: oh as i32 };
            video_ctx.VideoProcessorSetStreamSourceRect(&vp, 0, true, Some(&src_rect));
            video_ctx.VideoProcessorSetStreamDestRect(&vp, 0, true, Some(&dst_rect));
            video_ctx.VideoProcessorSetOutputTargetRect(&vp, true, Some(&dst_rect));
            // Disable driver auto-denoise/edge-softening so desktop text stays razor-sharp.
            video_ctx.VideoProcessorSetStreamAutoProcessingMode(&vp, 0, false);
            // Lock explicit BT.709 RGB-full -> YCbCr-studio (16..235) color conversion.
            if let Ok(vc1) = video_ctx.cast::<ID3D11VideoContext1>() {
                vc1.VideoProcessorSetStreamColorSpace1(&vp, 0, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709);
                vc1.VideoProcessorSetOutputColorSpace1(&vp, DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709);
            }

            Ok(Self {
                device: device.clone(),
                context: context.clone(),
                video_dev,
                video_ctx,
                vp_enum,
                vp,
                bgra_copy_ring: Vec::with_capacity(3),
                bgra_ring_idx: 0,
                nv12_ring,
                ov_ring,
                ring_idx: 0,
                in_w,
                in_h,
                out_w: ow,
                out_h: oh,
                src_rect: None,
            })
        }
    }

    pub fn matches(&self, in_w: u32, in_h: u32, out_w: u32, out_h: u32) -> bool {
        self.in_w == in_w
            && self.in_h == in_h
            && self.out_w == (out_w & !1).max(16)
            && self.out_h == (out_h & !1).max(16)
    }

    /// Update GPU crop rectangle (`None` = full desktop) without reallocating textures.
    pub fn set_source_rect(&mut self, rect: Option<RECT>) {
        if self.src_rect == rect {
            return;
        }
        let target = rect.unwrap_or(RECT {
            left: 0,
            top: 0,
            right: self.in_w as i32,
            bottom: self.in_h as i32,
        });
        unsafe {
            self.video_ctx.VideoProcessorSetStreamSourceRect(&self.vp, 0, true, Some(&target));
        }
        self.src_rect = rect;
    }

    /// Convert DXGI BGRA texture -> NV12 on GPU, optionally painting opaque Obsidian `#070B12`
    /// privacy rectangles directly on GPU via `ID3D11DeviceContext1::ClearView` so Privacy Shield
    /// and manual Privacy Masks NEVER drop off zero-copy onto slow CPU readback!
    pub fn convert_ex(
        &mut self,
        bgra_tex: &ID3D11Texture2D,
        mask_rects: &[RECT],
        force_copy: bool,
    ) -> Result<&ID3D11Texture2D, String> {
        unsafe {
            let iv_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                FourCC: 0,
                ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                    Texture2D: windows::Win32::Graphics::Direct3D11::D3D11_TEX2D_VPIV {
                        MipSlice: 0,
                        ArraySlice: 0,
                    },
                },
            };
            let mut src_desc = D3D11_TEXTURE2D_DESC::default();
            bgra_tex.GetDesc(&mut src_desc);

            // Transient direct input view when unmasked and caller owns the texture (never cached across frames!).
            let direct_view: Option<ID3D11VideoProcessorInputView> = if !force_copy
                && mask_rects.is_empty()
                && (src_desc.BindFlags & D3D11_BIND_RENDER_TARGET.0 as u32) != 0
            {
                let mut v = None;
                let _ = self.video_dev.CreateVideoProcessorInputView(
                    bgra_tex,
                    &self.vp_enum,
                    &iv_desc,
                    Some(&mut v),
                );
                v
            } else {
                None
            };

            let used_direct = direct_view.is_some();
            let in_view: ID3D11VideoProcessorInputView = if let Some(dv) = direct_view {
                dv
            } else {
                // 3-slot GPU-local copy ring before `ReleaseFrame()`: avoids pinning DXGI Desktop
                // Duplication swapchain textures AND eliminates single-texture RAW stalls across frames.
                if self.bgra_copy_ring.is_empty() {
                    let copy_desc = D3D11_TEXTURE2D_DESC {
                        Width: src_desc.Width,
                        Height: src_desc.Height,
                        MipLevels: 1,
                        ArraySize: 1,
                        Format: src_desc.Format,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        Usage: D3D11_USAGE_DEFAULT,
                        BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                        CPUAccessFlags: 0,
                        MiscFlags: 0,
                    };
                    for _ in 0..3 {
                        let mut tmp = None;
                        self.device
                            .CreateTexture2D(&copy_desc, None, Some(&mut tmp))
                            .map_err(|e| format!("CreateTexture2D BGRA GPU copy: {e}"))?;
                        let copy_tex = tmp.ok_or("Missing BGRA GPU copy")?;
                        let mut cv: Option<ID3D11VideoProcessorInputView> = None;
                        self.video_dev
                            .CreateVideoProcessorInputView(&copy_tex, &self.vp_enum, &iv_desc, Some(&mut cv))
                            .map_err(|e| format!("CreateVideoProcessorInputView (GPU copy): {e}"))?;
                        let mut rtv: Option<ID3D11RenderTargetView> = None;
                        let _ = self.device.CreateRenderTargetView(&copy_tex, None, Some(&mut rtv));
                        self.bgra_copy_ring.push((
                            copy_tex,
                            cv.ok_or("Missing cached BGRA input view")?,
                            rtv,
                        ));
                    }
                }
                let r_slot = self.bgra_ring_idx;
                self.bgra_ring_idx = (self.bgra_ring_idx + 1) % self.bgra_copy_ring.len();
                let (ref copy_tex, ref view, ref rtv_opt) = self.bgra_copy_ring[r_slot];
                self.context.CopyResource(copy_tex, bgra_tex);
                if !mask_rects.is_empty() {
                    // Paint opaque Obsidian #070B12 directly on GPU (fail closed to Err if ClearView unavailable!).
                    let ctx1: ID3D11DeviceContext1 = self
                        .context
                        .cast()
                        .map_err(|_| "ID3D11DeviceContext1 unavailable for GPU mask".to_string())?;
                    let rtv = rtv_opt
                        .as_ref()
                        .ok_or_else(|| "Missing RTV for GPU mask".to_string())?;
                    let obsidian: [f32; 4] = [7.0 / 255.0, 11.0 / 255.0, 18.0 / 255.0, 1.0];
                    ctx1.ClearView(rtv, &obsidian, Some(mask_rects));
                }
                view.clone()
            };

            let slot = self.ring_idx;
            self.ring_idx = (self.ring_idx + 1) % 8;
            let stream = D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: true.into(),
                OutputIndex: 0,
                InputFrameOrField: 0,
                PastFrames: 0,
                FutureFrames: 0,
                ppPastSurfaces: std::ptr::null_mut(),
                pInputSurface: std::mem::ManuallyDrop::new(Some(in_view)),
                ppFutureSurfaces: std::ptr::null_mut(),
                ppPastSurfacesRight: std::ptr::null_mut(),
                pInputSurfaceRight: std::mem::ManuallyDrop::new(None),
                ppFutureSurfacesRight: std::ptr::null_mut(),
            };
            let hr = self.video_ctx.VideoProcessorBlt(&self.vp, &self.ov_ring[slot], 0, std::slice::from_ref(&stream));
            drop(std::mem::ManuallyDrop::into_inner(std::ptr::read(&stream.pInputSurface)));
            hr.map_err(|e| format!("VideoProcessorBlt: {e}"))?;
            if used_direct {
                // Submit VideoProcessorBlt promptly so GPU finishes reading before caller's ReleaseFrame().
                self.context.Flush();
            }
            Ok(&self.nv12_ring[slot])
        }
    }
}

unsafe fn bind_dxgi_manager(dev: &ID3D11Device) -> Option<IMFDXGIDeviceManager> {
    if let Ok(mt) = dev.cast::<ID3D11Multithread>() {
        let _ = mt.SetMultithreadProtected(true);
    }
    let mut reset_token = 0u32;
    let mut mgr: Option<IMFDXGIDeviceManager> = None;
    if MFCreateDXGIDeviceManager(&mut reset_token, &mut mgr).is_err() {
        return None;
    }
    let mgr = mgr?;
    if mgr.ResetDevice(dev, reset_token).is_err() {
        return None;
    }
    Some(mgr)
}

unsafe fn create_own_d3d_device() -> Option<(ID3D11Device, ID3D11DeviceContext)> {
    let mut device: Option<ID3D11Device> = None;
    let mut context: Option<ID3D11DeviceContext> = None;
    let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT;
    D3D11CreateDevice(
        None,
        D3D_DRIVER_TYPE_HARDWARE,
        None,
        flags,
        Some(&[D3D_FEATURE_LEVEL_11_0]),
        D3D11_SDK_VERSION,
        Some(&mut device),
        None,
        Some(&mut context),
    )
    .ok()?;
    Some((device?, context?))
}

struct MfHiResTimer(Option<HANDLE>);
impl MfHiResTimer {
    fn new() -> Self {
        let h = unsafe {
            CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                0x001F_0003,
            )
            .ok()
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
impl Drop for MfHiResTimer {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            unsafe {
                let _ = CloseHandle(h);
            }
        }
    }
}

struct MfGuard(bool);
impl Drop for MfGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe {
                let _ = MFShutdown();
            }
        }
    }
}

pub struct HwH264Encoder {
    mft: IMFTransform,
    codec_api: Option<ICodecAPI>,
    event_gen: Option<IMFMediaEventGenerator>,
    d3d_device: Option<ID3D11Device>,
    d3d_context: Option<ID3D11DeviceContext>,
    _dxgi_mgr: Option<IMFDXGIDeviceManager>,
    gpu_conv: Option<GpuColorConverter>,
    pub codec: HwCodec,
    pub d3d_bound: bool,
    async_pipeline: bool,
    width: usize,
    height: usize,
    fps: u32,
    frame_idx: u64,
    nv12: Vec<u8>,
    bgra_in_sample: Option<IMFSample>,
    bgra_in_buf: Option<IMFMediaBuffer>,
    bgra_in_cap: u32,
    out_sample: Option<IMFSample>,
    out_buf: Option<IMFMediaBuffer>,
    out_buf_cap: u32,
    need_input_tokens: u32,
    consecutive_unfed: u32,
    pending_out: std::collections::VecDeque<(Vec<u8>, bool)>,
    nal_pool: Vec<Vec<u8>>,
    last_clean_point: bool,
    out_buf_size: u32,
    out_provides_samples: bool,
    wait_timer: MfHiResTimer,
    // Must stay LAST so all COM/MF/D3D interfaces release BEFORE `MFShutdown()`.
    _mf_guard: MfGuard,
}

impl Drop for HwH264Encoder {
    fn drop(&mut self) {
        unsafe {
            // Safe cancel teardown for async/sync MFTs: flush queued work then end streaming.
            // Do NOT send MFT_MESSAGE_NOTIFY_END_OF_STREAM without draining METransformDrainComplete,
            // as Intel QSV async HEVC MFTs can stall/deadlock during release.
            use windows::Win32::Media::MediaFoundation::MFT_MESSAGE_TYPE;
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_TYPE(0x1000_0001), 0); // END_STREAMING
        }
    }
}

impl HwH264Encoder {
    pub fn open(width: u32, height: u32, fps: u32, bitrate_bps: u32) -> Result<Self, String> {
        Self::open_codec(HwCodec::H264, width, height, fps, bitrate_bps)
    }

    pub fn open_codec(
        codec: HwCodec,
        width: u32,
        height: u32,
        fps: u32,
        bitrate_bps: u32,
    ) -> Result<Self, String> {
        let pair = unsafe { create_own_d3d_device() };
        let (dev, ctx) = match pair {
            Some((d, c)) => (Some(d), Some(c)),
            None => (None, None),
        };
        Self::open_with_device(codec, dev, ctx, width, height, fps, bitrate_bps)
    }

    unsafe fn configure_mft_types(
        mft: &IMFTransform,
        codec: HwCodec,
        subtype: &windows::core::GUID,
        w: u32,
        h: u32,
        fps: u32,
        bitrate_bps: u32,
        full_color: bool,
        pre_codec_api: bool,
    ) -> Result<(u32, bool), String> {
        let apply_low_latency = |mft: &IMFTransform| {
            if let Ok(api) = mft.cast::<ICodecAPI>() {
                let _ = api.SetValue(&CODECAPI_AVLowLatencyMode, &windows_core::VARIANT::from(true));
                let _ = api.SetValue(&CODECAPI_AVEncCommonRateControlMode, &windows_core::VARIANT::from(eAVEncCommonRateControlMode_CBR.0 as u32));
                let _ = api.SetValue(&CODECAPI_AVEncCommonMeanBitRate, &windows_core::VARIANT::from(bitrate_bps));
                let _ = api.SetValue(&CODECAPI_AVEncCommonLowLatency, &windows_core::VARIANT::from(true));
                let _ = api.SetValue(&CODECAPI_AVEncCommonRealTime, &windows_core::VARIANT::from(true));
                let _ = api.SetValue(&CODECAPI_AVEncMPVDefaultBPictureCount, &windows_core::VARIANT::from(0u32));
                let _ = api.SetValue(&CODECAPI_AVEncVideoMaxNumRefFrame, &windows_core::VARIANT::from(1u32));
                let gop = (fps.saturating_mul(2)).clamp(60, 240);
                let _ = api.SetValue(&CODECAPI_AVEncMPVGOPSize, &windows_core::VARIANT::from(gop));
                let _ = api.SetValue(&CODECAPI_AVEncCommonQualityVsSpeed, &windows_core::VARIANT::from(0u32));
                let vbv = (bitrate_bps / 8 / fps.max(1)).saturating_mul(4).clamp(256 * 1024, 1024 * 1024);
                let _ = api.SetValue(&CODECAPI_AVEncCommonBufferSize, &windows_core::VARIANT::from(vbv));
                if codec == HwCodec::H264 {
                    let _ = api.SetValue(&CODECAPI_AVEncH264CABACEnable, &windows_core::VARIANT::from(true));
                }
            }
        };
        if pre_codec_api {
            apply_low_latency(mft);
        }

        let out_type: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
        out_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
        out_type.SetGUID(&MF_MT_SUBTYPE, subtype).map_err(|e| e.to_string())?;
        out_type.SetUINT32(&MF_MT_AVG_BITRATE, bitrate_bps).map_err(|e| e.to_string())?;
        out_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
        out_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1)).map_err(|e| e.to_string())?;
        out_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1)).map_err(|e| e.to_string())?;
        out_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
        if full_color {
            let _ = out_type.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
            let _ = out_type.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32);
            let _ = out_type.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
            let _ = out_type.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32);
            if codec == HwCodec::H264 {
                let lvl = if w >= 3840 && fps > 60 { 60u32 } else { 52u32 };
                let _ = out_type.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32);
                let _ = out_type.SetUINT32(&MF_MT_MPEG2_LEVEL, lvl);
            } else {
                let lvl = if w >= 3840 && fps > 60 { 180u32 } else if w >= 3840 { 156u32 } else { 153u32 };
                let _ = out_type.SetUINT32(&MF_MT_MPEG2_PROFILE, 1u32);
                let _ = out_type.SetUINT32(&MF_MT_MPEG2_LEVEL, lvl);
            }
        }
        if let Err(first_err) = mft.SetOutputType(0, &out_type, 0) {
            let _ = out_type.DeleteItem(&MF_MT_MPEG2_LEVEL);
            if mft.SetOutputType(0, &out_type, 0).is_err() {
                if codec == HwCodec::H264 && full_color {
                    let _ = out_type.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32);
                } else {
                    let _ = out_type.DeleteItem(&MF_MT_MPEG2_PROFILE);
                }
                if mft.SetOutputType(0, &out_type, 0).is_err() {
                    let _ = out_type.DeleteItem(&MF_MT_MPEG2_PROFILE);
                    let _ = out_type.DeleteItem(&MF_MT_YUV_MATRIX);
                    let _ = out_type.DeleteItem(&MF_MT_VIDEO_NOMINAL_RANGE);
                    let _ = out_type.DeleteItem(&MF_MT_VIDEO_PRIMARIES);
                    let _ = out_type.DeleteItem(&MF_MT_TRANSFER_FUNCTION);
                    mft.SetOutputType(0, &out_type, 0)
                        .map_err(|e| format!("SetOutputType ({}): {first_err} / {e}", codec.as_str(false)))?;
                }
            }
        }

        let build_in_type = |with_color: bool| -> Result<IMFMediaType, String> {
            let t: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
            t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12).map_err(|e| e.to_string())?;
            t.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
            t.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1)).map_err(|e| e.to_string())?;
            t.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1)).map_err(|e| e.to_string())?;
            t.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
            if with_color {
                let _ = t.SetUINT32(&MF_MT_YUV_MATRIX, MFVideoTransferMatrix_BT709.0 as u32);
                let _ = t.SetUINT32(&MF_MT_VIDEO_NOMINAL_RANGE, MFNominalRange_16_235.0 as u32);
                let _ = t.SetUINT32(&MF_MT_VIDEO_PRIMARIES, MFVideoPrimaries_BT709.0 as u32);
                let _ = t.SetUINT32(&MF_MT_TRANSFER_FUNCTION, MFVideoTransFunc_709.0 as u32);
            }
            Ok(t)
        };

        let mut in_ok = false;
        let mut last_in_err = String::new();
        for with_color in [full_color, false] {
            if let Ok(t) = build_in_type(with_color) {
                match mft.SetInputType(0, &t, 0) {
                    Ok(()) => { in_ok = true; break; }
                    Err(e) => last_in_err = format!("SetInputType(color={with_color}): {e}"),
                }
            }
        }
        if !in_ok {
            // NVIDIA NVENC MFTs sometimes require deriving NV12 from GetInputAvailableType().
            for i in 0..16u32 {
                let Ok(avail) = mft.GetInputAvailableType(0, i) else { break };
                if avail.GetGUID(&MF_MT_SUBTYPE).ok() == Some(MFVideoFormat_NV12) {
                    let _ = avail.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h));
                    let _ = avail.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1));
                    let _ = avail.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1));
                    let _ = avail.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32);
                    match mft.SetInputType(0, &avail, 0) {
                        Ok(()) => { in_ok = true; break; }
                        Err(e) => last_in_err = format!("SetInputType(avail#{i}): {e}"),
                    }
                }
            }
        }
        if !in_ok {
            return Err(last_in_err);
        }

        // Re-apply after SetInputType for drivers that require active media types first.
        apply_low_latency(mft);

        let stream_info: MFT_OUTPUT_STREAM_INFO = mft.GetOutputStreamInfo(0).unwrap_or_default();
        let out_provides = (stream_info.dwFlags & 0x100) != 0;
        let out_size = stream_info.cbSize.max(1024 * 1024);

        let _ = mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
        let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
        let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
        Ok((out_size, out_provides))
    }

    unsafe fn enum_hw_mfts(
        subtype: &windows::core::GUID,
        flags: windows::Win32::Media::MediaFoundation::MFT_ENUM_FLAG,
    ) -> Vec<IMFActivate> {
        let out_info = MFT_REGISTER_TYPE_INFO {
            guidMajorType: MFMediaType_Video,
            guidSubtype: *subtype,
        };
        let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
        let mut count: u32 = 0;
        let hr = MFTEnumEx(
            MFT_CATEGORY_VIDEO_ENCODER,
            flags,
            None,
            Some(&out_info),
            &mut activates,
            &mut count,
        );
        if hr.is_err() || activates.is_null() || count == 0 {
            if !activates.is_null() {
                CoTaskMemFree(Some(activates as *const _));
            }
            return Vec::new();
        }
        let slice = std::slice::from_raw_parts_mut(activates, count as usize);
        let out: Vec<IMFActivate> = slice.iter_mut().filter_map(|a| a.take()).collect();
        CoTaskMemFree(Some(activates as *const _));
        out
    }

    /// Opens the hardware encoder sharing the caller's DXGI capture `ID3D11Device` for true zero-copy!
    pub fn open_with_device(
        codec: HwCodec,
        d3d_device: Option<ID3D11Device>,
        d3d_context: Option<ID3D11DeviceContext>,
        width: u32,
        height: u32,
        fps: u32,
        bitrate_bps: u32,
    ) -> Result<Self, String> {
        let w = (width & !1).max(16);
        let h = (height & !1).max(16);
        let fps = fps.max(1);
        let subtype = match codec {
            HwCodec::H264 => MFVideoFormat_H264,
            HwCodec::Hevc => MFVideoFormat_HEVC,
        };
        unsafe {
            MFStartup(MF_VERSION, 0).map_err(|e| format!("MFStartup: {e}"))?;
            let async_flags = MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_ASYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER;
            let sync_flags = MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER;
            let mut candidates: Vec<(IMFActivate, bool)> = Self::enum_hw_mfts(&subtype, async_flags)
                .into_iter()
                .map(|a| (a, true))
                .collect();
            candidates.extend(
                Self::enum_hw_mfts(&subtype, sync_flags)
                    .into_iter()
                    .map(|a| (a, false)),
            );
            if candidates.is_empty() {
                drop(d3d_context);
                drop(d3d_device);
                let _ = MFShutdown();
                return Err(format!("No hardware {} encoder MFT found", codec.as_str(false)));
            }

            let dxgi_mgr = d3d_device.as_ref().and_then(|d| bind_dxgi_manager(d));
            let mut errors: Vec<String> = Vec::new();
            let mut chosen: Option<(IMFTransform, u32, bool, bool)> = None;

            // Pass 1: try D3D11 zero-copy binding across ALL candidate MFTs (never stop at first D3D bind failure!).
            // Pass 2: if all D3D-bound configs fail, try unbound HW MFT (still ~10x faster than CPU JPEG).
            for try_d3d in [true, false] {
                if try_d3d && dxgi_mgr.is_none() {
                    continue;
                }
                for (idx, (act, is_async)) in candidates.iter().enumerate() {
                    for (full_color, pre_api) in [(true, true), (false, true), (false, false)] {
                        let mft = match act.ActivateObject::<IMFTransform>() {
                            Ok(m) => m,
                            Err(e) => {
                                errors.push(format!("MFT#{idx}(async={is_async}) activate: {e}"));
                                break;
                            }
                        };
                        if let Ok(attrs) = mft.GetAttributes() {
                            if *is_async {
                                let _ = attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
                            }
                            let _ = attrs.SetUINT32(&MF_LOW_LATENCY, 1);
                        }
                        let mut d3d_bound = false;
                        if try_d3d {
                            if let Some(ref mgr) = dxgi_mgr {
                                if let Err(e) = mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, mgr.as_raw() as usize) {
                                    errors.push(format!("MFT#{idx} SetD3DManager: {e}"));
                                    break;
                                }
                                d3d_bound = true;
                            }
                        }
                        match Self::configure_mft_types(&mft, codec, &subtype, w, h, fps, bitrate_bps, full_color, pre_api) {
                            Ok((out_size, out_provides)) => {
                                chosen = Some((mft, out_size, out_provides, d3d_bound));
                                break;
                            }
                            Err(e) => {
                                errors.push(format!("MFT#{idx}(d3d={d3d_bound},c={full_color},pre={pre_api}): {e}"));
                            }
                        }
                    }
                    if chosen.is_some() {
                        break;
                    }
                }
                if chosen.is_some() {
                    break;
                }
            }

            if let Some((mft, out_buf_size, out_provides_samples, d3d_bound)) = chosen {
                let codec_api = mft.cast::<ICodecAPI>().ok();
                let event_gen = mft.cast::<IMFMediaEventGenerator>().ok();
                Ok(Self {
                    mft,
                    codec_api,
                    event_gen,
                    d3d_device,
                    d3d_context,
                    _dxgi_mgr: if d3d_bound { dxgi_mgr } else { None },
                    gpu_conv: None,
                    codec,
                    d3d_bound,
                    async_pipeline: false,
                    width: w as usize,
                    height: h as usize,
                    fps,
                    frame_idx: 0,
                    nv12: Vec::new(),
                    bgra_in_sample: None,
                    bgra_in_buf: None,
                    bgra_in_cap: 0,
                    out_sample: None,
                    out_buf: None,
                    out_buf_cap: 0,
                    need_input_tokens: 0,
                    consecutive_unfed: 0,
                    pending_out: std::collections::VecDeque::with_capacity(8),
                    nal_pool: Vec::with_capacity(8),
                    last_clean_point: false,
                    out_buf_size,
                    out_provides_samples,
                    wait_timer: MfHiResTimer::new(),
                    _mf_guard: MfGuard(true),
                })
            } else {
                drop(dxgi_mgr);
                drop(d3d_context);
                drop(d3d_device);
                let _ = MFShutdown();
                let detail = if errors.is_empty() {
                    format!("Failed to configure hardware {} encoder MFT", codec.as_str(false))
                } else {
                    errors.into_iter().take(3).collect::<Vec<_>>().join(" | ")
                };
                Err(detail)
            }
        }
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    pub fn request_keyframe(&mut self) {
        unsafe {
            if let Some(ref api) = self.codec_api {
                if api.SetValue(&CODECAPI_AVEncVideoForceKeyFrame, &windows_core::VARIANT::from(1u32)).is_ok() {
                    return;
                }
            }
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
        }
    }

    pub fn set_bitrate(&mut self, bitrate_bps: u32) -> bool {
        let Some(bps) = dynamic_bitrate_value(bitrate_bps) else { return false };
        unsafe {
            if let Some(ref api) = self.codec_api {
                let ok = api
                    .SetValue(&CODECAPI_AVEncCommonMeanBitRate, &windows_core::VARIANT::from(bps))
                    .is_ok();
                let vbv = (bps / 8 / self.fps.max(1)).saturating_mul(4).clamp(256 * 1024, 1024 * 1024);
                let _ = api.SetValue(&CODECAPI_AVEncCommonBufferSize, &windows_core::VARIANT::from(vbv));
                return ok;
            }
        }
        false
    }

    #[inline]
    pub fn set_async_pipeline(&mut self, enabled: bool) {
        self.async_pipeline = enabled;
    }

    #[inline]
    pub fn last_frame_is_keyframe(&self) -> bool {
        self.last_clean_point
    }

    #[cfg(test)]
    pub fn encode_d3d11_texture(
        &mut self,
        bgra_tex: &ID3D11Texture2D,
        in_w: u32,
        in_h: u32,
        out_nal: &mut Vec<u8>,
    ) -> Result<bool, String> {
        self.encode_d3d11_texture_rect_masked_ex(bgra_tex, in_w, in_h, None, &[], false, out_nal)
    }

    pub fn encode_d3d11_texture_rect_masked(
        &mut self,
        bgra_tex: &ID3D11Texture2D,
        in_w: u32,
        in_h: u32,
        source_rect: Option<RECT>,
        mask_rects: &[RECT],
        out_nal: &mut Vec<u8>,
    ) -> Result<bool, String> {
        // Use transient non-cached direct input view when unmasked (2x-8x faster on Intel UHD than
        // full-frame CopyResource!). Only copy into `bgra_copy_ring` when ClearView masks must mutate pixels.
        self.encode_d3d11_texture_rect_masked_ex(
            bgra_tex,
            in_w,
            in_h,
            source_rect,
            mask_rects,
            !mask_rects.is_empty(),
            out_nal,
        )
    }

    fn encode_d3d11_texture_rect_masked_ex(
        &mut self,
        bgra_tex: &ID3D11Texture2D,
        in_w: u32,
        in_h: u32,
        source_rect: Option<RECT>,
        mask_rects: &[RECT],
        force_copy: bool,
        out_nal: &mut Vec<u8>,
    ) -> Result<bool, String> {
        if !self.d3d_bound {
            return Err("D3D11 device manager not bound to encoder".into());
        }
        let (Some(dev), Some(ctx)) = (self.d3d_device.as_ref(), self.d3d_context.as_ref()) else {
            return Err("Encoder lacks shared D3D11 device/context".into());
        };
        if self
            .gpu_conv
            .as_ref()
            .is_none_or(|c| !c.matches(in_w, in_h, self.width as u32, self.height as u32))
        {
            self.gpu_conv = Some(GpuColorConverter::new(
                dev,
                ctx,
                in_w,
                in_h,
                self.width as u32,
                self.height as u32,
                self.fps,
            )?);
        }
        let conv = self.gpu_conv.as_mut().unwrap();
        conv.set_source_rect(source_rect);
        let nv12_tex = conv.convert_ex(bgra_tex, mask_rects, force_copy)?.clone();

        out_nal.clear();
        let dur_100ns = 10_000_000i64 / (self.fps.max(1) as i64);
        let ts_100ns = (self.frame_idx as i64) * dur_100ns;
        self.frame_idx += 1;

        unsafe {
            let surf_buf = MFCreateDXGISurfaceBuffer(&ID3D11Texture2D::IID, &nv12_tex, 0, false)
                .map_err(|e| format!("MFCreateDXGISurfaceBuffer: {e}"))?;
            let sample: IMFSample = MFCreateSample().map_err(|e| e.to_string())?;
            sample.AddBuffer(&surf_buf).map_err(|e| e.to_string())?;
            sample.SetSampleTime(ts_100ns).map_err(|e| e.to_string())?;
            sample.SetSampleDuration(dur_100ns).map_err(|e| e.to_string())?;
            self.submit_sample(&sample, out_nal)
        }
    }

    /// CPU-masked fallback path (reuses persistent MF input/output buffers).
    pub fn encode_bgra(&mut self, bgra: &[u8], out_nal: &mut Vec<u8>) -> Result<bool, String> {
        out_nal.clear();
        bgra_to_nv12(bgra, self.width, self.height, &mut self.nv12);
        let dur_100ns = 10_000_000i64 / (self.fps.max(1) as i64);
        let ts_100ns = (self.frame_idx as i64) * dur_100ns;
        self.frame_idx += 1;

        unsafe {
            let need = self.nv12.len() as u32;
            if self.bgra_in_buf.is_none() || self.bgra_in_cap < need {
                let mem = MFCreateMemoryBuffer(need).map_err(|e| e.to_string())?;
                let sample: IMFSample = MFCreateSample().map_err(|e| e.to_string())?;
                sample.AddBuffer(&mem).map_err(|e| e.to_string())?;
                self.bgra_in_buf = Some(mem);
                self.bgra_in_sample = Some(sample);
                self.bgra_in_cap = need;
            }
            let mem = self.bgra_in_buf.as_ref().unwrap();
            let sample = self.bgra_in_sample.as_ref().unwrap().clone();
            let mut ptr: *mut u8 = std::ptr::null_mut();
            mem.Lock(&mut ptr, None, None).map_err(|e| e.to_string())?;
            std::ptr::copy_nonoverlapping(self.nv12.as_ptr(), ptr, self.nv12.len());
            mem.Unlock().map_err(|e| e.to_string())?;
            mem.SetCurrentLength(need).map_err(|e| e.to_string())?;
            sample.SetSampleTime(ts_100ns).map_err(|e| e.to_string())?;
            sample.SetSampleDuration(dur_100ns).map_err(|e| e.to_string())?;
            self.submit_sample(&sample, out_nal)
        }
    }

    pub fn poll_output(&mut self, out_nal: &mut Vec<u8>) -> Result<bool, String> {
        out_nal.clear();
        if let Some((buf, kp)) = self.pending_out.pop_front() {
            out_nal.extend_from_slice(&buf);
            self.last_clean_point = kp;
            if self.nal_pool.len() < 8 {
                let mut recycle = buf;
                recycle.clear();
                self.nal_pool.push(recycle);
            }
            return Ok(true);
        }
        unsafe {
            if let Some(ev_gen) = self.event_gen.clone() {
                while let Ok(ev) = ev_gen.GetEvent(MF_EVENT_FLAG_NO_WAIT) {
                    let Ok(ev_type) = ev.GetType() else { continue };
                    if ev_type == METransformNeedInput.0 as u32 {
                        self.need_input_tokens = self.need_input_tokens.saturating_add(1).min(MAX_INPUT_TOKENS);
                    } else if ev_type == METransformHaveOutput.0 as u32 {
                        let mut tmp = self.nal_pool.pop().unwrap_or_default();
                        let mut kp = false;
                        if self.pull_output_ex(&mut tmp, &mut kp)? {
                            if out_nal.is_empty() {
                                *out_nal = tmp;
                                self.last_clean_point = kp;
                            } else {
                                queue_encoded_output(&mut self.pending_out, tmp, kp)?;
                            }
                        } else if self.nal_pool.len() < 8 {
                            tmp.clear();
                            self.nal_pool.push(tmp);
                        }
                    } else if ev_type == MEError.0 as u32 {
                        return Err("Hardware encoder reported MEError".into());
                    }
                }
                return Ok(!out_nal.is_empty());
            }
            let mut kp = false;
            let got = self.pull_output_ex(out_nal, &mut kp)?;
            if got {
                self.last_clean_point = kp;
            }
            Ok(got)
        }
    }

    unsafe fn submit_sample(&mut self, sample: &IMFSample, out_nal: &mut Vec<u8>) -> Result<bool, String> {
        let mut produced = false;
        if let Some((queued, kp)) = self.pending_out.pop_front() {
            out_nal.clear();
            out_nal.extend_from_slice(&queued);
            self.last_clean_point = kp;
            if self.nal_pool.len() < 8 {
                let mut recycle = queued;
                recycle.clear();
                self.nal_pool.push(recycle);
            }
            produced = true;
        }
        if let Some(ev_gen) = self.event_gen.clone() {
            let mut fed = false;
            let mut fed_at: Option<Instant> = None;
            if self.need_input_tokens > 0 {
                self.need_input_tokens -= 1;
                on_encoder_input_ready(&mut fed, &mut self.need_input_tokens, || {
                    self.mft.ProcessInput(0, sample, 0).map_err(|e| format!("ProcessInput: {e}"))
                })?;
                if fed {
                    fed_at = Some(Instant::now());
                }
            }
            let frame_budget_ms = (1000u64 / self.fps.max(1) as u64).clamp(8, 28);
            let feed_wait_ms = if self.frame_idx <= 2 {
                120u64
            } else if self.async_pipeline {
                frame_budget_ms.max(8)
            } else {
                frame_budget_ms.max(12)
            };
            let post_feed_out_wait = if self.async_pipeline && self.frame_idx > 2 {
                std::time::Duration::from_millis((frame_budget_ms / 4).clamp(1, 3))
            } else {
                std::time::Duration::from_millis(frame_budget_ms)
            };
            let deadline = Instant::now() + std::time::Duration::from_millis(feed_wait_ms);
            let mut spins = 0u32;
            while Instant::now() < deadline {
                match ev_gen.GetEvent(MF_EVENT_FLAG_NO_WAIT) {
                    Ok(ev) => {
                        spins = 0;
                        let Ok(ev_type) = ev.GetType() else { continue };
                        if ev_type == METransformNeedInput.0 as u32 {
                            on_encoder_input_ready(&mut fed, &mut self.need_input_tokens, || {
                                self.mft.ProcessInput(0, sample, 0).map_err(|e| format!("ProcessInput: {e}"))
                            })?;
                            if fed && fed_at.is_none() {
                                fed_at = Some(Instant::now());
                            }
                        } else if ev_type == METransformHaveOutput.0 as u32 {
                            if !produced {
                                let mut kp = false;
                                if self.pull_output_ex(out_nal, &mut kp)? {
                                    self.last_clean_point = kp;
                                    produced = true;
                                }
                            } else {
                                let mut extra = self.nal_pool.pop().unwrap_or_default();
                                let mut ekp = false;
                                if self.pull_output_ex(&mut extra, &mut ekp)? {
                                    queue_encoded_output(&mut self.pending_out, extra, ekp)?;
                                } else if self.nal_pool.len() < 8 {
                                    extra.clear();
                                    self.nal_pool.push(extra);
                                }
                            }
                        } else if ev_type == MEError.0 as u32 {
                            return Err("Hardware encoder reported MEError".into());
                        }
                    }
                    Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => {
                        let waited_full = fed_at.is_some_and(|t| t.elapsed() >= post_feed_out_wait);
                        if should_exit_submit_wait(
                            fed,
                            produced,
                            self.frame_idx,
                            self.need_input_tokens,
                            self.async_pipeline,
                            waited_full,
                        ) {
                            return classify_submission(fed, produced, &mut self.consecutive_unfed);
                        }
                        if spins < 16 {
                            spins += 1;
                            std::hint::spin_loop();
                        } else if spins < 28 {
                            spins += 1;
                            std::thread::yield_now();
                        } else {
                            self.wait_timer.wait_us(250);
                        }
                    }
                    Err(e) => return Err(format!("GetEvent failed: {e}")),
                }
            }
            return classify_submission(fed, produced, &mut self.consecutive_unfed);
        }

        self.mft.ProcessInput(0, sample, 0).map_err(|e| format!("ProcessInput: {e}"))?;
        let mut kp = false;
        if !produced {
            produced = self.pull_output_ex(out_nal, &mut kp)?;
            if produced {
                self.last_clean_point = kp;
            }
        }
        if produced {
            for _ in 0..3 {
                let mut extra = self.nal_pool.pop().unwrap_or_default();
                let mut ekp = false;
                if self.pull_output_ex(&mut extra, &mut ekp)? {
                    queue_encoded_output(&mut self.pending_out, extra, ekp)?;
                } else {
                    if self.nal_pool.len() < 8 {
                        extra.clear();
                        self.nal_pool.push(extra);
                    }
                    break;
                }
            }
        } else {
            produced = self.pull_output_ex(out_nal, &mut kp)?;
            if produced {
                self.last_clean_point = kp;
            }
        }
        Ok(produced)
    }

    unsafe fn pull_output_ex(&mut self, out_nal: &mut Vec<u8>, is_keyframe: &mut bool) -> Result<bool, String> {
        *is_keyframe = false;
        let mut odb = MFT_OUTPUT_DATA_BUFFER::default();
        let manual_sample = if !self.out_provides_samples {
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
        let hr = self.mft.ProcessOutput(0, std::slice::from_mut(&mut odb), &mut status);
        let _events = std::mem::ManuallyDrop::into_inner(odb.pEvents);
        if let Err(e) = hr {
            if manual_sample {
                let _ = std::mem::ManuallyDrop::into_inner(odb.pSample);
            }
            if e.code() == MF_E_TRANSFORM_NEED_MORE_INPUT {
                return Ok(false);
            }
            if e.code() == MF_E_TRANSFORM_STREAM_CHANGE {
                if let Ok(new_type) = self.mft.GetOutputAvailableType(0, 0) {
                    let _ = self.mft.SetOutputType(0, &new_type, 0);
                    if let Ok(info) = self.mft.GetOutputStreamInfo(0) {
                        self.out_provides_samples = (info.dwFlags & 0x100) != 0;
                        self.out_buf_size = info.cbSize.max(1024 * 1024);
                    }
                }
                return Ok(false);
            }
            return Err(format!("ProcessOutput: {e}"));
        }
        let mut got = false;
        if let Some(os) = std::mem::ManuallyDrop::into_inner(odb.pSample) {
            const MF_CLEAN_POINT: windows::core::GUID =
                windows::core::GUID::from_u128(0x9cdf01d8_a0f0_43ba_b077_eaa06cbd728a);
            if let Ok(cp) = os.GetUINT32(&MF_CLEAN_POINT) {
                *is_keyframe = cp != 0;
            }
            if let Ok(buf) = os.ConvertToContiguousBuffer() {
                let mut p: *mut u8 = std::ptr::null_mut();
                let mut cur_len: u32 = 0;
                if buf.Lock(&mut p, None, Some(&mut cur_len)).is_ok() {
                    if cur_len > 0 && !p.is_null() {
                        out_nal.clear();
                        out_nal.extend_from_slice(std::slice::from_raw_parts(p, cur_len as usize));
                        got = true;
                    }
                    let _ = buf.Unlock();
                }
            }
        }
        Ok(got)
    }

    pub fn drain(&mut self, out_nal: &mut Vec<u8>) {
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_DRAIN, 0);
            if let Some(ev_gen) = self.event_gen.clone() {
                let deadline = Instant::now() + std::time::Duration::from_millis(300);
                while Instant::now() < deadline {
                    match ev_gen.GetEvent(MF_EVENT_FLAG_NO_WAIT) {
                        Ok(ev) => {
                            if ev.GetType().ok() == Some(METransformHaveOutput.0 as u32) {
                                let mut kp = false;
                                if let Ok(true) = self.pull_output_ex(out_nal, &mut kp) {
                                    self.last_clean_point = kp;
                                    return;
                                }
                            }
                        }
                        Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => {
                            self.wait_timer.wait_us(1500);
                        }
                        Err(_) => break,
                    }
                }
            } else {
                let mut kp = false;
                if self.pull_output_ex(out_nal, &mut kp).ok() == Some(true) {
                    self.last_clean_point = kp;
                }
            }
        }
    }
}

pub fn probe_and_benchmark_h264() -> (bool, Option<f32>, Option<usize>, Option<String>) {
    let mut enc = match HwH264Encoder::open(640, 360, 30, 2_000_000) {
        Ok(e) => e,
        Err(err) => return (false, None, None, Some(err)),
    };
    let d3d_note = if enc.d3d_bound { "d3d11=true" } else { "d3d11=false" };
    let mut nal = Vec::new();
    let t0 = Instant::now();

    // Test the real GPU D3D11 zero-copy path first when D3D11-bound (NVENC rejects raw CPU buffers in some configs!).
    if enc.d3d_bound {
        if let Some(dev) = enc.d3d_device.clone() {
            let tex_desc = D3D11_TEXTURE2D_DESC {
                Width: 640,
                Height: 360,
                MipLevels: 1,
                ArraySize: 1,
                Format: windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut tex_opt: Option<ID3D11Texture2D> = None;
            if unsafe { dev.CreateTexture2D(&tex_desc, None, Some(&mut tex_opt)) }.is_ok() {
                if let Some(tex) = tex_opt {
                    let mut gpu_err: Option<String> = None;
                    for _ in 0..10u8 {
                        match enc.encode_d3d11_texture_rect_masked(&tex, 640, 360, None, &[], &mut nal) {
                            Ok(true) if !nal.is_empty() => {
                                let ms = (t0.elapsed().as_secs_f32() * 10.0).round() / 10.0;
                                return (true, Some(ms), Some(nal.len()), None);
                            }
                            Ok(_) => continue,
                            Err(e) => { gpu_err = Some(e); break; }
                        }
                    }
                    enc.drain(&mut nal);
                    if !nal.is_empty() {
                        let ms = (t0.elapsed().as_secs_f32() * 10.0).round() / 10.0;
                        return (true, Some(ms), Some(nal.len()), None);
                    }
                    if let Some(e) = gpu_err {
                        return (true, None, None, Some(format!("{d3d_note}(0copy): {e}")));
                    }
                    return (true, None, None, Some(format!("{d3d_note}(0copy): MFT opened, no NAL emitted within drain window")));
                }
            }
        }
    }

    let mut bgra = vec![0x40u8; 640 * 360 * 4];
    for i in 0..10u8 {
        bgra[0] = i.wrapping_mul(23);
        match enc.encode_bgra(&bgra, &mut nal) {
            Ok(true) if !nal.is_empty() => {
                let ms = (t0.elapsed().as_secs_f32() * 10.0).round() / 10.0;
                return (true, Some(ms), Some(nal.len()), None);
            }
            Ok(_) => continue,
            Err(e) => return (true, None, None, Some(format!("{d3d_note}: {e}"))),
        }
    }
    enc.drain(&mut nal);
    if !nal.is_empty() {
        let ms = (t0.elapsed().as_secs_f32() * 10.0).round() / 10.0;
        return (true, Some(ms), Some(nal.len()), None);
    }
    (true, None, None, Some(format!("{d3d_note}: Hardware MFT opened, no NAL emitted within drain window")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;

    #[test]
    fn encoded_backlog_preserves_references_and_reports_overflow() {
        let mut pending = std::collections::VecDeque::new();
        for frame in 0..MAX_PENDING_OUTPUTS {
            queue_encoded_output(&mut pending, vec![frame as u8], frame == 0).unwrap();
        }
        assert!(queue_encoded_output(&mut pending, vec![99], false).is_err());
        assert_eq!(pending.len(), MAX_PENDING_OUTPUTS);
        for frame in 0..MAX_PENDING_OUTPUTS {
            assert_eq!(pending.pop_front(), Some((vec![frame as u8], frame == 0)));
        }
    }

    #[test]
    fn dynamic_bitrate_accepts_adaptive_floor_without_silent_clamping() {
        assert_eq!(dynamic_bitrate_value(1_000_000), Some(1_000_000));
        assert_eq!(dynamic_bitrate_value(1_499_999), Some(1_499_999));
        assert_eq!(dynamic_bitrate_value(999_999), None);
        assert_eq!(dynamic_bitrate_value(100_000_001), None);
    }

    #[test]
    fn queued_output_cannot_hide_unaccepted_input() {
        let mut streak = 0;
        for _ in 0..(MAX_CONSECUTIVE_UNFED - 1) {
            assert!(classify_submission(false, true, &mut streak).unwrap());
        }
        assert!(classify_submission(false, true, &mut streak).is_err());
        assert_eq!(streak, MAX_CONSECUTIVE_UNFED);
        assert!(!classify_submission(true, false, &mut streak).unwrap());
        assert_eq!(streak, 0);
        assert!(classify_submission(true, true, &mut streak).unwrap());
    }

    #[test]
    fn submit_wait_only_early_exits_on_tokens_during_priming() {
        assert!(!should_exit_submit_wait(false, true, 1, 2, false, true));
        assert!(should_exit_submit_wait(true, true, 10, 0, false, false));
        assert!(should_exit_submit_wait(true, false, 1, 2, false, false));
        assert!(should_exit_submit_wait(true, false, 2, 1, false, false));
        // Sync/bench mode must NOT exit early in steady state just because input tokens are queued.
        assert!(!should_exit_submit_wait(true, false, 3, 2, false, false));
        assert!(should_exit_submit_wait(true, false, 3, 2, false, true));
        // Live async pipeline mode overlaps GPU encode with capture immediately when tokens are queued.
        assert!(should_exit_submit_wait(true, false, 3, 2, true, false));
        assert!(!should_exit_submit_wait(true, false, 3, 0, true, false));
    }

    #[test]
    fn delayed_input_event_submits_once_accumulates_tokens_and_propagates_failure() {
        let mut fed = false;
        let mut tokens = 0;
        let mut submitted = 0;
        let mut streak = 0;
        // Transient unfed frame with pending output does not kill the encoder until repeated stalls.
        assert!(classify_submission(fed, true, &mut streak).unwrap());
        assert_eq!(streak, 1);
        on_encoder_input_ready(&mut fed, &mut tokens, || { submitted += 1; Ok(()) }).unwrap();
        assert!(classify_submission(fed, true, &mut streak).unwrap());
        assert_eq!(streak, 0);
        for _ in 0..(MAX_INPUT_TOKENS + 2) {
            on_encoder_input_ready(&mut fed, &mut tokens, || { submitted += 1; Ok(()) }).unwrap();
        }
        assert_eq!(submitted, 1);
        assert_eq!(tokens, MAX_INPUT_TOKENS);
        fed = false;
        assert_eq!(on_encoder_input_ready(&mut fed, &mut tokens, || Err("injected ProcessInput failure".into())), Err("injected ProcessInput failure".into()));
        assert!(!fed);
        for _ in 0..(MAX_CONSECUTIVE_UNFED - 1) {
            assert!(classify_submission(fed, false, &mut streak).is_ok());
        }
        assert!(classify_submission(fed, true, &mut streak).is_err());
    }

    #[test]
    fn bgra_to_nv12_produces_valid_buffer_size() {
        let bgra = vec![128u8; 64 * 48 * 4];
        let mut nv12 = Vec::new();
        bgra_to_nv12(&bgra, 64, 48, &mut nv12);
        assert_eq!(nv12.len(), 64 * 48 * 3 / 2);
    }

    #[test]
    fn hw_h264_probe_runs_without_panic() {
        let (openable, ms, bytes, err) = probe_and_benchmark_h264();
        println!("HW H.264 D3D11 probe: openable={openable}, ms={ms:?}, bytes={bytes:?}, err={err:?}");
        if let Some(n) = bytes {
            assert!(n > 0);
        }
    }

    #[test]
    fn gpu_zero_copy_videoprocessor_vs_cpu_1080p_benchmark() {
        let (w, h) = (1920u32, 1080u32);
        // 1. CPU BT.601 BGRA -> NV12 benchmark
        let bgra = vec![0x60u8; (w * h * 4) as usize];
        let mut nv12 = Vec::new();
        let t_cpu = Instant::now();
        for _ in 0..5 {
            bgra_to_nv12(&bgra, w as usize, h as usize, &mut nv12);
        }
        let cpu_ms = t_cpu.elapsed().as_secs_f64() * 1000.0 / 5.0;

        // 2. GPU D3D11 VideoProcessor BGRA -> NV12 + Zero-Copy DXGI Surface H.264 encode
        let mut enc = match HwH264Encoder::open_codec(HwCodec::H264, w, h, 60, 8_000_000) {
            Ok(e) => e,
            Err(e) => {
                println!("BENCH SKIP (no HW encoder): {e}");
                return;
            }
        };
        let (Some(dev), Some(_ctx)) = (enc.d3d_device.clone(), enc.d3d_context.clone()) else {
            println!("BENCH SKIP (no D3D11 device)");
            return;
        };
        let tex_desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut bgra_tex: Option<ID3D11Texture2D> = None;
        unsafe {
            dev.CreateTexture2D(&tex_desc, None, Some(&mut bgra_tex)).expect("create 1080p BGRA tex");
        }
        let bgra_tex = bgra_tex.unwrap();
        let mut nal = Vec::new();
        let t_gpu = Instant::now();
        let mut emitted = 0usize;
        let mut last_err = None;
        for _ in 0..8 {
            match enc.encode_d3d11_texture(&bgra_tex, w, h, &mut nal) {
                Ok(true) if !nal.is_empty() => {
                    emitted += 1;
                    let has_start = nal.windows(4).any(|x| x == [0, 0, 0, 1])
                        || nal.windows(3).any(|x| x == [0, 0, 1]);
                    assert!(has_start, "Zero-copy GPU H.264 missing Annex-B start code");
                }
                Ok(_) => {}
                Err(e) => {
                    last_err = Some(e);
                    break;
                }
            }
        }
        let gpu_ms = t_gpu.elapsed().as_secs_f64() * 1000.0 / 8.0;
        println!(
            "1080p BENCHMARK -> CPU_bgra_to_nv12={cpu_ms:.2} ms/frame | GPU_0copy_VP+QSV={gpu_ms:.2} ms/frame | emitted={emitted} | err={last_err:?}"
        );
        assert!(last_err.is_none(), "GPU 0-copy error: {last_err:?}");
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
    fn bench_encode_matrix() {
        use std::io::Write;
        let dump_dir = std::env::var("PL_BENCH_DUMP").ok().filter(|s| !s.is_empty());
        if let Some(ref d) = dump_dir {
            let _ = std::fs::create_dir_all(d);
        }
        let filter = std::env::var("PL_BENCH_FILTER").unwrap_or_default().to_ascii_lowercase();
        let bench_copy = std::env::var("PL_BENCH_COPY").ok().is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let res_list = [(1280u32, 720u32), (1920, 1080), (2560, 1440), (3840, 2160)];
        let fps_list = [30u32, 60, 90, 120];
        let codecs = [HwCodec::H264, HwCodec::Hevc];
        let timer = MfHiResTimer::new();

        for codec in codecs {
            let cname = match codec {
                HwCodec::H264 => "h264",
                HwCodec::Hevc => "hevc",
            };
            for &(w, h) in &res_list {
                for &fps in &fps_list {
                    let tag = format!("{cname}_{w}x{h}_{fps}");
                    if !filter.is_empty() && !tag.contains(&filter) {
                        continue;
                    }
                    let base_bps: u32 = match (w, fps) {
                        (1280, f) => 6_000_000 + f * 50_000,
                        (1920, f) => 12_000_000 + f * 120_000,
                        (2560, f) => 22_000_000 + f * 200_000,
                        _ => 38_000_000 + fps * 250_000,
                    };
                    let bps = if codec == HwCodec::Hevc { (base_bps * 3) / 4 } else { base_bps }.min(65_000_000);
                    let mut enc = match HwH264Encoder::open_codec(codec, w, h, fps, bps) {
                        Ok(e) => e,
                        Err(e) => {
                            println!(
                                "BENCH_ENC {{\"tag\":\"{tag}\",\"status\":\"UNSUPPORTED\",\"err\":\"{}\"}}",
                                e.replace('"', "'")
                            );
                            continue;
                        }
                    };
                    let (Some(dev), Some(ctx)) = (enc.d3d_device.clone(), enc.d3d_context.clone()) else {
                        println!("BENCH_ENC {{\"tag\":\"{tag}\",\"status\":\"NO_D3D11\"}}");
                        continue;
                    };
                    let tex_desc = D3D11_TEXTURE2D_DESC {
                        Width: w,
                        Height: h,
                        MipLevels: 1,
                        ArraySize: 1,
                        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                        Usage: D3D11_USAGE_DEFAULT,
                        BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                        CPUAccessFlags: 0,
                        MiscFlags: 0,
                    };
                    let mut tex_opt: Option<ID3D11Texture2D> = None;
                    let mut rtv_opt: Option<ID3D11RenderTargetView> = None;
                    unsafe {
                        if dev.CreateTexture2D(&tex_desc, None, Some(&mut tex_opt)).is_err() {
                            println!("BENCH_ENC {{\"tag\":\"{tag}\",\"status\":\"TEX_FAIL\"}}");
                            continue;
                        }
                        if let Some(ref t) = tex_opt {
                            let _ = dev.CreateRenderTargetView(t, None, Some(&mut rtv_opt));
                        }
                    }
                    let bgra_tex = tex_opt.unwrap();
                    let rtv = rtv_opt.unwrap();
                    let mut nal = Vec::with_capacity(512 * 1024);

                    // Warmup 20 frames (unmeasured)
                    let mut ok = true;
                    for i in 0..20u32 {
                        let c = (i as f32 * 0.05) % 1.0;
                        let col = [c, 0.25 + (1.0 - c) * 0.5, 0.4, 1.0];
                        unsafe { ctx.ClearRenderTargetView(&rtv, &col); }
                        if enc.encode_d3d11_texture(&bgra_tex, w, h, &mut nal).is_err() {
                            ok = false;
                            break;
                        }
                    }
                    if !ok {
                        println!("BENCH_ENC {{\"tag\":\"{tag}\",\"status\":\"WARMUP_FAIL\"}}");
                        continue;
                    }

                    enc.request_keyframe();
                    let measure_frames: usize = if fps >= 90 { 120 } else { 90 };
                    let frame_us = 1_000_000u64 / fps as u64;
                    let mut enc_ms = Vec::with_capacity(measure_frames);
                    let mut total_bytes: u64 = 0;
                    let mut emitted: usize = 0;
                    let mut max_frame_bytes: usize = 0;
                    let mut err_str: Option<String> = None;
                    let mut dump_buf = if dump_dir.is_some() { Vec::with_capacity(4 * 1024 * 1024) } else { Vec::new() };
                    let wall_start = Instant::now();
                    for i in 0..measure_frames {
                        if wall_start.elapsed() > std::time::Duration::from_secs(6) {
                            break;
                        }
                        let t0 = Instant::now();
                        let c = ((i * 7) % 255) as f32 / 255.0;
                        let col = [c * 0.8, ((i * 13) % 255) as f32 / 255.0 * 0.6, (1.0 - c) * 0.9, 1.0];
                        unsafe { ctx.ClearRenderTargetView(&rtv, &col); }
                        match enc.encode_d3d11_texture_rect_masked_ex(&bgra_tex, w, h, None, &[], bench_copy, &mut nal) {
                            Ok(true) if !nal.is_empty() => {
                                enc_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
                                emitted += 1;
                                total_bytes += nal.len() as u64;
                                if nal.len() > max_frame_bytes {
                                    max_frame_bytes = nal.len();
                                }
                                if dump_dir.is_some() {
                                    dump_buf.extend_from_slice(&(nal.len() as u32).to_le_bytes());
                                    dump_buf.extend_from_slice(&nal);
                                }
                            }
                            Ok(_) => {}
                            Err(e) => {
                                err_str = Some(e);
                                break;
                            }
                        }
                        let el_us = t0.elapsed().as_micros() as u64;
                        if el_us < frame_us {
                            timer.wait_us(frame_us - el_us);
                        }
                    }
                    let wall_s = wall_start.elapsed().as_secs_f64().max(0.001);
                    let achieved_fps = emitted as f64 / wall_s;
                    let avg_kbps = (total_bytes as f64 * 8.0 / 1000.0) / wall_s;
                    enc_ms.sort_by(|a, b| a.total_cmp(b));
                    let p50 = pct(&enc_ms, 0.50);
                    let p95 = pct(&enc_ms, 0.95);
                    let p99 = pct(&enc_ms, 0.99);
                    let mx = enc_ms.last().copied().unwrap_or(0.0);
                    let cap_ok = err_str.is_none() && achieved_fps >= (fps as f64) * 0.90 && emitted >= (measure_frames * 85) / 100;
                    let status = if err_str.is_some() { "ERR" } else if cap_ok { "PASS" } else { "HW-CAPPED" };
                    if let Some(ref d) = dump_dir {
                        if !dump_buf.is_empty() {
                            let p = std::path::Path::new(d).join(format!("{tag}.bin"));
                            if let Ok(mut f) = std::fs::File::create(p) {
                                let _ = f.write_all(&dump_buf);
                            }
                        }
                    }
                    println!(
                        "BENCH_ENC {{\"tag\":\"{tag}\",\"codec\":\"{cname}\",\"w\":{w},\"h\":{h},\"target_fps\":{fps},\"achieved_fps\":{achieved_fps:.1},\"emitted\":{emitted},\"submitted\":{measure_frames},\"enc_p50_ms\":{p50:.2},\"enc_p95_ms\":{p95:.2},\"enc_p99_ms\":{p99:.2},\"enc_max_ms\":{mx:.2},\"avg_kbps\":{avg_kbps:.0},\"max_kb\":{:.1},\"status\":\"{status}\"}}",
                        max_frame_bytes as f64 / 1024.0
                    );
                }
            }
        }
    }
}
