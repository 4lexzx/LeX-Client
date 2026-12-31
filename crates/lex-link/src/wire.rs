//! Lo que se dicen un cliente y el servicio: textos en JSON.
//!
//! Lo que no se conozca se salta, para que convivan versiones distintas. Nunca viaja texto
//! libre: solo claves y nombres de cosméticos, y quien los recibe solo usa los que ya tiene.

use std::collections::BTreeMap;

use serde_json::{Map, Value as Json, json};

use crate::Key;

/// La versión de esta forma de hablar.
pub const VERSION: u64 = 1;
/// Lo más largo que puede ser un mensaje.
pub const LONGEST: usize = 16 * 1024;
/// Cuántas claves puede tener uno mismo, y cuántas puede tener delante.
pub const MOST_ME: usize = 8;
pub const MOST_SEEN: usize = 800;
/// Lo que cabe en lo que lleva alguien.
const MOST_WORN: usize = 40;

/// Lo que lleva alguien: en cada hueco, el nombre de su cosmético.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Look(BTreeMap<String, String>);

fn word(text: &str, most: usize) -> bool {
    !text.is_empty() && text.len() <= most && text.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.'))
}

impl Look {
    pub fn set(&mut self, slot: &str, id: &str) {
        if word(slot, 24) && word(id, 48) && self.0.len() < MOST_WORN {
            self.0.insert(slot.into(), id.into());
        }
    }
    pub fn get(&self, slot: &str) -> Option<&str> {
        self.0.get(slot).map(String::as_str)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0.iter().map(|(a, b)| (a.as_str(), b.as_str()))
    }

    pub fn from_json(j: &Json) -> Look {
        let mut look = Look::default();
        for (slot, id) in j.as_object().into_iter().flatten() {
            look.set(slot, id.as_str().unwrap_or_default());
        }
        look
    }
    pub fn to_json(&self) -> Json {
        Json::Object(self.0.iter().map(|(a, b)| (a.clone(), json!(b))).collect())
    }
}

/// Algo que hace alguien en este momento, como un emote.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Act {
    pub kind: String,
    pub what: String,
    /// A quién se lo hace.
    pub on: Option<Key>,
}

impl Act {
    fn from_json(j: &Json) -> Option<Act> {
        let part = |name: &str| j[name].as_str().filter(|t| word(t, 48)).map(String::from);
        Some(Act { kind: part("kind")?, what: part("what")?, on: j["on"].as_str().and_then(Key::parse) })
    }
    fn write(&self, to: &mut Map<String, Json>) {
        to.insert("kind".into(), json!(self.kind));
        to.insert("what".into(), json!(self.what));
        if let Some(on) = self.on {
            to.insert("on".into(), json!(on.to_string()));
        }
    }
}

/// Lo que dice un cliente.
#[derive(Clone, PartialEq, Debug)]
pub enum Up {
    /// Lo primero. El secreto es de cada instalación, y nunca se reparte.
    Hello { version: u64, secret: String, me: Vec<Key>, look: Look },
    /// Cómo sale en las listas de los demás.
    Me(Vec<Key>),
    Look(Look),
    /// A quién tiene delante: los que llegan y los que se van. `all` es que empieza de cero.
    See { all: bool, add: Vec<Key>, gone: Vec<Key> },
    Act(Act),
}

/// Lo que dice el servicio. A cada persona le pone un número mientras esté conectada.
#[derive(Clone, PartialEq, Debug)]
pub enum Down {
    Hello { people: u32 },
    /// Quién es cada clave, o nadie, y lo que lleva cada uno.
    Seen { who: Vec<(Key, Option<u32>)>, looks: Vec<(u32, Look)> },
    Act { who: u32, act: Act },
    /// No se puede seguir, y no sirve de nada volver a intentarlo.
    Bye(String),
}

fn keys(j: &Json, most: usize) -> Vec<Key> {
    let mut out = Vec::new();
    for k in j.as_array().into_iter().flatten().filter_map(|k| Key::parse(k.as_str()?)).take(most) {
        if most > 32 || !out.contains(&k) {
            out.push(k);
        }
    }
    out
}
fn texts(keys: &[Key]) -> Json {
    keys.iter().map(|k| json!(k.to_string())).collect()
}

impl Up {
    pub fn parse(text: &str) -> Option<Up> {
        let j: Json = serde_json::from_str(text).ok().filter(|_| text.len() <= LONGEST)?;
        Some(match j["t"].as_str()? {
            "hello" => Up::Hello {
                version: j["v"].as_u64()?,
                secret: j["secret"].as_str().filter(|s| (16..=128).contains(&s.len()))?.into(),
                me: keys(&j["me"], MOST_ME),
                look: Look::from_json(&j["look"]),
            },
            "me" => Up::Me(keys(&j["me"], MOST_ME)),
            "look" => Up::Look(Look::from_json(&j["look"])),
            "see" => Up::See { all: j["all"].as_bool().unwrap_or(false), add: keys(&j["add"], MOST_SEEN), gone: keys(&j["gone"], MOST_SEEN) },
            "act" => Up::Act(Act::from_json(&j)?),
            _ => return None,
        })
    }

