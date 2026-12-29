//! «Más FPS»: ajustes gráficos de Minecraft, que se cambian con el juego
//! cerrado. Solo toca los suyos y guarda cómo estaban, para poder volver.

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};

use crate::source::Game;

pub struct Preset {
    pub key: &'static str,
    options: &'static [(&'static str, &'static str)],
    /// La distancia de visión solo se baja, nunca se sube.
    distance: u32,
}

const DISTANCE: &str = "gfx_viewdistance";

pub const PRESETS: [Preset; 2] = [
    Preset {
        key: "balanced",
        options: &[
            ("gfx_vsync", "0"),
            ("gfx_max_framerate", "0"),
            ("gfx_multithreaded_renderer", "1"),
            ("gfx_toggleclouds", "0"),
            ("gfx_bubble_particles", "0"),
            ("shadow_quality", "0"),
            ("cloud_quality", "0"),
            ("volumetric_fog_quality", "0"),
            ("gfx_texel_aa_2", "0"),
            ("gfx_msaa", "1"),
        ],
        distance: 160,
    },
    Preset {
        key: "max",
        options: &[
            ("gfx_vsync", "0"),
            ("gfx_max_framerate", "0"),
            ("gfx_multithreaded_renderer", "1"),
            ("gfx_toggleclouds", "0"),
            ("gfx_bubble_particles", "0"),
            ("shadow_quality", "0"),
            ("cloud_quality", "0"),
            ("volumetric_fog_quality", "0"),
            ("gfx_texel_aa_2", "0"),
            ("gfx_msaa", "1"),
            ("graphics_mode", "0"),
            ("gfx_smoothlighting", "0"),
            ("gfx_fancyskies", "0"),
            ("gfx_transparentleaves", "0"),
            ("screen_animations", "0"),
        ],
        distance: 96,
    },
];

fn ours(key: &str) -> bool {
    key == DISTANCE || PRESETS.iter().any(|p| p.options.iter().any(|o| o.0 == key))
}

/// Cambia líneas `clave:valor` y deja las demás tal cual, byte a byte.
fn edit(text: &[u8], change: impl Fn(&str, &str) -> Option<String>) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for line in text.split_inclusive(|c| *c == b'\n') {
        let body = line.trim_ascii_end();
        let new = std::str::from_utf8(body).ok().and_then(|l| l.split_once(':')).and_then(|(k, v)| Some(format!("{k}:{}", change(k, v)?)));
        match new {
            Some(new) => {
                out.extend(new.as_bytes());
                out.extend(&line[body.len()..]);
            }
            None => out.extend(line),
        }
    }
    out
}

fn values(text: &[u8]) -> HashMap<String, String> {
    String::from_utf8_lossy(text).lines().filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().into(), v.trim().into())).collect()
}

fn files(game: &Game) -> Vec<PathBuf> {
    game.homes().into_iter().map(|h| h.join("minecraftpe").join("options.txt")).filter(|p| p.is_file()).collect()
}
/// La copia de antes de tocar nada.
fn copy_of(at: &Path) -> PathBuf {
    at.with_extension("txt.lex-backup")
}

fn save(at: &Path, bytes: &[u8]) -> io::Result<()> {
    let part = at.with_extension("txt.lex-parte");
    std::fs::write(&part, bytes)?;
    std::fs::rename(&part, at)
}

fn apply_to(at: &Path, preset: &Preset) -> io::Result<()> {
    let now = std::fs::read(at)?;
    let copy = copy_of(at);
    if !copy.exists() {
        std::fs::write(&copy, &now)?;
    }
    let before = values(&std::fs::read(&copy)?);
    // Se parte siempre de lo que había al principio: ir de uno a otro no
    // acumula cambios. Lo que no es de aquí se queda como esté ahora.
    let new = edit(&now, |key, value| {
        if !ours(key) {
            return None;
        }
        let first = before.get(key).map_or(value, String::as_str);
        if key == DISTANCE {
            return Some(match first.trim().parse::<u32>() {
                Ok(d) if d > preset.distance => preset.distance.to_string(),
                _ => first.to_string(),
            });
        }
        Some(preset.options.iter().find(|o| o.0 == key).map_or(first, |o| o.1).to_string())
    });
    if new != now { save(at, &new) } else { Ok(()) }
}

fn restore_to(at: &Path) -> io::Result<bool> {
    let copy = copy_of(at);
    let Ok(old) = std::fs::read(&copy) else { return Ok(false) };
    let before = values(&old);
    let now = std::fs::read(at)?;
    let new = edit(&now, |key, _| before.get(key).filter(|_| ours(key)).cloned());
    if new != now {
        save(at, &new)?;
    }
    std::fs::remove_file(copy)?;
    Ok(true)
}

/// Pone unos ajustes en todas las cuentas. Solo con el juego cerrado: al salir
/// los escribe él.
pub fn apply(game: &Game, preset: &Preset) -> io::Result<()> {
    files(game).iter().try_for_each(|f| apply_to(f, preset))
}

