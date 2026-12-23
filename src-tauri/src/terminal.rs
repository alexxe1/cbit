//! Runs the user's program inside cbit, in a pseudo-terminal (PTY). To the program it looks like
//! a real console, so `printf` without `\n` shows up before `scanf`; with a plain pipe, C buffers
//! the output and the student sees nothing until the program ends.
//!
//! Output goes to the frontend as `terminal://output` events, keys come back with `terminal_write`.

use portable_pty::{ChildKiller, MasterPty, PtySize};
#[cfg(not(windows))]
use portable_pty::{CommandBuilder, native_pty_system};
use serde::Serialize;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager, State};

const OUTPUT_EVENT: &str = "terminal://output";
const EXIT_EVENT: &str = "terminal://exit";

struct Session {
    id: u64,
    master: Box<dyn MasterPty + Send>,
    writer: SharedWriter,
    /// None when gdb runs the program (see `terminal_open`).
    killer: Option<Box<dyn ChildKiller + Send + Sync>>,
    /// Kept open for gdb's program: with no open slave, reading the master fails at once.
    _slave: Option<Box<dyn portable_pty::SlavePty + Send>>,
    /// On Windows, the program waiting for gdb to attach before it runs.
    #[cfg(windows)]
    paused: Option<Arc<crate::conpty::Process>>,
}

/// Keys from the user and answers to the console's cursor requests both go in.
type SharedWriter = Arc<Mutex<Box<dyn Write + Send>>>;

fn send(writer: &SharedWriter, data: &[u8]) -> std::io::Result<()> {
    let mut writer = writer.lock().unwrap_or_else(PoisonError::into_inner);
    writer.write_all(data)?;
    writer.flush()
}

/// "Where is the cursor?" (DSR). portable-pty creates Windows pseudo consoles with
/// PSEUDOCONSOLE_INHERIT_CURSOR, so the console asks this first and nothing runs until it gets an
/// answer.
const CURSOR_REQUEST: &[u8] = b"\x1b[6n";
const CURSOR_ANSWER: &[u8] = b"\x1b[1;1R";

/// Takes the cursor requests out of `data`, returning how many there were.
fn take_cursor_requests(data: &[u8]) -> (Vec<u8>, usize) {
    let mut rest = Vec::with_capacity(data.len());
    let mut found = 0;
    let mut i = 0;
    while i < data.len() {
        if data[i..].starts_with(CURSOR_REQUEST) {
            found += 1;
            i += CURSOR_REQUEST.len();
        } else {
            rest.push(data[i]);
            i += 1;
        }
    }
    (rest, found)
}

#[derive(Default)]
pub struct TerminalState(Mutex<Option<Session>>);

/// The lock is never held while a session closes: closing a Windows pseudo console can wait for
/// its output to be read, and a key press waiting on the lock meanwhile would freeze the app.
fn current(state: &TerminalState) -> MutexGuard<'_, Option<Session>> {
    state.0.lock().unwrap_or_else(PoisonError::into_inner)
}

fn close(session: Session) {
    std::thread::spawn(move || drop(session));
}

#[derive(Clone, Serialize)]
struct Output {
    id: u64,
    data: Vec<u8>,
}

#[derive(Clone, Serialize)]
struct Exit {
    id: u64,
    code: Option<u32>,
    seconds: f64,
}

/// A pseudo console starts with the old OEM code page, which garbles the UTF-8 text that C
/// programs print ("año"). The code page belongs to the console, so setting it first, in the
/// same console, applies to the program that runs next.
#[cfg(windows)]
fn use_utf8(console: &crate::conpty::PseudoConsole, path: Option<&std::ffi::OsStr>) -> std::io::Result<()> {
    use crate::conpty::quoted;

    // Both by full path: with a broken PATH, chcp isn't found either, and `>nul` hides it.
    let system = system_folder();
    let mut line = quoted(&system.join("cmd.exe"));
    line.push(" /s /c \"");
    line.push(quoted(&system.join("chcp.com")));
    line.push(" 65001 >nul\"");
    console.spawn(&line, None, path, false)?.wait();
    Ok(())
}

