//! Las alas pequeñas: más nerviosas que las grandes, como las de una cría. Igual que
//! ellas, aletean casi siempre y cada cierto tiempo hacen lo suyo, que en ninguna
//! es lo mismo.

use super::*;

/// Cría de dragón: aletea casi el doble de deprisa que un adulto.
const PUP: Flap = Flap { pace: 1.7, rest: 32.0, close: 23.0, raise: 13.0, fold: 14.0, fan: 19.0, curl: 11.0, lag: 28.0, skew: 18.0, ..DRAKE };
/// Murciélago: muy deprisa y con todo el recorrido.
const FLIT: Flap = Flap { pace: 2.5, rest: 27.0, close: 22.0, raise: 17.0, fold: 13.0, fan: 18.0, curl: 9.0, lag: 24.0, skew: -14.0, ..DRAKE };
/// Pájaro pequeño.
const CHICK: Flap = Flap { pace: 1.35, rest: 32.0, close: 19.0, raise: 11.0, fold: 10.0, fan: 15.0, curl: 10.0, lag: 34.0, ..PLUME };
/// Suelto y pequeño.
const MOTE: Flap = Flap { pace: 1.15, rest: 29.0, close: 13.0, raise: 9.0, fan: 20.0, curl: 14.0, ..FLOAT };

/// En el aire, con el ritmo que se diga.
fn gust(pace: f32, lag: f32, skew: f32) -> M {
    wave(pace, lag, skew) * fly()
}

/// Dragón negro: se despereza, un ala y luego la otra, y se sacude entero.
pub fn coal(k: f32) -> Dance {
    let (a, mine) = if k > 0.0 { (0.02, 1) } else { (0.27, 2) };
    let (yawn, shiver) = (own(mine), own(3));
    let c = turn();
    let air = |lag: f32| gust(2.0, lag, 16.0);
    PUP.on(Dance {
        before: vec![(mine, arc(&c, a, a + 0.13, a + 0.27, a + 0.34)), (3, arc(&c, 0.68, 0.71, 0.88, 0.97))],
        close: mix!(1: 38.0 - &yawn * 33.0 + &shiver * buzz(1500.0, 0.0) * 13.0, 14.0 + air(0.0) * 26.0, 58.0, 12.0 + wave(1.8, 0.0, 16.0) * 15.0) - kick(0) * 12.0,
        raise: mix!(1: &yawn * 25.0 + &shiver * buzz(1500.0, -70.0) * 9.0 - 3.0, 12.0 + air(-65.0) * 18.0, -50.0, -36.0) - kick(0) * 34.0 + kick(2) * 12.0,
        fold: mix!(2: 6.0 - &yawn * 24.0 - &shiver * buzz(1500.0, 30.0) * 8.0, -10.0 - air(24.0) * 9.0, 100.0, -4.0),
        back: mix!(2: 0.0, air(34.0) * 5.0, 0.0, wave(1.8, 34.0, 16.0) * 13.0),
        fan: each(move |p| mix!(3: own(mine) * (0.85 + buzz(1900.0, p.odd()) * 0.07) - 0.2, 0.45 - air(60.0 + p.f() * 17.0) * 0.35, -1.1, -0.4) + kick(1) * 0.3),
        bend: each(move |p| mix!(3: own(mine) * -8.0 + own(3) * buzz(1500.0, 80.0 + p.f() * 25.0) * 9.0, 0.0, 2.0, wave(1.8, 60.0 + p.f() * 20.0, 16.0) * 20.0)),
        ..calm(4.6)
    })
}

