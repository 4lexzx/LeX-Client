//! Armas a la espalda, que a ratos salen solas. Con capa o alas, las que llevan
//! filo largo pasan a la cadera, y la guadaña se aparta a un lado.

use std::f32::consts::PI;

use super::*;

const SAYA: Ramp = Ramp([0x0A0A0E, 0x15151B, 0x24242D, 0x383844, 0x565667, 0x9A9AB4]);
const BLADE: Ramp = Ramp([0x2A2F3B, 0x48505F, 0x727D90, 0xA6B1C2, 0xDCE4EE, 0xFFFFFF]);
const CORD: Ramp = Ramp([0x3A0608, 0x660C12, 0x9C161F, 0xCE2A2E, 0xF05A4E, 0xFFA48F]);
const DARKSTEEL: Ramp = Ramp([0x0C0E14, 0x1A1D27, 0x2C3140, 0x464E60, 0x6E798F, 0xB4C0D6]);
const SOUL: Ramp = Ramp([0x0B3B4C, 0x14647E, 0x2596B4, 0x4FCBE4, 0x9AF0FF, 0xF0FFFF]);
const HAFT: Ramp = Ramp([0x120D0B, 0x211916, 0x352924, 0x4D3D35, 0x6E5A4D, 0x9C8472]);

/// Hacia dónde apunta algo, en grados.
fn angle(d: V3) -> f32 {
    d[1].atan2(d[0]).to_degrees()
}
/// En qué parte de su tiempo lleva hecha la parte `p` un gesto suave.
fn moment(p: f32) -> f32 {
    let (mut a, mut b) = (0.0f32, 1.0f32);
    for _ in 0..22 {
        let u = (a + b) / 2.0;
        if u * u * (3.0 - 2.0 * u) < p { a = u } else { b = u }
    }
    (a + b) / 2.0
}

/// El rastro de un tajo alrededor de `at`: trozos de arco que se encienden al
/// pasar la hoja y se apagan detrás. `sweep`, en grados, y `when`, entre qué
/// dos momentos.
#[allow(clippy::too_many_arguments)]
pub(super) fn slash(m: &mut Model, name: &str, parent: &str, at: V3, radius: [f32; 2], sweep: [f32; 2], when: [f32; 2], n: usize, r: Ramp) {
    let c = C.turn();
    for i in 0..n {
        let (p, q) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
        // Más ancho cuanto más cerca de la hoja.
        let wide = (radius[1] - radius[0]) * (0.2 + 0.8 * q);
        let far = radius[1] - wide / 2.0;
        let point = |t: f32| {
            let (s, co) = (sweep[0] + (sweep[1] - sweep[0]) * t).to_radians().sin_cos();
            [at[0] + co * far, at[1] + s * far, at[2]]
        };
        let t = when[0] + (when[1] - when[0]) * moment(q);
        let b = m.bone(&format!("{name}{i}"), parent, point((p + q) / 2.0));
        b.scales(grown(arc(&c, t - 0.005, t, t + 0.01, t + 0.07) * C.now()));
        beam(b, point(p), point(q), BACK, [wide, 0.2], 0.16, &brush(move |s| {
            let v = (s.uv()[0] - 0.5).abs() * 2.0;
            r.glow(1.05 - v * 0.62 + (chance(s.x, s.y, i as u32) - 0.5) * 0.2)
        }));
    }
}

