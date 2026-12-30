//! Los dedos. Cada uno es de quien lo recibe al apoyarse, hasta que se levanta:
//! del menú de LeX si está abierto, de uno de sus botones, o del juego.

use std::ffi::c_int;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use egui::{Event, Modifiers, PointerButton, TouchDeviceId, TouchId, TouchPhase, pos2};

/// Un botón de LeX en la pantalla: su número y dónde se puede tocar, en píxeles.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Zone {
    pub id: u8,
    pub rect: [f32; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Down,
    Move,
    Up,
    /// Android se lo ha quitado: no cuenta como pulsado.
    Lost,
}

/// Lo que hace un dedo en uno de los botones.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Press {
    pub id: u8,
    pub phase: Phase,
    pub at: [f32; 2],
    pub from: [f32; 2],
    /// Cuándo se apoyó y cuándo pasa esto.
    pub since: f64,
    pub time: f64,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Owner {
    Game,
    Menu,
    Button(u8),
}

struct Finger {
    id: i32,
    owner: Owner,
    at: [f32; 2],
    from: [f32; 2],
    /// Lo más que se ha apartado de donde se apoyó.
    far: f32,
    since: f64,
}

/// Un toque corto y quieto en el juego cuenta como un clic.
const TAP: f64 = 0.28;
const STILL: f32 = 30.0;

pub struct Touches {
    fingers: Vec<Finger>,
    zones: Vec<Zone>,
    open: bool,
    /// El dedo que hace de puntero en el menú: el primero que se apoya.
    lead: Option<i32>,
    events: Vec<Event>,
    presses: Vec<Press>,
    taps: Vec<f64>,
    /// Lo que toca es un ratón con este botón. Su cursor sigue ahí al soltar.
    mouse: Option<PointerButton>,
}

const MOVED: c_int = 2;
const LOST: c_int = 3;

impl Touches {
    pub const fn new() -> Touches {
        Touches { fingers: Vec::new(), zones: Vec::new(), open: false, lead: None, events: Vec::new(), presses: Vec::new(), taps: Vec::new(), mouse: None }
    }

    /// Devuelve si el dedo es de LeX y el juego no tiene que enterarse.
    fn touch(&mut self, action: c_int, id: i32, x: f32, y: f32, now: f64) -> bool {
        let at = [x, y];
        match action {
            0 | 5 => self.down(id, at, now),
            MOVED => self.moved(id, at, now),
            1 | 6 => self.up(id, at, now, false),
            LOST => {
                self.up(id, at, now, true);
                false
            }
            _ => false,
        }
    }

    fn down(&mut self, id: i32, at: [f32; 2], now: f64) -> bool {
        // Si se perdió cuándo se levantó, es como si lo hiciera ahora.
        self.up(id, at, now, true);
        let zone = self.zones.iter().rev().find(|z| z.rect[0] <= at[0] && at[0] <= z.rect[2] && z.rect[1] <= at[1] && at[1] <= z.rect[3]);
        let owner = match zone {
            _ if self.open => Owner::Menu,
            Some(z) => Owner::Button(z.id),
            None => Owner::Game,
        };
        self.fingers.push(Finger { id, owner, at, from: at, far: 0.0, since: now });
        self.tell(id, Phase::Down, now);
        owner != Owner::Game
    }

    fn moved(&mut self, id: i32, at: [f32; 2], now: f64) -> bool {
        let Some(f) = self.fingers.iter_mut().find(|f| f.id == id) else { return false };
        if f.at != at {
            f.at = at;
            f.far = f.far.max((at[0] - f.from[0]).hypot(at[1] - f.from[1]));
            self.tell(id, Phase::Move, now);
        }
        // Todos los dedos se mueven en un solo aviso: si el juego tiene alguno, el
        // aviso es suyo. Del que es de LeX no hace caso, porque no lo vio apoyarse.
        self.fingers.iter().all(|f| f.owner != Owner::Game)
    }

    fn up(&mut self, id: i32, at: [f32; 2], now: f64, lost: bool) -> bool {
        let Some(i) = self.fingers.iter().position(|f| f.id == id) else { return false };
        if !lost {
            self.fingers[i].at = at;
        }
        self.tell(id, if lost { Phase::Lost } else { Phase::Up }, now);
        let f = self.fingers.swap_remove(i);
        if f.owner == Owner::Game && !lost && now - f.since < TAP && f.far < STILL && self.taps.len() < 256 {
            self.taps.push(f.since);
        }
        f.owner != Owner::Game
    }

