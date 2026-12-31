//! Mochilas.

use super::*;

const DISC: Ramp = Ramp([0x4A0A06, 0x98200A, 0xE4510F, 0xFF8F1F, 0xFFD25A, 0xFFFBE6]);
const SHELL: Ramp = Ramp([0x0B0C11, 0x181A22, 0x282C38, 0x3E4454, 0x5F6880, 0x9AA6C0]);
const PLASMA: Ramp = Ramp([0x1A2FA0, 0x2C62E8, 0x3FA2FF, 0x7AD6FF, 0xC6F4FF, 0xFFFFFF]);

/// Las dos correas de una mochila, por delante.
fn straps(m: &mut Model, r: Ramp) {
    let b = of(m, "lexCuerpo");
    let hide = brush(move |s| r.at(0.4 + daylight(s.face) + if (s.x == 0 || s.x == s.w - 1) && s.y % 3 != 0 { 0.3 } else { 0.0 } + (chance(s.x, s.y, 3) - 0.5) * 0.12));
    let clip = plate_metal(SHELL, 0.6, 3);
    for k in [1.0, -1.0] {
        b.cube([k * 2.9 - 0.65, 14.0, -2.66], [1.3, 10.4, 0.45], &hide).cube([k * 2.9 - 0.65, 24.05, -2.66], [1.3, 0.5, 5.4], &hide);
        b.block([k * 2.9, 19.4, -2.8], [1.7, 1.1, 0.5], &clip);
    }
    b.cube([-2.6, 19.1, -2.6], [5.2, 0.7, 0.4], &hide).block([0.0, 19.45, -2.75], [1.2, 1.2, 0.45], &clip);
}