/// Brasas: un fuelle. Sopla tres veces, cada vez más fuerte, y se queda abierta
/// chisporroteando.
pub fn ember(_: f32) -> Dance {
    let (breath, blaze) = (own(1), own(2));
    let c = turn();
    let puff = |a: f32, b: f32, much: f32| arc(&turn(), a, a + (b - a) * 0.66, a + (b - a) * 0.72, b) * much;
    let air = |lag: f32| gust(1.6, lag, 18.0);
    Flap { pace: 1.5, fold: 17.0, ..PUP }.on(Dance {
        before: vec![(1, puff(0.0, 0.21, 0.5) + puff(0.21, 0.41, 0.76) + puff(0.41, 0.59, 1.0)), (2, rise(&c, 0.56, 0.6) - rise(&c, 0.84, 1.0))],
        close: mix!(1: 26.0 + &breath * 38.0 - &blaze * 20.0, 16.0 + air(0.0) * 24.0, 62.0, 12.0 + wave(1.5, 0.0, 0.0) * 13.0) - kick(0) * 10.0,
        raise: mix!(1: 4.0 - &breath * 15.0 + &blaze * 19.0, 10.0 + air(-65.0) * 17.0, -48.0, -36.0) - kick(0) * 26.0 + kick(1) * 16.0,
        fold: mix!(2: &breath * 32.0 - &blaze * 17.0, -8.0, 98.0, -2.0),
        fan: each(move |p| mix!(3: 0.3 - own(1) * 0.95 + own(2) * (0.55 + buzz(2300.0, p.odd()) * 0.09), 0.4 - gust(1.6, 60.0 + p.f() * 17.0, 18.0) * 0.3, -1.1, -0.4)),
        bend: each(move |p| now() * own(2) * buzz(2700.0, p.odd()) * 6.0 + at(3, [0.0, 2.0, 2.0, 10.0])),
        whole: 1.0 + now() * (&blaze * 0.12 - &breath * 0.1),
        shake: 1.3,
        ..calm(4.4)
    })
}

/// Escarcha: se queda helada a media batida, cruje dos veces y rompe el hielo de
/// una sacudida.
pub fn rime(_: f32) -> Dance {
    let (ice, crack, free) = (own(1), own(2), own(3));
    let c = turn();
    let snap = |a: f32| pick(below(turn(), a), 0.0, exp((turn() - a) * -24.0));
    let air = |lag: f32| gust(1.8, lag, 22.0);
    Flap { pace: 1.6, fan: 23.0, ..PUP }.on(Dance {
        before: vec![(1, rise(&c, 0.0, 0.06) - rise(&c, 0.6, 0.64)), (2, (snap(0.24) + snap(0.43)) * now()), (3, arc(&c, 0.6, 0.63, 0.82, 0.96) * now())],
        close: mix!(1: 30.0 - &ice * 22.0, 12.0 + air(0.0) * 22.0, 66.0, 8.0 + wave(1.3, 0.0, 0.0) * 9.0) + &crack * buzz(3100.0, 0.0) * 4.0 + &free * buzz(1350.0, 0.0) * 17.0,
        raise: mix!(1: &ice * 17.0, 14.0 + air(-65.0) * 15.0, -52.0, -40.0) - &crack * 7.0 + &free * buzz(1350.0, -70.0) * 12.0 - kick(0) * 22.0,
        fold: mix!(2: &ice * -15.0, -12.0, 106.0, -6.0) + &crack * 14.0 - &free * buzz(1350.0, 30.0) * 9.0,
        fan: each(move |p| mix!(3: own(1) * 0.75, 0.55, -1.2, -0.5) - own(2) * 0.4 - own(3) * buzz(1350.0, 60.0 + p.f() * 22.0) * 0.3),
        bend: each(move |p| mix!(3: own(1) * -5.0, 4.0, 0.0, wave(1.3, 60.0 + p.f() * 30.0, 0.0) * 12.0) + (own(2) * 5.0 + exp(since() * -4.5) * 6.0) * buzz(2900.0, p.odd())),
        bounce: 0.7,
        shake: 0.8,
        ..calm(4.6)
    })
}

/// Veneno: se balancea despacio, un ala arriba y otra abajo, y muerde dos veces.
pub fn venom(k: f32) -> Dance {
    let (sway, bite) = (own(1), own(2));
    let c = turn();
    let jaw = |a: f32| arc(&turn(), a, a + 0.07, a + 0.075, a + 0.11);
    let air = |lag: f32| gust(1.9, lag, 14.0);
    Flap { pace: 1.45, curl: 15.0, lag: 40.0, ..PUP }.on(Dance {
        before: vec![(1, arc(&c, 0.0, 0.1, 0.56, 0.66)), (2, jaw(0.68) + jaw(0.82))],
        close: mix!(1: 28.0 + &bite * 34.0 + &sway * sin(turn() * 1080.0) * (9.0 * k), 13.0 + air(0.0) * 25.0, 60.0, 12.0 + wave(1.6, 0.0, 0.0) * 14.0),
        raise: mix!(1: &sway * sin(turn() * 1080.0) * (21.0 * k) + 4.0 - &bite * 10.0, 13.0 + air(-65.0) * 17.0, -49.0, -37.0) - kick(0) * 28.0 + kick(1) * 12.0,
        fold: mix!(2: &sway * sin(turn() * 1080.0 - 45.0) * (-15.0 * k) + &bite * 26.0 - 4.0, -9.0, 101.0, -4.0),
        fan: each(move |p| mix!(3: own(1) * (0.35 + sin(turn() * 1080.0 - 90.0 - p.f() * 35.0) * 0.3) - own(2) * 1.0 + 0.2, 0.45, -1.15, -0.45)),
        bend: each(move |p| mix!(3: own(1) * sin(turn() * 1080.0 - 110.0 - p.f() * 35.0) * 17.0 + own(2) * 14.0, wave(1.9, p.f() * 30.0, 0.0) * 6.0, 3.0, wave(1.6, 60.0 + p.f() * 35.0, 0.0) * 18.0)),
        ..calm(5.4)
    })
}

