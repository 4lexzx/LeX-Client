//! Un módulo: algo que se puede encender, con sus ajustes.

use crate::value::{Color, Key, Kind, Value};
use serde_json::{Map, Value as Json};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Category {
    Hud,
    Pvp,
    Visual,
    Utility,
    Performance,
}

impl Category {
    pub const ALL: [Category; 5] = [Category::Hud, Category::Pvp, Category::Visual, Category::Utility, Category::Performance];

    pub fn label(self) -> &'static str {
        match self {
            Category::Hud => "HUD",
            Category::Pvp => "PvP",
            Category::Visual => "Visual",
            Category::Utility => "Utilidad",
            Category::Performance => "Rendimiento",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Setting {
    /// Nombre con el que se guarda y se enseña.
    pub name: &'static str,
    pub help: &'static str,
    pub kind: Kind,
    pub value: Value,
    pub default: Value,
    /// Aspecto común a todo el HUD (va en su propio apartado).
    pub style: bool,
    /// Solo se enseña si ese otro ajuste está encendido.
    pub needs: Option<&'static str>,
    /// Nombre que se enseña, si no es el mismo con el que se guarda.
    pub label: &'static str,
    /// Va plegado en «Más opciones»: casi nadie necesita tocarlo.
    pub extra: bool,
}

impl Setting {
    fn new(name: &'static str, kind: Kind, value: Value) -> Self {
        Setting { name, help: "", kind, value, default: value, style: false, needs: None, label: name, extra: false }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn extra(mut self) -> Self {
        self.extra = true;
        self
    }

    pub fn help(mut self, help: &'static str) -> Self {
        self.help = help;
        self
    }

    pub fn needs(mut self, other: &'static str) -> Self {
        self.needs = Some(other);
        self
    }

    pub fn is_default(&self) -> bool {
        self.value == self.default
    }
}

pub fn toggle(name: &'static str, on: bool) -> Setting {
    Setting::new(name, Kind::Toggle, Value::Bool(on))
}

pub fn slider(name: &'static str, value: f32, min: f32, max: f32, step: f32, unit: &'static str) -> Setting {
    Setting::new(name, Kind::Slider { min, max, step, unit }, Value::Float(value))
}

pub fn count(name: &'static str, value: i32, min: i32, max: i32, unit: &'static str) -> Setting {
    Setting::new(name, Kind::Count { min, max, unit }, Value::Int(value))
}

pub fn choice(name: &'static str, value: usize, options: &'static [&'static str]) -> Setting {
    Setting::new(name, Kind::Choice(options), Value::Choice(value))
}

pub fn color(name: &'static str, value: Color) -> Setting {
    Setting::new(name, Kind::Color, Value::Color(value))
}

pub fn key(name: &'static str, code: u16) -> Setting {
    Setting::new(name, Kind::Key, Value::Key(Key::new(code)))
}

/// Una opción del propio juego que un módulo mantiene en un valor.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tweak {
    Fixed(&'static str, f32),
    /// La opción toma el valor de un ajuste del módulo, multiplicado por esto.
    From(&'static str, &'static str, f32),
    /// Solo mientras un ajuste está encendido: ajuste, opción y valor.
    When(&'static str, &'static str, f32),
}

#[derive(Clone, Debug)]
pub struct Module {
    /// Nombre con el que se guarda. No cambia nunca.
    pub id: &'static str,
    /// Nombre que se enseña.
    pub label: &'static str,
    pub help: &'static str,
    pub category: Category,
    pub enabled: bool,
    pub default_on: bool,
    /// Lugar inicial en pantalla (0–1 del hueco libre). Solo en módulos de HUD.
    pub home: Option<[f32; 2]>,
    pub place: [f32; 2],
    /// Trozos que se pueden colocar sueltos (cada pieza de la armadura). `None`
    /// = todavía en su sitio de fábrica.
    pub parts: Vec<Option<[f32; 2]>>,
    /// Tamaño propio de cada trozo, además del del módulo.
    pub sizes: Vec<f32>,
    pub settings: Vec<Setting>,
    pub tweaks: &'static [Tweak],
    pub keybind: Key,
    /// Se puede usar con una tecla que lo enciende y apaga.
    pub bindable: bool,
    pub favorite: bool,
    pub search: &'static str,
    /// Datos propios del módulo que no son ajustes (la cuadrícula de la mira…).
    pub extra: Map<String, Json>,
}

const SETTLED: &str = "sitio";

impl Module {
    pub fn setting(&self, name: &str) -> Option<&Setting> {
        self.settings.iter().find(|s| s.name == name)
    }

    pub fn setting_mut(&mut self, name: &str) -> Option<&mut Setting> {
        self.settings.iter_mut().find(|s| s.name == name)
    }

    pub fn on(&self, name: &str) -> bool {
        matches!(self.setting(name).map(|s| s.value), Some(Value::Bool(true)))
    }

    pub fn float(&self, name: &str) -> f32 {
        match self.setting(name).map(|s| s.value) {
            Some(Value::Float(v)) => v,
            Some(Value::Int(v)) => v as f32,
            _ => 0.0,
        }
    }

    pub fn int(&self, name: &str) -> i32 {
        match self.setting(name).map(|s| s.value) {
            Some(Value::Int(v)) => v,
            Some(Value::Choice(v)) => v as i32,
            Some(Value::Float(v)) => v.round() as i32,
            _ => 0,
        }
    }

    pub fn choice(&self, name: &str) -> usize {
        match self.setting(name).map(|s| s.value) {
            Some(Value::Choice(v)) => v,
            _ => 0,
        }
    }

    pub fn color(&self, name: &str) -> Color {
        match self.setting(name).map(|s| s.value) {
            Some(Value::Color(v)) => v,
            _ => Color::WHITE,
        }
    }

    pub fn key(&self, name: &str) -> Key {
        match self.setting(name).map(|s| s.value) {
            Some(Value::Key(v)) => v,
            _ => Key::NONE,
        }
    }

    pub fn set(&mut self, name: &str, value: Value) {
        if let Some(s) = self.setting_mut(name) {
            s.value = value;
        }
    }

    pub fn is_hud(&self) -> bool {
        self.home.is_some()
    }

    /// Ya se miró si en su sitio de fábrica caía encima de otro. Solo se mira la
    /// primera vez que se enciende: luego manda donde lo deje cada uno.
    pub fn settled(&self) -> bool {
        self.extra.contains_key(SETTLED)
    }

    pub fn settle(&mut self) {
        self.extra.insert(SETTLED.into(), true.into());
    }

    pub fn reset(&mut self) {
        for s in &mut self.settings {
            s.value = s.default;
        }
        self.place = self.home.unwrap_or_default();
        self.gather();
        self.extra.remove("grid");
        self.extra.remove(SETTLED);
    }

    /// Los trozos sueltos vuelven a su sitio y a su tamaño de fábrica.
    pub fn gather(&mut self) {
        self.parts.fill(None);
        self.sizes.fill(1.0);
    }

    /// El tamaño con el que se ve un trozo, o el módulo entero.
    pub fn scale(&self, part: Option<usize>) -> f32 {
        self.float("Escala") * part.and_then(|i| self.sizes.get(i)).copied().unwrap_or(1.0)
    }

    pub fn set_scale(&mut self, part: Option<usize>, scale: f32) {
        let whole = self.float("Escala").max(0.01);
        match part.and_then(|i| self.sizes.get_mut(i)) {
            Some(size) => *size = scale / whole,
            None => self.set("Escala", Value::Float(scale)),
        }
    }

    /// Las opciones del juego que este módulo mantiene ahora mismo.
    pub fn wants(&self) -> Vec<(&'static str, f32)> {
        let mut out: Vec<(&'static str, f32)> = self
            .tweaks
            .iter()
            .filter_map(|t| match *t {
                Tweak::Fixed(tag, v) => Some((tag, v)),
                Tweak::From(tag, setting, by) => Some((tag, self.float(setting) * by)),
                Tweak::When(setting, tag, v) => self.on(setting).then_some((tag, v)),
            })
            .collect();
        if self.id == "Optimizador" {
            let level = self.choice("Nivel");
            let own = level == 2;
            out.extend(crate::catalog::OPTIMIZER.iter().filter(|(at, setting, ..)| if own { self.on(setting) } else { usize::from(*at) <= level }).map(|(_, _, tag, v)| (*tag, *v)));
        }
        out
    }

    /// Si un ajuste se debe enseñar ahora mismo.
    pub fn shows(&self, s: &Setting) -> bool {
        s.needs.is_none_or(|n| {
            // «Otro=Opción|Opción» = solo con alguna de esas elegida.
            if let Some((name, wanted)) = n.split_once('=') {
                return self.setting(name).is_some_and(|s| matches!((s.kind, s.value), (Kind::Choice(o), Value::Choice(i)) if o.get(i).is_some_and(|o| wanted.split('|').any(|w| w == *o))));
            }
            // «!Otro» = solo cuando el otro está apagado.
            let (name, wanted) = n.strip_prefix('!').map_or((n, true), |n| (n, false));
            let on = match self.setting(name).map(|s| s.value) {
                Some(Value::Bool(on)) => on,
                Some(Value::Choice(c)) => c != 0,
                _ => true,
            };
            on == wanted
        })
    }
}
