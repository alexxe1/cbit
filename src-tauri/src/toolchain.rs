//! The Windows installer bundles a C compiler (w64devkit) and clangd in the app's resources.
//! At startup their folders go first in PATH, so gcc, clangd and the user's programs (which
//! may need the compiler's DLLs) find them, and another gcc on the machine can't get in the way.
//! Without a bundled toolchain (Linux, `tauri dev`) the system's gcc and clangd are used.

use serde::Serialize;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Mutex, OnceLock, PoisonError};

use crate::build::Language;

/// Where the installer puts the toolchain, inside the resource folder.
const TOOLCHAIN_DIR: &str = "toolchain";

static BUNDLED_GCC: OnceLock<PathBuf> = OnceLock::new();

/// A command for a tool that runs behind the scenes (gcc, clangd). On Windows a GUI app's
/// console programs get a console window of their own unless told not to; clangd's stayed open
/// and closing it by accident stopped clangd.
pub fn background_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = Command::new(program);
        command.creation_flags(CREATE_NO_WINDOW);
        command
    }
    #[cfg(not(windows))]
    Command::new(program)
}

fn exe(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_string() }
}

pub fn use_bundled(resource_dir: &Path) {
    let root = resource_dir.join(TOOLCHAIN_DIR);
    let bins: Vec<PathBuf> = ["w64devkit", "clangd"]
        .iter()
        .map(|tool| root.join(tool).join("bin"))
        .filter(|dir| dir.is_dir())
        .collect();
    let gcc = root.join("w64devkit").join("bin").join(exe("gcc"));
    if gcc.is_file() {
        let _ = BUNDLED_GCC.set(gcc);
    }
    if bins.is_empty() {
        return;
    }
    let current = std::env::var_os("PATH").unwrap_or_default();
    let Ok(path) = std::env::join_paths(bins.into_iter().chain(std::env::split_paths(&current))) else {
        return;
    };
    // SAFETY: called once, during setup, before cbit starts any process. Only installed
    // builds get here, and Windows synchronizes access to the environment block.
    unsafe { std::env::set_var("PATH", path) };
}

pub fn bundled_gcc() -> Option<&'static Path> {
    BUNDLED_GCC.get().map(PathBuf::as_path)
}

/// The compilers the user picked in Preferences; None is "automatic": the bundled one or the
/// system's gcc.
static CHOSEN: Mutex<Option<(PathBuf, PathBuf)>> = Mutex::new(None);