/// Agujero negro: la luz gira a su alrededor sin parar. A ratos se lo traga
/// todo, se queda en un punto y estalla.
pub fn black_hole() -> Model {
    let mut m = base("body-blackhole", 6.0);
    let c = C.turn();
    // Lo que queda de los anillos y de la bola, el punto blanco y el estallido.
    let small = 1.0 - arc(&c, 0.08, 0.36, 0.42, 0.45) * 0.97 * C.now();
    m.before.push(C.set(0, small + arc(&c, 0.43, 0.48, 0.5, 0.7) * 0.32 * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.24, 0.36, 0.42, 0.45) + arc(&c, 0.42, 0.44, 0.45, 0.56) * 2.2) * C.now()));
    m.before.push(C.set(2, rise(&c, 0.43, 0.74) * C.now()));
    // Cuanto más cae todo, más deprisa gira.
    m.before.push(C.set(3, arc(&c, 0.04, 0.4, 0.42, 0.6) * 420.0 * C.now()));
    straps(&mut m, INK);
    // El soporte: una placa con cuatro garras. Con capa no se pone.
    let b = m.bone("lexSoporte", "lexCuerpo", [0.0, 19.0, 2.4]);
    b.scales(caped(0.001, 1.0));
    let iron = plate_metal(SHELL, 0.42, 3);
    b.cube([-2.6, 16.0, 2.3], [5.2, 6.0, 0.9], &iron).cube([-1.7, 16.9, 3.1], [3.4, 4.2, 0.5], &solid(INK, 0.3, 4));
    for (x, y) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let root = [x * 2.0, 19.0 + y * 2.4, 3.0];
        let elbow = [x * 3.0, 19.0 + y * 3.2, 4.4];
        beam(b, root, elbow, BACK, [0.8, 0.8], 0.1, &iron);
        thorn(b, elbow, [x * 2.5, 19.0 + y * 2.7, 6.0], 0.75, 3, &iron);
        b.block(elbow, [0.95; 3], &brush(|s| if s.edge() { SHELL.at(0.7) } else { DISC.glow(0.55) }));
    }
    let at = [0.0, 19.0, 6.6];
    let b = m.bone("lexAgujero", "lexCuerpo", at);
    // Con capa se aparta hacia arriba y hacia atrás; y siempre se rezaga un poco.
    b.moves(trail(3) * -0.05 + sin(life() * 43.0) * 0.2, caped(4.6, 0.0) + sin(life() * 67.0) * 0.45 - clamp(var("f"), -8.0, 18.0) * -0.1 - low() * 1.2, caped(1.9, 0.0) + min(pace(), 1.3) * 1.5 + winged(1.2, 0.0));
    b.rotates(min(pace(), 1.2) * 13.0 + sin(life() * 39.0) * 4.0, trail(2) * 0.8, "");
    b.scales(own(0));
    // La bola: negra del todo, sin sombra ninguna.
    let black = brush(|s| if s.w > 6 && s.edge() && chance(s.x, s.y, 5) > 0.72 { lit(0x2A0C04) } else { lit(0x010101) });
    for size in [[4.9, 3.3, 3.3], [3.3, 4.9, 3.3], [3.3, 3.3, 4.9], [4.3, 4.3, 3.0], [4.3, 3.0, 4.3], [3.0, 4.3, 4.3]] {
        b.block(at, size, &black);
    }
    // El aro de luz que la rodea, siempre de cara a quien mira por detrás.
    for z in [1.1, -1.1] {
        hoop(b, plus(at, [0.0, 0.0, z]), [2.75, 0.0, 0.0], [0.0, 2.75, 0.0], 16, [0.0, 1.0], [0.3, 0.42], |a| DISC.glow(if a.v.abs() < 0.4 { 0.99 } else { 0.8 }));
    }
    // El disco: cuatro anillos inclinados, cada uno a su velocidad.
    m.bone("lexDisco", "lexAgujero", at).turn([17.0, 0.0, -13.0]).rotates(sin(life() * 31.0) * 5.0, "", sin(life() * 27.0) * 5.0);
    for (i, (r, wide, tone, gap)) in [(3.45, 0.75, 0.99, 0.0), (4.35, 0.8, 0.78, 0.1), (5.3, 0.8, 0.55, 0.28), (6.25, 0.7, 0.32, 0.5)].into_iter().enumerate() {
        let f = i as f32;
        let b = m.bone(&format!("lexAnillo{i}"), "lexDisco", at);
        b.rotates("", life() * (150.0 - f * 27.0) + own(3) * (1.0 - f * 0.12), "");
        hoop(b, at, [r, 0.0, 0.0], [0.0, 0.0, r], 18, [0.0, 1.0], [0.3 - f * 0.035, wide], move |a| {
            let n = cloud(a.d * 0.45, f * 9.0, 21);
            if n < gap || (gap > 0.0 && chance((a.d * 4.0) as i32, (a.v * 2.0) as i32, 8 + i as u32) < gap * 0.35) { CLEAR } else { DISC.glow(tone + (n - 0.5) * 0.3) }
        });
    }
    // Dos destellos largos a los lados.
    let b = m.bone("lexDestello", "lexAgujero", at);
    b.motion.scale = [(1.0 + buzz(190.0, 0.0) * 0.13 + buzz(311.0, 40.0) * 0.08).to_string(), (1.0 + buzz(270.0, 10.0) * 0.2).to_string(), "1".into()];
    for k in [1.0, -1.0] {
        for (from, to, tall, tone) in [(2.6, 5.6, 0.62, 0.99), (5.6, 7.7, 0.4, 0.82), (7.7, 9.4, 0.2, 0.62)] {
            let b = of(&mut m, "lexDestello");
            b.block(plus(at, [k * (from + to) / 2.0, 0.0, 0.0]), [to - from, tall, 0.3], &plain(DISC.glow(tone)));
        }
    }
    // Lo que va cayendo dentro, en espiral.
    for i in 0..9 {
        let f = i as f32;
        let x = rest(life() * 0.34 + f / 9.0, 1.0);
        let far = (1.0 - &x) * 8.4 + 1.2;
        let turn = &x * &x * 760.0 + f * 137.0;
        let b = m.bone(&format!("lexPolvo{i}"), "lexDisco", at);
        b.moves(cos(&turn) * &far, sin(life() * 90.0 + f * 50.0) * 0.5 * (1.0 - &x), sin(&turn) * &far);
        b.scales(grown(min(&x * 5.0, 1.0) * (1.15 - &x)));
        b.block(at, [0.55; 3], &plain(DISC.glow([0.95, 0.7, 0.5][i % 3])));
    }
    // El punto blanco y el estallido: cuelgan aparte, para no encogerse con él.
    let b = m.bone("lexPunto", "lexCuerpo", at);
    b.moves("", caped(4.6, 0.0), caped(1.9, 0.0));
    b.scales(grown(own(1) * (1.0 + buzz(900.0, 0.0) * 0.12)));
    for (w, h) in [(1.1, 1.1), (6.4, 0.34), (0.34, 3.0), (2.0, 0.6)] {
        b.block(at, [w, h, 0.4 + h * 0.1], &plain(lit(0xFFFFFF)));
    }
    let m2 = m.bone("lexOndas", "lexCuerpo", at);
    m2.moves("", caped(4.6, 0.0), caped(1.9, 0.0)).rotates("20", "", "-13");
    let gone = own(2);
    wave_ring(&mut m, "lexOnda", "lexOndas", at, [[12.0, 0.0, 0.0], [0.0, 0.0, 12.0]], 0.5, DISC, pick(both(below(0.01, &gone), below(&gone, 0.985)), &gone, 0.001));
    burst(&mut m, "lexTrozo", "lexOndas", at, 14, 11.0, 0.7, [DISC.glow(0.9), DISC.glow(0.45)], gone);
    m
}

