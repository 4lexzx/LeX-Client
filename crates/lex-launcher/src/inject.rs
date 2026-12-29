//! Carga el cliente dentro del juego cuando su ventana ya está lista.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{CloseHandle, E_ACCESSDENIED, HANDLE, HWND, LPARAM, RECT, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Memory::{FILE_MAP_READ, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, OpenFileMappingW, PAGE_READWRITE, VirtualAllocEx, VirtualFreeEx};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetClientRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE, SetForegroundWindow, ShowWindow};
use windows::core::{BOOL, HSTRING, s, w};

const GAME: &str = "Minecraft.Windows.exe";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// El juego no llegó a abrirse.
    NotFound,
    /// Windows no deja entrar: suele ser el juego abierto como administrador.
    Denied,
    /// El juego rechazó el archivo (falta, está dañado o lo bloqueó un antivirus).
    NotLoaded,
}

struct Owned(HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { _ = CloseHandle(self.0) };
    }
}

fn name_of(raw: &[u16]) -> String {
    String::from_utf16_lossy(&raw[..raw.iter().position(|c| *c == 0).unwrap_or(raw.len())])
}

pub fn game_process() -> Option<u32> {
    unsafe {
        let list = Owned(CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?);
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(list.0, &mut e).is_ok();
        while more {
            if name_of(&e.szExeFile).eq_ignore_ascii_case(GAME) {
                return Some(e.th32ProcessID);
            }
            more = Process32NextW(list.0, &mut e).is_ok();
        }
        None
    }
}

/// La ventana de verdad del juego (no la de carga), si ya la enseña.
fn window_of(pid: u32) -> Option<HWND> {
    unsafe extern "system" fn each(window: HWND, data: LPARAM) -> BOOL {
        unsafe {
            let found = &mut *(data.0 as *mut (u32, Option<HWND>));
            let mut owner = 0;
            GetWindowThreadProcessId(window, Some(&mut owner));
            let mut r = RECT::default();
            // Minimizada no mide nada, pero ya es la suya.
            if owner == found.0 && IsWindowVisible(window).as_bool() && (IsIconic(window).as_bool() || (GetClientRect(window, &mut r).is_ok() && r.right > 200)) {
                found.1 = Some(window);
            }
            found.1.is_none().into()
        }
    }
    let mut found = (pid, None);
    unsafe { _ = EnumWindows(Some(each), LPARAM(&raw mut found as isize)) };
    found.1
}

pub fn has_window(pid: u32) -> bool {
    window_of(pid).is_some()
}

/// Pone una ventana delante de todo.
pub fn show(window: HWND) {
    unsafe {
        if IsIconic(window).as_bool() {
            _ = ShowWindow(window, SW_RESTORE);
        }
        _ = SetForegroundWindow(window);
    }
}

pub fn to_front(pid: u32) {
    if let Some(w) = window_of(pid) {
        show(w);
    }
}

/// El juego abierto: se sabe si sigue vivo sin tener que buscarlo otra vez.
pub struct Running {
    pub pid: u32,
    handle: Owned,
}
// Un `HANDLE` de proceso se puede usar desde cualquier hilo.
unsafe impl Send for Running {}
impl Running {
    pub fn new(pid: u32) -> Option<Running> {
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, false, pid) }.ok()?;
        Some(Running { pid, handle: Owned(handle) })
    }
    pub fn alive(&self) -> bool {
        unsafe { WaitForSingleObject(self.handle.0, 0) == WAIT_TIMEOUT }
    }
}

/// El cliente ya está en marcha dentro del juego: lo dice él al empezar.
pub fn inside(pid: u32) -> bool {
    let name = HSTRING::from(format!("Local\\LeXClient-{pid}"));
    unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, &name) }.map(Owned).is_ok()
}

/// Abre Minecraft como si se pulsara en su icono.
pub fn open_game() -> bool {
    std::process::Command::new("explorer.exe").arg("shell:AppsFolder\\Microsoft.MinecraftUWP_8wekyb3d8bbwe!Game").spawn().is_ok()
}

pub fn has_module(pid: u32, dll: &Path) -> bool {
    let Some(name) = dll.file_name().map(|n| n.to_string_lossy().into_owned()) else { return false };
    unsafe {
        let Ok(list) = CreateToolhelp32Snapshot(TH32CS_SNAPMODULE, pid).map(Owned) else { return false };
        let mut e = MODULEENTRY32W { dwSize: size_of::<MODULEENTRY32W>() as u32, ..Default::default() };
        let mut more = Module32FirstW(list.0, &mut e).is_ok();
        while more {
            if name_of(&e.szModule).eq_ignore_ascii_case(&name) {
                return true;
            }
            more = Module32NextW(list.0, &mut e).is_ok();
        }
        false
    }
}

/// Espera al juego hasta `limit` y le carga `dll`. Devuelve el proceso.
pub fn wait_and_load(dll: &Path, limit: Duration) -> Result<u32, Failure> {
    let start = Instant::now();
    let pid = loop {
        match game_process() {
            Some(pid) if has_window(pid) => break pid,
            _ if start.elapsed() > limit => return Err(Failure::NotFound),
            _ => std::thread::sleep(Duration::from_millis(250)),
        }
    };
    if !has_module(pid, dll) {
        // La ventana aparece un poco antes de que el juego pueda dibujar.
        std::thread::sleep(Duration::from_millis(1500));
        load(pid, dll)?;
    }
    Ok(pid)
}

pub fn load(pid: u32, dll: &Path) -> Result<(), Failure> {
    let path: Vec<u16> = dll.as_os_str().encode_wide().chain([0]).collect();
    let denied = |e: windows::core::Error| if e.code() == E_ACCESSDENIED { Failure::Denied } else { Failure::NotFound };
    unsafe {
        let rights = PROCESS_CREATE_THREAD | PROCESS_QUERY_INFORMATION | PROCESS_VM_OPERATION | PROCESS_VM_WRITE | PROCESS_VM_READ;
        let game = Owned(OpenProcess(rights, false, pid).map_err(denied)?);
        let memory = VirtualAllocEx(game.0, None, path.len() * 2, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
        if memory.is_null() {
            return Err(Failure::Denied);
        }
        let done = WriteProcessMemory(game.0, memory, path.as_ptr().cast(), path.len() * 2, None).map_err(denied).and_then(|()| {
            // `kernel32` está en la misma dirección en todos los programas.
            let load = GetModuleHandleW(w!("kernel32.dll")).ok().and_then(|m| GetProcAddress(m, s!("LoadLibraryW"))).ok_or(Failure::NotLoaded)?;
            let thread = Owned(CreateRemoteThread(game.0, None, 0, Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(*mut core::ffi::c_void) -> u32>(load)), Some(memory), 0, None).map_err(denied)?);
            if WaitForSingleObject(thread.0, 20_000) == WAIT_OBJECT_0 { Ok(()) } else { Err(Failure::NotLoaded) }
        });
        let _ = VirtualFreeEx(game.0, memory, 0, MEM_RELEASE);
        done?;
    }
    if has_module(pid, dll) { Ok(()) } else { Err(Failure::NotLoaded) }
}
