//! El agujero negro: un cubo de negro absoluto con su halo de luz doblada y un
//! disco inclinado que le pasa por delante. Cuando te paras sube sobre tu cabeza y
//! va creciendo, hasta que se lo traga todo y revienta.

use super::brain::{Act, Nature, Star};
use super::kit::*;
use super::rig::*;
use super::{Pet, pet, shines, temper};
use crate::model::Model;
use crate::paint::{CLEAR, Ramp, brush, chance, lit};

const VOID: Beast = Beast { core: [0.0, 4.6], size: 0.7, ..PLAIN };
/// De lo que se está tragando a lo que brilla: naranja claro, crema y blanco.
const LIGHT: Ramp = Ramp([0xC96F2E, 0xF0A452, 0xFFCF8C, 0xFFE9C2, 0xFFF8E6, 0xFFFFFF]);
const HALO: f32 = 5.7;

fn black_hole() -> Model {
    let at = mid(VOID.core);
    let mut m = Model::new();
    root(&mut m, VOID.size);
    m.bone("petCuerpo", "lexPet", at).moves("", q(BODY_Y), "").rotates(q(BODY_P), q(BODY_W), q(BODY_R));

    // El cubo, con las aristas comidas: no refleja nada.
    m.bone("petCubo", "petCuerpo", at).rotates(qx(HEAD_P, 0.8), qx(HEAD_W, 0.9), q(HEAD_R)).scales(q(REAR_P)).glows();
    let black = brush(|s| lit(if s.edge() && s.w > 8 && s.h > 8 { 0x0D0813 } else { 0x010002 }));
    let c = of(&mut m, "petCubo");
    for size in [[7.4, 6.2, 6.2], [6.2, 7.4, 6.2], [6.2, 6.2, 7.4], [6.9, 6.9, 6.2], [6.9, 6.2, 6.9], [6.2, 6.9, 6.9]] {
        c.block(at, size, &black);
    }
    // La cara, de cuatro píxeles: dos ojos rasgados y una mueca.
    m.bone("petCabeza", "petCubo", at);
    let cream = |c: u32| dot(lit(c));
    stare(&mut m, "", [1.5, at[1] + 1.5, -3.8], [1.7, 0.95, 0.24], [0.0, 0.0, -20.0], &brush(|s| lit(if s.y == 0 { 0xFFFFFF } else { 0xFFEBC4 })), &black);
    let c = of(&mut m, "petCabeza");
    for (x, y) in [(-1.25, 0.32), (-0.75, 0.0), (-0.25, 0.0), (0.25, 0.0), (0.75, 0.0), (1.25, 0.32)] {
        c.block([x, at[1] - 0.45 + y, -3.8], [0.52, 0.42, 0.24], &cream(0xFFEBC4));
    }
    // Al rugir se abre una boca de luz.
    m.bone("petFauces", "petCabeza", [0.0, at[1] - 0.4, -3.8]).motion.scale = ["1".into(), q(JAW), "1".into()];
    of(&mut m, "petFauces").block([0.0, at[1] - 0.6, -3.86], [2.9, 1.9, 0.3], &brush(|s| lit(if s.edge() { 0xFFF3D8 } else { 0x7A2C08 })));

    // El halo: dos vueltas de píxeles, la de fuera rota, siempre de cara.
    m.bone("petHalo", "petCuerpo", at).rotates(qx(HEAD_P, 0.5), qx(HEAD_W, 0.7), qx(TURN, 0.25)).scales(q(REAR_P)).glows();
    let c = of(&mut m, "petHalo");
    let put = |c: &mut crate::model::Bone, a: f32, r: f32, size: [f32; 3], color: u32| {
        let (s, k) = a.to_radians().sin_cos();
        tilted(c, [at[0] + s * r, at[1] + k * r, 0.3], size, [0.0, 0.0, -a], &dot(lit(color)));
    };
    for i in 0..28 {
        let dice = chance(i, 1, 3);
        put(c, i as f32 * 360.0 / 28.0, HALO, [1.36, 0.95, 0.9], if dice < 0.45 { 0xFFFFFF } else if dice < 0.85 { 0xFFF4DA } else { 0xFFDFA8 });
        // Los sueltos: unos sí y otros no, cada uno a su distancia.
        if chance(i, 2, 5) > 0.44 {
            let far = 0.95 + chance(i, 3, 7) * 0.9;
            put(c, i as f32 * 360.0 / 28.0 + 5.0, HALO + far, [0.8, 0.7, 0.7], if far > 1.45 { 0xFFC67A } else { 0xFFEBC4 });
        }
    }

    // El disco: inclinado, le cruza por delante. Tres capas que giran a distinto
    // paso, macizas por dentro y rotas en píxeles por el borde.
    m.bone("petDiscoEje", "petCuerpo", at).turn([21.0, 0.0, 12.0]).rotates("math.sin(query.life_time * 47) * 3", "", "math.cos(query.life_time * 39) * 4");
    for (n, (name, speed, far, from, y)) in [("petDisco", 1.0, 10.6, 0.36, 0.0), ("petDiscoB", 2.0, 7.6, 0.44, 0.34), ("petDiscoC", 0.5, 12.6, 0.62, -0.3)].into_iter().enumerate() {
        let b = m.bone(name, "petDiscoEje", at).rotates("", qx(TURN, speed), "");
        b.motion.scale = [q(REAR_W), "1".into(), q(REAR_W)];
        b.glow = true;
        disc(b, [at[0], at[1] + y, at[2]], far, move |r, a, s| {
            let dice = |k: f32, seed: u32| chance((s.at[0] * k).floor() as i32, (s.at[2] * k).floor() as i32, seed + n as u32);
            // Dos brazos que se enroscan hacia dentro.
            let arm = (a.to_radians() * 2.0 + r * 9.0).sin() * 0.5 + 0.5;
            let t = (r - from) / (1.0 - from);
            let gone = [(t - 0.5 - arm * 0.3).max(0.0) * 2.4, (t - 0.55 - arm * 0.25).max(0.0) * 2.6, 0.4 + t * 0.5 - arm * 0.3][n];
            if t < 0.0 || dice(1.0, 11) < gone || dice(2.0, 31) < gone * 0.7 {
                return CLEAR;
            }
            LIGHT.glow([1.0 - t * 0.72, 1.12 - t * 0.5, 0.56 - t * 0.5][n] + arm * 0.12 + (dice(1.0, 51) - 0.5) * 0.12)
        });
    }
    // Lo que se está tragando: pedazos que dan vueltas, cada uno a su distancia.
    m.bone("petRonda", "petDiscoEje", at).rotates("", q(ORBIT), "").scales(q(OPEN));
    for (i, (a, d, y, w)) in [(0.0, 9.6, 0.5, 1.2), (52.0, 11.6, -0.4, 0.8), (118.0, 10.4, 0.7, 0.9), (171.0, 12.2, 0.1, 1.1), (226.0, 9.4, -0.6, 0.7), (283.0, 11.8, 0.5, 1.0), (322.0, 13.0, -0.2, 0.7)].into_iter().enumerate() {
        let p = around([at[0], at[1] + y, at[2]], a, d);
        let name = format!("petPedazo{i}");
        m.bone(&name, "petRonda", p).rotates(format!("query.life_time * {}", 90 + i * 37), format!("query.life_time * {}", 130 - i * 21), "");
        of(&mut m, &name).block(p, [w; 3], &dot(lit([0xFFF4DA, 0xFFD08A, 0xFFB060][i % 3])));
    }
    // El estallido: un destello y una corona de pedazos que sale en todas
    // direcciones.
    m.bone("petFuegoSol", "petCuerpo", at).rotates(qx(TURN, 1.0), qx(TURN, 2.0), "").scales(q(FIRE)).glows();
    for turn in [[0.0, 0.0, 0.0], [90.0, 0.0, 0.0], [0.0, 0.0, 90.0]] {
        let c = of(&mut m, "petFuegoSol");
        let from = c.cubes.len();
        disc(c, at, 12.0, |r, a, _| {
            let ray = ((a / 30.0).rem_euclid(1.0) - 0.5).abs() * 2.0;
            if r > 0.3 + (1.0 - ray) * 0.7 { CLEAR } else { LIGHT.glow(1.15 - r * 0.8) }
        });
        for c in &mut c.cubes[from..] {
            (c.pivot, c.rotation) = (at, turn);
        }
    }
    for i in 0..16 {
        let (a, up) = (i as f32 * 22.5, [0.0, 0.34, -0.16, 0.6][i % 4]);
        let (s, k) = a.to_radians().sin_cos();
        let (far, w) = (17.0 + 6.0 * chance(i as i32, 9, 3), 1.3 + 0.9 * chance(i as i32, 5, 3));
        let name = format!("petFuegoOnda{i}");
        let b = m.bone(&name, "petCuerpo", at).moves(format!("{} * {:.2}", q(STAR), s * far), format!("{} * {:.2}", q(STAR), up * far), format!("{} * {:.2}", q(STAR), k * far));
        b.rotates(format!("query.life_time * {}", 260 + i * 31), format!("query.life_time * {}", 360 - i * 23), "").scales(format!("math.sin({} * 180)", q(STAR))).glows();
        b.block(at, [w; 3], &dot(lit([0xFFFFFF, 0xFFEBC4, 0xFFCF8C, 0xFFB060][i % 4])));
    }
    m
}

const COSMIC: &[(Act, f32)] = &[(Act::Roar, 1.0), (Act::Loop, 0.8), (Act::Flutter, 0.9), (Act::Circle, 1.0)];

pub static ALL: [Pet; 1] = [pet("pet-blackhole", "Agujero Negro", shines(temper(Nature::Flyer, COSMIC, 1.2, 1.25, 0.19), Star::Burst, 24.0), Rig::Spirit(VOID), black_hole)];
