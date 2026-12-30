//! Lo que se le pide a Android: la hora, la memoria, carpetas e hilos. Fuera del
//! celular (pruebas y vistas previas) hace lo justo.

use std::fmt::Arguments;
use std::net::UdpSocket;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Dónde se dice que quedan las capturas.
pub const PICTURES: &str = "tu galería, en LeX Client";

fn since_epoch() -> std::time::Duration {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default()
}

/// Año, mes y día del calendario a partir de los días desde 1970.
#[cfg_attr(target_os = "android", allow(dead_code))]
fn date(days: i64) -> [i64; 3] {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    [yoe + era * 400 + i64::from(month <= 2), month, doy - (153 * mp + 2) / 5 + 1]
}

#[cfg(target_os = "android")]
fn local() -> ([i64; 3], [u32; 3]) {
    let mut out: libc::tm = unsafe { std::mem::zeroed() };
    let now = since_epoch().as_secs() as libc::time_t;
    unsafe { libc::localtime_r(&now, &mut out) };
    ([i64::from(out.tm_year) + 1900, i64::from(out.tm_mon) + 1, i64::from(out.tm_mday)], [out.tm_hour as u32, out.tm_min as u32, out.tm_sec as u32])
}

#[cfg(not(target_os = "android"))]
fn local() -> ([i64; 3], [u32; 3]) {
    let s = since_epoch().as_secs() as i64;
    let of_day = s.rem_euclid(86_400) as u32;
    (date(s.div_euclid(86_400)), [of_day / 3600, of_day / 60 % 60, of_day % 60])
}

/// Hora, minuto y segundo, y las milésimas.
pub fn clock() -> ([u32; 3], u32) {
    (local().1, since_epoch().subsec_millis())
}

/// Día, hora y un nombre de archivo con los dos.
pub fn local_time() -> (String, [u32; 3], String) {
    let ([year, month, day], [h, m, s]) = local();
    let day = format!("{year:04}-{month:02}-{day:02}");
    let file = format!("{day}_{h:02}.{m:02}.{s:02}.{:03}", since_epoch().subsec_millis());
    (day, [h, m, s], file)
}

/// Memoria que usa el juego.
pub fn memory_mb() -> u32 {
    #[cfg(target_os = "android")]
    if let Some(pages) = std::fs::read_to_string("/proc/self/statm").ok().and_then(|t| t.split_whitespace().nth(1)?.parse::<u64>().ok()) {
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as u64;
        return (pages * page >> 20) as u32;
    }
    0
}

/// Letra de Android, para lo que no traen las de LeX.
pub fn font() -> Option<Vec<u8>> {
    #[cfg(target_os = "android")]
    const PLACES: [&str; 3] = ["/system/fonts/Roboto-Regular.ttf", "/system/fonts/SamsungOneUI-400.ttf", "/system/fonts/DroidSans.ttf"];
    #[cfg(not(target_os = "android"))]
    const PLACES: [&str; 1] = [r"C:\Windows\Fonts\segoeui.ttf"];
    PLACES.iter().find_map(|p| std::fs::read(p).ok())
}

/// Con qué usuario del celular se está: 0 si solo hay uno.
#[cfg(target_os = "android")]
fn user() -> u32 {
    unsafe { libc::getuid() / 100_000 }
}

/// La memoria compartida, donde están las fotos.
#[cfg(target_os = "android")]
fn shared() -> PathBuf {
    PathBuf::from(format!("/storage/emulated/{}", user()))
}

/// El nombre de la aplicación que lleva el juego dentro.
#[cfg(target_os = "android")]
pub fn package() -> Option<String> {
    let raw = std::fs::read("/proc/self/cmdline").ok()?;
    let name = raw.split(|b| *b == 0).next()?;
    let name = std::str::from_utf8(name).ok()?.split(':').next()?;
    (!name.is_empty()).then(|| name.to_string())
}

/// La carpeta de esa aplicación que se ve desde el explorador de archivos.
pub fn media() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    return Some(shared().join("Android/media").join(package()?));
    #[cfg(not(target_os = "android"))]
    None
}

/// La carpeta de LeX que solo ve la aplicación.
#[cfg(target_os = "android")]
pub fn private() -> Option<PathBuf> {
    Some(PathBuf::from(format!("/data/user/{}/{}/files/lex-client", user(), package()?)))
}

/// Las carpetas de la aplicación donde el juego puede guardar sus cosas, por
/// parejas: la de dentro, que solo ve ella, y la de fuera.
pub fn storage() -> Vec<[PathBuf; 2]> {
    #[cfg(target_os = "android")]
    if let Some(name) = package() {
        let own = PathBuf::from(format!("/data/user/{}/{name}", user()));
        let outside = shared().join("Android/data").join(name).join("files");
        return vec![[own.clone(), outside.clone()], [own.join("files"), outside]];
    }
    Vec::new()
}

