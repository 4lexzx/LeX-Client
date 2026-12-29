//! Valores que puede tener un ajuste, y cómo se guardan en `client.json`.

use serde_json::{Value as Json, json};

/// Color con los canales en orden rojo, verde, azul, opacidad.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Color(pub [u8; 4]);

impl Color {
    pub const WHITE: Color = Color([255; 4]);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color([r, g, b, 255])
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color([r, g, b, a])
    }

    /// En el archivo va como un entero ARGB, igual que en las versiones anteriores.
    pub fn to_argb(self) -> u32 {
        let [r, g, b, a] = self.0;
        u32::from_be_bytes([a, r, g, b])
    }

    pub fn from_argb(v: u32) -> Self {
        let [a, r, g, b] = v.to_be_bytes();
        Color([r, g, b, a])
    }

    pub fn with_alpha(self, a: u8) -> Self {
        Color([self.0[0], self.0[1], self.0[2], a])
    }

    pub fn from_hsv(h: f32, s: f32, v: f32) -> Self {
        let h = h.rem_euclid(1.0) * 6.0;
        let f = h.fract();
        let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
        let (r, g, b) = match h as u32 {
            0 => (v, t, p),
            1 => (q, v, p),
            2 => (p, v, t),
            3 => (p, q, v),
            4 => (t, p, v),
            _ => (v, p, q),
        };
        let c = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
        Color([c(r), c(g), c(b), 255])
    }

    pub fn mix(self, other: Color, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Color(std::array::from_fn(|i| (self.0[i] as f32 + (other.0[i] as f32 - self.0[i] as f32) * t).round() as u8))
    }
}

/// Una tecla o botón del ratón, con sus modificadores. `code` 0 = ninguna.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Key {
    pub code: u16,
    pub control: bool,
    pub alt: bool,
    pub shift: bool,
}

impl Key {
    pub const NONE: Key = Key::new(0);

    pub const fn new(code: u16) -> Self {
        Key { code, control: false, alt: false, shift: false }
    }

    pub fn is_set(self) -> bool {
        self.code != 0
    }

    pub fn label(self) -> String {
        if !self.is_set() {
            return "Ninguna".into();
        }
        let mut out = String::new();
        for (on, name) in [(self.control, "Ctrl+"), (self.alt, "Alt+"), (self.shift, "Mayús+")] {
            if on {
                out.push_str(name);
            }
        }
        out + &key_name(self.code)
    }

    fn to_json(self) -> Json {
        json!({ "alt": self.alt, "control": self.control, "key": self.code, "shift": self.shift })
    }

    fn from_json(j: &Json) -> Option<Self> {
        let flag = |n: &str| j.get(n).and_then(Json::as_bool).unwrap_or(false);
        Some(Key { code: j.get("key")?.as_u64()?.try_into().ok()?, control: flag("control"), alt: flag("alt"), shift: flag("shift") })
    }
}

