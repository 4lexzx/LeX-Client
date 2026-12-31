//! Partículas: lo que dejas al andar, los golpes, las bajas y tu muerte.
//!
//! Cada efecto se describe una sola vez. De ahí salen el archivo que lee el
//! juego ([`Emit::json`]) y lo que se ve en los menús ([`show::Show`]), con las
//! mismas fórmulas: lo que se ve aquí es lo que se ve jugando.

use serde_json::{Map, Value, json};

use crate::draw::Mix;
use crate::formula::*;
use crate::model::Model;
use art::{ATLAS, Art};

pub mod art;
mod deaths;
mod glow;
mod hits;
mod kills;
pub mod show;
mod steps;
mod trails;

pub use deaths::ALL as DEATHS;
pub use hits::{ALL as HITS, CHEST};
pub use kills::ALL as KILLS;
pub use trails::ALL as TRAILS;

/// Un efecto entero.
pub struct Spark {
    pub id: &'static str,
    pub name: &'static str,
    /// Cuánto dura y en qué momento se ve mejor; las estelas no acaban nunca.
    pub lasts: f32,
    pub peak: f32,
    /// Ancho y alto que ocupa, en bloques.
    pub room: [f32; 2],
    /// Se ve en la cara: su tamaño lo dice quien lo lanza ([`NEAR`]).
    pub near: bool,
    parts: fn() -> Vec<Emit>,
    /// La luz que además lleva, si lleva: cintas que van con el jugador, no partículas.
    pub light: Option<fn() -> Model>,
}

/// Cuándo salen.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum When {
    /// Quieto: poca cosa.
    Still,
    /// Agachado: a ras de suelo, que con tus ojos lo tienes en la cara.
    Low,
    /// Andando o corriendo por el suelo.
    Run,
    /// Saltando, cayendo o volando.
    Air,
    /// Una vez, al saltar y al tocar el suelo.
    Leap,
    Swim,
    /// Una vez, cuando pasa.
    Once,
}
impl When {
    /// Las de las estelas.
    pub const WALKS: [When; 6] = [When::Still, When::Run, When::Air, When::Leap, When::Swim, When::Low];
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rate {
    /// Todas a la vez.
    Burst(u32),
    /// Tantas por segundo, mientras dure.
    Steady(f32),
    /// Tantos segundos, y tantas por segundo.
    During(f32, f32),
}

/// Hacia dónde miran.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Facing {
    /// Siempre a ti.
    You,
    /// A ti, pero de pie.
    Upright,
    /// Tumbadas en el suelo.
    Flat,
}

/// Qué fotograma toca.
#[derive(Clone, Debug)]
pub enum Play {
    /// Del primero al último, en lo que dura.
    Once,
    /// Sin parar, a tantos por segundo.
    Loop(f32),
    /// El que diga la cuenta.
    Fixed(M),
}

/// Un puñado de partículas iguales. Las distancias van en bloques: hacia
/// delante, hacia arriba desde los pies, y hacia la derecha.
#[derive(Clone, Debug)]
pub struct Emit {
    pub art: &'static Art,
    pub when: When,
    pub rate: Rate,
    /// Segundos que tarda en empezar.
    pub wait: f32,
    pub life: M,
    pub from: [M; 3],
    pub way: [M; 3],
    pub speed: M,
    /// Lo que las sube o las baja, y lo que las frena el aire.
    pub pull: M,
    pub drag: M,
    /// Giro al salir y grados por segundo.
    pub spin: [M; 2],
    pub size: [M; 2],
    pub tint: [M; 4],
    pub facing: Facing,
    pub mix: Mix,
    /// Chocan con el suelo: cuánto rebotan y cuánto las frena.
    pub lands: Option<[f32; 2]>,
    /// Van por un camino fijo, alrededor de donde salen.
    pub path: Option<[M; 3]>,
    pub play: Play,
}

/// Altura de los ojos: ahí está el origen de lo que sale del jugador.
pub const EYES: f32 = 1.62;
/// La hoja de dibujos, en el pack.
pub const SHEET: &str = "textures/lex/sparks";
/// Dónde ha pasado, contado desde ti y con los ejes del juego ([`axes`]): lo deja
/// escrito quien lanza el efecto.
pub const SPOT: [&str; 3] = ["variable.lex_kx", "variable.lex_ky", "variable.lex_kz"];
/// A qué tamaño, en los que lo cambian: 1 es el suyo.
pub const NEAR: &str = "variable.lex_ks";

/// Hasta dónde suben las de una estela con uno quieto y agachado: por debajo de sus
/// ojos, que están a [`EYES`] y a 1,31.
const HIGH: f32 = 1.15;
const LOW: f32 = 0.6;

/// De como se escriben aquí (delante, arriba, derecha) a los ejes del juego, que
/// cuenta hacia la derecha, hacia arriba y hacia atrás.
fn axes([ahead, up, right]: &[M; 3]) -> [M; 3] {
    [right.clone(), up.clone(), ahead * -1.0]
}

// --- con qué se escriben ---

