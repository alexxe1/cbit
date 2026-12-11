//! Bridge between the editor and clangd, the C/C++ language server (completion, hover docs,
//! live errors). clangd speaks JSON-RPC over stdin/stdout, each message preceded by a
//! "Content-Length" header; the frontend only ever sees the JSON.

use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Stdio};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};

/// Events the frontend listens to.
const MESSAGE_EVENT: &str = "lsp://message";
const EXIT_EVENT: &str = "lsp://exit";

/// Tuned for small student projects on modest lab machines.
const CLANGD_ARGS: &[&str] = &[
    // The background index would write .cache/clangd into the student's project folder (and
    // into the zip they hand in). Open files and their headers are indexed anyway.
    "--background-index=false",
    "--pch-storage=memory",
    "-j=2",
    "--header-insertion=never", // students learn to write their own #includes
    "--completion-style=detailed",
    "--log=error",
    // Lets clangd ask gcc (e.g. MinGW on Windows) where the system headers are.
    "--query-driver=**/*gcc*",
];

/// clang-format's own styles; clangd uses the chosen one when a project has no .clang-format.
const FORMAT_STYLES: &[&str] = &["Microsoft", "WebKit", "LLVM", "Google", "Mozilla", "GNU"];

pub struct Server {
    child: Child,
    stdin: ChildStdin,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

#[derive(Default)]
pub struct LspState(Mutex<Option<Server>>);

/// Where macOS keeps clangd: apps opened from the Finder get a PATH without these.
#[cfg(target_os = "macos")]
const EXTRA_DIRS: &[&str] = &[
    "/Library/Developer/CommandLineTools/usr/bin",
    "/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin",
    "/opt/homebrew/opt/llvm/bin",
    "/usr/local/opt/llvm/bin",
];
#[cfg(not(target_os = "macos"))]
const EXTRA_DIRS: &[&str] = &[];

/// clangd from PATH; distros sometimes only ship a versioned name.
fn find_clangd() -> Option<PathBuf> {
    let names = std::iter::once("clangd".to_string()).chain((14..=22).rev().map(|v| format!("clangd-{v}")));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs: Vec<PathBuf> =
        std::env::split_paths(&path).chain(EXTRA_DIRS.iter().map(PathBuf::from)).collect();
    names.into_iter().find_map(|name| {
        let file = if cfg!(windows) { format!("{name}.exe") } else { name };
        dirs.iter().map(|dir| dir.join(&file)).find(|path| path.is_file())
    })
}

/// Reads one message body. Ok(None) means the server closed its output.
fn read_message(reader: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break; // end of headers
        }
        if let Some(value) = line.strip_prefix("Content-Length:") {
            length = value.trim().parse::<usize>().ok();
        }
    }
    let length = length.ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing Content-Length"))?;
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    String::from_utf8(body).map(Some).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

fn write_message(writer: &mut impl Write, message: &str) -> io::Result<()> {
    write!(writer, "Content-Length: {}\r\n\r\n{message}", message.len())?;
    writer.flush()
}

/// Starts clangd for a project. Returns where it was found. Fails with "clangd-not-found" if
/// it isn't installed, so the editor can keep working without it.
#[tauri::command]
pub fn lsp_start(
    app: AppHandle,
    state: State<LspState>,
    root: String,
    compile_commands_dir: Option<String>,
    format_style: String,
) -> Result<String, String> {
    let clangd = find_clangd().ok_or("clangd-not-found")?;
    let mut command = crate::toolchain::background_command(&clangd);
    command.args(CLANGD_ARGS);
    if FORMAT_STYLES.contains(&format_style.as_str()) {
        command.arg(format!("--fallback-style={format_style}"));
    }
    if crate::toolchain::bundled_gcc().is_some() {
        use crate::{build::Language, toolchain::compiler_for_clangd};
        let drivers = [compiler_for_clangd(Language::C), compiler_for_clangd(Language::Cpp)];
        command.arg(format!("--query-driver={}", drivers.join(",")));
    }
    if let Some(dir) = compile_commands_dir {
        command.arg(format!("--compile-commands-dir={dir}"));
    }
    let mut child = command
        .current_dir(&root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;

    let stdin = child.stdin.take().ok_or("no stdin")?;
    let stdout = child.stdout.take().ok_or("no stdout")?;
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        while let Ok(Some(message)) = read_message(&mut reader) {
            let _ = app.emit(MESSAGE_EVENT, message);
        }
        let _ = app.emit(EXIT_EVENT, ());
    });

    // Replacing the previous server drops it, which kills it.
    *state.0.lock().map_err(|e| e.to_string())? = Some(Server { child, stdin });
    Ok(clangd.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn lsp_send(state: State<LspState>, message: String) -> Result<(), String> {
    let mut server = state.0.lock().map_err(|e| e.to_string())?;
    let server = server.as_mut().ok_or("not-running")?;
    write_message(&mut server.stdin, &message).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn lsp_stop(state: State<LspState>) {
    if let Ok(mut server) = state.0.lock() {
        *server = None;
    }
}

/// Whether clangd can be used here, without starting it.
#[tauri::command]
pub fn clangd_available() -> bool {
    find_clangd().is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use std::process::Command;

    #[test]
    fn messages_round_trip_through_the_framing() {
        let mut buffer = Vec::new();
        write_message(&mut buffer, r#"{"id":1,"text":"año"}"#).unwrap();
        write_message(&mut buffer, "{}").unwrap();

        let mut reader = Cursor::new(buffer);
        assert_eq!(read_message(&mut reader).unwrap().unwrap(), r#"{"id":1,"text":"año"}"#);
        assert_eq!(read_message(&mut reader).unwrap().unwrap(), "{}");
        assert_eq!(read_message(&mut reader).unwrap(), None);
    }

    #[test]
    fn extra_headers_are_ignored() {
        let input = "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Length: 2\r\n\r\n{}";
        assert_eq!(read_message(&mut Cursor::new(input)).unwrap().unwrap(), "{}");
    }

    /// Talks to the real clangd, if installed: it must answer `initialize`.
    #[test]
    fn clangd_answers_initialize() {
        let Some(clangd) = find_clangd() else { return };
        let mut child = Command::new(clangd)
            .args(CLANGD_ARGS)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());

        let initialize = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"processId":null,"rootUri":null,"capabilities":{}}}"#;
        write_message(&mut stdin, initialize).unwrap();
        let reply = read_message(&mut stdout).unwrap().unwrap();
        assert!(reply.contains(r#""id":1"#) && reply.contains("capabilities"), "{reply}");
        let _ = child.kill();
        let _ = child.wait();
    }
}
