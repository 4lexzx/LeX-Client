//! Las que están vivas, o lo estuvieron.

use super::*;
use crate::craft::*;

/// Hueso viejo y fuego de almas.
const OLD: Ramp = Ramp([0x17130F, 0x3B3227, 0x6B5C45, 0x9C8A68, 0xCDBB93, 0xF6ECCD]);
const SOUL: Ramp = Ramp([0x06363F, 0x0A6A74, 0x12A9AE, 0x45E6DA, 0xA9FFF3, 0xF4FFFD]);

// --- calaveras ---

/// La calavera, mirando a −Z y centrada en el origen. La mandíbula va aparte.
fn skull(b: &mut Bone, tag: u32) {
    let shade = |seed: u32| Shade::new(OLD).base(0.62).edge(0.2).noise(0.09).seed(seed + tag);
    let plain = shade(3).paint();
    // El cráneo, con las cuencas hundidas y una grieta.
    let head = shade(5).with(move |t, s| {
        let [x, y, _] = s.at;
        if s.face == Face::North {
            let e = [x.abs() - 1.28, y - 0.05];
            if e[0].abs() < 0.82 && e[1].abs() < 0.86 && e[0] + e[1] > -1.35 {
                return rgb(if e[1] > 0.5 { 0x050608 } else { 0x0B1014 });
            }
            if x.abs() < 0.42 - (y + 0.85) * 0.5 && (-1.5..-0.8).contains(&y) {
                return rgb(0x0B0A0B);
            }
        }
        let crack = (x - 0.9 + ((y * 3.1).sin() * 0.35)).abs() < 0.14 && y > 1.1;
        if crack && s.face != Face::South { return OLD.at(0.1); }
        OLD.at(t + (y - 0.6) * 0.05)
    });
    b.block([0.0, 0.75, 0.35], [5.2, 4.3, 5.2], &head);
    b.block([0.0, 2.95, 0.4], [4.0, 0.7, 4.0], &plain);
    b.block([0.0, 1.0, 3.05], [4.0, 3.0, 0.6], &plain);
    // Cejas: le ponen mala cara.
    for k in [1.0, -1.0] {
        b.block([1.35 * k, 1.15, -2.4], [2.2, 0.6, 0.7], &plain).spun([1.35 * k, 1.15, -2.4], [0.0, 0.0, k * 16.0]);
        b.block([2.05 * k, -1.35, -1.55], [1.0, 1.1, 1.7], &plain);
    }
    // Dientes de arriba.
    let teeth = shade(9).with(|t, s| {
        let gap = s.face.side() && s.at[1] < -2.05 && ((s.at[0] + s.at[2]) * 2.0).rem_euclid(2.0) < 0.5;
        if gap { rgb(0x0E0B0A) } else { OLD.at(t + if s.at[1] < -2.05 { 0.24 } else { 0.0 }) }
    });
    b.block([0.0, -1.95, -0.95], [3.3, 1.5, 2.9], &teeth);
    // Lo que queda dentro.
    let eye = brush(|s| if (s.x + s.y) % 3 == 0 { SOUL.glow(0.99) } else { SOUL.glow(0.75) });
    for k in [1.0, -1.0] {
        b.block([1.25 * k, 0.0, -2.32], [0.75, 0.75, 0.12], &eye);
    }
}
fn jaw(b: &mut Bone) {
    let bone = Shade::new(OLD).base(0.56).edge(0.2).noise(0.09).seed(21).with(|t, s| {
        let tooth = s.at[1] > -2.95;
        let gap = s.face.side() && tooth && ((s.at[0] + s.at[2]) * 2.0 + 1.0).rem_euclid(2.0) < 0.5;
        if gap { rgb(0x0E0B0A) } else { OLD.at(t + if tooth { 0.26 } else { 0.0 }) }
    });
    b.block([0.0, -3.15, -0.95], [2.9, 1.0, 2.7], &bone);
    for k in [1.0, -1.0] {
        b.block([1.5 * k, -2.35, 1.0], [0.5, 1.9, 1.3], &bone);
    }
}

