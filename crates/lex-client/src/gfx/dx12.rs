//! Pintor de egui para Direct3D 12.

use std::collections::HashMap;
use std::mem::ManuallyDrop;

use egui::epaint::{Primitive, Vertex};
use egui::{ImageData, TextureFilter, TextureId};
use lex_ui::kit::{INVERT, LIVE};
use windows::Win32::Foundation::{CloseHandle, HANDLE, RECT};
use windows::Win32::Graphics::Direct3D::D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::{IDXGISwapChain, IDXGISwapChain3};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::{Interface, Result, s};

use super::Frame;

/// Fotogramas que pueden estar a la vez en la tarjeta gráfica.
const RING: usize = 4;
const SLOTS: u32 = 512;

struct Slot {
    allocator: ID3D12CommandAllocator,
    fence: u64,
    /// Recursos que la tarjeta aún puede estar leyendo.
    trash: Vec<ID3D12Resource>,
    arena: Arena,
}

/// Memoria intermedia para subir imágenes. Se aprovecha de un fotograma a otro: pedirla
/// y soltarla sesenta veces por segundo, con tu personaje moviéndose en el menú, era más
/// caro que subir la imagen.
#[derive(Default)]
pub struct Arena {
    buffer: Option<ID3D12Resource>,
    /// Dónde escribe el procesador: siempre está abierta.
    to: usize,
    size: usize,
    used: usize,
}

impl Arena {
    /// Un hueco: de qué memoria, a qué altura y por dónde se escribe. Si no cabe se pide
    /// una mayor, y la de antes se conserva en `trash` mientras la tarjeta la lea.
    fn room(&mut self, device: &ID3D12Device, bytes: usize, trash: &mut Vec<ID3D12Resource>) -> Result<(&ID3D12Resource, usize, *mut u8)> {
        let mut from = self.used.next_multiple_of(D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT as usize);
        if self.buffer.is_none() || from + bytes > self.size {
            trash.extend(self.buffer.take());
            let size = (bytes.max(self.size) * 5 / 4).next_multiple_of(0x1_0000);
            let buffer = upload(device, size)?;
            let mut to = std::ptr::null_mut();
            unsafe { buffer.Map(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }), Some(&mut to))? };
            (self.buffer, self.to, self.size, from) = (Some(buffer), to as usize, size, 0);
        }
        self.used = from + bytes;
        let buffer = self.buffer.as_ref().ok_or_else(windows::core::Error::empty)?;
        Ok((buffer, from, (self.to + from) as *mut u8))
    }
}

struct Texture {
    resource: ID3D12Resource,
    size: [u32; 2],
    slot: u32,
    nearest: bool,
    /// Sin transparencia, diga lo que diga la imagen.
    solid: bool,
}

#[derive(Default)]
struct Mesh {
    buffer: Option<ID3D12Resource>,
    size: usize,
    indices_at: usize,
    vertex_bytes: usize,
    index_bytes: usize,
    fence: u64,
}

struct Draw {
    clip: RECT,
    texture: TextureId,
    first: u32,
    count: u32,
    base: i32,
}

pub struct Dx12 {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    views: ID3D12DescriptorHeap,
    targets: ID3D12DescriptorHeap,
    view_step: usize,
    slots: Vec<Slot>,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    value: u64,
    event: HANDLE,
    root: ID3D12RootSignature,
    pipeline: ID3D12PipelineState,
    /// Invierte los colores que hay debajo.
    invert: ID3D12PipelineState,
    textures: HashMap<TextureId, Texture>,
    free: Vec<u32>,
    meshes: [Mesh; RING],
    current: usize,
    draws: Vec<Draw>,
    frame: usize,
    pub live: super::live::Live12,
}

fn transition(resource: &ID3D12Resource, before: D3D12_RESOURCE_STATES, after: D3D12_RESOURCE_STATES) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // Prestado: el contador de referencias no cambia.
                pResource: unsafe { std::mem::transmute_copy(resource) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}