/// Demonio: da cuatro palmadas a tu espalda y las lanza hacia arriba.
pub fn imp(_: f32) -> Dance {
    let (clap, up) = (own(1), own(2));
    let c = turn();
    let palm = 0.5 - cos(rise(&c, 0.0, 0.6) * 1440.0) * 0.5;
    let air = |lag: f32| gust(2.2, lag, -20.0);
    Flap { pace: 1.75, close: 18.0, raise: 15.0, fold: 17.0, fan: 24.0, curl: 9.0, lag: 26.0, skew: -20.0, ..PUP }.on(Dance {
        before: vec![(1, arc(&c, 0.0, 0.05, 0.56, 0.6) * palm), (2, rise(&c, 0.58, 0.63) - rise(&c, 0.8, 1.0))],
        close: mix!(1: 26.0 + &clap * 57.0 - &up * 20.0, 12.0 + air(0.0) * 26.0, 66.0, 13.0 + wave(1.8, 0.0, 0.0) * 14.0) - kick(0) * 12.0,
        raise: mix!(1: 4.0 + &up * 29.0, 16.0 + air(-65.0) * 19.0, -54.0, -38.0) + kick(0) * 15.0 - kick(2) * 18.0,
        fold: mix!(2: &clap * 12.0 - &up * 18.0, -12.0, 110.0, -4.0),
        fan: each(move |p| mix!(3: 0.35 - own(1) * 0.7 + own(2) * (0.45 + buzz(2100.0, p.odd()) * 0.06), 0.55, -1.3, -0.5)),
        bend: each(move |p| mix!(3: own(1) * -9.0 - own(2) * 9.0, gust(2.2, 60.0, -20.0) * 8.0, 5.0, wave(1.8, 60.0 + p.f() * 30.0, 0.0) * 14.0)),
        shake: 1.3,
        ..calm(4.4)
    })
}

/// Murciélago: se cuelga envuelto en ellas, asoma por una, luego por la otra, y sale
/// revoloteando.
pub fn bat(k: f32) -> Dance {
    let (from, mine) = if k > 0.0 { (0.2, 1) } else { (0.36, 2) };
    let c = turn();
    // Lo envuelta que está cada una: se abre un poco al asomarse.
    let (wrap, flee) = (own(mine), own(3));
    let quick = |lag: f32| buzz(1500.0, -lag);
    let air = |lag: f32| gust(3.0, lag, -14.0);
    FLIT.on(Dance {
        before: vec![(mine, arc(&c, 0.0, 0.09, 0.54, 0.57) - arc(&c, from, from + 0.04, from + 0.1, from + 0.13) * 0.62), (3, arc(&c, 0.55, 0.6, 0.9, 1.0))],
        close: mix!(1: 24.0 + &wrap * 40.0 + &flee * quick(0.0) * 22.0, 16.0 + air(0.0) * 24.0, 60.0, 14.0 + wave(2.2, 0.0, 0.0) * 14.0),
        raise: mix!(1: 4.0 - &wrap * 42.0 + &flee * (6.0 + quick(-70.0) * 19.0), 12.0 + air(-65.0) * 19.0, -46.0, -36.0) - kick(0) * 20.0,
        fold: mix!(2: &wrap * 84.0 - &flee * (4.0 + quick(30.0) * 18.0), -6.0 - air(30.0) * 12.0, 96.0, -2.0),
        fan: each(move |p| mix!(3: own(mine) * -1.05 - own(3) * buzz(1500.0, -60.0 - p.f() * 22.0) * 0.35 + 0.15, 0.35 - gust(3.0, 60.0 + p.f() * 20.0, -14.0) * 0.4, -1.1, -0.5)),
        bend: each(move |p| mix!(3: own(3) * buzz(1500.0, -85.0 - p.f() * 22.0) * 13.0, gust(3.0, 80.0 + p.f() * 20.0, -14.0) * 10.0, 4.0, wave(2.2, 60.0 + p.f() * 30.0, 0.0) * 15.0)),
        shake: 1.4,
        ..calm(5.0)
    })
}