/// Los archivos de la aplicación del juego que traen sus recursos. Los que ya ha
/// abierto el lanzador son los de la versión con la que se juega; si no ha abierto
/// ninguno, los de la que esté instalada.
pub fn game_files() -> Vec<PathBuf> {
    #[cfg(target_os = "android")]
    {
        let with = |all: Vec<PathBuf>| -> Vec<PathBuf> {
            let has = |p: &PathBuf| crate::zip::Zip::open(p).is_ok_and(|z| z.entries.iter().any(|e| e.name.starts_with("assets/") && e.name.contains("resource_packs/vanilla/")));
            all.into_iter().filter(has).collect()
        };
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let mut open: Vec<PathBuf> = maps.lines().filter_map(|l| Some(PathBuf::from(&l[l.find('/')?..]))).filter(|p| p.extension().is_some_and(|e| e == "apk")).collect();
        open.sort();
        open.dedup();
        let open = with(open);
        if open.is_empty() { with(installed("com.mojang.minecraftpe")) } else { open }
    }
    #[cfg(not(target_os = "android"))]
    Vec::new()
}

/// Los archivos de una aplicación instalada.
#[cfg(target_os = "android")]
fn installed(package: &str) -> Vec<PathBuf> {
    java::with(|env| {
        let app = application(env)?;
        let manager = env.call_method(&app, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?.l()?;
        let name = env.new_string(package)?;
        let info = env.call_method(&manager, "getApplicationInfo", "(Ljava/lang/String;I)Landroid/content/pm/ApplicationInfo;", &[(&name).into(), 0.into()])?.l()?;
        let one: jni::objects::JString = env.get_field(&info, "sourceDir", "Ljava/lang/String;")?.l()?.into();
        let mut out = vec![PathBuf::from(String::from(env.get_string(&one)?))];
        let more: jni::objects::JObjectArray = env.get_field(&info, "splitSourceDirs", "[Ljava/lang/String;")?.l()?.into();
        if !more.is_null() {
            for i in 0..env.get_array_length(&more)? {
                let one: jni::objects::JString = env.get_object_array_element(&more, i)?.into();
                out.push(PathBuf::from(String::from(env.get_string(&one)?)));
            }
        }
        Ok(out)
    })
    .unwrap_or_default()
}

/// Lo que mide la pantalla, con el celular tumbado.
pub fn screen() -> Option<[u32; 2]> {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let manager = service(env, "window")?;
        let display = env.call_method(&manager, "getDefaultDisplay", "()Landroid/view/Display;", &[])?.l()?;
        let size = env.new_object("android/graphics/Point", "()V", &[])?;
        env.call_method(&display, "getRealSize", "(Landroid/graphics/Point;)V", &[(&size).into()])?;
        let (a, b) = (env.get_field(&size, "x", "I")?.i()?, env.get_field(&size, "y", "I")?.i()?);
        Ok([a.max(b), a.min(b)].map(|v| v.max(1) as u32))
    });
    #[cfg(not(target_os = "android"))]
    None
}

/// Cuántos píxeles tiene cada punto de Android en esta pantalla.
pub fn density() -> Option<f32> {
    #[cfg(target_os = "android")]
    {
        let mut text = [0u8; 92];
        let len = unsafe { libc::__system_property_get(c"ro.sf.lcd_density".as_ptr(), text.as_mut_ptr().cast()) };
        let dpi: f32 = std::str::from_utf8(&text[..len.clamp(0, 91) as usize]).ok()?.trim().parse().ok()?;
        (120.0..900.0).contains(&dpi).then_some(dpi / 160.0)
    }
    #[cfg(not(target_os = "android"))]
    None
}

/// Dónde se guardan las capturas: en las fotos o, si Android no deja, al lado.
pub fn pictures() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        let own = shared().join("Pictures/LeX Client");
        if std::fs::create_dir_all(&own).is_ok() {
            return own;
        }
        if let Some(near) = media().map(|m| m.join("LeX Client")) {
            return near;
        }
    }
    crate::dir().join("capturas")
}

/// El hilo que llama trabaja solo cuando sobra procesador.
pub fn in_background() {
    #[cfg(target_os = "android")]
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS as _, 0, 10);
    }
}

