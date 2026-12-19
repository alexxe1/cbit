//! Open, folder and save dialogs.
//!
//! On Linux the dialog plugin creates GTK's file chooser without a parent window. Inside Flatpak
//! the chooser comes from the desktop portal, a separate process, and without a parent the window
//! manager leaves it behind cbit. Here the chooser gets cbit's window as its parent.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use tauri::WebviewWindow;

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum PickKind {
    Open,
    Folder,
    Save,
}

#[derive(Deserialize)]
pub struct Filter {
    name: String,
    /// "*" matches any file.
    extensions: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PickOptions {
    kind: PickKind,
    #[serde(default)]
    multiple: bool,
    /// A folder to start in, or (for Save) a suggested file path.
    default_path: Option<String>,
    #[serde(default)]
    filters: Vec<Filter>,
    /// Replaces the default "Open"/"Select Folder" title, to say what the folder is for.
    title: Option<String>,
    /// The accept button's text. Only the GTK dialog lets cbit change it.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    accept_label: Option<String>,
}

/// The chosen paths; empty if the user cancelled.
#[tauri::command]
pub async fn pick_paths(window: WebviewWindow, options: PickOptions) -> Result<Vec<String>, String> {
    // The system's file dialogs browse the whole disk.
    if crate::exam::is_active() {
        return Err("exam-outside".into());
    }
    let paths = pick(window, options).await?;
    Ok(paths.into_iter().map(|path| path.to_string_lossy().into_owned()).collect())
}

/// Splits the default path into the folder to show and, for Save, the suggested file name.
fn start_location(options: &PickOptions) -> (Option<PathBuf>, Option<String>) {
    let Some(path) = options.default_path.as_deref().filter(|p| !p.is_empty()).map(Path::new) else {
        return (None, None);
    };
    if options.kind != PickKind::Save || path.is_dir() {
        return (Some(path.to_path_buf()), None);
    }
    let folder = path.parent().filter(|p| p.is_dir()).map(Path::to_path_buf);
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
    (folder, name)
}

#[cfg(target_os = "linux")]
async fn pick(window: WebviewWindow, options: PickOptions) -> Result<Vec<PathBuf>, String> {
    use gtk::prelude::*;
    use gtk::{FileChooserAction, FileChooserNative, FileFilter, ResponseType};

    let (sender, receiver) = std::sync::mpsc::channel();
    let parent_window = window.clone();
    // GTK only works on the main thread.
    window
        .run_on_main_thread(move || {
            let parent = parent_window.gtk_window().ok();
            let (action, title) = match options.kind {
                PickKind::Open => (FileChooserAction::Open, "Open"),
                PickKind::Folder => (FileChooserAction::SelectFolder, "Select Folder"),
                PickKind::Save => (FileChooserAction::Save, "Save As"),
            };
            let title = options.title.as_deref().unwrap_or(title);
            let accept = options.accept_label.as_deref();
            let dialog = FileChooserNative::new(Some(title), parent.as_ref(), action, accept, None);
            dialog.set_modal(true);
            dialog.set_select_multiple(options.multiple);
            dialog.set_do_overwrite_confirmation(true);
            let (folder, name) = start_location(&options);
            if let Some(folder) = folder {
                dialog.set_current_folder(folder);
            }
            if let Some(name) = name {
                dialog.set_current_name(&name);
            }
            for filter in &options.filters {
                let gtk_filter = FileFilter::new();
                gtk_filter.set_name(Some(&filter.name));
                for extension in &filter.extensions {
                    let pattern = if extension == "*" { "*".to_string() } else { format!("*.{extension}") };
                    gtk_filter.add_pattern(&pattern);
                }
                dialog.add_filter(gtk_filter);
            }
            let chosen = if dialog.run() == ResponseType::Accept { dialog.filenames() } else { Vec::new() };
            dialog.destroy();
            let _ = sender.send(chosen);
        })
        .map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || receiver.recv().unwrap_or_default())
        .await
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "linux"))]
async fn pick(window: WebviewWindow, options: PickOptions) -> Result<Vec<PathBuf>, String> {
    use tauri_plugin_dialog::DialogExt;

    let mut dialog = window.dialog().file().set_parent(&window);
    if let Some(title) = &options.title {
        dialog = dialog.set_title(title);
    }
    let (folder, name) = start_location(&options);
    if let Some(folder) = folder {
        dialog = dialog.set_directory(folder);
    }
    if let Some(name) = name {
        dialog = dialog.set_file_name(name);
    }
    for filter in &options.filters {
        let extensions: Vec<&str> = filter.extensions.iter().map(String::as_str).collect();
        dialog = dialog.add_filter(&filter.name, &extensions);
    }
    // The blocking calls wait for the dialog, which runs on the main thread.
    tauri::async_runtime::spawn_blocking(move || {
        let chosen: Vec<_> = match (options.kind, options.multiple) {
            (PickKind::Open, false) => dialog.blocking_pick_file().into_iter().collect(),
            (PickKind::Open, true) => dialog.blocking_pick_files().unwrap_or_default(),
            (PickKind::Folder, _) => dialog.blocking_pick_folder().into_iter().collect(),
            (PickKind::Save, _) => dialog.blocking_save_file().into_iter().collect(),
        };
        chosen.into_iter().map(|path| path.into_path().map_err(|e| e.to_string())).collect()
    })
    .await
    .map_err(|e| e.to_string())?
}
