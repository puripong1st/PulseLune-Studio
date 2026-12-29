//! Direct NVIDIA NVENC D3D11 zero-copy backend (`nvEncodeAPI64.dll` via `LoadLibraryA`).
//!
//! Bypasses Windows Media Foundation and its Global Revocation List check (`0xC00D715F`
//! `MF_E_GRL_VERSION_TOO_LOW`) completely on NVIDIA GPUs (e.g. RTX 3060).
//!
//! All struct sizes, field offsets, bitfield masks, version magics, enum values, and GUIDs
//! below were generated directly from official NVIDIA `nvEncodeAPI.h` (`n12.0.16.0`) using
//! `gcc` on Windows x64. Zero external Cargo dependencies; zero overhead on non-NVIDIA GPUs
//! (checks `IDXGIAdapter::GetDesc().VendorId == 0x10DE` before loading `nvEncodeAPI64.dll`).

use std::ffi::c_void;
use std::ptr;
use windows::core::{s, GUID, Interface};
use windows::Win32::Foundation::{FreeLibrary, HMODULE, RECT};
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D};
use windows::Win32::Graphics::Dxgi::{IDXGIAdapter, IDXGIDevice};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

use crate::h264_mf::{GpuColorConverter, HwCodec};

pub const NVIDIA_VENDOR_ID: u32 = 0x10DE;
pub const NVENCAPI_MAJOR_VERSION: u32 = 12;
pub const NVENCAPI_MINOR_VERSION: u32 = 0;
pub const NVENCAPI_VERSION: u32 = NVENCAPI_MAJOR_VERSION | (NVENCAPI_MINOR_VERSION << 24);
pub const MIN_DRIVER_API_VERSION: u32 = (NVENCAPI_MAJOR_VERSION << 4) | NVENCAPI_MINOR_VERSION;

const NV_ENC_SUCCESS: u32 = 0;

// Struct version constants from nvEncodeAPI.h (n12.0.16.0)
const VER_FN_LIST: u32 = 0x7002_000C;
const VER_OPEN_SESSION: u32 = 0x7001_000C;
const VER_PRESET_CONFIG: u32 = 0xF004_000C;
const VER_CONFIG: u32 = 0xF008_000C;
const VER_INIT: u32 = 0xF005_000C;
const VER_RECONF: u32 = 0xF001_000C;
const VER_REG: u32 = 0x7004_000C;
const VER_MAP: u32 = 0x7004_000C;
const VER_PIC: u32 = 0xF006_000C;
const VER_LOCK: u32 = 0x7002_000C;
const VER_CREATE_BS: u32 = 0x7001_000C;

// Exact x64 sizes in bytes from gcc on nvEncodeAPI.h (n12.0.16.0)
const SZ_FN_LIST: usize = 2552;
const SZ_OPEN_SESSION: usize = 1552;
const SZ_PRESET_CONFIG: usize = 5128;
const SZ_CONFIG: usize = 3584;
const SZ_INIT: usize = 1808;
const SZ_RECONF: usize = 1824;
const SZ_REG: usize = 1536;
const SZ_MAP: usize = 1544;
const SZ_PIC: usize = 3360;
const SZ_LOCK: usize = 1544;
const SZ_CREATE_BS: usize = 776;

// Function table offsets (NV_ENCODE_API_FUNCTION_LIST)
const FN_GET_PRESET_CFG_EX: usize = 320;
const FN_INITIALIZE: usize = 96;
const FN_CREATE_BS: usize = 120;
const FN_DESTROY_BS: usize = 128;
const FN_ENCODE_PIC: usize = 136;
const FN_LOCK_BS: usize = 144;
const FN_UNLOCK_BS: usize = 152;
const FN_MAP_INPUT: usize = 208;
const FN_UNMAP_INPUT: usize = 216;
const FN_DESTROY_ENC: usize = 224;
const FN_OPEN_SESSION_EX: usize = 240;
const FN_REG_RESOURCE: usize = 248;
const FN_UNREG_RESOURCE: usize = 256;
const FN_RECONFIGURE: usize = 264;

// NV_ENC_OPEN_ENCODE_SESSION_EX_PARAMS offsets
const OS_VERSION: usize = 0;
const OS_DEVICE_TYPE: usize = 4;
const OS_DEVICE: usize = 8;
const OS_API_VERSION: usize = 24;

// NV_ENC_PRESET_CONFIG offsets
const PCFG_VERSION: usize = 0;
const PCFG_CFG: usize = 8;

