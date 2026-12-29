//! Pintor de egui para Direct3D 11 (equipos donde el juego no usa la 12).

use std::collections::HashMap;

use egui::epaint::{Primitive, Vertex};
use egui::{ImageData, TextureFilter, TextureId};
use lex_ui::kit::{INVERT, LIVE};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::{D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, D3D11_SRV_DIMENSION_TEXTURE2D};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::IDXGISwapChain;
use windows::core::{Result, s};

use super::Frame;
use super::dx12::plain;

struct Texture {
    resource: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    nearest: bool,
    /// Sin transparencia, diga lo que diga la imagen.
    solid: bool,
}

struct Draw {
    clip: RECT,
    texture: TextureId,
    first: u32,
    count: u32,
    base: i32,
}

pub struct Dx11 {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    vs: ID3D11VertexShader,
    ps: ID3D11PixelShader,
    layout: ID3D11InputLayout,
    constants: ID3D11Buffer,
    blend: ID3D11BlendState,
    /// Invierte los colores que hay debajo.
    invert: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    depth: ID3D11DepthStencilState,
    samplers: [Option<ID3D11SamplerState>; 2],
    vertices: Option<(ID3D11Buffer, usize)>,
    indices: Option<(ID3D11Buffer, usize)>,
    textures: HashMap<TextureId, Texture>,
    draws: Vec<Draw>,
    pub live: super::live::Live11,
}

macro_rules! made {
    ($call:expr) => {{
        let mut out = None;
        $call(&mut out)?;
        out.ok_or_else(windows::core::Error::empty)?
    }};
}

