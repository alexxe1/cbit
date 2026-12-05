mod build;
mod diagnostics;
mod extensions;
mod files;
mod fonts;
mod lsp;
mod project;
pub mod runner;
mod terminal;
mod toolchain;

use std::io::Write;
use std::path::PathBuf;
use tauri::Manager;

/// Appends crashes to cbit.log in the app's log folder, so a tester can send the exact error
/// (Windows: %LOCALAPPDATA%\com.alexe1.cbit\logs).
fn log_panics(dir: PathBuf) {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |time| time.as_secs());
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("cbit.log")) {
            let backtrace = std::backtrace::Backtrace::force_capture();
            let _ = writeln!(log, "[{seconds}] cbit {}: {info}\n{backtrace}\n", env!("CARGO_PKG_VERSION"));
        }
        default_hook(info);
    }));
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(lsp::LspState::default())
        .manage(terminal::TerminalState::default())
        .manage(project::WatcherState::default())
        .setup(|app| {
            if let Ok(dir) = app.path().app_log_dir() {
                log_panics(dir);
            }
            if let Ok(dir) = app.path().resource_dir() {
                toolchain::use_bundled(&dir);
            }
            Ok(())
        })
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![
            files::read_text_file,
            files::write_text_file,
            files::create_text_file,
            files::create_directory,
            files::move_path,
            files::copy_path,
            files::existing_files,
            files::rename_path,
            files::delete_to_trash,
            build::build_file,
            build::compiler_version,
            runner::run_program,
            runner::is_program_running,
            runner::stop_program,
            project::create_project,
            project::open_project,
            project::list_project_files,
            project::build_project,
            project::compile_commands,
            project::watch_project,
            project::unwatch_project,
            project::compilation_database_changes,
            project::read_project_settings,
            project::write_project_settings,
            extensions::user_extensions,
            lsp::lsp_start,
            lsp::lsp_send,
            lsp::lsp_stop,
            lsp::clangd_available,
            toolchain::clangd_fallback_flags,
            fonts::system_fonts,
            terminal::terminal_run,
            terminal::terminal_write,
            terminal::terminal_resize,
            terminal::terminal_stop
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