/// Windows' system32 folder.
#[cfg(windows)]
fn system_folder() -> std::path::PathBuf {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

    let mut buffer = [0u16; 260];
    // SAFETY: the buffer's length is passed along; the call writes at most that many characters.
    let length = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if length == 0 || length >= buffer.len() {
        return r"C:\Windows\System32".into();
    }
    std::path::PathBuf::from(std::ffi::OsString::from_wide(&buffer[..length]))
}

/// Passes the console's output on, answering its cursor requests, until the console closes.
fn read_output(mut reader: Box<dyn Read + Send>, answers: &SharedWriter, mut output: impl FnMut(&[u8])) {
    let mut buffer = [0u8; 4096];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) | Err(_) => break,
            Ok(read) => {
                let (data, requests) = take_cursor_requests(&buffer[..read]);
                for _ in 0..requests {
                    let _ = send(answers, CURSOR_ANSWER);
                }
                if !data.is_empty() {
                    output(&data);
                }
            }
        }
    }
}

/// What a run reports while it goes: output as it comes, then how it ended.
struct Callbacks<O, E, C> {
    output: O,
    /// After the last output.
    exit: E,
    /// When the program itself ended (its output may still be on the way).
    child_exited: C,
}

/// Starts `executable` in a new pseudo-terminal. Reading and waiting happen on their own threads.
#[cfg(not(windows))]
fn spawn<O, E, C>(id: u64, executable: &str, size: PtySize, callbacks: Callbacks<O, E, C>) -> Result<Session, String>
where
    O: FnMut(&[u8]) + Send + 'static,
    E: FnOnce(Option<u32>, f64) + Send + 'static,
    C: FnOnce() + Send + 'static,
{
    let pty = native_pty_system().openpty(size).map_err(|e| e.to_string())?;
    let reader = pty.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer: SharedWriter = Arc::new(Mutex::new(pty.master.take_writer().map_err(|e| e.to_string())?));

    // Reading starts before anything runs in the console: on Windows the console waits for the
    // answer to its cursor request before it lets the first program start.
    let Callbacks { output, exit, child_exited } = callbacks;
    let (exit_sender, exit_receiver) = mpsc::channel();
    let answers = Arc::clone(&writer);
    std::thread::spawn(move || {
        read_output(reader, &answers, output);
        // All output is out by now, so the "process returned" line comes after it.
        let (code, seconds) = exit_receiver.recv().unwrap_or((None, 0.0));
        exit(code, seconds);
    });

    let program = Path::new(executable);
    let mut command = CommandBuilder::new(program);
    if let Some(dir) = program.parent() {
        command.cwd(crate::project::working_dir(dir));
    }
    command.env("TERM", "xterm-256color");
    if let Some(path) = crate::toolchain::path_with_chosen() {
        command.env("PATH", path); // the DLLs of the compiler that built it
    }
    let mut child = pty.slave.spawn_command(command).map_err(|e| e.to_string())?;
    let started = Instant::now();
    drop(pty.slave); // otherwise the output never ends: cbit would hold the console open
    let killer = child.clone_killer();

    std::thread::spawn(move || {
        let code = child.wait().ok().map(|status| status.exit_code());
        let _ = exit_sender.send((code, started.elapsed().as_secs_f64()));
        child_exited();
    });

    Ok(Session {
        id,
        master: pty.master,
        writer,
        killer: Some(killer),
        _slave: None,
    })
}

