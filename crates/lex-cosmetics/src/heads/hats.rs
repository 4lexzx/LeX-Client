//! Sombreros.

use super::*;
use crate::craft::near;

/// Fieltro negro, con los cantos claros para que se vea sobre lo oscuro.
const FELT: Ramp = Ramp([0x0B0B0F, 0x15151B, 0x212129, 0x30303B, 0x484858, 0x727288]);
const WITCH: Ramp = Ramp([0x0B0812, 0x150F22, 0x211835, 0x30234B, 0x46356A, 0x6D569C]);
const CRIMSON: Ramp = Ramp([0x2A0408, 0x4A0810, 0x74101B, 0xA31C27, 0xCF3A3C, 0xF47A6C]);

/// Una franja de color con el borde claro arriba y oscuro abajo.
fn band(r: Ramp, base: f32) -> crate::model::Paint {
    brush(move |s| r.at(base + daylight(s.face) + if s.y == 0 { 0.2 } else if s.y == s.h - 1 { -0.2 } else { (chance(s.x / 2, s.y, 4) - 0.5) * 0.14 }))
}

/// Pirata: ala vuelta con galón de oro, calavera, tibias y pluma. La calavera se
/// echa a reír.
pub fn pirate() -> Model {
    let mut m = base("head-pirate", 4.6);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.14, 0.86, 0.97) * C.now()));
    // La carcajada: seis golpes de mandíbula.
    m.before.push(C.set(1, max(sin((&c - 0.14) * 3000.0), 0.0) * own(0)));
    m.before.extend(C.hang(QUILL, [own(1) * -16.0, M::N(0.0)]));
    loosely(&mut m, 1.0, [own(1) * -7.0, M::N(0.0), M::N(0.0)], own(1) * 0.8);
    let cloth = felt(FELT, 0.42, 3);
    let b = of(&mut m, "lexCabeza");
    b.cube([-5.15, 30.9, -5.15], [10.3, 3.4, 10.3], &cloth).cube([-4.5, 34.3, -4.5], [9.0, 1.3, 9.0], &cloth).cube([-3.2, 35.6, -3.2], [6.4, 0.7, 6.4], &cloth);
    // `s`: lo lejos que está del centro, siguiendo el ala.
    let brim = |s: f32, y: f32, tall: f32| -> Rgba {
        let t = ((s - 3.4) / 8.3).max(0.0);
        let top = (7.4 - s.min(3.4).powi(2) * 0.07 - 3.9 * t * (2.0 - t) + t * t * t * 0.9) * tall;
        if y < t * t * 1.2 || y > top {
            CLEAR
        } else if top - y < 0.5 {
            OLDGOLD.at(0.7 + (chance((s * 2.0) as i32, 1, 8) - 0.5) * 0.35)
        } else if top - y < 0.8 {
            OLDGOLD.at(0.26)
        } else {
            felt_at(FELT, 0.4 + y / 7.0 * 0.16, s, y, 5)
        }
    };
    for (front, tall) in [(-1.0, 1.0), (1.0, 0.84)] {
        panel(b, [[-3.4, front * 6.0], [3.4, front * 6.0]], 30.9, 5.0, [0.0, 7.75], 0.6, GRAIN, move |[u, y], _| brim((u - 3.4).abs(), y, tall));
        for k in [1.0, -1.0] {
            panel(b, [[k * 3.4, front * 6.0], [k * 9.3, front * 0.15]], 30.9, 5.0, [0.0, 7.75], 0.6, GRAIN, move |[u, y], _| brim(3.4 + u, y, tall));
        }
    }
    // Las tibias, que dan una vuelta con la risa.
    let old = solid(BONE, 0.6, 6);
    let center = [0.0, 33.9, -6.95];
    let b = m.bone("lexTibias", "lexCabeza", center);
    b.rotates("", "", keys(&c, &[(0.3, 0.0), (0.62, 360.0)]) + sin(life() * 60.0) * 1.5);
    for k in [1.0, -1.0] {
        let end = |t: f32| plus(center, [t * 3.7 * k, t * 2.1, 0.0]);
        beam(b, end(-1.0), end(1.0), BACK, [0.75, 0.5], 0.0, &old);
        for t in [-1.0, 1.0] {
            for o in [-0.42, 0.42] {
                b.block(plus(end(t), [o * -k * 0.6 + t * k * 0.25, o + t * 0.1, 0.0]), [0.95, 0.85, 0.7], &old);
            }
        }
    }
    skull(&mut m, "lexCalavera", "lexCabeza", [0.0, 34.6, -7.0], 1.0, 0.5, BONE, [0xFF5A1A, 0xFFE08A]);
    of(&mut m, "lexCalaveraBoca").rotates(own(1) * -24.0, "", "").moves("", own(1) * -0.5, "");
    of(&mut m, "lexCalaveraOjos").scales(grown(own(0) * (1.0 + own(1) * 0.35)));
    of(&mut m, "lexCalavera").rotates(own(1) * 9.0, "", sin(life() * 55.0) * 1.2 + own(0) * sin(life() * 420.0) * 5.0);
    plume(&mut m, "lexPluma", [5.6, 33.4, 1.6], [[-20.0, 0.0, -14.0], [-17.0, 0.0, -3.0]], RED, 2.7);
    m
}