/// Lo mismo para los hilos que se llaman así: heredan la prisa del que los crea, que es el que
/// dibuja el juego.
pub fn calm(name: &str) {
    #[cfg(target_os = "android")]
    for t in std::fs::read_dir("/proc/self/task").into_iter().flatten().flatten() {
        let Some(id) = t.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
        if std::fs::read_to_string(t.path().join("comm")).is_ok_and(|c| c.trim_end() == name) {
            unsafe { libc::setpriority(libc::PRIO_PROCESS as _, id, 10) };
        }
    }
    #[cfg(not(target_os = "android"))]
    let _ = name;
}

/// Un puerto de la red local que pueden usar varios a la vez.
pub fn shared_socket(port: u16) -> std::io::Result<UdpSocket> {
    #[cfg(target_os = "android")]
    {
        use std::os::fd::{FromRawFd, OwnedFd};
        let bad = std::io::Error::last_os_error;
        unsafe {
            let raw = libc::socket(libc::AF_INET, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0);
            if raw < 0 {
                return Err(bad());
            }
            let own = OwnedFd::from_raw_fd(raw);
            let on: libc::c_int = 1;
            libc::setsockopt(raw, libc::SOL_SOCKET, libc::SO_REUSEADDR, (&raw const on).cast(), size_of_val(&on) as _);
            let mut at: libc::sockaddr_in = std::mem::zeroed();
            at.sin_family = libc::AF_INET as _;
            at.sin_port = port.to_be();
            if libc::bind(raw, (&raw const at).cast(), size_of_val(&at) as _) != 0 {
                return Err(bad());
            }
            let socket = UdpSocket::from(own);
            socket.set_broadcast(true)?;
            socket.set_nonblocking(true)?;
            Ok(socket)
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let socket = UdpSocket::bind(("0.0.0.0", port))?;
        socket.set_broadcast(true)?;
        socket.set_nonblocking(true)?;
        Ok(socket)
    }
}

/// Escribe también en el registro de Android.
pub fn say(serious: bool, text: Arguments) {
    #[cfg(target_os = "android")]
    {
        #[link(name = "log")]
        unsafe extern "C" {
            fn __android_log_write(level: libc::c_int, tag: *const libc::c_char, text: *const libc::c_char) -> libc::c_int;
        }
        if let Ok(text) = std::ffi::CString::new(text.to_string()) {
            unsafe { __android_log_write(if serious { 5 } else { 4 }, c"LeX".as_ptr(), text.as_ptr()) };
        }
    }
    #[cfg(not(target_os = "android"))]
    let _ = (serious, text);
}

#[cfg(target_os = "android")]
mod java {
    use std::ffi::c_void;
    use std::sync::OnceLock;

    static VM: OnceLock<jni::JavaVM> = OnceLock::new();

    pub fn set(vm: *mut c_void) {
        if let Ok(vm) = unsafe { jni::JavaVM::from_raw(vm.cast()) } {
            _ = VM.set(vm);
        }
    }

    /// Ejecuta algo con acceso a Java. Los fallos no se quedan pendientes: el
    /// siguiente que usara Java en este hilo cerraría el juego.
    pub fn with<R>(f: impl FnOnce(&mut jni::JNIEnv) -> jni::errors::Result<R>) -> Option<R> {
        let mut env = VM.get()?.attach_current_thread().ok()?;
        let out = f(&mut env);
        if env.exception_check().unwrap_or(false) {
            _ = env.exception_clear();
        }
        out.ok()
    }
}

/// La máquina de Java del juego, que da el lanzador al cargar LeX.
#[cfg(target_os = "android")]
pub fn java(vm: *mut std::ffi::c_void) {
    java::set(vm);
}

/// Quién es la aplicación, para lo que solo se puede pedir en Java.
#[cfg(target_os = "android")]
fn application<'a>(env: &mut jni::JNIEnv<'a>) -> jni::errors::Result<jni::objects::JObject<'a>> {
    env.call_static_method("android/app/ActivityThread", "currentApplication", "()Landroid/app/Application;", &[])?.l()
}

#[cfg(target_os = "android")]
fn service<'a>(env: &mut jni::JNIEnv<'a>, name: &str) -> jni::errors::Result<jni::objects::JObject<'a>> {
    let app = application(env)?;
    let name = env.new_string(name)?;
    env.call_method(&app, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[(&name).into()])?.l()
}

/// La pantalla del juego, que es quien esconde el cursor del ratón para apuntar y lo enseña
/// en los menús.
#[cfg(target_os = "android")]
fn game_screen<'a>(env: &mut jni::JNIEnv<'a>) -> jni::errors::Result<jni::objects::JObject<'a>> {
    let app = application(env)?;
    let loader = env.call_method(&app, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
    let name = env.new_string("com.mojang.minecraftpe.MainActivity")?;
    let class: jni::objects::JClass = env.call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[(&name).into()])?.l()?.into();
    let screen = env.get_static_field(&class, "mInstance", "Lcom/mojang/minecraftpe/MainActivity;")?.l()?;
    if screen.is_null() { Err(jni::errors::Error::NullPtr("la pantalla del juego")) } else { Ok(screen) }
}

