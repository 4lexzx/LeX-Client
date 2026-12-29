//! Cada sonido, nota a nota.

use std::sync::Arc;

pub const RATE: u32 = 48_000;

/// Una nota: frecuencia al empezar y al acabar, cuándo empieza, lo que dura (en
/// segundos) y cómo suena.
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
    /// Con los armónicos de una campana.
    Bell,
    /// Cuadrada suave, como un videojuego antiguo.
    Square,
    /// Un golpe a algo de metal: armónicos que no casan entre sí.
    Metal,
    Noise,
}

const fn note(from: f32, to: f32, start: f32, time: f32, level: f32, shape: Shape) -> Note {
    Note { from, to, start, time, level, shape }
}

use Shape::*;

/// Todos, con sus notas.
const SOUNDS: &[(&str, &[Note])] = &[
    ("Campana", &[note(1318.5, 1318.5, 0.0, 0.5, 0.8, Bell)]),
    ("Pop", &[note(420.0, 1100.0, 0.0, 0.09, 0.9, Sine)]),
    ("Cristal", &[note(2637.0, 2637.0, 0.0, 0.25, 0.5, Bell), note(3520.0, 3520.0, 0.02, 0.3, 0.35, Bell)]),
    ("Moneda", &[note(987.8, 987.8, 0.0, 0.08, 0.5, Square), note(1318.5, 1318.5, 0.08, 0.35, 0.5, Square)]),
    ("Clic", &[note(2400.0, 1200.0, 0.0, 0.03, 0.8, Square)]),
    ("Golpe seco", &[note(190.0, 55.0, 0.0, 0.16, 1.0, Sine), note(900.0, 900.0, 0.0, 0.03, 0.35, Noise)]),
    ("Láser", &[note(1800.0, 240.0, 0.0, 0.16, 0.5, Square)]),
    ("Doble campana", &[note(1046.5, 1046.5, 0.0, 0.35, 0.6, Bell), note(1568.0, 1568.0, 0.09, 0.5, 0.7, Bell)]),
    (
        "Triunfo",
        &[note(523.3, 523.3, 0.0, 0.12, 0.5, Square), note(659.3, 659.3, 0.1, 0.12, 0.5, Square), note(784.0, 784.0, 0.2, 0.12, 0.5, Square), note(1046.5, 1046.5, 0.3, 0.45, 0.6, Bell)],
    ),
    ("Flecha", &[note(1174.7, 1174.7, 0.0, 0.22, 0.6, Sine), note(2349.3, 2349.3, 0.0, 0.3, 0.35, Bell)]),
    ("Espadazo", &[note(1480.0, 1480.0, 0.0, 0.32, 0.55, Metal), note(4000.0, 4000.0, 0.0, 0.05, 0.4, Noise)]),
    ("Madera", &[note(880.0, 760.0, 0.0, 0.08, 0.95, Sine), note(1760.0, 1500.0, 0.0, 0.04, 0.35, Sine), note(2000.0, 2000.0, 0.0, 0.012, 0.25, Noise)]),
    ("Tambor", &[note(150.0, 42.0, 0.0, 0.28, 1.0, Sine), note(300.0, 80.0, 0.0, 0.08, 0.4, Sine), note(3000.0, 3000.0, 0.0, 0.015, 0.3, Noise)]),
    ("Burbuja", &[note(300.0, 950.0, 0.0, 0.07, 0.8, Sine), note(480.0, 1500.0, 0.075, 0.07, 0.6, Sine)]),
    ("Crítico", &[note(240.0, 60.0, 0.0, 0.14, 0.9, Sine), note(1568.0, 1568.0, 0.01, 0.3, 0.4, Bell), note(5000.0, 5000.0, 0.0, 0.07, 0.4, Noise)]),
];

pub fn exists(name: &str) -> bool {
    SOUNDS.iter().any(|s| s.0 == name)
}

/// El sonido entero, por un solo lado.
pub fn render(name: &str) -> Option<Vec<f32>> {
    let notes = SOUNDS.iter().find(|s| s.0 == name)?.1;
    let rate = RATE as f32;
    let length = notes.iter().map(|n| n.start + n.time).fold(0.0, f32::max);
    let mut mix = vec![0f32; (length * rate) as usize + 1];
    for n in notes {
        let (first, count) = ((n.start * rate) as usize, (n.time * rate) as usize);
        let (mut phase, mut seed) = (0f32, 0x1234_5678u32);
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase += std::f32::consts::TAU * (n.from + (n.to - n.from) * t) / rate;
            let wave = match n.shape {
                Sine => phase.sin(),
                Bell => phase.sin() * 0.7 + (phase * 2.76).sin() * 0.22 * (1.0 - t) + (phase * 5.4).sin() * 0.08 * (1.0 - t),
                Square => (phase.sin() * 4.0).tanh() * 0.6,
                Metal => phase.sin() * 0.34 + (phase * 1.483).sin() * 0.3 + (phase * 2.118).sin() * 0.22 * (1.0 - t) + (phase * 3.27).sin() * 0.14 * (1.0 - t).powi(3),
                Noise => {
                    seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (seed >> 16) as f32 / 32768.0 - 1.0
                }
            };
            // Entrada de medio milisegundo para que no chasquee, y caída natural.
            let envelope = (i as f32 / (rate * 0.0005)).min(1.0) * (-t * 4.5).exp() * (1.0 - t);
            if let Some(m) = mix.get_mut(first + i) {
                *m += wave * envelope * n.level;
            }
        }
    }
    Some(mix)
}

/// Los que ya se han calculado.
#[derive(Default)]
pub struct Shelf(Vec<(&'static str, Arc<[f32]>)>);

impl Shelf {
    pub fn get(&mut self, name: &str) -> Option<Arc<[f32]>> {
        if let Some(s) = self.0.iter().find(|s| s.0 == name) {
            return Some(s.1.clone());
        }
        let (name, _) = SOUNDS.iter().find(|s| s.0 == name)?;
        let sound: Arc<[f32]> = render(name)?.into();
        self.0.push((name, sound.clone()));
        Some(sound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sound_is_heard_at_once_and_ends_clean() {
        for (name, _) in SOUNDS {
            let s = render(name).unwrap();
            let peak = s.iter().fold(0f32, |a, v| a.max(v.abs()));
            assert!((0.18..=1.4).contains(&peak), "{name}: {peak}");
            assert!(s.len() < RATE as usize, "{name} es demasiado largo");
            // Suena desde el principio: en cinco milésimas ya se oye.
            let start = s[..RATE as usize / 200].iter().fold(0f32, |a, v| a.max(v.abs()));
            assert!(start > peak * 0.25, "{name} tarda en empezar: {start} de {peak}");
            assert!(s.last().unwrap().abs() < 0.01, "{name} se corta");
            assert!(s.windows(2).all(|w| w[0].is_finite() && w[1].is_finite()));
        }
        assert!(render("Ninguno").is_none() && !exists("Ninguno"));
    }

    #[test]
    fn a_sound_is_only_calculated_once() {
        let mut shelf = Shelf::default();
        let (a, b) = (shelf.get("Pop").unwrap(), shelf.get("Pop").unwrap());
        assert!(Arc::ptr_eq(&a, &b) && shelf.get("nada").is_none());
    }
}
