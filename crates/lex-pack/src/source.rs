//! Dónde está el juego, qué paquetes tiene puestos cada usuario y cómo leer un
//! archivo tal como lo vería el juego.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::Value as Json;

use crate::archive::Archive;

/// JSON como lo escribe la gente: con comentarios, comas de más y marca al
/// principio. El juego lo acepta así.
pub fn loose(bytes: &[u8]) -> Option<Json> {
    let text = String::from_utf8_lossy(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes));
    if let Ok(j) = serde_json::from_str(&text) {
        return Some(j);
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut inside = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                inside = !inside;
                out.push(c);
            }
            '\\' if inside => {
                out.push(c);
                out.extend(chars.next());
            }
            '/' if !inside && chars.peek() == Some(&'/') => {
                while chars.peek().is_some_and(|c| *c != '\n') {
                    chars.next();
                }
            }
            '/' if !inside && chars.peek() == Some(&'*') => {
                let mut last = ' ';
                chars.next();
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
            }
            '}' | ']' if !inside => {
                let end = out.trim_end().len();
                if out[..end].ends_with(',') {
                    out.truncate(end - 1);
                }
                out.push(c);
            }
            // Un salto de línea dentro de un texto tampoco es válido.
            '\n' | '\r' | '\t' if inside => out.push(' '),
            c => out.push(c),
        }
    }
    // Hay archivos con cosas sueltas detrás del final.
    serde_json::Deserializer::from_str(&out).into_iter().next()?.ok()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    /// Carpeta del programa (`…\Minecraft for Windows\Content`).
    pub content: PathBuf,
    /// `%APPDATA%\Minecraft Bedrock\Users`.
    pub users: PathBuf,
}

/// Un paquete puesto por el usuario: su variante elegida y su carpeta.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub id: String,
    pub name: String,
    /// La variante elegida, si el paquete trae varias.
    pub variant: Option<String>,
    pub folders: Vec<PathBuf>,
}

/// Un paquete puesto y su variante, como los dice el juego.
pub type Chosen = (String, Option<String>);

impl Layer {
    pub fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.folders.iter().find_map(|f| std::fs::read(f.join(path)).ok())
    }

    /// Todos los archivos de una de sus carpetas; los que mandan, primero.
    pub fn every(&self, folder: &str) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        for f in &self.folders {
            let mut open = vec![f.join(folder)];
            while let Some(dir) = open.pop() {
                let mut all: Vec<PathBuf> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
                all.sort();
                for p in all {
                    if p.is_dir() {
                        open.push(p);
                    } else if p.extension().is_some_and(|e| e == "json") {
                        out.extend(std::fs::read(&p));
                    }
                }
            }
        }
        out
    }
}

fn folders(at: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(at).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    out.sort();
    out
}

/// Para ordenar versiones: `vanilla_1.21.100` va después de `vanilla_1.21.90`.
fn version(name: &str) -> Vec<u32> {
    name.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
}