/// Katana: descansa en su vaina, con el cordón al aire. A ratos se desenvaina
/// sola, da dos tajos y vuelve con un chasquido.
pub fn katana() -> Model {
    let mut m = base("body-katana", 6.6);
    let c = C.turn();
    let (mouth, end) = ([-2.7, 21.2, 3.6], [5.0, 8.9, 3.6]);
    let out = unit(minus(mouth, end));
    let first = angle(times(out, -1.0));
    // Por dónde vuela: sale recta, corta el aire por detrás y entra recta.
    let way = |far: f32, mid: f32| keys(&c, &[(0.04, 0.0), (0.14, far), (0.26, mid), (0.67, mid), (0.78, far), (0.89, 0.0)]) * C.now();
    let (x, y) = (way(out[0] * 15.0, 2.9), way(out[1] * 15.0, -1.4));
    // Con alas, los tajos van por detrás de ellas.
    let z = keys(&c, &[(0.12, 0.0), (0.26, 1.0), (0.67, 1.0), (0.79, 0.0)]) * C.now() * winged(10.0, 6.4);
    let spin = keys(&c, &[(0.14, 0.0), (0.27, 0.51), (0.345, 0.51), (0.4, -0.03), (0.47, 0.02), (0.52, 0.08), (0.6, -1.0), (0.67, -1.003)]);
    m.before.push(C.set(0, rest(spin, 1.0) * -360.0 * C.now()));
    m.before.push(C.set(1, arc(&c, 0.885, 0.895, 0.9, 0.97) * C.now()));
    let cord = Hang { links: 3, rest: 3.0, run: 48.0, fall: 3.4, swim: 5.0, low: 4.0, force: 75.0, brake: 7.0, quick: 14.0, wave: 0.8, aside: 1.7 };
    m.before.extend(C.hang(cord, [own(1) * 26.0, own(1) * 20.0]));
    // En la cadera: la vaina, siempre; la espada, menos cuando vuela.
    m.before.push(C.set(6, laden()));
    m.before.push(C.set(7, own(6) * (1.0 - keys(&c, &[(0.13, 0.0), (0.27, 1.0), (0.67, 1.0), (0.79, 0.0)]) * C.now())));
    baldric(&mut m, -1.0, LEATHER, grown(1.0 - own(6)));
    girdle(&mut m, CORD, &[1.0], grown(own(6)));
    slung(&mut m, [1.2, 15.0, 3.6], false, M::N(0.0), [0.0, 0.0, 0.0].map(M::N));
    at_hip(&mut m, "lexFunda", "lexColgada", 1.0, mouth, out, own(6));
    let lie = aim(times(out, -1.0), BACK);
    let bow = |y: f32| (y / 15.0 * PI).sin() * 0.55;
    let b = m.bone("lexVaina", "lexFunda", [1.2, 15.0, 3.6]);
    b.rotates("", "", own(1) * buzz(2400.0, 0.0) * 1.8);
    cutout(b, mouth, lie, [[-1.1, 0.0], [1.7, 14.75]], 0.0, 1.15, GRAIN, move |[x, y], _| {
        let x = x - bow(y);
        let wrap = (2.7..4.6).contains(&y) && ((y + x * 0.9) * 1.6).rem_euclid(1.0) < 0.62;
        if x.abs() > 0.86 {
            CLEAR
        } else if y < 0.75 || y > 13.9 || (8.6..9.1).contains(&y) {
            OLDGOLD.at(0.62 + if x < -0.4 { 0.25 } else { 0.0 })
        } else if wrap {
            CORD.at(0.6 - x * 0.2)
        } else {
            // Laca: una raya de brillo a lo largo.
            SAYA.at(if x < -0.55 { 0.8 } else if (-0.3..-0.05).contains(&x) && (y * 0.7).sin() > -0.4 { 0.97 } else { 0.42 + (chance((x * 4.0) as i32, (y * 4.0) as i32, 4) - 0.5) * 0.1 })
        }
    });
    // La espada: guarda, puño trenzado y la hoja, que va dentro.
    at_hip(&mut m, "lexCadera", "lexColgada", 1.0, mouth, out, own(7));
    let away = m.bone("lexVuelo", "lexCadera", mouth);
    away.moves(x, y, z);
    let b = m.bone("lexEspada", "lexVuelo", mouth);
    b.rotates("", "", own(0));
    let gold = plate_metal(OLDGOLD, 0.55, 3);
    beam(b, mouth, plus(mouth, times(out, 0.45)), BACK, [2.9, 2.1], 0.0, &gold);
    limb(b, &[plus(mouth, times(out, 0.45)), plus(mouth, times(out, 6.6))], BACK, |_| [1.2, 1.05], |a| {
        // Piel de raya blanca con la trenza negra en rombos.
        let u = (a.d * 0.95).rem_euclid(1.0) - 0.5;
        if a.v.abs() * 0.42 + u.abs() < 0.32 { rgb(0xE6DDC8) } else { CORD.at(0.42 + if a.v < -0.5 { 0.2 } else { 0.0 } + daylight(a.spot.face)) }
    });
    beam(b, plus(mouth, times(out, 6.5)), plus(mouth, times(out, 7.1)), BACK, [1.45, 1.3], 0.0, &gold);
    cutout(b, mouth, lie, [[-0.7, 0.0], [1.4, 14.0]], 0.0, 0.32, GRAIN, move |[x, y], _| {
        let x = x - bow(y);
        let tip = (14.0 - y) * 0.62 - 0.6;
        if x.abs() > 0.56 || -x > tip {
            CLEAR
        } else if x > 0.3 {
            BLADE.at(0.99)
        } else if x > 0.02 + (y * 2.6).sin() * 0.16 {
            // El temple, en olas.
            BLADE.at(0.82)
        } else {
            BLADE.at(if x < -0.35 { 0.34 } else { 0.55 })
        }
    });
    let center = plus(mouth, [2.9, -1.4, 6.4]);
    m.bone("lexCorte", "lexColgada", center).moves("", "", winged(3.6, 0.0));
    slash(&mut m, "lexTajo", "lexCorte", center, [7.6, 14.2], [first + 184.0, first - 11.0], [0.345, 0.4], 12, EMBER);
    slash(&mut m, "lexVuelta", "lexCorte", center, [8.6, 14.2], [first + 29.0, first - 360.0], [0.52, 0.6], 20, EMBER);
    // El cordón, atado a la boca de la vaina: cuelga a plomo la lleves donde la
    // lleves.
    let at = plus(mouth, plus(times(out, -3.6), [0.0, 0.0, 0.75]));
    of(&mut m, "lexVaina").block(at, [1.5, 1.1, 0.8], &solid(CORD, 0.62, 5));
    let [x, y, z] = minus(hipped(1.0, mouth, out, at), at).map(|v| own(6) * v);
    m.bone("lexNudo", "lexFundaGira", at).moves(x, y, z).rotates(own(6) * hang_down() * -1.0, "", "");
    for (k, side) in SIDES {
        let mut parent = "lexNudo".to_string();
        for i in 0..3 {
            let p = plus(at, [k * 0.42, -0.3 - i as f32 * 1.75, 0.1 + k * 0.12]);
            let me = format!("lexCordon{side}{i}");
            let [x, z] = C.link(i);
            let b = m.bone(&me, &parent, p);
            b.rotates(x, "", z + if i == 0 { M::N(k * 5.0) } else { M::N(0.0) });
            b.cube([p[0] - 0.22, p[1] - 1.8, p[2] - 0.22], [0.44, 1.9, 0.44], &brush(|s| CORD.at(if s.y % 2 == 0 { 0.62 } else { 0.42 })));
            if i == 2 {
                b.cube([p[0] - 0.4, p[1] - 2.1, p[2] - 0.4], [0.8, 0.5, 0.8], &gold).cube([p[0] - 0.45, p[1] - 3.6, p[2] - 0.45], [0.9, 1.5, 0.9], &brush(|s| CORD.at(0.5 + if s.x % 2 == 0 { 0.2 } else { -0.1 })));
            }
            parent = me;
        }
    }
    let click = clamp((&c - 0.885) * 9.0, 0.0, 1.0) * C.now();
    burst(&mut m, "lexChispa", "lexFunda", mouth, 9, 4.6, 0.42, [lit(0xFFD98A), lit(0xFF7A2A)], click);
    glint(&mut m, "lexBrillo", "lexFunda", plus(mouth, [0.0, 0.0, 1.4]), 4.6, 0xFFD98A, own(1));
    m
}

