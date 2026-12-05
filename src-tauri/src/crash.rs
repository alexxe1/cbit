//! When cbit crashes, a second copy of it shows what happened in a native window, with buttons
//! to copy the error, reopen cbit or close. The crashed process can't show anything itself: in
//! installed builds a panic ends it on the spot.
//!
//! `cbit --cbit-crash <report file> <language>`

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const CRASH_FLAG: &str = "--cbit-crash";

/// The interface language, so the crash window speaks it ("en" until the frontend says).
static LANGUAGE: Mutex<String> = Mutex::new(String::new());

#[tauri::command]
pub fn set_ui_language(language: String) {
    *LANGUAGE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = language;
}

/// Everything someone needs to tell what went wrong, as one text to paste.
fn report(info: &std::panic::PanicHookInfo) -> String {
    format!(
        "cbit {} crashed ({} {})\n{info}\n\n{}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::backtrace::Backtrace::force_capture()
    )
}

/// On a panic: appends the report to cbit.log in `log_dir` and opens the crash window.
pub fn install(log_dir: PathBuf) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let text = report(info);
        let _ = std::fs::create_dir_all(&log_dir);
        if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(log_dir.join("cbit.log")) {
            let _ = writeln!(log, "{text}\n");
        }
        let last = log_dir.join("last-crash.txt");
        if std::fs::write(&last, &text).is_ok()
            && let Ok(exe) = std::env::current_exe()
        {
            let language = LANGUAGE.lock().map(|l| l.clone()).unwrap_or_default();
            let _ = std::process::Command::new(exe).arg(CRASH_FLAG).arg(&last).arg(language).spawn();
        }
        default_hook(info);
    }));
}

struct Texts {
    title: &'static str,
    intro: &'static str,
    copied: &'static str,
    copy: &'static str,
    reopen: &'static str,
    close: &'static str,
}

fn texts(language: &str) -> Texts {
    if language == "es" {
        Texts {
            title: "cbit se cerró por un error",
            intro: "Copia el error y envíalo a quien mantiene cbit (por ejemplo, en un issue de GitHub). Lo que no guardaste puede haberse perdido.",
            copied: "Error copiado. Pégalo donde quieras antes de cerrar esta ventana.",
            copy: "Copiar error",
            reopen: "Reabrir cbit",
            close: "Cerrar",
        }
    } else {
        Texts {
            title: "cbit closed because of an error",
            intro: "Copy the error and send it to whoever maintains cbit (for example, in a GitHub issue). Unsaved changes may be lost.",
            copied: "Error copied. Paste it where you need it before closing this window.",
            copy: "Copy error",
            reopen: "Reopen cbit",
            close: "Close",
        }
    }
}

/// The first lines: the panic message and where it happened. The full backtrace goes in the copy.
fn summary(report: &str) -> String {
    report.lines().take_while(|line| !line.trim().is_empty()).take(6).collect::<Vec<_>>().join("\n")
}

/// Entry point for CRASH_FLAG. Returns the exit code.
pub fn show(args: &[String]) -> i32 {
    let [report_file, language] = args else { return 2 };
    let report = std::fs::read_to_string(Path::new(report_file)).unwrap_or_default();
    let t = texts(language);
    // Kept alive while the window is open: on Linux the clipboard belongs to whoever copied.
    let mut clipboard = arboard::Clipboard::new().ok();
    let mut note = t.intro;
    loop {
        let choice = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title(t.title)
            .set_description(format!("{note}\n\n{}", summary(&report)))
            .set_buttons(rfd::MessageButtons::YesNoCancelCustom(t.copy.into(), t.reopen.into(), t.close.into()))
            .show();
        match choice {
            rfd::MessageDialogResult::Custom(label) if label == t.copy => {
                if let Some(clipboard) = clipboard.as_mut() {
                    let _ = clipboard.set_text(&report);
                }
                note = t.copied;
            }
            rfd::MessageDialogResult::Custom(label) if label == t.reopen => {
                if let Ok(exe) = std::env::current_exe() {
                    let _ = std::process::Command::new(exe).spawn();
                }
                return 0;
            }
            _ => return 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_is_the_message_without_the_backtrace() {
        let report = "cbit 1.0.0 crashed (windows x86_64)\npanicked at src/terminal.rs:42:9:\nboom\n\n   0: std::backtrace\n   1: cbit::terminal";
        assert_eq!(summary(report), "cbit 1.0.0 crashed (windows x86_64)\npanicked at src/terminal.rs:42:9:\nboom");
    }

    #[test]
    fn texts_follow_the_language() {
        assert_eq!(texts("es").copy, "Copiar error");
        assert_eq!(texts("en").copy, "Copy error");
        assert_eq!(texts("").copy, "Copy error");
    }
}
