//! El paquete de LeX se guarda en la carpeta privada de la aplicación: en la que se ve
//! desde fuera, crear cada archivo cuesta cien veces más y son casi mil quinientos. El
//! juego lo busca entre los suyos; cuando pide algo de ahí, se le lleva al de verdad.
//!
//! Qué archivos hay lo apunta una sola vez, al abrirse, y ya no vuelve a mirarlo. Por eso
//! siempre se le enseñan todos: lo que no lleve el paquete ligero está en la lista, y solo
//! falta al ir a leerlo. Si no estuviera, luego, en tus mundos, tampoco existiría.

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

use lex_pack::build::FOLDER;

use crate::light::PARTS;

/// Dónde está de verdad. Vacío si al juego no se le puede llevar.
static REAL: OnceLock<PathBuf> = OnceLock::new();

pub fn real() -> Option<PathBuf> {
    REAL.get().cloned()
}

/// De dónde se leen las partes que lleva el paquete ligero.
static LIGHT: RwLock<Option<Arc<[u8]>>> = RwLock::new(None);

/// Lo que va a leer el juego: ese paquete ligero o, si no se dice, el entero.
pub fn show(light: Option<&Path>) {
    *LIGHT.write().unwrap_or_else(|e| e.into_inner()) = light.map(|l| l.as_os_str().as_encoded_bytes().into());
}
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn light() -> Option<Arc<[u8]>> {
    LIGHT.read().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Una carpeta del juego o, si es la del paquete de LeX, la de verdad.
pub fn seen(folder: &Path) -> PathBuf {
    match REAL.get() {
        Some(real) if folder.ends_with(Path::new("resource_packs").join(FOLDER)) => real.clone(),
        _ => folder.to_path_buf(),
    }
}

/// A dónde lleva lo que pide el juego, si es de ese paquete.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn moved(path: &[u8], real: &[u8], light: Option<&[u8]>) -> Option<Vec<u8>> {
    const PARENT: &[u8] = b"/resource_packs/";
    let from = memchr::memmem::rfind(path, FOLDER.as_bytes())?;
    let rest = &path[from + FOLDER.len()..];
    (path[..from].ends_with(PARENT) && matches!(rest.first(), None | Some(b'/'))).then(|| {
        let part = rest.split(|b| *b == b'/').find(|p| !p.is_empty()).unwrap_or_default();
        [light.filter(|_| PARTS.iter().any(|p| p.as_bytes() == part)).unwrap_or(real), rest].concat()
    })
}

/// Hay que llamarla antes de que el juego lea sus paquetes.
#[cfg(not(target_os = "android"))]
pub fn install(_: &Path) -> bool {
    false
}
#[cfg(target_os = "android")]
pub fn install(real: &Path) -> bool {
    if calls::install() { REAL.set(real.to_path_buf()).is_ok() } else { false }
}

#[cfg(target_os = "android")]
mod calls {
    use std::ffi::{CStr, CString, c_char, c_int, c_uint, c_void};
    use std::os::unix::ffi::OsStrExt;

    use crate::hook::{GAME, Original, import};