/// Por donde este hilo recibe los avisos de Android, si recibe alguno.
pub fn looper() -> *mut std::ffi::c_void {
    #[cfg(target_os = "android")]
    {
        static FIND: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
        let at = *FIND.get_or_init(|| crate::loader::symbol(c"libandroid.so", c"ALooper_forThread"));
        if at != 0 {
            return unsafe { std::mem::transmute::<usize, extern "C" fn() -> *mut std::ffi::c_void>(at)() };
        }
    }
    std::ptr::null_mut()
}

/// Lo que hay que hacer en el hilo de Android que lleva la pantalla, y con qué se le avisa.
static JOBS: std::sync::Mutex<Vec<fn()>> = std::sync::Mutex::new(Vec::new());
static BELL: std::sync::OnceLock<i32> = std::sync::OnceLock::new();

/// Lo llama el hilo de la pantalla, por ejemplo cuando le llega un toque: desde ese momento se
/// le puede pedir algo.
#[cfg(target_os = "android")]
pub fn meet_screen_thread() {
    use std::ffi::{c_int, c_void};
    extern "C" fn rung(bell: c_int, _: c_int, _: *mut c_void) -> c_int {
        let mut count = 0u64;
        unsafe { libc::read(bell, (&raw mut count).cast(), 8) };
        for job in std::mem::take(&mut *JOBS.lock().unwrap_or_else(|e| e.into_inner())) {
            crate::log::guard("pantalla", job);
        }
        1
    }
    BELL.get_or_init(|| {
        type Add = unsafe extern "C" fn(*mut c_void, c_int, c_int, c_int, extern "C" fn(c_int, c_int, *mut c_void) -> c_int, *mut c_void) -> c_int;
        const CALLBACK: c_int = -2;
        const INPUT: c_int = 1;
        let (add, looper) = (crate::loader::symbol(c"libandroid.so", c"ALooper_addFd"), looper());
        if add == 0 || looper.is_null() {
            return -1;
        }
        unsafe {
            let bell = libc::eventfd(0, libc::EFD_CLOEXEC | libc::EFD_NONBLOCK);
            let ok = bell >= 0 && std::mem::transmute::<usize, Add>(add)(looper, bell, CALLBACK, INPUT, rung, std::ptr::null_mut()) == 1;
            if ok { bell } else { -1 }
        }
    });
}

/// Hace algo en el hilo de la pantalla en cuanto pueda. `false`: todavía no se puede.
pub fn on_screen_thread(job: fn()) -> bool {
    let Some(bell) = BELL.get().copied().filter(|b| *b >= 0) else { return false };
    JOBS.lock().unwrap_or_else(|e| e.into_inner()).push(job);
    #[cfg(target_os = "android")]
    {
        let one = 1u64;
        unsafe { libc::write(bell, (&raw const one).cast(), 8) };
    }
    let _ = bell;
    true
}

/// Cambia cuántos puntos tiene la pantalla del juego: `size` recibe los del cristal y dice
/// cuántos, o `None` para que sean los mismos. Da los del cristal. Solo en su hilo.
pub fn resize_game(size: impl FnOnce([i32; 2]) -> Option<[i32; 2]>) -> Option<[i32; 2]> {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let screen = game_screen(env)?;
        let view = env.get_field(&screen, "mSurfaceView", "Lcom/google/androidgamesdk/GameActivity$InputEnabledSurfaceView;")?.l()?;
        let glass = [env.call_method(&view, "getWidth", "()I", &[])?.i()?, env.call_method(&view, "getHeight", "()I", &[])?.i()?];
        let holder = env.call_method(&view, "getHolder", "()Landroid/view/SurfaceHolder;", &[])?.l()?;
        match size(glass).filter(|_| glass[1] > 0) {
            Some([w, h]) => env.call_method(&holder, "setFixedSize", "(II)V", &[w.into(), h.into()])?,
            None => env.call_method(&holder, "setSizeFromLayout", "()V", &[])?,
        };
        Ok(glass)
    });
    #[cfg(not(target_os = "android"))]
    {
        let _ = size;
        None
    }
}

/// Si un aparato de entrada es un teclado entero, y si es un ratón. Los de número negativo se
/// los inventa Android, y los botones del celular no tienen letras.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn what_it_is(id: i32, keyboard: i32, sources: i32) -> [bool; 2] {
    const LETTERS: i32 = 2;
    [id >= 0 && keyboard == LETTERS, id >= 0 && crate::input::motion::from_a_mouse(sources)]
}

