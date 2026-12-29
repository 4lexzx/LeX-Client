//! Fotogramas por segundo: la media reciente y los más lentos.

use std::collections::VecDeque;

const KEEP: usize = 600;

#[derive(Default)]
pub struct Frames {
    times: VecDeque<f32>,
    recent: (f32, u32),
    next: f64,
    pub fps: f32,
    /// Media del 1 % de fotogramas más lentos.
    pub low: f32,
}

impl Frames {
    pub fn add(&mut self, now: f64, dt: f32) {
        // Una carga de mundo no es un tirón.
        if !(0.0001..1.0).contains(&dt) {
            return;
        }
        self.times.push_back(dt);
        if self.times.len() > KEEP {
            self.times.pop_front();
        }
        self.recent = (self.recent.0 + dt, self.recent.1 + 1);
        // Cuatro veces por segundo: más deprisa no se puede leer.
        if now >= self.next {
            self.next = now + 0.25;
            self.fps = self.recent.1 as f32 / self.recent.0;
            self.recent = (0.0, 0);
            let mut sorted: Vec<f32> = self.times.iter().copied().collect();
            sorted.sort_by(|a, b| b.total_cmp(a));
            let n = (sorted.len() / 100).max(1);
            self.low = n as f32 / sorted[..n].iter().sum::<f32>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn average_and_slowest() {
        let mut f = Frames::default();
        let mut now = 0.0;
        for i in 0..600 {
            // Uno de cada cien tarda 50 ms.
            let dt = if i % 100 == 50 { 0.05 } else { 0.005 };
            now += f64::from(dt);
            f.add(now, dt);
        }
        f.next = 0.0;
        f.add(now, 0.005);
        assert!((f.low - 20.0).abs() < 1.0, "{}", f.low);
        assert!(f.fps > 100.0 && f.fps < 201.0, "{}", f.fps);
        // Cargar un mundo no cuenta.
        f.add(now, 4.0);
        f.next = 0.0;
        f.add(now, 0.005);
        assert!(f.low > 15.0);
    }
}
