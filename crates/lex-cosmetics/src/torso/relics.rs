//! De templo y de feria: el rosario de cuentas enormes y la ristra de petardos.

use super::cut::armored;
use super::*;

const EBONY: Ramp = Ramp([0x160C08, 0x2C1810, 0x48281A, 0x6C3F28, 0x99603E, 0xD49A6C]);
const JADE: Ramp = Ramp([0x03241C, 0x07443A, 0x0C6B55, 0x1A9A74, 0x4CCB98, 0xC0F8DC]);
const PAPER_RED: Ramp = Ramp([0x4A0608, 0x860C10, 0xC2161A, 0xE6332C, 0xFF6A54, 0xFFC0A8]);

/// Una letra inventada de cinco por cinco, distinta para cada `i`.
fn letter(i: i32, x: f32, y: f32) -> bool {
    let (u, v) = ((x * 5.0 + 2.5).floor() as i32, (y * 5.0 + 2.5).floor() as i32);
    if !(0..5).contains(&u) || !(0..5).contains(&v) {
        return false;
    }
    let fold = u.min(4 - u);
    (v == 4 || v == 0 || fold == 2 || chance(i * 9 + fold, v, 13) > 0.52) && !(fold == 0 && (v == 0 || v == 4) && i % 2 == 0)
}