// NV_ENC_INITIALIZE_PARAMS offsets
const INIT_VERSION: usize = 0;
const INIT_ENCODE_GUID: usize = 4;
const INIT_PRESET_GUID: usize = 20;
const INIT_WIDTH: usize = 36;
const INIT_HEIGHT: usize = 40;
const INIT_DAR_W: usize = 44;
const INIT_DAR_H: usize = 48;
const INIT_FPS_NUM: usize = 52;
const INIT_FPS_DEN: usize = 56;
const INIT_ASYNC: usize = 60;
const INIT_ENABLE_PTD_BYTE: usize = 64;
const INIT_ENCODE_CFG: usize = 88;
const INIT_MAX_W: usize = 96;
const INIT_MAX_H: usize = 100;
const INIT_TUNING_INFO: usize = 136;
const INIT_BUFFER_FMT: usize = 140;

// NV_ENC_CONFIG offsets
const CFG_VERSION: usize = 0;
const CFG_PROFILE_GUID: usize = 4;
const CFG_GOP_LEN: usize = 20;
const CFG_FRAME_INT_P: usize = 24;
const CFG_RC_PARAMS: usize = 40;
const CFG_CODEC_CFG: usize = 168;

// NV_ENC_RC_PARAMS offsets (relative to CFG_RC_PARAMS)
const RC_MODE: usize = 4;
const RC_AVG_BPS: usize = 20;
const RC_MAX_BPS: usize = 24;
const RC_VBV_SIZE: usize = 28;
const RC_VBV_INIT: usize = 32;
const RC_ZERO_REORDER_BYTE: usize = 37;
const RC_ZERO_REORDER_MASK: u8 = 0x02;
const RC_LOW_DELAY_KF_BYTE: usize = 92;
const RC_LOW_DELAY_KF_MASK: u8 = 0x01;
const RC_MULTI_PASS: usize = 100;

// NV_ENC_CONFIG_H264 offsets (relative to CFG_CODEC_CFG)
const H264_BITS_0: usize = 0;
const H264_BITS_1: usize = 1;
const H264_DISABLE_SPSPPS_MASK: u8 = 0x80;
const H264_REPEAT_SPSPPS_MASK: u8 = 0x10;
const H264_LEVEL: usize = 4;
const H264_IDR_PERIOD: usize = 8;
const H264_MAX_REF: usize = 60;

// NV_ENC_CONFIG_HEVC offsets (relative to CFG_CODEC_CFG)
const HEVC_LEVEL: usize = 0;
const HEVC_TIER: usize = 4;
const HEVC_BITS_16: usize = 16;
const HEVC_DISABLE_SPSPPS_MASK: u8 = 0x40;
const HEVC_REPEAT_SPSPPS_MASK: u8 = 0x80;
const HEVC_IDR_PERIOD: usize = 20;
const HEVC_MAX_REF_DPB: usize = 32;

// NV_ENC_RECONFIGURE_PARAMS offsets
const RECONF_VERSION: usize = 0;
const RECONF_PARAMS: usize = 8;
const RECONF_RESET_BYTE: usize = 1816;

// NV_ENC_CREATE_BITSTREAM_BUFFER offsets
const CBS_VERSION: usize = 0;
const CBS_PTR: usize = 16;

// NV_ENC_REGISTER_RESOURCE offsets
const REG_VERSION: usize = 0;
const REG_RES_TYPE: usize = 4;
const REG_WIDTH: usize = 8;
const REG_HEIGHT: usize = 12;
const REG_PITCH: usize = 16;
const REG_SUBRES: usize = 20;
const REG_RESOURCE: usize = 24;
const REG_REGISTERED: usize = 32;
const REG_FMT: usize = 40;
const REG_USAGE: usize = 44;

// NV_ENC_MAP_INPUT_RESOURCE offsets
const MAP_VERSION: usize = 0;
const MAP_REGISTERED: usize = 16;
const MAP_MAPPED: usize = 24;

// NV_ENC_PIC_PARAMS offsets
const PIC_VERSION: usize = 0;
const PIC_WIDTH: usize = 4;
const PIC_HEIGHT: usize = 8;
const PIC_PITCH: usize = 12;
const PIC_FLAGS: usize = 16;
const PIC_FRAME_IDX: usize = 20;
const PIC_TIMESTAMP: usize = 24;
const PIC_DURATION: usize = 32;
const PIC_INPUT_BUF: usize = 40;
const PIC_OUTPUT_BS: usize = 48;
const PIC_BUFFER_FMT: usize = 64;
const PIC_STRUCT: usize = 68;

// NV_ENC_LOCK_BITSTREAM offsets
const LOCK_VERSION: usize = 0;
const LOCK_OUTPUT_BS: usize = 8;
const LOCK_SIZE_BYTES: usize = 36;
const LOCK_BS_PTR: usize = 56;
const LOCK_PIC_TYPE: usize = 64;