/// Calaveras: cinco dan vueltas mirando hacia fuera. Cada cierto tiempo se
/// paran, se abren y gritan. Corriendo te persiguen en dos filas, castañeteando.
pub fn skulls() -> Model {
    let scream = own(1);
    let mut m = around(4.4, vec![(1, arc(&go(), 0.04, 0.2, 0.78, 0.98)), turning(0, [38.0, 80.0, 150.0, 74.0, 50.0], &scream * -34.0)]);
    for i in 0..5usize {
        let (f, g) = (i as f32, i % 3);
        let a = own(0) + f * 72.0;
        let bob = drift(74.0, f * 77.0);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let tall = [8.5, 20.0, 29.0, 14.0, 24.5][i];
        let at = spot(
            g,
            [
                ring(&a, 13.2 + &bob * 0.9 + &scream * 3.2, tall + drift(61.0, f * 50.0 + 20.0) * 1.7),
                p!(k * (5.6 + f * 1.1) + drift(150.0, f * 60.0) * 1.3, 21.0 - f * 3.2 + drift(170.0, f * 90.0) * 1.2, 8.0 + f * 3.6),
                ring(&a, 12.0 + burst() * 7.0, 11.0 + f * 4.6 + falling() * 6.0),
                ring(&a, 9.6, 3.6 + abs(sin(life() * 160.0 + f * 72.0)) * 1.2),
                p!(k * 6.2 + drift(120.0, f * 40.0) * 0.9, 27.0 - f * 4.0 + drift(150.0, f * 70.0) * 1.4, 1.6 + drift(105.0, f * 70.0) * 1.1),
            ],
        );
        let yaw = face(g, [outward(&a), ahead(), outward(&a), outward(&a), ahead()]);
        let pitch = form(g, [&bob * 6.0 - &scream * 14.0, 6.0 + &bob * 5.0, var("f") * 1.2 - 8.0, M::N(-6.0), M::N(-90.0)]);
        let roll = &bob * 7.0 + &scream * sin(life() * 2300.0 + f * 90.0) * 3.5;
        let size = by(g, [1.0, 0.86, 1.0, 0.8, 0.54]) + &scream * now() * 0.2 + burst() * 0.12;
        let head = format!("auCraneo{i}");
        skull(piece(&mut m, &head, at, [pitch, yaw, roll], size), i as u32);
        // Castañetea al correr, y de par en par al gritar o al saltar.
        let open = 3.0 + abs(sin(life() * 47.0 + f * 40.0)) * 5.0 + share(1, g) * abs(sin(life() * 1150.0 + f * 77.0)) * 17.0 + &scream * now() * (36.0 + sin(life() * 2500.0) * 4.0) + burst() * 34.0;
        jaw(m.bone(&format!("auMandibula{i}"), &head, [0.0, -1.7, 1.6]).rotates(open, "", ""));
        // El fuego que las lleva: tumbado por el aire.
        let base = [0.0, 2.2, 0.6];
        let b = m.bone(&format!("auLlama{i}"), &head, base);
        b.rotates(by(g, [-10.0, -74.0, 0.0, -8.0, -80.0]) + sin(life() * 210.0 + f * 60.0) * 5.0, "", sin(life() * 170.0 + f * 50.0) * 6.0);
        b.scales(0.92 + sin(life() * 330.0 + f * 80.0) * 0.08 + &scream * now() * 0.4 + burst() * 0.3);
        card(b, [0.0, base[1] + 3.4, base[2]], 6.0, 7.0, &flame(0, base, 6.0, 7.0, SOUL, 3 + i as u32 % 2));
        side_card(b, [0.0, base[1] + 3.4, base[2]], 6.0, 7.0, &flame(2, base, 6.0, 7.0, SOUL, 8 + i as u32 % 2));
    }
    m
}

// --- murciélagos ---

const FUR: Ramp = Ramp([0x07060B, 0x120E1A, 0x1F182C, 0x302543, 0x4B3A66, 0x7A629C]);