fn heap(kind: D3D12_HEAP_TYPE) -> D3D12_HEAP_PROPERTIES {
    D3D12_HEAP_PROPERTIES { Type: kind, CreationNodeMask: 1, VisibleNodeMask: 1, ..Default::default() }
}

/// Memoria que escribe el procesador y lee la tarjeta.
pub fn upload(device: &ID3D12Device, bytes: usize) -> Result<ID3D12Resource> {
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: bytes as u64,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut out = None;
    unsafe { device.CreateCommittedResource(&heap(D3D12_HEAP_TYPE_UPLOAD), D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_GENERIC_READ, None, &mut out)? };
    out.ok_or_else(windows::core::Error::empty)
}

/// Con qué se sube una imagen: el dispositivo, la lista de órdenes de este fotograma, su
/// memoria intermedia y lo que hay que conservar hasta que la tarjeta termine.
pub struct Lift<'a> {
    pub device: &'a ID3D12Device,
    pub list: &'a ID3D12GraphicsCommandList,
    pub arena: &'a mut Arena,
    pub trash: &'a mut Vec<ID3D12Resource>,
}

/// Copia `rgba` a un trozo de `texture`.
pub fn copy_pixels(with: &mut Lift, texture: &ID3D12Resource, level: u32, format: DXGI_FORMAT, at: [u32; 2], size: [u32; 2], rgba: &[u8]) -> Result<()> {
    let row = size[0] as usize * 4;
    let pitch = row.next_multiple_of(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT as usize);
    let (buffer, from, to) = with.arena.room(with.device, pitch * size[1] as usize, with.trash)?;
    unsafe {
        for y in 0..size[1] as usize {
            std::ptr::copy_nonoverlapping(rgba[y * row..].as_ptr(), to.add(y * pitch), row);
        }
        let source = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(buffer),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: from as u64, Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: format, Width: size[0], Height: size[1], Depth: 1, RowPitch: pitch as u32 } },
            },
        };
        let target = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(texture), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: level } };
        with.list.CopyTextureRegion(&target, at[0], at[1], 0, &source, None);
    }
    Ok(())
}

pub fn barrier(list: &ID3D12GraphicsCommandList, resource: &ID3D12Resource, before: D3D12_RESOURCE_STATES, after: D3D12_RESOURCE_STATES) {
    unsafe { list.ResourceBarrier(&[transition(resource, before, after)]) };
}