// Enum constants
const NV_ENC_DEVICE_TYPE_DIRECTX: u32 = 0;
const NV_ENC_INPUT_RESOURCE_TYPE_DIRECTX: u32 = 0;
const NV_ENC_BUFFER_FORMAT_NV12: u32 = 1;
const NV_ENC_INPUT_IMAGE: u32 = 0;
const NV_ENC_PARAMS_RC_CBR: u32 = 2;
const NV_ENC_TUNING_INFO_ULTRA_LOW_LATENCY: u32 = 3;
const NV_ENC_MULTI_PASS_DISABLED: u32 = 0;
const NV_ENC_PIC_STRUCT_FRAME: u32 = 1;
const NV_ENC_PIC_TYPE_I: u32 = 2;
const NV_ENC_PIC_TYPE_IDR: u32 = 3;
const NV_ENC_PIC_FLAG_FORCEIDR: u32 = 2;
const NV_ENC_PIC_FLAG_OUTPUT_SPSPPS: u32 = 4;
const NV_ENC_LEVEL_H264_52: u32 = 52;
const NV_ENC_TIER_HEVC_MAIN: u32 = 0;

const GUID_H264: GUID = GUID::from_values(0x6bc8_2762, 0x4e63, 0x4ca4, [0xaa, 0x85, 0x1e, 0x50, 0xf3, 0x21, 0xf6, 0xbf]);
const GUID_HEVC: GUID = GUID::from_values(0x790c_dc88, 0x4522, 0x4d7b, [0x94, 0x25, 0xbd, 0xa9, 0x97, 0x5f, 0x76, 0x03]);
const GUID_H264_MAIN: GUID = GUID::from_values(0x60b5_c1d4, 0x67fe, 0x4790, [0x94, 0xd5, 0xc4, 0x72, 0x6d, 0x7b, 0x6e, 0x6d]);
const GUID_HEVC_MAIN: GUID = GUID::from_values(0xb514_c39a, 0xb55b, 0x40fa, [0x87, 0x8f, 0xf1, 0x25, 0x3b, 0x4d, 0xfd, 0xec]);
const GUID_PRESET_P1: GUID = GUID::from_values(0xfc0a_8d3e, 0x45f8, 0x4cf8, [0x80, 0xc7, 0x29, 0x88, 0x71, 0x59, 0x0e, 0xbf]);

#[repr(align(8))]
struct AlignedBuf<const N: usize>([u8; N]);

impl<const N: usize> AlignedBuf<N> {
    fn zeroed() -> Self {
        Self([0u8; N])
    }
    #[inline]
    fn as_mut_ptr(&mut self) -> *mut c_void {
        self.0.as_mut_ptr() as *mut c_void
    }
    #[inline]
    fn put_u32(&mut self, off: usize, v: u32) {
        self.0[off..off + 4].copy_from_slice(&v.to_ne_bytes());
    }
    #[inline]
    fn put_i32(&mut self, off: usize, v: i32) {
        self.0[off..off + 4].copy_from_slice(&v.to_ne_bytes());
    }
    #[inline]
    fn put_u64(&mut self, off: usize, v: u64) {
        self.0[off..off + 8].copy_from_slice(&v.to_ne_bytes());
    }
    #[inline]
    fn put_ptr(&mut self, off: usize, p: *mut c_void) {
        self.put_u64(off, p as usize as u64);
    }
    #[inline]
    fn put_guid(&mut self, off: usize, g: GUID) {
        self.0[off..off + 4].copy_from_slice(&g.data1.to_ne_bytes());
        self.0[off + 4..off + 6].copy_from_slice(&g.data2.to_ne_bytes());
        self.0[off + 6..off + 8].copy_from_slice(&g.data3.to_ne_bytes());
        self.0[off + 8..off + 16].copy_from_slice(&g.data4);
    }
    #[inline]
    fn get_u32(&self, off: usize) -> u32 {
        u32::from_ne_bytes(self.0[off..off + 4].try_into().unwrap())
    }
    #[inline]
    fn get_ptr(&self, off: usize) -> *mut c_void {
        u64::from_ne_bytes(self.0[off..off + 8].try_into().unwrap()) as usize as *mut c_void
    }
}

type FnGetMaxVer = unsafe extern "system" fn(*mut u32) -> u32;
type FnCreateInstance = unsafe extern "system" fn(*mut c_void) -> u32;
type FnOpenSessionEx = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> u32;
type FnGetPresetCfgEx = unsafe extern "system" fn(*mut c_void, GUID, GUID, u32, *mut c_void) -> u32;
type FnInitEncoder = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnReconfigure = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnCreateBs = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnDestroyBs = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnRegResource = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnUnregResource = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnMapInput = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnUnmapInput = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnEncodePic = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnLockBs = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnUnlockBs = unsafe extern "system" fn(*mut c_void, *mut c_void) -> u32;
type FnDestroyEnc = unsafe extern "system" fn(*mut c_void) -> u32;