fn bat_wing(b: &mut Bone, k: f32, at: V3) {
    let plane = Plane { at, side: k };
    let ends: [P2; 4] = [[5.2, 0.3], [4.1, -2.0], [2.3, -2.1], [0.5, -1.5]];
    let wrist: P2 = [2.0, 1.55];
    let mut shape: Vec<P2> = vec![[0.0, 0.5], wrist, [3.6, 1.35]];
    for (i, e) in ends.iter().enumerate() {
        shape.push(*e);
        if let Some(next) = ends.get(i + 1) {
            shape.extend(sag(*e, *next, wrist, 0.42, 5).into_iter().skip(1).take(4));
        }
    }
    shape.push([0.0, -0.7]);
    plane.sheet(b, [0.0, -2.25], [5.25, 1.75], 0.0, move |p, _| {
        if !inside(&shape, p) {
            return CLEAR;
        }
        let bone = near(&[[0.0, 0.4], wrist, [3.6, 1.35], ends[0]], p).0.min(near(&[wrist, ends[1]], p).0).min(near(&[wrist, ends[2]], p).0);
        let far = len(p) / 5.2;
        if bone < 0.17 { FUR.at(0.86 - far * 0.1) } else { mix(rgb(0x2A0F2E), rgb(0x8E1B3C), (far * 1.1 - 0.12).clamp(0.0, 1.0) * if bone < 0.4 { 0.6 } else { 1.0 }) }
    });
}

/// Murciélagos: un enjambre que no para. Cada cierto tiempo se cierran en un
/// torbellino y estallan hacia fuera; al agacharte se cuelgan boca abajo, al
/// saltar te llevan en volandas y corriendo van en punta de flecha.
pub fn bats() -> Model {
    let (swarm, boom) = (own(2), own(3));
    let mut m = around(4.0, vec![
        (2, arc(&go(), 0.02, 0.3, 0.52, 0.64)),
        (3, arc(&go(), 0.56, 0.68, 0.74, 1.0)),
        turning(0, [66.0, 120.0, 200.0, 0.0, 60.0], &swarm * 420.0),
        turning(1, [82.0, 130.0, 230.0, 0.0, 60.0], &swarm * 520.0),
    ]);
    for i in 0..12usize {
        let (f, g) = (i as f32, i % 3);
        let (k, j) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2) as f32);
        let way = if i % 3 == 0 { -1.0 } else { 1.0 };
        let a = own(i % 2) * way + f * 97.0;
        let far = (9.0 + (i * 5 % 12) as f32 * 0.68 + sin(life() * (90.0 + f * 7.0) + f * 50.0) * 1.8) * (1.0 - &swarm * 0.42 + &boom * 0.75);
        let tall = 4.0 + (i * 7 % 12) as f32 * 2.6;
        let flutter = sin(life() * (300.0 + f * 13.0) + f * 80.0);
        let hang = f * 30.0;
        let at = spot(
            g,
            [
                ring(&a, far, tall + &flutter * 1.5),
                p!(k * (4.6 + j * 2.5) + &flutter * 0.6, 24.5 - j * 1.9 + sin(life() * 260.0 + f * 70.0) * 1.3, 5.0 + j * 3.4),
                p!(k * (3.4 + j * 1.75), 31.0 + (i / 2 % 2) as f32 * 3.6 + &flutter * 0.8 + burst() * 3.0, (i / 2 % 3) as f32 * 2.2 - 0.6),
                p!(hang.to_radians().cos() * (9.6 + (i % 2) as f32 * 1.8), 25.5 + (i % 2) as f32 * 1.6 + sin(life() * 110.0 + f * 50.0) * 0.5, hang.to_radians().sin() * (9.6 + (i % 2) as f32 * 1.8)),
                p!(k * (5.6 + (i / 2 % 2) as f32 * 1.0), 29.0 - j * 3.9, 1.0 + &flutter * 0.5),
            ],
        );
        let yaw = face(g, [along(&a, way), ahead(), ahead(), [M::N(-hang.to_radians().cos()), M::N(-hang.to_radians().sin())], ahead()]);
        let pitch = form(g, [sin(life() * 131.0 + f * 60.0) * 12.0, M::N(10.0), M::N(-14.0), sin(life() * 85.0 + f * 40.0) * 9.0, M::N(-90.0)]);
        // Boca abajo.
        let roll = form(g, [&flutter * 14.0, &flutter * 9.0, &flutter * 6.0, M::N(180.0), M::N(0.0)]);
        let size = by(g, [1.0, 0.92, 1.0, 1.05, 0.62]);
        let name = format!("auMurcielago{i}");
        let b = piece(&mut m, &name, at, [pitch, yaw, roll], size);
        let fur = Shade::new(FUR).base(0.5).edge(0.22).noise(0.26).seed(i as u32 % 3).paint();
        let head = Shade::new(FUR).base(0.56).edge(0.2).noise(0.2).seed(4).with(|t, s| {
            let eye = s.face == Face::North && (s.at[0].abs() - 0.42).abs() < 0.2 && (s.at[1] - 1.05).abs() < 0.2;
            if eye { lit(0xFF3148) } else { FUR.at(t) }
        });
        b.block([0.0, 0.0, 0.1], [1.5, 1.9, 1.4], &fur);
        b.block([0.0, 1.05, -0.55], [1.55, 1.3, 1.3], &head);
        for e in [1.0, -1.0] {
            b.block([0.5 * e, 1.95, -0.5], [0.5, 0.9, 0.3], &fur).spun([0.5 * e, 1.6, -0.5], [0.0, 0.0, e * 14.0]);
        }
        let beat = sin(life() * (1060.0 + (i * 5 % 7) as f32 * 45.0) + f * 100.0);
        for side in [1.0, -1.0] {
            let at = [0.7 * side, 0.5, 0.2];
            let flap = form(g, [12.0 + &beat * 50.0, 16.0 + &beat * 46.0, 14.0 + &beat * 58.0, -74.0 + sin(life() * 60.0 + f * 33.0) * 4.0, -48.0 + &beat * 12.0]);
            let b = m.bone(&format!("auAla{i}{}", if side > 0.0 { "I" } else { "D" }), &name, at);
            b.rotates("", form(g, [M::N(0.0), M::N(12.0), M::N(0.0), M::N(48.0), M::N(30.0)]) * -side, flap * -side);
            bat_wing(b, side, at);
        }
    }
    m
}