/// On Windows the program runs in cbit's own pseudo console, as when debugging: portable-pty
/// declares the console functions with the C calling convention, which crashes 32-bit cbit.
#[cfg(windows)]
fn spawn<O, E, C>(id: u64, executable: &str, size: PtySize, callbacks: Callbacks<O, E, C>) -> Result<Session, String>
where
    O: FnMut(&[u8]) + Send + 'static,
    E: FnOnce(Option<u32>, f64) + Send + 'static,
    C: FnOnce() + Send + 'static,
{
    use crate::conpty::{PseudoConsole, quoted};

    let error = |e: std::io::Error| e.to_string();
    let console = PseudoConsole::new(size).map_err(error)?;
    let reader = console.try_clone_reader().map_err(|e| e.to_string())?;
    let writer: SharedWriter = Arc::new(Mutex::new(console.take_writer().map_err(|e| e.to_string())?));

    // As on Unix, reading starts before anything runs (the console waits for its cursor answer).
    let Callbacks { output, exit, child_exited } = callbacks;
    let (exit_sender, exit_receiver) = mpsc::channel();
    let answers = Arc::clone(&writer);
    std::thread::spawn(move || {
        read_output(reader, &answers, output);
        let (code, seconds) = exit_receiver.recv().unwrap_or((None, 0.0));
        exit(code, seconds);
    });

    let program = Path::new(executable);
    let dir = program.parent().map(crate::project::working_dir);
    let path = crate::toolchain::path_with_chosen(); // the DLLs of the compiler that built it
    use_utf8(&console, path.as_deref()).map_err(error)?;
    let process = Arc::new(console.spawn(&quoted(program), dir.as_deref(), path.as_deref(), false).map_err(error)?);
    let started = Instant::now();
    let killer = process.killer();

    std::thread::spawn(move || {
        let code = process.wait();
        let _ = exit_sender.send((code, started.elapsed().as_secs_f64()));
        child_exited();
    });

    Ok(Session { id, master: Box::new(console), writer, killer: Some(Box::new(killer)), _slave: None, paused: None })
}

/// `id` comes from the frontend, which knows it before the program starts: a short program can
/// print everything and end before this command returns, and its events must not be dropped.
// The terminal commands are async so they run off the main thread: a slow pseudo console must
// never block the window.
#[tauri::command]
pub async fn terminal_run(
    app: AppHandle,
    state: State<'_, TerminalState>,
    id: u64,
    executable: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    stop_session(&state);
    let (emitter, finisher, waiter) = (app.clone(), app.clone(), app);
    let callbacks = Callbacks {
        output: move |data: &[u8]| {
            let _ = emitter.emit(OUTPUT_EVENT, Output { id, data: data.to_vec() });
        },
        exit: move |code, seconds| {
            let _ = finisher.emit(EXIT_EVENT, Exit { id, code, seconds });
            forget_session(&finisher.state::<TerminalState>(), id);
        },
        child_exited: move || {
            // On Windows the output only ends when the pseudo console closes, that is, when the
            // session (its master side) is dropped. A moment first, so the last lines arrive.
            if cfg!(windows) {
                std::thread::sleep(std::time::Duration::from_millis(200));
                forget_session(&waiter.state::<TerminalState>(), id);
            }
        },
    };
    let size = PtySize { rows, cols, pixel_width: 0, pixel_height: 0 };
    *current(&state) = Some(spawn(id, &executable, size, callbacks)?);
    Ok(())
}

/// Where gdb's program runs in the Terminal tab: a terminal device for gdb to start it on
/// (Unix), or the program itself, already started and paused, for gdb to attach to (Windows).
#[derive(Serialize, Default)]
pub struct DebugTerminal {
    device: Option<String>,
    pid: Option<u32>,
}

#[tauri::command]
pub async fn terminal_open(
    app: AppHandle,
    state: State<'_, TerminalState>,
    id: u64,
    executable: String,
    cols: u16,
    rows: u16,
) -> Result<DebugTerminal, String> {
    stop_session(&state);
    let size = PtySize { rows, cols, pixel_width: 0, pixel_height: 0 };
    #[cfg(windows)]
    {
        let (session, pid) = open_paused(app, id, Path::new(&executable), size).map_err(|e| e.to_string())?;
        *current(&state) = Some(session);
        Ok(DebugTerminal { pid: Some(pid), ..DebugTerminal::default() })
    }
    #[cfg(not(windows))]
    {
        let _ = executable; // gdb starts it
        let pty = native_pty_system().openpty(size).map_err(|e| e.to_string())?;
        let device = pty.master.tty_name().ok_or("no terminal device")?;
        let mut reader = pty.master.try_clone_reader().map_err(|e| e.to_string())?;
        let writer: SharedWriter = Arc::new(Mutex::new(pty.master.take_writer().map_err(|e| e.to_string())?));
        std::thread::spawn(move || {
            let mut buffer = [0u8; 4096];
            while let Ok(read @ 1..) = reader.read(&mut buffer) {
                let _ = app.emit(OUTPUT_EVENT, Output { id, data: buffer[..read].to_vec() });
            }
        });
        *current(&state) = Some(Session { id, master: pty.master, writer, killer: None, _slave: Some(pty.slave) });
        Ok(DebugTerminal { device: Some(device.to_string_lossy().into_owned()), ..DebugTerminal::default() })
    }
}

