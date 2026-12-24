//! Real Windows Media Foundation Hardware/Software H.264 & HEVC Video Decoder for OBS.
//!
//! Decodes incoming Annex-B NAL units (`CAM_FLAG_H264` / `CAM_FLAG_HEVC`) into NV12 and
//! converts to RGBA in a caller-provided reusable buffer (zero per-frame allocations).

use windows::core::Interface;
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFMediaType, IMFSample, IMFTransform, MFCreateMediaType, MFCreateMemoryBuffer,
    MFCreateSample, MFShutdown, MFStartup, MFTEnumEx, MFT_CATEGORY_VIDEO_DECODER,
    MFT_ENUM_FLAG_ASYNCMFT, MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER,
    MFT_ENUM_FLAG_SYNCMFT, MFT_MESSAGE_COMMAND_FLUSH, MFT_MESSAGE_NOTIFY_BEGIN_STREAMING,
    MFT_MESSAGE_NOTIFY_START_OF_STREAM, MFT_OUTPUT_DATA_BUFFER, MFT_OUTPUT_STREAM_INFO,
    MFT_REGISTER_TYPE_INFO, MFMediaType_Video, MFVideoFormat_H264, MFVideoFormat_HEVC,
    MFVideoFormat_NV12, MFVideoInterlace_Progressive, MF_E_TRANSFORM_NEED_MORE_INPUT,
    MF_E_TRANSFORM_STREAM_CHANGE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE,
    MF_MT_SUBTYPE, MF_VERSION,
};
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, COINIT_MULTITHREADED};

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

/// Fast integer BT.601 limited-range NV12 -> RGBA conversion into a reusable buffer.
pub fn nv12_to_rgba(nv12: &[u8], w: usize, h: usize, stride: usize, rgba: &mut Vec<u8>) {
    let needed = w.saturating_mul(h).saturating_mul(4);
    if rgba.len() < needed {
        rgba.resize(needed, 255);
    }
    let uv_base = stride.saturating_mul(h);
    if nv12.len() < uv_base + stride.saturating_mul(h / 2) {
        return;
    }
    for y in 0..h {
        let y_row = y * stride;
        let uv_row = uv_base + (y / 2) * stride;
        let out_row = y * w * 4;
        for x in 0..w {
            let cy = nv12[y_row + x] as i32 - 16;
            let uv_idx = uv_row + (x & !1);
            let cu = nv12[uv_idx] as i32 - 128;
            let cv = nv12[uv_idx + 1] as i32 - 128;
            let r = (298 * cy + 409 * cv + 128) >> 8;
            let g = (298 * cy - 100 * cu - 208 * cv + 128) >> 8;
            let b = (298 * cy + 516 * cu + 128) >> 8;
            let p = out_row + x * 4;
            rgba[p] = r.clamp(0, 255) as u8;
            rgba[p + 1] = g.clamp(0, 255) as u8;
            rgba[p + 2] = b.clamp(0, 255) as u8;
            rgba[p + 3] = 255;
        }
    }
}

pub struct MfVideoDecoder {
    mft: IMFTransform,
    pub codec: VideoCodec,
    width: usize,
    height: usize,
    stride: usize,
    out_buf_size: u32,
    out_provides_samples: bool,
    mf_started: bool,
}