impl Dx12 {
    pub fn new(chain: &IDXGISwapChain, device: &ID3D12Device, queue: ID3D12CommandQueue) -> Result<Self> {
        unsafe {
            let format = chain.GetDesc()?.BufferDesc.Format;
            let views: ID3D12DescriptorHeap =
                device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV, NumDescriptors: SLOTS, Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, NodeMask: 0 })?;
            let targets = device.CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC { Type: D3D12_DESCRIPTOR_HEAP_TYPE_RTV, NumDescriptors: 1, ..Default::default() })?;
            let slots = (0..RING)
                .map(|_| Ok(Slot { allocator: device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?, fence: 0, trash: Vec::new(), arena: Arena::default() }))
                .collect::<Result<Vec<_>>>()?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &slots[0].allocator, None)?;
            list.Close()?;
            let root = root_signature(device)?;
            let normal = pipeline(device, &root, plain(format), false)?;
            let invert = pipeline(device, &root, plain(format), true)?;
            Ok(Self {
                view_step: device.GetDescriptorHandleIncrementSize(D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) as usize,
                fence: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
                event: CreateEventW(None, false, false, None)?,
                device: device.clone(),
                live: super::live::Live12::default(),
                queue,
                views,
                targets,
                slots,
                list,
                value: 0,
                root,
                pipeline: normal,
                invert,
                textures: HashMap::new(),
                free: (0..SLOTS).rev().collect(),
                meshes: Default::default(),
                current: 0,
                draws: Vec::new(),
                frame: 0,
            })
        }
    }

    fn wait(&self, value: u64, limit: u32) {
        unsafe {
            if value != 0 && self.fence.GetCompletedValue() < value && self.fence.SetEventOnCompletion(value, self.event).is_ok() {
                let begin = std::time::Instant::now();
                WaitForSingleObject(self.event, limit);
                crate::overlay::pace(2, begin.elapsed());
            }
        }
    }

    /// Espera a que la tarjeta termine todo lo de LeX.
    pub fn idle(&mut self) {
        self.value += 1;
        if unsafe { self.queue.Signal(&self.fence, self.value) }.is_ok() {
            self.wait(self.value, 2000);
        }
        for s in &mut self.slots {
            s.trash.clear();
        }
    }

    pub fn paint(&mut self, chain: &IDXGISwapChain, mut frame: Frame) -> Result<()> {
        unsafe {
            let index = chain.cast::<IDXGISwapChain3>()?.GetCurrentBackBufferIndex();
            let target: ID3D12Resource = chain.GetBuffer(index)?;
            let desc = target.GetDesc();
            self.frame = (self.frame + 1) % RING;
            self.wait(self.slots[self.frame].fence, 200);
            let slot = &mut self.slots[self.frame];
            slot.trash.clear();
            slot.allocator.Reset()?;
            self.list.Reset(&slot.allocator, None)?;

            // Lo que hubiera en ella ya se ha leído.
            let mut arena = std::mem::take(&mut slot.arena);
            arena.used = 0;
            let mut trash = Vec::new();
            for (id, deltas) in std::mem::take(&mut frame.textures.set) {
                for delta in deltas {
                    self.texture(id, &delta, &mut arena, &mut trash)?;
                }
            }
            if let Some(shapes) = frame.shapes {
                self.upload(shapes, frame.scale, desc.Width as i32, desc.Height as i32)?;
            }
            self.live.record(&mut Lift { device: &self.device, list: &self.list, arena: &mut arena, trash: &mut trash });
            if self.draws.iter().any(|d| d.texture == LIVE) {
                self.mirror(&target, &desc, &mut trash)?;
            } else if let Some(old) = self.textures.remove(&LIVE) {
                trash.push(old.resource);
                self.free.insert(0, old.slot);
            }

            if !self.draws.is_empty() {
                barrier(&self.list, &target, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET);
                self.draw(&target, desc.Width as f32, desc.Height as f32, plain(desc.Format), frame.scale);
                barrier(&self.list, &target, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_PRESENT);
            }
            self.list.Close()?;
            self.queue.ExecuteCommandLists(&[Some(self.list.cast()?)]);
            self.value += 1;
            self.queue.Signal(&self.fence, self.value)?;
            for id in std::mem::take(&mut frame.textures.free) {
                if let Some(t) = self.textures.remove(&id) {
                    trash.push(t.resource);
                    self.free.insert(0, t.slot);
                }
            }
            self.meshes[self.current].fence = self.value;
            let slot = &mut self.slots[self.frame];
            slot.fence = self.value;
            slot.trash = trash;
            slot.arena = arena;
            Ok(())
        }
    }

    /// Copia lo que acaba de dibujar el juego, para las vistas previas.
    unsafe fn mirror(&mut self, target: &ID3D12Resource, desc: &D3D12_RESOURCE_DESC, trash: &mut Vec<ID3D12Resource>) -> Result<()> {
        unsafe {
            let format = plain(desc.Format);
            let same = self.textures.get(&LIVE).is_some_and(|t| {
                let d = t.resource.GetDesc();
                (d.Width, d.Height, d.Format) == (desc.Width, desc.Height, format)
            });
            if same {
                barrier(&self.list, &self.textures[&LIVE].resource, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_COPY_DEST);
            } else {
                let own = D3D12_RESOURCE_DESC { Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D, Width: desc.Width, Height: desc.Height, DepthOrArraySize: 1, MipLevels: 1, Format: format, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, ..Default::default() };
                let mut resource: Option<ID3D12Resource> = None;
                self.device.CreateCommittedResource(&heap(D3D12_HEAP_TYPE_DEFAULT), D3D12_HEAP_FLAG_NONE, &own, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut resource)?;
                let resource = resource.ok_or_else(windows::core::Error::empty)?;
                let Some(slot) = self.free.pop() else { return Ok(()) };
                let mut cpu = self.views.GetCPUDescriptorHandleForHeapStart();
                cpu.ptr += slot as usize * self.view_step;
                self.device.CreateShaderResourceView(&resource, None, cpu);
                if let Some(old) = self.textures.insert(LIVE, Texture { resource, size: [desc.Width as u32, desc.Height], slot, nearest: false, solid: true }) {
                    trash.push(old.resource);
                    self.free.insert(0, old.slot);
                }
            }
            let own = &self.textures[&LIVE].resource;
            barrier(&self.list, target, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_SOURCE);
            self.list.CopyResource(own, target);
            barrier(&self.list, target, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_PRESENT);
            barrier(&self.list, own, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE);
            Ok(())
        }
    }

    unsafe fn texture(&mut self, id: TextureId, delta: &egui::epaint::ImageDelta, arena: &mut Arena, trash: &mut Vec<ID3D12Resource>) -> Result<()> {
        unsafe {
            let ImageData::Color(image) = &delta.image;
            let size = [image.resolution()[0] as u32, image.resolution()[1] as u32];
            if size[0] == 0 || size[1] == 0 {
                return Ok(());
            }
            let pixels = std::slice::from_raw_parts(image.pixels().as_ptr().cast::<u8>(), image.pixels().len() * 4);
            let nearest = delta.options.magnification == TextureFilter::Nearest;
            let at = delta.pos.map_or([0, 0], |p| [p[0] as u32, p[1] as u32]);
            // Una imagen nueva del mismo tamaño, como la de tu personaje, va en la misma
            // textura: lo que ya se ha mandado a dibujar con ella se dibuja antes.
            let old = self.textures.get(&id).filter(|t| delta.pos.is_some() || (t.size, t.nearest, t.solid) == (size, nearest, false));
            if let Some(t) = old {
                barrier(&self.list, &t.resource, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE, D3D12_RESOURCE_STATE_COPY_DEST);
            } else if delta.pos.is_some() {
                return Ok(());
            } else {
                let desc = D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                    Width: size[0].into(),
                    Height: size[1],
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    ..Default::default()
                };
                let mut resource: Option<ID3D12Resource> = None;
                self.device.CreateCommittedResource(&heap(D3D12_HEAP_TYPE_DEFAULT), D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut resource)?;
                let resource = resource.ok_or_else(windows::core::Error::empty)?;
                // Siempre en un hueco nuevo: el anterior puede estar en uso.
                let Some(slot) = self.free.pop() else { return Ok(()) };
                let mut cpu = self.views.GetCPUDescriptorHandleForHeapStart();
                cpu.ptr += slot as usize * self.view_step;
                self.device.CreateShaderResourceView(&resource, None, cpu);
                if let Some(old) = self.textures.insert(id, Texture { resource, size, slot, nearest, solid: false }) {
                    trash.push(old.resource);
                    self.free.insert(0, old.slot);
                }
            }
            let resource = &self.textures[&id].resource;
            copy_pixels(&mut Lift { device: &self.device, list: &self.list, arena, trash }, resource, 0, DXGI_FORMAT_R8G8B8A8_UNORM, at, size, pixels)?;
            barrier(&self.list, resource, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE);
            Ok(())
        }
    }

    unsafe fn upload(&mut self, shapes: &[egui::ClippedPrimitive], scale: f32, width: i32, height: i32) -> Result<()> {
        self.draws.clear();
        let (mut vertices, mut indices) = (0usize, 0usize);
        for s in shapes {
            if let Primitive::Mesh(m) = &s.primitive {
                vertices += m.vertices.len();
                indices += m.indices.len();
            }
        }
        if indices == 0 {
            return Ok(());
        }
        self.current = (self.current + 1) % RING;
        self.wait(self.meshes[self.current].fence, 200);
        let mesh = &mut self.meshes[self.current];
        let vertex_bytes = vertices * size_of::<Vertex>();
        let need = vertex_bytes + indices * 4;
        if mesh.size < need {
            mesh.size = (need * 3 / 2).next_multiple_of(0x1_0000);
            mesh.buffer = Some(upload(&self.device, mesh.size)?);
        }
        (mesh.vertex_bytes, mesh.indices_at, mesh.index_bytes) = (vertex_bytes, vertex_bytes, indices * 4);
        let Some(buffer) = &mesh.buffer else { return Ok(()) };
        let mut to = std::ptr::null_mut();
        unsafe { buffer.Map(0, Some(&D3D12_RANGE { Begin: 0, End: 0 }), Some(&mut to))? };
        let (mut v, mut i) = (0usize, 0usize);
        for s in shapes {
            let Primitive::Mesh(m) = &s.primitive else { continue };
            unsafe {
                std::ptr::copy_nonoverlapping(m.vertices.as_ptr(), to.cast::<Vertex>().add(v), m.vertices.len());
                std::ptr::copy_nonoverlapping(m.indices.as_ptr(), to.cast::<u8>().add(vertex_bytes).cast::<u32>().add(i), m.indices.len());
            }
            let c = s.clip_rect;
            let clip = RECT {
                left: ((c.min.x * scale).round() as i32).clamp(0, width),
                top: ((c.min.y * scale).round() as i32).clamp(0, height),
                right: ((c.max.x * scale).round() as i32).clamp(0, width),
                bottom: ((c.max.y * scale).round() as i32).clamp(0, height),
            };
            if clip.right > clip.left && clip.bottom > clip.top && !m.indices.is_empty() {
                self.draws.push(Draw { clip, texture: m.texture_id, first: i as u32, count: m.indices.len() as u32, base: v as i32 });
            }
            v += m.vertices.len();
            i += m.indices.len();
        }
        unsafe { buffer.Unmap(0, None) };
        Ok(())
    }

    unsafe fn draw(&self, target: &ID3D12Resource, width: f32, height: f32, format: DXGI_FORMAT, scale: f32) {
        unsafe {
            let rtv = self.targets.GetCPUDescriptorHandleForHeapStart();
            let view = D3D12_RENDER_TARGET_VIEW_DESC { Format: format, ViewDimension: D3D12_RTV_DIMENSION_TEXTURE2D, ..Default::default() };
            self.device.CreateRenderTargetView(target, Some(&view), rtv);
            let l = &self.list;
            l.OMSetRenderTargets(1, Some(&rtv), false, None);
            l.RSSetViewports(&[D3D12_VIEWPORT { Width: width, Height: height, MaxDepth: 1.0, ..Default::default() }]);
            l.SetGraphicsRootSignature(&self.root);
            l.SetDescriptorHeaps(&[Some(self.views.clone())]);
            l.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            let mesh = &self.meshes[self.current];
            let Some(buffer) = &mesh.buffer else { return };
            let at = buffer.GetGPUVirtualAddress();
            l.IASetVertexBuffers(0, Some(&[D3D12_VERTEX_BUFFER_VIEW { BufferLocation: at, SizeInBytes: mesh.vertex_bytes as u32, StrideInBytes: size_of::<Vertex>() as u32 }]));
            l.IASetIndexBuffer(Some(&D3D12_INDEX_BUFFER_VIEW { BufferLocation: at + mesh.indices_at as u64, SizeInBytes: mesh.index_bytes as u32, Format: DXGI_FORMAT_R32_UINT }));
            let start = self.views.GetGPUDescriptorHandleForHeapStart();
            let mut bound = None;
            let mut mode = None;
            for d in &self.draws {
                let invert = d.texture == INVERT;
                let Some(t) = self.textures.get(if invert { &TextureId::Managed(0) } else { &d.texture }) else { continue };
                if mode.replace(invert) != Some(invert) {
                    l.SetPipelineState(if invert { &self.invert } else { &self.pipeline });
                }
                if bound != Some(d.texture) {
                    bound = Some(d.texture);
                    let constants = [2.0 * scale / width, 2.0 * scale / height, f32::from(u8::from(t.nearest)), f32::from(u8::from(t.solid))];
                    l.SetGraphicsRoot32BitConstants(0, 4, constants.as_ptr().cast(), 0);
                    l.SetGraphicsRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: start.ptr + u64::from(t.slot) * self.view_step as u64 });
                }
                l.RSSetScissorRects(&[d.clip]);
                l.DrawIndexedInstanced(d.count, 1, d.first, d.base, 0);
            }
        }
    }

    /// Copia lo que se ve en pantalla (juego y LeX) a memoria.
    pub fn capture(&mut self, chain: &IDXGISwapChain) -> Result<super::Picture> {
        unsafe {
            let index = chain.cast::<IDXGISwapChain3>()?.GetCurrentBackBufferIndex();
            let target: ID3D12Resource = chain.GetBuffer(index)?;
            let desc = target.GetDesc();
            let (w, h) = (desc.Width as u32, desc.Height);
            let pitch = (w * 4).next_multiple_of(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT);
            let mut buffer: Option<ID3D12Resource> = None;
            let size = D3D12_RESOURCE_DESC { Dimension: D3D12_RESOURCE_DIMENSION_BUFFER, Width: u64::from(pitch) * u64::from(h), Height: 1, DepthOrArraySize: 1, MipLevels: 1, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR, ..Default::default() };
            self.device.CreateCommittedResource(&heap(D3D12_HEAP_TYPE_READBACK), D3D12_HEAP_FLAG_NONE, &size, D3D12_RESOURCE_STATE_COPY_DEST, None, &mut buffer)?;
            let buffer = buffer.ok_or_else(windows::core::Error::empty)?;
            self.idle();
            self.slots[0].allocator.Reset()?;
            self.list.Reset(&self.slots[0].allocator, None)?;
            barrier(&self.list, &target, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_COPY_SOURCE);
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&buffer),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT { Offset: 0, Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: desc.Format, Width: w, Height: h, Depth: 1, RowPitch: pitch } } },
            };
            let from = D3D12_TEXTURE_COPY_LOCATION { pResource: std::mem::transmute_copy(&target), Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX, Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 } };
            self.list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
            barrier(&self.list, &target, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_PRESENT);
            self.list.Close()?;
            self.queue.ExecuteCommandLists(&[Some(self.list.cast()?)]);
            self.idle();
            let mut data = std::ptr::null_mut();
            buffer.Map(0, None, Some(&mut data))?;
            let raw = std::slice::from_raw_parts(data.cast::<u8>(), (pitch * h) as usize);
            let out = super::to_rgba(raw, w, h, pitch, desc.Format);
            buffer.Unmap(0, None);
            Ok((w, h, out))
        }
    }
}