/// Huesos: cuenta con los dedos. Los pliega uno a uno con un chasquido, los suelta de
/// golpe y castañetea.
pub fn ribs(_: f32) -> Dance {
    let go = own(2);
    let c = turn();
    // Se pasa y se asienta.
    let click = |a: f32| {
        let t = max(turn() - a, 0.0) * 6.0;
        1.0 - exp(&t * -10.0) * cos(&t * 900.0)
    };
    let air = |lag: f32| gust(1.8, lag, 0.0);
    Flap { pace: 1.4, lag: 40.0, skew: -20.0, ..PUP }.on(Dance {
        before: vec![(1, arc(&c, 0.62, 0.65, 0.84, 0.92) * now() + var("wb1") * abs(step(0.0)) * 0.5 + thump(0) * 0.8), (2, rise(&c, 0.0, 0.08) - rise(&c, 0.84, 1.0))],
        close: mix!(1: 32.0 - &go * 18.0, 22.0 + air(0.0) * 24.0, 48.0, 14.0 + wave(1.5, 0.0, 0.0) * 13.0),
        raise: mix!(1: &go * 13.0, 12.0 + air(-65.0) * 14.0, -58.0, -38.0) - kick(0) * 22.0,
        fold: mix!(2: &go * -8.0, -8.0 - air(40.0) * 10.0, 44.0, -2.0),
        fan: each(move |p| {
            // El de fuera, el primero.
            let shut = click(0.12 + p.f() * 0.14);
            let open = rise(&turn(), 0.58, 0.61);
            mix!(3: 0.45 - shut * (1.0 - &open) * 1.5, 0.35, -0.95, -0.4)
        }),
        bend: each(move |p| own(1) * buzz(3300.0, p.odd()) * 9.0 + mix!(3: click(0.12 + p.f() * 0.14) * (1.0 - rise(&turn(), 0.58, 0.61)) * 22.0, wave(1.8, p.f() * 60.0, 0.0) * 8.0, 10.0, wave(1.5, 50.0 + p.f() * 40.0, 0.0) * 15.0)),
        out: each(move |p| mix!(3: 0.0, 1.1 + drift(130.0, p.odd()) * 0.4, 0.0, 0.0) + thump(p.i) * 0.7),
        bounce: 1.2,
        shake: 1.6,
        ..calm(5.0)
    })
}

/// Cuervo: se ahueca. Las plumas se levantan en ola de dentro afuera, dos veces, y
/// termina con dos tirones secos.
pub fn crow(_: f32) -> Dance {
    let (puff, flick) = (own(1), own(2));
    let c = turn();
    // Por dónde va la ola en cada pluma: la de dentro, primero.
    let swell = |p: Piece, a: f32| {
        let a = a + (1.0 - p.t()) * 0.11;
        arc(&turn(), a, a + 0.06, a + 0.09, a + 0.17)
    };
    let air = |lag: f32| gust(2.4, lag, 14.0);
    Flap { pace: 1.5, close: 18.0, ..CHICK }.on(Dance {
        before: vec![(1, arc(&c, 0.0, 0.08, 0.2, 0.3) + arc(&c, 0.3, 0.38, 0.5, 0.6)), (2, arc(&c, 0.68, 0.7, 0.71, 0.77) + arc(&c, 0.8, 0.82, 0.83, 0.9))],
        close: mix!(1: 40.0 - &puff * 14.0 - &flick * 26.0, 16.0 + air(0.0) * 20.0, 66.0, 10.0 + wave(1.8, 0.0, 0.0) * 9.0),
        raise: mix!(1: &puff * 9.0 + &flick * 24.0 - 5.0, 12.0 + air(-65.0) * 16.0, -66.0, -62.0) - kick(0) * 22.0 + kick(2) * 12.0,
        fold: mix!(2: 12.0 - &puff * 8.0 - &flick * 24.0, -6.0 - air(30.0) * 10.0, 50.0, -6.0),
        fan: each(move |p| mix!(3: (swell(p, 0.0) + swell(p, 0.3)) * 0.8 + own(2) * 0.35, 0.35 - gust(2.4, 70.0 + (1.0 - p.t()) * 40.0, 14.0) * 0.3, 0.0, 0.0) + kick(1) * 0.25),
        shut: each(move |p| mix!(3: 0.42 - (swell(p, 0.0) + swell(p, 0.3)) * 0.42 - own(2) * 0.4, 0.0, 0.92, 0.85)),
        bend: each(move |p| mix!(3: (swell(p, 0.0) + swell(p, 0.3)) * -20.0 + own(2) * buzz(1900.0, p.odd()) * 7.0, var("f") * -0.6, 0.0, 5.0)),
        shake: 1.4,
        ..plumed(4.6)
    })
}

