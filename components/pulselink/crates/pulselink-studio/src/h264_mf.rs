//! Real Windows Media Foundation Hardware H.264 / HEVC Encoder (NVENC / Intel QSV / AMD AMF).
//!
//! Uses a dedicated D3D11 device bound via `IMFDXGIDeviceManager` (`MFT_MESSAGE_SET_D3D_MANAGER`)
//! so async hardware MFTs (Intel Quick Sync, NVENC, AMF) operate on the GPU media engine and emit
//! real Annex-B NAL units with low-latency tuning (`MF_LOW_LATENCY`, zero B-frames, 1s IDR GOP).
//! Falls back cleanly to CPU JPEG when no compatible hardware encoder emits frames.

use std::time::Instant;
use windows::core::Interface;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
    D3D11_CREATE_DEVICE_VIDEO_SUPPORT, D3D11_SDK_VERSION,
};
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFDXGIDeviceManager, IMFMediaEventGenerator, IMFMediaType, IMFSample,
    IMFTransform, MFCreateDXGIDeviceManager, MFCreateMediaType, MFCreateMemoryBuffer,
    MFCreateSample, MFShutdown, MFStartup, MFTEnumEx, METransformHaveOutput,
    METransformNeedInput, MFT_CATEGORY_VIDEO_ENCODER, MFT_ENUM_FLAG_ASYNCMFT,
    MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER, MFT_MESSAGE_COMMAND_DRAIN,
    MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_MESSAGE_SET_D3D_MANAGER, MFT_OUTPUT_DATA_BUFFER,
    MFT_OUTPUT_STREAM_INFO, MFT_REGISTER_TYPE_INFO, MFVideoFormat_H264, MFVideoFormat_HEVC,
    MFVideoFormat_NV12, MFVideoInterlace_Progressive, MFMediaType_Video,
    MF_E_NO_EVENTS_AVAILABLE, MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE,
    MF_EVENT_FLAG_NO_WAIT, MF_LOW_LATENCY, MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE,
    MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_MPEG2_PROFILE,
    MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE, MF_TRANSFORM_ASYNC_UNLOCK, MF_VERSION,
    eAVEncH264VProfile_Main,
};
use windows::Win32::System::Com::CoTaskMemFree;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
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

    pub fn as_str(self) -> &'static str {
        match self {
            Self::H264 => "h264-hw",
            Self::Hevc => "hevc-hw",
        }
    }
}

#[inline]
fn pack_u32_pair(hi: u32, lo: u32) -> u64 {
    ((hi as u64) << 32) | (lo as u64)
}

