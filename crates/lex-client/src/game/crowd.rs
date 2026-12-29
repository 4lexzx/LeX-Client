//! Que un lobby lleno no se coma los FPS.
//!
//! El juego vuelve a calcular en cada fotograma la postura de todos los que se
//! ven, aunque sean cincuenta y estén lejos. Con un paquete como Actions & Stuff
//! eso es casi la mitad del fotograma. Aquí cada fotograma tiene un tiempo para
//! ello: mientras llegue para todos no cambia nada, y cuando no llega, los de
//! cerca siguen igual y los de lejos se turnan. Moverse y girar no depende de
//! esto, así que nadie va a saltos: solo su gesto se calcula menos veces.
//!
//! El juego dibuja de dos maneras: a quien lleva algo que se anima aparte, de uno
//! en uno; a los demás, a todos los de un mismo modelo de una vez.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Instant;

use super::offsets::{Crowd, Poses};
use crate::hook::{Original, inline};
use crate::{careful, info, warning};

const NAME: &str = "Multitudes ligeras";
/// Lo que se puede gastar en cada fotograma en la postura de los demás.
const TIME: f32 = 1.6e-3;
/// A quien cuesta menos que esto no merece la pena quitarle nada.
const CHEAP: f32 = 1.5e-5;
/// Hasta estos bloques, todos importan igual; después, según lo pequeños que se ven.
const CLOSE: f32 = 6.0;
/// Hasta qué distancia, y las veces por segundo que se anima a alguien como poco.
const LEAST: [(f32, f32); 3] = [(8.0, 30.0), (20.0, 15.0), (f32::INFINITY, 10.0)];
/// Fotogramas sin verse tras los que se olvida a alguien.
const FORGET: u64 = 600;
/// En lo que recibe quien dibuja, dónde está la criatura respecto a la cámara.
const PLACE: usize = 0x10;
/// Lo que es de un menú lleva su propia cuenta de fotogramas.
const MENU: u32 = 2;
/// El guion que se ejecuta antes de animar, por la huella de su nombre.
const BEFORE: u64 = mark("pre_animation");
/// En la lista de los que van de una vez, lo que ocupa cada uno y dónde está.
const ENTRY: usize = 24;
const WHO: usize = 16;
/// Con ellos lo que no es calcular la postura no se puede medir por separado.
const BARE: f32 = 1e-6;

/// La huella con la que el juego reconoce un nombre.
const fn mark(name: &str) -> u64 {
    let (bytes, mut hash, mut i) = (name.as_bytes(), 0xCBF2_9CE4_8422_2325u64, 0);
    while i < bytes.len() {
        hash = hash.wrapping_mul(0x100_0000_01B3) ^ bytes[i] as u64;
        i += 1;
    }
    hash
}

type Draw = unsafe extern "system" fn(usize, usize, *const usize) -> usize;
type Script = unsafe extern "system" fn(usize, *const u64, usize, *mut f32) -> u8;
type Two = unsafe extern "system" fn(usize, usize) -> usize;
type Body = unsafe extern "system" fn(usize) -> usize;

static DRAW: Original = Original::new();
static SCRIPT: Original = Original::new();
static MANY: Original = Original::new();
static POSE: Original = Original::new();
static EARLY: Original = Original::new();
static ON: AtomicBool = AtomicBool::new(false);
/// Ya ha habido alguien con quien usarlo.
static USED: AtomicBool = AtomicBool::new(false);
/// Lo que hay que tocar del juego, hasta que se encienda por primera vez.
static WAITING: Mutex<Option<(usize, Poses)>> = Mutex::new(None);
/// Tu jugador: ese se anima siempre.
static ME: AtomicUsize = AtomicUsize::new(0);
static AT: Mutex<Option<At>> = Mutex::new(None);
static PEOPLE: Mutex<Option<People>> = Mutex::new(None);

thread_local! {
    /// Se está dibujando a alguien con la postura que ya tenía.
    static RESTING: Cell<bool> = const { Cell::new(false) };
    /// Los que se están dibujando de una vez.
    static LOT: RefCell<Lot> = const { RefCell::new(Lot { open: false, frame: 0, last: 0, given: 0, rest: Vec::new(), spent: Vec::new() }) };
}

struct Lot {
    open: bool,
    frame: u64,
    last: usize,
    given: usize,
    /// Quienes siguen con la postura que tenían, y lo que ha costado cada cosa
    /// de los demás.
    rest: Vec<usize>,
    spent: Vec<(usize, f32)>,
}