/// Si hay conectados un teclado y un ratón. `None` si no se puede saber.
pub fn plugged() -> Option<[bool; 2]> {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let device = env.find_class("android/view/InputDevice")?;
        let list: jni::objects::JIntArray = env.call_static_method(&device, "getDeviceIds", "()[I", &[])?.l()?.into();
        let mut ids = vec![0; env.get_array_length(&list)?.max(0) as usize];
        env.get_int_array_region(&list, 0, &mut ids)?;
        let mut out = [false; 2];
        for id in ids {
            let one = env.call_static_method(&device, "getDevice", "(I)Landroid/view/InputDevice;", &[id.into()])?.l()?;
            if one.is_null() {
                continue;
            }
            let keyboard = env.call_method(&one, "getKeyboardType", "()I", &[])?.i()?;
            let sources = env.call_method(&one, "getSources", "()I", &[])?.i()?;
            for (any, is) in out.iter_mut().zip(what_it_is(id, keyboard, sources)) {
                *any |= is;
            }
        }
        Ok(out)
    });
    #[cfg(not(target_os = "android"))]
    None
}

/// Las teclas con las que el lanzador enciende cosas suyas: qué enciende cada una, dónde guarda
/// cuál es y la que trae puesta.
#[cfg(target_os = "android")]
const KEPT: [[&str; 3]; 3] = [["auto_sprint", "autosprint_key", "Control"], ["zoom", "zoom_keybind", "C"], ["snaplook", "inbuilt_keybind_snaplook", "X"]];

/// Mientras juegas, el lanzador se queda con esas teclas aunque lo que encienden esté apagado:
/// a Minecraft no le llegaba nunca el Control izquierdo. Se las quita, menos las que haya
/// elegido alguien y las de lo que esté encendido.
pub fn give_keys_back() {
    #[cfg(target_os = "android")]
    {
        let given = java::with(|env| {
            let app = application(env)?;
            let name = env.new_string("inbuilt_mods_prefs")?;
            let kept = env.call_method(&app, "getSharedPreferences", "(Ljava/lang/String;I)Landroid/content/SharedPreferences;", &[(&name).into(), 0.into()])?.l()?;
            let change = env.call_method(&kept, "edit", "()Landroid/content/SharedPreferences$Editor;", &[])?.l()?;
            let mut given = Vec::new();
            for [what, place, key] in KEPT {
                let (on, place) = (env.new_string(format!("inbuilt_mod_enabled_{what}"))?, env.new_string(place)?);
                let on = env.call_method(&kept, "getBoolean", "(Ljava/lang/String;Z)Z", &[(&on).into(), false.into()])?.z()?;
                let chosen = env.call_method(&kept, "contains", "(Ljava/lang/String;)Z", &[(&place).into()])?.z()?;
                if !on && !chosen {
                    env.call_method(&change, "putInt", "(Ljava/lang/String;I)Landroid/content/SharedPreferences$Editor;", &[(&place).into(), 0.into()])?;
                    given.push(key);
                }
            }
            if !given.is_empty() {
                env.call_method(&change, "apply", "()V", &[])?;
            }
            Ok(given)
        });
        match given {
            Some(keys) if keys.is_empty() => {}
            Some(keys) => crate::info!("teclas que se quedaba el lanzador y ya son del juego: {}", keys.join(", ")),
            None => crate::warning!("no se puede ver con qué teclas se queda el lanzador"),
        }
    }
}

/// Se está escribiendo en un cuadro del juego: las teclas son letras.
pub fn typing() -> bool {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let screen = game_screen(env)?;
        let on = env.call_method(&screen, "getCurrentFocus", "()Landroid/view/View;", &[])?.l()?;
        Ok(!on.is_null() && env.is_instance_of(&on, "android/widget/EditText")? && env.call_method(&on, "isShown", "()Z", &[])?.z()?)
    })
    .unwrap_or(false);
    #[cfg(not(target_os = "android"))]
    false
}

/// Saca el cursor del ratón, si lo tenía el juego. Devuelve si era así.
pub fn free_mouse() -> bool {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let screen = game_screen(env)?;
        let caught = env.get_field(&screen, "mCursorLocked", "Z")?.z()?;
        if caught {
            env.call_method(&screen, "unlockCursor", "()V", &[])?.v()?;
        }
        Ok(caught)
    })
    .unwrap_or(false);
    #[cfg(not(target_os = "android"))]
    false
}