/// Starts the program paused in a console of cbit's, for gdb to attach to. Returns its process id.
#[cfg(windows)]
fn open_paused(app: AppHandle, id: u64, program: &Path, size: PtySize) -> std::io::Result<(Session, u32)> {
    use crate::conpty::{PseudoConsole, quoted};

    let console = PseudoConsole::new(size)?;
    let reader = console.try_clone_reader().map_err(std::io::Error::other)?;
    let writer: SharedWriter = Arc::new(Mutex::new(console.take_writer().map_err(std::io::Error::other)?));
    let (answers, emitter) = (Arc::clone(&writer), app.clone());
    std::thread::spawn(move || {
        read_output(reader, &answers, |data| {
            let _ = emitter.emit(OUTPUT_EVENT, Output { id, data: data.to_vec() });
        });
    });

    let dir = program.parent().map(crate::project::working_dir);
    let path = crate::toolchain::path_with_chosen();
    let (dir, path) = (dir.as_deref(), path.as_deref());
    use_utf8(&console, path)?;
    let process = Arc::new(console.spawn(&quoted(program), dir, path, true)?);
    let pid = process.pid;

    // When the program ends, its console closes, so the last of its output arrives.
    let ended = Arc::clone(&process);
    std::thread::spawn(move || {
        ended.wait();
        std::thread::sleep(std::time::Duration::from_millis(200));
        forget_session(&app.state::<TerminalState>(), id);
    });

    let killer = process.killer();
    let session = Session {
        id,
        master: Box::new(console),
        writer,
        killer: Some(Box::new(killer)),
        _slave: None,
        paused: Some(process),
    };
    Ok((session, pid))
}

/// gdb is attached: the paused program can run (Windows; elsewhere gdb started it).
#[tauri::command]
pub async fn terminal_resume(state: State<'_, TerminalState>) -> Result<(), String> {
    #[cfg(windows)]
    {
        let paused = current(&state).as_mut().and_then(|session| session.paused.take());
        if let Some(process) = paused {
            crate::debugger::trace("program resumed");
            process.resume().map_err(|e| e.to_string())?;
        }
    }
    #[cfg(not(windows))]
    let _ = state;
    Ok(())
}

/// Keys typed in the terminal (already encoded by the terminal widget: Enter is "\r").
#[tauri::command]
pub async fn terminal_write(state: State<'_, TerminalState>, data: String) -> Result<(), String> {
    let mut session = current(&state);
    let Some(session) = session.as_mut() else { return Ok(()) };
    // The program may have just ended: its input is gone, which isn't worth an error.
    let _ = send(&session.writer, data.as_bytes());
    Ok(())
}

#[tauri::command]
pub async fn terminal_resize(state: State<'_, TerminalState>, cols: u16, rows: u16) -> Result<(), String> {
    if let Some(session) = current(&state).as_ref() {
        let _ = session.master.resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 });
    }
    Ok(())
}

/// Drops a run's session if it's still the current one (a newer run may have replaced it).
fn forget_session(state: &TerminalState, id: u64) {
    let finished = {
        let mut session = current(state);
        if session.as_ref().is_some_and(|s| s.id == id) { session.take() } else { None }
    };
    if let Some(session) = finished {
        close(session);
    }
}

