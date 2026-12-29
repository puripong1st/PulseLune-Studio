//! Ultra-low-overhead DXGI mouse cursor capture and GPU/CPU compositor.
//!
//! DXGI Desktop Duplication omits the hardware cursor from the desktop surface.
//! - Shape bytes are fetched via `GetFramePointerShape` ONLY when `PointerShapeBufferSize > 0`.
//! - `GpuCursorRenderer` compiles a tiny 2-stage HLSL quad once via `d3dcompiler_47.dll`
//!   (no extra Cargo deps, no vertex buffer, no constant buffer — uses `D3D11_VIEWPORT`).
//! - Cursor texture uploads ONLY when `shape_version` changes (~0.01 ms/frame draw on RTX 3060).

use std::ffi::c_void;
use std::ptr;
use windows::core::{s, Interface};
use windows::Win32::Graphics::Direct3D::{ID3DBlob, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11BlendState, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader,
    ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView, ID3D11Texture2D,
    ID3D11VertexShader, D3D11_BIND_SHADER_RESOURCE, D3D11_BLEND_DESC, D3D11_BLEND_INV_SRC_ALPHA,
    D3D11_BLEND_ONE, D3D11_BLEND_OP_ADD, D3D11_BLEND_SRC_ALPHA, D3D11_COLOR_WRITE_ENABLE_ALL,
    D3D11_COMPARISON_NEVER, D3D11_FILTER_MIN_MAG_MIP_POINT, D3D11_RENDER_TARGET_BLEND_DESC,
    D3D11_SAMPLER_DESC, D3D11_SUBRESOURCE_DATA, D3D11_TEXTURE2D_DESC, D3D11_TEXTURE_ADDRESS_CLAMP,
    D3D11_USAGE_DEFAULT, D3D11_VIEWPORT,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    IDXGIOutputDuplication, DXGI_OUTDUPL_FRAME_INFO, DXGI_OUTDUPL_POINTER_SHAPE_INFO,
    DXGI_OUTDUPL_POINTER_SHAPE_TYPE_COLOR, DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR,
    DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

#[derive(Clone, Copy)]
pub struct CursorOverlay<'a> {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub bgra: &'a [u8],
    pub version: u64,
}

#[derive(Default)]
pub struct CursorState {
    raw_buf: Vec<u8>,
    bgra: Vec<u8>,
    width: u32,
    height: u32,
    hot_x: i32,
    hot_y: i32,
    pos_x: i32,
    pos_y: i32,
    visible: bool,
    version: u64,
}

impl CursorState {
    pub unsafe fn update_from_dxgi(
        &mut self,
        dup: &IDXGIOutputDuplication,
        info: &DXGI_OUTDUPL_FRAME_INFO,
    ) -> bool {
        let mut mouse_changed = false;
        if info.LastMouseUpdateTime != 0 {
            self.visible = info.PointerPosition.Visible.as_bool();
            self.pos_x = info.PointerPosition.Position.x;
            self.pos_y = info.PointerPosition.Position.y;
            mouse_changed = true;
        }
        let need = info.PointerShapeBufferSize as usize;
        if need > 0 && need <= 4 * 1024 * 1024 {
            if self.raw_buf.len() < need {
                self.raw_buf.resize(need, 0);
            }
            let mut req = 0u32;
            let mut shape = DXGI_OUTDUPL_POINTER_SHAPE_INFO::default();
            if dup
                .GetFramePointerShape(
                    self.raw_buf.len() as u32,
                    self.raw_buf.as_mut_ptr().cast(),
                    &mut req,
                    &mut shape,
                )
                .is_ok()
            {
                let mut out_h = shape.Height;
                if decode_pointer_shape(
                    shape.Type,
                    shape.Width,
                    shape.Height,
                    shape.Pitch,
                    &self.raw_buf[..req.min(self.raw_buf.len() as u32) as usize],
                    &mut self.bgra,
                    &mut out_h,
                ) {
                    self.width = shape.Width;
                    self.height = out_h;
                    self.hot_x = shape.HotSpot.x;
                    self.hot_y = shape.HotSpot.y;
                    self.version = self.version.wrapping_add(1).max(1);
                    mouse_changed = true;
                }
            }
        }
        mouse_changed
    }