    fn tell(&mut self, id: i32, phase: Phase, now: f64) {
        let Some(f) = self.fingers.iter().find(|f| f.id == id) else { return };
        match f.owner {
            Owner::Game => {}
            Owner::Button(button) => {
                let press = Press { id: button, phase, at: f.at, from: f.from, since: f.since, time: now };
                // De varios movimientos seguidos solo interesa el último.
                match self.presses.last_mut() {
                    Some(last) if phase == Phase::Move && last.phase == Phase::Move && last.id == button => *last = press,
                    _ => self.presses.push(press),
                }
            }
            Owner::Menu => {
                let pos = pos2(f.at[0], f.at[1]);
                let how = match phase {
                    Phase::Down => TouchPhase::Start,
                    Phase::Move => TouchPhase::Move,
                    Phase::Up => TouchPhase::End,
                    Phase::Lost => TouchPhase::Cancel,
                };
                if self.mouse.is_none() {
                    self.events.push(Event::Touch { device_id: TouchDeviceId(0), id: TouchId(id as u64), phase: how, pos, force: None });
                }
                if phase == Phase::Down && self.lead.is_none() {
                    self.lead = Some(id);
                }
                if self.lead != Some(id) {
                    return;
                }
                let which = self.mouse.unwrap_or(PointerButton::Primary);
                let button = |pressed| Event::PointerButton { pos, button: which, pressed, modifiers: Modifiers::NONE };
                match phase {
                    Phase::Down => self.events.extend([Event::PointerMoved(pos), button(true)]),
                    Phase::Move => self.events.push(Event::PointerMoved(pos)),
                    Phase::Up if self.mouse.is_some() => self.events.push(button(false)),
                    Phase::Up => self.events.extend([button(false), Event::PointerGone]),
                    Phase::Lost => self.events.push(Event::PointerGone),
                }
                if matches!(phase, Phase::Up | Phase::Lost) {
                    self.lead = None;
                }
            }
        }
    }

    /// Los avisos hasta que se levanta el dedo: lo demás es para el siguiente
    /// dibujo. Si no, un toque muy corto se iría antes de llegar a ningún sitio.
    fn take_events(&mut self) -> Vec<Event> {
        let end = self.events.iter().position(|e| matches!(e, Event::PointerButton { pressed: false, .. }));
        let rest = self.events.split_off(end.map_or(self.events.len(), |i| i + 1));
        std::mem::replace(&mut self.events, rest)
    }

    /// Se abre o se cierra el menú: los dedos de antes ya no son de nadie.
    fn turned(&mut self, open: bool) {
        self.open = open;
        self.lead = None;
        self.events.clear();
        if open {
            self.events.push(Event::PointerGone);
        }
        for f in self.fingers.iter_mut().filter(|f| f.owner == Owner::Menu) {
            f.owner = Owner::Button(u8::MAX);
        }
    }
}

impl Default for Touches {
    fn default() -> Self {
        Self::new()
    }
}

static TOUCHES: Mutex<Touches> = Mutex::new(Touches::new());
/// Los que se han apoyado en la pantalla, sean de quien sean.
static FINGERS: AtomicU32 = AtomicU32::new(0);

fn touches() -> std::sync::MutexGuard<'static, Touches> {
    TOUCHES.lock().unwrap_or_else(|e| e.into_inner())
}

pub extern "C" fn on_touch(action: c_int, finger: c_int, x: f32, y: f32) -> bool {
    crate::log::guard("toque", || {
        if !crate::active() {
            return false;
        }
        let mouse = super::window::mouse_held();
        let by = crate::gfx::size::ratio();
        let (x, y) = (x * by, y * by);
        let mut t = touches();
        if matches!(action, 0 | 5) {
            t.mouse = mouse;
            if mouse.is_none() {
                super::using(super::TOUCH);
                FINGERS.fetch_add(1, Ordering::Relaxed);
            }
        }
        t.touch(action, finger, x, y, crate::now())
    })
    .unwrap_or(false)
}

