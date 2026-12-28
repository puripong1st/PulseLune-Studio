//! D3D11 VideoProcessor -> 8-slot `D3D11_RESOURCE_MISC_SHARED` BGRA8 zero-copy ring buffer
//! for `OBS_SOURCE_CUSTOM_DRAW` (`gs_texture_open_shared`), matching `moonlight-obs-main`.
//!
//! Keeps decoded video frames 100% in VRAM (0 staging readback, 0 CPU memcpy, 0 PCIe re-upload).

use std::ffi::c_void;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use windows::core::{Interface, GUID};
use windows::Win32::Foundation::{HANDLE, RECT};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709, DXGI_COLOR_SPACE_YCBCR_FULL_G22_LEFT_P709,
    DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_RATIONAL,
    DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIAdapter1, IDXGIDevice, IDXGIFactory1, IDXGIResource,
};

pub const SHARED_SLOT_COUNT: usize = 8;

/// `D3D11_DECODER_PROFILE_HEVC_VLD_MAIN` ({5b11d51b-2f4c-4452-bcc3-09f2a1160cc0})
const HEVC_VLD_MAIN_GUID: GUID = GUID::from_u128(0x5b11d51b_2f4c_4452_bcc3_09f2a1160cc0);

/// Match OBS's active `ID3D11Device*` (from `gs_get_device_obj()`) to its `IDXGIAdapter1` by LUID.
pub unsafe fn detect_obs_d3d11_adapter(obs_d3d11_dev: *mut c_void) -> Option<IDXGIAdapter1> {
    if obs_d3d11_dev.is_null() {
        return None;
    }
    // Borrow OBS's ID3D11Device without taking ownership (addref via ManuallyDrop clone!).
    let borrowed = std::mem::ManuallyDrop::new(ID3D11Device::from_raw(obs_d3d11_dev));
    let dxgi_dev: IDXGIDevice = borrowed.cast().ok()?;
    let obs_adapter = dxgi_dev.GetAdapter().ok()?;
    let obs_desc = obs_adapter.GetDesc().ok()?;
    let target_luid = obs_desc.AdapterLuid;

    let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
    for idx in 0..16u32 {
        let Ok(cand) = factory.EnumAdapters1(idx) else {
            break;
        };
        if let Ok(desc) = cand.GetDesc1() {
            if desc.AdapterLuid.LowPart == target_luid.LowPart
                && desc.AdapterLuid.HighPart == target_luid.HighPart
            {
                return Some(cand);
            }
        }
    }
    None
}

/// Fast DXVA profile check (<2 ms) to avoid spinning up a dummy HEVC MFT on unsupported GPUs.
pub unsafe fn probe_hevc_dxva_on_device(dev: &ID3D11Device) -> bool {
    let Ok(video_dev) = dev.cast::<ID3D11VideoDevice>() else {
        return false;
    };
    let count = video_dev.GetVideoDecoderProfileCount();
    for i in 0..count {
        if let Ok(guid) = video_dev.GetVideoDecoderProfile(i) {
            if guid == HEVC_VLD_MAIN_GUID {
                return true;
            }
        }
    }
    false
}

#[derive(Debug, Clone, Copy)]
pub struct ZeroCopyFrame {
    pub slot: usize,
    pub shared_handle: u32,
    pub generation: u64,
    pub width: u32,
    pub height: u32,
}

pub enum ZeroCopySubmit {
    Ready {
        frame: ZeroCopyFrame,
        completed_pending: Option<ZeroCopyFrame>,
    },
    /// GPU blit is still in flight on the fence query — caller defers publish until complete.
    Deferred,
}