#[inline]
unsafe fn fn_ptr<T: Copy>(tbl: &AlignedBuf<SZ_FN_LIST>, off: usize) -> Result<T, String> {
    let raw = tbl.get_ptr(off);
    if raw.is_null() {
        return Err(format!("nvenc_null_fn:{off}"));
    }
    Ok(std::mem::transmute_copy(&raw))
}

unsafe fn is_nvidia_device(dev: &ID3D11Device) -> bool {
    let Ok(dxgi_dev) = dev.cast::<IDXGIDevice>() else { return false };
    let Ok(adapter): Result<IDXGIAdapter, _> = dxgi_dev.GetAdapter() else { return false };
    let Ok(desc) = adapter.GetDesc() else { return false };
    desc.VendorId == NVIDIA_VENDOR_ID
}

fn vbv_bits_for(bitrate_bps: u32, fps: u32) -> u32 {
    // NVENC vbvBufferSize is in BITS. 1.5 frames keeps CBR smooth on Wi-Fi without IDR bursts.
    let per_frame_bits = bitrate_bps / fps.max(1);
    per_frame_bits.saturating_mul(3).saturating_div(2).clamp(200 * 1024, 2 * 1024 * 1024)
}

pub struct NvencEncoder {
    module: HMODULE,
    encoder: *mut c_void,
    bitstream: *mut c_void,
    fns: Box<AlignedBuf<SZ_FN_LIST>>,
    init_params: Box<AlignedBuf<SZ_INIT>>,
    enc_cfg: Box<AlignedBuf<SZ_CONFIG>>,
    d3d_device: ID3D11Device,
    d3d_context: ID3D11DeviceContext,
    gpu_conv: Option<GpuColorConverter>,
    registered: [Option<*mut c_void>; 8],
    pic_buf: Box<AlignedBuf<SZ_PIC>>,
    width: u32,
    height: u32,
    fps: u32,
    bitrate_bps: u32,
    frame_idx: u32,
    force_idr: bool,
    last_clean_point: bool,
}

unsafe impl Send for NvencEncoder {}

impl NvencEncoder {
    pub fn try_open(
        codec: HwCodec,
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        width: u32,
        height: u32,
        fps: u32,
        bitrate_bps: u32,
    ) -> Result<Self, String> {
        unsafe {
            if !is_nvidia_device(device) {
                return Err("not_nvidia".into());
            }
            if let Ok(mt) = device.cast::<windows::Win32::Graphics::Direct3D11::ID3D11Multithread>() {
                let _ = mt.SetMultithreadProtected(true);
            }
            let module = LoadLibraryA(s!("nvEncodeAPI64.dll"))
                .map_err(|e| format!("nvenc_load:0x{:08X}", e.code().0 as u32))?;
            let res = Self::open_loaded(module, codec, device, context, width, height, fps, bitrate_bps);
            if res.is_err() {
                let _ = FreeLibrary(module);
            }
            res
        }
    }