/// Se lo devuelve al juego.
pub fn catch_mouse() {
    #[cfg(target_os = "android")]
    java::with(|env| {
        let screen = game_screen(env)?;
        env.call_method(&screen, "lockCursor", "()V", &[])?.v()
    });
}

/// Lo copiado en el celular.
pub fn clipboard() -> String {
    #[cfg(target_os = "android")]
    {
        java::with(|env| {
            let board = service(env, "clipboard")?;
            let clip = env.call_method(&board, "getPrimaryClip", "()Landroid/content/ClipData;", &[])?.l()?;
            if clip.is_null() || env.call_method(&clip, "getItemCount", "()I", &[])?.i()? < 1 {
                return Ok(String::new());
            }
            let item = env.call_method(&clip, "getItemAt", "(I)Landroid/content/ClipData$Item;", &[0.into()])?.l()?;
            let app = application(env)?;
            let text = env.call_method(&item, "coerceToText", "(Landroid/content/Context;)Ljava/lang/CharSequence;", &[(&app).into()])?.l()?;
            let text: jni::objects::JString = env.call_method(&text, "toString", "()Ljava/lang/String;", &[])?.l()?.into();
            Ok(env.get_string(&text)?.into())
        })
        .unwrap_or_default()
    }
    #[cfg(not(target_os = "android"))]
    String::new()
}

pub fn set_clipboard(text: &str) {
    #[cfg(target_os = "android")]
    java::with(|env| {
        let board = service(env, "clipboard")?;
        let (label, text) = (env.new_string("LeX Client")?, env.new_string(text)?);
        let clip = env.call_static_method("android/content/ClipData", "newPlainText", "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;", &[(&label).into(), (&text).into()])?.l()?;
        env.call_method(&board, "setPrimaryClip", "(Landroid/content/ClipData;)V", &[(&clip).into()])?.v()
    });
    #[cfg(not(target_os = "android"))]
    let _ = text;
}

/// Lo que dice una descarga cuando en esa dirección no hay nada.
pub const NOTHING: &str = "ahí no hay nada";

/// Descarga lo que hay en esa dirección. `take` recibe cada trozo y dice si se sigue.
pub fn download(url: &str, take: &mut dyn FnMut(&[u8]) -> bool) -> Result<(), String> {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let text = env.new_string(url)?;
        let place = env.new_object("java/net/URL", "(Ljava/lang/String;)V", &[(&text).into()])?;
        let link = env.call_method(&place, "openConnection", "()Ljava/net/URLConnection;", &[])?.l()?;
        for (what, ms) in [("setConnectTimeout", 10_000), ("setReadTimeout", 20_000)] {
            env.call_method(&link, what, "(I)V", &[ms.into()])?;
        }
        // Sin decir qué celular es.
        for (name, value) in [("User-Agent", "LeX"), ("Cache-Control", "no-cache")] {
            let (name, value) = (env.new_string(name)?, env.new_string(value)?);
            env.call_method(&link, "setRequestProperty", "(Ljava/lang/String;Ljava/lang/String;)V", &[(&name).into(), (&value).into()])?;
        }
        if env.is_instance_of(&link, "java/net/HttpURLConnection")? {
            let answer = env.call_method(&link, "getResponseCode", "()I", &[])?.i()?;
            if answer != 200 {
                return Ok(Err(if answer == 404 { NOTHING.into() } else { format!("el servidor responde {answer}") }));
            }
        }
        let from = env.call_method(&link, "getInputStream", "()Ljava/io/InputStream;", &[])?.l()?;
        let page = env.new_byte_array(1 << 16)?;
        let mut here = vec![0i8; 1 << 16];
        let whole = loop {
            let n = env.call_method(&from, "read", "([B)I", &[(&page).into()])?.i()?;
            let Ok(n) = usize::try_from(n) else { break true };
            env.get_byte_array_region(&page, 0, &mut here[..n])?;
            if !take(unsafe { std::slice::from_raw_parts(here.as_ptr().cast(), n) }) {
                break false;
            }
        };
        env.call_method(&from, "close", "()V", &[])?;
        Ok(if whole { Ok(()) } else { Err("no se ha podido terminar".into()) })
    })
    .unwrap_or_else(|| Err("no hay conexión".into()));
    #[cfg(not(target_os = "android"))]
    {
        let _ = (url, take);
        Err("solo en el celular".into())
    }
}

