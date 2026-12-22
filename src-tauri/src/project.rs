//! A cbit project is a plain folder with a `<name>.cbit` file (TOML) inside.
//! Every .c file in the folder is part of the build; there's no file list to maintain.

use crate::build::{self, BuildResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};
use std::time::{Instant, SystemTime};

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
    #[serde(default)]
    include_dirs: Vec<String>,
}

impl Default for BuildSettings {
    fn default() -> Self {
        Self {
            flags: build::default_flags(),
            libs: Vec::new(),
            include_dirs: Vec::new(),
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

const MAIN_TEMPLATE_CPP: &str = "#include <iostream>

int main()
{
    std::cout << \"Hello, world!\" << std::endl;
    return 0;
}
";

pub(crate) fn project_file_contents(name: &str, language: build::Language, c_standard: &str) -> String {
    let libs = match language {
        build::Language::C => "# Libraries to link, e.g. [\"m\"] for math.h on Linux, or [\"pthread\"]",
        build::Language::Cpp => "# Libraries to link, e.g. [\"pthread\"]",
    };
    let mut flags = build::default_flags();
    if language == build::Language::C {
        flags.extend(build::c_standard_flag(c_standard));
    }
    let flags = flags.iter().map(|flag| format!("\"{flag}\"")).collect::<Vec<_>>().join(", ");
    format!(
        "# cbit project
name = \"{name}\"

[build]
# Options for the compiler (gcc for .c files, g++ for .cpp) and the linker
flags = [{flags}]
{libs}
libs = []
# Extra folders searched by #include \"...\", relative to this file, e.g. [\"app\", \"lib\"]
include_dirs = []
"
    )
}

/// Letters (any language), digits, spaces, '-', '_' and '.'; no path separators or quotes.
pub(crate) fn is_valid_name(name: &str) -> bool {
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

/// Where a program runs, given the folder its executable is in. A project's program is built into
/// bin/ but runs from the project folder, like in Code::Blocks: fopen("datos.txt") finds the
/// files the student sees in the tree, and the files it creates show up there.
pub fn working_dir(program_dir: &Path) -> PathBuf {
    let project_root = program_dir
        .parent()
        .filter(|_| program_dir.file_name().is_some_and(|name| name == OUTPUT_DIR))
        .filter(|root| {
            fs::read_dir(root)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .any(|item| has_extension(&item.path(), &[EXTENSION]))
        });
    project_root.unwrap_or(program_dir).to_path_buf()
}

pub(crate) fn is_skipped(name: &str) -> bool {
    name.starts_with('.') || name == OUTPUT_DIR
}

/// What the tree and the build leave out: hidden files and build output, and next to a
/// Code::Blocks project, what Code::Blocks keeps there (its build output in obj/, the .cbp itself,
/// its .layout and .depend files). The folder can still be opened in Code::Blocks.
pub(crate) struct Hidden {
    codeblocks: bool,
}

impl Hidden {
    pub(crate) fn new(root: &Path) -> Self {
        let codeblocks = fs::read_dir(root)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .any(|item| has_extension(&item.path(), &["cbp"]));
        Self { codeblocks }
    }

    /// `at_root`: the entry is directly inside the project folder.
    pub(crate) fn hides(&self, path: &Path, at_root: bool) -> bool {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if is_skipped(&name) {
            return true;
        }
        self.codeblocks
            && at_root
            && (if path.is_dir() { name == "obj" } else { has_extension(path, &["cbp", "layout", "depend"]) })
    }
}

pub(crate) fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

fn list(dir: &Path, depth: usize, hidden: &Hidden) -> Vec<Entry> {
    let Ok(read) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut entries: Vec<Entry> = read
        .filter_map(Result::ok)
        .filter_map(|item| {
            let name = item.file_name().to_string_lossy().into_owned();
            // The .cbit file is cbit's business; students edit settings through the app.
            let path = item.path();
            if hidden.hides(&path, depth == 0) || name.ends_with(&format!(".{EXTENSION}")) {
                return None;
            }
            let is_dir = path.is_dir();
            let children = if is_dir && depth < MAX_DEPTH {
                list(&path, depth + 1, hidden)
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

/// Files under `root` that `wanted` accepts, as paths relative to it, sorted.
pub(crate) fn find_files(root: &Path, wanted: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
    fn collect(
        dir: &Path,
        root: &Path,
        depth: usize,
        hidden: &Hidden,
        wanted: &dyn Fn(&Path) -> bool,
        out: &mut Vec<PathBuf>,
    ) {
        let Ok(read) = fs::read_dir(dir) else { return };
        for item in read.filter_map(Result::ok) {
            let path = item.path();
            if hidden.hides(&path, depth == 0) {
                continue;
            }
            if path.is_dir() && depth < MAX_DEPTH {
                collect(&path, root, depth + 1, hidden, wanted, out);
            } else if wanted(&path) {
                out.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf());
            }
        }
    }
    let mut files = Vec::new();
    collect(root, root, 0, &Hidden::new(root), &wanted, &mut files);
    files.sort();
    files
}

/// Every .c and .cpp file in the project.
pub(crate) fn source_files(root: &Path) -> Vec<PathBuf> {
    find_files(root, |path| build::Language::of(path).is_some())
}

/// Already compiled code in the project folder, linked in as is: .o objects first, then .a
/// libraries, which must come after the code that uses them. Teachers hand these out with a .h to
/// hide their solution.
fn precompiled_files(root: &Path) -> Vec<PathBuf> {
    let mut files = find_files(root, |path| has_extension(path, &["o"]));
    files.extend(find_files(root, |path| has_extension(path, &["a"])));
    files
}

fn create(parent: &Path, name: &str, language: build::Language, c_standard: &str) -> Result<Project, String> {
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
    fs::write(&file, project_file_contents(name, language, c_standard)).map_err(|e| e.to_string())?;
    let (main, template) = match language {
        build::Language::C => ("main.c", MAIN_TEMPLATE),
        build::Language::Cpp => ("main.cpp", MAIN_TEMPLATE_CPP),
    };
    fs::write(root.join(main), template).map_err(|e| e.to_string())?;
    Ok(describe(&file, &root, name.to_string()))
}

/// Files a source depends on, from the .d file gcc writes with -MMD ("main.o: main.c lista.h").
/// Long lists continue on the next line after a backslash; spaces inside paths are escaped.
fn read_dependencies(dep_file: &Path) -> Option<Vec<PathBuf>> {
    let text = fs::read_to_string(dep_file).ok()?;
    let (_, list) = text.split_once(": ")?;
    let list = list.replace("\\\r\n", " ").replace("\\\n", " ");

    let mut files = Vec::new();
    let mut current = String::new();
    let mut chars = list.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&' ') => current.push(chars.next().unwrap()),
            c if c.is_whitespace() => {
                if !current.is_empty() {
                    files.push(PathBuf::from(std::mem::take(&mut current)));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        files.push(PathBuf::from(current));
    }
    Some(files)
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// An object file is up to date if it's newer than its source and every header it includes.
fn is_up_to_date(root: &Path, object: &Path, dep_file: &Path) -> bool {
    let (Some(built), Some(dependencies)) = (modified(object), read_dependencies(dep_file)) else {
        return false;
    };
    dependencies
        .iter()
        .all(|dep| modified(&root.join(dep)).is_some_and(|changed| changed <= built))
}

/// gcc's options for every source file: the include folders, then the project's flags.
/// "-I." lets `#include "lista.h"` work from any subfolder.
fn compile_flags(build: &BuildSettings) -> Vec<String> {
    let mut flags = vec!["-I.".to_string()];
    flags.extend(build.include_dirs.iter().map(|dir| format!("-I{dir}")));
    flags.extend(build.flags.iter().cloned());
    flags
}

/// Compiles each .c file to bin/obj/*.o (only the ones that changed, unless `clean`), then links.
fn compile(file: &Path, clean: bool) -> Result<BuildResult, String> {
    let started = Instant::now();
    let (project, root) = load(file)?;
    crate::import::sync_codeblocks(&root);
    let sources = source_files(&root);
    if sources.is_empty() {
        return Err("no-sources".into());
    }

    let mut flags = compile_flags(&project.build);
    flags.push("-fdiagnostics-color=never".into());
    let libs: Vec<String> = project.build.libs.iter().map(|lib| format!("-l{lib}")).collect();
    let precompiled: Vec<String> =
        precompiled_files(&root).iter().map(|file| file.to_string_lossy().into_owned()).collect();

    // Objects built with other flags can't be reused. The precompiled files are listed too, so
    // adding or removing one relinks.
    let obj_dir = Path::new(OUTPUT_DIR).join("obj");
    let settings_file = root.join(&obj_dir).join("settings");
    let settings = format!("{}\n{}\n{}", flags.join(" "), libs.join(" "), precompiled.join(" "));
    if clean || fs::read_to_string(&settings_file).ok().as_deref() != Some(settings.as_str()) {
        let _ = fs::remove_dir_all(root.join(&obj_dir));
    }
    fs::create_dir_all(root.join(&obj_dir)).map_err(|e| e.to_string())?;
    fs::write(&settings_file, &settings).map_err(|e| e.to_string())?;

    let mut runs = Vec::new();
    let mut objects = Vec::new();
    let mut earlier_output = String::new();
    for source in &sources {
        let object = obj_dir.join(source).with_extension("o");
        let dep_file = object.with_extension("d");
        // gcc's messages for this file, replayed while the file doesn't need recompiling.
        let log_file = root.join(object.with_extension("log"));
        objects.push(object.to_string_lossy().into_owned());
        if is_up_to_date(&root, &root.join(&object), &root.join(&dep_file)) {
            earlier_output.push_str(&fs::read_to_string(&log_file).unwrap_or_default());
            continue;
        }
        if let Some(dir) = object.parent() {
            fs::create_dir_all(root.join(dir)).map_err(|e| e.to_string())?;
        }
        let mut args = vec![
            "-c".to_string(),
            source.to_string_lossy().into_owned(),
            "-o".into(),
            object.to_string_lossy().into_owned(),
            "-MMD".into(),
            "-MF".into(),
            dep_file.to_string_lossy().into_owned(),
        ];
        let language = build::Language::of(source).unwrap_or(build::Language::C);
        args.extend(language.own_flags(&flags));
        let run = build::gcc(&root, language, &args)?;
        let _ = fs::write(&log_file, &run.output);
        runs.push(run);
    }

    let output = build::with_exe_extension(Path::new(OUTPUT_DIR).join(&project.name));
    let executable = root.join(&output);
    let compiled_ok = runs.iter().all(|run| run.success);
    let newest_object = objects.iter().chain(&precompiled).filter_map(|o| modified(&root.join(o))).max();
    let needs_link = !runs.is_empty() || modified(&executable) < newest_object;
    if compiled_ok && needs_link {
        // g++ links in the C++ standard library; plain C programs don't need it.
        let has_cpp = sources.iter().any(|source| build::Language::of(source) == Some(build::Language::Cpp));
        let linker = if has_cpp { build::Language::Cpp } else { build::Language::C };
        let mut args = objects;
        args.extend(precompiled);
        args.push("-o".into());
        args.push(output.to_string_lossy().into_owned());
        // Some flags matter to the linker too: -fsanitize=address links in its runtime, -pthread
        // its library. The rest (-Wall, -g, -I...) do nothing there.
        args.extend(linker.own_flags(&project.build.flags));
        args.extend(libs);
        runs.push(build::gcc(&root, linker, &args)?);
    }

    Ok(BuildResult::from_runs(runs, earlier_output, &root, executable, started))
}

/// How each source file is compiled: (path relative to the root, arguments).
fn compile_command_list(project: &ProjectFile, root: &Path) -> Vec<(String, Vec<String>)> {
    let flags = compile_flags(&project.build);
    source_files(root)
        .iter()
        .map(|source| {
            let language = build::Language::of(source).unwrap_or(build::Language::C);
            let mut args = vec![crate::toolchain::compiler_for_clangd(language)];
            args.extend(language.own_flags(&flags));
            let source = source.to_string_lossy().into_owned();
            args.extend(["-c".into(), source.clone()]);
            (source, args)
        })
        .collect()
}

/// Writes bin/compile_commands.json so clangd analyses each file with the project's flags.
/// Returns the folder it's in, for clangd's --compile-commands-dir.
fn write_compile_commands(file: &Path) -> Result<PathBuf, String> {
    let (project, root) = load(file)?;
    let entries: Vec<serde_json::Value> = compile_command_list(&project, &root)
        .into_iter()
        .map(|(source, args)| serde_json::json!({ "directory": root, "file": source, "arguments": args }))
        .collect();

    let dir = root.join(OUTPUT_DIR);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())?;
    fs::write(dir.join("compile_commands.json"), json).map_err(|e| e.to_string())?;
    Ok(dir)
}

#[tauri::command]
pub fn compile_commands(file: String) -> Result<String, String> {
    write_compile_commands(Path::new(&file)).map(|dir| dir.to_string_lossy().into_owned())
}

/// After the .cbit changes: the new commands in the shape of clangd's `compilationDatabaseChanges`
/// setting, which re-checks open files at once (clangd only notices a changed
/// compile_commands.json on the next edit, seconds later).
#[tauri::command]
pub fn compilation_database_changes(file: String) -> Result<serde_json::Value, String> {
    let file = Path::new(&file);
    write_compile_commands(file)?;
    let (project, root) = load(file)?;
    let changes: serde_json::Map<String, serde_json::Value> = compile_command_list(&project, &root)
        .into_iter()
        .map(|(source, args)| {
            let path = root.join(&source).to_string_lossy().into_owned();
            (path, serde_json::json!({ "workingDirectory": root, "compilationCommand": args }))
        })
        .collect();
    Ok(serde_json::Value::Object(changes))
}

/// What the project settings dialog edits.
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSettings {
    pub(crate) name: String,
    pub(crate) flags: Vec<String>,
    pub(crate) libs: Vec<String>,
    pub(crate) include_dirs: Vec<String>,
}

pub(crate) fn is_valid_lib(lib: &str) -> bool {
    !lib.is_empty() && !lib.starts_with('-') && lib.chars().all(|c| c.is_ascii_alphanumeric() || "_-+.".contains(c))
}

/// Relative to the project, inside it: "app", "lib/include".
pub(crate) fn is_valid_include_dir(dir: &str) -> bool {
    let path = Path::new(dir);
    !dir.is_empty() && path.is_relative() && path.components().all(|c| matches!(c, std::path::Component::Normal(_)))
}

fn string_array(items: &[String]) -> toml_edit::Item {
    toml_edit::value(items.iter().map(String::as_str).collect::<toml_edit::Array>())
}

/// Rewrites only the settings' values, so the user's comments and layout in the file survive.
pub(crate) fn save_settings(file: &Path, settings: &ProjectSettings) -> Result<(), String> {
    if !is_valid_name(&settings.name) {
        return Err("invalid-name".into());
    }
    if let Some(lib) = settings.libs.iter().find(|lib| !is_valid_lib(lib)) {
        return Err(format!("invalid-lib: {lib}"));
    }
    if let Some(dir) = settings.include_dirs.iter().find(|dir| !is_valid_include_dir(dir)) {
        return Err(format!("invalid-include-dir: {dir}"));
    }

    let text = fs::read_to_string(file).map_err(|e| e.to_string())?;
    let mut doc: toml_edit::DocumentMut = text.parse().map_err(|e| format!("invalid-project: {e}"))?;
    doc["name"] = toml_edit::value(settings.name.trim());
    if !doc.contains_table("build") {
        doc["build"] = toml_edit::table();
    }
    let build = &mut doc["build"];
    build["flags"] = string_array(&settings.flags);
    build["libs"] = string_array(&settings.libs);
    build["include_dirs"] = string_array(&settings.include_dirs);
    fs::write(file, doc.to_string()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_project_settings(file: String) -> Result<ProjectSettings, String> {
    let (project, _) = load(Path::new(&file))?;
    Ok(ProjectSettings {
        name: project.name,
        flags: project.build.flags,
        libs: project.build.libs,
        include_dirs: project.build.include_dirs,
    })
}

#[tauri::command]
pub fn write_project_settings(file: String, settings: ProjectSettings) -> Result<(), String> {
    save_settings(Path::new(&file), &settings)
}

/// Watches the open project's folder, so files created, deleted or renamed outside cbit show up in
/// the tree right away (refreshing on window focus missed changes on Windows).
#[derive(Default)]
pub struct WatcherState(Mutex<Option<notify::RecommendedWatcher>>);

const PROJECT_CHANGED_EVENT: &str = "project://changed";

/// Whether a change under `root` affects the tree: build output and hidden files don't show there.
fn shown_in_tree(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root)
        .is_ok_and(|relative| relative.components().all(|part| !is_skipped(&part.as_os_str().to_string_lossy())))
}

/// Calls `on_change` whenever something shown in the tree appears, disappears or is renamed.
fn watch_tree(root: &Path, on_change: impl Fn() + Send + 'static) -> notify::Result<notify::RecommendedWatcher> {
    use notify::{EventKind, Watcher, event::ModifyKind};
    let watched = root.to_path_buf();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        let Ok(event) = event else { return };
        // Saving a file changes its contents, not the tree.
        let changes_tree = matches!(
            event.kind,
            EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_)) | EventKind::Any
        );
        if changes_tree && event.paths.iter().any(|path| shown_in_tree(&watched, path)) {
            on_change();
        }
    })?;
    watcher.watch(root, notify::RecursiveMode::Recursive)?;
    Ok(watcher)
}

#[tauri::command]
pub fn watch_project(app: AppHandle, state: State<WatcherState>, root: String) -> Result<(), String> {
    let watcher = watch_tree(Path::new(&root), move || {
        let _ = app.emit(PROJECT_CHANGED_EVENT, ());
    })
    .map_err(|e| e.to_string())?;
    *state.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(watcher);
    Ok(())
}

#[tauri::command]
pub fn unwatch_project(state: State<WatcherState>) {
    state.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
}

#[tauri::command]
pub fn create_project(parent: String, name: String, cpp: bool, c_standard: String) -> Result<Project, String> {
    crate::exam::check_path(std::path::Path::new(&parent))?;
    let language = if cpp { build::Language::Cpp } else { build::Language::C };
    create(Path::new(&parent), &name, language, &c_standard)
}

#[tauri::command]
pub fn open_project(file: String) -> Result<Project, String> {
    crate::exam::check_path(std::path::Path::new(&file))?;
    let file = Path::new(&file);
    let (project, root) = load(file)?;
    Ok(describe(file, &root, project.name))
}

#[tauri::command]
pub fn list_project_files(root: String) -> Vec<Entry> {
    let root = Path::new(&root);
    // The tree refreshes after every change to the folder: a good moment to update the .cbp.
    crate::import::sync_codeblocks(root);
    list(root, 0, &Hidden::new(root))
}

#[tauri::command]
pub async fn build_project(file: String, clean: bool) -> Result<BuildResult, String> {
    tauri::async_runtime::spawn_blocking(move || compile(Path::new(&file), clean))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::tests::{has_gcc, has_gxx, temp_dir};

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
    fn codeblocks_files_are_hidden_next_to_a_cbp() {
        let root = temp_dir("codeblocks-hidden");
        for file in ["main.c", "Fecha.layout", "Fecha.depend", "notes.txt"] {
            fs::write(root.join(file), "").unwrap();
        }
        fs::create_dir_all(root.join("obj/Debug")).unwrap();
        fs::create_dir_all(root.join("src/obj")).unwrap();
        let names = |root: &Path| -> Vec<String> {
            list(root, 0, &Hidden::new(root)).into_iter().map(|e| e.name).collect()
        };
        // Without a .cbp, nothing is Code::Blocks'.
        assert_eq!(names(&root), ["obj", "src", "Fecha.depend", "Fecha.layout", "main.c", "notes.txt"]);

        fs::write(root.join("Fecha.cbp"), "").unwrap();
        assert_eq!(names(&root), ["src", "main.c", "notes.txt"]);
        assert_eq!(list(&root, 0, &Hidden::new(&root))[0].children[0].name, "obj");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn precompiled_objects_and_libraries_are_linked() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("precompiled");
        let project = create(&parent, "parcial", build::Language::C, "").unwrap();
        let root = parent.join("parcial");
        // What a teacher hands out: a header and the compiled solution, without its source.
        fs::write(root.join("profe.h"), "int check(int x);\nint twice(int x);\n").unwrap();
        fs::write(root.join("check.c"), "int check(int x) { return x * 2; }").unwrap();
        fs::write(root.join("twice.c"), "int twice(int x) { return x + x; }").unwrap();
        for name in ["check", "twice"] {
            let args = ["-c".into(), format!("{name}.c"), "-o".into(), format!("{name}.o")];
            assert!(build::gcc(&root, build::Language::C, &args).unwrap().success);
            fs::remove_file(root.join(format!("{name}.c"))).unwrap();
        }
        let archive = std::process::Command::new("ar").args(["rcs", "libtwice.a", "twice.o"]).current_dir(&root).status();
        if !archive.is_ok_and(|status| status.success()) {
            fs::remove_dir_all(parent).unwrap();
            return;
        }
        fs::remove_file(root.join("twice.o")).unwrap();
        fs::write(
            root.join("main.c"),
            "#include \"profe.h\"\nint main(void) { return check(3) == twice(3) ? 0 : 1; }\n",
        )
        .unwrap();

        let result = compile(Path::new(&project.file), false).unwrap();
        assert!(result.success, "{}", result.output);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn projects_run_from_their_own_folder() {
        let parent = temp_dir("working-dir");
        create(&parent, "tp1", build::Language::C, "").unwrap();
        let root = parent.join("tp1");
        assert_eq!(working_dir(&root.join(OUTPUT_DIR)), root);
        // A single file's program runs next to it, even in a folder that happens to be called bin.
        fs::create_dir_all(parent.join("loose/bin")).unwrap();
        assert_eq!(working_dir(&parent.join("loose/bin")), parent.join("loose/bin"));
        assert_eq!(working_dir(&parent), parent);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn new_c_projects_get_the_chosen_standard() {
        let parent = temp_dir("standard");
        let c = create(&parent, "tp1", build::Language::C, "c99").unwrap();
        let cpp = create(&parent, "tp2", build::Language::Cpp, "c99").unwrap();
        let automatic = create(&parent, "tp3", build::Language::C, "").unwrap();
        let invalid = create(&parent, "tp4", build::Language::C, "-o x").unwrap();

        let flags = |project: &Project| read_project_settings(project.file.clone()).unwrap().flags;
        assert_eq!(flags(&c), ["-Wall", "-g", "-std=c99"]);
        assert_eq!(flags(&cpp), ["-Wall", "-g"]);
        assert_eq!(flags(&automatic), ["-Wall", "-g"]);
        assert_eq!(flags(&invalid), ["-Wall", "-g"]);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn create_then_open() {
        let parent = temp_dir("create");
        let created = create(&parent, "tp1", build::Language::C, "").unwrap();

        assert!(parent.join("tp1/tp1.cbit").is_file());
        assert!(parent.join("tp1/main.c").is_file());

        let opened = open_project(created.file.clone()).unwrap();
        assert_eq!(opened.name, "tp1");
        assert_eq!(opened.root, parent.join("tp1").to_string_lossy());
        assert_eq!(create(&parent, "tp1", build::Language::C, "").unwrap_err(), "already-exists");
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn project_file_without_build_section_uses_defaults() {
        let project: ProjectFile = toml::from_str("name = \"x\"").unwrap();
        assert_eq!(project.build.flags, build::default_flags());
        assert!(project.build.libs.is_empty());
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

        let names: Vec<_> = list(&root, 0, &Hidden::new(&root)).into_iter().map(|e| e.name).collect();
        assert_eq!(names, vec!["src", "main.c"]);
        fs::remove_dir_all(root).unwrap();
    }

    /// The sanitizer's runtime only gets linked in if the linker sees -fsanitize too.
    #[test]
    fn only_changes_shown_in_the_tree_count() {
        let root = Path::new("/home/ana/tp1");
        assert!(shown_in_tree(root, Path::new("/home/ana/tp1/lib/lista.c")));
        assert!(shown_in_tree(root, Path::new("/home/ana/tp1/apuntes")));
        assert!(!shown_in_tree(root, Path::new("/home/ana/tp1/bin/obj/main.o")));
        assert!(!shown_in_tree(root, Path::new("/home/ana/tp1/.git/index")));
        assert!(!shown_in_tree(root, Path::new("/home/ana/otro/main.c")));
    }

    #[test]
    fn the_tree_hears_about_outside_changes_but_not_build_output() {
        use std::sync::mpsc;
        use std::time::Duration;
        let root = temp_dir("watch");
        fs::create_dir_all(root.join("bin")).unwrap();
        let (sender, changes) = mpsc::channel();
        let _watcher = watch_tree(&root, move || {
            let _ = sender.send(());
        })
        .unwrap();
        let settle = || std::thread::sleep(Duration::from_millis(300));
        let drain = || while changes.try_recv().is_ok() {};
        let heard = || changes.recv_timeout(Duration::from_secs(2)).is_ok();

        settle();
        drain();
        fs::write(root.join("bin/tp1"), "x").unwrap(); // a build
        settle();
        assert!(changes.try_recv().is_err(), "build output isn't a tree change");

        fs::create_dir(root.join("apuntes")).unwrap();
        assert!(heard(), "folder created");
        settle();
        drain();
        fs::rename(root.join("apuntes"), root.join("notas")).unwrap();
        assert!(heard(), "folder renamed");
        settle();
        drain();
        fs::remove_dir(root.join("notas")).unwrap();
        assert!(heard(), "folder deleted");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn flags_reach_the_linker() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("link-flags");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let file = Path::new(&project.file);
        // MinGW has no sanitizer runtimes; -static only means something when linking too.
        let flag = if cfg!(windows) { "-static" } else { "-fsanitize=address,undefined" };
        let settings = fs::read_to_string(file).unwrap().replace("\"-g\"]", &format!("\"-g\", \"{flag}\"]"));
        fs::write(file, settings).unwrap();

        let result = compile(file, false).unwrap();
        let link = result.command.lines().last().unwrap();
        assert!(link.contains(flag), "{link}");
        assert!(result.success, "{}", result.output);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn new_projects_dont_link_extra_libraries_by_default() {
        let parent = temp_dir("default-libs");
        for (name, language) in [("tp1", build::Language::Cpp), ("tp2", build::Language::C)] {
            let project = create(&parent, name, language, "").unwrap();
            assert!(load(Path::new(&project.file)).unwrap().0.build.libs.is_empty());
        }
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn cpp_project_starts_with_main_cpp_and_builds() {
        if !has_gxx() {
            return;
        }
        let parent = temp_dir("cpp-project");
        let project = create(&parent, "tp1", build::Language::Cpp, "").unwrap();
        let root = PathBuf::from(&project.root);
        assert!(root.join("main.cpp").is_file() && !root.join("main.c").exists());
        let result = compile(Path::new(&project.file), false).unwrap();
        assert!(result.success, "{}", result.output);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn c_and_cpp_sources_build_together_and_link_with_gxx() {
        if !has_gxx() {
            return;
        }
        let parent = temp_dir("mixed");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let root = PathBuf::from(&project.root);
        let file = Path::new(&project.file);
        fs::write(root.join("doble.h"), "#ifdef __cplusplus\nextern \"C\"\n#endif\nint doble(int x);\n").unwrap();
        fs::write(root.join("doble.c"), "#include \"doble.h\"\nint doble(int x) { return 2 * x; }\n").unwrap();
        fs::remove_file(root.join("main.c")).unwrap();
        fs::write(
            root.join("main.cpp"),
            "#include <iostream>\n#include \"doble.h\"\nint main() { std::cout << doble(21) << std::endl; }\n",
        )
        .unwrap();
        // A C standard in the project's flags must not reach g++.
        let settings = fs::read_to_string(file).unwrap().replace("\"-g\"]", "\"-g\", \"-std=c11\"]");
        fs::write(file, settings).unwrap();

        let result = compile(file, false).unwrap();
        assert!(result.success, "{}", result.output);
        let commands: Vec<&str> = result.command.lines().collect();
        assert!(commands.iter().any(|c| c.starts_with("gcc ") && c.contains("doble.c") && c.contains("-std=c11")));
        assert!(commands.iter().any(|c| c.starts_with("g++ ") && c.contains("main.cpp") && !c.contains("-std=c11")));
        assert!(commands.last().unwrap().starts_with("g++ "), "links with g++: {commands:?}");
        assert!(!result.output.contains("-std=c11"), "no warning about the C standard: {}", result.output);

        let entries = compile_command_list(&load(file).unwrap().0, &root);
        let main = entries.iter().find(|(source, _)| source == "main.cpp").unwrap();
        assert_eq!(main.1[0], "g++");
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn project_with_several_files_builds() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("multi");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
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

        let result = compile(Path::new(&project.file), false).unwrap();

        assert!(result.success, "{}", result.output);
        assert!(Path::new(&result.executable).is_file());
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn dependency_files_are_parsed() {
        let dir = temp_dir("deps");
        let dep = dir.join("main.d");
        // gcc continues long lists after a backslash and escapes spaces inside paths.
        fs::write(&dep, "bin/obj/main.o: main.c lista.h \\\n Práctica\\ 2/pila.h\n").unwrap();
        let deps = read_dependencies(&dep).unwrap();
        let expected = ["main.c", "lista.h", "Práctica 2/pila.h"].map(PathBuf::from);
        assert_eq!(deps, expected);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_changed_files_are_recompiled() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("incremental");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let root = PathBuf::from(&project.root);
        let file = Path::new(&project.file);
        fs::write(root.join("lista.h"), "int doble(int x);\n").unwrap();
        fs::write(root.join("lista.c"), "#include \"lista.h\"\nint doble(int x) { return 2 * x; }\n").unwrap();
        fs::write(root.join("util.c"), "int uno(void) { int unused; return 1; }\n").unwrap();
        let compiled = |result: &BuildResult| result.command.lines().filter(|l| l.contains(" -c ")).count();

        let first = compile(file, false).unwrap();
        assert!(first.success, "{}", first.output);
        assert_eq!(compiled(&first), 3);

        let second = compile(file, false).unwrap();
        assert!(second.up_to_date);
        // util.c wasn't recompiled, but its warning is still reported.
        assert!(second.diagnostics.iter().any(|d| d.message.contains("unused")));

        // Touching the header recompiles only the file that includes it, then relinks.
        let later = SystemTime::now() + std::time::Duration::from_secs(2);
        fs::File::options().write(true).open(root.join("lista.h")).unwrap().set_modified(later).unwrap();
        let after_header = compile(file, false).unwrap();
        assert_eq!(compiled(&after_header), 1);
        assert!(after_header.command.contains("lista.c"));
        assert!(after_header.command.lines().last().unwrap().replace('\\', "/").contains("-o bin/tp1"));

        assert_eq!(compiled(&compile(file, true).unwrap()), 3); // rebuild everything
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn include_dirs_let_headers_be_included_by_name() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("include-dirs");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let root = PathBuf::from(&project.root);
        let file = Path::new(&project.file);
        fs::create_dir_all(root.join("app")).unwrap();
        fs::write(root.join("app/app.h"), "int doble(int x);\n").unwrap();
        fs::write(root.join("app/app.c"), "#include \"app.h\"\nint doble(int x) { return 2 * x; }\n").unwrap();
        fs::write(root.join("main.c"), "#include \"app.h\"\nint main(void) { return doble(0); }\n").unwrap();

        assert!(!compile(file, false).unwrap().success); // main.c can't find app.h

        let settings = fs::read_to_string(file).unwrap().replace("include_dirs = []", "include_dirs = [\"app\"]");
        fs::write(file, settings).unwrap();
        assert!(compile(file, false).unwrap().success);

        let dir = write_compile_commands(file).unwrap();
        assert!(fs::read_to_string(dir.join("compile_commands.json")).unwrap().contains("\"-Iapp\""));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn saving_settings_keeps_comments() {
        let parent = temp_dir("settings");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let file = Path::new(&project.file);
        let settings = ProjectSettings {
            name: "tp2".into(),
            flags: vec!["-Wall".into(), "-std=c11".into()],
            libs: vec![],
            include_dirs: vec!["app".into(), "lib/include".into()],
        };
        save_settings(file, &settings).unwrap();

        assert_eq!(read_project_settings(project.file.clone()).unwrap(), settings);
        let text = fs::read_to_string(file).unwrap();
        assert!(
            text.contains("and the linker\nflags = [\"-Wall\", \"-std=c11\"]"),
            "{text}"
        );
        assert!(text.contains("# Extra folders"));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn settings_are_validated_before_saving() {
        let parent = temp_dir("settings-invalid");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let file = Path::new(&project.file);
        let valid = || ProjectSettings {
            name: "tp1".into(),
            flags: vec![],
            libs: vec!["m".into()],
            include_dirs: vec![],
        };

        let outside = ProjectSettings {
            include_dirs: vec!["../other".into()],
            ..valid()
        };
        assert!(save_settings(file, &outside)
            .unwrap_err()
            .starts_with("invalid-include-dir"));
        let absolute = ProjectSettings {
            include_dirs: vec!["/usr/include".into()],
            ..valid()
        };
        assert!(save_settings(file, &absolute).is_err());
        let lib = ProjectSettings {
            libs: vec!["-lm".into()],
            ..valid()
        };
        assert!(save_settings(file, &lib).is_err());
        let name = ProjectSettings {
            name: "a/b".into(),
            ..valid()
        };
        assert_eq!(save_settings(file, &name).unwrap_err(), "invalid-name");
        assert!(save_settings(file, &valid()).is_ok());
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn compile_commands_use_the_project_flags() {
        let parent = temp_dir("ccdb");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let root = PathBuf::from(&project.root);
        fs::create_dir_all(root.join("lib")).unwrap();
        fs::write(root.join("lib/lista.c"), "").unwrap();

        let dir = write_compile_commands(Path::new(&project.file)).unwrap();
        let entries: Vec<serde_json::Value> =
            serde_json::from_str(&fs::read_to_string(dir.join("compile_commands.json")).unwrap()).unwrap();

        let files: Vec<String> = entries.iter().map(|e| e["file"].as_str().unwrap().replace('\\', "/")).collect();
        assert_eq!(files, ["lib/lista.c", "main.c"]);
        let args = entries[1]["arguments"].as_array().unwrap();
        assert!(args.iter().any(|a| a == "-Wall") && args.iter().any(|a| a == "-I."));
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn errors_point_at_the_right_file() {
        if !has_gcc() {
            return;
        }
        let parent = temp_dir("diag");
        let project = create(&parent, "tp1", build::Language::C, "").unwrap();
        let root = PathBuf::from(&project.root);
        fs::write(root.join("util.c"), "int f(void) { return 0 }\n").unwrap();

        let result = compile(Path::new(&project.file), false).unwrap();

        assert!(!result.success);
        assert_eq!(
            result.diagnostics[0].file,
            root.join("util.c").to_string_lossy()
        );
        fs::remove_dir_all(parent).unwrap();
    }
}
