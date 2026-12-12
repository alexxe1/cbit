//! Exam mode prototype: closes the windows of programs a student shouldn't use during an exam,
//! politely (WM_CLOSE, as if they clicked the X), beeps, and writes what happened to a log.
//! It never blocks anything from starting: lab antivirus software (HP Wolf) doesn't tolerate that.

use serde::Serialize;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Manager, State};

#[cfg_attr(not(windows), allow(dead_code))]
const CLOSED_EVENT: &str = "watchdog://closed";
const LOG_NAME: &str = "cbit-vigilante.txt";

/// Executable names, lowercase. Exact names: cbit's own webview is msedgewebview2.exe.
const BLOCKED: &[&str] = &[
    // Browsers
    "chrome.exe",
    "msedge.exe",
    "firefox.exe",
    "opera.exe",
    "opera_gx.exe",
    "brave.exe",
    "vivaldi.exe",
    "iexplore.exe",
    // Other editors and IDEs
    "notepad.exe",
    "notepad++.exe",
    "wordpad.exe",
    "winword.exe",
    "code.exe",
    "codeblocks.exe",
    "devcpp.exe",
    "sublime_text.exe",
    // Shells
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "windowsterminal.exe",
    "wsl.exe",
    // Messaging and AI apps
    "whatsapp.exe",
    "telegram.exe",
    "discord.exe",
    "slack.exe",
    "teams.exe",
    "ms-teams.exe",
    "chatgpt.exe",
    "claude.exe",
    // Remote access
    "anydesk.exe",
    "teamviewer.exe",
    "rustdesk.exe",
    "mstsc.exe",
];

#[derive(Default)]
pub struct WatchdogState(Mutex<Option<Watch>>);

struct Watch {
    stop: Arc<AtomicBool>,
    closed: Arc<AtomicUsize>,
    log: PathBuf,
}

#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Serialize, Clone)]
pub struct Closed {
    program: String,
    title: String,
}

#[derive(Serialize)]
pub struct Summary {
    closed: usize,
    log: String,
}

/// Starts watching; returns where the log goes.
#[tauri::command]
pub fn watchdog_start(app: AppHandle, state: State<WatchdogState>) -> Result<String, String> {
    let mut current = state.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(watch) = current.as_ref() {
        return Ok(watch.log.to_string_lossy().into_owned());
    }
    // The real desktop, wherever it is (OneDrive moves it).
    let log = app.path().desktop_dir().map_err(|e| e.to_string())?.join(LOG_NAME);
    let watch = Watch { stop: Arc::default(), closed: Arc::default(), log: log.clone() };
    let (stop, closed) = (Arc::clone(&watch.stop), Arc::clone(&watch.closed));
    write_log(&log, "Vigilante iniciado");
    std::thread::spawn(move || watch_loop(&app, &log, &stop, &closed));
    let path = watch.log.to_string_lossy().into_owned();
    *current = Some(watch);
    Ok(path)
}

#[tauri::command]
pub fn watchdog_stop(state: State<WatchdogState>) -> Option<Summary> {
    let watch = state.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()?;
    watch.stop.store(true, Ordering::Relaxed);
    let closed = watch.closed.load(Ordering::Relaxed);
    write_log(&watch.log, &format!("Vigilante detenido ({closed} ventanas cerradas)"));
    Some(Summary { closed, log: watch.log.to_string_lossy().into_owned() })
}

fn write_log(path: &PathBuf, line: &str) {
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{} {line}", now());
    }
}