/// Halcón: se lanza en picado, cerradas y vibrando, y frena abriéndolas de golpe.
pub fn hawk(_: f32) -> Dance {
    let (dive, brake) = (own(1), own(2));
    let c = turn();
    let hard = |lag: f32| sin(rise(&turn(), 0.54, 0.96) * 1080.0 - lag);
    let air = |lag: f32| gust(1.5, lag, 14.0);
    Flap { pace: 1.25, close: 22.0, ..CHICK }.on(Dance {
        before: vec![(1, arc(&c, 0.0, 0.12, 0.46, 0.5)), (2, rise(&c, 0.47, 0.51) - rise(&c, 0.82, 1.0))],
        pitch: at(1, [4.0, 4.0, 10.0, 0.0]) + now() * &dive * -14.0,
        close: mix!(1: 32.0 + &dive * 40.0 - &brake * (22.0 - hard(0.0) * 14.0), 9.0 + air(0.0) * 24.0, 62.0, 8.0),
        raise: mix!(1: &dive * -34.0 + &brake * (15.0 + hard(-65.0) * 13.0), 12.0 + air(-65.0) * 15.0, -62.0, -62.0) - kick(0) * 34.0 + kick(2) * 10.0,
        fold: mix!(2: &dive * 28.0 - &brake * (8.0 + hard(30.0) * 8.0), -9.0, 48.0, -7.0),
        fan: each(move |p| mix!(3: own(2) * (0.6 - sin(rise(&turn(), 0.54, 0.96) * 1080.0 - 80.0) * 0.25), 0.45 + drift(80.0, p.odd()) * 0.08, 0.0, 0.0)),
        shut: each(|_| mix!(3: own(1) * 0.9, 0.0, 0.9, 0.9)),
        bend: each(move |p| (1.0 - p.t()) * mix!(3: own(2) * -14.0, -11.0, 0.0, 0.0) + now() * own(1) * buzz(2500.0, p.odd()) * 3.5),
        ..plumed(4.8)
    })
}

/// Fuego de alma: se queda en rescoldos y se enciende pluma a pluma, como una fila de
/// antorchas.
pub fn soul(_: f32) -> Dance {
    let low = own(1);
    let c = turn();
    // Cuándo prende cada una: de dentro hacia fuera.
    let when = |p: Piece| 0.24 + (1.0 - p.t()) * 0.3;
    let air = |lag: f32| gust(1.7, lag, 16.0);
    let base = Flap { pace: 1.3, curl: 12.0, ..CHICK }.on(Dance {
        before: vec![(1, rise(&c, 0.0, 0.16) - rise(&c, 0.62, 0.9))],
        close: mix!(1: 32.0 - rise(&c, 0.24, 0.6) * &low * 20.0 + (1.0 - rise(&c, 0.24, 0.5)) * &low * 20.0, 14.0 + air(0.0) * 24.0, 62.0, 10.0 + wave(1.5, 0.0, 16.0) * 8.0),
        raise: mix!(1: rise(&c, 0.24, 0.6) * &low * 16.0 - (1.0 - rise(&c, 0.24, 0.5)) * &low * 12.0, 13.0 + air(-65.0) * 16.0, -62.0, -60.0) - kick(0) * 22.0,
        fold: at(2, [0.0, -9.0, 47.0, -6.0]),
        shut: each(|_| at(3, [0.0, 0.0, 0.85, 0.7])),
        size: each(move |p| {
            let lit = rise(&turn(), when(p), when(p) + 0.03);
            let flare = arc(&turn(), when(p), when(p) + 0.03, when(p) + 0.05, when(p) + 0.22);
            1.0 - now() * own(1) * (1.0 - lit) * 0.55 + now() * flare * 0.42 + arc(&since(), p.t() * 0.12, 0.08 + p.t() * 0.12, 0.2 + p.t() * 0.12, 0.7) * 0.25 + buzz(700.0 + p.f() * 60.0, p.odd()) * 0.05
        }),
        ..plumed(4.8)
    });
    let (fan, bend) = (base.fan.clone(), base.bend.clone());
    Dance {
        // Lenguas de fuego: cada una a su aire.
        fan: each(move |p| fan(p) + buzz(470.0 + p.f() * 41.0, p.odd()) * buzz(290.0 + p.f() * 23.0, p.odd() * 2.0) * 0.16),
        bend: each(move |p| bend(p) + buzz(560.0 + p.f() * 43.0, p.odd()) * 5.0),
        ..base
    }
}

