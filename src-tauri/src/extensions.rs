//! User themes and translations: JSON files in cbit's config folder, e.g.
//! ~/.config/<app id>/themes/*.json and .../languages/pt.json. The frontend validates them.

use serde::Serialize;
use std::fs;
use std::path::Path;
use tauri::Manager;

#[derive(Serialize)]
pub struct ExtensionFile {
    /// File name without .json: a theme's file name, or a language code ("pt").
    name: String,
    contents: String,
}

#[derive(Serialize)]
pub struct Extensions {
    folder: String,
    themes: Vec<ExtensionFile>,
    languages: Vec<ExtensionFile>,
}

fn read_json_files(dir: &Path) -> Vec<ExtensionFile> {
    let _ = fs::create_dir_all(dir); // so users find the folders ready to use
    let Ok(read) = fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<ExtensionFile> = read
        .filter_map(Result::ok)
        .map(|item| item.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|path| {
            let name = path.file_stem()?.to_string_lossy().into_owned();
            let contents = fs::read_to_string(&path).ok()?;
            Some(ExtensionFile { name, contents })
        })
        .collect();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    files
}

#[tauri::command]
pub fn user_extensions(app: tauri::AppHandle) -> Result<Extensions, String> {
    let folder = app.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(Extensions {
        themes: read_json_files(&folder.join("themes")),
        languages: read_json_files(&folder.join("languages")),
        folder: folder.to_string_lossy().into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_only_json_files_and_creates_the_folder() {
        let dir = std::env::temp_dir().join(format!("cbit-ext-{}", std::process::id())).join("themes");
        let _ = fs::remove_dir_all(&dir);

        assert!(read_json_files(&dir).is_empty());
        assert!(dir.is_dir());

        fs::write(dir.join("ocean.json"), "{}").unwrap();
        fs::write(dir.join("notes.txt"), "x").unwrap();
        let files = read_json_files(&dir);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "ocean");
        fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }
}
