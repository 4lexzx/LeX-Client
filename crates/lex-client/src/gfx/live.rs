//! Texturas del paquete de LeX que el cliente mira o repinta en vivo.
//!
//! El paquete trae algunas imágenes con tamaños que no usa nadie más. Cuando el
//! juego va a dibujar una, pasa por aquí y se la reconoce por su tamaño: así se
//! sabe que la mira está en pantalla y se puede cambiar el brillo de
//! encantamiento sin volver a cargar nada.

use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use lex_pack::Image;
use windows::Win32::Graphics::Direct3D11::{ID3D11Device, ID3D11DeviceContext};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

use super::dx12::{Lift, barrier, copy_pixels};
use crate::hook::{Original, vtable};
use crate::warning;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Live {
    /// La mira del juego: transparente cuando la dibuja LeX.
    Crosshair,
    GlintItem,
    GlintActor,
}
const KINDS: usize = 3;
/// Tamaño de cada una en el paquete.
pub const SIZES: [(u32, u32); KINDS] = [(67, 67), (139, 139), (141, 141)];

struct Slot {
    /// La textura del juego. Se tiene cogida: no puede desaparecer a medias.
    texture: Mutex<Option<ID3D12Resource>>,
    fresh: AtomicBool,
    /// Milisegundos de la última vez que se dibujó.
    seen: AtomicU64,
    /// Lo que se quiere ver en ella.
    image: Mutex<Option<Image>>,
    dirty: AtomicBool,
}

static SLOTS: [Slot; KINDS] = [const { Slot { texture: Mutex::new(None), fresh: AtomicBool::new(false), seen: AtomicU64::new(0), image: Mutex::new(None), dirty: AtomicBool::new(false) } }; KINDS];
static CREATE_VIEW: Original = Original::new();

/// Texturas que ya se sabe que no interesan. Se olvida cada medio segundo, por
/// si el juego reutiliza la dirección para otra.
static BORING: [AtomicU64; 4096] = [const { AtomicU64::new(0) }; 4096];

fn millis() -> u64 {
    (crate::now() * 1000.0) as u64 + 1
}
/// Los milisegundos al empezar este fotograma: el juego pregunta miles de veces en cada
/// uno, y mirar el reloj en todas se nota.
static NOW: AtomicU64 = AtomicU64::new(1);
pub fn tick() {
    NOW.store(millis(), Ordering::Relaxed);
}
fn recent(at: &AtomicU64, within: u64) -> bool {
    let at = at.load(Ordering::Relaxed);
    at != 0 && millis().saturating_sub(at) < within
}

/// Pone una imagen en una de ellas, del tamaño exacto.
pub fn set(which: Live, image: Image) {
    let slot = &SLOTS[which as usize];
    debug_assert_eq!((image.w as u32, image.h as u32), SIZES[which as usize]);
    let mut held = slot.image.lock().unwrap_or_else(|e| e.into_inner());
    if held.as_ref() != Some(&image) {
        *held = Some(image);
        slot.dirty.store(true, Ordering::Release);
    }
}

/// La mira del juego está en pantalla.
pub fn crosshair_seen() -> bool {
    recent(&SLOTS[Live::Crosshair as usize].seen, 150)
}

fn look(resource: &ID3D12Resource) -> bool {
    let d = unsafe { resource.GetDesc() };
    if d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D {
        return false;
    }
    let size = (d.Width as u32, d.Height);
    if let Some(i) = SIZES.iter().position(|s| *s == size) {
        let slot = &SLOTS[i];
        slot.seen.store(NOW.load(Ordering::Relaxed), Ordering::Relaxed);
        let mut held = slot.texture.lock().unwrap_or_else(|e| e.into_inner());
        if held.as_ref().is_none_or(|h| h.as_raw() != resource.as_raw()) {
            *held = Some(resource.clone());
            slot.fresh.store(true, Ordering::Release);
        }
        return true;
    }
    false
}

unsafe extern "system" fn create_view(this: *mut c_void, resource: *mut c_void, desc: *const D3D12_SHADER_RESOURCE_VIEW_DESC, at: D3D12_CPU_DESCRIPTOR_HANDLE) {
    let f: unsafe extern "system" fn(*mut c_void, *mut c_void, *const D3D12_SHADER_RESOURCE_VIEW_DESC, D3D12_CPU_DESCRIPTOR_HANDLE) = unsafe { CREATE_VIEW.get() };
    unsafe { f(this, resource, desc, at) };
    let flat = unsafe { desc.as_ref() }.is_none_or(|d| d.ViewDimension == D3D12_SRV_DIMENSION_TEXTURE2D);
    if resource.is_null() || !flat {
        return;
    }
    // Pasa miles de veces por fotograma: lo normal es salir por aquí.
    let mark = resource as u64 | (NOW.load(Ordering::Relaxed) / 512 & 7);
    let place = &BORING[(resource as usize >> 5) % BORING.len()];
    if place.load(Ordering::Relaxed) == mark || !crate::active() {
        return;
    }
    crate::log::guard("textura", || {
        if let Some(r) = unsafe { ID3D12Resource::from_raw_borrowed(&resource) }
            && !look(r)
        {
            place.store(mark, Ordering::Relaxed);
        }
    });
}