/// Esquirlas: laten como un corazón, dos golpes cada vez, y al tercero dan una vuelta
/// sobre sí mismas.
pub fn shards(_: f32) -> Dance {
    let beat = own(1);
    let pulse = |a: f32| arc(&turn(), a, a + 0.025, a + 0.03, a + 0.1) + arc(&turn(), a + 0.085, a + 0.11, a + 0.115, a + 0.21) * 0.65;
    MOTE.on(Dance {
        before: vec![(1, pulse(0.03) + pulse(0.27) + pulse(0.51) * 1.35)],
        close: at(1, [28.0, 20.0, 54.0, 8.0]) - now() * &beat * 9.0,
        raise: at(1, [2.0, 8.0, -18.0, -50.0]) + now() * &beat * 5.0,
        whole: 1.0 + now() * &beat * 0.07,
        out: each(move |p| now() * own(1) * (2.4 + (p.i % 2) as f32 * 0.9) + at(3, [0.5, 1.2, -0.7, 0.2]) + kick(p.i % 4) * 1.4),
        lift: each(move |p| drift(90.0, p.odd()) * at(3, [0.5, 0.7, 0.1, 0.2]) - kick(p.i % 4) * 1.0),
        depth: each(move |p| at(3, [0.0, 0.0, 0.4, 0.0]) + now() * own(1) * (p.i % 3) as f32 * 0.5),
        // Vueltas enteras: empieza y acaba en el mismo sitio.
        twist: each(move |p| rise(&turn(), 0.52 + p.f() * 0.03, 0.8 + p.f() * 0.03) * now() * 360.0 + rise(&since(), p.f() * 0.04, 0.6 + p.f() * 0.04) * pick(below(since(), 1.0), 360.0, 0.0)),
        fan: each(move |_| at(3, [0.1, 0.3, 0.0, 0.0]) + now() * own(1) * 0.2),
        shut: each(|_| at(3, [0.0, 0.0, 0.7, 0.65])),
        bounce: 0.6,
        ..calm(4.8)
    })
}

/// Kunáis: malabares. Suben por turnos, dan la vuelta entera y vuelven a su sitio.
pub fn kunais(k: f32) -> Dance {
    let from = if k > 0.0 { 0.03 } else { 0.1 };
    let when = move |p: Piece| from + p.f() * 0.15;
    let hop = move |p: Piece| arc(&turn(), when(p), when(p) + 0.1, when(p) + 0.11, when(p) + 0.23);
    Flap { pace: 1.2, close: 14.0, raise: 8.0, fan: 17.0, lag: 58.0, ..MOTE }.on(Dance {
        close: at(1, [28.0, 18.0, 48.0, 8.0]) - hit() * 30.0,
        raise: at(1, [2.0, 10.0, -54.0, -58.0]) - kick(0) * 12.0,
        lift: each(move |p| now() * hop(p) * 5.2 + wave(1.4, p.f() * 100.0, 0.0) * (at(3, [0.4, 0.4, 0.1, 0.2]) + var("wn3") * 0.4)),
        out: each(move |p| now() * hop(p) * 1.2 + hit() * (4.5 - p.f() * 0.9) + arc(&since(), p.f() * 0.05, 0.14 + p.f() * 0.05, 0.26, 0.6) * 3.4 + at(3, [0.2, 0.5, -0.6, 0.3])),
        depth: each(move |p| now() * hop(p) * 1.6),
        swing: each(move |p| rise(&turn(), when(p), when(p) + 0.22) * now() * 360.0),
        fan: each(|_| at(3, [0.0, 0.3, 0.0, 0.0])),
        shut: each(|_| at(3, [0.0, 0.0, 0.85, 0.8])),
        bounce: 0.7,
        shake: 0.8,
        ..calm(5.0)
    })
}