fn chosen() -> Option<(PathBuf, PathBuf)> {
    CHOSEN.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// g++ for gcc, clang++ for clang, keeping a version suffix: gcc-13 -> g++-13.
fn cpp_partner(c_compiler: &Path) -> PathBuf {
    let stem = c_compiler.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let partner = if let Some(rest) = stem.strip_prefix("gcc") {
        format!("g++{rest}")
    } else if let Some(rest) = stem.strip_prefix("clang") {
        format!("clang++{rest}")
    } else if let Some(prefix) = stem.strip_suffix("-gcc") {
        format!("{prefix}-g++")
    } else {
        stem
    };
    c_compiler.with_file_name(exe(&partner))
}

/// `path` is the C compiler ("" for automatic). A path that isn't a file (the compiler was
/// uninstalled) also means automatic, so a stale preference can't break building.
#[tauri::command]
pub fn set_compiler(path: String) {
    let c = PathBuf::from(&path);
    let choice = (!path.is_empty() && c.is_file()).then(|| (cpp_partner(&c), c)).map(|(cpp, c)| (c, cpp));
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = choice;
}

/// A language's compiler: the chosen one, else the bundled one (gcc.exe or g++.exe), else the
/// system's by name.
pub fn compiler_path(language: Language) -> PathBuf {
    if let Some((c, cpp)) = chosen() {
        return if language == Language::Cpp { cpp } else { c };
    }
    match bundled_gcc() {
        Some(gcc) => gcc.with_file_name(exe(language.compiler())),
        None => PathBuf::from(language.compiler()),
    }
}

/// PATH with the chosen compiler's folder first, for what it builds and runs: a MinGW compiler
/// from somewhere else needs its DLLs, and the programs it builds need them too.
pub fn path_with_chosen() -> Option<OsString> {
    let (c, _) = chosen()?;
    let current = std::env::var_os("PATH").unwrap_or_default();
    std::env::join_paths(std::iter::once(c.parent()?.to_path_buf()).chain(std::env::split_paths(&current))).ok()
}

/// gdb: next to the chosen compiler (MinGW ships them together), else from PATH, where the
/// bundled toolchain goes first. None if there isn't one (macOS has no gdb).
pub fn debugger_path() -> Option<PathBuf> {
    if let Some((c, _)) = chosen() {
        let next_to = c.with_file_name(exe("gdb"));
        if next_to.is_file() {
            return Some(next_to);
        }
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path).map(|dir| dir.join(exe("gdb"))).find(|gdb| gdb.is_file())
}

/// A command that runs a language's compiler.
pub fn compiler_command(language: Language) -> Command {
    let mut command = background_command(compiler_path(language));
    if let Some(path) = path_with_chosen() {
        command.env("PATH", path);
    }
    command
}

/// The compiler as compile_commands.json names it. clangd runs it (--query-driver) to learn
/// where its headers are, so the bundled one needs its full path. Forward slashes, so it
/// matches the --query-driver glob exactly; Windows accepts them.
pub fn compiler_for_clangd(language: Language) -> String {
    compiler_path(language).to_string_lossy().replace('\\', "/")
}

/// gcc's system include folders, from the list `gcc -v` prints while preprocessing.
fn parse_include_dirs(verbose: &str) -> Vec<String> {
    verbose
        .lines()
        .skip_while(|line| !line.starts_with("#include <...>"))
        .skip(1)
        .take_while(|line| !line.starts_with("End of search list"))
        .map(|line| line.trim().to_string())
        .collect()
}

/// Flags clangd needs for files without compile commands (single files, new headers) to find
/// the bundled MinGW's headers; it would look for Visual Studio's otherwise. C++ adds its own
/// standard library headers to the list.
fn fallback_flags_for(compiler: &Path, language: Language) -> Vec<String> {
    let run = |args: &[&str]| -> Option<std::process::Output> {
        let mut command = background_command(compiler);
        if let Some(path) = path_with_chosen() {
            command.env("PATH", path);
        }
        command.args(args).stdin(Stdio::null()).output().ok()
    };
    let source_type = if language == Language::Cpp { "-xc++" } else { "-xc" };
    let Some(target) = run(&["-dumpmachine"]) else { return Vec::new() };
    let Some(verbose) = run(&[source_type, "-E", "-v", "-"]) else { return Vec::new() };
    let mut flags = vec![format!("--target={}", String::from_utf8_lossy(&target.stdout).trim())];
    for dir in parse_include_dirs(&String::from_utf8_lossy(&verbose.stderr)) {
        flags.push("-isystem".into());
        flags.push(dir);
    }
    flags
}

/// Empty with the system's own compiler: clangd finds its headers by itself. Off the main
/// thread, since it runs the compiler twice.
#[tauri::command]
pub async fn clangd_fallback_flags(cpp: bool) -> Vec<String> {
    let language = if cpp { Language::Cpp } else { Language::C };
    if bundled_gcc().is_none() && chosen().is_none() {
        return Vec::new();
    }
    tauri::async_runtime::spawn_blocking(move || fallback_flags_for(&compiler_path(language), language))
        .await
        .unwrap_or_default()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompilerInfo {
    /// The C compiler; its C++ partner is next to it.
    path: String,
    /// "gcc 13.3.0".
    name: String,
    /// What cbit uses when nothing is chosen.
    automatic: bool,
}

/// Where compilers usually are on Windows when they aren't in PATH.
fn known_folders() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for drive in ["C:", "D:"] {
            for suffix in [
                "msys64/ucrt64/bin",
                "msys64/mingw64/bin",
                "msys64/clang64/bin",
                "MinGW/bin",
                "mingw64/bin",
                "w64devkit/bin",
                "Program Files/CodeBlocks/MinGW/bin",
                "Program Files (x86)/CodeBlocks/MinGW/bin",
                "Program Files/LLVM/bin",
            ] {
                folders.push(PathBuf::from(format!("{drive}/{suffix}")));
            }
        }
    } else if cfg!(target_os = "macos") {
        folders.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    folders
}

/// "gcc", "gcc-13", "clang", "clang-18": the names a C compiler goes by.
fn is_c_compiler_name(name: &str) -> bool {
    let name = name.strip_suffix(".exe").unwrap_or(name);
    let rest = name.strip_prefix("gcc").or_else(|| name.strip_prefix("clang"));
    rest.is_some_and(|rest| rest.is_empty() || rest.strip_prefix('-').is_some_and(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit())))
}

/// The C compilers in the folders PATH lists and the usual install folders, plain names first
/// ("gcc" before "gcc-13", which is often the same file).
fn compiler_candidates() -> Vec<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut found: Vec<PathBuf> = Vec::new();
    for dir in std::env::split_paths(&path).chain(known_folders()) {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        let mut names: Vec<PathBuf> = entries
            .flatten()
            .filter(|e| is_c_compiler_name(&e.file_name().to_string_lossy()) && e.path().is_file())
            .map(|e| e.path())
            .collect();
        names.sort_by_key(|p| (p.file_stem().map(|s| s.len()), p.clone()));
        found.extend(names);
    }
    found
}