/// Le dice algo a la app de LeX. Da por dónde se habla con ella, su dirección y lo que contesta.
#[cfg(target_os = "android")]
fn ask_app<'a>(env: &mut jni::JNIEnv<'a>, what: &str, more: &str) -> jni::errors::Result<[jni::objects::JObject<'a>; 3]> {
    let app = application(env)?;
    let from = env.call_method(&app, "getContentResolver", "()Landroid/content/ContentResolver;", &[])?.l()?;
    let place = env.new_string("content://com.lexclient.launcher/jugando")?;
    let place = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[(&place).into()])?.l()?;
    let (what, more) = (env.new_string(what)?, env.new_string(more)?);
    let nothing = jni::objects::JObject::null();
    let how = "(Landroid/net/Uri;Ljava/lang/String;Ljava/lang/String;Landroid/os/Bundle;)Landroid/os/Bundle;";
    let answer = env.call_method(&from, "call", how, &[(&place).into(), (&what).into(), (&more).into(), (&nothing).into()])?.l()?;
    Ok([from, place, answer])
}

/// Abre la app de LeX diciéndole que se vuelve del juego.
#[cfg(target_os = "android")]
fn open_app(env: &mut jni::JNIEnv) -> jni::errors::Result<()> {
    const NEW_TASK: i32 = 0x1000_0000;
    let app = application(env)?;
    let what = env.new_string("com.lexclient.launcher.VUELTA")?;
    let open = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[(&what).into()])?;
    let (whose, which) = (env.new_string("com.lexclient.launcher")?, env.new_string("com.lexclient.launcher.Inicio")?);
    let how = "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;";
    env.call_method(&open, "setClassName", how, &[(&whose).into(), (&which).into()])?;
    env.call_method(&open, "addFlags", "(I)Landroid/content/Intent;", &[NEW_TASK.into()])?;
    env.call_method(&app, "startActivity", "(Landroid/content/Intent;)V", &[(&open).into()])?;
    Ok(())
}

/// Cierra las pantallas que queden del lanzador, y las quita de las recientes.
#[cfg(target_os = "android")]
fn close_screens(env: &mut jni::JNIEnv) -> jni::errors::Result<()> {
    let manager = service(env, "activity")?;
    let all = env.call_method(&manager, "getAppTasks", "()Ljava/util/List;", &[])?.l()?;
    for i in 0..env.call_method(&all, "size", "()I", &[])?.i()? {
        let one = env.call_method(&all, "get", "(I)Ljava/lang/Object;", &[i.into()])?.l()?;
        env.call_method(&one, "finishAndRemoveTask", "()V", &[])?;
    }
    Ok(())
}

/// Al salir del juego, en el hilo de la pantalla: si se abrió con la app de LeX, se vuelve a
/// ella. LeviLauncher está a punto de poner una pantalla suya, la que acaba con el juego y
/// abre su menú, y la última que llega es la que se ve: hay que entrar justo detrás de esa. Y
/// como entonces ya no se abre, es LeX quien acaba con el juego.
pub fn back_to_app() {
    #[cfg(target_os = "android")]
    {
        fn behind() {
            let back = java::with(open_app).is_some();
            crate::info!("de vuelta a la app de LeX: {back}");
            if !back {
                return;
            }
            _ = std::thread::Builder::new().name("lex-vuelta".into()).spawn(|| {
                let from = std::time::Instant::now();
                crate::log::guard("cómo vas", crate::cover::renew);
                // El juego acaba lo suyo mientras tanto; el lanzador le da bastante menos.
                std::thread::sleep(std::time::Duration::from_millis(1400).saturating_sub(from.elapsed()));
                java::with(close_screens);
                unsafe { libc::_exit(0) };
            });
        }
        let ours = java::with(|env| Ok(!ask_app(env, "cerrado", "")?[2].is_null()));
        if ours == Some(true) {
            // Lo que se le deja pedido a este hilo lo hace en cuanto acabe con lo que está.
            meet_screen_thread();
            if !on_screen_thread(behind) {
                behind();
            }
        }
    }
}

/// Le dice a la app de LeX, si está instalada, con qué versión se ha abierto el juego, y se
/// queda con un archivo suyo bloqueado: así sabe que LeX está puesto y si el juego sigue
/// abierto, que Minecraft no aguanta que lo abran dos veces. El sistema suelta el archivo al
/// cerrarse el juego, sea como sea. Da el nombre de cómo sabe la app que vas: vacío si no lo
/// sabe, y nada si no hay app o es de las que no lo preguntan.
pub fn tell_app(version: &str) -> Option<String> {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let [from, place, answer] = ask_app(env, "abierto", version)?;
        let mode = env.new_string("rw")?;
        let how = "(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;";
        let file = env.call_method(&from, "openFileDescriptor", how, &[(&place).into(), (&mode).into()])?.l()?;
        if !file.is_null() {
            // No se cierra nunca: con él se iría el bloqueo.
            let file = env.call_method(&file, "detachFd", "()I", &[])?.i()?;
            let mut whole: libc::flock = unsafe { std::mem::zeroed() };
            whole.l_type = libc::F_WRLCK as _;
            whole.l_whence = libc::SEEK_SET as _;
            let held = unsafe { libc::fcntl(file, libc::F_SETLK, &whole) } == 0;
            crate::info!("la app de LeX sabe que el juego está abierto: {held}");
        }
        if answer.is_null() {
            return Ok(None);
        }
        let what = env.new_string("personaje")?;
        let me: jni::objects::JString = env.call_method(&answer, "getString", "(Ljava/lang/String;)Ljava/lang/String;", &[(&what).into()])?.l()?.into();
        if me.is_null() {
            return Ok(None);
        }
        let me: String = env.get_string(&me)?.into();
        Ok(Some(me))
    })
    .flatten();
    #[cfg(not(target_os = "android"))]
    {
        let _ = version;
        None
    }
}