/// Al azar para cada una, de 0 a 1. Las cuatro primeras las da el juego; las
/// demás salen de revolverlas.
fn r(i: u32) -> M {
    let own = |k: u32| raw(&format!("variable.particle_random_{k}"));
    match i {
        1..=4 => M::E(format!("variable.particle_random_{i}"), 2),
        _ => rest(own(i % 4 + 1) * (17.13 + i as f32) + own((i / 4) % 4 + 1) * 31.7 + own((i + 2) % 4 + 1) * (5.9 + i as f32 * 0.7), 1.0),
    }
}
/// Entre dos valores.
fn mid(i: u32, low: f32, high: f32) -> M {
    r(i) * (high - low) + low
}
/// A un lado y a otro del cero.
fn wide(i: u32, most: f32) -> M {
    r(i) * (most * 2.0) - most
}
/// Al azar una sola vez para todas las que salen juntas.
fn e(i: u32) -> M {
    M::E(format!("variable.emitter_random_{i}"), 2)
}
/// Segundos que lleva.
fn age() -> M {
    M::E("variable.particle_age".into(), 2)
}
/// Segundos que llevaban saliendo cuando salió esta. Solo para el sitio y la
/// dirección: luego sigue contando.
fn since() -> M {
    M::E("variable.emitter_age".into(), 2)
}
/// Segundos que le quedan.
fn left() -> M {
    M::E("variable.particle_lifetime - variable.particle_age".into(), 0)
}
/// Al final encoge hasta desaparecer.
fn shrink() -> M {
    clamp(left() * 7.0, 0.0, 1.0)
}
/// Por qué fotograma va lo que brota del suelo y al final se vuelve a hundir:
/// `each` por segundo, y `then` cuando ya está fuera.
fn sprout(each: f32, then: impl Into<M>) -> M {
    min(min(age() * each, left() * each), then)
}
/// Por dónde va su vida, de 0 a 1.
fn t() -> M {
    M::E("variable.particle_age / variable.particle_lifetime".into(), 1)
}
/// Aparece y se va: cuánto tarda en cada cosa, en partes de su vida.
fn fade(come: f32, go: f32) -> M {
    let out = clamp((1.0 - t()) * (1.0 / go.max(0.01)), 0.0, 1.0);
    if come <= 0.0 { out } else { clamp(t() * (1.0 / come), 0.0, 1.0) * out }
}
/// De un valor a otro a lo largo de su vida; `ease` mayor que 1, deprisa al principio.
fn grow(from: f32, to: f32, ease: f32) -> M {
    if ease == 1.0 { t() * (to - from) + from } else { M::E(format!("math.pow(math.max(1 - {}, 0), {ease})", t()), 2) * (from - to) + to }
}
/// Una dirección: vuelta alrededor y cuánto sube, en grados.
fn toward(around: impl Into<M>, up: impl Into<M>) -> [M; 3] {
    let (a, u) = (around.into(), up.into());
    [cos(&a) * cos(&u), sin(&u), sin(&a) * cos(&u)]
}
/// Por igual hacia todas partes: hacen una bola.
fn ball() -> [M; 3] {
    let (a, y) = (r(1) * 360.0, r(2) * 1.98 - 0.99);
    let flat = M::E(format!("math.sqrt(1 - {})", &y * &y), 2);
    [cos(&a) * &flat, y, sin(&a) * &flat]
}
fn up() -> [M; 3] {
    [M::N(0.0), M::N(1.0), M::N(0.0)]
}
/// Repartidas en un círculo.
fn disc(radius: f32, height: impl Into<M>) -> [M; 3] {
    let (a, d) = (r(1) * 360.0, M::E(format!("math.sqrt({})", r(2)), 2) * radius);
    [cos(&a) * &d, height.into(), sin(&a) * &d]
}
/// En el borde del círculo.
fn rim(radius: impl Into<M>, height: impl Into<M>) -> [M; 3] {
    let (a, d) = (r(1) * 360.0, radius.into());
    [cos(&a) * &d, height.into(), sin(&a) * &d]
}
/// Por turno alrededor, sin amontonarse: cada una a un ángulo de oro de la
/// anterior. `each`, las que salen por segundo.
fn turn(each: f32, radius: impl Into<M>, height: impl Into<M>) -> [M; 3] {
    let (a, d) = (floor(since() * each + 0.2) * 137.5 + e(1) * 360.0, radius.into());
    [cos(&a) * &d, height.into(), sin(&a) * &d]
}
fn at(x: impl Into<M>, y: impl Into<M>, z: impl Into<M>) -> [M; 3] {
    [x.into(), y.into(), z.into()]
}
/// Un color de los de siempre.
fn color(v: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| (v >> s & 255) as f32 / 255.0)
}

fn emit(art: &'static Art) -> Emit {
    let zero = || M::N(0.0);
    Emit {
        art,
        when: When::Once,
        rate: Rate::Burst(1),
        wait: 0.0,
        life: M::N(1.0),
        from: [zero(), zero(), zero()],
        way: up(),
        speed: zero(),
        pull: zero(),
        drag: zero(),
        spin: [zero(), zero()],
        size: [M::N(0.3), M::N(0.3)],
        tint: [M::N(1.0), M::N(1.0), M::N(1.0), M::N(1.0)],
        facing: Facing::You,
        mix: Mix::Soft,
        lands: None,
        path: None,
        play: Play::Once,
    }
}

