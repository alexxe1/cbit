//! Runs the user's program inside cbit, in a pseudo-terminal (PTY). To the program it looks like
//! a real console, so `printf` without `\n` shows up before `scanf`; with a plain pipe, C buffers
//! the output and the student sees nothing until the program ends.
//!
//! Output goes to the frontend as `terminal://output` events, keys come back with `terminal_write`.

use portable_pty::{ChildKiller, CommandBuilder, MasterPty, PtySize, native_pty_system};
use serde::Serialize;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager, State};

const OUTPUT_EVENT: &str = "terminal://output";
const EXIT_EVENT: &str = "terminal://exit";

/// Each run gets an id, so output that arrives late from an earlier run can be told apart.
static NEXT_RUN: AtomicU64 = AtomicU64::new(1);

struct Session {
    id: u64,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
}

#[derive(Default)]
pub struct TerminalState(Mutex<Option<Session>>);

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
    #[cfg(windows)]
    use_utf8(&pty)?;

    let program = Path::new(executable);
    let mut command = CommandBuilder::new(program);
    if let Some(dir) = program.parent() {
        command.cwd(dir); // so fopen("datos.txt") finds files next to the program
    }
    command.env("TERM", "xterm-256color");
    let mut child = pty.slave.spawn_command(command).map_err(|e| e.to_string())?;
    let started = Instant::now();
    drop(pty.slave); // otherwise the output never ends: cbit would hold the console open

    let mut reader = pty.master.try_clone_reader().map_err(|e| e.to_string())?;
    let writer = pty.master.take_writer().map_err(|e| e.to_string())?;
    let killer = child.clone_killer();

    let Callbacks { mut output, exit, child_exited } = callbacks;
    let (exit_sender, exit_receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let code = child.wait().ok().map(|status| status.exit_code());
        let _ = exit_sender.send((code, started.elapsed().as_secs_f64()));
        child_exited();
    });
    std::thread::spawn(move || {
        let mut buffer = [0u8; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(read) => output(&buffer[..read]),
            }
        }
        // All output is out by now, so the "process returned" line comes after it.
        let (code, seconds) = exit_receiver.recv().unwrap_or((None, 0.0));
        exit(code, seconds);
    });

    Ok(Session { id, master: pty.master, writer, killer })
}

#[tauri::command]
pub fn terminal_run(
    app: AppHandle,
    state: State<TerminalState>,
    executable: String,
    cols: u16,
    rows: u16,
) -> Result<u64, String> {
    stop_session(&state);
    let id = NEXT_RUN.fetch_add(1, Ordering::Relaxed);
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
    *state.0.lock().unwrap() = Some(spawn(id, &executable, size, callbacks)?);
    Ok(id)
}

/// Keys typed in the terminal (already encoded by the terminal widget: Enter is "\r").
#[tauri::command]
pub fn terminal_write(state: State<TerminalState>, data: String) -> Result<(), String> {
    let mut session = state.0.lock().unwrap();
    let Some(session) = session.as_mut() else { return Ok(()) };
    session.writer.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
    session.writer.flush().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn terminal_resize(state: State<TerminalState>, cols: u16, rows: u16) {
    if let Some(session) = state.0.lock().unwrap().as_ref() {
        let _ = session.master.resize(PtySize { rows, cols, pixel_width: 0, pixel_height: 0 });
    }
}

/// Drops a run's session if it's still the current one (a newer run may have replaced it).
fn forget_session(state: &TerminalState, id: u64) {
    let mut session = state.0.lock().unwrap();
    if session.as_ref().is_some_and(|s| s.id == id) {
        *session = None;
    }
}

fn stop_session(state: &TerminalState) {
    if let Some(mut session) = state.0.lock().unwrap().take() {
        let _ = session.killer.kill();
    }
}

#[tauri::command]
pub fn terminal_stop(state: State<TerminalState>) {
    stop_session(&state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::tests::{has_gcc, temp_dir};
    use std::time::Duration;

    /// The reason for the PTY: a prompt without \n must show up before the program waits for input.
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
        let mut session = spawn(1, &program.to_string_lossy(), size, callbacks).unwrap();

        let mut seen = String::new();
        let read_until = |seen: &mut String, text: &str| {
            while !seen.contains(text) {
                let chunk = output.recv_timeout(Duration::from_secs(5)).expect("no output");
                seen.push_str(&String::from_utf8_lossy(&chunk));
            }
        };
        read_until(&mut seen, "Nombre: ");
        session.writer.write_all(b"Ana\r").unwrap();
        session.writer.flush().unwrap();
        read_until(&mut seen, "Hola Ana");
        assert_eq!(exit.recv_timeout(Duration::from_secs(5)).unwrap(), Some(3));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
