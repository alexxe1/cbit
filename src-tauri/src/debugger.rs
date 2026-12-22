//! The debugger: gdb in its machine interface mode (GDB/MI). Not the Debug Adapter Protocol:
//! gdb implements DAP in Python, and the gdb in the Windows toolchain is built without it.
//!
//! This side only starts gdb, sends commands and turns gdb's replies into JSON. What to send and
//! how to show it is decided in the frontend (debug/debugger.svelte.ts).

use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

const RECORD_EVENT: &str = "debug://record";
const EXIT_EVENT: &str = "debug://exit";

/// Long enough for gdb to load a big program's symbols on a slow computer.
const REPLY_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The reply to a command: ^done, ^running, ^error...
    Result,
    /// The program's state changed: *running, *stopped.
    Exec,
    Status,
    /// Something gdb wants to mention: =breakpoint-modified, =thread-group-exited...
    Notify,
    /// Text gdb prints for people.
    Console,
    /// The program's own output, when it has no terminal of its own.
    Target,
    Log,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Record {
    pub token: Option<u64>,
    pub kind: Kind,
    /// "done", "error", "stopped"...; empty for text.
    pub class: String,
    /// The named values after the class, as an object.
    pub results: Value,
    /// For text records.
    pub text: Option<String>,
}

/// Parses one line of gdb's output. None for the "(gdb)" prompt and anything unrecognized.
pub fn parse_line(line: &str) -> Option<Record> {
    let line = line.trim_end_matches(['\r', '\n']);
    if line.is_empty() || line == "(gdb)" || line == "(gdb) " {
        return None;
    }
    let mut parser = Parser { bytes: line.as_bytes(), at: 0 };
    let digits = parser.take_while(|b| b.is_ascii_digit());
    let token = std::str::from_utf8(digits).ok().and_then(|d| d.parse().ok());
    let kind = match parser.next()? {
        b'^' => Kind::Result,
        b'*' => Kind::Exec,
        b'+' => Kind::Status,
        b'=' => Kind::Notify,
        b'~' => Kind::Console,
        b'@' => Kind::Target,
        b'&' => Kind::Log,
        _ => return None,
    };
    if matches!(kind, Kind::Console | Kind::Target | Kind::Log) {
        let text = parser.c_string()?;
        return Some(Record { token, kind, class: String::new(), results: Value::Object(Map::new()), text: Some(text) });
    }
    let class = String::from_utf8_lossy(parser.take_while(|b| b != b',')).into_owned();
    let mut results = Map::new();
    while parser.eat(b',') {
        parser.result_into(&mut results)?;
    }
    Some(Record { token, kind, class, results: Value::Object(results), text: None })
}