#[cfg(windows)]
pub(crate) fn now() -> String {
    use windows_sys::Win32::Foundation::SYSTEMTIME;
    use windows_sys::Win32::System::SystemInformation::GetLocalTime;
    // SAFETY: GetLocalTime fills in the struct it's given.
    let t = unsafe {
        let mut t: SYSTEMTIME = std::mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

#[cfg(not(windows))]
pub(crate) fn now() -> String {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    format!("{seconds}")
}

#[cfg(not(windows))]
fn watch_loop(_app: &AppHandle, log: &PathBuf, _stop: &AtomicBool, _closed: &AtomicUsize) {
    write_log(log, "Solo funciona en Windows");
}

#[cfg(windows)]
fn watch_loop(app: &AppHandle, log: &PathBuf, stop: &AtomicBool, closed: &AtomicUsize) {
    use std::collections::HashMap;
    use std::time::{Duration, Instant};
    use tauri::Emitter;

    /// How long a program gets to close after being asked. Asking again isn't an option: its
    /// windows then include "save changes?", and closing that one means Cancel.
    const GRACE: Duration = Duration::from_secs(5);

    struct Asked {
        when: Instant,
        program: String,
        forced: bool,
    }

    let mut first = true;
    let mut asked: HashMap<u32, Asked> = HashMap::new();
    // The file explorer is never forced (it's also the taskbar): its folder windows go one by one.
    let mut folders: HashMap<usize, Instant> = HashMap::new();
    while !stop.load(Ordering::Relaxed) {
        let windows = win::visible_windows();
        if first {
            write_log(log, &format!("Ventanas abiertas al iniciar: {}", windows.len()));
            for window in &windows {
                write_log(log, &format!("  {} \"{}\"", window.program, window.title));
            }
            first = false;
        }
        asked.retain(|pid, entry| {
            if win::is_running(*pid) {
                return true;
            }
            let how = if entry.forced { "Cerrado a la fuerza" } else { "Cerrado" };
            write_log(log, &format!("{how}: {}", entry.program));
            closed.fetch_add(1, Ordering::Relaxed);
            false
        });
        folders.retain(|handle, _| windows.iter().any(|w| w.handle == *handle));

        for window in windows.iter().filter(|w| should_close(w)) {
            let first_time = if window.program == "explorer.exe" {
                match folders.get(&window.handle) {
                    Some(when) if when.elapsed() < GRACE => continue,
                    seen => {
                        let first_time = seen.is_none();
                        folders.insert(window.handle, Instant::now());
                        win::close(window.handle);
                        if first_time {
                            closed.fetch_add(1, Ordering::Relaxed);
                        }
                        first_time
                    }
                }
            } else {
                match asked.get_mut(&window.pid) {
                    None => {
                        win::close(window.handle);
                        asked.insert(window.pid, Asked { when: Instant::now(), program: window.program.clone(), forced: false });
                        true
                    }
                    Some(entry) if !entry.forced && entry.when.elapsed() >= GRACE => {
                        entry.forced = true;
                        let result = if win::terminate(window.pid) { "Forzando el cierre" } else { "No se pudo forzar el cierre" };
                        write_log(log, &format!("{result}: {} (no se cerró con el aviso)", window.program));
                        continue;
                    }
                    Some(_) => continue,
                }
            };
            write_log(log, &format!("Se pidió cerrar: {} \"{}\"", window.program, window.title));
            if first_time {
                win::beep();
                let _ = app.emit(CLOSED_EVENT, Closed { program: window.program.clone(), title: window.title.clone() });
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

pub(crate) fn is_blocked(program: &str) -> bool {
    BLOCKED.contains(&program)
}

#[cfg(windows)]
fn should_close(window: &win::Window) -> bool {
    // The file explorer is also the taskbar and the desktop: only its folder windows go.
    if window.program == "explorer.exe" {
        return window.class == "CabinetWClass";
    }
    is_blocked(&window.program)
}

#[cfg(windows)]
pub(crate) mod win {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        QueryFullProcessImageNameW, TerminateProcess,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, MB_ICONWARNING,
        PostMessageW, WM_CLOSE,
    };

    pub struct Window {
        pub handle: usize,
        pub pid: u32,
        pub program: String,
        pub title: String,
        pub class: String,
    }

    unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> i32 {
        // SAFETY: `list` is the Vec that visible_windows passes in, alive for the whole call.
        unsafe { (*(list as *mut Vec<usize>)).push(hwnd as usize) };
        1
    }

    fn text(read: impl Fn(*mut u16, i32) -> i32) -> String {
        let mut buffer = [0u16; 512];
        let length = read(buffer.as_mut_ptr(), buffer.len() as i32).max(0) as usize;
        String::from_utf16_lossy(&buffer[..length])
    }

    fn program(pid: u32) -> String {
        // SAFETY: the handle is checked and closed; the buffer is as long as the size given.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return format!("(pid {pid})");
            }
            let mut buffer = [0u16; 1024];
            let mut size = buffer.len() as u32;
            let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut size);
            CloseHandle(process);
            if ok == 0 {
                return format!("(pid {pid})");
            }
            let path = std::path::PathBuf::from(std::ffi::OsString::from_wide(&buffer[..size as usize]));
            path.file_name().map_or_else(String::new, |name| name.to_string_lossy().to_lowercase())
        }
    }

    /// Top-level windows with a title that the user can see.
    pub fn visible_windows() -> Vec<Window> {
        let mut handles: Vec<usize> = Vec::new();
        // SAFETY: `collect` only pushes into `handles`, which outlives EnumWindows.
        unsafe { EnumWindows(Some(collect), (&raw mut handles) as LPARAM) };
        let own = std::process::id();
        handles
            .into_iter()
            .filter_map(|handle| {
                let hwnd = handle as HWND;
                // SAFETY: a window that closed meanwhile only makes these calls fail.
                unsafe {
                    if IsWindowVisible(hwnd) == 0 {
                        return None;
                    }
                    let title = text(|buffer, size| GetWindowTextW(hwnd, buffer, size));
                    if title.is_empty() {
                        return None;
                    }
                    let mut pid = 0;
                    GetWindowThreadProcessId(hwnd, &mut pid);
                    if pid == own {
                        return None;
                    }
                    let class = text(|buffer, size| GetClassNameW(hwnd, buffer, size));
                    Some(Window { handle, pid, program: program(pid), title, class })
                }
            })
            .collect()
    }

    pub fn close(handle: usize) -> bool {
        // SAFETY: posting to a window that's gone just fails.
        unsafe { PostMessageW(handle as HWND, WM_CLOSE, 0, 0) != 0 }
    }

    pub fn is_running(pid: u32) -> bool {
        const STILL_ACTIVE: u32 = 259;
        // SAFETY: the handle is checked and closed.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return false;
            }
            let mut code = 0;
            let ok = GetExitCodeProcess(process, &mut code);
            CloseHandle(process);
            ok != 0 && code == STILL_ACTIVE
        }
    }

    pub fn terminate(pid: u32) -> bool {
        // SAFETY: the handle is checked and closed.
        unsafe {
            let process = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if process.is_null() {
                return false;
            }
            let ok = TerminateProcess(process, 1);
            CloseHandle(process);
            ok != 0
        }
    }

    pub fn beep() {
        // SAFETY: plain Win32 call.
        unsafe { MessageBeep(MB_ICONWARNING) };
    }
}
