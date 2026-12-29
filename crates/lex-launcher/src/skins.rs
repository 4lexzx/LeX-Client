//! Tus skins: las que guardas en LeX y la que lleva puesta Minecraft.
//!
//! Minecraft copia tu skin propia en `custom_skins\<código>.png` y apunta en sus
//! opciones cuál de ellas llevas. Al cambiar ese archivo, el juego sale con la
//! nueva la próxima vez que se abre. Si los brazos son finos o normales lo dice
//! el perfil del personaje.

use std::ffi::c_void;
use std::io;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::SystemTime;

use eframe::egui::Context;
use lex_cosmetics::body;
use lex_cosmetics::stage::Skin;
use lex_pack::Game;
use lex_ui::skins::{Saved, Skins};
use serde_json::json;

use crate::data;

/// Así empieza una skin propia; las de la tienda llevan otro código.
const OWN: &str = "aaaaaaaa-7b21-4637-9b63-8ad63622ef01_";
/// Donde se apuntan los brazos que se han elegido a mano para cada una.
const ARMS: &str = "brazos.json";

/// Escribe un archivo de forma que nunca quede a medias.
fn save(at: &Path, bytes: &[u8]) -> io::Result<()> {
    let part = at.with_extension("lex-parte");
    std::fs::write(&part, bytes)?;
    std::fs::rename(&part, at)
}

fn stamp(at: &Path) -> Option<SystemTime> {
    std::fs::metadata(at).and_then(|m| m.modified()).ok()
}

fn read_skin(at: &Path) -> Option<Skin> {
    std::fs::read(at).ok().and_then(|b| body::decode(&b)).filter(|p| fits(p.w, p.h)).map(Skin::new)
}

/// Los tamaños que admite Minecraft.
fn fits(w: usize, h: usize) -> bool {
    matches!((w, h), (64, 64) | (64, 32) | (128, 128))
}

/// Lo que el juego dice de tu skin.
#[derive(Clone, Debug, PartialEq)]
struct Worn {
    file: PathBuf,
    /// El archivo con los perfiles del personaje.
    profile: Option<PathBuf>,
}

/// El archivo de la skin propia de una cuenta, si es que lleva una.
fn worn(home: &Path) -> Option<Worn> {
    let options = Game::options(home);
    let code = options.get("game_skintypefull")?.strip_prefix(OWN)?;
    // Nada que pueda salirse de la carpeta.
    if code.is_empty() || !code.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return None;
    }
    let file = home.join("custom_skins").join(format!("{code}.png"));
    file.is_file().then(|| Worn { file, profile: profile(home) })
}

/// Los perfiles del personaje están en `ud<número>.dat`; vale el más nuevo.
fn profile(home: &Path) -> Option<PathBuf> {
    let ours = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix("ud")).and_then(|n| n.strip_suffix(".dat")).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    std::fs::read_dir(home).ok()?.flatten().map(|e| e.path()).filter(ours).filter_map(|p| Some((stamp(&p)?, p))).max().map(|p| p.1)
}

/// El texto entre comillas que sigue a una clave.
fn value(text: &str, key: &str, within: Range<usize>) -> Option<Range<usize>> {
    let at = within.start + text[within.clone()].find(key)? + key.len();
    let open = at + text[at..within.end].find('"')? + 1;
    let close = open + text[open..within.end].find('"')?;
    Some(open..close)
}

/// Dónde dice el perfil cómo son los brazos de tu skin: `slim` o `wide`. Se
/// cambia solo esa palabra: lo demás es del juego y se queda como está.
fn arms_at(text: &str) -> Option<Range<usize>> {
    // «persona_profile_persona2» es «personaProfile2».
    let used = &text[value(text, "\"lastUsedPersonaSlot\"", 0..text.len())?];
    let number = &used[used.trim_end_matches(|c: char| c.is_ascii_digit()).len()..];
    if number.is_empty() {
        return None;
    }
    let key = format!("\"personaProfile{number}\"");
    let from = text.find(&key)? + key.len();
    let to = text[from..].find("\"personaProfile").map_or(text.len(), |i| from + i);
    value(text, "\"cs_arm\"", from..to).filter(|r| matches!(&text[r.clone()], "slim" | "wide"))
}

