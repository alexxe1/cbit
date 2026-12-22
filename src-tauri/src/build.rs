use crate::diagnostics::{self, Diagnostic};
use serde::Serialize;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

const COMPILER: &str = "gcc";

/// The language of a source file decides the compiler: gcc for C, g++ for C++.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    C,
    Cpp,
}

impl Language {
    /// By extension; None for files that aren't C or C++ sources (headers included).
    pub fn of(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_string_lossy().to_lowercase();
        match extension.as_str() {
            "c" => Some(Self::C),
            "cpp" | "cc" | "cxx" | "c++" => Some(Self::Cpp),
            _ => None,
        }
    }

    pub fn compiler(self) -> &'static str {
        match self {
            Self::C => COMPILER,
            Self::Cpp => "g++",
        }
    }

    /// A project's flags hold the standard of each language (-std=c11, -std=c++17); each
    /// compiler only gets its own, since gcc warns about the other one.
    pub fn own_flags(self, flags: &[String]) -> Vec<String> {
        flags
            .iter()
            .filter(|flag| match flag.strip_prefix("-std=") {
                Some(standard) => standard.contains("++") == (self == Self::Cpp),
                None => true,
            })
            .cloned()
            .collect()
    }
}

/// Error code the frontend turns into a translated message.
const COMPILER_NOT_FOUND: &str = "compiler-not-found";

pub fn default_flags() -> Vec<String> {
    vec!["-Wall".into(), "-g".into()]
}

/// The -std flag for a C standard chosen in Preferences; None for "" (the compiler's own).
pub fn c_standard_flag(standard: &str) -> Option<String> {
    ["c89", "c99", "c11", "c17", "c23"].contains(&standard).then(|| format!("-std={standard}"))
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildResult {
    pub success: bool,
    exit_code: Option<i32>,
    /// One line per gcc run.
    pub(crate) command: String,
    pub output: String,
    pub executable: String,
    duration_ms: u64,
    pub diagnostics: Vec<Diagnostic>,
    /// Nothing needed compiling.
    pub up_to_date: bool,
}

/// One gcc invocation: a compile step or the final link.
pub struct GccRun {
    pub success: bool,
    exit_code: Option<i32>,
    command: String,
    pub output: String,
}

impl BuildResult {
    /// Combines the gcc runs of a build. `earlier_output` is what gcc said about files that
    /// didn't need recompiling, so their warnings don't vanish. Relative paths in diagnostics
    /// are resolved against `dir`.
    pub fn from_runs(
        runs: Vec<GccRun>,
        earlier_output: String,
        dir: &Path,
        executable: PathBuf,
        started: Instant,
    ) -> Self {
        let output = earlier_output + &runs.iter().map(|run| run.output.as_str()).collect::<String>();
        BuildResult {
            success: runs.iter().all(|run| run.success),
            exit_code: runs.iter().find(|run| !run.success).map_or(Some(0), |run| run.exit_code),
            command: runs.iter().map(|run| run.command.as_str()).collect::<Vec<_>>().join("\n"),
            diagnostics: diagnostics::parse(&output, dir),
            output,
            executable: executable.to_string_lossy().into_owned(),
            duration_ms: started.elapsed().as_millis() as u64,
            up_to_date: runs.is_empty(),
        }
    }
}

pub fn with_exe_extension(path: PathBuf) -> PathBuf {
    if cfg!(windows) {
        path.with_extension("exe")
    } else {
        path
    }
}

/// Runs gcc (or g++, for C++) inside `dir`.
pub fn gcc(dir: &Path, language: Language, args: &[String]) -> Result<GccRun, String> {
    let mut command = crate::toolchain::compiler_command(language);
    // A localized gcc prints "aviso:" instead of "warning:", which would break parsing.
    command.args(args).current_dir(dir).env("LC_ALL", "C");

    let output = command.output().map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => COMPILER_NOT_FOUND.to_string(),
        _ => e.to_string(),
    })?;

    // gcc writes diagnostics to stderr; stdout is normally empty.
    let mut text = String::from_utf8_lossy(&output.stderr).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stdout));

    Ok(GccRun {
        success: output.status.success(),
        exit_code: output.status.code(),
        command: format!("{} {}", language.compiler(), args.join(" ")),
        output: text,
    })
}