/// Una pluma larga y curva, de cuatro trozos.
fn plume(m: &mut Model, name: &str, at: V3, turns: [V3; 2], r: Ramp, part: f32) {
    let mut parent = "lexCabeza".to_string();
    for i in 0..4 {
        let p = [at[0], at[1] + i as f32 * part, at[2]];
        let [x, z] = C.link(i);
        let me = format!("{name}{i}");
        let b = m.bone(&me, &parent, p).turn(turns[i.min(1)]);
        b.rotates(-x, "", z * -0.6);
        let from = i as f32 * part;
        cutout(b, p, [0.0, 90.0, 0.0], [[-1.75, -0.25], [1.75, part]], 0.0, 0.3, GRAIN, move |[w, y], _| {
            let l = (from + y) / (part * 4.0);
            let wide = if l < 0.06 { 0.2 } else { 1.7 * (l * 4.5).min(1.0).powf(0.6) * (1.0 - l).powf(0.42) };
            // Barbas en diagonal, con alguna rota.
            let barb = ((l * 34.0 + w.abs() * 1.7) as i32, if w > 0.0 { 1 } else { 0 });
            if w.abs() > wide || (w.abs() > wide * 0.55 && chance(barb.0, barb.1, 12) < 0.2) {
                CLEAR
            } else if w.abs() < 0.16 {
                r.at(0.93)
            } else {
                r.at(0.3 + l * 0.36 + if barb.0 % 2 == 0 { 0.1 } else { 0.0 } - w.abs() * 0.1 + if w > 0.0 { 0.12 } else { 0.0 })
            }
        });
        parent = me;
    }
}