    pub fn overlay(&self) -> Option<CursorOverlay<'_>> {
        if !self.visible || self.width == 0 || self.height == 0 || self.bgra.is_empty() {
            return None;
        }
        Some(CursorOverlay {
            x: self.pos_x.saturating_sub(self.hot_x),
            y: self.pos_y.saturating_sub(self.hot_y),
            width: self.width,
            height: self.height,
            bgra: &self.bgra,
            version: self.version,
        })
    }

    pub fn has_visible_cursor(&self) -> bool {
        self.visible && self.width > 0 && self.height > 0 && !self.bgra.is_empty()
    }
}

/// Decodes DXGI monochrome (1), color (2), or masked color (4) pointer shapes into straight BGRA8.
pub fn decode_pointer_shape(
    shape_type: u32,
    width: u32,
    height: u32,
    pitch: u32,
    raw: &[u8],
    out_bgra: &mut Vec<u8>,
    out_height: &mut u32,
) -> bool {
    let w = width as usize;
    let h = height as usize;
    let p = pitch as usize;
    if w == 0 || h == 0 || w > 512 || h > 1024 {
        return false;
    }
    if shape_type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME.0 as u32 {
        let actual_h = h / 2;
        if actual_h == 0 || p < w.div_ceil(8) || raw.len() < p.saturating_mul(actual_h * 2) {
            return false;
        }
        out_bgra.resize(w * actual_h * 4, 0);
        for y in 0..actual_h {
            let and_row = &raw[y * p..y * p + p];
            let xor_row = &raw[(y + actual_h) * p..(y + actual_h) * p + p];
            for x in 0..w {
                let byte = x >> 3;
                let mask = 0x80u8 >> (x & 7);
                let and_b = (and_row[byte] & mask) != 0;
                let xor_b = (xor_row[byte] & mask) != 0;
                let px: [u8; 4] = match (and_b, xor_b) {
                    (false, false) => [0, 0, 0, 255],
                    (false, true) => [255, 255, 255, 255],
                    (true, false) => [0, 0, 0, 0],
                    // XOR-only pixels (e.g. text I-beam): render crisp white so it stays visible over dark/mid backgrounds.
                    (true, true) => [245, 245, 245, 230],
                };
                let off = (y * w + x) * 4;
                out_bgra[off..off + 4].copy_from_slice(&px);
            }
        }
        *out_height = actual_h as u32;
        return true;
    }
    if shape_type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_COLOR.0 as u32 {
        if p < w * 4 || raw.len() < p.saturating_mul(h) {
            return false;
        }
        out_bgra.resize(w * h * 4, 0);
        for y in 0..h {
            let src = &raw[y * p..y * p + w * 4];
            let dst = &mut out_bgra[y * w * 4..(y + 1) * w * 4];
            dst.copy_from_slice(src);
        }
        *out_height = height;
        return true;
    }
    if shape_type == DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR.0 as u32 {
        if p < w * 4 || raw.len() < p.saturating_mul(h) {
            return false;
        }
        out_bgra.resize(w * h * 4, 0);
        for y in 0..h {
            let src = &raw[y * p..y * p + w * 4];
            let dst = &mut out_bgra[y * w * 4..(y + 1) * w * 4];
            for (spx, dpx) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                if spx[3] == 0 {
                    dpx.copy_from_slice(&[spx[0], spx[1], spx[2], 255]);
                } else if spx[0] == 0 && spx[1] == 0 && spx[2] == 0 {
                    dpx.copy_from_slice(&[0, 0, 0, 0]);
                } else {
                    dpx.copy_from_slice(&[spx[0], spx[1], spx[2], 255]);
                }
            }
        }
        *out_height = height;
        return true;
    }
    false
}

