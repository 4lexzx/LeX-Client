//! Sonidos de combate, calculados aquí: sin archivos ni esperas.

use std::sync::Mutex;

use windows::Win32::Media::Audio::{PlaySoundA, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::core::PCSTR;

const RATE: u32 = 44_100;

/// Una nota: frecuencia inicial y final, segundos, y cómo suena.
struct Note {
    from: f32,
    to: f32,
    start: f32,
    time: f32,
    level: f32,
    shape: Shape,
}

#[derive(Clone, Copy)]
enum Shape {
    Sine,
    /// Con un armónico metálico.
    Bell,
    /// Cuadrada suave, como un videojuego antiguo.
    Square,
    Noise,
}

fn note(from: f32, to: f32, start: f32, time: f32, level: f32, shape: Shape) -> Note {
    Note { from, to, start, time, level, shape }
}

/// Las notas de cada sonido, en el orden de `catalog::HIT_SOUNDS`.
fn notes(name: &str) -> Vec<Note> {
    use Shape::*;
    match name {
        "Campana" => vec![note(1318.5, 1318.5, 0.0, 0.5, 0.8, Bell)],
        "Doble campana" => vec![note(1046.5, 1046.5, 0.0, 0.35, 0.6, Bell), note(1568.0, 1568.0, 0.09, 0.5, 0.7, Bell)],
        "Clic" => vec![note(2400.0, 1200.0, 0.0, 0.03, 0.8, Square)],
        "Pop" => vec![note(420.0, 1100.0, 0.0, 0.09, 0.9, Sine)],
        "Golpe seco" => vec![note(190.0, 55.0, 0.0, 0.16, 1.0, Sine), note(900.0, 900.0, 0.0, 0.03, 0.35, Noise)],
        "Cristal" => vec![note(2637.0, 2637.0, 0.0, 0.25, 0.5, Bell), note(3520.0, 3520.0, 0.02, 0.3, 0.35, Bell)],
        "Moneda" => vec![note(987.8, 987.8, 0.0, 0.08, 0.5, Square), note(1318.5, 1318.5, 0.08, 0.35, 0.5, Square)],
        "Láser" => vec![note(1800.0, 240.0, 0.0, 0.16, 0.5, Square)],
        "Triunfo" => vec![note(523.3, 523.3, 0.0, 0.12, 0.5, Square), note(659.3, 659.3, 0.1, 0.12, 0.5, Square), note(784.0, 784.0, 0.2, 0.12, 0.5, Square), note(1046.5, 1046.5, 0.3, 0.45, 0.6, Bell)],
        _ => vec![],
    }
}

/// Un WAV completo con el sonido ya mezclado.
fn render(name: &str, volume: f32) -> Option<Vec<u8>> {
    let notes = notes(name);
    let length = notes.iter().map(|n| n.start + n.time).fold(0.0, f32::max);
    if length <= 0.0 {
        return None;
    }
    let mut mix = vec![0f32; (length * RATE as f32) as usize + 1];
    for n in &notes {
        let (first, count) = ((n.start * RATE as f32) as usize, (n.time * RATE as f32) as usize);
        let (mut phase, mut seed) = (0f32, 0x1234_5678u32);
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase += std::f32::consts::TAU * (n.from + (n.to - n.from) * t) / RATE as f32;
            let wave = match n.shape {
                Shape::Sine => phase.sin(),
                Shape::Bell => phase.sin() * 0.7 + (phase * 2.76).sin() * 0.22 * (1.0 - t) + (phase * 5.4).sin() * 0.08 * (1.0 - t),
                Shape::Square => (phase.sin() * 4.0).tanh() * 0.6,
                Shape::Noise => {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (seed >> 16) as f32 / 32768.0 - 1.0
                }
            };
            // Entrada de un milisegundo para que no chasquee, y caída natural.
            let envelope = (i as f32 / (RATE as f32 * 0.001)).min(1.0) * (-t * 4.5).exp() * (1.0 - t);
            if let Some(m) = mix.get_mut(first + i) {
                *m += wave * envelope * n.level;
            }
        }
    }
    let data: Vec<u8> = mix.iter().flat_map(|v| (((v * volume.clamp(0.0, 1.0)).clamp(-1.0, 1.0) * 32_000.0) as i16).to_le_bytes()).collect();
    let mut wav = Vec::with_capacity(44 + data.len());
    wav.extend(b"RIFF");
    wav.extend((36 + data.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    for v in [1u16, 1] {
        wav.extend(v.to_le_bytes());
    }
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    for v in [2u16, 16] {
        wav.extend(v.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend((data.len() as u32).to_le_bytes());
    wav.extend(data);
    Some(wav)
}

/// Mientras suena, Windows lee de esta memoria: no se puede soltar antes.
static PLAYING: Mutex<Vec<Vec<u8>>> = Mutex::new(Vec::new());

pub fn play(name: &str, volume: f32) {
    let Some(wav) = render(name, volume) else { return };
    let mut playing = PLAYING.lock().unwrap_or_else(|e| e.into_inner());
    if playing.len() > 4 {
        playing.remove(0);
    }
    playing.push(wav);
    let data = playing.last().map_or(std::ptr::null(), |w| w.as_ptr());
    _ = unsafe { PlaySoundA(PCSTR(data), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_exists_and_is_a_valid_wav() {
        for name in lex_core::catalog::HIT_SOUNDS.iter().skip(1) {
            let wav = render(name, 1.0).unwrap_or_else(|| panic!("falta el sonido {name}"));
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(u32::from_le_bytes(wav[4..8].try_into().unwrap()) as usize, wav.len() - 8);
            assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()) as usize, wav.len() - 44);
            let peak = wav[44..].chunks(2).map(|s| i16::from_le_bytes([s[0], s[1]]).unsigned_abs()).max().unwrap();
            assert!(peak > 6_000, "{name} casi no se oye ({peak})");
            assert!(wav.len() < 100_000, "{name} es demasiado largo");
        }
        assert!(render(lex_core::catalog::HIT_SOUNDS[0], 1.0).is_none());
    }
}
