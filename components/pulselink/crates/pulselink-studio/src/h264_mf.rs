//! Real Windows Media Foundation Hardware H.264 Encoder (NVENC / Intel QSV / AMD AMF).
//! Converts BGRA -> NV12 in a pre-allocated buffer (integer BT.601, zero per-frame allocs)
//! and outputs Annex-B H.264 NAL units via IMFTransform. Falls back safely if unsupported.
use std::time::Instant;
use windows::core::{Interface, GUID};
use windows::Win32::Media::MediaFoundation::{
    IMFActivate, IMFMediaEventGenerator, IMFMediaType, IMFSample, IMFTransform, MFCreateMediaType,
    MFCreateMemoryBuffer, MFCreateSample, MFShutdown, MFStartup, MFTEnumEx,
    METransformHaveOutput, METransformNeedInput, MFT_CATEGORY_VIDEO_ENCODER,
    MFT_ENUM_FLAG_HARDWARE, MFT_ENUM_FLAG_SORTANDFILTER, MFT_MESSAGE_COMMAND_FLUSH,
    MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, MFT_MESSAGE_NOTIFY_START_OF_STREAM,
    MFT_OUTPUT_DATA_BUFFER, MFT_OUTPUT_STREAM_INFO, MFT_REGISTER_TYPE_INFO,
    MF_E_NO_EVENTS_AVAILABLE, MF_E_TRANSFORM_NEED_MORE_INPUT, MF_E_TRANSFORM_STREAM_CHANGE,
    MF_EVENT_FLAG_NO_WAIT,
    MF_MT_AVG_BITRATE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE,
    MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO,
    MF_MT_SUBTYPE, MF_TRANSFORM_ASYNC_UNLOCK, MF_VERSION, MFVideoFormat_H264, MFVideoFormat_NV12,
    MFVideoInterlace_Progressive, MFMediaType_Video, eAVEncH264VProfile_Main,
};
use windows::Win32::System::Com::CoTaskMemFree;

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