fn stop_session(state: &TerminalState) {
    let running = current(state).take();
    if let Some(mut session) = running {
        if let Some(killer) = session.killer.as_mut() {
            let _ = killer.kill();
        }
        close(session);
    }
}

#[tauri::command]
pub async fn terminal_stop(state: State<'_, TerminalState>) -> Result<(), String> {
    stop_session(&state);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::tests::{has_gcc, temp_dir};
    use std::time::Duration;

    /// The reason for the PTY: a prompt without \n must show up before the program waits for input.
    #[test]
    fn cursor_requests_are_answered_not_shown() {
        assert_eq!(take_cursor_requests(b"\x1b[6n\x1b[?25lhola"), (b"\x1b[?25lhola".to_vec(), 1));
        assert_eq!(take_cursor_requests(b"hola"), (b"hola".to_vec(), 0));
    }

    #[test]
    fn prompt_shows_before_input_and_input_reaches_the_program() {
        if !has_gcc() {
            return;
        }
        let dir = temp_dir("pty");
        let source = dir.join("hola.c");
        std::fs::write(
            &source,
            "#include <stdio.h>\nint main(void) { char n[32]; printf(\"Nombre: \"); scanf(\"%31s\", n); printf(\"Hola %s, feliz año\\n\", n); return 3; }\n",
        )
        .unwrap();
        let program = dir.join("hola");
        let built = std::process::Command::new("gcc").arg(&source).arg("-o").arg(&program).status().unwrap();
        assert!(built.success());

        let (output_sender, output) = mpsc::channel::<Vec<u8>>();
        let (exit_sender, exit) = mpsc::channel();
        let (ended_sender, ended) = mpsc::channel();
        let callbacks = Callbacks {
            output: move |data: &[u8]| {
                let _ = output_sender.send(data.to_vec());
            },
            exit: move |code, _seconds| {
                let _ = exit_sender.send(code);
            },
            child_exited: move || {
                let _ = ended_sender.send(());
            },
        };
        let size = PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 };
        let session = spawn(1, &program.to_string_lossy(), size, callbacks).unwrap();

        let mut seen = String::new();
        let read_until = |seen: &mut String, text: &str| {
            while !seen.contains(text) {
                let chunk = output.recv_timeout(Duration::from_secs(5)).expect("no output");
                seen.push_str(&String::from_utf8_lossy(&chunk));
            }
        };
        read_until(&mut seen, "Nombre: ");
        send(&session.writer, b"Ana\r").unwrap();
        read_until(&mut seen, "Hola Ana, feliz año");
        // As terminal_run does: on Windows the output only ends once the session is let go.
        ended.recv_timeout(Duration::from_secs(5)).unwrap();
        if cfg!(windows) {
            std::thread::sleep(Duration::from_millis(200));
            drop(session);
        }
        assert_eq!(exit.recv_timeout(Duration::from_secs(5)).unwrap(), Some(3));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// Issue 1: a PATH saved as plain text keeps `%SystemRoot%` unexpanded.
    #[cfg(windows)]
    #[test]
    fn the_console_switches_to_utf8_with_a_broken_path() {
        use crate::conpty::{PseudoConsole, quoted};
        use std::ffi::OsStr;

        let size = PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 };
        let console = PseudoConsole::new(size).unwrap();
        let reader = console.try_clone_reader().unwrap();
        let writer: SharedWriter = Arc::new(Mutex::new(console.take_writer().unwrap()));
        let (sender, output) = mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || read_output(reader, &writer, |data| {
            let _ = sender.send(data.to_vec());
        }));

        let broken = OsStr::new(r"%SystemRoot%\system32;%SystemRoot%");
        use_utf8(&console, Some(broken)).unwrap();
        let mut line = quoted(&system_folder().join("chcp.com"));
        line.push(" ");
        console.spawn(&line, None, Some(broken), false).unwrap().wait();

        let mut seen = String::new();
        while !seen.contains("65001") {
            let chunk = output.recv_timeout(Duration::from_secs(5)).expect("the code page isn't 65001");
            seen.push_str(&String::from_utf8_lossy(&chunk));
        }
    }
}