#[derive(Clone, Debug)]
struct At {
    body: usize,
    menu: usize,
    last: usize,
    frame: usize,
    many: Option<Crowd>,
}

/// Alguien de los que se ven.
#[derive(Clone, Copy, Debug)]
struct One {
    /// Último fotograma en que se dibujó, y si fue con la postura de antes.
    seen: u64,
    rested: bool,
    far: f32,
    /// Lo que cuesta dibujarlo calculando su postura y sin calcularla.
    cost: [f32; 2],
    /// Parte de los fotogramas en que le toca, y lo que lleva acumulado.
    rate: f32,
    turn: f32,
}

impl One {
    /// Lo que se ahorra cuando no le toca.
    fn saves(&self) -> f32 {
        let [full, bare] = self.cost;
        if bare > 0.0 { (full - bare).max(0.0) } else { full * 0.7 }
    }
    fn weight(&self) -> f32 {
        (CLOSE / self.far.max(0.1)).min(1.0).powi(2)
    }
}

#[derive(Default)]
struct People {
    all: HashMap<usize, One>,
    frame: u64,
    started: Option<Instant>,
    /// Lo que dura un fotograma, en segundos.
    pace: f32,
    /// Posturas calculadas y ahorradas, para poder comprobarlo.
    done: [u64; 2],
}

/// Reparte `time` entre todos. Nadie pasa de una vez por fotograma: lo que le
/// sobra a uno es para los demás.
fn share(time: f32, pace: f32, all: &mut [&mut One]) {
    let sum: f32 = all.iter().map(|o| o.saves()).sum();
    let mut scale = f32::INFINITY;
    if sum > time {
        scale = 0.0;
        // Cada vuelta aparta a los que ya van a tope: con pocas basta.
        for _ in 0..12 {
            let (mut full, mut rest) = (0.0, 0.0);
            for o in all.iter() {
                if scale * o.weight() >= 1.0 { full += o.saves() } else { rest += o.saves() * o.weight() }
            }
            let next = if rest > 0.0 { (time - full).max(0.0) / rest } else { scale };
            if next <= scale * 1.001 {
                break;
            }
            scale = next;
        }
    }
    for o in all.iter_mut() {
        let least = LEAST.iter().find(|l| o.far <= l.0).map_or(10.0, |l| l.1) * pace;
        o.rate = if o.saves() < CHEAP { 1.0 } else { (scale * o.weight()).max(least).min(1.0) };
    }
}

impl People {
    /// Empieza otro fotograma: se reparte el tiempo según los del anterior.
    fn begin(&mut self, frame: u64, now: Instant) {
        if let Some(from) = self.started.replace(now) {
            let took = (now - from).as_secs_f32().min(0.2);
            self.pace = if self.pace > 0.0 { self.pace + (took - self.pace) * 0.05 } else { took };
        }
        self.all.retain(|_, o| frame.saturating_sub(o.seen) < FORGET);
        let mut here: Vec<&mut One> = self.all.values_mut().filter(|o| o.seen == self.frame).collect();
        share(TIME, self.pace, &mut here);
        self.frame = frame;
    }

    /// A este no le toca: se dibuja con la postura que ya tiene. `last` es el
    /// último fotograma en que el juego se la calculó.
    fn rests(&mut self, body: usize, frame: u64, last: u64, far: f32) -> bool {
        let count = self.all.len();
        let one = self.all.entry(body).or_insert_with(|| One {
            seen: 0,
            rested: false,
            far,
            cost: [0.0; 2],
            rate: 1.0,
            // Los que llegan a la vez no se animan a la vez.
            turn: (count % 7) as f32 / 7.0,
        });
        if one.seen == frame {
            // Otra vez en el mismo fotograma: un reflejo, por ejemplo.
            return one.rested;
        }
        // Quien acaba de aparecer, o vuelve a verse, tiene una postura de otro momento.
        let fresh = one.seen.saturating_add(1) < frame || last.saturating_add(1) < frame || last > frame;
        one.seen = frame;
        one.far = far;
        one.turn += one.rate;
        one.rested = !fresh && one.turn < 0.999;
        if !one.rested {
            one.turn = (one.turn - 1.0).clamp(0.0, 0.999);
        }
        self.done[usize::from(one.rested)] += 1;
        one.rested
    }

