//! During an exam, closes the windows of every program that isn't cbit or part of Windows:
//! politely first (WM_CLOSE, as if the student clicked the X), by force if it's still showing
//! windows a few seconds later. Nothing is blocked from starting: lab antivirus software (HP Wolf)
//! doesn't tolerate that. A program renamed to look harmless still isn't on the list.

#[cfg(windows)]
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

/// Parts of Windows that always stay: the desktop and taskbar (explorer.exe, minus its folder
/// windows), Start and search, typing (accents, emoji, IME), notifications, security prompts and
/// crash reports.
const SYSTEM: &[&str] = &[
    "explorer.exe",
    "textinputhost.exe",
    "startmenuexperiencehost.exe",
    "searchhost.exe",
    "searchapp.exe",
    "shellexperiencehost.exe",
    "shellhost.exe",
    "lockapp.exe",
    "ctfmon.exe",
    "smartscreen.exe",
    "werfault.exe",
    "securityhealthsystray.exe",
    "consent.exe",
];

/// Accessibility tools: a student who needs them can't lose them mid-exam.
const ACCESSIBILITY: &[&str] = &["narrator.exe", "magnify.exe", "osk.exe", "tabtip.exe"];

/// Security software, by install folder (names change between versions): its alerts and panels
/// stay open. Engines run as services without windows, which the watch never sees anyway.
const SECURITY_FOLDERS: &[&str] = &[
    "\\windows defender\\",
    "\\bromium\\",
    "\\hp\\sure click\\",
    "\\hp wolf",
    "\\avast software\\",
    "\\avg\\",
    "\\bitdefender",
    "\\eset\\",
    "\\kaspersky lab\\",
    "\\malwarebytes\\",
    "\\mcafee",
    "\\norton",
    "\\symantec",
    "\\sophos\\",
    "\\trend micro\\",
    "\\panda security\\",
    "\\crowdstrike\\",
    "\\sentinelone\\",
];

/// Where only an administrator can put programs. Elsewhere, a folder named like an antivirus
/// could hold anything (a copy of Notepad in "Desktop\\Norton").
const PROTECTED_FOLDERS: &[&str] = &[
    ":\\program files\\",
    ":\\program files (x86)\\",
    ":\\programdata\\microsoft\\windows defender\\",
];

fn is_security_software(path: &str) -> bool {
    PROTECTED_FOLDERS.iter().any(|folder| path.contains(folder))
        && SECURITY_FOLDERS.iter().any(|folder| path.contains(folder))
}

/// Started by cbit: its webview, consoles, the compiler, debugger and language server. The
/// student's own program (and anything it starts) isn't here: `system("notepad")` gets closed too.
const CBIT_HELPERS: &[&str] = &["msedgewebview2.exe", "conhost.exe", "openconsole.exe", "gdb.exe", "clangd.exe"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Close,
    /// Only notes what it would close: for trying it out in a new lab.
    Simulate,
    Off,
}

impl Mode {
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "" | "close" => Some(Self::Close),
            "simulate" => Some(Self::Simulate),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))]
pub enum Verdict {
    Allow,
    Close,
    /// Asked to close, never forced: Windows' file explorer (also the taskbar), the host of
    /// Store apps (it runs several).
    CloseOnly,
    /// Ended at once: tools that can end cbit and take their time with WM_CLOSE, with no work
    /// of the student's to lose.
    End,
}

const END_AT_ONCE: &[&str] = &[
    "taskmgr.exe",
    "resmon.exe",
    "perfmon.exe",
    "procexp.exe",
    "procexp64.exe",
    "processhacker.exe",
    "systeminformer.exe",
];

#[cfg_attr(not(windows), allow(dead_code))]
pub struct Seen<'a> {
    pub program: &'a str,
    /// Lowercase, with backslashes.
    pub path: &'a str,
    pub class: &'a str,
    /// Started by cbit, directly or not.
    pub from_cbit: bool,
    /// Its program file is in the project folder: the student's program.
    pub students: bool,
}