/// Compiles a single C or C++ file next to itself (main.c -> main / main.exe).
fn compile_file(source: &Path, c_standard: &str) -> Result<BuildResult, String> {
    let language = Language::of(source).ok_or("not-a-source")?;
    let executable = with_exe_extension(source.with_extension(""));
    let mut args = vec![
        source.to_string_lossy().into_owned(),
        "-o".into(),
        executable.to_string_lossy().into_owned(),
    ];
    args.extend(default_flags());
    if language == Language::C {
        args.extend(c_standard_flag(c_standard));
    }
    args.push("-fdiagnostics-color=never".into());
    args.push("-lm".into()); // math.h works without extra setup

    let started = Instant::now();
    let dir = source.parent().unwrap_or(Path::new("."));
    let run = gcc(dir, language, &args)?;
    Ok(BuildResult::from_runs(vec![run], String::new(), dir, executable, started))
}

#[tauri::command]
pub async fn build_file(path: String, c_standard: String) -> Result<BuildResult, String> {
    // Compiling blocks while gcc runs, so keep it off the async runtime's threads.
    tauri::async_runtime::spawn_blocking(move || compile_file(Path::new(&path), &c_standard))
        .await
        .map_err(|e| e.to_string())?
}

/// "gcc (Ubuntu 13.3.0-6ubuntu2) 13.3.0" -> "gcc 13.3.0". On macOS `gcc` is Apple's clang:
/// "Apple clang version 17.0.0 (clang-1700.0.13.5)" -> "clang 17.0.0".
pub fn compiler_name(first_line: &str) -> Option<String> {
    let words: Vec<&str> = first_line.split_whitespace().collect();
    match words.iter().position(|word| *word == "version") {
        Some(i) if first_line.contains("clang") => words.get(i + 1).map(|v| format!("clang {v}")),
        _ => words.last().map(|v| format!("gcc {v}")),
    }
}

/// None if there's no compiler (on macOS, also when the command line tools aren't installed).
/// Off the main thread: starting gcc takes a while on Windows, and the window would freeze.
#[tauri::command]
pub async fn compiler_version() -> Option<String> {
    tauri::async_runtime::spawn_blocking(installed_compiler_version).await.ok().flatten()
}

fn installed_compiler_version() -> Option<String> {
    let output = crate::toolchain::compiler_command(Language::C).arg("--version").output().ok()?;
    if !output.status.success() {
        return None;
    }
    compiler_name(String::from_utf8_lossy(&output.stdout).lines().next()?)
}

/// What each compiler does when no `-std` is given, e.g. "C17" and "C++17".
#[derive(Serialize)]
pub struct DefaultStandards {
    c: Option<String>,
    cpp: Option<String>,
}

fn default_standard(language: Language) -> Option<String> {
    let (lang_flag, macro_name) = match language {
        Language::C => ("c", "__STDC_VERSION__"),
        Language::Cpp => ("c++", "__cplusplus"),
    };
    let output = crate::toolchain::compiler_command(language)
        .args(["-dM", "-E", "-x", lang_flag, "-"])
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    let value = String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix(&format!("#define {macro_name} ")))?
        .trim_end_matches('L')
        .to_string();
    standard_name(language, &value)
}

fn standard_name(language: Language, macro_value: &str) -> Option<String> {
    let name = match (language, macro_value) {
        (Language::C, "199409") => "C94",
        (Language::C, "199901") => "C99",
        (Language::C, "201112") => "C11",
        (Language::C, "201710") => "C17",
        (Language::C, "202311") => "C23",
        (Language::Cpp, "199711") => "C++98",
        (Language::Cpp, "201103") => "C++11",
        (Language::Cpp, "201402") => "C++14",
        (Language::Cpp, "201703") => "C++17",
        (Language::Cpp, "202002") => "C++20",
        (Language::Cpp, "202302") => "C++23",
        _ => return None,
    };
    Some(name.to_string())
}