/// Dónde están ahora los botones de LeX.
pub fn set_zones(zones: Vec<Zone>) {
    touches().zones = zones;
}
pub fn turned(open: bool) {
    touches().turned(open);
}
pub fn take_events() -> Vec<Event> {
    touches().take_events()
}
pub fn take_presses() -> Vec<Press> {
    std::mem::take(&mut touches().presses)
}
pub fn take_fingers() -> u32 {
    FINGERS.swap(0, Ordering::Relaxed)
}
pub fn take_taps() -> Vec<f64> {
    std::mem::take(&mut touches().taps)
}
/// Quedan toques del menú por repartir: hay que dibujar otra vez.
pub fn waiting() -> bool {
    !touches().events.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_button() -> Touches {
        Touches { zones: vec![Zone { id: 3, rect: [100.0, 100.0, 200.0, 200.0] }], ..Touches::new() }
    }

    #[test]
    fn a_mouse_clicks_with_the_button_you_press_and_stays_there() {
        let mut t = Touches { mouse: Some(PointerButton::Secondary), ..Touches::new() };
        t.turned(true);
        t.take_events();
        t.touch(0, 0, 10.0, 20.0, 1.0);
        t.touch(1, 0, 10.0, 20.0, 1.1);
        let click = |pressed| Event::PointerButton { pos: pos2(10.0, 20.0), button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE };
        assert_eq!(t.take_events(), [Event::PointerMoved(pos2(10.0, 20.0)), click(true), click(false)]);
        assert!(t.take_events().is_empty());
    }

    #[test]
    fn the_game_never_sees_the_finger_on_a_button() {
        let mut t = with_button();
        assert!(t.touch(0, 0, 150.0, 150.0, 1.0));
        assert!(t.touch(2, 0, 160.0, 150.0, 1.1) && t.touch(1, 0, 160.0, 150.0, 1.2));
        let all = std::mem::take(&mut t.presses);
        assert_eq!(all.iter().map(|p| (p.id, p.phase)).collect::<Vec<_>>(), [(3, Phase::Down), (3, Phase::Move), (3, Phase::Up)]);
        assert_eq!((all[2].from, all[2].at, all[2].since), ([150.0, 150.0], [160.0, 150.0], 1.0));
        assert!(t.taps.is_empty() && t.fingers.is_empty());
    }

    #[test]
    fn walking_while_pressing_a_button_does_not_stop() {
        let mut t = with_button();
        // Un dedo en el mando del juego y otro en un botón de LeX.
        assert!(!t.touch(0, 0, 900.0, 800.0, 1.0));
        assert!(t.touch(5, 1, 150.0, 150.0, 1.1));
        // Se mueven los dos a la vez: el aviso es del juego, y LeX también lo ve.
        assert!(!t.touch(2, 0, 940.0, 800.0, 1.2) && !t.touch(2, 1, 150.0, 170.0, 1.2));
        assert_eq!(t.presses.last().unwrap().at, [150.0, 170.0]);
        assert!(t.touch(6, 1, 150.0, 170.0, 1.3));
        assert!(!t.touch(1, 0, 940.0, 800.0, 1.4));
        // Mantener el mando no es un toque.
        assert!(t.taps.is_empty());
    }

    #[test]
    fn a_short_touch_on_the_game_is_a_click() {
        let mut t = with_button();
        t.touch(0, 0, 900.0, 300.0, 2.0);
        t.touch(1, 0, 904.0, 300.0, 2.1);
        t.touch(0, 0, 900.0, 300.0, 3.0);
        t.touch(2, 0, 990.0, 300.0, 3.05);
        t.touch(1, 0, 990.0, 300.0, 3.1);
        assert_eq!(t.taps, [2.0]);
    }

    #[test]
    fn with_the_menu_open_every_finger_is_for_the_menu() {
        let mut t = with_button();
        t.turned(true);
        t.take_events();
        // Apoyar y levantar antes del siguiente dibujo: el puntero no se va aún.
        assert!(t.touch(0, 0, 150.0, 150.0, 1.0) && t.touch(1, 0, 150.0, 150.0, 1.01));
        let first = t.take_events();
        assert!(matches!(first.last(), Some(Event::PointerButton { pressed: false, .. })), "{first:?}");
        assert_eq!(t.take_events(), [Event::PointerGone]);
        assert!(t.presses.is_empty());
        // Con dos dedos, solo el primero mueve el puntero.
        t.touch(0, 0, 10.0, 10.0, 2.0);
        t.touch(5, 1, 50.0, 50.0, 2.1);
        t.touch(2, 1, 60.0, 60.0, 2.2);
        let moves = t.take_events().iter().filter(|e| matches!(e, Event::PointerMoved(_))).count();
        assert_eq!(moves, 1);
        // El cursor de un ratón no se va al soltar.
        t.mouse = Some(PointerButton::Primary);
        t.touch(1, 0, 10.0, 10.0, 2.25);
        assert!(matches!(t.take_events().last(), Some(Event::PointerButton { pressed: false, .. })) && t.events.is_empty());
        t.mouse = None;
        t.touch(0, 0, 10.0, 10.0, 2.26);
        // Al cerrarse con el dedo puesto, levantarlo no le llega al juego.
        t.turned(false);
        assert!(t.touch(6, 1, 60.0, 60.0, 2.3) && t.touch(1, 0, 10.0, 10.0, 2.4));
    }
}
