//! Dibujar encima del juego: el enganche a DXGI y los pintores de Direct3D.

pub mod dx11;
pub mod dx12;
pub mod live;

use std::cell::Cell;
use std::ffi::c_void;
use std::path::Path;
use std::sync::atomic::AtomicU8;

use egui::{ClippedPrimitive, TexturesDelta};
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE, D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP, ID3DBlob};
use windows::Win32::Graphics::Direct3D11::{D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION, D3D11CreateDeviceAndSwapChain, ID3D11Device};
use windows::Win32::Graphics::Direct3D12::{D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12CreateDevice, ID3D12CommandQueue, ID3D12Device};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT_PARAMETERS, DXGI_PRESENT_TEST, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_DISCARD, DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGISwapChain, IDXGISwapChain1, IDXGISwapChain3,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, UnregisterClassW, WINDOW_EX_STYLE, WNDCLASSW, WS_OVERLAPPEDWINDOW};
use windows::core::{BOOL, HRESULT, Interface, PCSTR, Result, s, w};

use crate::hook::{Original, inline, vtable};
use crate::{info, warning};

/// Lo que hay que dibujar en un fotograma.
pub struct Frame<'a> {
    pub textures: TexturesDelta,
    /// `None`: lo mismo que el anterior. El HUD no cambia en cada fotograma.
    pub shapes: Option<&'a [ClippedPrimitive]>,
    pub scale: f32,
}

pub const HLSL: &str = "
cbuffer C : register(b0) { float2 inv; float nearest; float solid; };
struct V { float4 pos : SV_POSITION; float4 col : COLOR0; float2 uv : TEXCOORD0; };
V vs(float2 p : POSITION, float2 uv : TEXCOORD0, float4 c : COLOR0) {
  V o; o.pos = float4(p.x * inv.x - 1, 1 - p.y * inv.y, 0, 1); o.col = c; o.uv = uv; return o;
}
Texture2D t : register(t0);
SamplerState sl : register(s0);
SamplerState sn : register(s1);
float4 ps(V i) : SV_TARGET {
  float4 a = nearest > 0.5 ? t.Sample(sn, i.uv) : t.Sample(sl, i.uv);
  if (solid > 0.5) a.a = 1;
  return i.col * a;
}";

pub fn compile(entry: PCSTR, target: PCSTR) -> Result<ID3DBlob> {
    let mut out = None;
    unsafe { D3DCompile(HLSL.as_ptr().cast(), HLSL.len(), s!("lex"), None, None, entry, target, 0, 0, &mut out, None)? };
    out.ok_or_else(windows::core::Error::empty)
}

pub fn blob(b: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(b.GetBufferPointer().cast(), b.GetBufferSize()) }
}

static PRESENT: Original = Original::new();
static PRESENT1: Original = Original::new();
static RESIZE: Original = Original::new();
static RESIZE1: Original = Original::new();

thread_local! {
    /// Evita dibujar dos veces si una función de DXGI llama a la otra.
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

fn once(chain: *mut c_void, flags: u32) {
    if flags & DXGI_PRESENT_TEST.0 != 0 || INSIDE.get() {
        return;
    }
    INSIDE.set(true);
    crate::log::guard("fotograma", || {
        if let Some(chain) = unsafe { IDXGISwapChain::from_raw_borrowed(&chain) } {
            crate::overlay::present(chain);
        }
    });
}

unsafe extern "system" fn present(this: *mut c_void, sync: u32, flags: u32) -> HRESULT {
    let outer = !INSIDE.get();
    once(this, flags);
    let f: unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT = unsafe { PRESENT.get() };
    let r = unsafe { f(this, sync, flags) };
    if outer {
        INSIDE.set(false);
    }
    r
}

unsafe extern "system" fn present1(this: *mut c_void, sync: u32, flags: u32, params: *const DXGI_PRESENT_PARAMETERS) -> HRESULT {
    let outer = !INSIDE.get();
    once(this, flags);
    let f: unsafe extern "system" fn(*mut c_void, u32, u32, *const DXGI_PRESENT_PARAMETERS) -> HRESULT = unsafe { PRESENT1.get() };
    let r = unsafe { f(this, sync, flags, params) };
    if outer {
        INSIDE.set(false);
    }
    r
}

unsafe extern "system" fn resize(this: *mut c_void, count: u32, w: u32, h: u32, format: DXGI_FORMAT, flags: u32) -> HRESULT {
    crate::log::guard("cambio de tamaño", || crate::overlay::before_resize(this as usize));
    let f: unsafe extern "system" fn(*mut c_void, u32, u32, u32, DXGI_FORMAT, u32) -> HRESULT = unsafe { RESIZE.get() };
    unsafe { f(this, count, w, h, format, flags) }
}

unsafe extern "system" fn resize1(this: *mut c_void, count: u32, w: u32, h: u32, format: DXGI_FORMAT, flags: u32, masks: *const u32, queues: *const *mut c_void) -> HRESULT {
    crate::log::guard("cambio de tamaño", || crate::overlay::before_resize(this as usize));
    type F = unsafe extern "system" fn(*mut c_void, u32, u32, u32, DXGI_FORMAT, u32, *const u32, *const *mut c_void) -> HRESULT;
    let f: F = unsafe { RESIZE1.get() };
    unsafe { f(this, count, w, h, format, flags, masks, queues) }
}

static EXECUTE: Original = Original::new();
static QUEUE: std::sync::atomic::AtomicPtr<c_void> = std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

/// La cola del juego, si no la da la propia cadena de imágenes.
pub fn game_queue() -> Option<ID3D12CommandQueue> {
    let p = QUEUE.load(std::sync::atomic::Ordering::Acquire);
    unsafe { ID3D12CommandQueue::from_raw_borrowed(&p) }.cloned()
}

unsafe extern "system" fn execute(this: *mut c_void, count: u32, lists: *const *mut c_void) {
    use std::sync::atomic::Ordering;
    if QUEUE.load(Ordering::Relaxed).is_null()
        && let Some(q) = unsafe { ID3D12CommandQueue::from_raw_borrowed(&this) }
        && unsafe { q.GetDesc() }.Type == D3D12_COMMAND_LIST_TYPE_DIRECT
    {
        let owned = q.clone().into_raw();
        if QUEUE.compare_exchange(std::ptr::null_mut(), owned, Ordering::AcqRel, Ordering::Relaxed).is_err() {
            drop(unsafe { ID3D12CommandQueue::from_raw(owned) });
        }
    }
    let f: unsafe extern "system" fn(*mut c_void, u32, *const *mut c_void) = unsafe { EXECUTE.get() };
    unsafe { f(this, count, lists) }
}

unsafe extern "system" fn dummy_proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(h, m, w, l) }
}