impl MfVideoDecoder {
    pub fn open(codec: VideoCodec, width: u32, height: u32) -> Result<Self, String> {
        let w = (width & !1).max(16);
        let h = (height & !1).max(16);
        let subtype = match codec {
            VideoCodec::H264 => MFVideoFormat_H264,
            VideoCodec::Hevc => MFVideoFormat_HEVC,
        };
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            MFStartup(MF_VERSION, 0).map_err(|e| format!("MFStartup: {e}"))?;
            let in_info = MFT_REGISTER_TYPE_INFO {
                guidMajorType: MFMediaType_Video,
                guidSubtype: subtype,
            };
            let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count: u32 = 0;
            // Prefer sync decoders for low-latency single-frame pull, allow HW/async as fallback.
            let hr = MFTEnumEx(
                MFT_CATEGORY_VIDEO_DECODER,
                MFT_ENUM_FLAG_SYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
                Some(&in_info),
                None,
                &mut activates,
                &mut count,
            );
            if hr.is_err() || activates.is_null() || count == 0 {
                let _ = MFTEnumEx(
                    MFT_CATEGORY_VIDEO_DECODER,
                    MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_ASYNCMFT | MFT_ENUM_FLAG_SORTANDFILTER,
                    Some(&in_info),
                    None,
                    &mut activates,
                    &mut count,
                );
            }
            if activates.is_null() || count == 0 {
                let _ = MFShutdown();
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
                return Err(format!("Failed to activate {codec:?} decoder MFT"));
            };

            let init_res: Result<(u32, bool, usize, usize), String> = (|| {
                let in_type: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
                in_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
                in_type.SetGUID(&MF_MT_SUBTYPE, &subtype).map_err(|e| e.to_string())?;
                in_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
                in_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
                mft.SetInputType(0, &in_type, 0).map_err(|e| format!("SetInputType: {e}"))?;

                let mut nv12_set = false;
                for i in 0..16u32 {
                    let Ok(avail) = mft.GetOutputAvailableType(0, i) else { break };
                    if avail.GetGUID(&MF_MT_SUBTYPE).ok() == Some(MFVideoFormat_NV12) {
                        if mft.SetOutputType(0, &avail, 0).is_ok() {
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
                let buf_size = info.cbSize.max(w * h * 3 / 2);
                let _ = mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
                let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
                let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
                Ok((buf_size, provides, w as usize, h as usize))
            })();

            match init_res {
                Ok((out_buf_size, out_provides_samples, width, height)) => Ok(Self {
                    mft,
                    codec,
                    width,
                    height,
                    stride: width,
                    out_buf_size,
                    out_provides_samples,
                    mf_started: true,
                }),
                Err(e) => {
                    let _ = MFShutdown();
                    Err(e)
                }
            }
        }
    }

    /// Feeds Annex-B NAL payload and decodes to RGBA into `rgba_out`.
    /// Returns `Ok(Some((w, h)))` when a decoded frame was produced.
    pub fn decode_annexb(&mut self, nal: &[u8], rgba_out: &mut Vec<u8>) -> Result<Option<(usize, usize)>, String> {
        if nal.is_empty() {
            return Ok(None);
        }
        unsafe {
            let mem = MFCreateMemoryBuffer(nal.len() as u32).map_err(|e| e.to_string())?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            mem.Lock(&mut ptr, None, None).map_err(|e| e.to_string())?;
            std::ptr::copy_nonoverlapping(nal.as_ptr(), ptr, nal.len());
            mem.Unlock().map_err(|e| e.to_string())?;
            mem.SetCurrentLength(nal.len() as u32).map_err(|e| e.to_string())?;

            let sample: IMFSample = MFCreateSample().map_err(|e| e.to_string())?;
            sample.AddBuffer(&mem).map_err(|e| e.to_string())?;
            let _ = self.mft.ProcessInput(0, &sample, 0);

            for _ in 0..4 {
                let mut odb = MFT_OUTPUT_DATA_BUFFER::default();
                let manual = if !self.out_provides_samples {
                    let s = MFCreateSample().map_err(|e| e.to_string())?;
                    let b = MFCreateMemoryBuffer(self.out_buf_size).map_err(|e| e.to_string())?;
                    s.AddBuffer(&b).map_err(|e| e.to_string())?;
                    odb.pSample = std::mem::ManuallyDrop::new(Some(s));
                    true
                } else {
                    false
                };
                let mut status = 0u32;
                match self.mft.ProcessOutput(0, std::slice::from_mut(&mut odb), &mut status) {
                    Ok(()) => {
                        let out_sample = std::mem::ManuallyDrop::into_inner(odb.pSample);
                        if let Some(os) = out_sample {
                            if let Ok(buf) = os.ConvertToContiguousBuffer() {
                                let mut p: *mut u8 = std::ptr::null_mut();
                                let mut cur_len: u32 = 0;
                                if buf.Lock(&mut p, None, Some(&mut cur_len)).is_ok() {
                                    if cur_len > 0 && !p.is_null() {
                                        let slice = std::slice::from_raw_parts(p, cur_len as usize);
                                        nv12_to_rgba(slice, self.width, self.height, self.stride, rgba_out);
                                        let _ = buf.Unlock();
                                        return Ok(Some((self.width, self.height)));
                                    }
                                    let _ = buf.Unlock();
                                }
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
                            return Ok(None);
                        }
                        return Ok(None);
                    }
                }
            }
            Ok(None)
        }
    }

    unsafe fn renegotiate_output(&mut self) {
        for i in 0..16u32 {
            let Ok(avail) = self.mft.GetOutputAvailableType(0, i) else { break };
            if avail.GetGUID(&MF_MT_SUBTYPE).ok() == Some(MFVideoFormat_NV12) {
                if self.mft.SetOutputType(0, &avail, 0).is_ok() {
                    if let Ok(sz) = avail.GetUINT64(&MF_MT_FRAME_SIZE) {
                        let (nw, nh) = unpack_u32_pair(sz);
                        if nw > 0 && nh > 0 {
                            self.width = nw;
                            self.height = nh;
                            self.stride = nw;
                        }
                    }
                    if let Ok(info) = self.mft.GetOutputStreamInfo(0) {
                        self.out_provides_samples = (info.dwFlags & 0x100) != 0;
                        self.out_buf_size = info.cbSize.max((self.width * self.height * 3 / 2) as u32);
                    }
                    break;
                }
            }
        }
    }
}

impl Drop for MfVideoDecoder {
    fn drop(&mut self) {
        if self.mf_started {
            unsafe {
                let _ = MFShutdown();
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