/// Mochila propulsora: dos depósitos con su llama, que empuja según lo que
/// hagas. A ratos prueba los motores, primero uno y luego otro, y a tope.
pub fn jetpack() -> Model {
    let mut m = base("body-jetpack", 5.6);
    let c = C.turn();
    // La fuerza de cada motor.
    let all = arc(&c, 0.56, 0.64, 0.84, 0.93) * 1.15;
    m.before.push(C.set(0, (arc(&c, 0.08, 0.12, 0.2, 0.26) + arc(&c, 0.4, 0.43, 0.46, 0.52) * 0.8 + &all) * C.now()));
    m.before.push(C.set(1, (arc(&c, 0.24, 0.28, 0.36, 0.42) + arc(&c, 0.48, 0.51, 0.54, 0.58) * 0.8 + &all) * C.now()));
    m.before.push(C.set(2, arc(&c, 0.52, 0.62, 0.84, 0.95) * C.now()));
    // Lo que empuja contigo: subiendo mucho, corriendo algo, agachado nada.
    m.before.push(C.set(3, clamp(0.34 + min(pace(), 1.3) * 0.42 * (1.0 - sea()) + clamp(var("f") * -0.13, 0.0, 1.0) * air() + clamp(var("f") * 0.05, 0.0, 0.5) * air() + kick(0) * 0.9 + sea() * 0.35 - low() * 0.24, 0.06, 1.7)));
    presses(&mut m, 6);
    straps(&mut m, INK);
    slung(&mut m, [0.0, 16.5, 4.0], true, M::N(0.0), [M::N(0.0), winged(-1.0, 0.0), M::N(0.0)]);
    let hull = brush(|s| {
        let [u, v] = skin(s);
        let up = s.uv()[1];
        // Franja roja, juntas y un brillo a lo largo.
        let shine = if s.face.side() && s.x == 1 { 0.3 } else { 0.0 };
        let edge = if s.y == 0 { 0.2 } else if s.y == s.h - 1 { -0.15 } else { 0.0 };
        if s.face.side() && s.h > 10 && (0.2..0.32).contains(&up) {
            return RED.at(0.5 + shine + daylight(s.face));
        }
        let seam = s.h > 10 && s.face.side() && ((up - 0.62).abs() < 0.03);
        SHELL.at(0.5 + daylight(s.face) + shine + edge - if seam { 0.3 } else { 0.0 } + (chance((u * 4.0) as i32, (v * 4.0) as i32, 4) - 0.5) * 0.08)
    });
    let dark = plate_metal(SHELL, 0.3, 5);
    let trim = plate_metal(SHELL, 0.74, 7);
    // El centro: dos tubos y el indicador. Con capa no se pone, y los depósitos
    // se separan: entre los dos se ve su dibujo.
    let b = m.bone("lexCentro", "lexColgada", [0.0, 17.0, 3.75]);
    b.scales(caped(0.001, 1.0));
    b.block([0.0, 19.3, 3.75], [4.6, 0.8, 0.8], &dark).block([0.0, 14.2, 3.75], [4.6, 0.6, 0.6], &dark);
    b.block([0.0, 19.3, 4.1], [2.4, 2.2, 1.2], &trim).block([0.0, 19.3, 4.75], [1.7, 1.5, 0.3], &brush(|s| {
        // Un nivel que sube y baja.
        let on = s.h - 1 - s.y <= (s.time * 8.0) as i32 % 5 || s.y >= s.h - 2;
        if s.edge() { SHELL.at(0.1) } else if on { PLASMA.glow(0.7) } else { PLASMA.at(0.0) }
    }));
    for (k, side) in SIDES {
        let x = k * 4.15;
        let me = format!("lexMotor{side}");
        let push = if k > 0.0 { own(0) } else { own(1) };
        let b = m.bone(&me, "lexColgada", [x, 19.0, 4.4]);
        b.moves(&push * buzz(2700.0, k * 60.0) * 0.12 + caped(k * 0.95, 0.0), &push * (0.35 + buzz(3100.0, k * 20.0) * 0.1), "");
        b.rotates(min(pace(), 1.2) * 5.0, "", (own(2) * -5.0 - low() * 4.0) * k);
        // El depósito, de ocho lados.
        b.block([x, 16.4, 4.5], [2.5, 6.6, 1.5], &hull).block([x, 16.4, 4.5], [1.5, 6.6, 2.5], &hull).block([x, 16.4, 4.5], [2.1, 6.8, 2.1], &hull);
        b.block([x, 20.1, 4.5], [1.7, 0.7, 1.7], &trim).block([x, 20.7, 4.5], [0.9, 0.7, 0.9], &plain(lit(0xFF3B30)));
        b.block([x, 18.4, 4.5], [2.7, 0.5, 2.7], &trim).block([x, 13.7, 4.5], [2.7, 0.5, 2.7], &trim);
        // La tobera, que se abre.
        b.block([x, 12.7, 4.5], [1.4, 0.8, 1.4], &dark).block([x, 12.0, 4.5], [2.0, 0.8, 2.0], &dark).block([x, 11.35, 4.5], [2.6, 0.7, 2.6], &trim);
        b.block([x, 11.02, 4.5], [1.7, 0.1, 1.7], &plain(lit(0xFFB45A)));
        // El alerón, que se despliega para la prueba.
        let hinge = [x + k * 1.25, 17.4, 4.6];
        let b = m.bone(&format!("lexAleron{side}"), &me, hinge);
        b.rotates("", own(2) * (k * -8.0), (own(2) * -34.0 - air() * 16.0 + low() * 6.0) * k);
        cutout(b, hinge, [0.0; 3], [[-3.4, -4.6], [3.4, 1.4]], 0.0, 0.45, GRAIN, move |[x, y], _| {
            let u = x * k;
            let (top, bottom) = (1.1 - u * 1.25, -1.6 - u * 0.95);
            if u < 0.0 || y > top || y < bottom || u > 2.6 { CLEAR } else if top - y < 0.4 || u > 2.2 { RED.at(0.62) } else { SHELL.at(0.5 - u * 0.05) }
        });
        // La llama: hacia abajo, y más larga cuanto más empuja.
        let mouth = [x, 11.0, 4.5];
        let b = m.bone(&format!("lexLlama{side}"), &me, mouth).turn([180.0, 0.0, 0.0]);
        let much = own(3) + &push * 1.25;
        b.motion.scale = [(0.72 + min(&much, 1.4) * 0.34 + buzz(1300.0, k * 40.0) * 0.04).to_string(), (&much * (1.0 + buzz(1700.0, k * 70.0) * 0.1)).to_string(), (0.72 + min(&much, 1.4) * 0.34).to_string()];
        flame(b, mouth, 2.5, 6.4, PLASMA, if k > 0.0 { 4 } else { 11 });
        // El humo, que se queda atrás.
        for i in 0..4 {
            let f = i as f32;
            let x = rest(life() * 1.3 + f / 4.0 + if k > 0.0 { 0.0 } else { 0.13 }, 1.0);
            let from = plus(mouth, [0.0, -3.4, 0.0]);
            let b = m.bone(&format!("lexHumo{side}{i}"), "lexCuerpo", from);
            b.moves(sin(&x * 300.0 + f * 90.0) * 0.9, &x * -4.4, &x * (1.6 + min(pace(), 1.3) * 7.0));
            b.rotates("", &x * 160.0, &x * 120.0);
            b.scales(grown(min(own(3) * 0.8 + &push, 1.3) * (0.35 + &x * 1.1) * min((1.0 - &x) * 3.0, 1.0) * clamp((&much - 0.45) * 3.0, 0.0, 1.0)));
            b.block(from, [1.2; 3], &plain([rgb(0x5A5F6C), rgb(0x7C8290)][i % 2]));
        }
    }
    m
}
