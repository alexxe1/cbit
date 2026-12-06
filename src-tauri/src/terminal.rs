//! Runs the user's program inside cbit, in a pseudo-terminal (PTY). To the program it looks like
//! a real console, so `printf` without `\n` shows up before `scanf`; with a plain pipe, C buffers
//! the output and the student sees nothing until the program ends.
//!
//! Output goes to the frontend as `terminal://output` events, keys come back with `terminal_write`.

use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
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
fn use_utf8(pty: &portable_pty::PtyPair) -> Result<(), String> {
    let mut chcp = CommandBuilder::new("cmd.exe");
    chcp.args(["/c", "chcp", "65001", ">nul"]);
    let mut child = pty.slave.spawn_command(chcp).map_err(|e| e.to_string())?;
    child.wait().map_err(|e| e.to_string())?;
    Ok(())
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
fn spawn<O, E, C>(id: u64, executable: &str, size: PtySize, callbacks: Callbacks<O, E, C>) -> Result<Session, String>
where
    O: FnMut(&[u8]) + Send + 'static,
    E: FnOnce(Option<u32>, f64) + Send + 'static,
    C: FnOnce() + Send + 'static,
{
    let pty = native_pty_system().openpty(size).map_err(|e| e.to_string())?;
    let mut reader = pty.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer: SharedWriter = Arc::new(Mutex::new(pty.master.take_writer().map_err(|e| e.to_string())?));

    // Reading starts before anything runs in the console: on Windows the console waits for the
    // answer to its cursor request before it lets the first program start.
    let Callbacks { mut output, exit, child_exited } = callbacks;
    let (exit_sender, exit_receiver) = mpsc::channel();
    let answers = Arc::clone(&writer);
    std::thread::spawn(move || {
        let mut buffer = [0u8; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => {
                    let (data, requests) = take_cursor_requests(&buffer[..read]);
                    for _ in 0..requests {
                        let _ = send(&answers, CURSOR_ANSWER);
                    }
                    if !data.is_empty() {
                        output(&data);
                    }
                }
            }
        }
        // All output is out by now, so the "process returned" line comes after it.
        let (code, seconds) = exit_receiver.recv().unwrap_or((None, 0.0));
        exit(code, seconds);
    });

    #[cfg(windows)]
    use_utf8(&pty)?;

    let program = Path::new(executable);
    let mut command = CommandBuilder::new(program);
    if let Some(dir) = program.parent() {
        command.cwd(dir); // so fopen("datos.txt") finds files next to the program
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

    Ok(Session { id, master: pty.master, writer, killer: Some(killer), _slave: None })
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

/// A terminal with no program in it, for the debugger: gdb starts the program on it
/// (`-inferior-tty-set`). Returns the terminal's device, like /dev/pts/3. On Windows gdb gives
/// the program a console of its own instead, so there's nothing to open and it returns None.
#[tauri::command]
pub async fn terminal_open(
    app: AppHandle,
    state: State<'_, TerminalState>,
    id: u64,
    cols: u16,
    rows: u16,
) -> Result<Option<String>, String> {
    stop_session(&state);
    #[cfg(windows)]
    {
        let _ = (app, id, cols, rows);
        Ok(None)
    }
    #[cfg(not(windows))]
    {
        let size = PtySize { rows, cols, pixel_width: 0, pixel_height: 0 };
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
        Ok(Some(device.to_string_lossy().into_owned()))
    }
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
            "#include <stdio.h>\nint main(void) { char n[32]; printf(\"Nombre: \"); scanf(\"%31s\", n); printf(\"Hola %s\\n\", n); return 3; }\n",
        )
        .unwrap();
        let program = dir.join("hola");
        let built = std::process::Command::new("gcc").arg(&source).arg("-o").arg(&program).status().unwrap();
        assert!(built.success());

        let (output_sender, output) = mpsc::channel::<Vec<u8>>();
        let (exit_sender, exit) = mpsc::channel();
        let callbacks = Callbacks {
            output: move |data: &[u8]| {
                let _ = output_sender.send(data.to_vec());
            },
            exit: move |code, _seconds| {
                let _ = exit_sender.send(code);
            },
            child_exited: || {},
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
        read_until(&mut seen, "Hola Ana");
        assert_eq!(exit.recv_timeout(Duration::from_secs(5)).unwrap(), Some(3));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