fn arms(profile: &Path) -> Option<bool> {
    let text = String::from_utf8(std::fs::read(profile).ok()?).ok()?;
    arms_at(&text).map(|r| &text[r] == "slim")
}

fn set_arms(profile: &Path, slim: bool) -> io::Result<()> {
    let mut text = String::from_utf8(std::fs::read(profile)?).map_err(io::Error::other)?;
    let Some(at) = arms_at(&text) else { return Ok(()) };
    let wanted = if slim { "slim" } else { "wide" };
    if &text[at.clone()] == wanted {
        return Ok(());
    }
    // De lo que había antes de LeX se guarda una copia, una sola vez.
    if let Some(name) = profile.file_name() {
        let folder = data::dir().join("antes-de-lex");
        let copy = folder.join(name);
        if !copy.exists() {
            std::fs::create_dir_all(&folder)?;
            std::fs::copy(profile, copy)?;
        }
    }
    text.replace_range(at, wanted);
    save(profile, text.as_bytes())
}

/// La skin que se verá en el juego, si es una propia.
pub fn current(game: &Game) -> Option<Skin> {
    let w = worn(&game.current()?)?;
    let mut s = read_skin(&w.file)?;
    s.slim = w.profile.and_then(|p| arms(&p)).unwrap_or(s.slim);
    Some(s)
}

/// Un nombre que valga para un archivo.
fn tidy(name: &str) -> String {
    let clean: String = name.chars().map(|c| if c.is_control() || "\\/:*?\"<>|_".contains(c) { ' ' } else { c }).collect();
    let short: String = clean.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    let short = short.trim_end_matches([' ', '.']);
    if short.is_empty() { "Skin".into() } else { short.into() }
}

/// Las skins guardadas y la que lleva el juego.
pub struct Locker {
    game: Option<Game>,
    folder: PathBuf,
    /// El archivo de cada una de las guardadas.
    files: Vec<PathBuf>,
    pub view: Skins,
    worn: Option<Worn>,
    now: Option<Arc<Skin>>,
    /// Cuándo cambió por última vez cada archivo que se mira.
    seen: Option<[Option<SystemTime>; 4]>,
    /// Puesta con el juego abierto, que al cerrarse guarda lo suyo: entonces se
    /// comprueba que siga ahí.
    again: Option<(PathBuf, Vec<u8>, bool)>,
}

impl Locker {
    pub fn new(game: Option<Game>) -> Locker {
        Locker { game, folder: data::dir().join("skins"), files: Vec::new(), view: Skins::default(), worn: None, now: None, seen: None, again: None }
    }

    /// La que lleva el juego, si es una propia.
    pub fn skin(&self) -> Option<Arc<Skin>> {
        self.now.clone()
    }

    /// Mira si algo ha cambiado. `true` si hay que volver a enseñarlo.
    pub fn look(&mut self, playing: bool) -> bool {
        if self.game.is_none() {
            if !playing {
                return false;
            }
            self.game = Game::find();
        }
        let Some(home) = self.game.as_ref().and_then(Game::current) else { return false };
        if !playing && let Some((file, bytes, slim)) = self.again.take() {
            // Si mientras tanto se eligió otra en el juego, manda esa.
            if let Some(w) = worn(&home).filter(|w| w.file == file) {
                if std::fs::read(&file).is_ok_and(|b| b != bytes) {
                    _ = save(&file, &bytes);
                }
                if let Some(p) = w.profile {
                    _ = set_arms(&p, slim);
                }
            }
            self.view.waiting = false;
            self.seen = None;
        }
        let w = self.worn.as_ref();
        let now = [stamp(&home.join("minecraftpe").join("options.txt")), w.and_then(|w| stamp(&w.file)), w.and_then(|w| stamp(w.profile.as_ref()?)), stamp(&self.folder)];
        if self.seen == Some(now) {
            return false;
        }
        self.worn = worn(&home);
        self.read();
        let w = self.worn.as_ref();
        self.seen = Some([now[0], w.and_then(|w| stamp(&w.file)), w.and_then(|w| stamp(w.profile.as_ref()?)), stamp(&self.folder)]);
        true
    }

