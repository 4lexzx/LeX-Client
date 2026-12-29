//! Fotogramas por segundo: la media reciente, los más lentos y los tirones.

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

/// Una imagen que ha tardado mucho más que las de alrededor.
#[derive(Clone, Copy, Debug)]
pub struct Hitch {
    pub at: f64,
    pub took: f32,
    /// De ello, lo que gastó LeX al dibujar.
    pub lex: f32,
    /// Lo último que había pasado, y hace cuánto.
    pub after: (&'static str, f32),
}

/// Los de este minuto. Se apuntan en el registro, para poder buscarles la causa.
#[derive(Default)]
pub struct Hitches {
    pub all: Vec<Hitch>,
    next: f64,
}

impl Hitches {
    pub fn add(&mut self, one: Hitch) {
        if self.all.len() < 400 {
            self.all.push(one);
        }
    }
    /// Una vez por minuto: cuántos, el peor y tras qué.
    pub fn report(&mut self, now: f64) -> Option<String> {
        if now < self.next {
            return None;
        }
        self.next = now + 60.0;
        let all = std::mem::take(&mut self.all);
        let worst = all.iter().max_by(|a, b| a.took.total_cmp(&b.took))?;
        let ms = |s: f32| s * 1000.0;
        let mut kinds: Vec<(&str, usize)> = Vec::new();
        for h in all.iter().filter(|h| h.after.1 < 1.0) {
            match kinds.iter_mut().find(|k| k.0 == h.after.0) {
                Some(k) => k.1 += 1,
                None => kinds.push((h.after.0, 1)),
            }
        }
        let after: String = kinds.iter().map(|(what, n)| format!(", {n} tras {what}")).collect();
        let ours = all.iter().filter(|h| h.lex > h.took * 0.3).count();
        Some(format!("tirones en un minuto: {}, el peor de {:.0} ms (LeX {:.1} ms, {:.1} s tras {}); por LeX {ours}{after}", all.len(), ms(worst.took), ms(worst.lex), worst.after.1, worst.after.0))
    }
}

impl Frames {
    /// Devuelve si ha sido un tirón.
    pub fn add(&mut self, now: f64, dt: f32) -> bool {
        // Una carga de mundo no es un tirón.
        if !(0.0001..1.0).contains(&dt) {
            return false;
        }
        let hitch = self.fps > 0.0 && dt > (2.5 / self.fps).max(0.02);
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
        hitch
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

    #[test]
    fn a_hitch_is_told_from_a_slow_game() {
        let (mut f, mut now, mut found) = (Frames::default(), 0.0, 0);
        for i in 0..2000 {
            let dt = if i == 900 { 0.09 } else if i > 1200 { 0.022 } else { 0.007 };
            now += f64::from(dt);
            found += u32::from(f.add(now, dt) && i != 1201);
        }
        // El de 90 ms, y alguno al pasar de golpe a ir más lento; después ya no.
        assert!((1..40).contains(&found), "{found}");
        let mut h = Hitches::default();
        assert!(h.report(0.0).is_none());
        h.add(Hitch { at: 1.0, took: 0.09, lex: 0.0003, after: ("un golpe", 0.05) });
        h.add(Hitch { at: 2.0, took: 0.03, lex: 0.02, after: ("un golpe", 7.0) });
        assert!(h.report(30.0).is_none());
        let text = h.report(61.0).unwrap();
        assert!(text.contains("minuto: 2, el peor de 90 ms") && text.ends_with("por LeX 1, 1 tras un golpe"), "{text}");
        assert!(h.report(200.0).is_none());
    }
}