// --- dragones ---

/// Una fila de trozos que se siguen: el primero lleva la postura; los demás giran
/// sobre el de delante lo que digan `side` y `up`.
pub(super) struct Trail<'a> {
    pub name: String,
    pub n: usize,
    /// Cuánto mide cada trozo.
    pub long: f32,
    pub side: &'a dyn Fn(usize) -> M,
    pub up: &'a dyn Fn(usize) -> M,
}
impl Trail<'_> {
    fn on(&self, m: &mut Model, at: P, turn: P, size: M, draw: impl FnMut(usize, &mut Bone)) {
        let [x, y, z] = at;
        self.free(m, [x * SNUG, y, z * SNUG], turn, size * SNUG, draw);
    }
    /// Tal cual se dice, sin ceñirse.
    pub fn free(&self, m: &mut Model, at: P, turn: P, size: M, mut draw: impl FnMut(usize, &mut Bone)) {
        let head = format!("{}0", self.name);
        draw(0, placed(m, &head, at, turn, size));
        for j in 1..self.n {
            let b = m.bone(&format!("{}{j}", self.name), &format!("{}{}", self.name, j - 1), [0.0, 0.0, self.long * j as f32]);
            b.rotates((self.up)(j), (self.side)(j), "");
            draw(j, b);
        }
    }
}

#[derive(Clone, Copy)]
struct Wyrm {
    body: Ramp,
    belly: Ramp,
    crest: Ramp,
    eye: u32,
}
const WYRMS: [Wyrm; 4] = [
    Wyrm { body: Ramp([0x2E0406, 0x5C0A0B, 0x8E1511, 0xBE2A18, 0xE8502A, 0xFF9060]), belly: GOLD, crest: FIRE, eye: 0xFFE05A },
    Wyrm { body: Ramp([0x0B2350, 0x123B7E, 0x1E5CB0, 0x3583DA, 0x66B2F4, 0xB5E2FF]), belly: WHITE, crest: ICE, eye: 0xFFFFFF },
    Wyrm { body: Ramp([0x05210F, 0x0B3B1B, 0x125C28, 0x1F8238, 0x43B154, 0x92E58C]), belly: CREAM, crest: TOXIC, eye: 0xF6FF6A },
    Wyrm { body: Ramp([0x08050F, 0x130C22, 0x20153A, 0x332157, 0x523785, 0x8A66C4]), belly: VIOLET, crest: Ramp([0x4A0B6B, 0x7A17AB, 0xAE33E0, 0xD765FF, 0xF0AEFF, 0xFFFFFF]), eye: 0xFF7BFF },
];