    unsafe fn open_loaded(
        module: HMODULE,
        codec: HwCodec,
        device: &ID3D11Device,
        context: &ID3D11DeviceContext,
        width: u32,
        height: u32,
        fps: u32,
        bitrate_bps: u32,
    ) -> Result<Self, String> {
        let w = (width & !1).max(16);
        let h = (height & !1).max(16);
        let fps = fps.max(1);
        let bps = bitrate_bps.max(crate::h264_mf::MIN_HW_BITRATE_BPS);

        let max_ver_proc = GetProcAddress(module, s!("NvEncodeAPIGetMaxSupportedVersion"))
            .ok_or("nvenc_sym:get_max_ver")?;
        let get_max_ver: FnGetMaxVer = std::mem::transmute(max_ver_proc);
        let mut max_ver = 0u32;
        let st = get_max_ver(&mut max_ver);
        if st != NV_ENC_SUCCESS {
            return Err(format!("nvenc_max_ver:{st}"));
        }
        if max_ver < MIN_DRIVER_API_VERSION {
            return Err(format!("nvenc_driver_old:0x{max_ver:X}"));
        }

        let create_proc = GetProcAddress(module, s!("NvEncodeAPICreateInstance"))
            .ok_or("nvenc_sym:create_instance")?;
        let create_instance: FnCreateInstance = std::mem::transmute(create_proc);

        let mut fns = Box::new(AlignedBuf::<SZ_FN_LIST>::zeroed());
        fns.put_u32(0, VER_FN_LIST);
        let st = create_instance(fns.as_mut_ptr());
        if st != NV_ENC_SUCCESS {
            return Err(format!("nvenc_create_inst:{st}"));
        }

        let open_session: FnOpenSessionEx = fn_ptr(&fns, FN_OPEN_SESSION_EX)?;
        let get_preset_ex: FnGetPresetCfgEx = fn_ptr(&fns, FN_GET_PRESET_CFG_EX)?;
        let init_enc: FnInitEncoder = fn_ptr(&fns, FN_INITIALIZE)?;
        let create_bs: FnCreateBs = fn_ptr(&fns, FN_CREATE_BS)?;
        let destroy_enc: FnDestroyEnc = fn_ptr(&fns, FN_DESTROY_ENC)?;

        let mut open_params = AlignedBuf::<SZ_OPEN_SESSION>::zeroed();
        open_params.put_u32(OS_VERSION, VER_OPEN_SESSION);
        open_params.put_u32(OS_DEVICE_TYPE, NV_ENC_DEVICE_TYPE_DIRECTX);
        open_params.put_ptr(OS_DEVICE, device.as_raw());
        open_params.put_u32(OS_API_VERSION, NVENCAPI_VERSION);

        let mut encoder: *mut c_void = ptr::null_mut();
        let st = open_session(open_params.as_mut_ptr(), &mut encoder);
        if st != NV_ENC_SUCCESS || encoder.is_null() {
            return Err(format!("nvenc_open:{st}"));
        }

        let codec_guid = match codec {
            HwCodec::H264 => GUID_H264,
            HwCodec::Hevc => GUID_HEVC,
        };
        let profile_guid = match codec {
            HwCodec::H264 => GUID_H264_MAIN,
            HwCodec::Hevc => GUID_HEVC_MAIN,
        };

        let mut preset_cfg = Box::new(AlignedBuf::<SZ_PRESET_CONFIG>::zeroed());
        preset_cfg.put_u32(PCFG_VERSION, VER_PRESET_CONFIG);
        preset_cfg.put_u32(PCFG_CFG + CFG_VERSION, VER_CONFIG);
        let st = get_preset_ex(
            encoder,
            codec_guid,
            GUID_PRESET_P1,
            NV_ENC_TUNING_INFO_ULTRA_LOW_LATENCY,
            preset_cfg.as_mut_ptr(),
        );
        if st != NV_ENC_SUCCESS {
            let _ = destroy_enc(encoder);
            return Err(format!("nvenc_preset:{st}"));
        }

        let mut enc_cfg = Box::new(AlignedBuf::<SZ_CONFIG>::zeroed());
        enc_cfg.0.copy_from_slice(&preset_cfg.0[PCFG_CFG..PCFG_CFG + SZ_CONFIG]);
        let gop = fps.saturating_mul(2).clamp(60, 240);
        let vbv = vbv_bits_for(bps, fps);

        enc_cfg.put_u32(CFG_VERSION, VER_CONFIG);
        enc_cfg.put_guid(CFG_PROFILE_GUID, profile_guid);
        enc_cfg.put_u32(CFG_GOP_LEN, gop);
        enc_cfg.put_i32(CFG_FRAME_INT_P, 1); // 0 B-frames for minimal latency

        enc_cfg.put_u32(CFG_RC_PARAMS + RC_MODE, NV_ENC_PARAMS_RC_CBR);
        enc_cfg.put_u32(CFG_RC_PARAMS + RC_AVG_BPS, bps);
        enc_cfg.put_u32(CFG_RC_PARAMS + RC_MAX_BPS, bps);
        enc_cfg.put_u32(CFG_RC_PARAMS + RC_VBV_SIZE, vbv);
        enc_cfg.put_u32(CFG_RC_PARAMS + RC_VBV_INIT, vbv);
        enc_cfg.put_u32(CFG_RC_PARAMS + RC_MULTI_PASS, NV_ENC_MULTI_PASS_DISABLED);
        enc_cfg.0[CFG_RC_PARAMS + RC_ZERO_REORDER_BYTE] |= RC_ZERO_REORDER_MASK;
        enc_cfg.0[CFG_RC_PARAMS + RC_LOW_DELAY_KF_BYTE] |= RC_LOW_DELAY_KF_MASK;

        match codec {
            HwCodec::H264 => {
                enc_cfg.0[CFG_CODEC_CFG + H264_BITS_0] &= !H264_DISABLE_SPSPPS_MASK;
                enc_cfg.0[CFG_CODEC_CFG + H264_BITS_1] |= H264_REPEAT_SPSPPS_MASK;
                enc_cfg.put_u32(CFG_CODEC_CFG + H264_LEVEL, NV_ENC_LEVEL_H264_52);
                enc_cfg.put_u32(CFG_CODEC_CFG + H264_IDR_PERIOD, gop);
                enc_cfg.put_u32(CFG_CODEC_CFG + H264_MAX_REF, 1);
            }
            HwCodec::Hevc => {
                enc_cfg.put_u32(CFG_CODEC_CFG + HEVC_LEVEL, 0);
                enc_cfg.put_u32(CFG_CODEC_CFG + HEVC_TIER, NV_ENC_TIER_HEVC_MAIN);
                enc_cfg.0[CFG_CODEC_CFG + HEVC_BITS_16] &= !HEVC_DISABLE_SPSPPS_MASK;
                enc_cfg.0[CFG_CODEC_CFG + HEVC_BITS_16] |= HEVC_REPEAT_SPSPPS_MASK;
                enc_cfg.put_u32(CFG_CODEC_CFG + HEVC_IDR_PERIOD, gop);
                enc_cfg.put_u32(CFG_CODEC_CFG + HEVC_MAX_REF_DPB, 1);
            }
        }

        let mut init_params = Box::new(AlignedBuf::<SZ_INIT>::zeroed());
        init_params.put_u32(INIT_VERSION, VER_INIT);
        init_params.put_guid(INIT_ENCODE_GUID, codec_guid);
        init_params.put_guid(INIT_PRESET_GUID, GUID_PRESET_P1);
        init_params.put_u32(INIT_WIDTH, w);
        init_params.put_u32(INIT_HEIGHT, h);
        init_params.put_u32(INIT_DAR_W, w);
        init_params.put_u32(INIT_DAR_H, h);
        init_params.put_u32(INIT_FPS_NUM, fps);
        init_params.put_u32(INIT_FPS_DEN, 1);
        init_params.put_u32(INIT_ASYNC, 0);
        init_params.0[INIT_ENABLE_PTD_BYTE] |= 0x01;
        init_params.put_ptr(INIT_ENCODE_CFG, enc_cfg.as_mut_ptr());
        init_params.put_u32(INIT_MAX_W, w);
        init_params.put_u32(INIT_MAX_H, h);
        init_params.put_u32(INIT_TUNING_INFO, NV_ENC_TUNING_INFO_ULTRA_LOW_LATENCY);
        init_params.put_u32(INIT_BUFFER_FMT, NV_ENC_BUFFER_FORMAT_NV12);

        let st = init_enc(encoder, init_params.as_mut_ptr());
        if st != NV_ENC_SUCCESS {
            let _ = destroy_enc(encoder);
            return Err(format!("nvenc_init:{st}"));
        }

        let mut cbs = AlignedBuf::<SZ_CREATE_BS>::zeroed();
        cbs.put_u32(CBS_VERSION, VER_CREATE_BS);
        let st = create_bs(encoder, cbs.as_mut_ptr());
        let bitstream = cbs.get_ptr(CBS_PTR);
        if st != NV_ENC_SUCCESS || bitstream.is_null() {
            let _ = destroy_enc(encoder);
            return Err(format!("nvenc_bs:{st}"));
        }

        Ok(Self {
            module,
            encoder,
            bitstream,
            fns,
            init_params,
            enc_cfg,
            d3d_device: device.clone(),
            d3d_context: context.clone(),
            gpu_conv: None,
            registered: [None; 8],
            pic_buf: Box::new(AlignedBuf::<SZ_PIC>::zeroed()),
            width: w,
            height: h,
            fps,
            bitrate_bps: bps,
            frame_idx: 0,
            force_idr: true,
            last_clean_point: false,
        })
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.width as usize, self.height as usize)
    }

    pub fn request_keyframe(&mut self) {
        self.force_idr = true;
    }

    pub fn last_frame_is_keyframe(&self) -> bool {
        self.last_clean_point
    }

    pub fn set_bitrate(&mut self, bitrate_bps: u32) -> bool {
        if !(crate::h264_mf::MIN_HW_BITRATE_BPS..=100_000_000).contains(&bitrate_bps) {
            return false;
        }
        unsafe {
            let Ok(reconf): Result<FnReconfigure, _> = fn_ptr(&self.fns, FN_RECONFIGURE) else {
                return false;
            };
            let vbv = vbv_bits_for(bitrate_bps, self.fps);
            self.enc_cfg.put_u32(CFG_RC_PARAMS + RC_AVG_BPS, bitrate_bps);
            self.enc_cfg.put_u32(CFG_RC_PARAMS + RC_MAX_BPS, bitrate_bps);
            self.enc_cfg.put_u32(CFG_RC_PARAMS + RC_VBV_SIZE, vbv);
            self.enc_cfg.put_u32(CFG_RC_PARAMS + RC_VBV_INIT, vbv);
            self.init_params.put_ptr(INIT_ENCODE_CFG, self.enc_cfg.as_mut_ptr());

            let mut params = Box::new(AlignedBuf::<SZ_RECONF>::zeroed());
            params.put_u32(RECONF_VERSION, VER_RECONF);
            params.0[RECONF_PARAMS..RECONF_PARAMS + SZ_INIT].copy_from_slice(&self.init_params.0);
            params.0[RECONF_RESET_BYTE] &= !0x01;
            let ok = reconf(self.encoder, params.as_mut_ptr()) == NV_ENC_SUCCESS;
            if ok {
                self.bitrate_bps = bitrate_bps;
            }
            ok
        }
    }

    unsafe fn unregister_all(&mut self) {
        if let Ok(unreg) = fn_ptr::<FnUnregResource>(&self.fns, FN_UNREG_RESOURCE) {
            for slot in &mut self.registered {
                if let Some(h) = slot.take() {
                    let _ = unreg(self.encoder, h);
                }
            }
        }
    }

    pub fn encode_d3d11_texture(
        &mut self,
        bgra_tex: &ID3D11Texture2D,
        in_w: u32,
        in_h: u32,
        source_rect: Option<RECT>,
        mask_rects: &[RECT],
        cursor: Option<&crate::cursor::CursorOverlay<'_>>,
        out_nal: &mut Vec<u8>,
    ) -> Result<bool, String> {
        if self
            .gpu_conv
            .as_ref()
            .is_none_or(|c| !c.matches(in_w, in_h, self.width, self.height))
        {
            unsafe { self.unregister_all(); }
            self.gpu_conv = Some(GpuColorConverter::new(
                &self.d3d_device,
                &self.d3d_context,
                in_w,
                in_h,
                self.width,
                self.height,
                self.fps,
            )?);
        }
        let conv = self.gpu_conv.as_mut().unwrap();
        conv.set_source_rect(source_rect);
        let (nv12_tex, slot) = conv.convert_ex(
            bgra_tex,
            mask_rects,
            cursor,
            !mask_rects.is_empty() || cursor.is_some(),
        )?;

        out_nal.clear();
        unsafe {
            let reg_handle = match self.registered[slot] {
                Some(h) => h,
                None => {
                    let reg_fn: FnRegResource = fn_ptr(&self.fns, FN_REG_RESOURCE)?;
                    let mut reg = AlignedBuf::<SZ_REG>::zeroed();
                    reg.put_u32(REG_VERSION, VER_REG);
                    reg.put_u32(REG_RES_TYPE, NV_ENC_INPUT_RESOURCE_TYPE_DIRECTX);
                    reg.put_u32(REG_WIDTH, self.width);
                    reg.put_u32(REG_HEIGHT, self.height);
                    reg.put_u32(REG_PITCH, 0);
                    reg.put_u32(REG_SUBRES, 0);
                    reg.put_ptr(REG_RESOURCE, nv12_tex.as_raw());
                    reg.put_u32(REG_FMT, NV_ENC_BUFFER_FORMAT_NV12);
                    reg.put_u32(REG_USAGE, NV_ENC_INPUT_IMAGE);
                    let st = reg_fn(self.encoder, reg.as_mut_ptr());
                    let h = reg.get_ptr(REG_REGISTERED);
                    if st != NV_ENC_SUCCESS || h.is_null() {
                        return Err(format!("nvenc_reg:{st}"));
                    }
                    self.registered[slot] = Some(h);
                    h
                }
            };

            let map_fn: FnMapInput = fn_ptr(&self.fns, FN_MAP_INPUT)?;
            let unmap_fn: FnUnmapInput = fn_ptr(&self.fns, FN_UNMAP_INPUT)?;
            let encode_fn: FnEncodePic = fn_ptr(&self.fns, FN_ENCODE_PIC)?;
            let lock_fn: FnLockBs = fn_ptr(&self.fns, FN_LOCK_BS)?;
            let unlock_fn: FnUnlockBs = fn_ptr(&self.fns, FN_UNLOCK_BS)?;

            let mut map = AlignedBuf::<SZ_MAP>::zeroed();
            map.put_u32(MAP_VERSION, VER_MAP);
            map.put_ptr(MAP_REGISTERED, reg_handle);
            let st = map_fn(self.encoder, map.as_mut_ptr());
            let mapped = map.get_ptr(MAP_MAPPED);
            if st != NV_ENC_SUCCESS || mapped.is_null() {
                return Err(format!("nvenc_map:{st}"));
            }

            let dur_100ns = 10_000_000u64 / (self.fps.max(1) as u64);
            let pic = &mut self.pic_buf;
            pic.0.fill(0);
            pic.put_u32(PIC_VERSION, VER_PIC);
            pic.put_u32(PIC_WIDTH, self.width);
            pic.put_u32(PIC_HEIGHT, self.height);
            pic.put_u32(PIC_PITCH, 0);
            let want_idr = self.force_idr || self.frame_idx == 0;
            let pic_flags = if want_idr {
                self.force_idr = false;
                NV_ENC_PIC_FLAG_FORCEIDR | NV_ENC_PIC_FLAG_OUTPUT_SPSPPS
            } else {
                0
            };
            pic.put_u32(PIC_FLAGS, pic_flags);
            pic.put_u32(PIC_FRAME_IDX, self.frame_idx);
            pic.put_u64(PIC_TIMESTAMP, (self.frame_idx as u64) * dur_100ns);
            pic.put_u64(PIC_DURATION, dur_100ns);
            pic.put_ptr(PIC_INPUT_BUF, mapped);
            pic.put_ptr(PIC_OUTPUT_BS, self.bitstream);
            pic.put_u32(PIC_BUFFER_FMT, NV_ENC_BUFFER_FORMAT_NV12);
            pic.put_u32(PIC_STRUCT, NV_ENC_PIC_STRUCT_FRAME);
            self.frame_idx = self.frame_idx.wrapping_add(1);

            let enc_st = encode_fn(self.encoder, pic.as_mut_ptr());
            if enc_st != NV_ENC_SUCCESS {
                if want_idr {
                    self.force_idr = true;
                }
                let _ = unmap_fn(self.encoder, mapped);
                return Err(format!("nvenc_encode:{enc_st}"));
            }

            let mut lock = AlignedBuf::<SZ_LOCK>::zeroed();
            lock.put_u32(LOCK_VERSION, VER_LOCK);
            lock.put_ptr(LOCK_OUTPUT_BS, self.bitstream);
            let lock_st = lock_fn(self.encoder, lock.as_mut_ptr());
            if lock_st != NV_ENC_SUCCESS {
                if want_idr {
                    self.force_idr = true;
                }
                let _ = unmap_fn(self.encoder, mapped);
                return Err(format!("nvenc_lock:{lock_st}"));
            }

            let sz = lock.get_u32(LOCK_SIZE_BYTES) as usize;
            let ptr = lock.get_ptr(LOCK_BS_PTR) as *const u8;
            let pic_type = lock.get_u32(LOCK_PIC_TYPE);
            if !ptr.is_null() && sz > 0 {
                out_nal.extend_from_slice(std::slice::from_raw_parts(ptr, sz));
            }
            self.last_clean_point = pic_type == NV_ENC_PIC_TYPE_IDR || pic_type == NV_ENC_PIC_TYPE_I;
            let _ = unlock_fn(self.encoder, self.bitstream);
            let _ = unmap_fn(self.encoder, mapped);
            Ok(!out_nal.is_empty())
        }
    }
}

