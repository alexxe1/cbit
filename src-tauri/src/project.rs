//! A cbit project is a plain folder with a `<name>.cbit` file (TOML) inside.
//! Every .c file in the folder is part of the build; there's no file list to maintain.

use crate::build::{self, BuildResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const EXTENSION: &str = "cbit";
/// Build output lives here; hidden from the tree and never compiled.
const OUTPUT_DIR: &str = "bin";
const MAX_DEPTH: usize = 8;

#[derive(Debug, Deserialize)]
struct ProjectFile {
    name: String,
    #[serde(default)]
    build: BuildSettings,
}

#[derive(Debug, Deserialize)]
struct BuildSettings {
    #[serde(default = "build::default_flags")]
    flags: Vec<String>,
    #[serde(default)]
    libs: Vec<String>,
}

impl Default for BuildSettings {
    fn default() -> Self {
        Self {
            flags: build::default_flags(),
            libs: vec!["m".into()],
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    file: String,
    root: String,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    name: String,
    path: String,
    is_dir: bool,
    children: Vec<Entry>,
}

const MAIN_TEMPLATE: &str = "#include <stdio.h>

int main(void)
{
    printf(\"Hello, world!\\n\");
    return 0;
}
";

fn project_file_contents(name: &str) -> String {
    format!(
        "# cbit project
name = \"{name}\"

[build]
# Options passed to gcc
flags = [\"-Wall\", \"-g\"]
# Libraries to link: \"m\" is the math library (math.h)
libs = [\"m\"]
"
    )
}

/// Letters (any language), digits, spaces, '-', '_' and '.'; no path separators or quotes.
fn is_valid_name(name: &str) -> bool {
    let name = name.trim();
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " -_.".contains(c))
}

fn load(file: &Path) -> Result<(ProjectFile, PathBuf), String> {
    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let project: ProjectFile =
        toml::from_str(&text).map_err(|e| format!("invalid-project: {e}"))?;
    let root = file.parent().ok_or("invalid-project")?.to_path_buf();
    Ok((project, root))
}

fn describe(file: &Path, root: &Path, name: String) -> Project {
    Project {
        file: file.to_string_lossy().into_owned(),
        root: root.to_string_lossy().into_owned(),
        name,
    }
}

fn is_skipped(name: &str) -> bool {
    name.starts_with('.') || name == OUTPUT_DIR
}

fn list(dir: &Path, depth: usize) -> Vec<Entry> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<Entry> = read
        .filter_map(Result::ok)
        .filter_map(|item| {
            let name = item.file_name().to_string_lossy().into_owned();
            // The .cbit file is cbit's business; students edit settings through the app.
            if is_skipped(&name) || name.ends_with(&format!(".{EXTENSION}")) {
                return None;
            }
            let path = item.path();
            let is_dir = path.is_dir();
            let children = if is_dir && depth < MAX_DEPTH {
                list(&path, depth + 1)
            } else {
                Vec::new()
            };
            Some(Entry {
                name,
                path: path.to_string_lossy().into_owned(),
                is_dir,
                children,
            })
        })
        .collect();
    // Folders first, then alphabetically (case-insensitive).
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries
}

/// Every .c file under `root`, as paths relative to it.
fn source_files(root: &Path) -> Vec<PathBuf> {
    fn collect(dir: &Path, root: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(read) = fs::read_dir(dir) else { return };
        for item in read.filter_map(Result::ok) {
            let path = item.path();
            if is_skipped(&item.file_name().to_string_lossy()) {
                continue;
            }
            if path.is_dir() && depth < MAX_DEPTH {
                collect(&path, root, depth + 1, out);
            } else if path.extension().is_some_and(|ext| ext == "c") {
                out.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf());
            }
        }
    }
    let mut files = Vec::new();
    collect(root, root, 0, &mut files);
    files.sort();
    files
}

fn create(parent: &Path, name: &str) -> Result<Project, String> {
    let name = name.trim();
    if !is_valid_name(name) {
        return Err("invalid-name".into());
    }
    let root = parent.join(name);
    if root.exists() {
        return Err("already-exists".into());
    }
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let file = root.join(format!("{name}.{EXTENSION}"));
    fs::write(&file, project_file_contents(name)).map_err(|e| e.to_string())?;
    fs::write(root.join("main.c"), MAIN_TEMPLATE).map_err(|e| e.to_string())?;
    Ok(describe(&file, &root, name.to_string()))
}

fn compile(file: &Path) -> Result<BuildResult, String> {
    let (project, root) = load(file)?;
    let sources = source_files(&root);
    if sources.is_empty() {
        return Err("no-sources".into());
    }

    let output = Path::new(OUTPUT_DIR).join(&project.name);
    fs::create_dir_all(root.join(OUTPUT_DIR)).map_err(|e| e.to_string())?;

    let mut args: Vec<String> = sources
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    args.push("-o".into());
    args.push(
        build::with_exe_extension(output.clone())
            .to_string_lossy()
            .into_owned(),
    );
    args.push("-I.".into()); // #include "lista.h" works from any subfolder
    args.extend(project.build.flags);
    args.push("-fdiagnostics-color=never".into());
    args.extend(project.build.libs.iter().map(|lib| format!("-l{lib}")));

    build::run_gcc(&root, args, build::with_exe_extension(root.join(output)))
}

#[tauri::command]
pub fn create_project(parent: String, name: String) -> Result<Project, String> {
    create(Path::new(&parent), &name)
}

#[tauri::command]
pub fn open_project(file: String) -> Result<Project, String> {
    let file = Path::new(&file);
    let (project, root) = load(file)?;
    Ok(describe(file, &root, project.name))
}

#[tauri::command]
pub fn list_project_files(root: String) -> Vec<Entry> {
    list(Path::new(&root), 0)
}

#[tauri::command]
pub async fn build_project(file: String) -> Result<BuildResult, String> {
    tauri::async_runtime::spawn_blocking(move || compile(Path::new(&file)))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::tests::{has_gcc, temp_dir};

    #[test]
    fn names_are_validated() {
        assert!(is_valid_name("tp1-punteros"));
        assert!(is_valid_name("Práctica 2"));
        assert!(!is_valid_name(""));
        assert!(!is_valid_name("../escape"));
        assert!(!is_valid_name(".hidden"));
        assert!(!is_valid_name("with\"quote"));
    }

    #[test]
    fn create_then_open() {
        let parent = temp_dir("create");
        let created = create(&parent, "tp1").unwrap();

        assert!(parent.join("tp1/tp1.cbit").is_file());
        assert!(parent.join("tp1/main.c").is_file());

        let opened = open_project(created.file.clone()).unwrap();
        assert_eq!(opened.name, "tp1");
        assert_eq!(opened.root, parent.join("tp1").to_string_lossy());
        assert_eq!(create(&parent, "tp1").unwrap_err(), "already-exists");
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn project_file_without_build_section_uses_defaults() {
        let project: ProjectFile = toml::from_str("name = \"x\"").unwrap();
        assert_eq!(project.build.flags, build::default_flags());
        assert_eq!(project.build.libs, vec!["m".to_string()]);
    }

    #[test]
    fn tree_lists_folders_first_and_hides_output() {
        let root = temp_dir("tree");
        fs::create_dir_all(root.join("src")).unwrap();
        fs::create_dir_all(root.join("bin")).unwrap();
        fs::create_dir_all(root.join(".git")).unwrap();
        fs::write(root.join("main.c"), "").unwrap();
        fs::write(root.join("tp1.cbit"), "").unwrap();
        fs::write(root.join("src/lista.c"), "").unwrap();

        let names: Vec<_> = list(&root, 0).into_iter().map(|e| e.name).collect();
        assert_eq!(names, vec!["src", "main.c"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn project_with_several_files_builds() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("multi");
        let project = create(&parent, "tp1").unwrap();
        let root = PathBuf::from(&project.root);
        fs::create_dir_all(root.join("lib")).unwrap();
        fs::write(root.join("lib/lista.h"), "int doble(int x);\n").unwrap();
        fs::write(
            root.join("lib/lista.c"),
            "#include \"lib/lista.h\"\nint doble(int x) { return 2 * x; }\n",
        )
        .unwrap();
        fs::write(
            root.join("main.c"),
            "#include <math.h>\n#include \"lib/lista.h\"\nint main(void) { return doble((int)sqrt(1.0)) - 2; }\n",
        )
        .unwrap();

        let result = compile(Path::new(&project.file)).unwrap();

        assert!(result.success, "{}", result.output);
        assert!(Path::new(&result.executable).is_file());
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn errors_point_at_the_right_file() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("diag");
        let project = create(&parent, "tp1").unwrap();
        let root = PathBuf::from(&project.root);
        fs::write(root.join("util.c"), "int f(void) { return 0 }\n").unwrap();

        let result = compile(Path::new(&project.file)).unwrap();

        assert!(!result.success);
        assert_eq!(
            result.diagnostics[0].file,
            root.join("util.c").to_string_lossy()
        );
        fs::remove_dir_all(parent).unwrap();
    }
}