fn wyrm(j: usize, n: usize, long: f32, w: &Wyrm, b: &mut Bone) {
    let scale = |seed: u32| {
        let r = w.body;
        Shade::new(r).base(0.52).edge(0.2).noise(0.1).seed(seed).with(move |t, s| {
            let row = s.y.div_euclid(2);
            let x = (s.x + (row % 2) * 2).rem_euclid(4);
            r.at(t + match (x, s.y.rem_euclid(2)) { (0, _) => -0.14, (1, 0) => 0.16, _ => 0.0 })
        })
    };
    let belly = Shade::new(w.belly).base(0.6).edge(0.1).noise(0.08).paint();
    let crest = { let r = w.crest; brush(move |s| { let v = s.uv()[1]; r.glow(0.98 - v * 0.75) }) };
    let z = long * j as f32;
    if j == 0 {
        // Cabeza: hocico, cuernos hacia atrás, bigotes y fauces entreabiertas.
        b.block([0.0, 0.25, -0.9], [2.5, 1.9, 2.5], &scale(3));
        b.block([0.0, 0.0, -2.8], [1.7, 1.15, 1.8], &scale(5));
        b.block([0.0, -0.85, -2.3], [1.5, 0.45, 2.2], &belly).spun([0.0, -0.7, -1.0], [16.0, 0.0, 0.0]);
        b.block([0.0, 0.2, 1.3], [1.9, 1.7, 2.6], &scale(7));
        let horn = Shade::new(w.belly).base(0.7).edge(0.2).noise(0.05).paint();
        let eye = { let c = w.eye; brush(move |_| lit(c)) };
        for k in [1.0, -1.0] {
            b.block([1.18 * k, 0.55, -1.65], [0.35, 0.5, 0.75], &eye);
            b.block([0.75 * k, 1.35, 0.2], [0.42, 0.42, 2.6], &horn).spun([0.75 * k, 1.1, -0.9], [28.0, k * 10.0, 0.0]);
            b.block([0.45 * k, 0.68, -3.3], [0.45, 0.35, 0.5], &scale(9));
            b.block([1.35 * k, -0.2, -0.2], [0.5, 0.9, 1.3], &crest).spun([1.2 * k, -0.2, -0.6], [0.0, k * -34.0, 0.0]);
            // Bigotes.
            b.block([1.1 * k, -0.2, -1.9], [0.16, 0.16, 3.4], &crest).spun([0.8 * k, -0.2, -3.4], [0.0, k * -30.0, 0.0]);
        }
        return;
    }
    let t = j as f32 / (n - 1) as f32;
    // Fina en el cuello, gorda en medio y acaba en punta.
    let thick = 1.55 + (t * 3.0).sin().max(0.0) * 0.55 - t * 1.0;
    b.block([0.0, 0.0, z + long / 2.0], [thick, thick, long * 1.16], &scale(j as u32 % 3));
    b.block([0.0, -thick / 2.0 + 0.1, z + long / 2.0], [thick * 0.66, 0.3, long * 1.05], &belly);
    let fin = 1.5 - t * 0.6;
    b.block([0.0, thick / 2.0 + fin * 0.3, z + long * 0.5], [0.24, fin, fin], &crest).spun([0.0, thick / 2.0, z + long * 0.5], [45.0, 0.0, 0.0]);
    if j == 2 || j == 6 {
        for k in [1.0, -1.0] {
            b.block([k * (thick / 2.0 + 0.25), -thick / 2.0 - 0.35, z + 1.1], [0.5, 1.3, 0.5], &scale(1)).spun([k * thick / 2.0, -thick / 2.0, z + 1.0], [-38.0, 0.0, k * 16.0]);
            b.block([k * (thick / 2.0 + 0.35), -thick / 2.0 - 0.85, z + 1.7], [0.75, 0.3, 0.8], &belly);
        }
    }
    if j == n - 1 {
        // El penacho de la cola.
        b.block([0.0, 0.0, z + long + 0.9], [0.24, 2.3, 2.3], &crest).spun([0.0, 0.0, z + long + 0.9], [45.0, 0.0, 0.0]);
    }
}