pub struct HwH264Encoder {
    mft: IMFTransform,
    event_gen: Option<IMFMediaEventGenerator>,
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
        let w = (width & !1).max(16);
        let h = (height & !1).max(16);
        let fps = fps.max(1);
        unsafe {
            MFStartup(MF_VERSION, 0).map_err(|e| format!("MFStartup: {e}"))?;
            let out_info = MFT_REGISTER_TYPE_INFO {
                guidMajorType: MFMediaType_Video,
                guidSubtype: MFVideoFormat_H264,
            };
            let mut activates: *mut Option<IMFActivate> = std::ptr::null_mut();
            let mut count: u32 = 0;
            let hr = MFTEnumEx(
                MFT_CATEGORY_VIDEO_ENCODER,
                MFT_ENUM_FLAG_HARDWARE | MFT_ENUM_FLAG_SORTANDFILTER,
                None,
                Some(&out_info),
                &mut activates,
                &mut count,
            );
            if hr.is_err() || activates.is_null() || count == 0 {
                let _ = MFShutdown();
                return Err("No hardware H.264 encoder MFT found".into());
            }
            let slice = std::slice::from_raw_parts_mut(activates, count as usize);
            let mut chosen: Option<(IMFTransform, String)> = None;
            for act_opt in slice.iter_mut() {
                if let Some(act) = act_opt.take() {
                    if chosen.is_none() {
                        if let Ok(mft) = act.ActivateObject::<IMFTransform>() {
                            let name = format!("HW H.264 MFT #{count}");
                            chosen = Some((mft, name));
                        }
                    }
                }
            }
            CoTaskMemFree(Some(activates as *const _));

            let Some((mft, _encoder_name)) = chosen else {
                let _ = MFShutdown();
                return Err("Failed to activate hardware H.264 encoder MFT".into());
            };

            let init_res: Result<(u32, bool), String> = (|| {
                // Unlock async hardware MFT (Intel Quick Sync / NVENC / AMF).
                if let Ok(attrs) = mft.GetAttributes() {
                    let _ = attrs.SetUINT32(&MF_TRANSFORM_ASYNC_UNLOCK, 1);
                }
                let out_type: IMFMediaType = MFCreateMediaType().map_err(|e| e.to_string())?;
                out_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| e.to_string())?;
                out_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264).map_err(|e| e.to_string())?;
                out_type.SetUINT32(&MF_MT_AVG_BITRATE, bitrate_bps).map_err(|e| e.to_string())?;
                out_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u32_pair(w, h)).map_err(|e| e.to_string())?;
                out_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u32_pair(fps, 1)).map_err(|e| e.to_string())?;
                out_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u32_pair(1, 1)).map_err(|e| e.to_string())?;
                out_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| e.to_string())?;
                let _ = out_type.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_Main.0 as u32);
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
                let out_provides = (stream_info.dwFlags & 0x100) != 0; // MFT_OUTPUT_STREAM_PROVIDES_SAMPLES
                let out_size = stream_info.cbSize.max(512 * 1024);

                let _ = mft.ProcessMessage(MFT_MESSAGE_COMMAND_FLUSH, 0);
                let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0);
                let _ = mft.ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0);
                Ok((out_size, out_provides))
            })();

            match init_res {
                Ok((out_buf_size, out_provides_samples)) => {
                    let event_gen = mft.cast::<IMFMediaEventGenerator>().ok();
                    Ok(Self {
                        mft,
                        event_gen,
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

    /// Encode one BGRA frame to Annex-B H.264 bytes (`Ok(None)` when encoder needs more frames).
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

            // Async HW MFTs (Intel QSV / NVENC / AMF) drive input & output via IMFMediaEventGenerator.
            // Use MF_EVENT_FLAG_NO_WAIT with a strict deadline so we NEVER block or hang.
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
                                    // Encoder wants another input frame before emitting output.
                                    return Ok(produced);
                                }
                            } else if ev_type == METransformHaveOutput.0 as u32 {
                                if self.pull_output(out_nal)? {
                                    produced = true;
                                }
                                if fed { return Ok(produced); }
                            }
                        }
                        Err(e) if e.code() == MF_E_NO_EVENTS_AVAILABLE => {
                            if fed && produced { return Ok(true); }
                            std::thread::sleep(std::time::Duration::from_millis(2));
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
    /// Flush pending frames (low-latency drain) and pull any emitted Annex-B NAL bytes.
    pub fn drain(&mut self, out_nal: &mut Vec<u8>) {
        unsafe {
            let _ = self.mft.ProcessMessage(
                windows::Win32::Media::MediaFoundation::MFT_MESSAGE_COMMAND_DRAIN,
                0,
            );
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
                            std::thread::sleep(std::time::Duration::from_millis(3));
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
            unsafe { let _ = MFShutdown(); }
        }
    }
}

/// Real probe + quick encode benchmark on this machine's hardware H.264 encoder.
/// Never fakes numbers: returns `(openable_ok, bench_ms, bytes, error)`.
pub fn probe_and_benchmark_h264() -> (bool, Option<f32>, Option<usize>, Option<String>) {
    let t0 = Instant::now();
    let mut enc = match HwH264Encoder::open(640, 360, 30, 2_000_000) {
        Ok(e) => e,
        Err(err) => return (false, None, None, Some(err)),
    };
    let bgra = vec![0x40u8; 640 * 360 * 4];
    let mut nal = Vec::new();
    for _ in 0..8 {
        match enc.encode_bgra(&bgra, &mut nal) {
            Ok(true) if !nal.is_empty() => {
                let ms = (t0.elapsed().as_secs_f32() * 10.0).round() / 10.0;
                return (true, Some(ms), Some(nal.len()), None);
            }
            Ok(_) => continue,
            Err(e) => return (true, None, None, Some(e)),
        }
    }
    enc.drain(&mut nal);
    if !nal.is_empty() {
        let ms = (t0.elapsed().as_secs_f32() * 10.0).round() / 10.0;
        return (true, Some(ms), Some(nal.len()), None);
    }
    (true, None, None, Some("Hardware MFT opened, no NAL emitted within drain window".into()))
}

#[allow(dead_code)]
fn _guid_keep(_: GUID) {}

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
        println!("HW H.264 probe: openable={openable}, ms={ms:?}, bytes={bytes:?}, err={err:?}");
        if let Some(n) = bytes {
            assert!(n > 0);
        }
    }
}