impl Emit {
    fn on(mut self, when: When) -> Emit {
        self.when = when;
        self
    }
    fn burst(mut self, n: u32) -> Emit {
        self.rate = Rate::Burst(n);
        self
    }
    fn steady(mut self, each: f32) -> Emit {
        self.rate = Rate::Steady(each);
        self
    }
    fn during(mut self, seconds: f32, each: f32) -> Emit {
        self.rate = Rate::During(seconds, each);
        self
    }
    fn wait(mut self, seconds: f32) -> Emit {
        self.wait = seconds;
        self
    }
    fn life(mut self, v: impl Into<M>) -> Emit {
        self.life = v.into();
        self
    }
    fn from(mut self, v: [M; 3]) -> Emit {
        self.from = v;
        self
    }
    fn fly(mut self, way: [M; 3], speed: impl Into<M>) -> Emit {
        (self.way, self.speed) = (way, speed.into());
        self
    }
    fn pull(mut self, v: impl Into<M>) -> Emit {
        self.pull = v.into();
        self
    }
    fn drag(mut self, v: impl Into<M>) -> Emit {
        self.drag = v.into();
        self
    }
    fn spin(mut self, start: impl Into<M>, each: impl Into<M>) -> Emit {
        self.spin = [start.into(), each.into()];
        self
    }
    /// Ancho en bloques; de alto, lo que pida el dibujo.
    fn wide(mut self, v: impl Into<M>) -> Emit {
        let v = v.into();
        self.size = [v.clone(), v * (self.art.h as f32 / self.art.w as f32)];
        self
    }
    fn size(mut self, w: impl Into<M>, h: impl Into<M>) -> Emit {
        self.size = [w.into(), h.into()];
        self
    }
    fn tint(mut self, c: u32) -> Emit {
        let [r, g, b] = color(c).map(M::N);
        (self.tint[0], self.tint[1], self.tint[2]) = (r, g, b);
        self
    }
    /// De un color a otro a lo largo de su vida.
    fn shift(mut self, a: u32, b: u32) -> Emit {
        let (a, b) = (color(a), color(b));
        for i in 0..3 {
            self.tint[i] = if (a[i] - b[i]).abs() < 0.004 { M::N(a[i]) } else { t() * (b[i] - a[i]) + a[i] };
        }
        self
    }
    /// Todos los colores, según esa cuenta (una vuelta, 360).
    fn rainbow(mut self, a: M) -> Emit {
        for (i, v) in self.tint.iter_mut().take(3).enumerate() {
            *v = clamp(cos(&a - i as f32 * 120.0) * 0.75 + 0.55, 0.0, 1.0);
        }
        self
    }
    fn alpha(mut self, v: impl Into<M>) -> Emit {
        self.tint[3] = v.into();
        self
    }
    fn upright(mut self) -> Emit {
        self.facing = Facing::Upright;
        self
    }
    fn flat(mut self) -> Emit {
        self.facing = Facing::Flat;
        self
    }
    /// De una pieza: tapa lo que tiene detrás, y no se transparenta.
    fn solid(mut self) -> Emit {
        self.mix = Mix::Cut;
        self
    }
    fn glow(mut self) -> Emit {
        self.mix = Mix::Glow;
        self
    }
    fn lands(mut self, bounce: f32, rub: f32) -> Emit {
        self.lands = Some([bounce, rub]);
        self
    }
    fn path(mut self, v: [M; 3]) -> Emit {
        self.path = Some(v);
        self
    }
    fn looped(mut self, each: f32) -> Emit {
        self.play = Play::Loop(each);
        self
    }
    fn frame(mut self, v: impl Into<M>) -> Emit {
        self.play = Play::Fixed(v.into());
        self
    }
    /// Uno cualquiera de sus dibujos.
    fn any(self, i: u32) -> Emit {
        let n = self.art.frames as f32;
        self.frame(r(i) * (n - 0.01))
    }

    /// Que ninguna suba de ahí, en bloques desde los pies. Lo que brota del suelo se
    /// queda en él.
    fn under(mut self, most: f32) -> Emit {
        let high = |m: &M| show::range(m)[1];
        let (mut up, mut top, mut going) = (0.0, 0.0f32, high(&self.speed) * high(&self.way[1]));
        let (pull, drag, dt) = (high(&self.pull), show::range(&self.drag)[0], high(&self.life) / 60.0);
        for _ in 0..60 {
            going += (pull - going * drag) * dt;
            up += going * dt;
            top = top.max(up);
        }
        let k = most / (high(&self.from[1]) + top);
        if self.facing != Facing::Upright && (0.0..1.0).contains(&k) {
            (self.from[1], self.speed, self.pull) = (&self.from[1] * k, &self.speed * k, &self.pull * k);
        }
        self
    }

    /// Puede salir directamente de ti; si no, hace falta algo que se quede
    /// quieto donde ha pasado y la suelte a su hora.
    pub fn direct(&self) -> bool {
        self.when != When::Once || (self.wait <= 0.0 && self.path.is_none() && !matches!(self.rate, Rate::During(..)))
    }

