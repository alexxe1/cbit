use encoding_rs::WINDOWS_1252;
use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::Path;

const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

/// A text file as the editor sees it: always "\n" line endings and UTF-8 in memory, plus what's
/// needed to save it back the way it was.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextFile {
    contents: String,
    /// "utf-8", "utf-8-bom" or "windows-1252" (files written by Code::Blocks on Windows).
    encoding: String,
    /// Windows line endings (\r\n).
    crlf: bool,
}

fn decode(bytes: Vec<u8>) -> TextFile {
    let (text, encoding) = if let Some(rest) = bytes.strip_prefix(UTF8_BOM) {
        (String::from_utf8_lossy(rest).into_owned(), "utf-8-bom")
    } else {
        match String::from_utf8(bytes) {
            Ok(text) => (text, "utf-8"),
            // Not UTF-8: almost always Windows-1252, which can decode any byte.
            Err(error) => {
                let bytes = error.into_bytes();
                let (text, _) = WINDOWS_1252.decode_without_bom_handling(&bytes);
                (text.into_owned(), "windows-1252")
            }
        }
    };
    TextFile {
        crlf: text.contains("\r\n"),
        contents: text.replace("\r\n", "\n"),
        encoding: encoding.into(),
    }
}

/// Returns the bytes to write and the encoding actually used: text that Windows-1252 can't
/// represent (an emoji, say) is saved as UTF-8 rather than losing characters.
fn encode(contents: &str, encoding: &str, crlf: bool) -> (Vec<u8>, &'static str) {
    let text = if crlf { contents.replace('\n', "\r\n") } else { contents.to_string() };
    match encoding {
        "windows-1252" => {
            let (bytes, _, lossy) = WINDOWS_1252.encode(&text);
            if lossy {
                (text.into_bytes(), "utf-8")
            } else {
                (bytes.into_owned(), "windows-1252")
            }
        }
        "utf-8-bom" => ([UTF8_BOM, text.as_bytes()].concat(), "utf-8-bom"),
        _ => (text.into_bytes(), "utf-8"),
    }
}

#[tauri::command]
pub fn read_text_file(path: String) -> Result<TextFile, String> {
    crate::exam::check_path(std::path::Path::new(&path))?;
    fs::read(&path).map(decode).map_err(|e| e.to_string())
}

/// PDFs and images can be large; past this they open outside cbit.
const MAX_VIEWED_FILE: u64 = 200 * 1024 * 1024;

/// The raw bytes of a PDF or an image, for the viewer.
#[tauri::command]
pub async fn read_binary_file(path: String) -> Result<tauri::ipc::Response, String> {
    crate::exam::check_path(std::path::Path::new(&path))?;
    if fs::metadata(&path).map_err(|e| e.to_string())?.len() > MAX_VIEWED_FILE {
        return Err("file-too-large".into());
    }
    fs::read(&path).map(tauri::ipc::Response::new).map_err(|e| e.to_string())
}

/// Returns the encoding the file was saved with.
#[tauri::command]
pub fn write_text_file(
    path: String,
    contents: String,
    encoding: String,
    crlf: bool,
) -> Result<String, String> {
    crate::exam::check_path(std::path::Path::new(&path))?;
    let (bytes, used) = encode(&contents, &encoding, crlf);
    fs::write(&path, bytes).map_err(|e| e.to_string())?;
    crate::exam::files_changed();
    Ok(used.into())
}

/// Exam mode keeps the hashes of the project's files up to date after each change cbit makes.
fn noted<T>(result: Result<T, String>) -> Result<T, String> {
    if result.is_ok() {
        crate::exam::files_changed();
    }
    result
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
        .is_some_and(|ext| ["h", "hpp", "hh", "hxx"].iter().any(|h| ext.eq_ignore_ascii_case(h)));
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
    crate::exam::check_path(std::path::Path::new(&path))?;
    let path = Path::new(&path);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(already_exists_or)?;
    noted(file.write_all(initial_contents(path).as_bytes()).map_err(|e| e.to_string()))
}

#[tauri::command]
pub fn create_directory(path: String) -> Result<(), String> {
    crate::exam::check_path(std::path::Path::new(&path))?;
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
    crate::exam::check_path(std::path::Path::new(&path))?;
    crate::exam::check_path(std::path::Path::new(&into_dir))?;
    let from = Path::new(&path);
    let name = from.file_name().ok_or("invalid-path")?;
    noted(move_to(from, &Path::new(&into_dir).join(name)))
}

#[tauri::command]
pub fn rename_path(path: String, new_name: String) -> Result<String, String> {
    crate::exam::check_path(std::path::Path::new(&path))?;
    if new_name.trim().is_empty() || new_name.contains(['/', '\\']) {
        return Err("invalid-name".into());
    }
    let from = Path::new(&path);
    noted(move_to(from, &from.with_file_name(new_name.trim())))
}