/// Vaquero: negro, con el ala vuelta a los lados, balas en la cinta y una res
/// de plata. Saluda, y da una vuelta en el aire.
pub fn cowboy() -> Model {
    let mut m = base("head-cowboy", 4.2);
    let c = C.turn();
    // Cuánto se levanta, cuánto se inclina y la vuelta.
    m.before.push(C.set(0, keys(&c, &[(0.0, 0.0), (0.14, 0.7), (0.4, 0.7), (0.5, 0.25), (0.68, 1.5), (0.86, -0.12), (0.95, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.05, 0.0), (0.18, 1.0), (0.38, 1.0), (0.5, 0.0)]) * C.now()));
    loosely(&mut m, 1.0, [own(1) * 27.0, keys(&c, &[(0.52, 0.0), (0.86, 360.0)]), own(1) * -8.0], own(0) * 2.9);
    let cloth = felt(FELT, 0.44, 9);
    let b = of(&mut m, "lexCabeza");
    b.cube([-5.15, 31.2, -5.4], [10.3, 3.2, 10.8], &cloth).cube([-4.5, 34.4, -4.9], [9.0, 1.5, 9.8], &cloth);
    // La copa, hundida por el medio y pellizcada por delante.
    for k in [1.0, -1.0] {
        b.cube([if k > 0.0 { 1.1 } else { -4.0 }, 35.9, -3.4], [2.9, 1.25, 8.0], &cloth);
        b.cube([if k > 0.0 { 1.1 } else { -3.0 }, 35.9, -4.5], [1.9, 0.75, 1.2], &cloth);
    }
    b.cube([-1.1, 35.9, -3.0], [2.2, 0.35, 7.4], &felt(FELT, 0.2, 2));
    // El ala: plana en medio y vuelta hacia arriba a los lados.
    let brim = |x: f32, z: f32, edge: bool| -> Rgba {
        // Redondeada por delante y por detrás.
        let long = 8.9 - (x.abs() / 8.6).powi(3) * 5.0;
        if z.abs() > long { CLEAR } else if long - z.abs() < 0.5 || edge { FELT.at(0.86) } else { felt_at(FELT, 0.5, x, z, 13) }
    };
    disc(b, [0.0, 31.35, 0.0], 0.0, [[-5.6, -9.0], [5.6, 9.0]], 0.5, GRAIN, move |[x, z], _| brim(x, z, false));
    for k in [1.0, -1.0] {
        let (s, co) = 33f32.to_radians().sin_cos();
        let next = [k * (5.6 + co * 2.0), 31.35 + s * 2.0, 0.0];
        for (at, wide, roll, far) in [([k * 5.6, 31.35, 0.0], 2.0, 33.0, 5.6), (next, 1.75, 66.0, 7.6)] {
            let x = if k > 0.0 { [0.0, wide] } else { [-wide, 0.0] };
            disc(b, at, -k * roll, [[x[0], -9.0], [x[1], 9.0]], 0.5, GRAIN, move |[x, z], _| brim(far + x.abs(), z, far > 7.0 && x.abs() > wide - 0.4));
        }
    }
    // La cinta, con sus balas y sus tachuelas.
    b.cube([-5.3, 31.6, -5.55], [10.6, 1.35, 11.1], &band(LEATHER, 0.42));
    let (brass, lead) = (solid(OLDGOLD, 0.62, 3), solid(COPPER, 0.5, 2));
    for k in [1.0, -1.0] {
        for i in 0..5 {
            let z = -2.7 + i as f32 * 1.35;
            b.block([k * 5.5, 32.1, z], [0.7, 1.3, 0.75], &brass).block([k * 5.5, 33.0, z], [0.5, 0.6, 0.5], &lead);
        }
    }
    // La res: cráneo largo y cuernos abiertos.
    let silver = |t: f32| SILVER.at(t);
    cutout(b, [0.0, 32.5, -5.95], [0.0; 3], [[-3.4, -0.9], [3.4, 2.8]], 0.0, 0.7, GRAIN, move |[x, y], _| {
        let a = x.abs();
        let horn = near(&[[0.8, 1.7], [2.1, 1.75], [3.0, 2.6]], [a, y]);
        let half = if y > 1.0 { 1.05 } else { 0.55 + (y + 0.9) * 0.2 };
        if y < 2.15 && a < half {
            if (0.35..0.85).contains(&a) && (1.0..1.5).contains(&y) { rgb(0x14141A) } else if a < 0.45 && (-0.75..-0.45).contains(&y) { rgb(0x2A2A33) } else { silver(0.6 + y * 0.12 + if x < 0.0 { 0.1 } else { -0.05 }) }
        } else if horn.0 < 0.48 - horn.1 * 0.26 {
            silver(0.62 + horn.1 * 0.35)
        } else {
            CLEAR
        }
    });
    let b = m.bone("lexOjos", "lexCabeza", [0.0, 33.75, -6.3]);
    b.scales(grown(own(1)));
    for k in [1.0, -1.0] {
        b.block([k * 0.62, 33.75, -6.32], [0.5, 0.5, 0.1], &plain(lit(0xFF4A2A)));
    }
    m
}

