//! The Windows installer bundles a C compiler (w64devkit) and clangd in the app's resources.
//! At startup their folders go first in PATH, so gcc, clangd and the user's programs (which
//! may need the compiler's DLLs) find them, and another gcc on the machine can't get in the way.
//! Without a bundled toolchain (Linux, `tauri dev`) the system's gcc and clangd are used.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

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

/// A language's compiler: the bundled one (gcc.exe or g++.exe), else the system's by name.
fn compiler_path(language: Language) -> PathBuf {
    match bundled_gcc() {
        Some(gcc) => gcc.with_file_name(exe(language.compiler())),
        None => PathBuf::from(language.compiler()),
    }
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
        background_command(compiler).args(args).stdin(Stdio::null()).output().ok()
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

/// Empty without a bundled compiler: clangd finds the system's headers by itself.
#[tauri::command]
pub fn clangd_fallback_flags(cpp: bool) -> Vec<String> {
    let language = if cpp { Language::Cpp } else { Language::C };
    if bundled_gcc().is_none() {
        return Vec::new();
    }
    fallback_flags_for(&compiler_path(language), language)
}

#[cfg(test)]
mod tests {
    use super::*;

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