    /// El archivo del juego. `near`: todas sus distancias y tamaños se multiplican por
    /// lo que diga quien lo lanza.
    pub fn json(&self, name: &str, near: bool) -> Value {
        let text = |m: &M| if let M::N(v) = m { json!((*v * 1000.0).round() / 1000.0) } else { json!(m.to_string()) };
        let scaled = |m: &M| if near && !m.is_zero() { M::E(NEAR.into(), 2) * m } else { m.clone() };
        let three = |v: &[M; 3]| Value::Array(v.iter().map(text).collect());
        let mut c = Map::new();
        let mut put = |k: &str, v: Value| c.insert(format!("minecraft:{k}"), v);
        let most = |each: f32| (each * self.longest()).ceil() + 4.0;
        match self.rate {
            Rate::Burst(n) => {
                put("emitter_rate_instant", json!({ "num_particles": n }));
                put("emitter_lifetime_once", json!({ "active_time": 0.4 }));
            }
            Rate::Steady(each) => {
                put("emitter_rate_steady", json!({ "spawn_rate": each, "max_particles": most(each) }));
                put("emitter_lifetime_looping", json!({ "active_time": 1 }));
            }
            Rate::During(seconds, each) => {
                put("emitter_rate_steady", json!({ "spawn_rate": each, "max_particles": most(each) }));
                put("emitter_lifetime_once", json!({ "active_time": seconds }));
            }
        }
        // Lo tuyo se cuenta desde los ojos; lo que pasa en otro sitio, desde allí.
        let mut from = axes(&self.from);
        if self.when != When::Once {
            from[1] = &from[1] - EYES;
        } else if self.direct() {
            from = std::array::from_fn(|i| M::E(SPOT[i].into(), 2) + &scaled(&from[i]));
        }
        let still = [M::N(0.0), M::N(0.0), M::N(0.0)];
        put("emitter_shape_point", json!({ "offset": three(if self.path.is_some() { &still } else { &from }), "direction": three(&axes(&self.way)) }));
        put("particle_initial_speed", text(&scaled(&self.speed)));
        put("particle_lifetime_expression", json!({ "max_lifetime": text(&self.life) }));
        let spins = !(self.spin[0].is_zero() && self.spin[1].is_zero());
        if let Some(path) = &self.path {
            let mut path = axes(path);
            if self.when != When::Once {
                path[1] = &path[1] - EYES;
            }
            let mut v = json!({ "relative_position": three(&path) });
            if spins {
                v["rotation"] = text(&(&self.spin[0] + &self.spin[1] * age()));
            }
            put("particle_motion_parametric", v);
        } else {
            if spins {
                put("particle_initial_spin", json!({ "rotation": text(&self.spin[0]), "rotation_rate": text(&self.spin[1]) }));
            }
            put("particle_motion_dynamic", json!({ "linear_acceleration": [0, text(&scaled(&self.pull)), 0], "linear_drag_coefficient": text(&self.drag) }));
        }
        if let Some([bounce, rub]) = self.lands {
            put("particle_motion_collision", json!({ "coefficient_of_restitution": bounce, "collision_drag": rub, "collision_radius": 0.05 }));
        }
        let ([x, y], [w, h]) = (self.art.at(0), [self.art.w, self.art.h]);
        let mut uv = json!({ "texture_width": ATLAS.picture.w, "texture_height": ATLAS.picture.h });
        match &self.play {
            _ if self.art.frames == 1 => {
                uv["uv"] = json!([x, y]);
                uv["uv_size"] = json!([w, h]);
            }
            Play::Fixed(m) => {
                uv["uv"] = json!([text(&(floor(m) * self.art.step() as f32 + x as f32)), y]);
                uv["uv_size"] = json!([w, h]);
            }
            Play::Once => uv["flipbook"] = json!({ "base_UV": [x, y], "size_UV": [w, h], "step_UV": [self.art.step(), 0], "frames_per_second": 8, "max_frame": self.art.frames, "stretch_to_lifetime": true, "loop": false }),
            Play::Loop(each) => uv["flipbook"] = json!({ "base_UV": [x, y], "size_UV": [w, h], "step_UV": [self.art.step(), 0], "frames_per_second": each, "max_frame": self.art.frames, "stretch_to_lifetime": false, "loop": true }),
        }
        let facing = match self.facing {
            Facing::You => "rotate_xyz",
            Facing::Upright => "rotate_y",
            Facing::Flat => "emitter_transform_xz",
        };
        // El juego cuenta el tamaño desde el centro: la mitad.
        put("particle_appearance_billboard", json!({ "size": self.size.each_ref().map(|v| text(&scaled(&(v * 0.5)))), "facing_camera_mode": facing, "uv": uv }));
        if self.tint.iter().any(|m| *m != M::N(1.0)) {
            put("particle_appearance_tinting", json!({ "color": self.tint.iter().map(text).collect::<Vec<_>>() }));
        }
        let material = match self.mix {
            Mix::Cut => "particles_alpha",
            Mix::Soft => "particles_blend",
            Mix::Glow => "particles_add",
        };
        json!({ "format_version": "1.10.0", "particle_effect": { "description": { "identifier": name, "basic_render_parameters": { "material": material, "texture": SHEET } }, "components": c } })
    }