    fn took(&mut self, body: usize, rested: bool, time: f32) {
        if let Some(one) = self.all.get_mut(&body) {
            // Lo que dura una pausa de Windows no es lo que cuesta.
            let c = &mut one.cost[usize::from(rested)];
            *c = if *c > 0.0 { *c + (time.min(*c * 3.0) - *c) * 0.1 } else { time.min(2e-3) };
        }
    }

    /// Lo que ha costado la postura de quien se dibuja con otros.
    fn learn(&mut self, body: usize, time: f32) {
        if let Some(one) = self.all.get_mut(&body) {
            one.cost[1] = BARE;
        }
        self.took(body, false, time + BARE);
    }
}

/// De la cámara a lo más cercano de una caja.
fn distance(eye: [f32; 3], space: [f32; 6]) -> f32 {
    let far = (0..3).map(|i| (eye[i] - eye[i].max(space[i]).min(space[i + 3])).powi(2)).sum::<f32>().sqrt();
    if far.is_finite() { far } else { 0.0 }
}

/// Tu jugador.
pub fn me(actor: usize) {
    ME.store(actor, Ordering::Relaxed);
}

/// Lo enciende o lo apaga. Mientras no se encienda, el juego no se toca.
pub fn enable(on: bool) {
    let on = on && (ON.load(Ordering::Relaxed) || careful::allowed(NAME));
    ON.store(on, Ordering::Relaxed);
    if !on {
        return;
    }
    let Some((base, poses)) = WAITING.try_lock().ok().and_then(|mut w| w.take()) else { return };
    careful::begin([NAME.to_string()]);
    // Aparte: hay que parar el juego un instante, y esto llega de quien lo dibuja.
    std::thread::spawn(move || crate::log::guard("multitudes", || hook_all(base, &poses)));
}

/// Deja listo lo que hará falta si se enciende.
pub fn prepare(base: usize, poses: &Poses) {
    *WAITING.lock().unwrap_or_else(|e| e.into_inner()) = Some((base, poses.clone()));
}

unsafe extern "system" fn draw(this: usize, context: usize, data: *const usize) -> usize {
    unsafe {
        let real = || DRAW.get::<Draw>()(this, context, data);
        if !ON.load(Ordering::Relaxed) || !crate::active() {
            return real();
        }
        let Some(Some((body, rested))) = crate::log::guard("posturas", || turn(data)) else { return real() };
        let from = Instant::now();
        RESTING.set(rested);
        let out = real();
        RESTING.set(false);
        let time = from.elapsed().as_secs_f32();
        if let Ok(mut all) = PEOPLE.try_lock() {
            all.get_or_insert_default().took(body, rested, time);
        }
        out
    }
}

/// La primera vez que se usa de verdad se hace con cuidado.
fn first_time() {
    if !USED.swap(true, Ordering::Relaxed) {
        careful::begin([NAME.to_string()]);
    }
}

/// A quién se va a dibujar y si le vale la postura que tiene. `None` si no es
/// asunto de LeX.
unsafe fn turn(data: *const usize) -> Option<(usize, bool)> {
    unsafe {
        let at = AT.try_lock().ok()?;
        let at = at.as_ref()?;
        let (actor, body) = (*data, *data.byte_add(at.body));
        if actor == 0 || body == 0 || actor == ME.load(Ordering::Relaxed) || *((body + at.menu) as *const u32) == MENU {
            return None;
        }
        first_time();
        let frame = *(at.frame as *const u64);
        let last = (body + at.last) as *mut u64;
        let place = *data.byte_add(PLACE).cast::<[f32; 3]>();
        let far = place.iter().map(|v| v * v).sum::<f32>().sqrt();
        let mut people = PEOPLE.try_lock().ok()?;
        let people = people.get_or_insert_default();
        if people.frame != frame {
            people.begin(frame, Instant::now());
        }
        let rested = people.rests(body, frame, *last, if far.is_finite() { far } else { 0.0 });
        if rested {
            // Con esto el juego da su postura por hecha. El tiempo que se salta
            // no se pierde: lo cuenta entero la próxima vez.
            *last = frame;
        }
        Some((body, rested))
    }
}

unsafe extern "system" fn script(resource: usize, name: *const u64, params: usize, out: *mut f32) -> u8 {
    unsafe {
        if RESTING.get() && *name == BEFORE {
            return 0;
        }
        SCRIPT.get::<Script>()(resource, name, params, out)
    }
}

