use crate::diagnostics::{self, Diagnostic};
use serde::Serialize;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const COMPILER: &str = "gcc";

/// Error code the frontend turns into a translated message.
const COMPILER_NOT_FOUND: &str = "compiler-not-found";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildResult {
    success: bool,
    exit_code: Option<i32>,
    command: String,
    output: String,
    executable: String,
    duration_ms: u64,
    diagnostics: Vec<Diagnostic>,
}

fn executable_path(source: &Path) -> PathBuf {
    let mut path = source.with_extension("");
    if cfg!(windows) {
        path.set_extension("exe");
    }
    path
}

fn compiler_args(source: &Path, executable: &Path) -> Vec<String> {
    vec![
        source.to_string_lossy().into_owned(),
        "-o".into(),
        executable.to_string_lossy().into_owned(),
        "-Wall".into(),
        "-g".into(),
        "-fdiagnostics-color=never".into(),
    ]
}

fn compile(source: &Path) -> Result<BuildResult, String> {
    let executable = executable_path(source);
    let args = compiler_args(source, &executable);
    let started = Instant::now();

    let dir = source.parent().unwrap_or(Path::new("."));
    let mut command = Command::new(COMPILER);
    // A localized gcc prints "aviso:" instead of "warning:", which would break parsing.
    command.args(&args).current_dir(dir).env("LC_ALL", "C");

    let output = command.output().map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => COMPILER_NOT_FOUND.to_string(),
        _ => e.to_string(),
    })?;

    // gcc writes diagnostics to stderr; stdout is normally empty.
    let mut text = String::from_utf8_lossy(&output.stderr).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stdout));

    Ok(BuildResult {
        success: output.status.success(),
        exit_code: output.status.code(),
        command: format!("{COMPILER} {}", args.join(" ")),
        executable: executable.to_string_lossy().into_owned(),
        duration_ms: started.elapsed().as_millis() as u64,
        diagnostics: diagnostics::parse(&text, dir),
        output: text,
    })
}

/// Compiles a single C file next to itself (main.c -> main / main.exe).
#[tauri::command]
pub async fn build_file(path: String) -> Result<BuildResult, String> {
    // Compiling blocks while gcc runs, so keep it off the async runtime's threads.
    tauri::async_runtime::spawn_blocking(move || compile(Path::new(&path)))
        .await
        .map_err(|e| e.to_string())?
}

/// "gcc (Ubuntu 13.3.0-6ubuntu2) 13.3.0" -> "13.3.0". None if gcc isn't installed.
#[tauri::command]
pub fn compiler_version() -> Option<String> {
    let output = Command::new(COMPILER).arg("--version").output().ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let first_line = text.lines().next()?;
    first_line.split_whitespace().last().map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbit-build-{}-{name}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn executable_is_named_after_the_source() {
        let exe = executable_path(Path::new("/tmp/tp1/main.c"));
        let expected = if cfg!(windows) { "/tmp/tp1/main.exe" } else { "/tmp/tp1/main" };
        assert_eq!(exe, PathBuf::from(expected));
    }

    #[test]
    fn valid_program_builds() {
        if compiler_version().is_none() {
            return; // gcc not installed on this machine
        }
        let dir = temp_dir("ok");
        let source = dir.join("main.c");
        fs::write(&source, "int main(void) { return 0; }\n").unwrap();

        let result = compile(&source).unwrap();

        assert!(result.success, "{}", result.output);
        assert!(Path::new(&result.executable).exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn syntax_error_fails_with_diagnostics() {
        if compiler_version().is_none() {
            return;
        }
        let dir = temp_dir("error");
        let source = dir.join("main.c");
        fs::write(&source, "int main(void) { return 0 }\n").unwrap();

        let result = compile(&source).unwrap();

        assert!(!result.success);
        assert!(result.output.contains("main.c:1:"), "{}", result.output);
        assert_eq!(result.diagnostics[0].line, 1);
        fs::remove_dir_all(dir).unwrap();
    }
}