/// Cuatro dragones: cada uno en su órbita, inclinada para un lado, nadando por
/// el aire. Cada cierto tiempo se juntan en una corona sobre tu cabeza. Al
/// agacharte se enroscan a tus pies, mordiéndose la cola.
pub fn dragons() -> Model {
    let crown = own(1);
    let mut m = around(5.4, vec![
        (1, arc(&go(), 0.03, 0.22, 0.78, 0.97)),
        turning(0, [58.0, 60.0, 130.0, 92.0, 60.0], &crown * 120.0),
        (2, rest(own(2) + var("dt") * (230.0 + var("v") * 260.0 + share(4, 0) * 200.0), 3600.0)),
    ]);
    const N: usize = 9;
    const LONG: f32 = 2.45;
    // Grados de una pieza a otra para dar la vuelta con ese radio.
    let bend = |r: f32| (LONG / r).to_degrees();
    for (i, w) in WYRMS.iter().enumerate() {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let row = (i / 2) as f32;
        // Dos en cada sentido.
        let way = k;
        let a = own(0) * way + f * 90.0;
        let tilt = &a * 1.0 + f * 130.0;
        let high = [10.0, 24.0, 16.5, 30.0][i];
        let (far, near) = (12.6 + f * 0.5, 8.8);
        let up = |j: f32| cos(&a - way * (j * bend(far)) + f * 130.0);
        let flat = own(0) * way + f * 90.0;
        let c = &crown * now();
        let at = spot(
            g,
            [
                [cos(&a) * (far - &c * 3.6), high + sin(&tilt) * 5.0 * (1.0 - &c) + &c * (37.0 + f * 1.3 - high), sin(&a) * (far - &c * 3.6)],
                p!(k * (7.0 + row * 4.4), 22.0 - row * 9.0 + sin(own(2) + f * 90.0) * 1.6, -6.0 + row * 4.0),
                ring(&a, 11.0 + burst() * 5.0, 30.0 - f * 5.0 + burst() * 5.0),
                ring(&flat, near, 1.6 + f * 2.3),
                p!(k * 5.9, 30.0 - row * 2.0, 3.0 - row * 5.4),
            ],
        );
        let yaw = face(g, [along(&a, way), ahead(), along(&a, way), along(&flat, way), ahead()]);
        let climb = up(0.0) * (-24.0 * way) * (1.0 - &c);
        let pitch = form(g, [climb, sin(own(2) + f * 90.0 + 60.0) * 8.0, M::N(-30.0), M::N(0.0), M::N(-90.0)]);
        let roll = form(g, [M::N(way * 14.0), M::N(0.0), M::N(way * 20.0), M::N(way * 10.0), M::N(0.0)]);
        let size = by(g, [1.0, 0.95, 1.0, 0.92, 0.6]);
        let swim = move |j: usize, amp: f32| sin(own(2) - j as f32 * 52.0 + f * 90.0) * amp;
        let side = |j: usize| form(g, [bend(far) * way + &crown * now() * (bend(9.0) - bend(12.6)) * way + swim(j, 3.0), swim(j, 15.0), bend(11.0) * way + swim(j, 5.0), M::N(bend(near) * way), swim(j, 12.0)]);
        let up = |j: usize| form(g, [swim(j, 6.5), sin(own(2) - j as f32 * 44.0 + f * 50.0) * 6.0, swim(j, 7.0), swim(j, 1.5), M::N(0.0)]);
        Trail { name: format!("auSierpe{i}_"), n: N, long: LONG, side: &side, up: &up }.on(&mut m, at, [pitch, yaw, roll], size, |j, b| wyrm(j, N, LONG, w, b));
    }
    m
}

// --- espadas ---

const GHOST: Ramp = Ramp([0x12324E, 0x1F5B86, 0x3F93C4, 0x7CCBF0, 0xC2F0FF, 0xFFFFFF]);

