use std::fs;

#[tauri::command]
pub fn read_text_file(path: String) -> Result<String, String> {
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|_| format!("{path} is not a UTF-8 text file"))
}

#[tauri::command]
pub fn write_text_file(path: String, contents: String) -> Result<(), String> {
    fs::write(&path, contents).map_err(|e| e.to_string())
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