fn version_of(compiler: &Path) -> Option<String> {
    let mut command = background_command(compiler);
    if let Some(dir) = compiler.parent() {
        let current = std::env::var_os("PATH").unwrap_or_default();
        if let Ok(path) = std::env::join_paths(std::iter::once(dir.to_path_buf()).chain(std::env::split_paths(&current))) {
            command.env("PATH", path);
        }
    }
    let output = command.arg("--version").stdin(Stdio::null()).output().ok()?;
    if !output.status.success() {
        return None;
    }
    crate::build::compiler_name(String::from_utf8_lossy(&output.stdout).lines().next()?)
}

/// Every compiler cbit can find, the automatic one included (it's marked).
#[tauri::command]
pub async fn list_compilers() -> Vec<CompilerInfo> {
    let automatic = compiler_candidates_automatic();
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut compilers = Vec::new();
    let candidates = bundled_gcc().map(Path::to_path_buf).into_iter().chain(compiler_candidates());
    for path in candidates {
        let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let Some(name) = version_of(&path) else { continue };
        let is_automatic = automatic.as_ref().is_some_and(|auto| auto == &path);
        compilers.push(CompilerInfo { path: path.to_string_lossy().into_owned(), name, automatic: is_automatic });
    }
    compilers
}

/// The compiler used when nothing is chosen: the bundled gcc, else the first gcc in PATH.
fn compiler_candidates_automatic() -> Option<PathBuf> {
    if let Some(gcc) = bundled_gcc() {
        return Some(gcc.to_path_buf());
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|dir| dir.join(exe("gcc"))).find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiler_names_are_recognized() {
        for name in ["gcc", "gcc-13", "clang", "clang-18", "gcc.exe"] {
            assert!(is_c_compiler_name(name), "{name}");
        }
        for name in ["g++", "gcc-ar", "gcc-13-x", "gccgo", "clang++", "clang-format", "cc"] {
            assert!(!is_c_compiler_name(name), "{name}");
        }
    }

    #[test]
    fn the_cpp_compiler_sits_next_to_the_c_one() {
        let partner = |name: &str| cpp_partner(Path::new("/usr/bin").join(name).as_path());
        assert_eq!(partner("gcc"), Path::new("/usr/bin").join(exe("g++")));
        assert_eq!(partner("gcc-13"), Path::new("/usr/bin").join(exe("g++-13")));
        assert_eq!(partner("clang-18"), Path::new("/usr/bin").join(exe("clang++-18")));
        assert_eq!(partner("x86_64-w64-mingw32-gcc"), Path::new("/usr/bin").join(exe("x86_64-w64-mingw32-g++")));
    }

    #[test]
    fn a_chosen_compiler_is_used_until_it_is_cleared() {
        // The one test that touches the global choice.
        let Some(gcc) = compiler_candidates().into_iter().next() else { return };
        set_compiler(gcc.to_string_lossy().into_owned());
        assert_eq!(compiler_path(Language::C), gcc);
        assert_eq!(compiler_path(Language::Cpp), cpp_partner(&gcc));
        set_compiler("/no/such/compiler".into());
        assert_eq!(compiler_path(Language::C), PathBuf::from("gcc"));
        set_compiler(String::new());
    }

    #[test]
    fn installed_compilers_are_listed_with_a_version() {
        let compilers = tauri::async_runtime::block_on(list_compilers());
        for compiler in &compilers {
            assert!(compiler.name.contains(char::is_numeric), "{}", compiler.name);
        }
        if !compilers.is_empty() {
            assert!(compilers.iter().filter(|c| c.automatic).count() <= 1);
        }
    }

    #[test]
    fn include_dirs_are_read_from_gccs_search_list() {
        let verbose = "ignoring nonexistent directory \"/x\"\n\
            #include \"...\" search starts here:\n\
            #include <...> search starts here:\n \
            C:/w64devkit/lib/gcc/x86_64-w64-mingw32/15.2.0/include\n \
            C:/w64devkit/x86_64-w64-mingw32/include\n\
            End of search list.\n";
        assert_eq!(
            parse_include_dirs(verbose),
            ["C:/w64devkit/lib/gcc/x86_64-w64-mingw32/15.2.0/include", "C:/w64devkit/x86_64-w64-mingw32/include"]
        );
    }

    #[test]
    fn fallback_flags_come_from_a_real_gcc() {
        let Ok(output) = Command::new("which").arg("gcc").output() else { return };
        let gcc = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if gcc.is_empty() {
            return;
        }
        let flags = fallback_flags_for(Path::new(&gcc), Language::C);
        assert!(flags[0].starts_with("--target="), "{flags:?}");
        assert!(flags.iter().any(|f| f == "-isystem"), "{flags:?}");
    }
}