/// Async: it starts two compilers, which must not block the window.
#[tauri::command]
pub async fn default_standards() -> DefaultStandards {
    DefaultStandards { c: default_standard(Language::C), cpp: default_standard(Language::Cpp) }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    fn standards_are_named_from_the_compiler_macros() {
        assert_eq!(standard_name(Language::C, "201710").unwrap(), "C17");
        assert_eq!(standard_name(Language::Cpp, "201703").unwrap(), "C++17");
        assert_eq!(standard_name(Language::C, "1"), None);
    }

    #[test]
    fn the_default_standard_is_detected() {
        if has_gcc() {
            assert!(default_standard(Language::C).is_some());
        }
    }

    #[test]
    fn compiler_names_for_gcc_and_apple_clang() {
        assert_eq!(compiler_name("gcc (Ubuntu 13.3.0-6ubuntu2) 13.3.0").unwrap(), "gcc 13.3.0");
        assert_eq!(compiler_name("gcc.exe (GCC) 16.2.0").unwrap(), "gcc 16.2.0");
        assert_eq!(
            compiler_name("Apple clang version 17.0.0 (clang-1700.0.13.5)").unwrap(),
            "clang 17.0.0"
        );
    }
    use std::fs;

    pub fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbit-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    pub fn has_gcc() -> bool {
        installed_compiler_version().is_some()
    }

    pub fn has_gxx() -> bool {
        crate::toolchain::background_command("g++").arg("--version").output().is_ok_and(|o| o.status.success())
    }

    #[test]
    fn language_comes_from_the_extension() {
        assert_eq!(Language::of(Path::new("main.c")), Some(Language::C));
        assert_eq!(Language::of(Path::new("Main.CPP")), Some(Language::Cpp));
        assert_eq!(Language::of(Path::new("lista.cc")), Some(Language::Cpp));
        assert_eq!(Language::of(Path::new("lista.h")), None);
        assert_eq!(Language::of(Path::new("notas.txt")), None);
    }

    #[test]
    fn each_language_keeps_only_its_own_standard() {
        let flags: Vec<String> = ["-Wall", "-std=c11", "-std=c++17", "-g"].map(String::from).to_vec();
        assert_eq!(Language::C.own_flags(&flags), ["-Wall", "-std=c11", "-g"]);
        assert_eq!(Language::Cpp.own_flags(&flags), ["-Wall", "-std=c++17", "-g"]);
    }

    #[test]
    fn a_single_cpp_file_builds_with_gxx() {
        if !has_gxx() {
            return;
        }
        let dir = temp_dir("single-cpp");
        let source = dir.join("hola.cpp");
        fs::write(&source, "#include <iostream>\nint main() { std::cout << \"hola\" << std::endl; }\n").unwrap();
        let result = compile_file(&source, "").unwrap();
        assert!(result.success, "{}", result.output);
        assert!(result.command.starts_with("g++ "), "{}", result.command);
        assert!(Path::new(&result.executable).is_file());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn executable_is_named_after_the_source() {
        let exe = with_exe_extension(PathBuf::from("/tmp/tp1/main"));
        let expected = if cfg!(windows) {
            "/tmp/tp1/main.exe"
        } else {
            "/tmp/tp1/main"
        };
        assert_eq!(exe, PathBuf::from(expected));
    }

    #[test]
    fn valid_program_builds() {
        if !has_gcc() {
            return;
        }
        let dir = temp_dir("ok");
        let source = dir.join("main.c");
        fs::write(
            &source,
            "#include <math.h>\nint main(void) { return (int)sqrt(4.0) - 2; }\n",
        )
        .unwrap();

        let result = compile_file(&source, "").unwrap();

        assert!(result.success, "{}", result.output);
        assert!(Path::new(&result.executable).exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn syntax_error_fails_with_diagnostics() {
        if !has_gcc() {
            return;
        }
        let dir = temp_dir("error");
        let source = dir.join("main.c");
        fs::write(&source, "int main(void) { return 0 }\n").unwrap();

        let result = compile_file(&source, "").unwrap();

        assert!(!result.success);
        assert!(result.output.contains("main.c:1:"), "{}", result.output);
        assert_eq!(result.diagnostics[0].line, 1);
        fs::remove_dir_all(dir).unwrap();
    }
}