#[cfg_attr(not(windows), allow(dead_code))]
pub fn verdict(seen: &Seen) -> Verdict {
    // Store apps draw inside a frame window: the frame is what closes.
    if seen.class == "Windows.UI.Core.CoreWindow" {
        return Verdict::Allow;
    }
    if seen.program == "applicationframehost.exe" {
        return Verdict::CloseOnly;
    }
    if seen.program == "explorer.exe" {
        return if seen.class == "CabinetWClass" { Verdict::CloseOnly } else { Verdict::Allow };
    }
    let allowed = SYSTEM.contains(&seen.program)
        || ACCESSIBILITY.contains(&seen.program)
        || is_security_software(seen.path)
        || (seen.from_cbit && (CBIT_HELPERS.contains(&seen.program) || seen.students));
    if allowed {
        Verdict::Allow
    } else if END_AT_ONCE.contains(&seen.program) {
        Verdict::End
    } else {
        Verdict::Close
    }
}

/// Stops the watch when dropped.
pub struct Watch {
    stop: std::sync::Arc<AtomicBool>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(not(windows))]
pub fn start(_app: tauri::AppHandle, _mode: Mode, _project_dir: std::path::PathBuf) -> Option<Watch> {
    None
}

#[cfg(windows)]
pub fn start(app: tauri::AppHandle, mode: Mode, project_dir: std::path::PathBuf) -> Option<Watch> {
    if mode == Mode::Off {
        return None;
    }
    let stop = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&stop);
    std::thread::spawn(move || win::watch(&app, mode, &project_dir, &flag));
    Some(Watch { stop })
}