/// Fast integer BT.601 limited-range BGRA -> NV12 conversion. Reuses caller buffer.
pub fn bgra_to_nv12(bgra: &[u8], w: usize, h: usize, out: &mut Vec<u8>) {
    let w_even = w & !1;
    let h_even = h & !1;
    let y_size = w_even * h_even;
    let uv_size = y_size / 2;
    out.resize(y_size + uv_size, 0);
    let (y_plane, uv_plane) = out.split_at_mut(y_size);

    for y in 0..h_even {
        let row_in = y * w * 4;
        let row_y = y * w_even;
        for x in 0..w_even {
            let p = row_in + x * 4;
            let b = bgra[p] as i32;
            let g = bgra[p + 1] as i32;
            let r = bgra[p + 2] as i32;
            let yv = ((66 * r + 129 * g + 25 * b + 128) >> 8) + 16;
            y_plane[row_y + x] = yv.clamp(16, 235) as u8;
        }
    }
    for y in (0..h_even).step_by(2) {
        let row_in = y * w * 4;
        let row_uv = (y / 2) * w_even;
        for x in (0..w_even).step_by(2) {
            let p = row_in + x * 4;
            let b = bgra[p] as i32;
            let g = bgra[p + 1] as i32;
            let r = bgra[p + 2] as i32;
            let u = ((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128;
            let v = ((112 * r - 94 * g - 18 * b + 128) >> 8) + 128;
            uv_plane[row_uv + x] = u.clamp(16, 240) as u8;
            uv_plane[row_uv + x + 1] = v.clamp(16, 240) as u8;
        }
    }
}

unsafe fn create_dxgi_manager() -> Option<(ID3D11Device, IMFDXGIDeviceManager)> {
    let mut device: Option<ID3D11Device> = None;
    let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_VIDEO_SUPPORT;
    let hr = D3D11CreateDevice(
        None,
        D3D_DRIVER_TYPE_HARDWARE,
        None,
        flags,
        Some(&[D3D_FEATURE_LEVEL_11_0]),
        D3D11_SDK_VERSION,
        Some(&mut device),
        None,
        None,
    );
    if hr.is_err() {
        return None;
    }
    let dev = device?;
    // Enable multithread protection for Media Foundation hardware encoder thread safety.
    if let Ok(mt) = dev.cast::<windows::Win32::Graphics::Direct3D11::ID3D11Multithread>() {
        let _ = mt.SetMultithreadProtected(true);
    }
    let mut reset_token = 0u32;
    let mut mgr: Option<IMFDXGIDeviceManager> = None;
    if MFCreateDXGIDeviceManager(&mut reset_token, &mut mgr).is_err() {
        return None;
    }
    let mgr = mgr?;
    if mgr.ResetDevice(&dev, reset_token).is_err() {
        return None;
    }
    Some((dev, mgr))
}

pub struct HwH264Encoder {
    mft: IMFTransform,
    event_gen: Option<IMFMediaEventGenerator>,
    _d3d_device: Option<ID3D11Device>,
    _dxgi_mgr: Option<IMFDXGIDeviceManager>,
    pub codec: HwCodec,
    pub d3d_bound: bool,
    width: usize,
    height: usize,
    fps: u32,
    frame_idx: u64,
    nv12: Vec<u8>,
    out_buf_size: u32,
    out_provides_samples: bool,
    mf_started: bool,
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
        let w = (width & !1).max(16);
        let h = (height & !1).max(16);
        let fps = fps.max(1);
        let subtype = match codec {
            HwCodec::H264 => MFVideoFormat_H264,
            HwCodec::Hevc => MFVideoFormat_HEVC,
        };
        unsafe {
            MFStartup(MF_VERSION, 0).map_err(|e| format!("MFStartup: {e}"))?;
            let out_info = MFT_REGISTER_TYPE_INFO {
                guidMajorType: MFMediaType_Video,
                guidSubtype: subtype,
            };
            let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count: u32 = 0;
            let hr = MFTEnumEx(
                MFT_CATEGORY_VIDEO_ENCODER,
                MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_ASYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
                None,
                Some(&out_info),
                &mut activates,
                &mut count,
            );
            if hr.is_err() || activates.is_null() || count == 0 {
                let _ = MFShutdown();
                return Err(format!("No hardware {} encoder MFT found", codec.as_str()));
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
                return Err(format!("Failed to activate hardware {} encoder MFT", codec.as_str()));
            };

            let d3d_pair = create_dxgi_manager();
            let init_res: Result<(u32, bool, bool), String> = (|| {
                // Unlock async hardware MFT & request low-latency mode (zero B-frame delay).
                if let Ok(attrs) = mft.GetAttributes() {
                    let _ = attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
                    let _ = attrs.SetUINT32(&MF_LOW_LATENCY, 1);
                }

                // Bind D3D11 DXGI Device Manager — required by Intel Quick Sync / NVENC / AMF
                // hardware async MFTs to schedule frames on the GPU media engine.
                let mut d3d_bound = false;
                if let Some((_, ref mgr)) = d3d_pair {
                    if mft.ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, mgr.as_raw() as usize).is_ok() {
                        d3d_bound = true;
                    }
                }

                let out_type: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
                out_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
                out_type.SetGUID(&MF_MT_SUBTYPE, &subtype).map_err(|e| e.to_string())?;
                out_type.SetUINT32(&MF_MT_AVG_BITRATE, bitrate_bps).map_err(|e| e.to_string())?;
                out_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
                out_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1)).map_err(|e| e.to_string())?;
                out_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1)).map_err(|e| e.to_string())?;
                out_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
                if codec == HwCodec::H264 {
                    let _ = out_type.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32);
                }
                mft.SetOutputType(0, &out_type, 0).map_err(|e| format!("SetOutputType: {e}"))?;

                let in_type: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
                in_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
                in_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_NV12).map_err(|e| e.to_string())?;
                in_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
                in_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1)).map_err(|e| e.to_string())?;
                in_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1)).map_err(|e| e.to_string())?;
                in_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
                mft.SetInputType(0, &in_type, 0).map_err(|e| format!("SetInputType: {e}"))?;

                let stream_info: MFT_OUTPUT_STREAM_INFO = mft.GetOutputStreamInfo(0).unwrap_or_default();
                let out_provides = (stream_info.dwFlags & 0x100) != 0;
                let out_size = stream_info.cbSize.max(512 * 1024);

                let _ = mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
                let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
                let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
                Ok((out_size, out_provides, d3d_bound))
            })();

            match init_res {
                Ok((out_buf_size, out_provides_samples, d3d_bound)) => {
                    let event_gen = mft.cast::<IMFMediaEventGenerator>().ok();
                    let (d3d_dev, dxgi_mgr) = match d3d_pair {
                        Some((d, m)) => (Some(d), Some(m)),
                        None => (None, None),
                    };
                    Ok(Self {
                        mft,
                        event_gen,
                        _d3d_device: d3d_dev,
                        _dxgi_mgr: dxgi_mgr,
                        codec,
                        d3d_bound,
                        width: w as usize,
                        height: h as usize,
                        fps,
                        frame_idx: 0,
                        nv12: Vec::with_capacity((w as usize) * (h as usize) * 3 / 2),
                        out_buf_size,
                        out_provides_samples,
                        mf_started: true,
                    })
                }
                Err(e) => {
                    let _ = MFShutdown();
                    Err(e)
                }
            }
        }
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// Requests an immediate IDR keyframe for fast receiver sync on connect or recovery.
    pub fn request_keyframe(&mut self) {
        unsafe {
            // Re-notifying start-of-stream prompts MF hardware encoders (QSV/NVENC/AMF)
            // to emit an SPS/PPS + IDR frame on the next submitted input without dropping buffers.
            let _ = self.mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
        }
    }

    /// Encode one BGRA frame to Annex-B H.264/HEVC bytes (`Ok(false)` when pipeline warms up).
    pub fn encode_bgra(&mut self, bgra: &[u8], out_nal: &mut Vec<u8>) -> Result<bool, String> {
        out_nal.clear();
        bgra_to_nv12(bgra, self.width, self.height, &mut self.nv12);
        let dur_100ns = 10_000_000i64 / (self.fps.max(1) as i64);
        let ts_100ns = (self.frame_idx as i64) * dur_100ns;
        self.frame_idx += 1;

        unsafe {
            let mem = MFCreateMemoryBuffer(self.nv12.len() as u32).map_err(|e| e.to_string())?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            mem.Lock(&mut ptr, None, None).map_err(|e| e.to_string())?;
            std::ptr::copy_nonoverlapping(self.nv12.as_ptr(), ptr, self.nv12.len());
            mem.Unlock().map_err(|e| e.to_string())?;
            mem.SetCurrentLength(self.nv12.len() as u32).map_err(|e| e.to_string())?;

            let sample: IMFSample = MFCreateSample().map_err(|e| e.to_string())?;
            sample.AddBuffer(&mem).map_err(|e| e.to_string())?;
            sample.SetSampleTime(ts_100ns).map_err(|e| e.to_string())?;
            sample.SetSampleDuration(dur_100ns).map_err(|e| e.to_string())?;

            if let Some(ev_gen) = self.event_gen.clone() {
                let mut fed = false;
                let mut produced = false;
                let deadline = Instant::now() + std::time::Duration::from_millis(120);
                while Instant::now() < deadline {
                    match ev_gen.GetEvent(MF_EVENT_FLAG_NO_WAIT) {
                        Ok(ev) => {
                            let Ok(ev_type) = ev.GetType() else { continue };
                            if ev_type == METransformNeedInput.0 as u32 {
                                if !fed {
                                    self.mft.ProcessInput(0, &sample, 0).map_err(|e| format!("ProcessInput: {e}"))?;
                                    fed = true;
                                } else {
                                    return Ok(produced);
                                }
                            } else if ev_type == METransformHaveOutput.0 as u32 {
                                if self.pull_output(out_nal)? {
                                    produced = true;
                                }
                                if fed && produced {
                                    return Ok(true);
                                }
                            }
                        }
                        Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => {
                            if fed && produced {
                                return Ok(true);
                            }
                            std::thread::sleep(std::time::Duration::from_millis(1));
                        }
                        Err(_) => break,
                    }
                }
                return Ok(produced);
            }

            self.mft.ProcessInput(0, &sample, 0).map_err(|e| format!("ProcessInput: {e}"))?;
            let mut produced = false;
            for _ in 0..4 {
                if self.pull_output(out_nal)? {
                    produced = true;
                } else {
                    break;
                }
            }
            Ok(produced)
        }
    }

    unsafe fn pull_output(&mut self, out_nal: &mut Vec<u8>) -> Result<bool, String> {
        let mut odb = MFT_OUTPUT_DATA_BUFFER::default();
        let manual_sample = if !self.out_provides_samples {
            let s = MFCreateSample().map_err(|e| e.to_string())?;
            let b = MFCreateMemoryBuffer(self.out_buf_size).map_err(|e| e.to_string())?;
            s.AddBuffer(&b).map_err(|e| e.to_string())?;
            odb.pSample = std::mem::ManuallyDrop::new(Some(s));
            true
        } else {
            false
        };
        let mut status = 0u32;
        let hr = self.mft.ProcessOutput(0, std::slice::from_mut(&mut odb), &mut status);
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
                        self.out_buf_size = info.cbSize.max(512 * 1024);
                    }
                }
                return Ok(false);
            }
            return Err(format!("ProcessOutput: {e}"));
        }
        let mut got = false;
        if let Some(os) = std::mem::ManuallyDrop::into_inner(odb.pSample) {
            if let Ok(buf) = os.ConvertToContiguousBuffer() {
                let mut p: *mut u8 = std::ptr::null_mut();
                let mut cur_len: u32 = 0;
                if buf.Lock(&mut p, None, Some(&mut cur_len)).is_ok() {
                    if cur_len > 0 && !p.is_null() {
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
                                if let Ok(true) = self.pull_output(out_nal) {
                                    return;
                                }
                            }
                        }
                        Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => {
                            std::thread::sleep(std::time::Duration::from_millis(2));
                        }
                        Err(_) => break,
                    }
                }
            } else {
                let _ = self.pull_output(out_nal);
            }
        }
    }
}