/// Dos espadas cruzadas, con una calavera donde se juntan. A ratos se sueltan,
/// dan la vuelta y chocan en el aire.
pub fn swords() -> Model {
    let mut m = base("body-swords", 6.2);
    let c = C.turn();
    m.before.push(C.set(0, keys(&c, &[(0.05, 0.0), (0.2, 1.0), (0.74, 1.0), (0.9, 0.0)]) * C.now()));
    // La vuelta entera, con dos parones para chocar.
    m.before.push(C.set(1, rest(keys(&c, &[(0.05, 0.0), (0.22, 0.585), (0.34, 0.565), (0.4, 0.705), (0.47, 0.6), (0.53, 0.58), (0.575, 0.715), (0.66, 0.655), (0.72, 0.65), (0.9, 1.003)]), 1.0) * 360.0 * C.now()));
    m.before.push(C.set(2, arc(&c, 0.1, 0.24, 0.74, 0.9) * C.now()));
    m.before.push(C.set(3, (arc(&c, 0.36, 0.4, 0.41, 0.48) + arc(&c, 0.54, 0.575, 0.585, 0.66)) * C.now()));
    m.before.push(C.set(4, laden()));
    // Una en cada cadera, menos cuando vuelan.
    m.before.push(C.set(5, own(4) * (1.0 - own(0))));
    let gone = grown(1.0 - own(4));
    baldric(&mut m, 1.0, LEATHER, gone.clone());
    baldric(&mut m, -1.0, LEATHER, gone.clone());
    girdle(&mut m, LEATHER, &[1.0, -1.0], grown(own(4)));
    slung(&mut m, [0.0, 15.8, 3.8], false, M::N(0.0), [0.0, 0.0, 0.0].map(M::N));
    // El arnés: un aro de hierro por el que pasan.
    let b = m.bone("lexArnes", "lexColgada", [0.0, 15.8, 3.8]);
    b.scales(gone);
    hoop(b, [0.0, 15.8, 3.8], [2.1, 0.0, 0.0], [0.0, 2.1, 0.0], 8, [0.0, 1.0], [1.7, 0.6], |a| DARKSTEEL.at(0.62 + daylight(a.spot.face) + if a.v.abs() > 0.7 { 0.2 } else { 0.0 }));
    let steel = plate_metal(DARKSTEEL, 0.5, 3);
    for (k, side) in SIDES {
        let guard = [k * 4.4, 22.7, if k > 0.0 { 3.45 } else { 4.1 }];
        let out = unit([k * 9.0, 14.2, 0.0]);
        let along = |d: f32| plus(guard, times(out, d));
        let lie = aim(times(out, -1.0), BACK);
        let (me, holder) = (format!("lexEspada{side}"), format!("lexCadera{side}"));
        at_hip(&mut m, &holder, "lexColgada", k, guard, out, own(5));
        let b = m.bone(&me, &holder, guard);
        b.moves((own(0) * 2.4 - own(3) * 1.5) * k, own(0) * -2.4 + own(3) * 1.4, own(0) * winged(9.0, 5.4));
        b.rotates("", "", own(1) * -k + own(3) * buzz(2600.0, k * 60.0) * 2.0 + (step(k * 90.0) * go() * 1.4 + thump(0) * 2.0) * k);
        cutout(b, guard, lie, [[-1.5, 0.0], [1.5, 15.4]], 0.0, 0.5, GRAIN, move |[x, y], _| {
            let a = x.abs();
            // Dientes cerca de la guarda, y la punta larga.
            let half = if y < 1.0 { 0.8 } else if y < 4.6 { 1.12 + ((y * 0.85).rem_euclid(1.0) - 0.5) * 0.7 } else if y > 11.6 { (15.4 - y) * 0.27 } else { 1.03 };
            if a > half {
                CLEAR
            } else if half - a < 0.27 {
                DARKSTEEL.at(0.98)
            } else if a < 0.3 && (1.2..11.4).contains(&y) {
                if (y * 1.35).rem_euclid(1.0) < 0.62 { EMBER.at(0.1) } else { DARKSTEEL.at(0.1) }
            } else {
                DARKSTEEL.at(0.5 + x * k * 0.16 + (chance((x * 4.0) as i32, (y * 4.0) as i32, 6) - 0.5) * 0.1)
            }
        });
        // Guarda con las puntas caídas, puño y pomo.
        for q in [1.0, -1.0] {
            let across = times([out[1], -out[0], 0.0], q);
            let elbow = plus(guard, times(across, 1.8));
            beam(b, plus(guard, times(across, -0.2)), elbow, BACK, [0.95, 1.1], 0.05, &steel);
            thorn(b, elbow, plus(elbow, plus(times(across, 0.9), times(out, -1.3))), 0.9, 2, &steel);
        }
        jewel(b, plus(guard, [0.0, 0.0, 0.62]), 0.95, [0.0, 0.0, 45.0], EMBER);
        limb(b, &[along(0.3), along(4.6)], BACK, |_| [0.85, 0.85], |a| LEATHER.at(if (a.d * 1.3 + a.v * 0.25).rem_euclid(1.0) < 0.28 { 0.1 } else { 0.42 + daylight(a.spot.face) }));
        beam(b, along(4.5), along(5.5), BACK, [1.25, 1.25], 0.0, &steel);
        // Las runas, encendidas solo al soltarse.
        let b = m.bone(&format!("lexRunas{side}"), &me, along(-6.0));
        b.motion.scale = ["1".into(), "1".into(), grown(own(2) * (1.0 + buzz(420.0, k * 50.0) * 0.06)).to_string()];
        cutout(b, guard, lie, [[-0.4, 1.0], [0.4, 11.6]], 0.0, 0.68, GRAIN, move |[x, y], _| {
            let cell = (y * 1.35).floor() as i32;
            let on = (y * 1.35).rem_euclid(1.0) < 0.62 && x.abs() < 0.3 && chance((x * 4.0).floor() as i32, (y * 4.0).floor() as i32, cell as u32 + 3) > 0.22;
            if on { EMBER.glow(0.9 - (y / 11.6) * 0.45) } else { CLEAR }
        });
    }
    // La calavera, que con las espadas en la cadera es la hebilla del cinto.
    skull(&mut m, "lexCalavera", "lexColgada", [0.0, 15.9, 4.9], 0.66, 0.55, BONE, [0xE0421A, 0xFFE08A]);
    of(&mut m, "lexCalavera").turn([0.0, 180.0, 0.0]).rotates("", own(4) * 180.0, "").moves("", own(4) * -3.1, own(4) * -8.1).scales(1.0 - own(4) * 0.2);
    of(&mut m, "lexCalaveraBoca").rotates(own(2) * (-12.0 + buzz(700.0, 0.0) * 8.0) - thump(0) * 9.0, "", "");
    of(&mut m, "lexCalaveraOjos").scales(1.0 + own(2) * 0.35 + own(3) * 0.4);
    // Donde chocan.
    let hit = [0.0, 31.0, 9.4];
    m.bone("lexCorte", "lexColgada", hit).moves("", "", winged(3.6, 0.0));
    for (i, t) in [0.395, 0.57].into_iter().enumerate() {
        burst(&mut m, &format!("lexChoque{i}x"), "lexCorte", hit, 10, 7.0, 0.5, [lit(0xFFD98A), lit(0xFF7A2A)], clamp((&c - t) * 6.0, 0.0, 1.0) * C.now());
    }
    glint(&mut m, "lexDestello", "lexCorte", hit, 6.4, 0xFFD98A, own(3));
    m
}