    pub fn text(&self) -> String {
        match self {
            Up::Hello { version, secret, me, look } => json!({ "t": "hello", "v": version, "secret": secret, "me": texts(me), "look": look.to_json() }),
            Up::Me(me) => json!({ "t": "me", "me": texts(me) }),
            Up::Look(look) => json!({ "t": "look", "look": look.to_json() }),
            Up::See { all, add, gone } => {
                let mut j = json!({ "t": "see" });
                if *all {
                    j["all"] = json!(true);
                }
                for (name, list) in [("add", add), ("gone", gone)] {
                    if !list.is_empty() {
                        j[name] = texts(list);
                    }
                }
                j
            }
            Up::Act(act) => {
                let mut j = Map::from_iter([("t".to_string(), json!("act"))]);
                act.write(&mut j);
                Json::Object(j)
            }
        }
        .to_string()
    }
}

impl Down {
    pub fn parse(text: &str) -> Option<Down> {
        let j: Json = serde_json::from_str(text).ok()?;
        let id = |j: &Json| j.as_u64().and_then(|n| u32::try_from(n).ok());
        Some(match j["t"].as_str()? {
            "hello" => Down::Hello { people: id(&j["people"]).unwrap_or(0) },
            "seen" => Down::Seen {
                who: j["who"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((Key::parse(k)?, id(v)))).collect(),
                looks: j["look"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.parse().ok()?, Look::from_json(v)))).collect(),
            },
            "act" => Down::Act { who: id(&j["who"])?, act: Act::from_json(&j)? },
            "bye" => Down::Bye(j["why"].as_str().unwrap_or_default().into()),
            _ => return None,
        })
    }

    pub fn text(&self) -> String {
        match self {
            Down::Hello { people } => json!({ "t": "hello", "v": VERSION, "people": people }),
            Down::Seen { who, looks } => {
                let mut j = json!({ "t": "seen" });
                if !who.is_empty() {
                    j["who"] = Json::Object(who.iter().map(|(k, id)| (k.to_string(), json!(id))).collect());
                }
                if !looks.is_empty() {
                    j["look"] = Json::Object(looks.iter().map(|(id, l)| (id.to_string(), l.to_json())).collect());
                }
                j
            }
            Down::Act { who, act } => {
                let mut j = Map::from_iter([("t".to_string(), json!("act")), ("who".to_string(), json!(who))]);
                act.write(&mut j);
                Json::Object(j)
            }
            Down::Bye(why) => json!({ "t": "bye", "why": why }),
        }
        .to_string()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn wearing(all: &[(&str, &str)]) -> Look {
        let mut look = Look::default();
        for (slot, id) in all {
            look.set(slot, id);
        }
        look
    }

    #[test]
    fn everything_comes_back_the_same() {
        let [a, b] = [Key::xuid(7).unwrap(), Key::name("Ana").unwrap()];
        let look = wearing(&[("cape", "cape-ender"), ("wings", "wings-mini-venom")]);
        let act = Act { kind: "emote".into(), what: "float".into(), on: Some(b) };
        for up in [
            Up::Hello { version: 1, secret: "0123456789abcdef".into(), me: vec![a, b], look: look.clone() },
            Up::Me(vec![b]),
            Up::Look(look.clone()),
            Up::See { all: true, add: vec![a, b], gone: vec![] },
            Up::See { all: false, add: vec![], gone: vec![b] },
            Up::Act(act.clone()),
        ] {
            assert_eq!(Up::parse(&up.text()), Some(up));
        }
        for down in [
            Down::Hello { people: 12 },
            Down::Seen { who: vec![(a, Some(3)), (b, None)], looks: vec![(3, look)] },
            Down::Seen { who: vec![], looks: vec![(3, Look::default())] },
            Down::Act { who: 9, act },
            Down::Bye("old".into()),
        ] {
            assert_eq!(Down::parse(&down.text()), Some(down));
        }
    }

    /// Nadie puede mandar textos suyos a los demás.
    #[test]
    fn there_is_no_free_text() {
        let look = Look::from_json(&json!({ "cape": "¡Hola!", "wings": "wings-ok", "head": "con espacios", "Cape": "x", "pet": 5, "aura": "a".repeat(49), "body": "" }));
        assert_eq!(look, wearing(&[("wings", "wings-ok")]));
        let many: Map<String, Json> = (0..500).map(|i| (format!("s{i}"), json!("x"))).collect();
        assert_eq!(Look::from_json(&Json::Object(many)).iter().count(), MOST_WORN);
        assert_eq!(Up::parse(r#"{"t":"act","kind":"emote","what":"Hola a todos"}"#), None);
    }

    #[test]
    fn nonsense_is_ignored() {
        for bad in ["", "{}", "[]", "null", "{\"t\":5}", "{\"t\":\"otra\"}", "{\"t\":\"hello\"}", "{\"t\":\"hello\",\"v\":1,\"secret\":\"corto\"}", "{\"t\":\"act\"}"] {
            assert_eq!(Up::parse(bad), None, "{bad}");
            assert!(Down::parse(bad).is_none_or(|d| matches!(d, Down::Hello { .. })), "{bad}");
        }
        assert_eq!(Up::parse(r#"{"t":"see","add":["x","n0123456789abcdef",3],"nuevo":true}"#), Some(Up::See { all: false, add: vec![Key::parse("n0123456789abcdef").unwrap()], gone: vec![] }));
        assert_eq!(Up::parse(&format!(r#"{{"t":"me","me":[],"x":"{}"}}"#, "a".repeat(LONGEST))), None);
        // Muy hondo no puede tumbar a nadie.
        assert_eq!(Up::parse(&"[".repeat(LONGEST)), None);
    }
}
