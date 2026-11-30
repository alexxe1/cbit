use std::fs;
use std::io::Write;
use std::path::Path;

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|_| format!("{path} is not a UTF-8 text file"))
}

#[tauri::command]
pub fn write_text_file(path: String, contents: String) -> Result<(), String> {
    fs::write(&path, contents).map_err(|e| e.to_string())
}

fn already_exists_or(e: std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::AlreadyExists => "already-exists".to_string(),
        _ => e.to_string(),
    }
}

/// "lista.h" -> "LISTA_H". Identifiers can't start with a digit, hence the prefix.
fn include_guard(file_name: &str) -> String {
    let guard: String = file_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();
    if guard.starts_with(|c: char| c.is_ascii_digit()) {
        format!("H_{guard}")
    } else {
        guard
    }
}

/// Headers start with an include guard (#ifndef is standard C, unlike #pragma once).
fn initial_contents(path: &Path) -> String {
    let is_header = path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("h"));
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_default();
    if !is_header {
        return String::new();
    }
    let guard = include_guard(&name);
    format!("#ifndef {guard}\n#define {guard}\n\n\n\n#endif /* {guard} */\n")
}

/// Creates a file (fails with "already-exists" instead of overwriting).
#[tauri::command]
pub fn create_text_file(path: String) -> Result<(), String> {
    let path = Path::new(&path);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(already_exists_or)?;
    file.write_all(initial_contents(path).as_bytes())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_directory(path: String) -> Result<(), String> {
    fs::create_dir(&path).map_err(already_exists_or)
}

/// Moves or renames without overwriting. Returns the new path.
fn move_to(from: &Path, to: &Path) -> Result<String, String> {
    if to.exists() {
        return Err("already-exists".into());
    }
    if to.starts_with(from) {
        return Err("into-itself".into()); // a folder can't go inside itself
    }
    fs::rename(from, to).map_err(|e| e.to_string())?;
    Ok(to.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn move_path(path: String, into_dir: String) -> Result<String, String> {
    let from = Path::new(&path);
    let name = from.file_name().ok_or("invalid-path")?;
    move_to(from, &Path::new(&into_dir).join(name))
}

#[tauri::command]
pub fn rename_path(path: String, new_name: String) -> Result<String, String> {
    if new_name.trim().is_empty() || new_name.contains(['/', '\\']) {
        return Err("invalid-name".into());
    }
    let from = Path::new(&path);
    move_to(from, &from.with_file_name(new_name.trim()))
}

/// Sends a file or folder to the system trash, so a mistake can be undone.
#[tauri::command]
pub fn delete_to_trash(path: String) -> Result<(), String> {
    trash::delete(&path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_path(name: &str) -> String {
        let mut path: PathBuf = std::env::temp_dir();
        path.push(format!("cbit-test-{}-{name}", std::process::id()));
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn write_then_read_returns_same_contents() {
        let path = temp_path("roundtrip.c");
        let contents = "int main(void) {\n    // ñandú\n    return 0;\n}\n".to_string();

        write_text_file(path.clone(), contents.clone()).unwrap();
        assert_eq!(read_text_file(path.clone()).unwrap(), contents);

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn headers_get_an_include_guard() {
        assert_eq!(include_guard("lista.h"), "LISTA_H");
        assert_eq!(include_guard("mi-lista.h"), "MI_LISTA_H");
        assert_eq!(include_guard("2d.h"), "H_2D_H");

        let header = initial_contents(Path::new("/tp/lista.h"));
        assert!(header.starts_with("#ifndef LISTA_H\n#define LISTA_H\n"));
        assert!(header.ends_with("#endif /* LISTA_H */\n"));
        assert_eq!(initial_contents(Path::new("/tp/main.c")), "");
    }

    #[test]
    fn create_directory_does_not_overwrite() {
        let path = temp_path("dir");
        create_directory(path.clone()).unwrap();
        assert_eq!(
            create_directory(path.clone()).unwrap_err(),
            "already-exists"
        );
        fs::remove_dir(path).unwrap();
    }

    #[test]
    fn move_and_rename() {
        let dir = PathBuf::from(temp_path("moves"));
        fs::create_dir_all(dir.join("lib")).unwrap();
        fs::write(dir.join("pila.c"), "x").unwrap();

        let moved = move_path(
            dir.join("pila.c").to_string_lossy().into(),
            dir.join("lib").to_string_lossy().into(),
        )
        .unwrap();
        assert_eq!(PathBuf::from(&moved), dir.join("lib/pila.c"));

        let renamed = rename_path(moved, "stack.c".into()).unwrap();
        assert_eq!(PathBuf::from(&renamed), dir.join("lib/stack.c"));
        assert_eq!(fs::read_to_string(&renamed).unwrap(), "x");

        fs::write(dir.join("lib/other.c"), "").unwrap();
        assert_eq!(
            rename_path(renamed.clone(), "other.c".into()).unwrap_err(),
            "already-exists"
        );
        assert_eq!(
            rename_path(renamed, "a/b.c".into()).unwrap_err(),
            "invalid-name"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_folder_cannot_move_into_itself() {
        let dir = PathBuf::from(temp_path("itself"));
        fs::create_dir_all(dir.join("lib/sub")).unwrap();
        let error = move_path(
            dir.join("lib").to_string_lossy().into(),
            dir.join("lib/sub").to_string_lossy().into(),
        );
        assert_eq!(error.unwrap_err(), "into-itself");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn create_does_not_overwrite() {
        let path = temp_path("create.c");
        create_text_file(path.clone()).unwrap();
        write_text_file(path.clone(), "int x;".into()).unwrap();

        assert_eq!(
            create_text_file(path.clone()).unwrap_err(),
            "already-exists"
        );
        assert_eq!(read_text_file(path.clone()).unwrap(), "int x;");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn reading_a_missing_file_is_an_error() {
        assert!(read_text_file(temp_path("missing.c")).is_err());
    }

    #[test]
    fn reading_non_utf8_is_an_error() {
        let path = temp_path("latin1.c");
        fs::write(&path, [0x2f, 0x2f, 0x20, 0xf1]).unwrap(); // "// ñ" in Latin-1

        let error = read_text_file(path.clone()).unwrap_err();
        assert!(error.contains("UTF-8"));

        fs::remove_file(path).unwrap();
    }
}