    /// Lo que puede llegar a durar una.
    fn longest(&self) -> f32 {
        show::range(&self.life)[1]
    }
}

// --- lo que se repite en muchos ---

/// Onda por el suelo.
fn wave(color: u32, reach: f32, life: f32) -> Emit {
    emit(&art::WAVE).flat().glow().life(life).from(at(0.0, 0.07, 0.0)).wide(reach).tint(color).alpha(fade(0.0, 0.5))
}
/// Onda en el aire, de cara a quien mira.
fn hoop(color: u32, reach: f32, life: f32, height: f32) -> Emit {
    emit(&art::RING).glow().life(life).from(at(0.0, height, 0.0)).wide(reach).tint(color).alpha(fade(0.0, 0.6))
}
/// Fogonazo.
fn flash(color: u32, wide: f32, life: f32, height: f32) -> Emit {
    emit(&art::HALO).glow().life(life).from(at(0.0, height, 0.0)).wide(wide * 1.25).tint(color).alpha(fade(0.0, 1.0))
}
/// Resplandor tumbado en el suelo.
fn pool(color: u32, wide: f32, life: f32) -> Emit {
    emit(&art::HALO).flat().glow().life(life).from(at(0.0, 0.04, 0.0)).wide(wide * 1.25).tint(color).alpha(fade(0.06, 0.6))
}
/// El suelo, roto: las grietas corren y se quedan.
fn cracks(color: u32, wide: f32, life: f32) -> Emit {
    emit(&art::CRACK).flat().glow().life(life).from(at(0.0, 0.05, 0.0)).wide(wide).frame(clamp(age() * 20.0, 0.0, 3.5)).tint(color).alpha(fade(0.0, 0.6))
}
/// Piedras que saltan, rebotan y se quedan.
fn stones(n: u32, speed: f32) -> Emit {
    emit(&art::ROCK).burst(n).any(4).life(mid(4, 0.8, 1.5)).from(rim(0.35, 0.2)).fly(toward(r(1) * 360.0, mid(2, 35.0, 80.0)), mid(3, speed * 0.45, speed)).pull(-15.0).lands(0.32, 5.0).spin(r(3) * 360.0, wide(1, 420.0)).wide(mid(4, 0.12, 0.3) * shrink()).solid()
}
/// Polvo que se abre a ras de suelo.
fn dust(n: u32, color: u32, speed: f32) -> Emit {
    emit(&art::SMOKE).burst(n).life(mid(4, 0.6, 1.2)).from(rim(0.3, 0.2)).fly(toward(r(1) * 360.0, mid(2, 0.0, 22.0)), mid(3, speed * 0.5, speed)).drag(3.2).spin(r(3) * 360.0, wide(2, 60.0)).wide(grow(0.45, 1.2, 2.0)).tint(color).alpha(fade(0.0, 0.7) * 0.85)
}
/// Pavesas: salen disparadas, frenan y caen.
fn embers(n: u32, hot: u32, cold: u32, speed: f32) -> Emit {
    emit(&art::DOT).glow().burst(n).life(mid(4, 0.6, 1.4)).from(at(0.0, 0.9, 0.0)).fly(toward(r(1) * 360.0, wide(2, 80.0)), mid(3, speed * 0.3, speed)).drag(1.5).pull(-4.0).wide(mid(4, 0.05, 0.1)).shift(hot, cold).alpha(fade(0.0, 0.35))
}
/// Columna de humo que sube y se abre.
fn plume(seconds: f32, each: f32, color: u32, wide: f32) -> Emit {
    emit(&art::MIST).any(4).during(seconds, each).life(mid(3, 1.0, 1.7)).from(disc(0.6, 0.35)).fly(toward(r(1) * 360.0, mid(2, 55.0, 90.0)), mid(3, 1.0, 3.0)).drag(0.8).spin(r(2) * 360.0, self::wide(1, 40.0)).wide(grow(wide * 0.5, wide * 1.5, 2.0)).tint(color).alpha(fade(0.12, 0.75) * 0.82)
}

/// Un archivo de partículas, y cuándo se lanza.
pub struct File {
    pub name: String,
    pub when: When,
    /// Lo lanza el jugador; si no, lo suelta otro.
    pub yours: bool,
    pub json: Value,
}