/// Rosario de monje: cuentas de ébano al cuello, pegadas al pecho, con su borla. A ratos se levantan
/// una a una, dan vueltas a tu alrededor con las letras encendidas y vuelven al pecho.
pub fn beads() -> Model {
    let mut m = base("torso-beads", 7.2);
    let c = C.turn();
    // 0: en el aire; 1: lo girado; 2: las letras; 3: la onda.
    m.before.push(C.set(0, keys(&c, &[(0.06, 0.0), (0.26, 1.0), (0.76, 1.0), (0.94, 0.0)]) * C.now()));
    m.before.push(C.set(1, rise(&c, 0.1, 0.94) * 900.0));
    m.before.push(C.set(2, keys(&c, &[(0.0, 0.0), (0.3, 1.2), (0.78, 1.2), (0.95, 0.0)]) * C.now()));
    m.before.push(C.set(3, clamp((&c - 0.5) * 3.6, 0.0, 1.0) * C.now()));
    let tassel = Hang { links: 2, rest: 0.0, run: -18.0, fall: 3.0, swim: -8.0, low: -8.0, force: 60.0, brake: 6.0, quick: 12.0, wave: 0.9, aside: 1.6 };
    m.before.extend(C.hang(tassel, [M::N(0.0), M::N(0.0)]));
    // Medio collar, de la nuca al ombligo; la otra mitad, en espejo.
    let half = curve(&[[0.0, 23.0, 3.0], [2.7, 23.2, 3.0], [4.5, 24.2, 2.3], [5.0, 24.7, 0.2], [4.7, 24.2, -1.8], [3.7, 21.9, -2.85], [2.4, 18.8, -2.9], [1.1, 16.4, -2.9], [0.0, 15.4, -2.9]], 60);
    let mut far = vec![0.0f32];
    for w in half.windows(2) {
        far.push(far[far.len() - 1] + long(minus(w[1], w[0])));
    }
    let place = |t: f32| {
        let want = t * far[far.len() - 1];
        let i = far.iter().position(|d| *d >= want).unwrap_or(far.len() - 1).max(1);
        between(half[i - 1], half[i], ((want - far[i - 1]) / (far[i] - far[i - 1]).max(1e-4)).clamp(0.0, 1.0))
    };
    let n = 25usize;
    let b = m.bone("lexCollar", "lexTorso", [0.0, 24.6, 0.0]);
    b.moves("", "", armored() * -0.8).rotates(abs(step(0.0)) * go() * -2.4 * (1.0 - own(0)) - kick(1) * 5.0 + sin(life() * 74.0) * 0.6, "", "");
    for i in 0..n {
        let f = i as f32;
        let t = f / n as f32 * 2.0;
        let (k, u) = if t <= 1.0 { (1.0f32, t) } else { (-1.0, 2.0 - t) };
        let o = flip(place(u), k);
        // Una de cada cinco es de jade y más grande.
        let big = i % 5 == 0;
        let r = if big { 0.92 } else { 0.74 };
        let way = 90.0 - f * (360.0 / n as f32) + own(1);
        let e = own(0);
        let me = format!("lexCuenta{i}");
        let b = m.bone(&me, "lexCollar", o);
        let sway = sin(life() * 79.0 - f * 33.0) * 0.14 + kick(1) * ((1.0 - (u - 0.6).abs()) * 0.5);
        b.moves((cos(&way) * 9.8 - o[0]) * &e, (sin(life() * 90.0 + f * 43.2) * 0.9 + (18.4 - o[1])) * &e + sway * (1.0 - &e), (sin(&way) * 9.8 - o[2]) * &e);
        b.rotates("", &e * (life() * 160.0), "").scales(1.0 + own(2) * 0.05);
        let paint = brush(move |s| {
            let p = times(minus(s.at, o), 1.0 / r);
            let ramp = if big { JADE } else { EBONY };
            let shine = if p[1] > 0.3 && p[0] < -0.1 { 0.24 } else { 0.0 };
            let u = if matches!(s.face, Face::East | Face::West) { p[2] } else { p[0] };
            if s.face.side() && letter(i as i32, u * 0.95, p[1] * 0.95) { OLDGOLD.at(0.86) } else { ramp.at(0.46 + p[1] * 0.16 + daylight(s.face) * 0.6 + shine + ((p[0] * 5.0 + p[1] * 9.0).sin()) * 0.05) }
        });
        let (a, mid) = (r * 2.0, r * 1.46);
        for size in [[a, mid, mid], [mid, a, mid], [mid, mid, a]] {
            b.block(o, size, &paint);
        }
        let b = m.bone(&format!("{me}b"), &me, o);
        b.scales(shown(below(0.04 + f / n as f32, own(2))));
        for size in [[a + 0.08, mid, mid], [mid, mid, a + 0.08]] {
            b.block(o, size, &brush(move |s| {
                let p = times(minus(s.at, o), 1.0 / r);
                let u = if matches!(s.face, Face::East | Face::West) { p[2] } else { p[0] };
                if s.face.side() && letter(i as i32, u * 0.95, p[1] * 0.95) { EMBER.glow(0.96) } else { CLEAR }
            }));
        }
    }
    // La borla.
    let mut parent = "lexCollar".to_string();
    for i in 0..2 {
        let p = [0.0, 14.5 - i as f32 * 1.0, -2.9];
        let me = format!("lexBorla{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, p);
        b.rotates(x, "", z);
        if i == 0 {
            b.scales(grown(1.0 - own(0)));
            b.cube([-0.14, p[1] - 1.0, p[2] - 0.14], [0.28, 1.9, 0.28], &solid(SILK, 0.6, 3)).block(plus(p, [0.0, -0.6, 0.0]), [0.6; 3], &solid(JADE, 0.66, 3));
        } else {
            b.block(plus(p, [0.0, -0.15, 0.0]), [0.7, 0.44, 0.7], &plate_metal(OLDGOLD, 0.6, 3)).cube([-0.38, p[1] - 2.3, p[2] - 0.38], [0.76, 2.1, 0.76], &brush(|s| SILK.at(0.5 + daylight(s.face) + if s.x % 2 == 0 { 0.2 } else { -0.12 })));
        }
        parent = me;
    }
    // El aro de luz que las une cuando vuelan.
    let hub = [0.0, 18.4, 0.0];
    let b = m.bone("lexHilo", "lexTorso", hub);
    b.scales(grown(own(0) * below(0.9, own(0)))).rotates("", life() * -60.0, "");
    hoop(b, hub, [9.8, 0.0, 0.0], [0.0, 0.0, 9.8], 20, [0.0, 1.0], [0.18, 0.18], |a| if (a.d * 0.8).rem_euclid(1.0) < 0.6 { EMBER.glow(0.8) } else { CLEAR });
    wave_ring(&mut m, "lexOnda", "lexTorso", hub, [[15.0, 0.0, 0.0], [0.0, 0.0, 15.0]], 0.6, EMBER, own(3));
    m
}

/// Petardos chinos: una ristra roja cruzada al pecho, con su rombo de papel. A ratos se
/// prende la mecha, van estallando uno detrás de otro y sale otra ristra nueva.
pub fn firecrackers() -> Model {
    let mut m = base("torso-firecrackers", 6.6);
    let c = C.turn();
    // 0: por dónde va la mecha; 1: los nuevos.
    m.before.push(C.set(0, clamp((&c - 0.06) * 1.72, 0.0, 1.0) * C.now()));
    m.before.push(C.set(1, keys(&c, &[(0.74, 0.0), (0.93, 1.0)]) * C.now()));
    let (a, e) = ([3.9, 24.0, -2.5], [-4.0, 13.6, -2.5]);
    let gold = plate_metal(OLDGOLD, 0.62, 3);
    // El cordón, por delante y por detrás.
    let b = m.bone("lexCordon", "lexTorso", between(a, e, 0.5));
    let rope = brush(|s| OLDGOLD.at(0.5 + daylight(s.face) + if (s.x + s.y) % 3 == 0 { -0.26 } else { 0.12 }));
    b.moves("", "", armored() * -0.8);
    beam(b, a, e, BACK, [0.4, 0.4], 0.1, &rope);
    beam(b, [3.9, 24.0, 2.3], [-4.0, 13.6, 2.3], BACK, [0.4, 0.4], 0.1, &rope);
    b.cube([3.7, 23.85, -2.5], [0.4, 0.4, 4.8], &rope).cube([-4.25, 13.4, -2.5], [0.4, 0.4, 4.8], &rope);
    let n = 12usize;
    for i in 0..n {
        let f = i as f32;
        let t = (f + 0.6) / (n as f32 + 0.2);
        let o = plus(between(a, e, t), [0.0, 0.0, -0.3]);
        let me = format!("lexPar{i}");
        let b = m.bone(&me, "lexCordon", o);
        b.rotates(sin(life() * 91.0 + f * 50.0) * 2.0 - kick(1) * 10.0 + abs(step(f * 25.0)) * go() * -7.0, "", sin(life() * 77.0 + f * 70.0) * 3.0 + step(f * 40.0) * go() * 5.0);
        b.scales(pick(below(own(0), t), 1.0, grown(clamp(own(1) * 3.4 - f * 0.24, 0.0, 1.0))));
        for (h, z) in [(1.0f32, 0.0f32), (-1.0, -0.3)] {
            let turn = [0.0, 0.0, h * -31.0 - 38.0 + 38.0];
            let p = plus(o, [h * 0.22, -0.1, z]);
            together(b, p, turn, |b| {
                b.cube([p[0] - 0.36, p[1] - 1.8, p[2] - 0.3], [0.72, 1.7, 0.6], &brush(|s| {
                    if !s.face.side() { return PAPER_RED.at(0.3); }
                    if s.y == 0 || s.y == s.h - 1 { OLDGOLD.at(0.8) } else if s.y == 2 || s.y == s.h - 3 { OLDGOLD.at(0.56) } else { PAPER_RED.at(0.5 + if s.x == 0 { 0.24 } else if s.x == s.w - 1 { -0.2 } else { 0.0 }) }
                }));
                b.cube([p[0] - 0.08, p[1] - 0.2, p[2] - 0.08], [0.16, 0.5, 0.16], &plain(rgb(0xE8DCC0)));
            });
        }
        // El estallido: fogonazo y papelitos.
        let boom = plus(o, [0.0, -1.2, -0.9]);
        let x = clamp((own(0) - t) * 7.0, 0.0, 1.0) * below(own(1), 0.01);
        glint(&mut m, &format!("lexFogonazo{i}"), "lexTorso", boom, 5.6, if i % 2 == 0 { 0xFFF0B0 } else { 0xFFC070 }, &x * (1.0 - &x) * 3.8);
        for j in 0..4 {
            let g = j as f32;
            let (s, q) = (f * 2.1 + g * TAU / 4.0 + 0.4).sin_cos();
            let b = m.bone(&format!("lexPapel{i}j{j}"), "lexTorso", boom);
            let out = 1.0 - (1.0 - &x) * (1.0 - &x);
            b.moves(&out * (q * 6.0), &out * (s * 5.0) - &x * &x * 5.0, &out * (-2.4 - g * 0.7)).rotates(&x * (500.0 + g * 90.0), &x * 380.0, &x * 240.0);
            b.scales(grown((1.0 - &x * &x) * min(&x * 12.0, 1.0)));
            b.block(boom, [0.55, 0.55, 0.1], &plain(if j % 2 == 0 { PAPER_RED.at(0.62) } else { OLDGOLD.at(0.86) }));
        }
    }
    // La chispa que corre por la mecha.
    let b = m.bone("lexMecha", "lexTorso", plus(a, [0.0, 0.0, -0.8]));
    let d = minus(e, a);
    b.moves(own(0) * d[0], own(0) * d[1], own(0) * d[2]).scales(shown(both(below(0.01, own(0)), below(own(0), 0.985))));
    let p = plus(a, [0.0, 0.0, -0.8]);
    glint(&mut m, "lexChispazo", "lexMecha", p, 4.6, 0xFFE8A0, 0.8 + buzz(1900.0, 0.0) * 0.24);
    for i in 0..4 {
        let f = i as f32;
        let x = rest(life() * 4.0 + f * 0.25, 1.0);
        let b = m.bone(&format!("lexGota{i}"), "lexMecha", p);
        b.moves(cos(f * 100.0) * &x * 2.6, sin(f * 100.0 + 40.0) * &x * 2.6 - &x * &x * 1.8, &x * -1.4).scales(grown(1.0 - &x));
        b.block(p, [0.42; 3], &plain(EMBER.glow(if i % 2 == 0 { 0.98 } else { 0.7 })));
    }
    // El rombo de papel con la letra de la suerte y su borla.
    let o = plus(e, [0.3, -1.1, -0.4]);
    let b = m.bone("lexRombo", "lexCordon", plus(e, [0.0, 0.0, -0.3]));
    b.rotates(min(pace(), 1.2) * -9.0 - kick(1) * 12.0 + sin(life() * 66.0) * 2.0, sin(life() * 43.0) * 14.0, sin(life() * 59.0) * 4.0 + trail(2) * 0.6);
    const LUCK: [&str; 9] = [".#..#####", "###......", "..#.####.", ".##.#..#.", "###.####.", ".#.......", ".#.#####.", ".#.#.#.#.", ".#.#####."];
    sheet(b, o, [0.0; 3], [1.7, 1.7], 0.16, |[x, y], _| {
        let r = (x.abs() + y.abs()) * 1.36;
        let (i, j) = ((x * 5.0 + 4.5).floor(), (4.5 - y * 5.0).floor());
        let ink = i >= 0.0 && j >= 0.0 && LUCK.get(j as usize).and_then(|l| l.as_bytes().get(i as usize)) == Some(&b'#');
        if r > 2.28 { CLEAR } else if r > 1.9 { OLDGOLD.at(0.82) } else if ink { OLDGOLD.at(0.92) } else { PAPER_RED.at(0.46) }
    });
    b.block(plus(o, [0.0, -1.8, 0.0]), [0.46, 0.46, 0.46], &gold).cube([o[0] - 0.3, o[1] - 4.0, o[2] - 0.3], [0.6, 2.0, 0.6], &brush(|s| SILK.at(0.52 + daylight(s.face) + if s.x % 2 == 0 { 0.2 } else { -0.12 })));
    m
}