/// Chispa: un cortocircuito. Salta de un ala a la otra cada vez más deprisa, y al
/// final se encienden las dos con un chispazo.
pub fn spark(k: f32) -> Dance {
    let (s, c) = (if k > 0.0 { 0 } else { 5 }, turn());
    let (on, zap, at_random) = (own(s + 1), own(s + 2), own(s + 3));
    let jump = |much: f32, from: f32| sin(&at_random * from) * much;
    let air = |lag: f32| gust(2.0, lag, 0.0);
    Flap { pace: 1.6, close: 18.0, raise: 11.0, ..MOTE }.on(Dance {
        before: vec![
            // Cuál de las dos: cada vuelta dura menos que la anterior.
            (s, sin(&c * &c * 5200.0) * k),
            (s + 1, pick(below(&c, 0.7), pick(below(0.0, own(s)), 1.0, 0.0), 1.0)),
            (s + 2, max(pick(below(&c, 0.7), 0.0, exp((&c - 0.7) * -9.0)) * now(), exp(since() * -4.5))),
            (s + 3, floor(life() * 14.0) + k),
        ],
        whole: 1.0 - now() * (1.0 - &on) * 0.72 + &zap * 0.42 - at(1, [0.0, 0.0, 0.35, 0.2]),
        close: mix!(1: 30.0, 14.0 + air(0.0) * 22.0, 52.0, 12.0) + jump(6.0, 151.0) - &zap * 14.0,
        raise: mix!(1: 2.0, 10.0 + air(-65.0) * 18.0, -10.0, -44.0) + jump(5.0, 97.0) + &zap * 12.0 - kick(0) * 24.0,
        size: each(move |p| 1.0 + var("z") * 0.12 + sin(own(s + 3) * 47.0 + p.f() * 120.0) * 0.07),
        bounce: 0.7,
        ..calm(4.0)
    })
}

/// Neón: baila. Marca el compás a botes, cada ala a un lado, y remata abriéndose.
pub fn neon(k: f32) -> Dance {
    let (beat, side, drop) = (own(1), own(2), own(3));
    let c = turn();
    let air = |lag: f32| gust(1.8, lag, 10.0);
    Flap { pace: 1.45, fan: 22.0, ..PUP }.on(Dance {
        before: vec![
            // Ocho tiempos: sube de golpe y se deja caer.
            (4, rest(&c * 10.5, 1.0)),
            (1, exp(own(4) * -4.0) * smooth(min(own(4) * 9.0, 1.0)) * 1.5 * (1.0 - rise(&c, 0.74, 0.76))),
            (2, sin(floor(&c * 10.5) * 180.0 + 90.0) * (1.0 - rise(&c, 0.74, 0.78))),
            (3, rise(&c, 0.76, 0.8) - rise(&c, 0.88, 1.0)),
        ],
        close: mix!(1: 32.0 - &beat * 14.0 - &drop * 22.0, 14.0 + air(0.0) * 24.0, 60.0, 11.0 + wave(1.5, 0.0, 0.0) * 12.0),
        raise: mix!(1: &beat * 14.0 + &side * (9.0 * k) + &drop * 22.0 - 4.0, 13.0 + air(-65.0) * 16.0, -50.0, -36.0) - kick(0) * 24.0 + kick(1) * 14.0,
        fold: mix!(2: 6.0 - &beat * 15.0 - &drop * 18.0, -10.0, 100.0, -4.0),
        fan: each(move |p| mix!(3: own(1) * (0.75 - p.f() * 0.2) + own(3) * 0.9 - 0.2, 0.5, -1.1, -0.45)),
        bend: each(move |p| mix!(3: own(1) * -8.0, 0.0, 3.0, wave(1.5, 60.0 + p.f() * 30.0, 0.0) * 15.0)),
        whole: 1.0 + now() * (&beat * 0.07 + &drop * 0.1),
        ..calm(4.8)
    })
}