pub fn hook_dx12(device: &ID3D12Device) {
    // En la tabla de ID3D12Device, CreateShaderResourceView es la 18.
    if !unsafe { vtable::replace(vtable::of(device.as_raw()), 18, create_view as *const (), &CREATE_VIEW) } {
        warning!("texturas en vivo: no se pudo enganchar Direct3D 12");
    }
}

/// Las texturas de color de 8 bits, en cualquiera de sus formas.
fn layout(format: DXGI_FORMAT) -> Option<(DXGI_FORMAT, bool)> {
    match format {
        DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM => Some((DXGI_FORMAT_R8G8B8A8_UNORM, false)),
        DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => Some((format, false)),
        DXGI_FORMAT_B8G8R8A8_TYPELESS | DXGI_FORMAT_B8G8R8A8_UNORM => Some((DXGI_FORMAT_B8G8R8A8_UNORM, true)),
        DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => Some((format, true)),
        _ => None,
    }
}

#[derive(Default)]
pub struct Live12 {
    refused: [bool; KINDS],
}

impl Live12 {
    pub fn record(&mut self, with: &mut Lift) {
        const USED: D3D12_RESOURCE_STATES = D3D12_RESOURCE_STATES(D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0 | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0);
        for (i, slot) in SLOTS.iter().enumerate() {
            // Sin verla desde hace rato el juego la habrá soltado: se suelta también.
            if !recent(&slot.seen, 5000) {
                if let Ok(mut held) = slot.texture.try_lock()
                    && let Some(old) = held.take()
                {
                    with.trash.push(old);
                }
                continue;
            }
            if !recent(&slot.seen, 1000) || !(slot.dirty.load(Ordering::Acquire) || slot.fresh.load(Ordering::Acquire)) {
                continue;
            }
            let Some(texture) = slot.texture.lock().unwrap_or_else(|e| e.into_inner()).clone() else { continue };
            let Some(mut image) = slot.image.lock().unwrap_or_else(|e| e.into_inner()).clone() else { continue };
            slot.dirty.store(false, Ordering::Release);
            slot.fresh.store(false, Ordering::Release);
            let d = unsafe { texture.GetDesc() };
            let Some((format, swap)) = layout(d.Format) else {
                if !std::mem::replace(&mut self.refused[i], true) {
                    warning!("textura en vivo {i}: formato {:?} sin preparar", d.Format);
                }
                continue;
            };
            barrier(with.list, &texture, USED, D3D12_RESOURCE_STATE_COPY_DEST);
            // Todos los niveles de detalle: si no, de lejos se vería la de antes.
            for level in 0..u32::from(d.MipLevels.max(1)) {
                let mut raw = image.px.clone();
                if swap {
                    raw.iter_mut().for_each(|p| p.swap(0, 2));
                }
                if let Err(e) = copy_pixels(with, &texture, level, format, [0, 0], [image.w as u32, image.h as u32], raw.as_flattened()) {
                    warning!("textura en vivo {i}: {e}");
                }
                image = image.half();
            }
            barrier(with.list, &texture, D3D12_RESOURCE_STATE_COPY_DEST, USED);
            with.trash.push(texture);
        }
    }

    /// Tras cambiar de tarjeta gráfica hay que volver a pintarlo todo.
    pub fn forget() {
        for slot in &SLOTS {
            *slot.texture.lock().unwrap_or_else(|e| e.into_inner()) = None;
            slot.dirty.store(true, Ordering::Release);
        }
    }
}

pub fn hook_dx11(_device: &ID3D11Device) {}

#[derive(Default)]
pub struct Live11 {}
impl Live11 {
    pub fn apply(&mut self, _context: &ID3D11DeviceContext) {}
}

/// Qué texturas de LeX se están viendo, para las pruebas dentro del juego.
#[cfg(feature = "dev")]
pub fn describe() -> String {
    let ago = |at: &AtomicU64| match at.load(Ordering::Relaxed) {
        0 => "nunca".to_string(),
        t => format!("hace {} ms", millis().saturating_sub(t)),
    };
    let kinds: Vec<String> = SLOTS.iter().zip([Live::Crosshair, Live::GlintItem, Live::GlintActor]).map(|(s, k)| format!("{k:?} {}", ago(&s.seen))).collect();
    kinds.join(", ")
}