/// Mago: un cono torcido y remendado que está vivo. Abre los ojos y enseña los
/// dientes.
pub fn wizard() -> Model {
    let mut m = base("head-wizard", 5.0);
    let c = C.turn();
    // Los párpados, con un parpadeo; y la boca, que mastica.
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.13, 1.0), (0.42, 1.0), (0.45, 0.05), (0.49, 1.0), (0.86, 1.0), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(1, arc(&c, 0.16, 0.26, 0.76, 0.86) * C.now()));
    m.before.push(C.set(2, own(1) * abs(sin(&c * 1500.0))));
    let sway = Hang { links: 5, rest: 0.0, run: 17.0, fall: -2.0, swim: 10.0, low: 6.0, force: 80.0, brake: 7.0, quick: 14.0, wave: 0.8, aside: 0.9 };
    m.before.extend(C.hang(sway, [own(2) * -9.0, own(1) * sin(life() * 210.0) * 7.0]));
    loosely(&mut m, 0.9, [own(2) * -4.0, M::N(0.0), own(1) * sin(life() * 210.0) * 3.0], own(2) * 0.6);
    let cloth = |seed: u32| {
        brush(move |s| {
            let [u, v] = skin(s);
            // Remiendos con puntadas.
            let (px, py) = ((u * 0.42 + seed as f32 * 0.7).floor(), (v * 0.5).floor());
            let (fx, fy) = ((u * 0.42 + seed as f32 * 0.7).fract(), (v * 0.5).fract());
            let patch = chance(px as i32, py as i32, 77) > 0.8 && s.face.side() && s.h > 5;
            let stitch = patch && (fx < 0.12 || fy < 0.14) && ((u + v) * 2.0).floor() as i32 % 2 == 0;
            let edge = if s.h > 3 && s.y == 0 { 0.22 } else if s.h > 3 && s.y == s.h - 1 { -0.12 } else { 0.0 };
            if stitch { WITCH.at(0.92) } else { felt_at(WITCH, 0.42 + daylight(s.face) + edge + if patch { 0.13 } else { 0.0 }, u, v, seed) }
        })
    };
    // El ala, blanda: los lados caen y se levantan con el aire.
    let brim = |x: f32, z: f32| -> Rgba {
        let far = x.hypot(z);
        let edge = 9.0 - (chance((z.atan2(x) * 5.0) as i32, 3, 21) * 0.9).floor() * 0.5 - (z.atan2(x) * 7.0).sin().max(0.0) * 0.35;
        if far > edge { CLEAR } else if edge - far < 0.45 { WITCH.at(0.84) } else { felt_at(WITCH, 0.44, x, z, 31) }
    };
    disc(of(&mut m, "lexCabeza"), [0.0, 31.2, 0.0], 0.0, [[-5.0, -9.25], [5.0, 9.25]], 0.55, GRAIN, move |[x, z], _| brim(x, z));
    for (k, side) in SIDES {
        let b = m.bone(&format!("lexAla{side}"), "lexCabeza", [k * 5.0, 31.2, 0.0]).turn([0.0, 0.0, k * 13.0]);
        b.rotates("", "", (clamp(var("f"), -4.0, 16.0) * air() * -2.6 + step(k * 90.0) * go() * 7.0 + sin(life() * 90.0 + k * 40.0) * 2.4 - own(2) * 9.0) * k);
        let x = if k > 0.0 { [0.0, 4.25] } else { [-4.25, 0.0] };
        disc(b, [k * 5.0, 31.2, 0.0], 0.0, [[x[0], -9.25], [x[1], 9.25]], 0.55, GRAIN, move |[x, z], _| brim(5.0 * k + x, z));
    }
    // El cono, a tramos.
    let mut parent = "lexCabeza".to_string();
    let mut y = 31.4;
    for (i, (wide, tall)) in [(10.3, 2.7), (8.4, 2.4), (6.5, 2.3), (4.7, 2.2), (3.0, 2.2), (1.7, 2.4)].into_iter().enumerate() {
        let me = format!("lexCono{i}");
        let b = m.bone(&me, &parent, [0.0, y, 0.0]);
        if i > 0 {
            b.turn([[0.0; 3], [-3.0, 0.0, -3.0], [-9.0, 0.0, -5.0], [-19.0, 0.0, -9.0], [-30.0, 0.0, -12.0], [-22.0, 0.0, -4.0]][i]);
            let [x, z] = C.link(i - 1);
            b.rotates(-x, "", z * -0.7);
        }
        b.cube([-wide / 2.0, y, -wide / 2.0], [wide, tall, wide], &cloth(i as u32 + 3));
        // Un pliegue que monta sobre el tramo siguiente.
        if (1..4).contains(&i) {
            b.cube([-wide / 2.0 - 0.18, y + tall * 0.45, -wide / 2.0 - 0.18], [wide + 0.36, 0.55, wide + 0.36], &felt(WITCH, 0.34, 8));
        }
        y += tall;
        parent = me;
    }
    let b = of(&mut m, "lexCono0");
    b.cube([-5.3, 31.55, -5.3], [10.6, 0.95, 10.6], &band(VIOLET, 0.42));
    // Ojos y boca: rendijas que se abren.
    let glow = Ramp([0x5A1A9E, 0x7D2BD0, 0xA246F5, 0xC77DFF, 0xE6B8FF, 0xFFFFFF]);
    for (k, side) in SIDES {
        let at = [k * 2.05, 35.2, -4.45];
        let b = m.bone(&format!("lexOjo{side}"), "lexCono1", at);
        b.motion.scale = [String::new(), grown(own(0)).to_string(), String::new()];
        cutout(b, at, [0.0; 3], [[-1.6, -1.0], [1.6, 1.0]], 0.0, 0.3, GRAIN, move |[x, y], _| {
            // Almendrados y caídos hacia dentro: enfadados.
            let y = y + x * k * -0.36;
            let (x, h) = (x / 1.55, 0.82 * (1.0 - (x / 1.6).powi(2)));
            if y.abs() > h { CLEAR } else if x.abs() < 0.14 { rgb(0x0B0812) } else { glow.glow(0.98 - x.abs() * 0.5) }
        });
        // El borde dormido, para que se adivine que hay algo.
        of(&mut m, "lexCono1").block([at[0], at[1], -4.24], [2.6, 0.3, 0.16], &plain(WITCH.at(0.1))).spun([at[0], at[1], -4.24], [0.0, 0.0, k * -18.0]);
    }
    let at = [0.0, 33.3, -5.35];
    let b = m.bone("lexBoca", "lexCono0", at);
    b.motion.scale = [String::new(), grown(own(1) * 0.7 + own(2) * 0.5).to_string(), String::new()];
    cutout(b, at, [0.0; 3], [[-3.7, -1.0], [3.7, 1.0]], 0.0, 0.3, GRAIN, move |[x, y], _| {
        let h = 0.95 * (1.0 - (x / 3.8).powi(4));
        // Dientes en zigzag: lo que queda entre las dos filas es luz.
        let saw = ((x * 0.9 + 0.25).rem_euclid(1.0) - 0.5).abs() * 1.5;
        if y.abs() > h { CLEAR } else if y.abs() > saw * 0.9 + 0.12 { rgb(0x0B0812) } else { glow.glow(0.55 + (1.0 - x.abs() / 3.7) * 0.4) }
    });
    sparks(&mut m, "lexPolvo", "lexCono5", [0.0, y, 0.0], 3, 3.4, 0.4, [lit(0xC77DFF), lit(0x8440D8)], 0.6 + own(1) * 0.9);
    m
}