impl Dx11 {
    pub fn new(device: &ID3D11Device) -> Result<Self> {
        unsafe {
            let (vs, ps) = (super::compile(s!("vs"), s!("vs_5_0"))?, super::compile(s!("ps"), s!("ps_5_0"))?);
            let (vs, ps) = (super::blob(&vs), super::blob(&ps));
            let element = |name, format, offset| D3D11_INPUT_ELEMENT_DESC { SemanticName: name, Format: format, AlignedByteOffset: offset, InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA, ..Default::default() };
            let elements = [element(s!("POSITION"), DXGI_FORMAT_R32G32_FLOAT, 0), element(s!("TEXCOORD"), DXGI_FORMAT_R32G32_FLOAT, 8), element(s!("COLOR"), DXGI_FORMAT_R8G8B8A8_UNORM, 16)];
            let mut blend = D3D11_BLEND_DESC::default();
            blend.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_INV_DEST_ALPHA,
                DestBlendAlpha: D3D11_BLEND_ONE,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut invert = blend;
            let t = &mut invert.RenderTarget[0];
            (t.SrcBlend, t.DestBlend, t.SrcBlendAlpha) = (D3D11_BLEND_INV_DEST_COLOR, D3D11_BLEND_INV_SRC_COLOR, D3D11_BLEND_ZERO);
            let raster = D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, ScissorEnable: true.into(), DepthClipEnable: true.into(), ..Default::default() };
            let sampler = |filter| D3D11_SAMPLER_DESC { Filter: filter, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, MaxLOD: f32::MAX, ..Default::default() };
            let constants = D3D11_BUFFER_DESC { ByteWidth: 16, Usage: D3D11_USAGE_DYNAMIC, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() };
            Ok(Self {
                context: device.GetImmediateContext()?,
                vs: made!(|o| device.CreateVertexShader(vs, None, Some(o))),
                ps: made!(|o| device.CreatePixelShader(ps, None, Some(o))),
                layout: made!(|o| device.CreateInputLayout(&elements, vs, Some(o))),
                constants: made!(|o| device.CreateBuffer(&constants, None, Some(o))),
                blend: made!(|o| device.CreateBlendState(&blend, Some(o))),
                invert: made!(|o| device.CreateBlendState(&invert, Some(o))),
                raster: made!(|o| device.CreateRasterizerState(&raster, Some(o))),
                depth: made!(|o| device.CreateDepthStencilState(&D3D11_DEPTH_STENCIL_DESC::default(), Some(o))),
                samplers: [
                    Some(made!(|o| device.CreateSamplerState(&sampler(D3D11_FILTER_MIN_MAG_MIP_LINEAR), Some(o)))),
                    Some(made!(|o| device.CreateSamplerState(&sampler(D3D11_FILTER_MIN_MAG_MIP_POINT), Some(o)))),
                ],
                device: device.clone(),
                vertices: None,
                indices: None,
                textures: HashMap::new(),
                draws: Vec::new(),
                live: super::live::Live11::default(),
            })
        }
    }

    pub fn paint(&mut self, chain: &IDXGISwapChain, mut frame: Frame) -> Result<()> {
        unsafe {
            for (id, deltas) in std::mem::take(&mut frame.textures.set) {
                for delta in deltas {
                    self.texture(id, &delta)?;
                }
            }
            self.live.apply(&self.context);
            let target: ID3D11Texture2D = chain.GetBuffer(0)?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            target.GetDesc(&mut desc);
            if let Some(shapes) = frame.shapes {
                self.upload(shapes, frame.scale, desc.Width as i32, desc.Height as i32)?;
            }
            if self.draws.iter().any(|d| d.texture == LIVE) {
                self.mirror(&target, &desc)?;
            } else {
                self.textures.remove(&LIVE);
            }
            if !self.draws.is_empty() {
                let view = D3D11_RENDER_TARGET_VIEW_DESC { Format: plain(desc.Format), ViewDimension: D3D11_RTV_DIMENSION_TEXTURE2D, ..Default::default() };
                let view = made!(|o| self.device.CreateRenderTargetView(&target, Some(&view), Some(o)));
                let saved = State::save(&self.context);
                self.draw(view, desc.Width as f32, desc.Height as f32, frame.scale)?;
                saved.restore(&self.context);
            }
            for id in std::mem::take(&mut frame.textures.free) {
                self.textures.remove(&id);
            }
            Ok(())
        }
    }

    /// Copia lo que acaba de dibujar el juego, para las vistas previas.
    unsafe fn mirror(&mut self, target: &ID3D11Texture2D, desc: &D3D11_TEXTURE2D_DESC) -> Result<()> {
        unsafe {
            let format = plain(desc.Format);
            let same = self.textures.get(&LIVE).is_some_and(|t| {
                let mut d = D3D11_TEXTURE2D_DESC::default();
                t.resource.GetDesc(&mut d);
                (d.Width, d.Height, d.Format) == (desc.Width, desc.Height, format)
            });
            if !same {
                let own = D3D11_TEXTURE2D_DESC { Width: desc.Width, Height: desc.Height, MipLevels: 1, ArraySize: 1, Format: format, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, ..Default::default() };
                let resource: ID3D11Texture2D = made!(|o| self.device.CreateTexture2D(&own, None, Some(o)));
                let view = made!(|o| self.device.CreateShaderResourceView(&resource, None, Some(o)));
                self.textures.insert(LIVE, Texture { resource, view, nearest: false, solid: true });
            }
            self.context.CopyResource(&self.textures[&LIVE].resource, target);
            Ok(())
        }
    }

    unsafe fn texture(&mut self, id: TextureId, delta: &egui::epaint::ImageDelta) -> Result<()> {
        unsafe {
            let ImageData::Color(image) = &delta.image;
            let (w, h) = (image.resolution()[0] as u32, image.resolution()[1] as u32);
            if w == 0 || h == 0 {
                return Ok(());
            }
            let data = image.pixels().as_ptr().cast();
            let nearest = delta.options.magnification == TextureFilter::Nearest;
            // Una imagen nueva del mismo tamaño va en la misma textura.
            let old = self.textures.get(&id).filter(|t| {
                let mut d = D3D11_TEXTURE2D_DESC::default();
                t.resource.GetDesc(&mut d);
                delta.pos.is_some() || (d.Width, d.Height, t.nearest, t.solid) == (w, h, nearest, false)
            });
            if let Some(t) = old {
                let [x, y] = delta.pos.map_or([0, 0], |p| [p[0] as u32, p[1] as u32]);
                self.context.UpdateSubresource(&t.resource, 0, Some(&D3D11_BOX { left: x, top: y, front: 0, right: x + w, bottom: y + h, back: 1 }), data, w * 4, 0);
            }
            if old.is_some() || delta.pos.is_some() {
                return Ok(());
            }
            let desc = D3D11_TEXTURE2D_DESC {
                Width: w,
                Height: h,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
                ..Default::default()
            };
            let resource: ID3D11Texture2D = made!(|o| self.device.CreateTexture2D(&desc, Some(&D3D11_SUBRESOURCE_DATA { pSysMem: data, SysMemPitch: w * 4, SysMemSlicePitch: 0 }), Some(o)));
            let view = D3D11_SHADER_RESOURCE_VIEW_DESC { Format: desc.Format, ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D, Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1 } } };
            let view = made!(|o| self.device.CreateShaderResourceView(&resource, Some(&view), Some(o)));
            self.textures.insert(id, Texture { resource, view, nearest, solid: false });
            Ok(())
        }
    }

    unsafe fn room(device: &ID3D11Device, held: &mut Option<(ID3D11Buffer, usize)>, bytes: usize, bind: D3D11_BIND_FLAG) -> Result<ID3D11Buffer> {
        if held.as_ref().is_none_or(|(_, size)| *size < bytes) {
            let size = (bytes * 3 / 2).next_multiple_of(0x1_0000);
            let desc = D3D11_BUFFER_DESC { ByteWidth: size as u32, Usage: D3D11_USAGE_DYNAMIC, BindFlags: bind.0 as u32, CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32, ..Default::default() };
            *held = Some((made!(|o| unsafe { device.CreateBuffer(&desc, None, Some(o)) }), size));
        }
        Ok(held.as_ref().unwrap().0.clone())
    }

    unsafe fn upload(&mut self, shapes: &[egui::ClippedPrimitive], scale: f32, width: i32, height: i32) -> Result<()> {
        unsafe {
            self.draws.clear();
            let (mut vertices, mut indices): (Vec<Vertex>, Vec<u32>) = (Vec::new(), Vec::new());
            for s in shapes {
                let Primitive::Mesh(m) = &s.primitive else { continue };
                let c = s.clip_rect;
                let clip = RECT {
                    left: ((c.min.x * scale).round() as i32).clamp(0, width),
                    top: ((c.min.y * scale).round() as i32).clamp(0, height),
                    right: ((c.max.x * scale).round() as i32).clamp(0, width),
                    bottom: ((c.max.y * scale).round() as i32).clamp(0, height),
                };
                if clip.right > clip.left && clip.bottom > clip.top && !m.indices.is_empty() {
                    self.draws.push(Draw { clip, texture: m.texture_id, first: indices.len() as u32, count: m.indices.len() as u32, base: vertices.len() as i32 });
                    vertices.extend_from_slice(&m.vertices);
                    indices.extend_from_slice(&m.indices);
                }
            }
            if indices.is_empty() {
                return Ok(());
            }
            let v = Self::room(&self.device, &mut self.vertices, vertices.len() * size_of::<Vertex>(), D3D11_BIND_VERTEX_BUFFER)?;
            let i = Self::room(&self.device, &mut self.indices, indices.len() * 4, D3D11_BIND_INDEX_BUFFER)?;
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&v, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut map))?;
            std::ptr::copy_nonoverlapping(vertices.as_ptr(), map.pData.cast(), vertices.len());
            self.context.Unmap(&v, 0);
            self.context.Map(&i, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut map))?;
            std::ptr::copy_nonoverlapping(indices.as_ptr(), map.pData.cast(), indices.len());
            self.context.Unmap(&i, 0);
            Ok(())
        }
    }

    unsafe fn draw(&self, view: ID3D11RenderTargetView, width: f32, height: f32, scale: f32) -> Result<()> {
        unsafe {
            let c = &self.context;
            c.OMSetRenderTargets(Some(&[Some(view)]), None);
            c.OMSetDepthStencilState(&self.depth, 0);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: width, Height: height, MaxDepth: 1.0, ..Default::default() }]));
            c.RSSetState(&self.raster);
            c.IASetInputLayout(&self.layout);
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            let (stride, offset) = (size_of::<Vertex>() as u32, 0);
            c.IASetVertexBuffers(0, 1, Some(&self.vertices.as_ref().map(|v| v.0.clone())), Some(&stride), Some(&offset));
            c.IASetIndexBuffer(self.indices.as_ref().map(|i| &i.0), DXGI_FORMAT_R32_UINT, 0);
            c.VSSetShader(&self.vs, None);
            c.GSSetShader(None, None);
            c.HSSetShader(None, None);
            c.DSSetShader(None, None);
            c.PSSetShader(&self.ps, None);
            c.VSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            c.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            c.PSSetSamplers(0, Some(&self.samplers));
            let mut bound = None;
            let mut mode = None;
            for d in &self.draws {
                let invert = d.texture == INVERT;
                let Some(t) = self.textures.get(if invert { &TextureId::Managed(0) } else { &d.texture }) else { continue };
                if mode.replace(invert) != Some(invert) {
                    c.OMSetBlendState(if invert { &self.invert } else { &self.blend }, None, u32::MAX);
                }
                if bound != Some(d.texture) {
                    bound = Some(d.texture);
                    let mut map = D3D11_MAPPED_SUBRESOURCE::default();
                    c.Map(&self.constants, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut map))?;
                    *map.pData.cast::<[f32; 4]>() = [2.0 * scale / width, 2.0 * scale / height, f32::from(u8::from(t.nearest)), f32::from(u8::from(t.solid))];
                    c.Unmap(&self.constants, 0);
                    c.PSSetShaderResources(0, Some(&[Some(t.view.clone())]));
                }
                c.RSSetScissorRects(Some(&[d.clip]));
                c.DrawIndexed(d.count, d.first, d.base);
            }
            Ok(())
        }
    }

    pub fn capture(&mut self, chain: &IDXGISwapChain) -> Result<super::Picture> {
        unsafe {
            let target: ID3D11Texture2D = chain.GetBuffer(0)?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            target.GetDesc(&mut desc);
            desc.Usage = D3D11_USAGE_STAGING;
            desc.BindFlags = 0;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            desc.MiscFlags = 0;
            let copy = made!(|o| self.device.CreateTexture2D(&desc, None, Some(o)));
            self.context.CopyResource(&copy, &target);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let raw = std::slice::from_raw_parts(map.pData.cast::<u8>(), (map.RowPitch * desc.Height) as usize);
            let out = super::to_rgba(raw, desc.Width, desc.Height, map.RowPitch, desc.Format);
            self.context.Unmap(&copy, 0);
            Ok((desc.Width, desc.Height, out))
        }
    }
}