struct Parser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.at += 1;
        Some(byte)
    }

    fn eat(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn take_while(&mut self, keep: impl Fn(u8) -> bool) -> &[u8] {
        let start = self.at;
        while self.peek().is_some_and(&keep) {
            self.at += 1;
        }
        &self.bytes[start..self.at]
    }

    /// `name=value`. A value without a name (gdb does that for breakpoints with several
    /// locations) is kept in a list under "".
    fn result_into(&mut self, into: &mut Map<String, Value>) -> Option<()> {
        if matches!(self.peek(), Some(b'"' | b'{' | b'[')) {
            let value = self.value()?;
            match into.entry("").or_insert_with(|| Value::Array(Vec::new())) {
                Value::Array(list) => list.push(value),
                _ => return None,
            }
            return Some(());
        }
        let name = String::from_utf8_lossy(self.take_while(|b| b != b'=')).into_owned();
        if !self.eat(b'=') {
            return None;
        }
        let value = self.value()?;
        into.insert(name, value);
        Some(())
    }

    fn value(&mut self) -> Option<Value> {
        match self.peek()? {
            b'"' => self.c_string().map(Value::String),
            b'{' => {
                self.at += 1;
                let mut tuple = Map::new();
                if !self.eat(b'}') {
                    loop {
                        self.result_into(&mut tuple)?;
                        if self.eat(b'}') {
                            break;
                        }
                        if !self.eat(b',') {
                            return None;
                        }
                    }
                }
                Some(Value::Object(tuple))
            }
            b'[' => {
                self.at += 1;
                let mut list = Vec::new();
                if !self.eat(b']') {
                    loop {
                        // A list holds values or named values; the names repeat ("frame=")
                        // and carry nothing, so only the values are kept.
                        if matches!(self.peek(), Some(b'"' | b'{' | b'[')) {
                            list.push(self.value()?);
                        } else {
                            self.take_while(|b| b != b'=');
                            if !self.eat(b'=') {
                                return None;
                            }
                            list.push(self.value()?);
                        }
                        if self.eat(b']') {
                            break;
                        }
                        if !self.eat(b',') {
                            return None;
                        }
                    }
                }
                Some(Value::Array(list))
            }
            _ => None,
        }
    }

    /// A C string. gdb writes bytes outside ASCII as octal escapes: "a\303\261o" is "año".
    fn c_string(&mut self) -> Option<String> {
        if !self.eat(b'"') {
            return None;
        }
        let mut bytes = Vec::new();
        loop {
            match self.next()? {
                b'"' => break,
                b'\\' => match self.next()? {
                    b'n' => bytes.push(b'\n'),
                    b't' => bytes.push(b'\t'),
                    b'r' => bytes.push(b'\r'),
                    b'a' => bytes.push(0x07),
                    b'b' => bytes.push(0x08),
                    b'f' => bytes.push(0x0c),
                    b'v' => bytes.push(0x0b),
                    b'e' => bytes.push(0x1b),
                    digit @ b'0'..=b'7' => {
                        let mut value = u32::from(digit - b'0');
                        for _ in 0..2 {
                            match self.peek() {
                                Some(d @ b'0'..=b'7') => {
                                    value = value * 8 + u32::from(d - b'0');
                                    self.at += 1;
                                }
                                _ => break,
                            }
                        }
                        bytes.push(value as u8);
                    }
                    other => bytes.push(other),
                },
                other => bytes.push(other),
            }
        }
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }
}

type Pending = Arc<Mutex<HashMap<u64, mpsc::Sender<Record>>>>;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Session {
    id: u64,
    child: Child,
    stdin: ChildStdin,
    next_token: u64,
    pending: Pending,
}

/// With `CBIT_GDB_TRACE` set to a file, everything said to and by gdb goes there with the time:
/// for timing problems seen only on some computers.
pub fn trace(text: &str) {
    static FILE: std::sync::OnceLock<Option<Mutex<std::fs::File>>> = std::sync::OnceLock::new();
    let file = FILE.get_or_init(|| {
        let path = std::env::var_os("CBIT_GDB_TRACE")?;
        std::fs::OpenOptions::new().create(true).append(true).open(path).ok().map(Mutex::new)
    });
    if let Some(file) = file {
        let time = chrono::Local::now().format("%H:%M:%S%.3f");
        let _ = writeln!(file.lock().unwrap_or_else(PoisonError::into_inner), "{time} {}", text.trim_end());
    }
}

/// What the debugger panel decided, next to gdb's lines in the trace.
#[tauri::command]
pub fn debug_trace(text: String) {
    trace(&format!("# {text}"));
}