/// Crea una cadena de imágenes de usar y tirar solo para conocer las tablas de
/// funciones que comparte con la del juego.
pub fn install() -> Result<()> {
    unsafe {
        let module = GetModuleHandleW(None)?;
        let class = WNDCLASSW { lpfnWndProc: Some(dummy_proc), hInstance: module.into(), lpszClassName: w!("LeXSonda"), ..Default::default() };
        RegisterClassW(&class);
        let window = CreateWindowExW(WINDOW_EX_STYLE(0), w!("LeXSonda"), w!("LeX"), WS_OVERLAPPEDWINDOW, 0, 0, 64, 64, None, None, Some(module.into()), None)?;
        let result = probe(window);
        let _ = DestroyWindow(window);
        let _ = UnregisterClassW(w!("LeXSonda"), Some(module.into()));
        result
    }
}

unsafe fn probe(window: HWND) -> Result<()> {
    unsafe {
        let desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC { Width: 64, Height: 64, Format: DXGI_FORMAT_R8G8B8A8_UNORM, RefreshRate: DXGI_RATIONAL { Numerator: 60, Denominator: 1 }, ..Default::default() },
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            OutputWindow: window,
            Windowed: BOOL(1),
            SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
            Flags: 0,
        };
        let (mut chain, mut device): (Option<IDXGISwapChain>, Option<ID3D11Device>) = (None, None);
        let mut create = |kind: D3D_DRIVER_TYPE| D3D11CreateDeviceAndSwapChain(None, kind, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), None, D3D11_SDK_VERSION, Some(&desc), Some(&mut chain), Some(&mut device), None, None);
        create(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| create(D3D_DRIVER_TYPE_WARP))?;
        let (Some(chain), Some(device)) = (chain, device) else { return Err(windows::core::Error::empty()) };

        let table = vtable::of(chain.as_raw());
        let mut ok = vtable::replace(table, 8, present as *const (), &PRESENT) && vtable::replace(table, 13, resize as *const (), &RESIZE);
        if chain.cast::<IDXGISwapChain1>().is_ok_and(|c| vtable::of(c.as_raw()) == table) {
            ok &= vtable::replace(table, 22, present1 as *const (), &PRESENT1);
        }
        if chain.cast::<IDXGISwapChain3>().is_ok_and(|c| vtable::of(c.as_raw()) == table) {
            ok &= vtable::replace(table, 39, resize1 as *const (), &RESIZE1);
        }
        if ok { info!("enganchado a DXGI") } else { warning!("DXGI: alguna función no se pudo enganchar") }
        live::hook_dx11(&device);

        let mut device12: Option<ID3D12Device> = None;
        if D3D12CreateDevice(None, windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0, &mut device12).is_ok()
            && let Some(device) = device12
        {
            let queue: ID3D12CommandQueue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: D3D12_COMMAND_LIST_TYPE_DIRECT, ..Default::default() })?;
            let target = *vtable::of(queue.as_raw()).add(10);
            if let Err(e) = inline::install(target.cast(), execute as *const (), &EXECUTE) {
                warning!("cola de Direct3D 12: {e:?}");
            }
            live::hook_dx12(&device);
        }
        Ok(())
    }
}

/// Una captura: ancho, alto y colores.
pub type Picture = (u32, u32, Vec<u8>);

/// Cómo acabó la última captura guardada: 0 nada nuevo, 1 bien, 2 mal.
pub static SAVED: AtomicU8 = AtomicU8::new(0);

/// Guarda una imagen. Se escribe con otro nombre hasta que está entera.
pub fn write_png(path: &Path, (w, h, data): &Picture) -> bool {
    let part = path.with_extension("parte");
    let write = || -> std::result::Result<(), png::EncodingError> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(&part)?), *w, *h);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.set_compression(png::Compression::Fast);
        e.write_header()?.write_image_data(data)?;
        Ok(std::fs::rename(&part, path)?)
    };
    match write() {
        Ok(()) => true,
        Err(e) => {
            warning!("captura en {}: {e}", path.display());
            false
        }
    }
}

/// Pantalla capturada a RGBA de 8 bits, sea cual sea el formato del juego.
pub fn to_rgba(raw: &[u8], w: u32, h: u32, pitch: u32, format: DXGI_FORMAT) -> Vec<u8> {
    use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_R10G10B10A2_UNORM};
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as usize {
        for p in raw[y * pitch as usize..][..w as usize * 4].chunks_exact(4) {
            out.extend(match format {
                DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => [p[2], p[1], p[0], 255],
                DXGI_FORMAT_R10G10B10A2_UNORM => {
                    let v = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
                    [(v >> 2) as u8, (v >> 12) as u8, (v >> 22) as u8, 255]
                }
                _ => [p[0], p[1], p[2], 255],
            });
        }
    }
    out
}