    /// Lo que se le da a Android en vez de lo que pide el juego.
    struct Way(*const c_char, #[allow(dead_code)] Option<CString>);

    /// `whole`: en el paquete entero, aunque ahora toque leer el ligero.
    fn way(path: *const c_char, whole: bool) -> Way {
        let real = super::REAL.get().filter(|_| !path.is_null());
        let new = real.and_then(|r| {
            let path = unsafe { CStr::from_ptr(path) }.to_bytes();
            // Casi todo lo que abre el juego no es de LeX.
            memchr::memmem::find(path, super::FOLDER.as_bytes())?;
            super::moved(path, r.as_os_str().as_bytes(), super::light().filter(|_| !whole).as_deref())
        });
        let new = new.and_then(|n| CString::new(n).ok());
        Way(new.as_ref().map_or(path, |n| n.as_ptr()), new)
    }

    /// Para saber si algo está: en el ligero o, si no lo lleva, en el entero.
    fn there(path: *const c_char, ask: impl Fn(*const c_char) -> c_int) -> c_int {
        let to = way(path, false);
        match ask(to.0) {
            -1 if to.1.is_some() => ask(way(path, true).0),
            found => found,
        }
    }

    static OPEN: Original = Original::new();
    static OPEN_2: Original = Original::new();
    static FOPEN: Original = Original::new();
    static STAT: Original = Original::new();
    static LSTAT: Original = Original::new();
    static ACCESS: Original = Original::new();
    static OPENDIR: Original = Original::new();

    unsafe extern "C" fn open(path: *const c_char, how: c_int, mode: c_uint) -> c_int {
        let to = way(path, false);
        unsafe { OPEN.get::<unsafe extern "C" fn(*const c_char, c_int, c_uint) -> c_int>()(to.0, how, mode) }
    }
    unsafe extern "C" fn open_2(path: *const c_char, how: c_int) -> c_int {
        let to = way(path, false);
        unsafe { OPEN_2.get::<unsafe extern "C" fn(*const c_char, c_int) -> c_int>()(to.0, how) }
    }
    unsafe extern "C" fn fopen(path: *const c_char, how: *const c_char) -> *mut c_void {
        let to = way(path, false);
        unsafe { FOPEN.get::<unsafe extern "C" fn(*const c_char, *const c_char) -> *mut c_void>()(to.0, how) }
    }
    unsafe extern "C" fn stat(path: *const c_char, out: *mut c_void) -> c_int {
        there(path, |to| unsafe { STAT.get::<unsafe extern "C" fn(*const c_char, *mut c_void) -> c_int>()(to, out) })
    }
    unsafe extern "C" fn lstat(path: *const c_char, out: *mut c_void) -> c_int {
        there(path, |to| unsafe { LSTAT.get::<unsafe extern "C" fn(*const c_char, *mut c_void) -> c_int>()(to, out) })
    }
    unsafe extern "C" fn access(path: *const c_char, how: c_int) -> c_int {
        there(path, |to| unsafe { ACCESS.get::<unsafe extern "C" fn(*const c_char, c_int) -> c_int>()(to, how) })
    }
    unsafe extern "C" fn opendir(path: *const c_char) -> *mut c_void {
        let to = way(path, true);
        unsafe { OPENDIR.get::<unsafe extern "C" fn(*const c_char) -> *mut c_void>()(to.0) }
    }

    /// `false` si falta alguna de las que el juego necesita para leer un paquete.
    pub fn install() -> bool {
        let all: [(&CStr, *const (), &Original, bool); 7] = [
            (c"opendir", opendir as *const (), &OPENDIR, true),
            (c"stat", stat as *const (), &STAT, true),
            (c"fopen", fopen as *const (), &FOPEN, true),
            (c"open", open as *const (), &OPEN, false),
            (c"__open_2", open_2 as *const (), &OPEN_2, false),
            (c"lstat", lstat as *const (), &LSTAT, false),
            (c"access", access as *const (), &ACCESS, false),
        ];
        // Todas, aunque falte una: así no se queda nada a medias.
        all.map(|(name, own, original, needed)| unsafe { import(GAME, name, own, original) } || !needed).iter().all(|ok| *ok)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_pack_of_lex_is_somewhere_else() {
        let to = |p: &str| moved(p.as_bytes(), b"/data/lex", None).map(|v| String::from_utf8(v).unwrap());
        let home = "/storage/emulated/0/Android/media/org.levimc.launcher/minecraft/_shared/internal/games/com.mojang";
        assert_eq!(to(&format!("{home}/resource_packs/LeX_Cosmetics/entity/player.entity.json")).as_deref(), Some("/data/lex/entity/player.entity.json"));
        assert_eq!(to(&format!("{home}/resource_packs/LeX_Cosmetics")).as_deref(), Some("/data/lex"));
        assert_eq!(to(&format!("{home}/resource_packs/LeX_Cosmetics/")).as_deref(), Some("/data/lex/"));
        for other in ["/resource_packs/otro/manifest.json", "/resource_packs", "/resource_packs/LeX_Cosmetics_2/a", "/behavior_packs/LeX_Cosmetics/a", "/resource_packs/Mi LeX_Cosmetics/a"] {
            assert_eq!(to(&format!("{home}{other}")), None, "{other}");
        }
        // Con uno ligero, solo sale de él lo que cambia.
        let to = |rest: &str| moved(format!("{home}/resource_packs/LeX_Cosmetics{rest}").as_bytes(), b"/data/lex", Some(b"/data/poco")).map(|v| String::from_utf8(v).unwrap()).unwrap();
        for (rest, want) in [
            ("", "/data/lex"),
            ("/manifest.json", "/data/lex/manifest.json"),
            ("/textures/lex/caja.png", "/data/lex/textures/lex/caja.png"),
            ("/entity", "/data/poco/entity"),
            ("//models/entity/lex_pet.geo.json", "/data/poco//models/entity/lex_pet.geo.json"),
            ("/animations_2/a", "/data/lex/animations_2/a"),
        ] {
            assert_eq!(to(rest), want);
        }
    }
}