fn copy_recursive(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        fs::create_dir(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_recursive(&entry.path(), &to.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(from, to).map(|_| ())
    }
}

/// "main.c" -> "main copy.c", then "main copy 2.c"... for the first name that's free in `dir`.
fn free_copy_name(dir: &Path, name: &Path) -> std::path::PathBuf {
    let stem = name.file_stem().map(|s| s.to_string_lossy()).unwrap_or_default();
    let extension = name.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (1..)
        .map(|n| match n {
            1 => format!("{stem} copy{extension}"),
            n => format!("{stem} copy {n}{extension}"),
        })
        .map(|candidate| dir.join(candidate))
        .find(|candidate| !candidate.exists())
        .expect("an unused name always exists")
}

/// Copies a file or folder into `into_dir`, picking a new name if one is taken.
/// Returns the new path.
#[tauri::command]
pub fn copy_path(path: String, into_dir: String) -> Result<String, String> {
    crate::exam::check_path(std::path::Path::new(&path))?;
    crate::exam::check_path(std::path::Path::new(&into_dir))?;
    let from = Path::new(&path);
    let name = Path::new(from.file_name().ok_or("invalid-path")?);
    let dir = Path::new(&into_dir);
    if dir.starts_with(from) {
        return Err("into-itself".into());
    }
    let mut to = dir.join(name);
    if to.exists() {
        to = free_copy_name(dir, name);
    }
    copy_recursive(from, &to).map_err(|e| e.to_string())?;
    crate::exam::files_changed();
    Ok(to.to_string_lossy().into_owned())
}

/// Files cbit was started with, e.g. a .cbit opened with a double click.
#[tauri::command]
pub fn launch_paths() -> Vec<String> {
    std::env::args_os()
        .skip(1)
        .map(std::path::PathBuf::from)
        .filter(|path| path.is_file())
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

/// The paths that still exist, in the same order (e.g. to drop deleted recent projects).
#[tauri::command]
pub fn existing_files(paths: Vec<String>) -> Vec<String> {
    paths.into_iter().filter(|path| Path::new(path).is_file()).collect()
}

/// Sends a file or folder to the system trash, so a mistake can be undone.
#[tauri::command]
pub fn delete_to_trash(path: String) -> Result<(), String> {
    crate::exam::check_path(std::path::Path::new(&path))?;
    noted(trash_path(&path))
}

fn trash_path(path: &str) -> Result<(), String> {
    // In Flatpak the trash crate would use the app's private data folder, so nobody would find
    // the file again. GLib goes through the trash portal instead.
    #[cfg(target_os = "linux")]
    if crate::is_flatpak() {
        use gio::prelude::FileExt;
        return gio::File::for_path(path).trash(gio::Cancellable::NONE).map_err(|e| e.to_string());
    }
    trash::delete(path).map_err(|e| e.to_string())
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

        write_text_file(path.clone(), contents.clone(), "utf-8".into(), false).unwrap();
        assert_eq!(read_text_file(path.clone()).unwrap().contents, contents);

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
    fn copies_get_a_free_name() {
        let dir = PathBuf::from(temp_path("copies"));
        fs::create_dir_all(dir.join("lib")).unwrap();
        fs::write(dir.join("main.c"), "x").unwrap();
        fs::write(dir.join("lib/lista.h"), "h").unwrap();
        let path = |p: &str| dir.join(p).to_string_lossy().into_owned();

        assert_eq!(PathBuf::from(copy_path(path("main.c"), path("")).unwrap()), dir.join("main copy.c"));
        assert_eq!(PathBuf::from(copy_path(path("main.c"), path("")).unwrap()), dir.join("main copy 2.c"));

        let copied = PathBuf::from(copy_path(path("lib"), path("")).unwrap());
        assert_eq!(copied, dir.join("lib copy"));
        assert_eq!(fs::read_to_string(copied.join("lista.h")).unwrap(), "h");

        assert_eq!(copy_path(path("lib"), path("lib")).unwrap_err(), "into-itself");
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
    fn existing_files_drops_missing_ones() {
        let path = temp_path("exists.cbit");
        fs::write(&path, "").unwrap();
        let missing = temp_path("missing.cbit");
        assert_eq!(existing_files(vec![missing, path.clone()]), vec![path.clone()]);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn create_does_not_overwrite() {
        let path = temp_path("create.c");
        create_text_file(path.clone()).unwrap();
        write_text_file(path.clone(), "int x;".into(), "utf-8".into(), false).unwrap();

        assert_eq!(
            create_text_file(path.clone()).unwrap_err(),
            "already-exists"
        );
        assert_eq!(read_text_file(path.clone()).unwrap().contents, "int x;");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn reading_a_missing_file_is_an_error() {
        assert!(read_text_file(temp_path("missing.c")).is_err());
    }

    #[test]
    fn windows_1252_files_open_and_save_back_the_same() {
        let path = temp_path("latin1.c");
        let original = b"// a\xf1o\r\nint x;\r\n"; // "// año" in Windows-1252, Windows line endings
        fs::write(&path, original).unwrap();

        let file = read_text_file(path.clone()).unwrap();
        assert_eq!(file.contents, "// año\nint x;\n");
        assert_eq!(file.encoding, "windows-1252");
        assert!(file.crlf);

        let used = write_text_file(path.clone(), file.contents, file.encoding, file.crlf).unwrap();
        assert_eq!(used, "windows-1252");
        assert_eq!(fs::read(&path).unwrap(), original);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn unencodable_text_falls_back_to_utf8() {
        let (bytes, used) = encode("// 🙂", "windows-1252", false);
        assert_eq!(used, "utf-8");
        assert_eq!(bytes, "// 🙂".as_bytes());
    }

    #[test]
    fn utf8_bom_is_kept() {
        let file = decode([UTF8_BOM, b"int x;"].concat());
        assert_eq!((file.contents.as_str(), file.encoding.as_str()), ("int x;", "utf-8-bom"));
        assert_eq!(encode("int x;", "utf-8-bom", false).0, [UTF8_BOM, b"int x;"].concat());
    }
}