/// Lo que el juego tenía puesto: se devuelve tal cual después de dibujar.
struct State {
    targets: [Option<ID3D11RenderTargetView>; 8],
    depth_view: Option<ID3D11DepthStencilView>,
    blend: Option<ID3D11BlendState>,
    factor: [f32; 4],
    mask: u32,
    depth: Option<ID3D11DepthStencilState>,
    stencil: u32,
    viewports: Vec<D3D11_VIEWPORT>,
    scissors: Vec<RECT>,
    raster: Option<ID3D11RasterizerState>,
    layout: Option<ID3D11InputLayout>,
    topology: windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY,
    vertices: (Option<ID3D11Buffer>, u32, u32),
    indices: (Option<ID3D11Buffer>, DXGI_FORMAT, u32),
    vs: Option<ID3D11VertexShader>,
    gs: Option<ID3D11GeometryShader>,
    hs: Option<ID3D11HullShader>,
    ds: Option<ID3D11DomainShader>,
    ps: Option<ID3D11PixelShader>,
    constants: [[Option<ID3D11Buffer>; 1]; 2],
    samplers: [Option<ID3D11SamplerState>; 2],
    view: [Option<ID3D11ShaderResourceView>; 1],
}

impl State {
    unsafe fn save(c: &ID3D11DeviceContext) -> Self {
        unsafe {
            let mut s = Self {
                targets: Default::default(),
                depth_view: None,
                blend: None,
                factor: [0.0; 4],
                mask: 0,
                depth: None,
                stencil: 0,
                viewports: Vec::new(),
                scissors: Vec::new(),
                raster: c.RSGetState().ok(),
                layout: c.IAGetInputLayout().ok(),
                topology: c.IAGetPrimitiveTopology(),
                vertices: (None, 0, 0),
                indices: (None, DXGI_FORMAT_UNKNOWN, 0),
                vs: None,
                gs: None,
                hs: None,
                ds: None,
                ps: None,
                constants: Default::default(),
                samplers: Default::default(),
                view: Default::default(),
            };
            c.OMGetRenderTargets(Some(&mut s.targets), Some(&mut s.depth_view));
            c.OMGetBlendState(Some(&mut s.blend), Some(&mut s.factor), Some(&mut s.mask));
            c.OMGetDepthStencilState(Some(&mut s.depth), Some(&mut s.stencil));
            let mut n = 16;
            s.viewports.resize(16, Default::default());
            c.RSGetViewports(&mut n, Some(s.viewports.as_mut_ptr()));
            s.viewports.truncate(n as usize);
            n = 16;
            s.scissors.resize(16, Default::default());
            c.RSGetScissorRects(&mut n, Some(s.scissors.as_mut_ptr()));
            s.scissors.truncate(n as usize);
            c.IAGetVertexBuffers(0, 1, Some(&mut s.vertices.0), Some(&mut s.vertices.1), Some(&mut s.vertices.2));
            c.IAGetIndexBuffer(Some(&mut s.indices.0), Some(&mut s.indices.1), Some(&mut s.indices.2));
            c.VSGetShader(&mut s.vs, None, None);
            c.GSGetShader(&mut s.gs, None, None);
            c.HSGetShader(&mut s.hs, None, None);
            c.DSGetShader(&mut s.ds, None, None);
            c.PSGetShader(&mut s.ps, None, None);
            c.VSGetConstantBuffers(0, Some(&mut s.constants[0]));
            c.PSGetConstantBuffers(0, Some(&mut s.constants[1]));
            c.PSGetSamplers(0, Some(&mut s.samplers));
            c.PSGetShaderResources(0, Some(&mut s.view));
            s
        }
    }

