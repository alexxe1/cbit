mod build;
#[cfg(windows)]
mod conpty;
pub mod crash;
mod debugger;
mod dialogs;
mod exam;
mod diagnostics;
mod extensions;
mod files;
mod fonts;
mod import;
mod lsp;
mod project;
pub mod runner;
mod terminal;
mod toolchain;

use tauri::Manager;

/// Installed from Flathub: Flatpak handles updates, and the sandbox has no terminal emulator.
pub fn is_flatpak() -> bool {
    cfg!(target_os = "linux") && std::path::Path::new("/.flatpak-info").exists()
}

#[tauri::command]
fn flatpak() -> bool {
    is_flatpak()
}

/// The Windows .zip: no uninstaller next to cbit. The updater would install a copy elsewhere
/// instead of replacing this one.
#[tauri::command]
fn portable() -> bool {
    cfg!(windows)
        && std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|dir| !dir.join("uninstall.exe").exists()))
            .unwrap_or(false)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(lsp::LspState::default())
        .manage(debugger::DebuggerState::default())
        .manage(terminal::TerminalState::default())
        .manage(project::WatcherState::default())
        .manage(exam::ExamState::default())
        .setup(|app| {
            if let Ok(dir) = app.path().app_log_dir() {
                crash::install(dir);
            }
            if let Ok(dir) = app.path().resource_dir() {
                toolchain::use_bundled(&dir);
            }
            exam::init(app.handle());
            Ok(())
        })
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![
            dialogs::pick_paths,
            debugger::debugger_available,
            debugger::debug_start,
            debugger::debug_send,
            debugger::debug_trace,
            debugger::debug_stop,
            files::read_text_file,
            files::read_binary_file,
            files::write_text_file,
            files::create_text_file,
            files::create_directory,
            files::move_path,
            files::copy_path,
            files::existing_files,
            files::launch_paths,
            files::rename_path,
            files::delete_to_trash,
            build::build_file,
            build::compiler_version,
            build::default_standards,
            toolchain::set_compiler,
            toolchain::list_compilers,
            runner::run_program,
            runner::debug_terminal_open,
            runner::debug_terminal_finish,
            runner::debug_terminal_close,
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
            import::export_project,
            import::import_zip_project,
            import::import_codeblocks_project,
            extensions::user_extensions,
            lsp::lsp_start,
            lsp::lsp_send,
            lsp::lsp_stop,
            lsp::clangd_available,
            toolchain::clangd_fallback_flags,
            fonts::system_fonts,
            terminal::terminal_run,
            terminal::terminal_open,
            terminal::terminal_resume,
            terminal::terminal_write,
            terminal::terminal_resize,
            terminal::terminal_stop,
            crash::set_ui_language,
            exam::exam_find,
            exam::exam_for_project,
            exam::exam_load,
            exam::exam_start,
            exam::grading::grading_create,
            exam::grading::grading_open,
            exam::grading::grading_mark,
            exam::exam_quit,
            exam::exam_build,
            exam::exam_suspend,
            exam::delivery::exam_finish,
            exam::delivery::exam_create,
            flatpak,
            portable
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