/// Le deja a la app de LeX tu skin, y le dice cómo vas.
pub fn give_skin(png: &[u8], me: &str) -> bool {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        use std::io::Write;
        use std::os::fd::FromRawFd;
        let app = application(env)?;
        let to = env.call_method(&app, "getContentResolver", "()Landroid/content/ContentResolver;", &[])?.l()?;
        let place = env.new_string("content://com.lexclient.launcher/skin")?;
        let place = env.call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[(&place).into()])?.l()?;
        let mode = env.new_string("w")?;
        let how = "(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;";
        let file = env.call_method(&to, "openFileDescriptor", how, &[(&place).into(), (&mode).into()])?.l()?;
        if file.is_null() {
            return Ok(false);
        }
        let file = env.call_method(&file, "detachFd", "()I", &[])?.i()?;
        let whole = unsafe { std::fs::File::from_raw_fd(file) }.write_all(png).is_ok();
        // Hasta que no se le dice que ya está, la app sigue con lo de antes.
        Ok(whole && !ask_app(env, "personaje", me)?[2].is_null())
    })
    .unwrap_or(false);
    #[cfg(not(target_os = "android"))]
    {
        let _ = (png, me);
        false
    }
}

/// Se está usando la conexión que se paga por lo que se descarga. Sin saberlo, como si sí.
pub fn metered() -> bool {
    #[cfg(target_os = "android")]
    return java::with(|env| {
        let net = service(env, "connectivity")?;
        env.call_method(&net, "isActiveNetworkMetered", "()Z", &[])?.z()
    })
    .unwrap_or(true);
    #[cfg(not(target_os = "android"))]
    true
}

/// Un golpecito en el dedo, al coger algo.
pub fn buzz() {
    #[cfg(target_os = "android")]
    java::with(|env| {
        let motor = service(env, "vibrator")?;
        env.call_method(&motor, "vibrate", "(J)V", &[12i64.into()])?.v()
    });
}

/// Avisa a la galería de que hay una foto nueva.
pub fn show_in_gallery(path: &std::path::Path) {
    #[cfg(target_os = "android")]
    java::with(|env| {
        let app = application(env)?;
        let one = env.new_string(path.to_string_lossy())?;
        let list = env.new_object_array(1, "java/lang/String", &one)?;
        let none = jni::objects::JObject::null();
        env.call_static_method(
            "android/media/MediaScannerConnection",
            "scanFile",
            "(Landroid/content/Context;[Ljava/lang/String;[Ljava/lang/String;Landroid/media/MediaScannerConnection$OnScanCompletedListener;)V",
            &[(&app).into(), (&list).into(), (&none).into(), (&none).into()],
        )?
        .v()
    });
    #[cfg(not(target_os = "android"))]
    let _ = path;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lo que dicen de sí los de un celular de verdad, y los que se le conectan.
    #[test]
    fn the_phone_itself_is_neither_a_keyboard_nor_a_mouse() {
        for (id, keyboard, sources) in [(-1, 2, 0x301), (2, 1, 0x101), (3, 1, 0x1103), (5, 0, 0x5002)] {
            assert_eq!(what_it_is(id, keyboard, sources), [false, false], "{id}");
        }
        assert_eq!([what_it_is(7, 2, 0x301), what_it_is(8, 0, 0x2002), what_it_is(9, 2, 0x2303)], [[true, false], [false, true], [true, true]]);
        // Jugando, el juego lo tiene cogido y Android lo cuenta de otra forma.
        assert_eq!(what_it_is(8, 0, 0x2_0004), [false, true]);
    }

    #[test]
    fn days_become_dates() {
        assert_eq!([date(0), date(59), date(11_016), date(20_816)], [[1970, 1, 1], [1970, 3, 1], [2000, 2, 29], [2026, 12, 29]]);
    }
}