unsafe extern "system" fn draw_many(lot: usize, context: usize) -> usize {
    unsafe {
        let real = MANY.get::<Two>();
        if !ON.load(Ordering::Relaxed) || !crate::active() || crate::log::guard("lote", || choose(lot, context)).flatten().is_none() {
            return real(lot, context);
        }
        let out = real(lot, context);
        LOT.with_borrow_mut(|lot| {
            lot.open = false;
            lot.spent.sort_unstable_by_key(|s| s.0);
            if let Ok(mut all) = PEOPLE.try_lock() {
                let all = all.get_or_insert_default();
                for one in lot.spent.chunk_by(|a, b| a.0 == b.0) {
                    all.learn(one[0].0, one.iter().map(|s| s.1).sum());
                }
            }
        });
        out
    }
}

/// Decide a quiénes de los que van a dibujarse de una vez les vale la postura que
/// tienen.
unsafe fn choose(lot: usize, context: usize) -> Option<()> {
    unsafe {
        let at = AT.try_lock().ok()?;
        let at = at.as_ref()?;
        let many = at.many.as_ref()?;
        let [from, to] = *((lot + many.list as usize) as *const [usize; 2]);
        let count = to.checked_sub(from)? / ENTRY;
        if from == 0 || !(1..=4096).contains(&count) {
            return None;
        }
        first_time();
        let view = *((*(context as *const usize) + many.camera[0] as usize) as *const usize);
        if view == 0 {
            return None;
        }
        let eye = *((view + many.camera[1] as usize) as *const [f32; 3]);
        let (frame, me) = (*(at.frame as *const u64), ME.load(Ordering::Relaxed));
        let mut people = PEOPLE.try_lock().ok()?;
        let people = people.get_or_insert_default();
        if people.frame != frame {
            people.begin(frame, Instant::now());
        }
        // Se le pregunta al juego por cada uno: mientras, la lista no está prestada.
        let (mut rest, mut spent) = LOT.with_borrow_mut(|lot| (std::mem::take(&mut lot.rest), std::mem::take(&mut lot.spent)));
        rest.clear();
        spent.clear();
        for i in 0..count {
            let actor = *((from + i * ENTRY + WHO) as *const usize);
            if actor == 0 || actor == me {
                continue;
            }
            let body = (*((*(actor as *const usize) + many.body as usize) as *const Body))(actor);
            if body == 0 || *((body + at.menu) as *const u32) == MENU {
                continue;
            }
            let space = *((actor + many.bounds as usize) as *const *const [f32; 6]);
            let far = if space.is_null() { 0.0 } else { distance(eye, *space) };
            let last = (body + at.last) as *mut u64;
            if people.rests(body, frame, *last, far) {
                // Así tampoco se le cuenta el tiempo: lo hará la próxima vez.
                *last = frame;
                rest.push(body);
            }
        }
        LOT.with_borrow_mut(|lot| *lot = Lot { open: true, frame, last: at.last, given: many.given as usize, rest, spent });
        Some(())
    }
}

/// Si se está dibujando a muchos de una vez y a este le vale la postura que tiene.
/// Recibe a quién con lo que haya que restarle.
fn resting(who: impl Fn(&Lot) -> usize) -> Option<(usize, bool)> {
    LOT.with_borrow(|lot| {
        lot.open.then(|| {
            let body = who(lot);
            (body, lot.rest.contains(&body))
        })
    })
}

/// Apunta lo que cuesta algo de alguien.
fn timed(body: usize, what: impl FnOnce() -> usize) -> usize {
    let from = Instant::now();
    let out = what();
    let time = from.elapsed().as_secs_f32();
    LOT.with_borrow_mut(|lot| lot.spent.push((body, time)));
    out
}

unsafe extern "system" fn pose(what: usize, how: usize) -> usize {
    unsafe {
        let real = POSE.get::<Two>();
        match resting(|_| *(what as *const usize)) {
            None => real(what, how),
            Some((body, false)) => timed(body, || real(what, how)),
            Some((body, true)) => {
                // El juego la vuelve a pedir justo antes de dibujar.
                let (last, frame) = LOT.with_borrow(|lot| (lot.last, lot.frame));
                *((body + last) as *mut u64) = frame;
                0
            }
        }
    }
}