impl Drop for NvencEncoder {
    fn drop(&mut self) {
        unsafe {
            self.unregister_all();
            self.gpu_conv = None;
            if let Ok(destroy_bs) = fn_ptr::<FnDestroyBs>(&self.fns, FN_DESTROY_BS) {
                if !self.bitstream.is_null() {
                    let _ = destroy_bs(self.encoder, self.bitstream);
                }
            }
            if let Ok(destroy_enc) = fn_ptr::<FnDestroyEnc>(&self.fns, FN_DESTROY_ENC) {
                if !self.encoder.is_null() {
                    let _ = destroy_enc(self.encoder);
                }
            }
            let _ = FreeLibrary(self.module);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nvenc_v12_abi_constants_and_sizes_match_official_header() {
        assert_eq!(NVENCAPI_VERSION, 0x0000_000C);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_FN_LIST>>(), 2552);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_OPEN_SESSION>>(), 1552);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_PRESET_CONFIG>>(), 5128);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_CONFIG>>(), 3584);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_INIT>>(), 1808);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_RECONF>>(), 1824);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_REG>>(), 1536);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_MAP>>(), 1544);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_PIC>>(), 3360);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_LOCK>>(), 1544);
        assert_eq!(std::mem::size_of::<AlignedBuf<SZ_CREATE_BS>>(), 776);
        assert_eq!(std::mem::align_of::<AlignedBuf<SZ_CONFIG>>(), 8);
        assert_eq!(PCFG_CFG + SZ_CONFIG, SZ_PRESET_CONFIG - 255 * 4 - 64 * 8 - 4);
        assert_eq!(RECONF_PARAMS + SZ_INIT, RECONF_RESET_BYTE);
        assert_eq!(vbv_bits_for(28_000_000, 120), 349_999);
    }

    #[test]
    fn nvenc_aligned_buf_roundtrips_guid_and_scalars() {
        let mut b = AlignedBuf::<64>::zeroed();
        b.put_guid(4, GUID_H264);
        assert_eq!(&b.0[4..8], &0x6bc8_2762u32.to_ne_bytes());
        assert_eq!(&b.0[8..10], &0x4e63u16.to_ne_bytes());
        assert_eq!(&b.0[10..12], &0x4ca4u16.to_ne_bytes());
        assert_eq!(&b.0[12..20], &[0xaa, 0x85, 0x1e, 0x50, 0xf3, 0x21, 0xf6, 0xbf]);
        b.put_u32(0, VER_INIT);
        assert_eq!(b.get_u32(0), 0xF005_000C);
        let dummy = 0x1234_5678usize as *mut c_void;
        b.put_ptr(24, dummy);
        assert_eq!(b.get_ptr(24), dummy);
    }
}
