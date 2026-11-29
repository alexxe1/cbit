mod build;
mod diagnostics;
mod files;
pub mod runner;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            files::read_text_file,
            files::write_text_file,
            build::build_file,
            build::compiler_version,
            runner::run_program
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