    /// Lee lo guardado y lo que lleva el juego.
    fn read(&mut self) {
        let slim = self.worn.as_ref().and_then(|w| arms(w.profile.as_ref()?));
        self.now = self.worn.as_ref().and_then(|w| read_skin(&w.file)).map(|mut s| {
            s.slim = slim.unwrap_or(s.slim);
            Arc::new(s)
        });
        self.list();
        // La que llevas se guarda siempre: al ponerte otra no se pierde.
        if let Some(mine) = self.now.clone()
            && self.view.on.is_none()
            && self.keep("Mi skin", &mine).is_ok()
        {
            self.list();
        }
        (self.view.can, self.view.slim) = (self.worn.is_some(), slim);
    }

    /// Las guardadas, la última primero.
    fn list(&mut self) {
        let mut all: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(&self.folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"))).filter_map(|p| Some((stamp(&p)?, p))).collect();
        all.sort_by(|a, b| b.cmp(a));
        let old: Vec<(PathBuf, Arc<Skin>)> = self.files.drain(..).zip(self.view.all.drain(..).map(|s| s.skin)).collect();
        for (_, file) in all {
            let Some(skin) = read_skin(&file) else { continue };
            // Si sigue igual se queda la de antes: su dibujo ya está hecho.
            let skin = old.iter().find(|o| o.0 == file && *o.1 == skin).map_or_else(|| Arc::new(skin), |o| o.1.clone());
            self.view.all.push(Saved { name: file.file_stem().unwrap_or_default().to_string_lossy().into_owned(), skin });
            self.files.push(file);
        }
        self.view.on = self.now.as_ref().and_then(|n| self.view.all.iter().position(|s| s.skin.picture == n.picture));
    }

    fn keep(&self, name: &str, skin: &Skin) -> io::Result<PathBuf> {
        std::fs::create_dir_all(&self.folder)?;
        let name = tidy(name);
        let file = (1..).map(|n| self.folder.join(if n == 1 { format!("{name}.png") } else { format!("{name} {n}.png") })).find(|p| !p.exists()).unwrap_or_default();
        save(&file, &body::encode(&skin.picture))?;
        Ok(file)
    }

    /// Guarda una nueva. Devuelve cuál es.
    pub fn add(&mut self, from: &Path) -> Result<usize, String> {
        let long = std::fs::metadata(from).map_err(|e| format!("No se puede abrir ese archivo: {e}"))?.len();
        let bytes = if long < 4 << 20 { std::fs::read(from).map_err(|e| format!("No se puede leer ese archivo: {e}"))? } else { Vec::new() };
        let picture = body::decode(&bytes).ok_or("Ese archivo no es una imagen PNG.")?;
        if !fits(picture.w, picture.h) {
            return Err(format!("Esa imagen mide {}×{}. Una skin mide 64×64, 64×32 o 128×128.", picture.w, picture.h));
        }
        let skin = Skin::new(picture);
        if let Some(i) = self.view.all.iter().position(|s| s.skin.picture == skin.picture) {
            return Ok(i);
        }
        let file = self.keep(&from.file_stem().unwrap_or_default().to_string_lossy(), &skin).map_err(|e| format!("No se pudo guardar la skin: {e}"))?;
        self.list();
        self.files.iter().position(|f| *f == file).ok_or_else(|| "No se pudo guardar la skin.".into())
    }

    /// Los brazos que se eligieron a mano para una, por el nombre de su archivo.
    fn chosen(&self, i: usize) -> Option<bool> {
        data::read(&self.folder.join(ARMS)).get(self.files[i].file_name()?.to_str()?)?.as_bool()
    }

    /// Pone una de las guardadas en el juego.
    pub fn put_on(&mut self, i: usize, playing: bool) -> Result<(), String> {
        let Some(w) = self.worn.clone() else { return Err("Elige antes una skin propia en el vestidor de Minecraft.".into()) };
        let Some(s) = self.view.all.get(i) else { return Ok(()) };
        let slim = self.chosen(i).unwrap_or(s.skin.slim);
        let bytes = body::encode(&s.skin.picture);
        save(&w.file, &bytes).map_err(|e| format!("No se pudo poner la skin: {e}"))?;
        self.finish(w, bytes, slim, playing)
    }

    pub fn arms(&mut self, slim: bool, playing: bool) -> Result<(), String> {
        let Some(w) = self.worn.clone() else { return Ok(()) };
        if let Some(name) = self.view.on.and_then(|i| self.files[i].file_name()).and_then(|n| n.to_str()) {
            let at = self.folder.join(ARMS);
            let mut all = data::read(&at);
            all.insert(name.into(), json!(slim));
            data::write(&at, &all);
        }
        let bytes = std::fs::read(&w.file).map_err(|e| format!("No se pudo leer la skin: {e}"))?;
        self.finish(w, bytes, slim, playing)
    }

    fn finish(&mut self, w: Worn, bytes: Vec<u8>, slim: bool, playing: bool) -> Result<(), String> {
        if let Some(p) = &w.profile {
            set_arms(p, slim).map_err(|e| format!("No se pudieron cambiar los brazos: {e}"))?;
        }
        if playing {
            self.again = Some((w.file, bytes, slim));
            self.view.waiting = true;
        }
        self.seen = None;
        Ok(())
    }

    /// Quita una de la lista: va a la papelera de Windows.
    pub fn discard(&mut self, i: usize) {
        if self.view.on != Some(i)
            && let Some(file) = self.files.get(i)
        {
            recycle(file);
            self.seen = None;
        }
    }
}

fn wide(s: impl AsRef<std::ffi::OsStr>) -> impl Iterator<Item = u16> {
    use std::os::windows::ffi::OsStrExt;
    s.as_ref().encode_wide().collect::<Vec<_>>().into_iter()
}

#[repr(C)]
struct FileOperation {
    window: *mut c_void,
    what: u32,
    from: *const u16,
    to: *const u16,
    flags: u16,
    aborted: i32,
    names: *mut c_void,
    title: *const u16,
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHFileOperationW(op: *mut FileOperation) -> i32;
}

fn recycle(file: &Path) {
    const DELETE: u32 = 3;
    // Se puede recuperar, sin preguntas ni ventanas de Windows.
    const QUIET: u16 = 0x40 | 0x10 | 0x4 | 0x400;
    let from: Vec<u16> = wide(file).chain([0, 0]).collect();
    let mut op = FileOperation { window: std::ptr::null_mut(), what: DELETE, from: from.as_ptr(), to: std::ptr::null(), flags: QUIET, aborted: 0, names: std::ptr::null_mut(), title: std::ptr::null() };
    unsafe { SHFileOperationW(&mut op) };
}

#[repr(C)]
struct OpenFile {
    size: u32,
    owner: *mut c_void,
    instance: *mut c_void,
    filter: *const u16,
    custom: *mut u16,
    custom_len: u32,
    filter_index: u32,
    file: *mut u16,
    file_len: u32,
    title_out: *mut u16,
    title_len: u32,
    folder: *const u16,
    title: *const u16,
    flags: u32,
    name_at: u16,
    extension_at: u16,
    extension: *const u16,
    data: isize,
    hook: *mut c_void,
    template: *const u16,
    reserved: *mut c_void,
    reserved2: u32,
    flags_ex: u32,
}
#[link(name = "comdlg32")]
unsafe extern "system" {
    fn GetOpenFileNameW(o: *mut OpenFile) -> i32;
}
#[link(name = "ole32")]
unsafe extern "system" {
    fn CoInitializeEx(reserved: *mut c_void, how: u32) -> i32;
    fn CoUninitialize();
}

/// La ventana de Windows para elegir un archivo. Va en su propio hilo, así la
/// del launcher sigue viva detrás.
pub fn ask(owner: isize, send: Sender<Option<PathBuf>>, ctx: Context) {
    _ = std::thread::Builder::new().name("lex-archivo".into()).spawn(move || {
        const EXPLORER: u32 = 0x80000;
        const MUST_EXIST: u32 = 0x1000 | 0x800;
        const KEEP_FOLDER: u32 = 0x8;
        const NO_READ_ONLY: u32 = 0x4;
        let filter: Vec<u16> = wide("Skins (*.png)\0*.png\0\0").collect();
        let title: Vec<u16> = wide("Elige tu skin").chain([0]).collect();
        let mut name = vec![0u16; 4096];
        let picked = unsafe {
            let com = CoInitializeEx(std::ptr::null_mut(), 0x2 | 0x4);
            let mut o: OpenFile = std::mem::zeroed();
            (o.size, o.owner, o.filter, o.filter_index) = (size_of::<OpenFile>() as u32, owner as *mut c_void, filter.as_ptr(), 1);
            (o.file, o.file_len, o.title) = (name.as_mut_ptr(), name.len() as u32, title.as_ptr());
            o.flags = EXPLORER | MUST_EXIST | KEEP_FOLDER | NO_READ_ONLY;
            let ok = GetOpenFileNameW(&mut o) != 0;
            if com >= 0 {
                CoUninitialize();
            }
            ok
        };
        let len = name.iter().position(|c| *c == 0).unwrap_or(0);
        _ = send.send((picked && len > 0).then(|| {
            use std::os::windows::ffi::OsStringExt;
            std::ffi::OsString::from_wide(&name[..len]).into()
        }));
        ctx.request_repaint();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lex_cosmetics::model::Picture;

    const PROFILES: &str = r##"{
   "ProfileVersion" : 67,
   "Synchronized" : {
      "personaProfile" : { "personaCollection" : { "universalApp" : [ { "lastUsedPersonaSlot" : "persona_profile_persona2", "typeId" : "skin" } ] } },
      "personaProfile1" : { "personaCollection" : { "universalApp" : [ { "arm" : "slim", "cs_arm" : "slim", "skin" : true } ] } },
      "personaProfile2" : { "personaCollection" : { "universalApp" : [ { "arm" : "wide", "cs_arm" : "slim", "skin" : true } ] } },
      "personaProfile3" : { "personaCollection" : { "universalApp" : [ { "arm" : "slim", "cs_arm" : "wide", "skin" : false } ] } }
   }
}"##;

    #[test]
    fn only_the_arms_in_use_change() {
        let at = arms_at(PROFILES).expect("los brazos");
        assert_eq!(&PROFILES[at.clone()], "slim");
        let mut new = PROFILES.to_string();
        new.replace_range(at, "wide");
        let (a, b): (serde_json::Value, serde_json::Value) = (serde_json::from_str(PROFILES).unwrap(), serde_json::from_str(&new).unwrap());
        let arm = |j: &serde_json::Value, n: &str| j["Synchronized"][n]["personaCollection"]["universalApp"][0]["cs_arm"].as_str().unwrap().to_string();
        assert_eq!((arm(&a, "personaProfile2"), arm(&b, "personaProfile2")), ("slim".into(), "wide".into()));
        for other in ["personaProfile1", "personaProfile3"] {
            assert_eq!(arm(&a, other), arm(&b, other));
        }
        assert_eq!(new.len(), PROFILES.len());
        // Lo que no se entiende no se toca.
        assert_eq!(arms_at("{}"), None);
        assert_eq!(arms_at(&PROFILES.replace("persona_profile_persona2", "otra")), None);
        assert_eq!(arms_at(&PROFILES.replace("persona_profile_persona2", "persona_profile_persona9")), None);
    }

    /// Una cuenta de mentira, con su skin y sus perfiles.
    fn account(name: &str) -> (PathBuf, Locker) {
        let root = std::env::temp_dir().join(format!("lex-skins-{name}-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&root);
        let home = root.join("Users").join("1").join("games").join("com.mojang");
        for f in ["minecraftpe", "custom_skins"] {
            std::fs::create_dir_all(home.join(f)).unwrap();
        }
        std::fs::write(home.join("minecraftpe").join("options.txt"), format!("game_skintypefull:{OWN}ab12-cd\r\notra:1\r\n")).unwrap();
        std::fs::write(home.join("custom_skins").join("ab12-cd.png"), body::encode(&paint(64, 64, 10))).unwrap();
        std::fs::write(home.join("ud123.dat"), PROFILES).unwrap();
        let game = Game { content: root.clone(), users: root.join("Users") };
        let mut l = Locker::new(Some(game));
        l.folder = root.join("skins");
        (root, l)
    }
    fn paint(w: usize, h: usize, tone: u8) -> Picture {
        let mut p = Picture::new(w, h);
        p.px.fill([tone, 90, 200, 255]);
        p
    }

    #[test]
    fn the_skin_changes_in_the_game_and_the_old_one_is_kept() {
        let (root, mut l) = account("cambio");
        assert!(l.look(false));
        // La que ya llevaba queda guardada y marcada.
        assert_eq!((l.view.all.len(), l.view.on, l.view.can, l.view.slim), (1, Some(0), true, Some(true)));
        assert_eq!(l.view.all[0].name, "Mi skin");
        assert!(!l.look(false), "sin cambios no hay nada que volver a leer");

        let file = root.join("mi_skin: nueva?.png".replace([':', '?'], ""));
        std::fs::write(&file, body::encode(&paint(64, 64, 77))).unwrap();
        let i = l.add(&file).unwrap();
        assert_eq!(l.view.all[i].name, "mi skin nueva");
        assert_eq!(l.add(&file).unwrap(), i, "la misma no se guarda dos veces");
        l.put_on(i, false).unwrap();
        assert!(l.look(false));
        assert_eq!(l.view.on, Some(i));
        assert_eq!(l.skin().unwrap().picture, paint(64, 64, 77));
        // Es una skin de brazos normales, y el juego lo sabe.
        assert_eq!(l.view.slim, Some(false));
        l.arms(true, false).unwrap();
        l.look(false);
        assert_eq!(l.view.slim, Some(true));
        // Vuelve la de antes; al ponerse la nueva recuerda los brazos elegidos.
        let old = l.view.all.iter().position(|s| s.name == "Mi skin").unwrap();
        l.put_on(old, false).unwrap();
        l.look(false);
        assert_eq!((l.skin().unwrap().picture.clone(), l.view.slim), (paint(64, 64, 10), Some(false)));
        l.put_on(l.view.all.iter().position(|s| s.name == "mi skin nueva").unwrap(), false).unwrap();
        l.look(false);
        assert_eq!(l.view.slim, Some(true));
        _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn with_the_game_open_it_is_put_again_when_it_closes() {
        let (root, mut l) = account("abierto");
        l.look(true);
        let file = root.join("otra.png");
        std::fs::write(&file, body::encode(&paint(128, 128, 5))).unwrap();
        let i = l.add(&file).unwrap();
        l.put_on(i, true).unwrap();
        l.look(true);
        assert!(l.view.waiting);
        // El juego, al cerrarse, deja la suya.
        let mine = l.worn.clone().unwrap().file;
        std::fs::write(&mine, body::encode(&paint(64, 64, 10))).unwrap();
        l.look(false);
        assert!(!l.view.waiting);
        assert_eq!(l.skin().unwrap().picture, paint(128, 128, 5));
        _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn what_is_not_a_skin_is_explained() {
        let (root, mut l) = account("raras");
        l.look(false);
        let file = root.join("foto.png");
        std::fs::write(&file, body::encode(&paint(300, 200, 5))).unwrap();
        assert!(l.add(&file).unwrap_err().contains("300×200"));
        std::fs::write(&file, b"hola").unwrap();
        assert!(l.add(&file).unwrap_err().contains("PNG"));
        // Una antigua, de 64×32, se guarda ya completa.
        std::fs::write(&file, body::encode(&paint(64, 32, 5))).unwrap();
        let i = l.add(&file).unwrap();
        assert_eq!((l.view.all[i].skin.picture.w, l.view.all[i].skin.picture.h), (64, 64));
        assert_eq!(tidy("  a_b  c?.. "), "a b c");
        assert_eq!(tidy("???"), "Skin");
        _ = std::fs::remove_dir_all(&root);
    }
}