#[cfg(windows)]
mod win {
    use super::{Mode, Seen, Verdict, verdict};
    use crate::exam::{ExamState, log::Event};
    use serde::Serialize;
    use std::collections::{HashMap, HashSet};
    use std::os::windows::ffi::OsStringExt;
    use std::path::Path;
    use std::sync::PoisonError;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};
    use tauri::{AppHandle, Emitter, Manager};
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows_sys::Win32::System::Diagnostics::Debug::MessageBeep;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        QueryFullProcessImageNameW, TerminateProcess,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, MB_ICONWARNING,
        PostMessageW, WM_CLOSE,
    };

    const CLOSED_EVENT: &str = "exam://closed";
    /// How long a program gets to close after being asked. Asking again isn't an option: its
    /// windows then include "save changes?", and closing that one means Cancel.
    const GRACE: Duration = Duration::from_secs(5);

    struct Window {
        handle: usize,
        pid: u32,
        program: String,
        path: String,
        title: String,
        class: String,
    }

    #[derive(Serialize, Clone)]
    struct Closed {
        program: String,
        title: String,
    }

    pub fn watch(app: &AppHandle, mode: Mode, project_dir: &Path, stop: &AtomicBool) {
        let own = std::process::id();
        let project = project_dir.to_string_lossy().to_lowercase().replace('/', "\\");
        let Ok(mut system) = sysinfo::System::new() else { return };
        // Programs asked to close, by process; Explorer folders and Store app frames, by window.
        let mut asked: HashMap<u32, Pending> = HashMap::new();
        let mut polite: HashMap<usize, Pending> = HashMap::new();
        let mut noted: HashSet<usize> = HashSet::new();

        while !stop.load(Ordering::Relaxed) {
            // Parents only: which windows belong to programs cbit started.
            system.refresh_processes_specifics(
                sysinfo::ProcessesToUpdate::All,
                true,
                sysinfo::ProcessRefreshKind::nothing(),
            );
            let windows = visible_windows(own);
            let to_close: Vec<(&Window, Verdict)> = windows
                .iter()
                .map(|w| {
                    let seen = Seen {
                        program: &w.program,
                        path: &w.path,
                        class: &w.class,
                        from_cbit: descends_from(&system, w.pid, own),
                        students: w.path.starts_with(&project),
                    };
                    (w, verdict(&seen))
                })
                .filter(|(_, v)| *v != Verdict::Allow)
                .collect();

            // Noted as closed only once its windows are gone. A program counts as closed even
            // if its process lingers (Chrome keeps running in the background for a while).
            let showing: HashSet<u32> = to_close.iter().map(|(w, _)| w.pid).collect();
            asked.retain(|pid, pending| showing.contains(pid) || !gone(app, pending));
            polite.retain(|handle, pending| to_close.iter().any(|(w, _)| w.handle == *handle) || !gone(app, pending));

            for (window, verdict) in &to_close {
                if mode == Mode::Simulate {
                    if noted.insert(window.handle) {
                        note(app, Event::WouldClose { program: window.program.clone(), title: window.title.clone() });
                    }
                    continue;
                }
                if *verdict == Verdict::CloseOnly {
                    match polite.get_mut(&window.handle) {
                        None => {
                            polite.insert(window.handle, Pending::new(window));
                            close(window.handle);
                            beep();
                        }
                        Some(pending) if pending.since.elapsed() >= GRACE => {
                            pending.since = Instant::now();
                            close(window.handle);
                        }
                        Some(_) => {}
                    }
                    continue;
                }
                match asked.get_mut(&window.pid) {
                    None if *verdict == Verdict::End => {
                        let mut pending = Pending::new(window);
                        pending.forced = true;
                        asked.insert(window.pid, pending);
                        terminate(window.pid);
                        beep();
                    }
                    None => {
                        asked.insert(window.pid, Pending::new(window));
                        close(window.handle);
                        beep();
                    }
                    Some(pending) if pending.since.elapsed() < GRACE => {}
                    Some(pending) if !pending.forced => {
                        pending.forced = true;
                        pending.since = Instant::now();
                        terminate(window.pid);
                    }
                    // Windows doesn't let a program end one that runs as administrator.
                    Some(pending) if !pending.reported => {
                        pending.reported = true;
                        note(app, Event::NotClosed { program: pending.program.clone(), title: pending.title.clone() });
                    }
                    Some(_) => {}
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    struct Pending {
        since: Instant,
        forced: bool,
        /// Already noted as impossible to close.
        reported: bool,
        program: String,
        title: String,
    }

    impl Pending {
        fn new(window: &Window) -> Self {
            Self {
                since: Instant::now(),
                forced: false,
                reported: false,
                program: window.program.clone(),
                title: window.title.clone(),
            }
        }
    }

    /// Its windows are gone: noted in the log and shown to the student. Returns true so `retain`
    /// drops it.
    fn gone(app: &AppHandle, pending: &Pending) -> bool {
        note(app, Event::Closed { program: pending.program.clone(), title: pending.title.clone(), forced: pending.forced });
        let _ = app.emit(CLOSED_EVENT, Closed { program: pending.program.clone(), title: pending.title.clone() });
        true
    }

    fn note(app: &AppHandle, event: Event) {
        let state = app.state::<ExamState>();
        if let Some(session) = state.0.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            session.log.write(event);
        }
    }

    fn descends_from(system: &sysinfo::System, pid: u32, ancestor: u32) -> bool {
        let mut current = sysinfo::Pid::from_u32(pid);
        for _ in 0..32 {
            let Some(parent) = system.process(current).and_then(sysinfo::Process::parent) else {
                return false;
            };
            if parent.as_u32() == ancestor {
                return true;
            }
            current = parent;
        }
        false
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

    /// The program's full path, lowercase.
    fn program_path(pid: u32) -> String {
        // SAFETY: the handle is checked and closed; the buffer is as long as the size given.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                return String::new();
            }
            let mut buffer = [0u16; 1024];
            let mut size = buffer.len() as u32;
            let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut size);
            CloseHandle(process);
            if ok == 0 {
                return String::new();
            }
            std::ffi::OsString::from_wide(&buffer[..size as usize]).to_string_lossy().to_lowercase()
        }
    }

    /// Top-level windows with a title that the user can see, except cbit's own.
    fn visible_windows(own: u32) -> Vec<Window> {
        let mut handles: Vec<usize> = Vec::new();
        // SAFETY: `collect` only pushes into `handles`, which outlives EnumWindows.
        unsafe { EnumWindows(Some(collect), (&raw mut handles) as LPARAM) };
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
                    let path = program_path(pid);
                    let program = path.rsplit('\\').next().unwrap_or_default().to_string();
                    let program = if program.is_empty() { format!("(pid {pid})") } else { program };
                    Some(Window { handle, pid, program, path, title, class })
                }
            })
            .collect()
    }

    fn close(handle: usize) {
        // SAFETY: posting to a window that's gone just fails.
        unsafe { PostMessageW(handle as HWND, WM_CLOSE, 0, 0) };
    }

    fn terminate(pid: u32) {
        // SAFETY: the handle is checked and closed.
        unsafe {
            let process = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if !process.is_null() {
                TerminateProcess(process, 1);
                CloseHandle(process);
            }
        }
    }

    fn beep() {
        // SAFETY: plain Win32 call.
        unsafe { MessageBeep(MB_ICONWARNING) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen<'a>(program: &'a str, class: &'a str) -> Seen<'a> {
        Seen { program, path: "", class, from_cbit: false, students: false }
    }

    #[test]
    fn anything_not_allowed_closes_whatever_it_is_called() {
        assert_eq!(verdict(&seen("chrome.exe", "Chrome_WidgetWin_1")), Verdict::Close);
        assert_eq!(verdict(&seen("tarea.exe", "MozillaWindowClass")), Verdict::Close);
        assert_eq!(verdict(&seen("copilotapp.exe", "Chrome_WidgetWin_1")), Verdict::Close);
    }

    #[test]
    fn windows_itself_and_accessibility_stay() {
        assert_eq!(verdict(&seen("explorer.exe", "Progman")), Verdict::Allow);
        assert_eq!(verdict(&seen("explorer.exe", "Shell_TrayWnd")), Verdict::Allow);
        assert_eq!(verdict(&seen("textinputhost.exe", "Windows.UI.Core.CoreWindow")), Verdict::Allow);
        assert_eq!(verdict(&seen("magnify.exe", "MagUIClass")), Verdict::Allow);
    }

    #[test]
    fn folders_and_store_apps_are_asked_but_never_forced() {
        assert_eq!(verdict(&seen("explorer.exe", "CabinetWClass")), Verdict::CloseOnly);
        assert_eq!(verdict(&seen("applicationframehost.exe", "ApplicationFrameWindow")), Verdict::CloseOnly);
        assert_eq!(verdict(&seen("calculatorapp.exe", "Windows.UI.Core.CoreWindow")), Verdict::Allow);
    }

    #[test]
    fn cbit_helpers_stay_but_what_the_student_program_starts_does_not() {
        let gdb = Seen { from_cbit: true, ..seen("gdb.exe", "ConsoleWindowClass") };
        assert_eq!(verdict(&gdb), Verdict::Allow);
        let program = Seen { from_cbit: true, students: true, ..seen("parcial1.exe", "ConsoleWindowClass") };
        assert_eq!(verdict(&program), Verdict::Allow);
        let notepad = Seen { from_cbit: true, ..seen("notepad.exe", "Notepad") };
        assert_eq!(verdict(&notepad), Verdict::Close);
        let fake_gdb = seen("gdb.exe", "ConsoleWindowClass");
        assert_eq!(verdict(&fake_gdb), Verdict::Close);
    }

    #[test]
    fn security_software_stays_by_folder() {
        let wolf = Seen { path: "c:\\program files\\hp\\sure click\\servers\\brprompt.exe", ..seen("brprompt.exe", "x") };
        assert_eq!(verdict(&wolf), Verdict::Allow);
        let eset = Seen { path: "c:\\program files\\eset\\eset security\\egui.exe", ..seen("egui.exe", "x") };
        assert_eq!(verdict(&eset), Verdict::Allow);
    }

    #[test]
    fn a_folder_named_like_an_antivirus_outside_program_files_doesnt_count() {
        let fake = Seen { path: "c:\\users\\ana\\desktop\\norton\\notepad.exe", ..seen("notepad.exe", "Notepad") };
        assert_eq!(verdict(&fake), Verdict::Close);
    }

    #[test]
    fn tools_that_can_end_cbit_end_at_once() {
        assert_eq!(verdict(&seen("taskmgr.exe", "TaskManagerWindow")), Verdict::End);
        assert_eq!(verdict(&seen("procexp64.exe", "PROCEXPL")), Verdict::End);
    }

    #[test]
    fn modes_parse() {
        assert_eq!(Mode::parse(""), Some(Mode::Close));
        assert_eq!(Mode::parse("simulate"), Some(Mode::Simulate));
        assert_eq!(Mode::parse("sometimes"), None);
    }
}