/// Una espada de punta hacia abajo; la empuñadura queda en el origen.
fn sword(b: &mut Bone, seed: u32) {
    let blade = brush(move |s| {
        let (x, y) = (s.at[0].abs(), -s.at[1]);
        // La hoja se estrecha, acaba en punta y lleva una vena de runas.
        let half = if y > 12.2 { (14.6 - y) * 0.45 } else { 1.12 - (y - 1.6).max(0.0) * 0.02 };
        if x > half { return CLEAR; }
        if x > half - 0.36 { return GHOST.glow(0.97); }
        if x < 0.2 { return if ((y * 1.7) as i32 + seed as i32) % 3 == 0 { lit(0xFFFFFF) } else { GHOST.glow(0.42) }; }
        GHOST.glow(0.62 - (y - 7.0) * 0.022 + (cloud(s.at[0] * 2.0, y * 0.8, seed) - 0.5) * 0.3)
    });
    b.cube([-1.2, -14.8, -0.16], [2.4, 13.4, 0.32], &blade).only(&[Face::North, Face::South]);
    b.cube([-1.2, -14.8, -0.02], [2.4, 13.4, 0.04], &blade).only(&[Face::North, Face::South]);
    let hilt = brush(|s| GHOST.glow(0.62 + bevel(s, 0.3)));
    let grip = brush(|s| if s.y % 3 == 0 { GHOST.glow(0.2) } else { GHOST.glow(0.38) });
    b.block([0.0, -1.2, 0.0], [4.6, 0.8, 0.9], &hilt);
    for k in [1.0, -1.0] {
        b.block([2.35 * k, -1.55, 0.0], [0.8, 1.3, 0.9], &hilt);
    }
    b.block([0.0, 0.5, 0.0], [0.72, 2.7, 0.72], &grip);
    b.block([0.0, 2.1, 0.0], [1.15, 1.0, 1.0], &hilt);
}

/// Espadas espectrales: ocho, de punta hacia abajo, dando vueltas. Cada cierto
/// tiempo se levantan, apuntan hacia fuera y dan una estocada. Agachado se
/// clavan en el suelo como una valla; corriendo van contigo de punta, y cuando
/// pegas, pegan contigo.
pub fn blades() -> Model {
    let aim = own(1);
    let c = go();
    let mut m = around(4.4, vec![
        (1, arc(&c, 0.03, 0.24, 0.76, 0.96)),
        (2, max(arc(&c, 0.36, 0.41, 0.43, 0.54), arc(&c, 0.58, 0.63, 0.65, 0.76)) * now()),
        turning(0, [40.0, 60.0, 260.0, 14.0, 90.0], &aim * now() * -20.0 + var("ms") * arc(&c, 0.76, 0.86, 0.9, 1.0) * 300.0),
    ]);
    for i in 0..8usize {
        let (f, g) = (i as f32, i % 3);
        let k = if i % 2 == 0 { 1.0 } else { -1.0 };
        let j = (i / 2) as f32;
        let a = own(0) + f * 45.0;
        let bob = sin(life() * 120.0 + f * 135.0);
        let up = &aim * now();
        let jab = var("t") * now_not(&up);
        let at = spot(
            g,
            [
                ring(&a, 12.6 + own(2) * 9.0 - &up * 3.4, 23.0 + &bob * 1.3 - &up * 4.0 + (i % 2) as f32 * &up * 7.0),
                p!(k * (7.2 + j * 1.9), 25.0 - j * 4.2 + &bob * 0.85, 7.0 + j * 2.8 - &jab * 9.0),
                p!(k * (4.6 + j * 0.9), 23.0 - j * 2.6 + burst() * 2.0, 5.0 + j * 0.8),
                ring(&a, 9.8, 12.8),
                p!(k * (5.4 + (i / 2 % 2) as f32 * 1.3), 20.0 + j * 1.6 + &bob * 1.6, 2.5 - (i / 2 % 2) as f32 * 4.0),
            ],
        );
        let yaw = face(g, [outward(&a), ahead(), ahead(), outward(&a), ahead()]);
        // Punta abajo; hacia fuera (la punta sube por delante: −90); hacia delante.
        let pitch = form(g, [&bob * 3.0 - 6.0 - &up * 84.0 - &jab * 30.0, M::N(-84.0), M::N(6.0), M::N(4.0), M::N(180.0)]);
        // En el aire se abren detrás, como alas.
        let roll = form(g, [&bob * 3.0, M::N(0.0), k * (-128.0 + j * 27.0 + &bob * 4.0 - falling() * 14.0), M::N(0.0), &bob * 5.0]);
        let size = by(g, [0.92, 0.86, 1.0, 0.95, 0.56]);
        sword(piece(&mut m, &format!("auEspada{i}"), at, [pitch, yaw, roll], size), i as u32);
    }
    m
}
/// Lo que queda libre de otra cosa.
fn now_not(x: &M) -> M {
    1.0 - x
}