impl Session {
    /// Starts gdb. Replies go back to whoever sent the command; everything else to `on_record`.
    fn start<R, E>(id: u64, gdb: &Path, dir: Option<&Path>, mut on_record: R, on_exit: E) -> Result<Session, String>
    where
        R: FnMut(Record) + Send + 'static,
        E: FnOnce() + Send + 'static,
    {
        let mut command = crate::toolchain::background_command(gdb);
        command
            .args(["--interpreter=mi3", "--nx", "--quiet"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(dir) = dir {
            command.current_dir(dir);
        }
        if let Some(path) = crate::toolchain::path_with_chosen() {
            command.env("PATH", path); // the DLLs of the compiler that built the program
        }
        let mut child = command.spawn().map_err(|e| e.to_string())?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let pending: Pending = Arc::default();

        let replies = Arc::clone(&pending);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut line = Vec::new();
            loop {
                line.clear();
                match reader.read_until(b'\n', &mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let text = String::from_utf8_lossy(&line);
                trace(&format!("< {text}"));
                let Some(record) = parse_line(&text) else { continue };
                let waiting = match (record.kind, record.token) {
                    (Kind::Result, Some(token)) => lock(&replies).remove(&token),
                    _ => None,
                };
                match waiting {
                    Some(sender) => {
                        let _ = sender.send(record);
                    }
                    None => on_record(record),
                }
            }
            // Whoever still waits gets "gdb exited" instead of a timeout.
            lock(&replies).clear();
            on_exit();
        });

        Ok(Session { id, child, stdin, next_token: 1, pending })
    }

    /// Sends a command; the reply arrives on the returned channel.
    fn request(&mut self, command: &str) -> Result<mpsc::Receiver<Record>, String> {
        let token = self.next_token;
        self.next_token += 1;
        let (sender, receiver) = mpsc::channel();
        lock(&self.pending).insert(token, sender);
        let line = format!("{token}{}\n", command.trim());
        trace(&format!("> {line}"));
        if let Err(error) = self.stdin.write_all(line.as_bytes()).and_then(|()| self.stdin.flush()) {
            lock(&self.pending).remove(&token);
            return Err(error.to_string());
        }
        Ok(receiver)
    }

    /// Asks gdb to quit (it kills the program), and makes sure it does.
    fn close(mut self) {
        let _ = self.stdin.write_all(b"-gdb-exit\n").and_then(|()| self.stdin.flush());
        std::thread::spawn(move || {
            for _ in 0..20 {
                if matches!(self.child.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = self.child.kill();
            let _ = self.child.wait();
        });
    }
}

fn wait_reply(receiver: &mpsc::Receiver<Record>) -> Result<Record, String> {
    receiver.recv_timeout(REPLY_TIMEOUT).map_err(|error| match error {
        mpsc::RecvTimeoutError::Timeout => "debugger-timeout".to_string(),
        mpsc::RecvTimeoutError::Disconnected => "debugger-exited".to_string(),
    })
}

#[derive(Default)]
pub struct DebuggerState(Mutex<Option<Session>>);

#[derive(Clone, Serialize)]
struct RecordEvent {
    id: u64,
    record: Record,
}

#[derive(Clone, Serialize)]
struct ExitEvent {
    id: u64,
}

#[tauri::command]
pub async fn debugger_available() -> bool {
    crate::toolchain::debugger_path().is_some()
}

/// `id` comes from the frontend, so it can tell this session's events from an older one's.
#[tauri::command]
pub async fn debug_start(app: AppHandle, state: State<'_, DebuggerState>, id: u64, dir: String) -> Result<(), String> {
    stop(&state);
    let gdb = crate::toolchain::debugger_path().ok_or("debugger-not-found")?;
    let (emitter, finisher) = (app.clone(), app);
    let session = Session::start(
        id,
        &gdb,
        // gdb starts the program in its own working folder.
        Some(&crate::project::working_dir(Path::new(&dir))),
        move |record| {
            let _ = emitter.emit(RECORD_EVENT, RecordEvent { id, record });
        },
        move || {
            let state = finisher.state::<DebuggerState>();
            let ended = {
                let mut current = lock(&state.0);
                if current.as_ref().is_some_and(|s| s.id == id) { current.take() } else { None }
            };
            if let Some(mut session) = ended {
                let _ = session.child.wait();
            }
            let _ = finisher.emit(EXIT_EVENT, ExitEvent { id });
        },
    )?;
    *lock(&state.0) = Some(session);
    Ok(())
}

/// Sends a GDB/MI command and returns gdb's reply. ^error replies are returned too: the
/// frontend decides whether they matter.
#[tauri::command]
pub async fn debug_send(state: State<'_, DebuggerState>, command: String) -> Result<Record, String> {
    // The lock is only held to write the command, never while waiting for the reply.
    let receiver = {
        let mut current = lock(&state.0);
        let session = current.as_mut().ok_or("debugger-exited")?;
        session.request(&command)?
    };
    tauri::async_runtime::spawn_blocking(move || wait_reply(&receiver)).await.map_err(|e| e.to_string())?
}

fn stop(state: &DebuggerState) {
    let session = lock(&state.0).take();
    if let Some(session) = session {
        session.close();
    }
}

#[tauri::command]
pub async fn debug_stop(state: State<'_, DebuggerState>) -> Result<(), String> {
    stop(&state);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_replies_with_tuples_and_lists() {
        let record =
            parse_line(r#"12^done,stack=[frame={level="0",func="main",line="6"},frame={level="1",func="f"}]"#).unwrap();
        assert_eq!(record.token, Some(12));
        assert_eq!(record.kind, Kind::Result);
        assert_eq!(record.class, "done");
        assert_eq!(
            record.results,
            json!({"stack": [{"level": "0", "func": "main", "line": "6"}, {"level": "1", "func": "f"}]})
        );
    }

    #[test]
    fn parses_events_and_text() {
        let stopped = parse_line(
            r#"*stopped,reason="breakpoint-hit",bkptno="1",frame={func="main",args=[],fullname="/tmp/a b/main.c",line="6"}"#,
        )
        .unwrap();
        assert_eq!(stopped.kind, Kind::Exec);
        assert_eq!(stopped.token, None);
        assert_eq!(stopped.results["frame"]["fullname"], "/tmp/a b/main.c");
        assert_eq!(stopped.results["frame"]["args"], json!([]));

        let text = parse_line(r#"~"Hola \"mundo\"\n""#).unwrap();
        assert_eq!(text.kind, Kind::Console);
        assert_eq!(text.text.as_deref(), Some("Hola \"mundo\"\n"));

        assert_eq!(parse_line("(gdb) "), None);
        assert_eq!(parse_line("^done").unwrap().results, json!({}));
    }

    #[test]
    fn decodes_octal_escapes_as_utf8() {
        let record = parse_line(r#"^done,value="0x4006 \"a\303\261o\"""#).unwrap();
        assert_eq!(record.results["value"], "0x4006 \"año\"");
        let windows_path = parse_line(r#"^done,fullname="C:\\Users\\ana\\main.c""#).unwrap();
        assert_eq!(windows_path.results["fullname"], r"C:\Users\ana\main.c");
    }

    #[test]
    fn keeps_unnamed_breakpoint_locations() {
        let record = parse_line(r#"^done,bkpt={number="1",line="3"},{number="1.1"},{number="1.2"}"#).unwrap();
        assert_eq!(record.results["bkpt"]["line"], "3");
        assert_eq!(record.results[""], json!([{"number": "1.1"}, {"number": "1.2"}]));
    }

    /// The whole loop with a real gdb: break, run, step and read a variable.
    #[test]
    fn stops_at_a_breakpoint_and_reads_locals() {
        use crate::build::tests::{has_gcc, temp_dir};
        let Some(gdb) = crate::toolchain::debugger_path() else { return };
        if !has_gcc() {
            return;
        }
        let dir = temp_dir("gdb");
        let source = dir.join("suma.c");
        std::fs::write(
            &source,
            "int main(void) {\n  int suma = 0;\n  for (int i = 1; i <= 3; i++)\n    suma += i;\n  return suma;\n}\n",
        )
        .unwrap();
        let program = dir.join("suma");
        let built = std::process::Command::new("gcc").args(["-g", "-O0"]).arg(&source).arg("-o").arg(&program).status();
        assert!(built.unwrap().success());

        let (events, received) = mpsc::channel();
        let mut session = Session::start(
            1,
            &gdb,
            Some(&dir),
            move |record| {
                let _ = events.send(record);
            },
            || {},
        )
        .unwrap();
        let mut ask = |command: &str| wait_reply(&session.request(command).unwrap()).unwrap();
        let wait_stop = || loop {
            let record = received.recv_timeout(Duration::from_secs(10)).expect("gdb didn't stop");
            if record.kind == Kind::Exec && record.class == "stopped" {
                return record;
            }
        };

        assert_eq!(ask(&format!("-file-exec-and-symbols \"{}\"", program.display())).class, "done");
        let breakpoint = ask("-break-insert -f suma.c:4");
        assert_eq!(breakpoint.results["bkpt"]["line"], "4");
        assert_eq!(ask("-exec-run").class, "running");
        let stopped = wait_stop();
        assert_eq!(stopped.results["reason"], "breakpoint-hit");
        assert_eq!(stopped.results["frame"]["line"], "4");

        ask("-exec-next");
        wait_stop();
        let locals = ask("-stack-list-variables --simple-values");
        let suma = locals.results["variables"].as_array().unwrap().iter().find(|v| v["name"] == "suma").unwrap();
        assert_eq!(suma["value"], "1");

        ask("-break-delete");
        ask("-exec-continue");
        let exited = wait_stop();
        assert_eq!(exited.results["reason"], "exited");
        assert_eq!(exited.results["exit-code"], "06");
        session.close();
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The program being debugged talks to a terminal of its own, like the Terminal tab's.
    #[cfg(unix)]
    #[test]
    fn the_program_reads_and_writes_its_own_terminal() {
        use crate::build::tests::{has_gcc, temp_dir};
        use portable_pty::{PtySize, native_pty_system};
        use std::io::Read;
        let Some(gdb) = crate::toolchain::debugger_path() else { return };
        if !has_gcc() {
            return;
        }
        let dir = temp_dir("gdb-tty");
        let source = dir.join("hola.c");
        std::fs::write(
            &source,
            "#include <stdio.h>\nint main(void) { char n[32]; printf(\"Nombre: \"); scanf(\"%31s\", n); printf(\"Hola %s\\n\", n); return 0; }\n",
        )
        .unwrap();
        let program = dir.join("hola");
        let built = std::process::Command::new("gcc").arg("-g").arg(&source).arg("-o").arg(&program).status();
        assert!(built.unwrap().success());

        let pty = native_pty_system().openpty(PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 }).unwrap();
        let device = pty.master.tty_name().unwrap();
        let mut reader = pty.master.try_clone_reader().unwrap();
        let mut writer = pty.master.take_writer().unwrap();
        let (output_sender, output) = mpsc::channel::<Vec<u8>>();
        std::thread::spawn(move || {
            let mut buffer = [0u8; 1024];
            while let Ok(read @ 1..) = reader.read(&mut buffer) {
                let _ = output_sender.send(buffer[..read].to_vec());
            }
        });

        let (events, received) = mpsc::channel();
        let mut session = Session::start(
            1,
            &gdb,
            Some(&dir),
            move |record| {
                let _ = events.send(record);
            },
            || {},
        )
        .unwrap();
        let mut ask = |command: &str| wait_reply(&session.request(command).unwrap()).unwrap();
        assert_eq!(ask(&format!("-file-exec-and-symbols \"{}\"", program.display())).class, "done");
        assert_eq!(ask(&format!("-inferior-tty-set \"{}\"", device.display())).class, "done");
        assert_eq!(ask("-exec-run").class, "running");

        let mut seen = String::new();
        let read_until = |seen: &mut String, text: &str| {
            while !seen.contains(text) {
                let chunk = output.recv_timeout(Duration::from_secs(10)).expect("no output");
                seen.push_str(&String::from_utf8_lossy(&chunk));
            }
        };
        read_until(&mut seen, "Nombre: ");
        writer.write_all(b"Ana\r").unwrap();
        writer.flush().unwrap();
        read_until(&mut seen, "Hola Ana");
        let exited = loop {
            let record = received.recv_timeout(Duration::from_secs(10)).expect("gdb didn't stop");
            if record.kind == Kind::Exec && record.class == "stopped" {
                break record;
            }
        };
        assert_eq!(exited.results["reason"], "exited-normally");
        drop(pty.slave);
        session.close();
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// What Debug does in the Terminal tab on Windows: the program starts paused in cbit's console,
    /// gdb attaches, and only then does it run. It used to hang now and then on slow computers.
    /// `CBIT_ATTACH_ROUNDS` repeats it, to catch that.
    #[cfg(windows)]
    #[test]
    fn an_attached_program_runs_and_reads_its_console() {
        use crate::build::tests::{has_gcc, temp_dir};
        use crate::conpty::{PseudoConsole, quoted};
        use portable_pty::{MasterPty, PtySize};
        use std::io::Read;
        let Some(gdb) = crate::toolchain::debugger_path() else { return };
        if !has_gcc() {
            return;
        }
        let dir = temp_dir("gdb-attach");
        let source = dir.join("hola.c");
        std::fs::write(
            &source,
            "#include <stdio.h>\nint main(void) { char n[32]; printf(\"Nombre: \"); scanf(\"%31s\", n); printf(\"Hola %s\\n\", n); return 0; }\n",
        )
        .unwrap();
        let program = dir.join("hola.exe");
        let built = std::process::Command::new("gcc").arg("-g").arg(&source).arg("-o").arg(&program).status();
        assert!(built.unwrap().success());

        let rounds: usize = std::env::var("CBIT_ATTACH_ROUNDS").ok().and_then(|n| n.parse().ok()).unwrap_or(2);
        for round in 1..=rounds {
            let console = PseudoConsole::new(PtySize { rows: 24, cols: 80, pixel_width: 0, pixel_height: 0 }).unwrap();
            let mut reader = console.try_clone_reader().unwrap();
            let writer = Arc::new(Mutex::new(console.take_writer().unwrap()));
            let answers = Arc::clone(&writer);
            let (output_sender, output) = mpsc::channel::<String>();
            std::thread::spawn(move || {
                let mut buffer = [0u8; 1024];
                while let Ok(read @ 1..) = reader.read(&mut buffer) {
                    let text = String::from_utf8_lossy(&buffer[..read]).into_owned();
                    // The console waits for an answer to where its cursor is before anything runs.
                    if text.contains("\x1b[6n") {
                        let _ = lock(&answers).write_all(b"\x1b[1;1R");
                    }
                    let _ = output_sender.send(text);
                }
            });
            let process = console.spawn(&quoted(&program), Some(&dir), None, true).unwrap();
            // If this round hangs, the program must die before the console closes: on Windows 10
            // closing a console waits for its programs.
            struct KillOnFailure(u32);
            impl Drop for KillOnFailure {
                fn drop(&mut self) {
                    if std::thread::panicking() {
                        let pid = self.0.to_string();
                        let _ = std::process::Command::new("taskkill").args(["/F", "/T", "/PID", &pid]).output();
                    }
                }
            }
            let _guard = KillOnFailure(process.pid);

            let (events, received) = mpsc::channel();
            let mut session = Session::start(
                round as u64,
                &gdb,
                Some(&dir),
                move |record| {
                    let _ = events.send(record);
                },
                || {},
            )
            .unwrap();
            let mut ask = |command: &str| wait_reply(&session.request(command).unwrap()).unwrap();
            assert_eq!(ask("-gdb-set mi-async off").class, "done");
            assert_eq!(ask(&format!("-file-exec-and-symbols \"{}\"", program.display().to_string().replace('\\', "/"))).class, "done");
            assert_eq!(ask(&format!("-target-attach {}", process.pid)).class, "done");
            assert_eq!(ask("-exec-continue").class, "running");
            process.resume().unwrap();

            // The console redraws as it likes ("H\x1b[10X...ola"): only the text counts.
            let plain = |text: &str| {
                let mut out = String::new();
                let mut chars = text.chars();
                while let Some(c) = chars.next() {
                    if c != '\x1b' {
                        out.push(c);
                        continue;
                    }
                    match chars.next() {
                        Some('[') => while chars.next().is_some_and(|c| !c.is_ascii_alphabetic()) {},
                        Some(']') => while chars.next().is_some_and(|c| c != '\x07') {},
                        _ => {}
                    }
                }
                out
            };
            let mut seen = String::new();
            let mut read_until = |text: &str| {
                while !plain(&seen).contains(text) {
                    match output.recv_timeout(Duration::from_secs(10)) {
                        Ok(chunk) => seen.push_str(&chunk),
                        Err(_) => panic!("round {round}: stuck before {text:?}, output so far {seen:?}"),
                    }
                }
            };
            read_until("Nombre: ");
            lock(&writer).write_all(b"Ana\r").unwrap();
            read_until("Hola Ana");
            // The attach stop came this way too, earlier.
            let exited = loop {
                let record = received.recv_timeout(Duration::from_secs(10)).expect("gdb didn't see the end");
                if record.kind == Kind::Exec && record.class == "stopped" && record.results.get("reason").is_some() {
                    break record;
                }
            };
            assert_eq!(exited.results["reason"], "exited-normally", "round {round}");
            session.close();
            drop(console);
        }
        let _ = std::fs::remove_dir_all(dir); // gdb may hold the program open a moment longer
    }
}