/// Nombre de una tecla de Windows tal y como la llama un teclado en español.
pub fn key_name(code: u16) -> String {
    let fixed = match code {
        1 => "Clic izq",
        2 => "Clic der",
        4 => "Rueda",
        5 => "Ratón 4",
        6 => "Ratón 5",
        8 => "Retroceso",
        9 => "Tab",
        13 => "Intro",
        16 => "Mayús",
        17 => "Ctrl",
        18 => "Alt",
        19 => "Pausa",
        20 => "Bloq Mayús",
        27 => "Esc",
        32 => "Espacio",
        33 => "Re Pág",
        34 => "Av Pág",
        35 => "Fin",
        36 => "Inicio",
        37 => "Izquierda",
        38 => "Arriba",
        39 => "Derecha",
        40 => "Abajo",
        44 => "Impr Pant",
        45 => "Insertar",
        46 => "Supr",
        91 | 92 => "Windows",
        106 => "Num *",
        107 => "Num +",
        109 => "Num -",
        110 => "Num .",
        111 => "Num /",
        144 => "Bloq Num",
        160 => "Mayús izq",
        161 => "Mayús der",
        162 => "Ctrl izq",
        163 => "Ctrl der",
        164 => "Alt izq",
        165 => "Alt Gr",
        186 => "`",
        187 => "+",
        188 => ",",
        189 => "-",
        190 => ".",
        191 => "Ç",
        192 => "Ñ",
        219 => "'",
        220 => "º",
        221 => "¡",
        222 => "´",
        226 => "<",
        _ => "",
    };
    match code {
        _ if !fixed.is_empty() => fixed.into(),
        48..=57 | 65..=90 => char::from(code as u8).to_string(),
        96..=105 => format!("Num {}", code - 96),
        112..=135 => format!("F{}", code - 111),
        _ => format!("Tecla {code}"),
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Value {
    Bool(bool),
    Float(f32),
    Int(i32),
    Choice(usize),
    Color(Color),
    Key(Key),
}

/// Qué admite un ajuste y cómo se enseña.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Toggle,
    Slider { min: f32, max: f32, step: f32, unit: &'static str },
    Count { min: i32, max: i32, unit: &'static str },
    Choice(&'static [&'static str]),
    Color,
    Key,
}

impl Value {
    pub fn to_json(self) -> Json {
        match self {
            Value::Bool(v) => json!(v),
            Value::Float(v) => json!(v),
            Value::Int(v) => json!(v),
            Value::Choice(v) => json!(v),
            Value::Color(v) => json!(v.to_argb()),
            Value::Key(v) => v.to_json(),
        }
    }

    /// Lee un valor guardado. Lo que no encaja con el ajuste se ignora, y lo que
    /// se sale de sus límites se recorta: un archivo editado a mano no rompe nada.
    pub fn from_json(kind: Kind, j: &Json) -> Option<Value> {
        Some(match kind {
            Kind::Toggle => Value::Bool(j.as_bool()?),
            Kind::Slider { min, max, .. } => Value::Float((j.as_f64()? as f32).clamp(min, max)),
            Kind::Count { min, max, .. } => Value::Int((j.as_f64()? as i32).clamp(min, max)),
            Kind::Choice(names) => Value::Choice((j.as_u64()? as usize).min(names.len() - 1)),
            Kind::Color => Value::Color(Color::from_argb(j.as_u64()? as u32)),
            Kind::Key => Value::Key(Key::from_json(j)?),
        })
    }
}

pub(crate) fn key_json(k: Key) -> Json {
    k.to_json()
}

pub(crate) fn key_from(j: &Json) -> Option<Key> {
    Key::from_json(j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_keep_the_old_format() {
        // Valores copiados de un client.json de la versión anterior.
        assert_eq!(Color::from_argb(4284596223), Color::rgb(0x61, 0xBF, 0xFF));
        assert_eq!(Color::from_argb(2348810240), Color::rgba(0, 0, 0, 0x8C));
        assert_eq!(Color::rgba(1, 2, 3, 4).to_argb(), 0x0401_0203);
    }

    #[test]
    fn hsv_covers_the_wheel() {
        assert_eq!(Color::from_hsv(0.0, 1.0, 1.0), Color::rgb(255, 0, 0));
        assert_eq!(Color::from_hsv(1.0 / 3.0, 1.0, 1.0), Color::rgb(0, 255, 0));
        assert_eq!(Color::from_hsv(-1.0 / 3.0, 1.0, 1.0), Color::rgb(0, 0, 255));
        assert_eq!(Color::from_hsv(0.3, 0.0, 1.0), Color::WHITE);
    }

    #[test]
    fn bad_values_do_not_break_a_setting() {
        let s = Kind::Slider { min: 0.5, max: 3.0, step: 0.1, unit: "" };
        assert_eq!(Value::from_json(s, &json!(99)), Some(Value::Float(3.0)));
        assert_eq!(Value::from_json(s, &json!("hola")), None);
        assert_eq!(Value::from_json(Kind::Choice(&["a", "b"]), &json!(7)), Some(Value::Choice(1)));
        assert_eq!(Value::from_json(Kind::Key, &json!({ "key": 71 })), Some(Value::Key(Key::new(71))));
        assert_eq!(Key::new(71).label(), "G");
        assert_eq!(Key { shift: true, ..Key::new(112) }.label(), "Mayús+F1");
    }
}