/// Chistera: seda negra y cinta roja. Se abre la tapa y asoma una calavera.
pub fn tophat() -> Model {
    let mut m = base("head-hat", 5.4);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.03, 0.0), (0.1, 1.12), (0.15, 1.0), (0.82, 1.0), (0.88, 0.0)]) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.1, 0.0), (0.2, 1.15), (0.26, 1.0), (0.72, 1.0), (0.82, 0.0)]) * C.now()));
    // Mira a un lado y al otro, y castañetea.
    m.before.push(C.set(2, keys(&c, &[(0.28, 0.0), (0.36, 1.0), (0.46, 1.0), (0.56, -1.0), (0.64, -1.0), (0.71, 0.0)]) * C.now()));
    loosely(&mut m, 0.9, [M::N(0.0), M::N(0.0), own(2) * -3.0], kick(2) * 0.2);
    let silk = |u: f32, y: f32| -> Rgba {
        // Un brillo ancho de seda, y el canto de arriba claro.
        let shine = if (0.18..0.34).contains(&(u / 10.4)) { 0.2 } else { 0.0 };
        felt_at(FELT, 0.36 + shine + if y > 7.6 { 0.24 } else { y * 0.014 }, u, y, 17)
    };
    let b = of(&mut m, "lexCabeza");
    for (a, z) in [([-5.2, -5.2], [5.2, -5.2]), ([5.2, 5.2], [-5.2, 5.2]), ([5.2, -5.2], [5.2, 5.2]), ([-5.2, 5.2], [-5.2, -5.2])] {
        panel(b, [a, z], 31.3, 2.6, [0.0, 8.0], 0.5, GRAIN, move |[u, y], _| if u < -y * 0.05 - 0.05 || u > 10.45 + y * 0.05 { CLEAR } else { silk(u, y) });
    }
    // Fondo, para que por debajo no se vea hueco.
    b.cube([-5.2, 31.2, -5.2], [10.4, 0.3, 10.4], &felt(FELT, 0.2, 3));
    b.cube([-5.6, 31.75, -5.6], [11.2, 1.7, 11.2], &band(CRIMSON, 0.44)).only(&[Face::North, Face::South, Face::East, Face::West]);
    let brim = |x: f32, z: f32| -> Rgba {
        let far = x.abs().max(z.abs()).max((x.abs() + z.abs()) * 0.76);
        if far > 8.0 { CLEAR } else if far > 7.55 { FELT.at(0.86) } else { felt_at(FELT, 0.46, x, z, 23) }
    };
    disc(b, [0.0, 31.3, 0.0], 0.0, [[-6.0, -8.0], [6.0, 8.0]], 0.55, GRAIN, move |[x, z], _| brim(x, z));
    for k in [1.0, -1.0] {
        let x = if k > 0.0 { [0.0, 2.0] } else { [-2.0, 0.0] };
        disc(b, [k * 6.0, 31.3, 0.0], -k * 28.0, [[x[0], -8.0], [x[1], 8.0]], 0.55, GRAIN, move |[x, z], _| brim(6.0 * k + x, z));
    }
    // Un as de picas metido en la cinta.
    const BLACK: &[(char, Rgba)] = &[('#', rgb(0x14141A))];
    let spade = letters(&["...#...", "..###..", ".#####.", "#######", "##.#.##", "...#...", "..###.."], BLACK, [0.0, 1.55], 0.25);
    cutout(b, [-3.1, 31.9, -5.95], [-3.0, 0.0, -13.0], [[-1.25, 0.0], [1.25, 3.4]], 0.0, 0.25, GRAIN, move |p, _| {
        let ink = spade(p);
        if ink[3] > 0 { ink } else if p[0].abs() > 1.0 || !(0.25..3.15).contains(&p[1]) { rgb(0xB9AE96) } else { rgb(0xF1E9D6) }
    });
    let b = m.bone("lexTapa", "lexCabeza", [0.0, 39.3, 5.4]);
    b.rotates(own(0) * -112.0 + kick(0) * -9.0 - clamp(var("f"), 0.0, 14.0) * air() * 1.5, "", "");
    b.cube([-5.75, 39.2, -5.75], [11.5, 0.55, 11.5], &felt(FELT, 0.5, 29));
    skull(&mut m, "lexCalavera", "lexCabeza", [0.0, 35.6, 0.0], 1.55, 1.0, BONE, [0x35E05A, 0xD9FFD0]);
    of(&mut m, "lexCalavera").moves("", own(1) * 7.6, "").rotates(own(1) * sin(life() * 130.0) * 4.0, own(2) * 38.0, own(2) * 9.0).scales(grown(clamp(own(1) * 5.0, 0.0, 1.0)));
    of(&mut m, "lexCalaveraBoca").rotates(abs(sin(life() * 640.0)) * own(1) * -20.0, "", "").moves("", abs(sin(life() * 640.0)) * own(1) * -0.5, "");
    m
}

