//! Por dónde has pasado. Lo que se queda detrás de ti (una estela, la cola de un aura) dobla
//! por donde doblaste y sube y baja por donde saltaste: cada tramo toma el rumbo del de
//! delante según avanzas lo que mide, como los vagones de un tren.

use crate::formula::{M, rest, var};
use crate::pets::rig::PIXELS;

pub struct Path {
    tag: &'static str,
    pub links: usize,
    /// Lo que mide cada tramo, en unidades del modelo.
    pub step: f32,
}

/// Los segundos que tarda en irse lo que dejas.
const LASTS: f32 = 0.75;
/// Cada cuántos tramos vuelve a empezar la cuenta de lo andado.
const TURN: u32 = 840;

/// El de las estelas y el de las auras: se llevan a la vez, y cada uno con su cuenta.
pub const TRAIL: Path = Path { tag: "zt", links: 14, step: 5.0 };
pub const AURA: Path = Path { tag: "zu", links: 10, step: 4.4 };

impl Path {
    fn own(&self, name: &str) -> String {
        format!("variable.lex_{}{name}", self.tag)
    }
    /// Lo que valen al principio.
    pub fn start(&self) -> String {
        let all = ["y", "r", "d", "t"].map(String::from).into_iter().chain((0..self.links).flat_map(|i| [format!("a{i}"), format!("c{i}")]));
        all.map(|v| format!("{} = 0;", self.own(&v))).collect::<Vec<_>>().join(" ")
    }
    /// En cada fotograma.
    pub fn each_frame(&self) -> Vec<String> {
        let [yaw, run, far, last] = ["y", "r", "d", "t"].map(|v| self.own(v));
        let long = self.links as f32 * self.step;
        let mut out = vec![
            // Tras un rato sin verse, empieza de nuevo.
            format!("temp.lex_zn = query.life_time - {last} > 0.4 || query.life_time < {last}; {last} = query.life_time;"),
            // Lo que ha girado el cuerpo: lo que ya está en el mundo no gira con él.
            format!("temp.lex_zw = math.mod(query.body_y_rotation - {yaw} + 540, 360) - 180; {yaw} = query.body_y_rotation;"),
            // Lo deprisa que vas, cuántos tramos has avanzado y si subes o bajas.
            "temp.lex_zv = math.abs(query.vertical_speed) < 2 ? 0 : query.vertical_speed;".to_string(),
            "temp.lex_zs = math.sqrt(query.ground_speed * query.ground_speed + temp.lex_zv * temp.lex_zv);".to_string(),
            format!("temp.lex_zd = temp.lex_zn ? 1 : math.min(temp.lex_zs * variable.lex_dt * {:.3}, 1);", PIXELS / self.step),
            "temp.lex_zc = temp.lex_zv == 0 ? 0 : math.clamp(math.atan2(temp.lex_zv, math.max(query.ground_speed, 1.5)), -60, 60);".to_string(),
            // Dura tres cuartos de segundo: cuanto más corres, más larga; al parar, te alcanza.
            format!("{run} = temp.lex_zn ? 0 : {run} + math.clamp(math.min(temp.lex_zs * {:.4}, 1) - {run}, variable.lex_dt * -1.7, temp.lex_zd * {:.4});", LASTS * PIXELS / long, 1.0 / self.links as f32),
            format!("{far} = math.mod({far} + temp.lex_zd, {TURN});"),
        ];
        for i in 0..self.links {
            let (turn, climb) = (self.own(&format!("a{i}")), self.own(&format!("c{i}")));
            let [ahead, above] = if i == 0 { ["0".to_string(), "temp.lex_zc".to_string()] } else { [self.own(&format!("a{}", i - 1)), self.own(&format!("c{}", i - 1))] };
            // Por el lado más corto, aunque hayas dado varias vueltas en el sitio.
            out.push(format!("{turn} = {ahead} + (math.mod({turn} - temp.lex_zw - {ahead} + 900, 360) - 180) * (1 - temp.lex_zd);"));
            out.push(format!("{climb} = {climb} + ({above} - {climb}) * temp.lex_zd;"));
        }
        out
    }
    /// Lo que gira un tramo respecto al de delante: arriba o abajo, y a los lados.
    pub fn link(&self, i: usize) -> [M; 2] {
        let of = |name: &str| {
            let me = var(&format!("{}{name}{i}", self.tag));
            if i == 0 { me } else { me - var(&format!("{}{name}{}", self.tag, i - 1)) }
        };
        [of("c") * -1.0, of("a")]
    }
    /// Hasta dónde llega ahora, de 0 a 1.
    pub fn run(&self) -> M {
        var(&format!("{}r", self.tag))
    }
    /// Lo que se corre un dibujo que se repite cada tantos tramos para quedarse quieto en el
    /// mundo mientras tú avanzas, en vueltas.
    pub fn stays(&self, every: u32) -> M {
        debug_assert!(TURN % every == 0);
        1.0 - rest(var(&format!("{}d", self.tag)) * (1.0 / every as f32), 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::molang::{Names, Script, Values};

    /// Anda por ahí y dice dónde acaba cada tramo respecto a ti, en unidades: a los lados,
    /// arriba y atrás.
    fn walk(plan: &[(f32, f32, f32, f32)]) -> (Vec<[f32; 3]>, f32) {
        let (mut names, mut values) = (Names::default(), Values::default());
        Script::new(&TRAIL.start(), &mut names).unwrap().run(&mut values);
        let lines: Vec<Script> = TRAIL.each_frame().iter().map(|l| Script::new(l, &mut names).unwrap()).collect();
        let (mut yaw, mut now) = (0.0, 5.0);
        for &(seconds, speed, up, turn) in plan {
            for _ in 0..(seconds * 60.0) as usize {
                (yaw, now) = (yaw + turn / 60.0, now + 1.0 / 60.0);
                for (n, v) in [("query.life_time", now), ("query.body_y_rotation", (yaw + 180.0f32).rem_euclid(360.0) - 180.0), ("query.ground_speed", speed), ("query.vertical_speed", up), ("variable.lex_dt", 1.0 / 60.0)] {
                    values.set(names.place(n), v);
                }
                for l in &lines {
                    l.run(&mut values);
                }
            }
        }
        let of = |name: &str, names: &mut Names| values.get(names.place(&format!("variable.lex_zt{name}"))).unwrap();
        let mut at = [0.0f32; 3];
        let all = (0..TRAIL.links)
            .map(|i| {
                let (a, c) = (of(&format!("a{i}"), &mut names).to_radians(), of(&format!("c{i}"), &mut names).to_radians());
                at = [at[0] + a.sin() * c.cos() * TRAIL.step, at[1] - c.sin() * TRAIL.step, at[2] + a.cos() * c.cos() * TRAIL.step];
                at
            })
            .collect();
        (all, of("r", &mut names))
    }

    #[test]
    fn it_stays_where_you_were() {
        // Todo recto: queda detrás, entera.
        let (line, run) = walk(&[(2.0, 5.6, 0.0, 0.0)]);
        assert!(run > 0.99 && line[13][0].abs() < 0.1 && (line[13][2] - 70.0).abs() < 0.5, "{run} {line:?}");
        // Después de doblar a la derecha, lo de antes queda a tu derecha.
        let (line, _) = walk(&[(2.0, 5.6, 0.0, 0.0), (0.25, 5.6, 0.0, 360.0), (0.1, 5.6, 0.0, 0.0)]);
        assert!(line[13][0] < -25.0, "{line:?}");
        // Dar vueltas parado no la mueve de su sitio, y se recoge.
        let (line, run) = walk(&[(2.0, 5.6, 0.0, 0.0), (2.0, 0.0, 0.0, 360.0)]);
        assert!(run < 0.01 && line[13][0].abs() < 1.0 && line[13][2] > 69.0, "{run} {line:?}");
        // En lo alto de un salto, lo de antes queda más abajo.
        let (line, _) = walk(&[(2.0, 5.6, 0.0, 0.0), (0.3, 5.6, 7.0, 0.0)]);
        assert!(line[13][1] < -12.0, "{line:?}");
    }
}