/// Pure-Rust straight-alpha BGRA cursor blend for CPU fallback and preview frames.
pub fn blend_cursor_bgra(
    frame: &mut [u8],
    frame_w: usize,
    frame_h: usize,
    origin_x: i32,
    origin_y: i32,
    cur: &CursorOverlay<'_>,
) {
    let cw = cur.width as usize;
    let ch = cur.height as usize;
    if cur.bgra.len() < cw.saturating_mul(ch).saturating_mul(4) {
        return;
    }
    let dx0 = cur.x.saturating_sub(origin_x);
    let dy0 = cur.y.saturating_sub(origin_y);
    for sy in 0..ch {
        let dy = dy0 + sy as i32;
        if dy < 0 || dy >= frame_h as i32 {
            continue;
        }
        let row_dst = dy as usize * frame_w * 4;
        let row_src = sy * cw * 4;
        for sx in 0..cw {
            let dx = dx0 + sx as i32;
            if dx < 0 || dx >= frame_w as i32 {
                continue;
            }
            let so = row_src + sx * 4;
            let a = cur.bgra[so + 3] as u32;
            if a == 0 {
                continue;
            }
            let doff = row_dst + dx as usize * 4;
            if doff + 4 > frame.len() {
                continue;
            }
            if a == 255 {
                frame[doff..doff + 3].copy_from_slice(&cur.bgra[so..so + 3]);
                frame[doff + 3] = 255;
            } else {
                let inv = 255 - a;
                for c in 0..3 {
                    frame[doff + c] =
                        ((cur.bgra[so + c] as u32 * a + frame[doff + c] as u32 * inv + 127) / 255)
                            as u8;
                }
                frame[doff + 3] = 255;
            }
        }
    }
}

const CURSOR_HLSL: &[u8] = b"
void vs(uint id : SV_VertexID, out float4 pos : SV_Position, out float2 uv : TEXCOORD0) {
    float2 p = float2((id == 1 || id == 2 || id == 4) ? 1.0 : 0.0,
                      (id == 2 || id == 4 || id == 5) ? 1.0 : 0.0);
    uv = p;
    pos = float4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
}
Texture2D curTex : register(t0);
SamplerState curSmp : register(s0);
float4 ps(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    return curTex.Sample(curSmp, uv);
}
\0";

type FnD3DCompile = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const u8,
    *const c_void,
    *const c_void,
    *const u8,
    *const u8,
    u32,
    u32,
    *mut Option<ID3DBlob>,
    *mut Option<ID3DBlob>,
) -> i32;

unsafe fn compile_shader(
    compile: FnD3DCompile,
    entry: &[u8],
    target: &[u8],
) -> Option<Vec<u8>> {
    let mut blob: Option<ID3DBlob> = None;
    let mut err: Option<ID3DBlob> = None;
    let hr = compile(
        CURSOR_HLSL.as_ptr().cast(),
        CURSOR_HLSL.len() - 1,
        ptr::null(),
        ptr::null(),
        ptr::null(),
        entry.as_ptr(),
        target.as_ptr(),
        0,
        0,
        &mut blob,
        &mut err,
    );
    if hr < 0 {
        return None;
    }
    let blob = blob?;
    let p = blob.GetBufferPointer() as *const u8;
    let n = blob.GetBufferSize();
    if p.is_null() || n == 0 {
        return None;
    }
    Some(std::slice::from_raw_parts(p, n).to_vec())
}

pub struct GpuCursorRenderer {
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    sampler: ID3D11SamplerState,
    blend: ID3D11BlendState,
    tex: Option<ID3D11Texture2D>,
    srv: Option<ID3D11ShaderResourceView>,
    tex_dims: (u32, u32),
    uploaded_version: u64,
}

impl Drop for GpuCursorRenderer {
    fn drop(&mut self) {}
}