impl Game {
    pub fn at(content: PathBuf) -> Game {
        let data = PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default());
        Game { content, users: data.join("Minecraft Bedrock").join("Users") }
    }

    /// Busca el juego en los discos del PC.
    pub fn find() -> Option<Game> {
        ('C'..='Z').map(|d| PathBuf::from(format!("{d}:\\XboxGames\\Minecraft for Windows\\Content"))).find(|p| p.join("Minecraft.Windows.exe").exists()).map(Game::at)
    }

    /// La versión como la enseña el juego: `1.26.7101.0` es la 1.26.71.1.
    pub fn version(&self) -> Option<String> {
        let text = std::fs::read(self.content.join("appxmanifest.xml")).ok()?;
        let text = String::from_utf8_lossy(&text);
        let tag = &text[text.find("<Identity")?..];
        let tag = &tag[..tag.find('>')?];
        let raw = tag.split_once("Version=\"")?.1.split_once('"')?.0;
        let n = version(raw);
        let [a, b, c, ..] = n[..] else { return None };
        Some(format!("{a}.{b}.{}.{}", c / 100, c % 100))
    }

    /// Carpeta `com.mojang` de cada cuenta y la compartida.
    pub fn homes(&self) -> Vec<PathBuf> {
        folders(&self.users).into_iter().map(|u| u.join("games").join("com.mojang")).filter(|p| p.is_dir()).collect()
    }

    /// La cuenta que jugó por última vez.
    pub fn current(&self) -> Option<PathBuf> {
        let used = |p: &PathBuf| std::fs::metadata(p.join("minecraftpe").join("options.txt")).and_then(|m| m.modified()).ok();
        self.homes().into_iter().filter(|p| !p.starts_with(self.users.join("Shared"))).filter_map(|p| Some((used(&p)?, p))).max().map(|p| p.1)
    }

    /// Carpeta de cada paquete instalado, por su identificador.
    pub fn installed(&self) -> HashMap<String, (PathBuf, String)> {
        let mut out = HashMap::new();
        let mut add = |folder: &Path| -> bool {
            let Some(j) = std::fs::read(folder.join("manifest.json")).ok().and_then(|b| loose(&b)) else { return false };
            if let Some(id) = j["header"]["uuid"].as_str() {
                out.insert(id.to_lowercase(), (folder.to_path_buf(), j["header"]["name"].as_str().unwrap_or_default().to_string()));
            }
            true
        };
        for home in self.homes() {
            for kind in ["resource_packs", "development_resource_packs"] {
                for folder in folders(&home.join(kind)) {
                    // Algunos vienen dentro de otra carpeta.
                    if !add(&folder) {
                        folders(&folder).iter().for_each(|f| _ = add(f));
                    }
                }
            }
        }
        out
    }

    /// Los paquetes puestos por esa cuenta, el de más arriba primero.
    pub fn active(&self, home: &Path) -> Vec<Layer> {
        let list = std::fs::read(home.join("minecraftpe").join("global_resource_packs.json")).ok().and_then(|b| loose(&b));
        let all: Vec<Chosen> = list.iter().filter_map(Json::as_array).flatten().filter_map(|p| Some((p["pack_id"].as_str()?.to_lowercase(), p["subpack"].as_str().map(str::to_string)))).collect();
        self.layers(&all)
    }

    /// Las carpetas de esos paquetes. Los que no están en el disco no cuentan.
    pub fn layers(&self, chosen: &[Chosen]) -> Vec<Layer> {
        let installed = self.installed();
        chosen
            .iter()
            .filter_map(|(id, variant)| {
                let (folder, name) = installed.get(id)?;
                let inside = variant.as_ref().map(|s| folder.join("subpacks").join(s)).filter(|p| p.is_dir());
                Some(Layer {
                    id: id.clone(),
                    name: name.clone(),
                    variant: variant.clone().filter(|_| inside.is_some()),
                    folders: inside.into_iter().chain([folder.clone()]).collect(),
                })
            })
            .collect()
    }

    pub fn vanilla(&self) -> Vanilla {
        let mut layers: Vec<PathBuf> = folders(&self.content.join("data").join("resource_packs"))
            .into_iter()
            .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n == "vanilla" || n == "vanilla_base" || n.strip_prefix("vanilla_").is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()))))
            .collect();
        layers.sort_by_key(|p| std::cmp::Reverse(version(p.file_name().and_then(|n| n.to_str()).unwrap_or_default())));
        Vanilla { layers, open: Mutex::new(HashMap::new()) }
    }

    /// Lo que hay escrito en `options.txt` de esa cuenta.
    pub fn options(home: &Path) -> HashMap<String, String> {
        let text = std::fs::read(home.join("minecraftpe").join("options.txt")).unwrap_or_default();
        String::from_utf8_lossy(&text).lines().filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect()
    }
}

/// Los recursos del propio juego, con la versión más nueva primero.
pub struct Vanilla {
    pub layers: Vec<PathBuf>,
    open: Mutex<HashMap<PathBuf, Option<Arc<Archive>>>>,
}

impl Vanilla {
    fn archive(&self, path: PathBuf) -> Option<Arc<Archive>> {
        let mut open = self.open.lock().unwrap_or_else(|e| e.into_inner());
        open.entry(path).or_insert_with_key(|p| Archive::open(p).map(Arc::new)).clone()
    }

    /// Un archivo de una versión concreta del juego, suelto o empaquetado.
    fn read_in(&self, layer: &Path, path: &str) -> Option<Vec<u8>> {
        if let Ok(b) = std::fs::read(layer.join(path)) {
            return Some(b);
        }
        let (folder, name) = path.rsplit_once('/')?;
        let archive = self.archive(layer.join("__brarchive").join(format!("{folder}.brarchive")))?;
        archive.get(name).map(<[u8]>::to_vec)
    }

    pub fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.layers.iter().find_map(|l| self.read_in(l, path))
    }

    /// El archivo en todas las versiones que lo tengan, la más nueva primero.
    pub fn every(&self, path: &str) -> Vec<Vec<u8>> {
        self.layers.iter().filter_map(|l| self.read_in(l, path)).collect()
    }

    /// Todo lo que hay en una carpeta, en todas las versiones, la más nueva
    /// primero.
    pub fn folder(&self, folder: &str) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        for l in &self.layers {
            for e in std::fs::read_dir(l.join(folder)).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "json")) {
                out.extend(std::fs::read(e.path()));
            }
            if let Some(a) = self.archive(l.join("__brarchive").join(format!("{folder}.brarchive"))) {
                out.extend(a.names().filter_map(|n| a.get(n)).map(<[u8]>::to_vec));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_json_like_the_game_accepts() {
        let j = loose(b"\xEF\xBB\xBF// arriba\n{ \"a\": \"x // no es comentario\", /* medio */ \"b\": [1, 2, ], \"c\": \"di \\\"hola\\\"\", } ").unwrap();
        assert_eq!(j, serde_json::json!({"a": "x // no es comentario", "b": [1, 2], "c": "di \"hola\""}));
        assert_eq!(loose(b"{\"a\": 1}\n}"), Some(serde_json::json!({"a": 1})));
        assert_eq!(loose(b"{ roto"), None);
    }

    #[test]
    fn versions_sort_like_numbers() {
        assert!(version("vanilla_1.21.100") > version("vanilla_1.21.90"));
        assert!(version("vanilla_1.14") > version("vanilla"));
    }
}