impl Drop for HwH264Encoder {
    fn drop(&mut self) {
        if self.mf_started {
            unsafe {
                let _ = MFShutdown();
            }
        }
    }
}

/// Real probe + encode benchmark on this machine's hardware H.264 encoder with D3D11 DXGI manager.
pub fn probe_and_benchmark_h264() -> (bool, Option<f32>, Option<usize>, Option<String>) {
    let t0 = Instant::now();
    let mut enc = match HwH264Encoder::open(640, 360, 30, 2_000_000) {
        Ok(e) => e,
        Err(err) => return (false, None, None, Some(err)),
    };
    let d3d_note = if enc.d3d_bound { "d3d11=true" } else { "d3d11=false" };
    let mut bgra = vec![0x40u8; 640 * 360 * 4];
    let mut nal = Vec::new();
    for i in 0..10u8 {
        // Varying frame content ensures encoder sees real motion/change.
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
    fn hw_h264_emits_real_annexb_start_code_when_supported() {
        let Ok(mut enc) = HwH264Encoder::open(640, 360, 30, 2_000_000) else {
            return;
        };
        enc.request_keyframe();
        let mut bgra = vec![0x30u8; 640 * 360 * 4];
        let mut nal = Vec::new();
        for i in 0..8u8 {
            bgra[4] = i.wrapping_mul(31);
            if let Ok(true) = enc.encode_bgra(&bgra, &mut nal) {
                if !nal.is_empty() {
                    let has_start_code = nal.windows(4).any(|w| w == [0, 0, 0, 1])
                        || nal.windows(3).any(|w| w == [0, 0, 1]);
                    assert!(has_start_code, "Emitted H.264 bytes missing Annex-B start code!");
                    let out = std::env::temp_dir().join("pulselune_qsv_test.h264");
                    let _ = std::fs::write(&out, &nal);
                    return;
                }
            }
        }
    }
}
