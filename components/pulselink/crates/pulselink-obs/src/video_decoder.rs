//! Real Windows Media Foundation Hardware/Software H.264 & HEVC Video Decoder for OBS.
//!
//! v3.1.0 fixes:
//! - Proper `MF_MT_MINIMUM_DISPLAY_APERTURE` + `MF_MT_DEFAULT_STRIDE` + `IMF2DBuffer::Lock2D`
//!   (fixes 1088 vs 1080 vertical chroma bleed/shift and non-16-aligned diagonal shear!).
//! - Direct NV12 output (`decode_annexb_nv12`) into OBS `VIDEO_FORMAT_NV12` BT.709 (0 CPU color conversion!).
//! - Fixed BT.709 limited-range `nv12_to_rgba` for fallback/tests.
//! - Properly paired `CoInitializeEx` / `CoUninitialize` in `Drop`.
//! - Handles `MF_E_NOTACCEPTING` on `ProcessInput`, sets frame rate / PAR / sample timestamps.
//! - Supports `MF_LOW_LATENCY = 1` + sync-first reliable fallback (and HW MFT preference check).

use windows::core::Interface;
use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer, IMFActivate, IMFMediaBuffer, IMFMediaType, IMFSample, IMFTransform,
    MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample, MFMediaType_Video, MFShutdown,
    MFStartup, MFTEnumEx, MFVideoFormat_H264, MFVideoFormat_HEVC, MFVideoFormat_NV12,
    MFVideoInterlace_Progressive, MFT_CATEGORY_VIDEO_DECODER,
    MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER, MFT_ENUM_FLAG_SYNCMFT,
    MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_OUTPUT_DATA_BUFFER, MFT_OUTPUT_STREAM_INFO,
    MFT_REGISTER_TYPE_INFO, MF_E_NOTACCEPTING, MF_E_TRANSFORM_NEED_MORE_INPUT,
    MF_E_TRANSFORM_STREAM_CHANGE, MF_LOW_LATENCY, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE,
    MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_MINIMUM_DISPLAY_APERTURE,
    MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE, MF_VERSION,
};
use windows::Win32::System::Com::{
    CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED,
};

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
            // BT.709 limited-range (16..235) offsets matching our GPU VideoProcessor.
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