/// El guion de antes de animar, de los que van de una vez. Lo que da no se usa.
unsafe extern "system" fn early(script: usize, given: usize) -> usize {
    unsafe {
        let real = EARLY.get::<Two>();
        match resting(|lot| given.wrapping_sub(lot.given)) {
            None => real(script, given),
            Some((body, false)) => timed(body, || real(script, given)),
            Some((_, true)) => 0,
        }
    }
}

/// Cambia una sola llamada del juego por la nuestra.
unsafe fn divert(call: usize, ours: usize, real: &Original) -> Option<()> {
    unsafe {
        let old: [u8; 5] = super::memory::read(call)?;
        if old[0] != 0xE8 {
            return None;
        }
        real.set((call as i64 + 5 + i64::from(i32::from_le_bytes(old[1..].try_into().ok()?))) as usize as *const ());
        // No llega hasta aquí de un salto: pasa por un sitio cercano.
        let near = inline::near_block(call)?;
        std::ptr::copy_nonoverlapping([0xFF, 0x25, 0, 0, 0, 0].as_ptr(), near, 6);
        near.add(6).cast::<usize>().write_unaligned(ours);
        let to = i32::try_from(near as i64 - (call as i64 + 5)).ok()?;
        inline::patch((call + 1) as *mut u8, &to.to_le_bytes()).ok()
    }
}

fn hook_all(base: usize, p: &Poses) {
    *AT.lock().unwrap_or_else(|e| e.into_inner()) = Some(At { body: p.body as usize, menu: p.menu as usize, last: p.last as usize, frame: base + p.frame as usize, many: p.crowd.clone() });
    let hook = |at: u32, ours: *const (), real: &Original| unsafe { inline::install((base + at as usize) as *const u8, ours, real) };
    // Primero el guion: sin él, saltarse una postura dejaría a medias a quien se dibuja.
    match hook(p.script, script as *const (), &SCRIPT).and_then(|()| hook(p.draw, draw as *const (), &DRAW)) {
        Ok(()) => info!("multitudes ligeras: de uno en uno"),
        Err(e) => warning!("multitudes ligeras: {e:?}"),
    }
    let Some(c) = &p.crowd else { return warning!("multitudes ligeras: no se encontró cómo se dibuja a muchos") };
    // Aquí también lo último es quien decide.
    let done = unsafe { divert(base + c.before as usize, early as *const () as usize, &EARLY) }.is_some() && hook(c.pose, pose as *const (), &POSE).and_then(|()| hook(c.draw, draw_many as *const (), &MANY)).is_ok();
    if done { info!("multitudes ligeras: de una vez") } else { warning!("multitudes ligeras: de una vez no se pudo") }
}