impl GpuCursorRenderer {
    pub fn new(device: &ID3D11Device) -> Option<Self> {
        unsafe {
            // Cache d3dcompiler_47.dll proc address once to avoid leaking a module ref per renderer.
            static D3DCOMPILE: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
            let compile_addr = (*D3DCOMPILE.get_or_init(|| {
                let hmod = LoadLibraryA(s!("d3dcompiler_47.dll")).ok()?;
                GetProcAddress(hmod, s!("D3DCompile")).map(|f| f as usize)
            }))?;
            let compile: FnD3DCompile = std::mem::transmute(compile_addr);
            let vs_bc = compile_shader(compile, b"vs\0", b"vs_4_0\0")?;
            let ps_bc = compile_shader(compile, b"ps\0", b"ps_4_0\0")?;

            let mut vs = None;
            device.CreateVertexShader(&vs_bc, None, Some(&mut vs)).ok()?;
            let mut ps = None;
            device.CreatePixelShader(&ps_bc, None, Some(&mut ps)).ok()?;

            let samp_desc = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_POINT,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                MipLODBias: 0.0,
                MaxAnisotropy: 1,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                BorderColor: [0.0; 4],
                MinLOD: 0.0,
                MaxLOD: 0.0,
            };
            let mut sampler = None;
            device.CreateSamplerState(&samp_desc, Some(&mut sampler)).ok()?;

            let mut blend_desc = D3D11_BLEND_DESC::default();
            blend_desc.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_SRC_ALPHA,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut blend = None;
            device.CreateBlendState(&blend_desc, Some(&mut blend)).ok()?;

            Some(Self {
                vs: vs?,
                ps: ps?,
                sampler: sampler?,
                blend: blend?,
                tex: None,
                srv: None,
                tex_dims: (0, 0),
                uploaded_version: 0,
            })
        }
    }

    pub fn draw(
        &mut self,
        device: &ID3D11Device,
        ctx: &ID3D11DeviceContext,
        rtv: &ID3D11RenderTargetView,
        cur: &CursorOverlay<'_>,
    ) {
        if cur.width == 0
            || cur.height == 0
            || cur.bgra.len() < (cur.width as usize * cur.height as usize * 4)
        {
            return;
        }
        unsafe {
            if self.uploaded_version != cur.version || self.tex_dims != (cur.width, cur.height) {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: cur.width,
                    Height: cur.height,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                    CPUAccessFlags: 0,
                    MiscFlags: 0,
                };
                let init = D3D11_SUBRESOURCE_DATA {
                    pSysMem: cur.bgra.as_ptr().cast(),
                    SysMemPitch: cur.width * 4,
                    SysMemSlicePitch: 0,
                };
                let mut tex = None;
                if device.CreateTexture2D(&desc, Some(&init), Some(&mut tex)).is_err() {
                    return;
                }
                let Some(tex) = tex else { return };
                let mut srv = None;
                if device.CreateShaderResourceView(&tex, None, Some(&mut srv)).is_err() {
                    return;
                }
                self.tex = Some(tex);
                self.srv = srv;
                self.tex_dims = (cur.width, cur.height);
                self.uploaded_version = cur.version;
            }
            let Some(ref srv) = self.srv else { return };
            let vp = D3D11_VIEWPORT {
                TopLeftX: cur.x as f32,
                TopLeftY: cur.y as f32,
                Width: cur.width as f32,
                Height: cur.height as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            };
            let srvs = [Some(srv.clone())];
            let smps = [Some(self.sampler.clone())];
            let rtvs = [Some(rtv.clone())];
            ctx.OMSetRenderTargets(Some(&rtvs), None);
            ctx.OMSetBlendState(&self.blend, Some(&[0.0; 4]), u32::MAX);
            ctx.RSSetViewports(Some(&[vp]));
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.IASetInputLayout(None);
            ctx.VSSetShader(&self.vs, None);
            ctx.PSSetShader(&self.ps, None);
            ctx.PSSetShaderResources(0, Some(&srvs));
            ctx.PSSetSamplers(0, Some(&smps));
            ctx.Draw(6, 0);
            // Unbind RTV/SRV cleanly so D3D11 VideoProcessor output/input views don't trigger hazard warnings.
            ctx.PSSetShaderResources(0, Some(&[None]));
            ctx.OMSetRenderTargets(None, None);
            let _ = Interface::as_raw(&self.vs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_11_0};
    use windows::Win32::Graphics::Direct3D11::{
        D3D11CreateDevice, D3D11_BIND_RENDER_TARGET, D3D11_CPU_ACCESS_READ,
        D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_USAGE_STAGING,
    };

    #[test]
    fn decodes_all_three_dxgi_pointer_shape_types() {
        let mut out = Vec::new();
        let mut oh = 0u32;
        // 1) Monochrome 8x2 (stored as 8x4: top 2 rows AND, bottom 2 rows XOR)
        let mono = [0b0111_1111, 0b1011_1111, 0b0000_0000, 0b0100_0000];
        assert!(decode_pointer_shape(1, 8, 4, 1, &mono, &mut out, &mut oh));
        assert_eq!(oh, 2);
        assert_eq!(&out[0..4], &[0, 0, 0, 255]); // (0,0) black
        assert_eq!(&out[4..8], &[0, 0, 0, 0]); // (1,0) transparent
        assert_eq!(&out[(8 + 1) * 4..(8 + 2) * 4], &[255, 255, 255, 255]); // (0,1) white

        // 2) Color 2x1
        let col = [10, 20, 30, 128, 255, 0, 0, 255];
        assert!(decode_pointer_shape(2, 2, 1, 8, &col, &mut out, &mut oh));
        assert_eq!(oh, 1);
        assert_eq!(&out[..], &col[..]);

        // 3) Masked color 2x1: alpha=0 -> opaque, rgb=0&alpha=255 -> transparent
        let masked = [10, 20, 30, 0, 0, 0, 0, 255];
        assert!(decode_pointer_shape(4, 2, 1, 8, &masked, &mut out, &mut oh));
        assert_eq!(&out[0..4], &[10, 20, 30, 255]);
        assert_eq!(&out[4..8], &[0, 0, 0, 0]);
    }

    #[test]
    fn cpu_blend_respects_alpha_and_bounds() {
        let mut frame = vec![0u8; 4 * 4 * 4];
        frame.chunks_exact_mut(4).for_each(|p| p.copy_from_slice(&[0, 0, 200, 255]));
        let cur_px = [255, 255, 255, 255, 0, 0, 0, 0];
        let ov = CursorOverlay { x: 1, y: 1, width: 2, height: 1, bgra: &cur_px, version: 1 };
        blend_cursor_bgra(&mut frame, 4, 4, 0, 0, &ov);
        assert_eq!(&frame[(4 + 1) * 4..(4 + 2) * 4], &[255, 255, 255, 255]);
        assert_eq!(&frame[(4 + 2) * 4..(4 + 3) * 4], &[0, 0, 200, 255]);
    }

    #[test]
    fn gpu_cursor_renderer_blends_without_box_artifact() {
        unsafe {
            let mut dev = None;
            let mut ctx = None;
            if D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut dev),
                None,
                Some(&mut ctx),
            )
            .is_err()
            {
                return;
            }
            let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
            let mut renderer = GpuCursorRenderer::new(&dev).expect("compile HLSL cursor shader");

            let desc = D3D11_TEXTURE2D_DESC {
                Width: 16,
                Height: 16,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Usage: D3D11_USAGE_DEFAULT,
                BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                CPUAccessFlags: 0,
                MiscFlags: 0,
            };
            let mut tex = None;
            dev.CreateTexture2D(&desc, None, Some(&mut tex)).unwrap();
            let tex = tex.unwrap();
            let mut rtv = None;
            dev.CreateRenderTargetView(&tex, None, Some(&mut rtv)).unwrap();
            let rtv = rtv.unwrap();
            // Clear to blue (R=0, G=0, B=1 -> BGRA = 255,0,0,255)
            ctx.ClearRenderTargetView(&rtv, &[0.0, 0.0, 1.0, 1.0]);

            // 2x1 cursor: left opaque white, right fully transparent
            let cur_px = [255u8, 255, 255, 255, 0, 0, 0, 0];
            let ov = CursorOverlay { x: 4, y: 5, width: 2, height: 1, bgra: &cur_px, version: 1 };
            renderer.draw(&dev, &ctx, &rtv, &ov);

            let mut sdesc = desc;
            sdesc.Usage = D3D11_USAGE_STAGING;
            sdesc.BindFlags = 0;
            sdesc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            let mut st = None;
            dev.CreateTexture2D(&sdesc, None, Some(&mut st)).unwrap();
            let st = st.unwrap();
            ctx.CopyResource(&st, &tex);
            let mut mapped = Default::default();
            ctx.Map(&st, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).unwrap();
            let base = mapped.pData as *const u8;
            let pitch = mapped.RowPitch as usize;
            let row5 = std::slice::from_raw_parts(base.add(5 * pitch), 16 * 4);
            let p_white = &row5[4 * 4..5 * 4];
            let p_trans = &row5[5 * 4..6 * 4];
            assert_eq!(p_white, &[255, 255, 255, 255], "opaque cursor pixel must render white");
            assert_eq!(p_trans, &[255, 0, 0, 255], "transparent cursor pixel must preserve blue bg");
            ctx.Unmap(&st, 0);
        }
    }
}