/// Extract display dimensions (aperture), coded dimensions, and default stride (signed) from an MF NV12 type.
unsafe fn read_nv12_geometry(mt: &IMFMediaType, fallback_w: usize, fallback_h: usize) -> (usize, usize, usize, usize, bool) {
    let (cw, ch) = mt
        .GetUINT64(&MF_MT_FRAME_SIZE)
        .map(unpack_u32_pair)
        .unwrap_or((fallback_w, fallback_h));
    let coded_w = if cw > 0 { cw } else { fallback_w };
    let coded_h = if ch > 0 { ch } else { fallback_h };

    // Read MF_MT_MINIMUM_DISPLAY_APERTURE (MFVideoArea = 16 bytes: OffsetX(4), OffsetY(4), Area.cx(4), Area.cy(4)).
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

pub struct MfVideoDecoder {
    mft: IMFTransform,
    pub codec: VideoCodec,
    pub display_width: usize,
    pub display_height: usize,
    pub is_hardware: bool,
    req_width: usize,
    req_height: usize,
    coded_height: usize,
    stride: usize,
    bottom_up: bool,
    out_buf_size: u32,
    out_provides_samples: bool,
    in_sample: Option<IMFSample>,
    in_buf: Option<IMFMediaBuffer>,
    in_buf_cap: u32,
    out_sample: Option<IMFSample>,
    out_buf: Option<IMFMediaBuffer>,
    out_buf_cap: u32,
    frame_idx: u64,
    fps_hint: u32,
    // Must stay LAST so all MF/COM interfaces release BEFORE `MFShutdown()` / `CoUninitialize()`!
    _teardown: MfComGuard,
}

impl MfVideoDecoder {
    pub fn open(codec: VideoCodec, width: u32, height: u32) -> Result<Self, String> {
        Self::open_with_fps(codec, width, height, 60)
    }

    pub fn open_with_fps(codec: VideoCodec, width: u32, height: u32, fps: u32) -> Result<Self, String> {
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
            let in_info = MFT_REGISTER_TYPE_INFO {
                guidMajorType: MFMediaType_Video,
                guidSubtype: subtype,
            };
            let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count: u32 = 0;
            // Try sync hardware decoder first (lowest CPU, single-thread pull); fall back to sync SW.
            let mut is_hardware = false;
            let hw_hr = MFTEnumEx(
                MFT_CATEGORY_VIDEO_DECODER,
                MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
                Some(&in_info),
                None,
                &mut activates,
                &mut count,
            );
            if hw_hr.is_ok() && !activates.is_null() && count > 0 {
                is_hardware = true;
            } else {
                if !activates.is_null() {
                    CoTaskMemFree(Some(activates as *const _));
                    activates = std::ptr::null_mut();
                    count = 0;
                }
                let _ = MFTEnumEx(
                    MFT_CATEGORY_VIDEO_DECODER,
                    MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
                    Some(&in_info),
                    None,
                    &mut activates,
                    &mut count,
                );
            }
            if activates.is_null() || count == 0 {
                if !activates.is_null() {
                    CoTaskMemFree(Some(activates as *const _));
                }
                let _ = MFShutdown();
                if com_inited {
                    CoUninitialize();
                }
                return Err(format!("No {codec:?} decoder MFT found"));
            }
            let slice = std::slice::from_raw_parts_mut(activates, count as usize);
            let mut chosen: Option<IMFTransform> = None;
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

            let Some(mft) = chosen else {
                let _ = MFShutdown();
                if com_inited {
                    CoUninitialize();
                }
                return Err(format!("Failed to activate {codec:?} decoder MFT"));
            };

            let init_res: Result<(u32, bool, usize, usize, usize, usize, bool), String> = (|| {
                if let Ok(attrs) = mft.GetAttributes() {
                    let _ = attrs.SetUINT32(&MF_LOW_LATENCY, 1);
                }
                let in_type: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
                in_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
                in_type.SetGUID(&MF_MT_SUBTYPE, &subtype).map_err(|e| e.to_string())?;
                in_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
                in_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps_hint, 1)).map_err(|e| e.to_string())?;
                in_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1)).map_err(|e| e.to_string())?;
                in_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
                mft.SetInputType(0, &in_type, 0).map_err(|e| format!("SetInputType: {e}"))?;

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
                Ok((buf_size, provides, geom.0, geom.1, geom.2, geom.3, geom.4))
            })();

            match init_res {
                Ok((out_buf_size, out_provides_samples, dw, dh, ch, stride, bottom_up)) => Ok(Self {
                    mft,
                    codec,
                    display_width: dw,
                    display_height: dh,
                    is_hardware,
                    req_width: w as usize,
                    req_height: h as usize,
                    coded_height: ch,
                    stride,
                    bottom_up,
                    out_buf_size,
                    out_provides_samples,
                    in_sample: None,
                    in_buf: None,
                    in_buf_cap: 0,
                    out_sample: None,
                    out_buf: None,
                    out_buf_cap: 0,
                    frame_idx: 0,
                    fps_hint,
                    _teardown: MfComGuard {
                        mf_started: true,
                        com_inited,
                    },
                }),
                Err(e) => {
                    // Release COM MFT BEFORE tearing down Media Foundation / COM!
                    drop(mft);
                    let _ = MFShutdown();
                    if com_inited {
                        CoUninitialize();
                    }
                    Err(e)
                }
            }
        }
    }

    pub fn matches(&self, codec: VideoCodec, width: u32, height: u32) -> bool {
        let w = (width & !1).max(16) as usize;
        let h = (height & !1).max(16) as usize;
        // Compare against requested resolution too so 1088 coded height vs 1080 aperture never loops reopen!
        self.codec == codec
            && ((self.req_width == w && self.req_height == h)
                || (self.display_width == w && self.display_height == h))
    }

    pub fn flush(&mut self) {
        unsafe {
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
        }
    }

    /// Feeds Annex-B NAL payload and writes tightly-packed display-cropped NV12 into `y_out` / `uv_out`.
    /// Returns `Ok(Some((display_w, display_h)))` with `linesize = display_w`.
    pub fn decode_annexb_nv12(
        &mut self,
        nal: &[u8],
        y_out: &mut Vec<u8>,
        uv_out: &mut Vec<u8>,
    ) -> Result<Option<(usize, usize)>, String> {
        if nal.is_empty() {
            return Ok(None);
        }
        unsafe {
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
            self.frame_idx += 1;

            let mut newest_buf: Option<IMFMediaBuffer> = None;
            let mut pi = self.mft.ProcessInput(0, &sample, 0);
            if let Err(ref e) = pi {
                if e.code() == MF_E_NOTACCEPTING {
                    // Drain queued output first, then retry input so P-frames are never dropped!
                    if let Some(b) = self.drain_outputs()? {
                        newest_buf = Some(b);
                    }
                    pi = self.mft.ProcessInput(0, &sample, 0);
                }
            }
            pi.map_err(|e| format!("ProcessInput: {e}"))?;

            if let Some(b) = self.drain_outputs()? {
                newest_buf = Some(b);
            }
            let Some(buf) = newest_buf else {
                return Ok(None);
            };
            let dw = self.display_width & !1;
            let dh = self.display_height & !1;
            let uv_h = dh / 2;
            y_out.resize(dw * dh, 0);
            uv_out.resize(dw * uv_h, 0);

            // Prefer IMF2DBuffer::Lock2D to get exact hardware pitch and avoid contiguous memcpy!
            if let Ok(buf2d) = buf.cast::<IMF2DBuffer>() {
                let mut scan0: *mut u8 = std::ptr::null_mut();
                let mut pitch: i32 = 0;
                if buf2d.Lock2D(&mut scan0, &mut pitch).is_ok() {
                    if !scan0.is_null() && pitch > 0 && (pitch as usize) >= dw {
                        let p = pitch as usize;
                        for row in 0..dh {
                            std::ptr::copy_nonoverlapping(scan0.add(row * p), y_out.as_mut_ptr().add(row * dw), dw);
                        }
                        let uv_base = scan0.add(self.coded_height * p);
                        for row in 0..uv_h {
                            std::ptr::copy_nonoverlapping(uv_base.add(row * p), uv_out.as_mut_ptr().add(row * dw), dw);
                        }
                        let _ = buf2d.Unlock2D();
                        return Ok(Some((dw, dh)));
                    }
                    let _ = buf2d.Unlock2D();
                }
            }
            let mut p: *mut u8 = std::ptr::null_mut();
            let mut cur_len: u32 = 0;
            if buf.Lock(&mut p, None, Some(&mut cur_len)).is_ok() {
                let s = self.stride.max(dw);
                let uv_off = s.saturating_mul(self.coded_height);
                if !p.is_null() && (cur_len as usize) >= uv_off + s.saturating_mul(uv_h) {
                    for row in 0..dh {
                        let src_row = if self.bottom_up { dh - 1 - row } else { row };
                        std::ptr::copy_nonoverlapping(p.add(src_row * s), y_out.as_mut_ptr().add(row * dw), dw);
                    }
                    let uv_base = p.add(uv_off);
                    for row in 0..uv_h {
                        let src_row = if self.bottom_up { uv_h - 1 - row } else { row };
                        std::ptr::copy_nonoverlapping(uv_base.add(src_row * s), uv_out.as_mut_ptr().add(row * dw), dw);
                    }
                    let _ = buf.Unlock();
                    return Ok(Some((dw, dh)));
                }
                let _ = buf.Unlock();
            }
            Ok(None)
        }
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

    unsafe fn drain_outputs(&mut self) -> Result<Option<IMFMediaBuffer>, String> {
        let mut newest_buf: Option<IMFMediaBuffer> = None;
        for _ in 0..8 {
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
                    let out_sample = std::mem::ManuallyDrop::into_inner(odb.pSample);
                    if let Some(os) = out_sample {
                        if let Ok(buf) = os.ConvertToContiguousBuffer() {
                            newest_buf = Some(buf);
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

#[allow(dead_code)]
fn _keep_iface<T: Interface>() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nv12_to_rgba_converts_cleanly() {
        let w = 4;
        let h = 4;
        let mut nv12 = vec![16u8; w * h]; // black Y=16
        nv12.extend(vec![128u8; w * h / 2]); // neutral UV=128
        let mut rgba = Vec::new();
        nv12_to_rgba(&nv12, w, h, w, &mut rgba);
        assert_eq!(rgba.len(), w * h * 4);
        assert_eq!(rgba[3], 255);
        assert!(rgba[0] <= 2 && rgba[1] <= 2 && rgba[2] <= 2);
    }

    #[test]
    fn h264_decoder_opens_on_windows() {
        let dec = MfVideoDecoder::open(VideoCodec::H264, 640, 360);
        assert!(dec.is_ok(), "H.264 decoder failed: {:?}", dec.err());
    }
}