/// Cómo va el reparto.
#[cfg(feature = "dev")]
pub fn describe() -> String {
    let mut people = PEOPLE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(p) = people.as_mut() else { return "nadie todavía".into() };
    let mut here: Vec<&One> = p.all.values().filter(|o| o.seen + 2 > p.frame).collect();
    here.sort_by(|a, b| a.far.total_cmp(&b.far));
    let sum: f32 = here.iter().map(|o| o.saves()).sum();
    let used: f32 = here.iter().map(|o| o.saves() * o.rate).sum();
    let list: Vec<String> = here.iter().map(|o| format!("{:.0}m {:.0}us/{:.0}us x{:.2}", o.far, o.cost[0] * 1e6, o.cost[1] * 1e6, o.rate)).collect();
    let done = std::mem::take(&mut p.done);
    format!("{} a la vista, {:.0} FPS; posturas: {:.2} ms sin repartir, {:.2} ms así; calculadas {}, ahorradas {}\n{}", here.len(), 1.0 / p.pace.max(1e-4), sum * 1e3, used * 1e3, done[0], done[1], list.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(far: f32, cost: f32) -> One {
        One { seen: 0, rested: false, far, cost: [cost, cost * 0.3], rate: 1.0, turn: 0.0 }
    }

    /// Lo que se gasta por fotograma con ese reparto.
    fn spent(all: &[One]) -> f32 {
        all.iter().map(|o| o.saves() * o.rate).sum()
    }

    #[test]
    fn far_is_up_to_the_nearest_side() {
        let space = [10.0, 0.0, -0.3, 10.6, 1.8, 0.3];
        assert_eq!(distance([0.0, 1.0, 0.0], space), 10.0);
        assert_eq!(distance([10.2, 1.0, 0.0], space), 0.0);
        assert!((distance([10.3, 4.8, 4.3], space) - 5.0).abs() < 1e-4);
        assert_eq!(distance([f32::NAN; 3], [f32::NAN; 6]), 0.0);
    }

    /// A quien se dibuja con otros se le mide solo la postura: es lo que se ahorra.
    #[test]
    fn those_drawn_together_save_their_whole_pose() {
        let mut p = People::default();
        p.rests(1, 5, 4, 10.0);
        for _ in 0..60 {
            p.learn(1, 220e-6);
        }
        assert!((p.all[&1].saves() - 220e-6).abs() < 1e-6, "{:?}", p.all[&1]);
    }

    /// Son las que lleva escritas el propio juego.
    #[test]
    fn names_are_marked_like_the_game_does() {
        assert_eq!((BEFORE, mark("initialize")), (0xA3D7_3996_ED16_7B5F, 0xB7FA_F6F4_FAE4_13F7));
    }

    #[test]
    fn with_few_people_nothing_changes() {
        let mut all: Vec<One> = (1..=8).map(|i| one(i as f32 * 5.0, 250e-6)).collect();
        share(TIME, 1.0 / 60.0, &mut all.iter_mut().collect::<Vec<_>>());
        assert!(all.iter().all(|o| o.rate == 1.0), "{all:?}");
    }

    #[test]
    fn in_a_crowd_the_near_ones_go_first() {
        let mut all: Vec<One> = (0..60).map(|i| one(3.0 + i as f32 * 0.7, 250e-6)).collect();
        let before = spent(&all);
        share(TIME, 1.0 / 60.0, &mut all.iter_mut().collect::<Vec<_>>());
        assert!(all[0].rate > 0.7, "{}", all[0].rate);
        assert!(all.windows(2).all(|w| w[0].rate >= w[1].rate));
        // Como poco, diez veces por segundo aunque esté lejísimos.
        assert!(all.iter().all(|o| o.rate * 60.0 >= 9.99));
        assert!(spent(&all) < before / 3.0, "{} de {before}", spent(&all));
    }

    #[test]
    fn what_costs_nothing_is_left_alone() {
        let mut all: Vec<One> = (0..60).map(|i| one(20.0, if i % 2 == 0 { 300e-6 } else { 5e-6 })).collect();
        share(TIME, 1.0 / 60.0, &mut all.iter_mut().collect::<Vec<_>>());
        assert!(all.iter().skip(1).step_by(2).all(|o| o.rate == 1.0) && all[0].rate < 0.5);
    }

    #[test]
    fn everybody_gets_a_turn_and_newcomers_go_at_once() {
        let mut p = People::default();
        let start = Instant::now();
        let mut done = [0u32; 50];
        let mut last = [0u64; 50];
        for frame in 100..700u64 {
            p.begin(frame, start + std::time::Duration::from_micros((frame - 100) * 16_667));
            for who in 0..50usize {
                // El último desaparece un rato y vuelve.
                if who == 49 && (300..400).contains(&frame) {
                    continue;
                }
                let rested = p.rests(who + 1, frame, last[who], 4.0 + who as f32);
                assert!(!(rested && (frame == 100 || (who == 49 && frame == 400))), "{who} en {frame}");
                // Dos veces en el mismo fotograma: lo mismo.
                assert_eq!(p.rests(who + 1, frame, frame, 4.0 + who as f32), rested);
                last[who] = frame;
                done[who] += u32::from(!rested);
                p.took(who + 1, rested, if rested { 60e-6 } else { 250e-6 });
            }
        }
        assert!(done[0] > 500, "{done:?}");
        // Diez segundos a diez veces por segundo; el que se fue, algo menos.
        assert!(done.iter().all(|n| *n >= 80), "{done:?}");
        let sum: u32 = done.iter().sum();
        assert!(sum < 50 * 600 * 4 / 10, "{sum}");
    }

    /// Los turnos quedan repartidos: no se animan todos en el mismo fotograma.
    #[test]
    fn turns_do_not_pile_up() {
        let mut p = People::default();
        let start = Instant::now();
        let mut most = 0;
        for frame in 100..500u64 {
            p.begin(frame, start + std::time::Duration::from_micros((frame - 100) * 16_667));
            let mut now = 0;
            for who in 1..=60usize {
                let rested = p.rests(who, frame, frame - 1, 25.0);
                now += u32::from(!rested);
                p.took(who, rested, if rested { 60e-6 } else { 250e-6 });
            }
            if frame > 160 {
                most = most.max(now);
            }
        }
        assert!(most <= 25, "{most} a la vez");
    }
}