/// Devuelve los que había antes de usar LeX.
pub fn restore(game: &Game) -> io::Result<bool> {
    let mut any = false;
    for f in files(game) {
        any |= restore_to(&f)?;
    }
    Ok(any)
}

pub fn can_restore(game: &Game) -> bool {
    files(game).iter().any(|f| copy_of(f).exists())
}

fn is_on(values: &HashMap<String, String>, preset: &Preset) -> bool {
    let near = values.get(DISTANCE).and_then(|v| v.parse::<u32>().ok()).is_none_or(|d| d <= preset.distance);
    !values.is_empty() && near && preset.options.iter().all(|(k, v)| values.get(*k).is_none_or(|n| n == v))
}

/// Los ajustes puestos de verdad en esa cuenta, si son unos de estos.
pub fn current(values: &HashMap<String, String>) -> Option<usize> {
    // El que más cambia primero: cumple también con el otro.
    (0..PRESETS.len()).rev().find(|i| is_on(values, &PRESETS[*i]))
}

/// Un ajuste del juego, cómo está y si ayuda a los FPS.
#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub name: &'static str,
    pub value: String,
    pub good: bool,
}

pub fn facts(values: &HashMap<String, String>) -> Vec<Fact> {
    let get = |k: &str| values.get(k).map(String::as_str);
    let on = |k: &str| get(k).is_some_and(|v| v != "0");
    let number = |k: &str| get(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    let two = |name, k: &str, yes: &str, no: &str| Fact { name, value: if on(k) { yes } else { no }.into(), good: !on(k) };
    let cap = number("gfx_max_framerate");
    let limit = if on("gfx_vsync") { "Los de tu pantalla".into() } else if cap > 0.0 { format!("{cap} FPS") } else { "Sin límite".into() };
    let far = number(DISTANCE);
    vec![
        Fact { name: "Límite de FPS", good: !on("gfx_vsync") && cap == 0.0, value: limit },
        Fact { name: "Distancia de visión", value: format!("{} chunks", (far / 16.0).round()), good: far <= 160.0 },
        Fact {
            name: "Gráficos",
            value: match get("graphics_mode") {
                Some("0") => "Simples",
                Some("2") => "Vibrantes",
                Some("3") => "Trazado de rayos",
                _ => "Elegantes",
            }
            .into(),
            good: matches!(get("graphics_mode"), Some("0" | "1")),
        },
        two("Nubes", "gfx_toggleclouds", "Encendidas", "Apagadas"),
        two("Sombras", "shadow_quality", "Encendidas", "Apagadas"),
        two("Luz suave", "gfx_smoothlighting", "Encendida", "Apagada"),
        two("Hojas", "gfx_transparentleaves", "Transparentes", "Macizas"),
        Fact { name: "Bordes suavizados", value: if number("gfx_msaa") > 1.0 { format!("{}x", number("gfx_msaa")) } else { "Apagados".into() }, good: number("gfx_msaa") <= 1.0 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "mp_username:Alex\r\ngfx_viewdistance:256\r\ngfx_vsync:1\r\ngfx_max_framerate:60\r\ngraphics_mode:2\r\ngfx_toggleclouds:1\r\ngfx_smoothlighting:1\r\ngfx_msaa:4\r\nkeyboard_type_0_key.jump:32\r\nraro\r\n";

    #[test]
    fn changes_only_its_own_and_gives_them_back() {
        let dir = std::env::temp_dir().join(format!("lex-fps-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let at = dir.join("options.txt");
        let read = || String::from_utf8(std::fs::read(&at).unwrap()).unwrap();
        std::fs::write(&at, FIRST).unwrap();
        apply_to(&at, &PRESETS[1]).unwrap();
        assert_eq!(current(&values(read().as_bytes())), Some(1));
        assert!(read().contains("gfx_viewdistance:96\r\ngfx_vsync:0\r\n") && read().contains("graphics_mode:0"));
        // El usuario cambia algo suyo en el juego: se respeta al cambiar de ajustes.
        std::fs::write(&at, read().replace("jump:32", "jump:70")).unwrap();
        apply_to(&at, &PRESETS[0]).unwrap();
        assert_eq!(current(&values(read().as_bytes())), Some(0));
        assert!(read().contains("gfx_viewdistance:160") && read().contains("graphics_mode:2") && read().contains("jump:70"));
        assert!(restore_to(&at).unwrap());
        assert_eq!(read(), FIRST.replace("jump:32", "jump:70"));
        assert!(!restore_to(&at).unwrap());
        assert_eq!(current(&values(read().as_bytes())), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn never_raises_the_distance() {
        let dir = std::env::temp_dir().join(format!("lex-fps-lejos-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let at = dir.join("options.txt");
        std::fs::write(&at, "gfx_viewdistance:80\n").unwrap();
        for p in &PRESETS {
            apply_to(&at, p).unwrap();
            assert_eq!(std::fs::read(&at).unwrap(), b"gfx_viewdistance:80\n");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