pub struct D3D11ZeroCopy {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    video_dev: ID3D11VideoDevice,
    video_ctx: ID3D11VideoContext,
    vp_enum: ID3D11VideoProcessorEnumerator,
    vp: ID3D11VideoProcessor,
    _textures: [ID3D11Texture2D; SHARED_SLOT_COUNT],
    output_views: [ID3D11VideoProcessorOutputView; SHARED_SLOT_COUNT],
    handles: [u32; SHARED_SLOT_COUNT],
    queries: [ID3D11Query; SHARED_SLOT_COUNT],
    slot_pending: [bool; SHARED_SLOT_COUNT],
    pending_frames: [Option<ZeroCopyFrame>; SHARED_SLOT_COUNT],
    input_view_cache: Vec<(usize, u32, ID3D11VideoProcessorInputView)>,
    next_slot: usize,
    generation: u64,
    in_w: u32,
    in_h: u32,
    out_w: u32,
    out_h: u32,
    last_full_range: Option<bool>,
    last_crop: Option<(u32, u32)>,
    frame_interval_us: u64,
    reserved_mask: Arc<AtomicU32>,
}

unsafe impl Send for D3D11ZeroCopy {}

impl D3D11ZeroCopy {
    pub fn new(
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        in_w: u32,
        in_h: u32,
        out_w: u32,
        out_h: u32,
        fps: u32,
        reserved_mask: Arc<AtomicU32>,
        generation: u64,
    ) -> Result<Self, String> {
        let iw = in_w.max(16);
        let ih = in_h.max(16);
        let ow = (out_w & !1).max(16);
        let oh = (out_h & !1).max(16);
        unsafe {
            let video_dev: ID3D11VideoDevice = device
                .cast()
                .map_err(|e| format!("ID3D11VideoDevice: {e}"))?;
            let video_ctx: ID3D11VideoContext = context
                .cast()
                .map_err(|e| format!("ID3D11VideoContext: {e}"))?;
            let rate = DXGI_RATIONAL {
                Numerator: fps.max(1),
                Denominator: 1,
            };
            let content_desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
                InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
                InputFrameRate: rate,
                InputWidth: iw,
                InputHeight: ih,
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
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: D3D11_RESOURCE_MISC_SHARED.0 as u32,
            };
            let ov_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 },
                },
            };
            let q_desc = D3D11_QUERY_DESC {
                Query: D3D11_QUERY_EVENT,
                MiscFlags: 0,
            };

            let mut texs = Vec::with_capacity(SHARED_SLOT_COUNT);
            let mut ovs = Vec::with_capacity(SHARED_SLOT_COUNT);
            let mut handles = [0u32; SHARED_SLOT_COUNT];
            let mut queries = Vec::with_capacity(SHARED_SLOT_COUNT);
            for slot_handles in handles.iter_mut() {
                let mut t = None;
                device
                    .CreateTexture2D(&tex_desc, None, Some(&mut t))
                    .map_err(|e| format!("CreateTexture2D shared BGRA8: {e}"))?;
                let tex = t.ok_or("Missing shared BGRA8 texture")?;
                let dxgi_res: IDXGIResource = tex
                    .cast()
                    .map_err(|e| format!("IDXGIResource: {e}"))?;
                let h: HANDLE = dxgi_res
                    .GetSharedHandle()
                    .map_err(|e| format!("GetSharedHandle: {e}"))?;
                let h_u32 = h.0 as usize as u32;
                if h_u32 == 0 {
                    return Err("Shared handle is NULL".into());
                }
                *slot_handles = h_u32;
                let mut ov = None;
                video_dev
                    .CreateVideoProcessorOutputView(&tex, &vp_enum, &ov_desc, Some(&mut ov))
                    .map_err(|e| format!("CreateVideoProcessorOutputView: {e}"))?;
                ovs.push(ov.ok_or("Missing BGRA8 VPOV")?);

                let mut q = None;
                device
                    .CreateQuery(&q_desc, Some(&mut q))
                    .map_err(|e| format!("CreateQuery EVENT: {e}"))?;
                queries.push(q.ok_or("Missing D3D11_QUERY_EVENT")?);
                texs.push(tex);
            }

            let src_rect = RECT {
                left: 0,
                top: 0,
                right: ow as i32,
                bottom: oh as i32,
            };
            video_ctx.VideoProcessorSetStreamSourceRect(&vp, 0, true, Some(&src_rect));
            video_ctx.VideoProcessorSetStreamDestRect(&vp, 0, true, Some(&src_rect));
            video_ctx.VideoProcessorSetOutputTargetRect(&vp, true, Some(&src_rect));
            video_ctx.VideoProcessorSetStreamAutoProcessingMode(&vp, 0, false);

            Ok(Self {
                device: device.clone(),
                context: context.clone(),
                video_dev,
                video_ctx,
                vp_enum,
                vp,
                _textures: texs.try_into().map_err(|_| "Shared texture ring init")?,
                output_views: ovs.try_into().map_err(|_| "VPOV ring init")?,
                handles,
                queries: queries.try_into().map_err(|_| "Query ring init")?,
                slot_pending: [false; SHARED_SLOT_COUNT],
                pending_frames: [None; SHARED_SLOT_COUNT],
                input_view_cache: Vec::with_capacity(16),
                next_slot: 0,
                generation,
                in_w: iw,
                in_h: ih,
                out_w: ow,
                out_h: oh,
                last_full_range: None,
                last_crop: None,
                frame_interval_us: 1_000_000 / (fps.max(1) as u64),
                reserved_mask,
            })
        }
    }

    pub fn matches(&self, in_w: u32, in_h: u32, out_w: u32, out_h: u32) -> bool {
        self.in_w == in_w.max(16)
            && self.in_h == in_h.max(16)
            && self.out_w == (out_w & !1).max(16)
            && self.out_h == (out_h & !1).max(16)
    }

    pub fn process_nv12_texture(
        &mut self,
        src_tex: &ID3D11Texture2D,
        array_slice: u32,
        crop_w: u32,
        crop_h: u32,
        full_range: bool,
    ) -> Result<ZeroCopySubmit, String> {
        // Harvest any previously deferred GPU blit slots whose event query fence has completed
        // (matching `moonlight-obs-main/src/stream/d3d11-zerocopy.cpp`).
        let mut completed_pending: Option<ZeroCopyFrame> = None;
        for idx in 0..SHARED_SLOT_COUNT {
            if !self.slot_pending[idx] {
                continue;
            }
            let mut done: i32 = 0;
            let hr = unsafe {
                self.context.GetData(
                    &self.queries[idx],
                    Some((&mut done as *mut i32).cast()),
                    std::mem::size_of::<i32>() as u32,
                    D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32,
                )
            };
            if hr.is_ok() && done != 0 {
                self.slot_pending[idx] = false;
                if let Some(pf) = self.pending_frames[idx].take() {
                    completed_pending = Some(pf);
                }
            }
        }

        let mut busy = self.reserved_mask.load(Ordering::Acquire);
        if let Some(pf) = completed_pending {
            busy |= 1u32 << pf.slot;
        }
        let mut chosen = None;
        for off in 0..SHARED_SLOT_COUNT {
            let idx = (self.next_slot + off) % SHARED_SLOT_COUNT;
            if (busy & (1u32 << idx)) != 0 || self.slot_pending[idx] {
                continue;
            }
            chosen = Some(idx);
            break;
        }
        let Some(slot) = chosen else {
            return if let Some(frame) = completed_pending {
                Ok(ZeroCopySubmit::Ready {
                    frame,
                    completed_pending: None,
                })
            } else {
                Ok(ZeroCopySubmit::Deferred)
            };
        };
        self.next_slot = (slot + 1) % SHARED_SLOT_COUNT;

        unsafe {
            if self.last_full_range != Some(full_range) {
                if let Ok(vc1) = self.video_ctx.cast::<ID3D11VideoContext1>() {
                    let in_cs = if full_range {
                        DXGI_COLOR_SPACE_YCBCR_FULL_G22_LEFT_P709
                    } else {
                        DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709
                    };
                    vc1.VideoProcessorSetStreamColorSpace1(&self.vp, 0, in_cs);
                    vc1.VideoProcessorSetOutputColorSpace1(
                        &self.vp,
                        DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
                    );
                }
                self.last_full_range = Some(full_range);
            }
            let crop_key = (crop_w.min(self.in_w), crop_h.min(self.in_h));
            if self.last_crop != Some(crop_key) {
                let src_rect = RECT {
                    left: 0,
                    top: 0,
                    right: crop_key.0 as i32,
                    bottom: crop_key.1 as i32,
                };
                let dst_rect = RECT {
                    left: 0,
                    top: 0,
                    right: self.out_w as i32,
                    bottom: self.out_h as i32,
                };
                self.video_ctx
                    .VideoProcessorSetStreamSourceRect(&self.vp, 0, true, Some(&src_rect));
                self.video_ctx
                    .VideoProcessorSetStreamDestRect(&self.vp, 0, true, Some(&dst_rect));
                self.last_crop = Some(crop_key);
            }

            let key = src_tex.as_raw() as usize;
            let in_view = if let Some((_, _, v)) = self
                .input_view_cache
                .iter()
                .find(|(k, s, _)| *k == key && *s == array_slice)
            {
                v.clone()
            } else {
                let iv_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                    FourCC: 0,
                    ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                    Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                        Texture2D: D3D11_TEX2D_VPIV {
                            MipSlice: 0,
                            ArraySlice: array_slice,
                        },
                    },
                };
                let mut v = None;
                self.video_dev
                    .CreateVideoProcessorInputView(src_tex, &self.vp_enum, &iv_desc, Some(&mut v))
                    .map_err(|e| format!("CreateVideoProcessorInputView: {e}"))?;
                let v = v.ok_or("Missing decoder VPIV")?;
                if self.input_view_cache.len() >= 32 {
                    self.input_view_cache.remove(0);
                }
                self.input_view_cache.push((key, array_slice, v.clone()));
                v
            };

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
            let hr = self.video_ctx.VideoProcessorBlt(
                &self.vp,
                &self.output_views[slot],
                0,
                std::slice::from_ref(&stream),
            );
            drop(std::mem::ManuallyDrop::into_inner(std::ptr::read(&stream.pInputSurface)));
            hr.map_err(|e| format!("VideoProcessorBlt zero-copy: {e}"))?;

            self.context.End(&self.queries[slot]);
            self.context.Flush();

            // Prime fence once without DONOTFLUSH, then spin + short bounded poll (<= min(2 ms, frame/4))
            // so OBS never samples a half-written texture (matching `moonlight-obs-main`).
            let mut done: i32 = 0;
            let mut hr_q = self.context.GetData(
                &self.queries[slot],
                Some((&mut done as *mut i32).cast()),
                std::mem::size_of::<i32>() as u32,
                0,
            );
            if hr_q.is_ok() && done == 0 {
                for _ in 0..64 {
                    std::hint::spin_loop();
                    hr_q = self.context.GetData(
                        &self.queries[slot],
                        Some((&mut done as *mut i32).cast()),
                        std::mem::size_of::<i32>() as u32,
                        D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32,
                    );
                    if hr_q.is_err() || done != 0 {
                        break;
                    }
                }
            }
            if hr_q.is_ok() && done == 0 {
                let wait_cap_us = (self.frame_interval_us / 4).clamp(250, 2000);
                let t0 = std::time::Instant::now();
                while done == 0 && t0.elapsed().as_micros() < wait_cap_us as u128 {
                    std::thread::yield_now();
                    hr_q = self.context.GetData(
                        &self.queries[slot],
                        Some((&mut done as *mut i32).cast()),
                        std::mem::size_of::<i32>() as u32,
                        D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32,
                    );
                    if hr_q.is_err() {
                        break;
                    }
                }
            }
            if hr_q.is_err() {
                return Err("D3D11_QUERY_EVENT failed".into());
            }

            let cur_frame = ZeroCopyFrame {
                slot,
                shared_handle: self.handles[slot],
                generation: self.generation,
                width: self.out_w,
                height: self.out_h,
            };
            if done == 0 {
                self.slot_pending[slot] = true;
                self.pending_frames[slot] = Some(cur_frame);
                return if let Some(frame) = completed_pending {
                    Ok(ZeroCopySubmit::Ready {
                        frame,
                        completed_pending: None,
                    })
                } else {
                    Ok(ZeroCopySubmit::Deferred)
                };
            }

            Ok(ZeroCopySubmit::Ready {
                frame: cur_frame,
                completed_pending,
            })
        }
    }

    pub fn device(&self) -> &ID3D11Device {
        &self.device
    }
}