impl Spark {
    pub fn parts(&self) -> Vec<Emit> {
        let parts = (self.parts)();
        if self.lasts > 0.0 {
            return parts;
        }
        // Quieto y agachado estás en medio de tu estela: que no te suba a la cara.
        let still = |p: &Emit| p.when == When::Still;
        let low: Vec<Emit> = parts.iter().filter(|p| still(p)).map(|p| Emit { when: When::Low, ..p.clone() }.under(LOW)).collect();
        parts.into_iter().map(|p| if still(&p) { p.under(HIGH) } else { p }).chain(low).collect()
    }
    /// Todos sus archivos, con nombres que nadie más usa.
    pub fn files(&self) -> Vec<File> {
        let key = self.id.replace('-', "_");
        let parts = self.parts();
        let mut out: Vec<File> = parts.iter().enumerate().map(|(i, p)| File { name: format!("lex:{key}_{i}"), when: p.when, yours: p.direct(), json: p.json(&format!("lex:{key}_{i}"), self.near) }).collect();
        // Lo que tarda o se mueve por su cuenta cuelga de una partícula que no se
        // ve y que se queda quieta donde ha pasado.
        let late: Vec<(usize, &Emit)> = parts.iter().enumerate().filter(|p| !p.1.direct()).collect();
        if !late.is_empty() {
            let mut events = Map::new();
            let mut times = Map::new();
            let mut used = std::collections::HashSet::new();
            for (i, p) in &late {
                events.insert(format!("p{i}"), json!({ "particle_effect": { "effect": format!("lex:{key}_{i}"), "type": "emitter" } }));
                // Nunca en el cero justo: ahí la partícula aún está naciendo.
                let mut at = (p.wait * 1000.0).round().max(20.0) as u32;
                while !used.insert(at) {
                    at += 1;
                }
                times.insert(format!("{:.3}", at as f32 / 1000.0), json!(format!("p{i}")));
            }
            let name = format!("lex:{key}");
            let json = json!({ "format_version": "1.10.0", "particle_effect": {
                "description": { "identifier": name, "basic_render_parameters": { "material": "particles_alpha", "texture": SHEET } },
                "events": events,
                "components": {
                    "minecraft:emitter_rate_instant": { "num_particles": 1 },
                    "minecraft:emitter_lifetime_once": { "active_time": 0.4 },
                    "minecraft:emitter_shape_point": { "offset": SPOT, "direction": [0, 1, 0] },
                    "minecraft:particle_initial_speed": 0,
                    "minecraft:particle_lifetime_expression": { "max_lifetime": self.lasts + 0.2 },
                    "minecraft:particle_lifetime_events": { "timeline": times },
                    "minecraft:particle_appearance_billboard": { "size": [0, 0], "facing_camera_mode": "rotate_xyz", "uv": { "texture_width": ATLAS.picture.w, "texture_height": ATLAS.picture.h, "uv": [0, 0], "uv_size": [1, 1] } },
                },
            } });
            out.push(File { name, when: When::Once, yours: true, json });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{self, Slot};
    use crate::molang::{Names, Script, Values};
    use crate::stage::{Act, Skin, Stage};
    use show::Show;

    fn all() -> impl Iterator<Item = &'static Spark> {
        TRAILS.iter().chain(HITS).chain(KILLS).chain(DEATHS)
    }
    /// Lo único que existe dentro de una partícula.
    const KNOWN: [&str; 15] = [
        "variable.particle_age",
        "variable.particle_lifetime",
        "variable.particle_random_1",
        "variable.particle_random_2",
        "variable.particle_random_3",
        "variable.particle_random_4",
        "variable.emitter_age",
        "variable.emitter_random_1",
        "variable.emitter_random_2",
        "variable.emitter_random_3",
        "variable.emitter_random_4",
        SPOT[0],
        SPOT[1],
        SPOT[2],
        NEAR,
    ];
    /// Las fórmulas de un archivo.
    fn formulas(j: &Value, out: &mut Vec<String>) {
        match j {
            Value::String(s) => out.push(s.clone()),
            Value::Array(a) => a.iter().for_each(|j| formulas(j, out)),
            Value::Object(o) => o.iter().filter(|(k, _)| !matches!(k.as_str(), "description" | "events" | "timeline" | "facing_camera_mode")).for_each(|(_, j)| formulas(j, out)),
            _ => {}
        }
    }

    #[test]
    fn the_game_can_read_every_formula() {
        let mut names = std::collections::HashSet::new();
        for spark in all() {
            for f in spark.files() {
                assert!(names.insert(f.name.clone()), "repetido: {}", f.name);
                assert_eq!(f.json["particle_effect"]["description"]["identifier"], json!(f.name));
                let mut texts = Vec::new();
                formulas(&f.json["particle_effect"]["components"], &mut texts);
                for t in texts {
                    Script::new(&t, &mut Names::default()).unwrap_or_else(|e| panic!("{}: {e}", f.name));
                    for word in t.split(|c: char| !c.is_ascii_alphanumeric() && c != '_' && c != '.').filter(|w| w.starts_with(char::is_alphabetic)) {
                        assert!(word.starts_with("math.") || KNOWN.contains(&word), "{}: {word}", f.name);
                    }
                }
            }
        }
    }

    /// El archivo del juego y lo que se ve en los menús salen de lo mismo.
    #[test]
    fn the_game_gets_the_same_numbers() {
        for spark in all() {
            let (parts, files) = (spark.parts(), spark.files());
            for (p, f) in parts.iter().zip(&files) {
                let c = &f.json["particle_effect"]["components"];
                let get = |k: &str| &c[format!("minecraft:{k}")];
                match p.rate {
                    Rate::Burst(n) => assert_eq!(get("emitter_rate_instant")["num_particles"], json!(n)),
                    Rate::Steady(each) => assert_eq!((&get("emitter_rate_steady")["spawn_rate"], &get("emitter_lifetime_looping")["active_time"]), (&json!(each), &json!(1))),
                    Rate::During(s, each) => assert_eq!((&get("emitter_rate_steady")["spawn_rate"], &get("emitter_lifetime_once")["active_time"]), (&json!(each), &json!(s))),
                }
                for k in 0..6u32 {
                    let (mut names, mut values) = (Names::default(), Values::default());
                    // El tamaño con que se lanza cambia los que se ven en la cara.
                    let k_near = if spark.near { crate::paint::chance(14, k as i32, 5) * 0.98 } else { 1.0 };
                    for (i, n) in KNOWN.iter().enumerate() {
                        // La edad, siempre por debajo de lo que vive.
                        let v = crate::paint::chance(i as i32, k as i32, 5);
                        values.set(names.place(n), if i == 1 { 1.0 } else { v * 0.98 });
                    }
                    let mut of = |j: &Value| j.as_f64().map_or_else(|| Script::new(j.as_str().unwrap_or_else(|| panic!("{}: {j}", f.name)), &mut names).unwrap().value(&values), |v| v as f32);
                    let mut same = |what: &str, j: &Value, m: &M, more: f32, times: f32| {
                        let (a, b) = (of(j), (of(&json!(m.to_string())) + more) * times);
                        assert!((a - b).abs() < 0.01 + b.abs() * 0.01, "{} {what}: {a} en el juego, {b} aquí", f.name);
                    };
                    let (from, way) = (&get("emitter_shape_point")["offset"], &get("emitter_shape_point")["direction"]);
                    let fixed = p.path.is_some();
                    // El juego cuenta hacia la derecha, hacia arriba y hacia atrás.
                    let turned = |v: &[M; 3]| [v[2].clone(), v[1].clone(), M::N(0.0) - &v[0]];
                    let (p_from, p_way, p_path) = (turned(&p.from), turned(&p.way), p.path.as_ref().map(turned));
                    for i in 0..3 {
                        let eyes = if i == 1 && p.when != When::Once { -EYES } else { 0.0 };
                        let there = if p.when == When::Once && p.direct() { crate::paint::chance(11 + i as i32, k as i32, 5) * 0.98 } else { 0.0 };
                        if fixed {
                            same("camino", &get("particle_motion_parametric")["relative_position"][i], &p_path.as_ref().unwrap()[i], eyes, 1.0);
                        } else {
                            same("sitio", &from[i], &p_from[i], eyes + there / k_near, k_near);
                        }
                        same("dirección", &way[i], &p_way[i], 0.0, 1.0);
                    }
                    same("velocidad", get("particle_initial_speed"), &p.speed, 0.0, k_near);
                    same("vida", &get("particle_lifetime_expression")["max_lifetime"], &p.life, 0.0, 1.0);
                    let look = get("particle_appearance_billboard");
                    for i in 0..2 {
                        same("tamaño", &look["size"][i], &p.size[i], 0.0, 0.5 * k_near);
                    }
                    if !fixed {
                        same("caída", &get("particle_motion_dynamic")["linear_acceleration"][1], &p.pull, 0.0, k_near);
                        same("freno", &get("particle_motion_dynamic")["linear_drag_coefficient"], &p.drag, 0.0, 1.0);
                    }
                    if !get("particle_appearance_tinting").is_null() {
                        for i in 0..4 {
                            same("color", &get("particle_appearance_tinting")["color"][i], &p.tint[i], 0.0, 1.0);
                        }
                    }
                    let x = p.art.at(0)[0] as f32;
                    match &p.play {
                        Play::Fixed(m) if p.art.frames > 1 => same("dibujo", &look["uv"]["uv"][0], &(floor(m) * p.art.step() as f32), x, 1.0),
                        _ if p.art.frames > 1 => assert_eq!(look["uv"]["flipbook"]["max_frame"], json!(p.art.frames)),
                        _ => assert_eq!(look["uv"]["uv"][0].as_f64(), Some(f64::from(x))),
                    }
                }
            }
        }
    }

    /// Lo que se ve en la cara sale entero de quien lo lanza: a lo que cuelga de otra
    /// partícula no le llega el tamaño.
    #[test]
    fn what_changes_size_depends_on_nobody() {
        for spark in all().filter(|s| s.near) {
            assert!(spark.parts().iter().all(|p| p.direct() && p.facing != Facing::Flat), "{}", spark.id);
        }
        assert!(HITS.iter().all(|s| s.near));
    }

    /// Lo que cuelga de otra partícula sale a su hora, y todo lo que sale existe.
    #[test]
    fn everything_late_comes_on_time() {
        for spark in all() {
            let (parts, files) = (spark.parts(), spark.files());
            let late: Vec<usize> = (0..parts.len()).filter(|i| !parts[*i].direct()).collect();
            assert_eq!(files.len(), parts.len() + usize::from(!late.is_empty()), "{}", spark.id);
            if late.is_empty() {
                continue;
            }
            let hub = &files.last().unwrap().json["particle_effect"];
            let times = hub["components"]["minecraft:particle_lifetime_events"]["timeline"].as_object().unwrap();
            assert_eq!(times.len(), late.len(), "{}", spark.id);
            for (at, event) in times {
                let at: f32 = at.parse().unwrap();
                let i: usize = event.as_str().unwrap()[1..].parse().unwrap();
                assert!(late.contains(&i) && (0.02..parts[i].wait + 0.05).contains(&at) && at >= parts[i].wait - 0.001, "{}: la {i} sale en {at}", spark.id);
                assert_eq!(hub["events"][event.as_str().unwrap()]["particle_effect"]["effect"], json!(files[i].name));
            }
        }
    }

    /// Cada uno se ve cuando dice, acaba cuando dice y no gasta de más.
    #[test]
    fn they_start_and_end_on_time() {
        let mut wrong = Vec::new();
        for (list, most, long) in [(HITS, 60, 1.0), (KILLS, 260, 4.0), (DEATHS, 320, 4.0)] {
            for spark in list {
                // Cuándo ha desaparecido ya todo, si dura lo que más.
                let ends = spark.parts().iter().map(|p| p.wait + p.longest() + if let Rate::During(seconds, _) = p.rate { seconds } else { 0.0 }).fold(0.0, f32::max);
                if !(ends - 0.01..ends + 0.12).contains(&spark.lasts) || spark.lasts > long || spark.peak >= spark.lasts {
                    wrong.push(format!("{} acaba a los {ends:.2} segundos y dice {}", spark.id, spark.lasts));
                    continue;
                }
                let mut show = Show::new(spark);
                let (mut seen, mut at_peak) = (0, 0);
                while show.clock < spark.lasts + 0.3 {
                    show.once(1.0 / 60.0);
                    seen = seen.max(show.alive());
                    if (show.clock - spark.peak).abs() < 0.02 {
                        at_peak = show.alive();
                    }
                    assert!(show.clock < spark.lasts + 0.2 || show.alive() == 0, "{}: quedan {} al acabar", spark.id, show.alive());
                }
                if at_peak < 2 || seen > most {
                    wrong.push(format!("{}: {at_peak} en su mejor momento, {seen} como mucho", spark.id));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Quieto y agachado, con tus ojos estás en medio de tu estela: no te sube a la
    /// cara, y agachado la tienes más baja.
    #[test]
    fn a_trail_stays_below_your_eyes() {
        let mut wrong = Vec::new();
        for spark in TRAILS {
            for (sneak, eyes) in [(false, EYES), (true, 1.31)] {
                let mut show = Show::new(spark);
                let mut highest = 0.0f32;
                for i in 0..360 {
                    show.walk(1.0 / 60.0, crate::stage::Doing { sneak, ..Default::default() }, 0.0);
                    if i % 6 == 0 {
                        let mut out = Vec::new();
                        show.sprites(crate::draw::View { yaw: 0.0, pitch: 0.0, center: [0.0; 3], zoom: 1.0 }, &mut out);
                        highest = out.iter().flat_map(|s| s.corners.map(|c| c[1])).fold(highest, f32::max);
                    }
                }
                let highest = highest / crate::pets::rig::PIXELS;
                if highest < 0.1 || highest > eyes - 0.12 {
                    wrong.push(format!("{} {}: sube a {highest:.2}", spark.id, if sneak { "agachado" } else { "quieto" }));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Una estela deja más al correr que de pie, sale con todo lo que haces, y
    /// en F5 no tapa ni el centro ni la pantalla.
    #[test]
    fn trails_leave_the_screen_free() {
        let mut wrong = Vec::new();
        for (i, spark) in TRAILS.iter().enumerate() {
            for when in When::WALKS {
                assert!(spark.parts().iter().any(|p| p.when == when), "{}: nada con {when:?}", spark.id);
            }
            assert!(spark.parts().iter().all(|p| p.direct() && p.path.is_none()), "{}", spark.id);
            let mut s = Stage::new(&Skin::default());
            s.nobody();
            s.wear(Slot::Trail, Some(i));
            let mut alive = Vec::new();
            for (act, most, middle) in [(Act::Still, 0.2, 0.35), (Act::Run, 0.16, 0.2), (Act::Swim, 0.06, 0.2)] {
                let doing = act.at(0.0).0;
                s.run(2.0, doing);
                let (mut worst, mut center) = (0.0f32, 0.0f32);
                for _ in 0..5 {
                    s.run(0.15, doing);
                    let p = s.f5(false, 160, 90);
                    let share = |x: std::ops::Range<usize>, y: std::ops::Range<usize>| {
                        let n = (x.len() * y.len()) as f32;
                        y.flat_map(|y| x.clone().map(move |x| (x, y))).filter(|(x, y)| p.at(*x, *y)[3] > 110).count() as f32 / n
                    };
                    worst = worst.max(share(0..160, 0..90));
                    center = center.max(share(70..90, 36..54));
                }
                alive.push(s.shown().filter(|s| s.1 > 0.1).count());
                if worst > most || center > middle {
                    wrong.push(format!("{} {act:?}: tapa el {:.1} %, y el {:.1} % del centro", catalog::of(Slot::Trail)[i].id, worst * 100.0, center * 100.0));
                }
            }
            if alive[1] <= alive[0] || alive[1] >= 170 {
                wrong.push(format!("{}: {alive:?}", spark.id));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