impl Drop for Dx12 {
    fn drop(&mut self) {
        self.idle();
        unsafe { _ = CloseHandle(self.event) };
    }
}

/// egui mezcla en espacio sRGB: la vista del destino no debe convertir.
pub fn plain(format: DXGI_FORMAT) -> DXGI_FORMAT {
    match format {
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => DXGI_FORMAT_B8G8R8A8_UNORM,
        f => f,
    }
}

unsafe fn root_signature(device: &ID3D12Device) -> Result<ID3D12RootSignature> {
    let range = D3D12_DESCRIPTOR_RANGE { RangeType: D3D12_DESCRIPTOR_RANGE_TYPE_SRV, NumDescriptors: 1, ..Default::default() };
    let parameters = [
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
            Anonymous: D3D12_ROOT_PARAMETER_0 { Constants: D3D12_ROOT_CONSTANTS { ShaderRegister: 0, RegisterSpace: 0, Num32BitValues: 4 } },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
        },
        D3D12_ROOT_PARAMETER {
            ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
            Anonymous: D3D12_ROOT_PARAMETER_0 { DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE { NumDescriptorRanges: 1, pDescriptorRanges: &range } },
            ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
        },
    ];
    let sampler = |filter, register| D3D12_STATIC_SAMPLER_DESC {
        Filter: filter,
        AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
        MaxLOD: f32::MAX,
        ShaderRegister: register,
        ShaderVisibility: D3D12_SHADER_VISIBILITY_PIXEL,
        ..Default::default()
    };
    let samplers = [sampler(D3D12_FILTER_MIN_MAG_MIP_LINEAR, 0), sampler(D3D12_FILTER_MIN_MAG_MIP_POINT, 1)];
    let desc = D3D12_ROOT_SIGNATURE_DESC { NumParameters: 2, pParameters: parameters.as_ptr(), NumStaticSamplers: 2, pStaticSamplers: samplers.as_ptr(), Flags: D3D12_ROOT_SIGNATURE_FLAG_ALLOW_INPUT_ASSEMBLER_INPUT_LAYOUT };
    let mut out = None;
    unsafe {
        D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut out, None)?;
        device.CreateRootSignature(0, super::blob(&out.ok_or_else(windows::core::Error::empty)?))
    }
}