    unsafe fn restore(self, c: &ID3D11DeviceContext) {
        unsafe {
            c.OMSetRenderTargets(Some(&self.targets), self.depth_view.as_ref());
            c.OMSetBlendState(self.blend.as_ref(), Some(&self.factor), self.mask);
            c.OMSetDepthStencilState(self.depth.as_ref(), self.stencil);
            c.RSSetViewports(Some(&self.viewports));
            c.RSSetScissorRects(Some(&self.scissors));
            c.RSSetState(self.raster.as_ref());
            c.IASetInputLayout(self.layout.as_ref());
            c.IASetPrimitiveTopology(self.topology);
            c.IASetVertexBuffers(0, 1, Some(&self.vertices.0), Some(&self.vertices.1), Some(&self.vertices.2));
            c.IASetIndexBuffer(self.indices.0.as_ref(), self.indices.1, self.indices.2);
            c.VSSetShader(self.vs.as_ref(), None);
            c.GSSetShader(self.gs.as_ref(), None);
            c.HSSetShader(self.hs.as_ref(), None);
            c.DSSetShader(self.ds.as_ref(), None);
            c.PSSetShader(self.ps.as_ref(), None);
            c.VSSetConstantBuffers(0, Some(&self.constants[0]));
            c.PSSetConstantBuffers(0, Some(&self.constants[1]));
            c.PSSetSamplers(0, Some(&self.samplers));
            c.PSSetShaderResources(0, Some(&self.view));
        }
    }
}