/// Guadaña: el filo asoma por encima de la cabeza. A ratos siega en redondo y
/// deja una luna de almas.
pub fn scythe() -> Model {
    let mut m = base("body-scythe", 6.4);
    let c = C.turn();
    m.before.push(C.set(0, arc(&c, 0.04, 0.18, 0.72, 0.9) * C.now()));
    m.before.push(C.set(1, rest(keys(&c, &[(0.05, 0.0), (0.24, 0.12), (0.32, 0.1), (0.44, -1.0), (0.5, -1.06), (0.66, -2.0), (0.7, -2.003)]), 1.0) * -360.0 * C.now()));
    m.before.push(C.set(2, arc(&c, 0.1, 0.22, 0.8, 0.94) * C.now()));
    let chain = Hang { links: 4, rest: 2.0, run: 44.0, fall: 3.2, swim: 5.0, low: 4.0, force: 80.0, brake: 7.0, quick: 14.0, wave: 0.7, aside: 1.8 };
    m.before.extend(C.hang(chain, [own(0) * 30.0, own(0) * sin(life() * 300.0) * 30.0]));
    baldric(&mut m, 1.0, HAFT, M::N(1.0));
    // Con capa se pone de pie y a un lado, para que se vea el dibujo.
    slung(&mut m, [2.0, 18.0, 4.2], true, caped(-22.0, 0.0), [caped(4.2, 0.0), M::N(0.0), winged(1.8, 0.0)]);
    let (foot, top) = ([-3.6, 8.2, 3.6], [7.4, 30.4, 6.3]);
    let up = unit(minus(top, foot));
    let grip = between(foot, top, 0.46);
    let b = m.bone("lexGuadana", "lexColgada", grip);
    b.moves(own(0) * -2.0, own(0) * 0.5, own(0) * 7.0);
    b.rotates("", "", own(1) + step(0.0) * go() * 1.2 + thump(0) * 2.0);
    // El palo, con vendas y remates.
    limb(b, &[foot, between(foot, top, 0.33), between(foot, top, 0.66), top], BACK, |_| [0.95, 0.95], |a| {
        let wrap = (a.t > 0.36 && a.t < 0.56) || (a.t > 0.84 && a.t < 0.92);
        if wrap { BONE.at(if (a.d * 1.7 + a.v * 0.3).rem_euclid(1.0) < 0.3 { 0.3 } else { 0.62 + daylight(a.spot.face) }) } else { HAFT.at(0.45 + (cloud(a.d * 0.8, a.v * 1.5, 7) - 0.5) * 0.5 + if a.v < -0.5 { 0.18 } else { 0.0 } + daylight(a.spot.face)) }
    });
    let iron = plate_metal(DARKSTEEL, 0.5, 5);
    thorn(b, foot, plus(foot, times(up, -2.0)), 1.1, 3, &iron);
    beam(b, plus(top, times(up, -1.6)), plus(top, times(up, 1.2)), BACK, [1.7, 1.6], 0.0, &iron);
    thorn(b, plus(top, times(up, 1.2)), plus(top, times(up, 3.4)), 1.0, 3, &iron);
    // La hoja: una media luna.
    let o = [-1.6, 22.4];
    let start = [top[0] - o[0], top[1] + 0.2 - o[1]];
    let (r0, a0) = (start[0].hypot(start[1]), start[1].atan2(start[0]));
    let moon = move |[x, y]: [f32; 2]| -> Option<(f32, f32)> {
        let (dx, dy) = (x - o[0], y - o[1]);
        let t = (dy.atan2(dx) - a0) / 2.05;
        if !(-0.02..1.0).contains(&t) {
            return None;
        }
        let wide = 3.3 * (1.0 - t).powf(0.75) * (0.5 + t * 3.0).min(1.0);
        // −1 en el filo de dentro, 1 en el lomo.
        let v = (dx.hypot(dy) - (r0 + 1.2 - t * 3.0) + wide * 0.35) / (wide / 2.0).max(0.05);
        (v.abs() <= 1.0).then_some((t, v))
    };
    let z = top[2];
    cutout(b, [0.0, 0.0, z], [0.0; 3], [[-13.0, 24.0], [9.0, 38.0]], 0.0, 0.5, GRAIN, move |p, _| match moon(p) {
        None => CLEAR,
        Some((t, v)) => {
            if v < -0.62 { BLADE.at(0.97) } else if v > 0.72 { DARKSTEEL.at(0.3) } else if v < -0.2 { DARKSTEEL.at(0.9) } else { DARKSTEEL.at(0.56 + (cloud(t * 14.0, v * 2.0, 3) - 0.5) * 0.3) }
        }
    });
    // Un pincho al otro lado, y el filo encendido.
    thorn(b, plus(top, [0.4, -0.2, 0.0]), plus(top, [3.6, -1.8, 0.0]), 1.4, 3, &iron);
    let b = m.bone("lexFilo", "lexGuadana", top);
    b.motion.scale = ["1".into(), "1".into(), grown(own(2)).to_string()];
    cutout(b, [0.0, 0.0, z], [0.0; 3], [[-13.0, 24.0], [9.0, 38.0]], 0.0, 0.66, GRAIN, move |p, _| match moon(p) {
        Some((t, v)) if v < -0.5 - chance((t * 40.0) as i32, 0, 9) * 0.3 => SOUL.glow(0.95 - t * 0.35),
        _ => CLEAR,
    });
    // Cadena rota del remate.
    let mut parent = "lexGuadana".to_string();
    for i in 0..4 {
        let p = plus(plus(top, times(up, -2.6)), [0.7, -0.3 - i as f32 * 1.25, 0.7]);
        let me = format!("lexCadena{i}");
        let [x, z] = C.link(i);
        let b = m.bone(&me, &parent, p);
        b.rotates(x, "", z);
        link(b, p, plus(p, [0.0, -1.45, 0.0]), i % 2 == 0, 0.85, |t| STEEL.at(t));
        parent = me;
    }
    let center = plus(grip, [-2.0, 0.5, 7.0]);
    let edge = angle(minus([-7.0, 31.0, 0.0], [grip[0], grip[1], 0.0]));
    slash(&mut m, "lexLuna", "lexColgada", center, [12.0, 17.0], [edge + 43.0, edge - 360.0], [0.32, 0.44], 20, SOUL);
    slash(&mut m, "lexLunaDos", "lexColgada", plus(center, [0.0, 0.0, 0.4]), [13.0, 17.0], [edge - 20.0, edge - 360.0], [0.5, 0.66], 18, SOUL);
    // Almas que se escapan.
    for i in 0..6 {
        let f = i as f32;
        let x = rest(life() * 0.42 + f / 6.0, 1.0);
        let at = [(f * 2.1).sin() * 7.0, 12.0 + (f * 5.3) % 8.0, 8.5 + (f * 1.3).cos() * 2.0];
        let b = m.bone(&format!("lexAlma{i}"), "lexColgada", at);
        b.moves(sin(&x * 420.0 + f * 80.0) * 1.6, &x * 13.0, "");
        b.scales(grown(own(2) * sin(&x * 180.0)));
        cutout(b, at, [0.0, f * 40.0, 0.0], [[-0.8, -2.2], [0.8, 1.0]], 0.0, 0.3, GRAIN, |[x, y], _| {
            let half = if y > 0.0 { 0.75 - y * 0.35 } else { 0.75 + y * 0.32 };
            let eye = (0.1..0.5).contains(&y) && (0.12..0.45).contains(&x.abs());
            if x.abs() > half { CLEAR } else if eye { rgb(0x062028) } else { SOUL.glow(0.9 + y * 0.18) }
        });
    }
    m
}