/// La gorra de LeX. Da un brinco, se pone del revés y vuelve.
pub fn cap() -> Model {
    let mut m = base("head-cap", 4.6);
    let c = C.turn();
    let half = |a: f32| keys(&c, &[(a, 0.0), (a + 0.15, 180.0)]);
    m.before.push(C.set(0, arc(&c, 0.06, 0.13, 0.15, 0.23) + arc(&c, 0.72, 0.79, 0.81, 0.89)));
    loosely(&mut m, 0.8, [own(0) * -10.0, half(0.07) + half(0.73), M::N(0.0)], own(0) * 2.6);
    let twill = |base: f32, seed: u32| {
        coarse(
            brush(move |s| {
                let edge = if s.h > 3 && s.y == 0 { 0.16 } else if s.h > 3 && s.y == s.h - 1 { -0.1 } else { 0.0 };
                let weave = if (s.x + s.y) % 3 == 0 { 0.05 } else { 0.0 };
                // Las costuras de los gajos: a puntadas, por el centro de cada lado.
                let seam = match s.face {
                    Face::Up | Face::Down => s.x == s.w / 2 || s.y == s.h / 2,
                    _ => s.x == s.w / 2,
                };
                let stitch = if seam && (s.x + s.y) % 2 == 0 { 0.3 } else if seam { -0.12 } else { 0.0 };
                FELT.at(base + daylight(s.face) + edge + weave + stitch + (chance(s.x, s.y, seed) - 0.5) * 0.09)
            }),
            3,
        )
    };
    let blue = coarse(solid(SKY, 0.55, 3), 3);
    let b = of(&mut m, "lexCabeza");
    // El primer piso tapa también un casco.
    b.cube([-5.12, 30.6, -5.12], [10.24, 2.5, 10.24], &twill(0.46, 3)).cube([-4.7, 33.1, -4.7], [9.4, 0.85, 9.4], &twill(0.5, 4)).cube([-4.0, 33.95, -4.0], [8.0, 0.65, 8.0], &twill(0.52, 5)).cube([-2.8, 34.6, -2.8], [5.6, 0.45, 5.6], &twill(0.56, 7));
    // El ribete y el botón.
    b.cube([-5.24, 30.4, -5.24], [10.48, 0.45, 10.48], &blue).cube([-0.6, 35.0, -0.6], [1.2, 0.45, 1.2], &blue);
    // El frente, más alto y con el logo tal cual.
    let (front, plain_front) = (logo(49), coarse(brush(|s| FELT.at(0.5 + daylight(s.face) + if s.y == 0 { 0.2 } else { 0.0 } + (chance(s.x, s.y, 9) - 0.5) * 0.08)), 3));
    let badge = brush(move |s| {
        let (x, y) = (s.x - (s.w - 49) / 2, s.y - (s.h - 49) / 2);
        if s.face == Face::North && (0..49).contains(&x) && (0..49).contains(&y) {
            let art = front.at(x as usize, y as usize);
            if art[3] > 100 {
                return [art[0], art[1], art[2], 255];
            }
        }
        plain_front(s)
    });
    b.cube([-3.2, 30.55, -5.6], [6.4, 4.3, 0.9], &badge);
    // La visera, curvada, con el canto azul.
    let peak = |x: f32, z: f32| -> Rgba {
        let long = 5.0 - (x.abs() / 5.0).powi(4) * 2.2;
        let far = z + 5.0;
        if far < -long || x.abs() > 4.75 {
            CLEAR
        } else if far < -long + 0.4 || x.abs() > 4.4 {
            SKY.at(0.62)
        } else {
            let line = [0.95, 1.75, 2.55].iter().any(|l| (far + long - l).abs() < 0.09);
            FELT.at(if line { 0.72 } else { 0.45 + (chance((x * 4.0).floor() as i32, (z * 4.0).floor() as i32, 6) - 0.5) * 0.12 })
        }
    };
    for (k, from) in [(0.0, [-2.4, 2.4]), (1.0, [0.0, 2.45]), (-1.0, [-2.45, 0.0])] {
        let at = [k * 2.4, 31.05, 0.0];
        cutout(b, at, [-90.0 + 6.0, 0.0, k * 11.0], [[from[0], -10.2], [from[1], -4.9]], 0.0, 0.42, 12.0, move |[x, z], _| peak(k * 2.4 + x, z));
    }
    // La cinta de atrás, con su hueco.
    b.cube([-2.2, 30.75, 4.95], [4.4, 0.7, 0.4], &blue);
    m
}

/// Lo que hace un sombrero contigo: se levanta al caer, brinca al pisar y se
/// queda atrás al girar. `loose`: lo suelto que va; un casco, casi nada.
pub fn loosely(m: &mut Model, loose: f32, turn: [M; 3], lift: M) {
    let [x, y, z] = turn;
    let b = of(m, "lexCabeza");
    b.rotates(
        (pace() * -3.0 + thump(1) * 5.0 - kick(0) * 4.0 + sin(life() * 71.0) * 0.6) * loose + x,
        trail(1) * (0.45 * loose) + y,
        (trail(2) * 0.4 + step(0.0) * go() * 1.7) * loose + z,
    );
    b.moves("", (clamp(var("f"), 0.0, 16.0) * air() * 0.12 + kick(1) * 0.6 - thump(0) * 0.25) * loose + lift, "");
}