unsafe fn pipeline(device: &ID3D12Device, root: &ID3D12RootSignature, format: DXGI_FORMAT, invert: bool) -> Result<ID3D12PipelineState> {
    let (vs, ps) = (super::compile(s!("vs"), s!("vs_5_0"))?, super::compile(s!("ps"), s!("ps_5_0"))?);
    let code = |b: &[u8]| D3D12_SHADER_BYTECODE { pShaderBytecode: b.as_ptr().cast(), BytecodeLength: b.len() };
    let element = |name, format, offset| D3D12_INPUT_ELEMENT_DESC { SemanticName: name, Format: format, AlignedByteOffset: offset, InputSlotClass: D3D12_INPUT_CLASSIFICATION_PER_VERTEX_DATA, ..Default::default() };
    let layout = [element(s!("POSITION"), DXGI_FORMAT_R32G32_FLOAT, 0), element(s!("TEXCOORD"), DXGI_FORMAT_R32G32_FLOAT, 8), element(s!("COLOR"), DXGI_FORMAT_R8G8B8A8_UNORM, 16)];
    let mut blend = D3D12_BLEND_DESC::default();
    blend.RenderTarget[0] = D3D12_RENDER_TARGET_BLEND_DESC {
        BlendEnable: true.into(),
        SrcBlend: D3D12_BLEND_ONE,
        DestBlend: D3D12_BLEND_INV_SRC_ALPHA,
        BlendOp: D3D12_BLEND_OP_ADD,
        SrcBlendAlpha: D3D12_BLEND_INV_DEST_ALPHA,
        DestBlendAlpha: D3D12_BLEND_ONE,
        BlendOpAlpha: D3D12_BLEND_OP_ADD,
        RenderTargetWriteMask: D3D12_COLOR_WRITE_ENABLE_ALL.0 as u8,
        ..Default::default()
    };
    if invert {
        let t = &mut blend.RenderTarget[0];
        (t.SrcBlend, t.DestBlend, t.SrcBlendAlpha) = (D3D12_BLEND_INV_DEST_COLOR, D3D12_BLEND_INV_SRC_COLOR, D3D12_BLEND_ZERO);
    }
    let mut desc = D3D12_GRAPHICS_PIPELINE_STATE_DESC {
        pRootSignature: unsafe { std::mem::transmute_copy(root) },
        VS: code(super::blob(&vs)),
        PS: code(super::blob(&ps)),
        BlendState: blend,
        SampleMask: u32::MAX,
        RasterizerState: D3D12_RASTERIZER_DESC { FillMode: D3D12_FILL_MODE_SOLID, CullMode: D3D12_CULL_MODE_NONE, DepthClipEnable: true.into(), ..Default::default() },
        InputLayout: D3D12_INPUT_LAYOUT_DESC { pInputElementDescs: layout.as_ptr(), NumElements: 3 },
        PrimitiveTopologyType: D3D12_PRIMITIVE_TOPOLOGY_TYPE_TRIANGLE,
        NumRenderTargets: 1,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        ..Default::default()
    };
    desc.RTVFormats[0] = format;
    unsafe { device.CreateGraphicsPipelineState(&desc) }
}
