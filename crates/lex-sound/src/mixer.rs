//! Junta lo que está sonando.

use std::sync::Arc;

/// Cuántos a la vez, como mucho.
const MOST: usize = 12;
/// Lo que tarda en irse uno al que se corta, para que no chasquee.
const LEAVE: usize = 240;

struct Voice {
    sound: Arc<[f32]>,
    at: usize,
    level: f32,
    /// Lo que le queda si se está yendo.
    left: Option<usize>,
}

#[derive(Default)]
pub struct Mixer {
    voices: Vec<Voice>,
}

impl Mixer {
    /// Empieza uno. Si ese mismo ya sonaba, el anterior se va: como tocar otra vez la
    /// misma campana, que no suena dos veces a la vez.
    pub fn add(&mut self, sound: Arc<[f32]>, level: f32) {
        if level <= 0.0 {
            return;
        }
        for v in self.voices.iter_mut().filter(|v| Arc::ptr_eq(&v.sound, &sound)) {
            v.left.get_or_insert(LEAVE);
        }
        if self.voices.len() >= MOST {
            self.voices.remove(0);
        }
        self.voices.push(Voice { sound, at: 0, level, left: None });
    }

    pub fn is_empty(&self) -> bool {
        self.voices.is_empty()
    }
    pub fn clear(&mut self) {
        self.voices.clear();
    }

    /// Lo siguiente que hay que sacar, igual por los dos lados.
    pub fn next(&mut self, out: &mut [[f32; 2]]) {
        out.fill([0.0; 2]);
        for v in &mut self.voices {
            for o in out.iter_mut() {
                let Some(s) = v.sound.get(v.at) else { break };
                let fade = match &mut v.left {
                    Some(0) => {
                        v.at = v.sound.len();
                        break;
                    }
                    Some(n) => {
                        *n -= 1;
                        *n as f32 / LEAVE as f32
                    }
                    None => 1.0,
                };
                let s = s * v.level * fade;
                o[0] += s;
                o[1] += s;
                v.at += 1;
            }
        }
        for o in out.iter_mut() {
            *o = o.map(|s| s.clamp(-1.0, 1.0));
        }
        self.voices.retain(|v| v.at < v.sound.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(n: usize) -> Arc<[f32]> {
        vec![0.5; n].into()
    }

    #[test]
    fn a_sound_starts_at_its_first_sample_and_ends() {
        let mut m = Mixer::default();
        m.add(sound(700), 0.5);
        let mut out = [[0.0; 2]; 480];
        m.next(&mut out);
        assert_eq!((out[0], out[479]), ([0.25; 2], [0.25; 2]));
        assert!(!m.is_empty());
        m.next(&mut out);
        assert_eq!((out[219], out[220]), ([0.25; 2], [0.0; 2]));
        assert!(m.is_empty());
    }

    #[test]
    fn the_same_sound_again_replaces_the_last_one_without_a_click() {
        let (mut m, s) = (Mixer::default(), sound(5000));
        let mut out = [[0.0; 2]; 480];
        m.add(s.clone(), 1.0);
        m.next(&mut out);
        m.add(s, 1.0);
        m.next(&mut out);
        // Nada de golpe: el anterior baja poco a poco y queda solo el nuevo.
        assert!(out.windows(2).all(|w| (w[0][0] - w[1][0]).abs() < 0.01));
        assert_eq!(out[479][0], 0.5);
        // Uno distinto sí suena a la vez.
        m.add(sound(5000), 0.5);
        m.next(&mut out);
        assert_eq!(out[100][0], 0.75);
    }

    #[test]
    fn it_never_goes_over_the_top_and_silence_is_not_a_voice() {
        let mut m = Mixer::default();
        for _ in 0..40 {
            m.add(sound(1000), 1.0);
        }
        assert!(m.voices.len() <= MOST);
        let mut out = [[0.0; 2]; 480];
        m.next(&mut out);
        assert!(out.iter().all(|o| o[0] <= 1.0));
        let mut quiet = Mixer::default();
        quiet.add(sound(1000), 0.0);
        assert!(quiet.is_empty());
    }
}
