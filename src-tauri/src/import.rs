//! Moving projects in and out of cbit: .zip archives (to hand in or share an assignment) and
//! Code::Blocks projects (.cbp).

use crate::build::Language;
use crate::project::{self, ProjectSettings, EXTENSION};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

/// Refuses archives that would unpack to more than this: that's not an assignment.
const MAX_UNPACKED: u64 = 1 << 30;
const MAX_DEPTH: usize = 8;
const FALLBACK_NAME: &str = "project";

/// A name the .cbit accepts, made from a folder or file name: "TP 1 (final)" -> "TP 1 final".
fn project_name(raw: &str) -> String {
    let kept: String = raw
        .chars()
        .filter(|c| c.is_alphanumeric() || " -_.".contains(*c))
        .take(64)
        .collect();
    let name = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.trim_start_matches('.').trim();
    if project::is_valid_name(name) { name.to_string() } else { FALLBACK_NAME.to_string() }
}

/// `parent/name`, or `parent/name-2`, `name-3`... if that's taken.
fn free_path(parent: &Path, name: &str) -> PathBuf {
    let mut path = parent.join(name);
    let mut n = 2;
    while path.exists() {
        path = parent.join(format!("{name}-{n}"));
        n += 1;
    }
    path
}

fn language_of(root: &Path) -> Language {
    let sources = project::source_files(root);
    let cpp = sources.iter().any(|s| Language::of(s) == Some(Language::Cpp));
    if cpp { Language::Cpp } else { Language::C }
}

/// The folder goes in the archive under its own name, so unpacking it gives back one folder.
/// What the tree hides stays out, except the .cbp: a teacher may open the folder in Code::Blocks.
fn export(root: &Path, dest: &Path) -> Result<(), String> {
    let folder = root.file_name().ok_or("invalid-project")?.to_string_lossy().into_owned();
    let partial = dest.with_extension("zip.partial");
    let skip = [dest, partial.as_path()].map(|p| fs::canonicalize(p.parent().unwrap_or(p)).ok().zip(p.file_name()));

    let mut zip = zip::ZipWriter::new(File::create(&partial).map_err(|e| e.to_string())?);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let hidden = project::Hidden::new(root);
    let added = add_folder(&mut zip, root, &folder, &skip, &hidden, options, 0).and_then(|()| zip.finish().map(drop).map_err(io::Error::other));
    if let Err(error) = added {
        let _ = fs::remove_file(&partial);
        return Err(error.to_string());
    }
    fs::rename(&partial, dest).map_err(|e| e.to_string())
}

type Skip<'a> = [Option<(PathBuf, &'a std::ffi::OsStr)>; 2];

fn add_folder(
    zip: &mut zip::ZipWriter<File>,
    dir: &Path,
    prefix: &str,
    skip: &Skip,
    hidden: &project::Hidden,
    options: SimpleFileOptions,
    depth: usize,
) -> io::Result<()> {
    zip.add_directory(format!("{prefix}/"), options).map_err(io::Error::other)?;
    let mut items: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    items.sort_by_key(|item| item.file_name());
    for item in items {
        let name = item.file_name();
        let name_text = name.to_string_lossy();
        let path = item.path();
        if hidden.hides(&path, depth == 0) && !project::has_extension(&path, &["cbp"]) {
            continue;
        }
        // The archive itself, when it's being saved inside the project.
        let is_output = skip.iter().flatten().any(|(parent, file)| {
            *file == name.as_os_str() && fs::canonicalize(dir).is_ok_and(|dir| dir == *parent)
        });
        if is_output {
            continue;
        }
        let inner = format!("{prefix}/{name_text}");
        if path.is_dir() && depth < MAX_DEPTH {
            add_folder(zip, &path, &inner, skip, hidden, options, depth + 1)?;
        } else if path.is_file() {
            zip.start_file(inner, options).map_err(io::Error::other)?;
            io::copy(&mut File::open(&path)?, zip)?;
        }
    }
    Ok(())
}

/// The folder every entry is inside of, if there's exactly one ("tp1/main.c", "tp1/lista.h").
fn single_top_folder(entries: &[(PathBuf, bool, usize)]) -> Option<PathBuf> {
    let top = entries.first()?.0.components().next()?.as_os_str().to_owned();
    let all_inside = entries.iter().all(|(path, is_dir, _)| {
        let mut parts = path.components();
        parts.next().is_some_and(|first| first.as_os_str() == top) && (*is_dir || parts.next().is_some())
    });
    all_inside.then(|| PathBuf::from(top))
}

/// Unpacks into a new folder inside `parent` and returns the project's .cbit file, creating one
/// if the archive had none (a folder of .c files, or a Code::Blocks project).
fn import_zip(archive_path: &Path, parent: &Path, c_standard: &str) -> Result<PathBuf, String> {
    let file = File::open(archive_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|_| "invalid-archive")?;

    let mut entries = Vec::new();
    let mut total: u64 = 0;
    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(|e| e.to_string())?;
        // enclosed_name drops entries that would land outside the folder ("../../.bashrc").
        let Some(path) = entry.enclosed_name() else { continue };
        if path.components().any(|part| part.as_os_str() == "__MACOSX") {
            continue;
        }
        total = total.saturating_add(entry.size());
        entries.push((path, entry.is_dir(), index));
    }
    if entries.is_empty() {
        return Err("empty-archive".into());
    }
    if total > MAX_UNPACKED {
        return Err("archive-too-large".into());
    }

    let top = single_top_folder(&entries);
    let stem = archive_path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let name = project_name(&top.as_ref().map(|t| t.to_string_lossy().into_owned()).unwrap_or(stem));
    let root = free_path(parent, &name);

    for (path, is_dir, index) in entries {
        let relative = top.as_ref().map_or(path.as_path(), |top| path.strip_prefix(top).unwrap_or(&path));
        if relative.as_os_str().is_empty() {
            continue;
        }
        let target = root.join(relative);
        let unpacked = if is_dir {
            fs::create_dir_all(&target)
        } else {
            let entry = archive.by_index(index).map_err(|e| e.to_string())?;
            target.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| {
                io::copy(&mut entry.take(MAX_UNPACKED), &mut File::create(&target)?).map(drop)
            })
        };
        unpacked.map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    project_file_in(&root, &name, c_standard)
}

/// The folder's .cbit file; otherwise one made from its Code::Blocks project, or a new one.
fn project_file_in(root: &Path, name: &str, c_standard: &str) -> Result<PathBuf, String> {
    let files_with = |extension: &str| -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir(root)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|item| item.path())
            .filter(|path| path.is_file() && path.extension().is_some_and(|e| e.eq_ignore_ascii_case(extension)))
            .collect();
        found.sort();
        found
    };
    if let Some(file) = files_with(EXTENSION).into_iter().next() {
        return Ok(file);
    }
    if let Some(cbp) = files_with("cbp").into_iter().next() {
        return import_codeblocks(&cbp);
    }
    let file = root.join(format!("{name}.{EXTENSION}"));
    fs::write(&file, project::project_file_contents(name, language_of(root), c_standard)).map_err(|e| e.to_string())?;
    Ok(file)
}

/// The library name gcc's -l wants: "m", "libm.a" and "-lm" are all "m". None for paths.
fn library_name(value: &str) -> Option<String> {
    let value = value.strip_prefix("-l").unwrap_or(value);
    if value.contains(['/', '\\']) {
        return None;
    }
    let plain = [".dll.a", ".a", ".so", ".lib"]
        .iter()
        .find_map(|extension| value.strip_suffix(extension))
        .map(|name| name.strip_prefix("lib").unwrap_or(name))
        .unwrap_or(value);
    project::is_valid_lib(plain).then(|| plain.to_string())
}

/// Code::Blocks keeps settings for the whole project and per build target (Debug, Release).
/// cbit has one set: the project's plus the Debug target's, since students build to debug.
fn codeblocks_settings(project_node: roxmltree::Node, name: String) -> ProjectSettings {
    let mut settings = ProjectSettings { name, flags: Vec::new(), libs: Vec::new(), include_dirs: Vec::new() };
    let targets: Vec<_> = project_node
        .children()
        .filter(|n| n.has_tag_name("Build"))
        .flat_map(|build| build.children().filter(|n| n.has_tag_name("Target")))
        .collect();
    let target = targets
        .iter()
        .find(|t| t.attribute("title").is_some_and(|title| title.eq_ignore_ascii_case("debug")))
        .or(targets.first());

    let sections = [Some(project_node), target.copied()];
    let adds = |tag: &str| -> Vec<(String, String)> {
        sections
            .iter()
            .flatten()
            .flat_map(|section| section.children().filter(|n| n.has_tag_name(tag)))
            .flat_map(|node| node.children().filter(|n| n.has_tag_name("Add")))
            .flat_map(|add| add.attributes().map(|a| (a.name().to_string(), a.value().trim().to_string())))
            // $(...) and $(#sdl2) are Code::Blocks variables cbit can't resolve.
            .filter(|(_, value)| !value.is_empty() && !value.contains("$("))
            .collect()
    };

    let push = |list: &mut Vec<String>, value: String| {
        if !list.contains(&value) {
            list.push(value);
        }
    };
    for (kind, value) in adds("Compiler") {
        match kind.as_str() {
            "option" => value.split_whitespace().for_each(|flag| push(&mut settings.flags, flag.to_string())),
            // "C:/SDL2/include" looks relative on Linux, so the drive is checked too.
            "directory" if project::is_valid_include_dir(&value) && !value.contains(':') => {
                push(&mut settings.include_dirs, value)
            }
            "directory" => push(&mut settings.flags, format!("-I{value}")),
            _ => {}
        }
    }
    for (kind, value) in adds("Linker") {
        match kind.as_str() {
            "library" => match library_name(&value) {
                Some(lib) => push(&mut settings.libs, lib),
                None => push(&mut settings.flags, value),
            },
            "option" => {
                for option in value.split_whitespace() {
                    match option.starts_with("-l").then(|| library_name(option)).flatten() {
                        Some(lib) => push(&mut settings.libs, lib),
                        None => push(&mut settings.flags, option.to_string()),
                    }
                }
            }
            "directory" => push(&mut settings.flags, format!("-L{value}")),
            _ => {}
        }
    }
    settings
}

/// Writes a .cbit next to the .cbp with the same name and settings, and returns it. If that .cbit
/// already exists (imported before), returns it as is.
fn import_codeblocks(cbp: &Path) -> Result<PathBuf, String> {
    let root = cbp.parent().ok_or("invalid-codeblocks")?;
    let text = fs::read_to_string(cbp).map_err(|e| e.to_string())?;
    let doc = roxmltree::Document::parse(text.trim_start_matches('\u{feff}')).map_err(|_| "invalid-codeblocks")?;
    let project_node = doc.descendants().find(|n| n.has_tag_name("Project")).ok_or("invalid-codeblocks")?;

    let title = project_node
        .children()
        .filter(|n| n.has_tag_name("Option"))
        .find_map(|n| n.attribute("title"))
        .map(str::to_string)
        .unwrap_or_else(|| cbp.file_stem().unwrap_or_default().to_string_lossy().into_owned());
    let name = project_name(&title);
    let file = root.join(format!("{name}.{EXTENSION}"));
    if file.exists() {
        return Ok(file);
    }
    let settings = codeblocks_settings(project_node, name.clone());
    fs::write(&file, project::project_file_contents(&name, language_of(root), "")).map_err(|e| e.to_string())?;
    if let Err(error) = project::save_settings(&file, &settings) {
        let _ = fs::remove_file(&file);
        return Err(error);
    }
    Ok(file)
}

/// Files Code::Blocks lists in a project: what it compiles and the headers it shows.
const CODEBLOCKS_UNITS: [&str; 7] = ["c", "cpp", "cc", "cxx", "h", "hpp", "hh"];

/// Code::Blocks only builds the files its .cbp lists, while cbit builds the whole folder. So a
/// file created in cbit is added to the list, and a deleted one removed, and the project still
/// builds in Code::Blocks (where the TP is defended or the exam taken). Files outside the folder
/// and other entries are left alone. Writes only when something changed.
pub fn sync_codeblocks(root: &Path) {
    let Some(cbp) = fs::read_dir(root)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|item| item.path())
        .filter(|path| path.is_file() && project::has_extension(path, &["cbp"]))
        .min()
    else {
        return;
    };
    let Ok(text) = fs::read_to_string(&cbp) else { return };
    let files: Vec<String> = project::find_files(root, |path| project::has_extension(path, &CODEBLOCKS_UNITS))
        .iter()
        .map(|file| file.to_string_lossy().replace('\\', "/"))
        .collect();
    if let Some(updated) = updated_units(&text, &files, root) {
        let _ = fs::write(&cbp, updated);
    }
}

/// The .cbp text with its <Unit> list matching `files`, or None if it already does.
fn updated_units(text: &str, files: &[String], root: &Path) -> Option<String> {
    // roxmltree's positions are in the text without the byte order mark Code::Blocks may write.
    let (bom, body) = match text.strip_prefix('\u{feff}') {
        Some(body) => ("\u{feff}", body),
        None => ("", text),
    };
    let doc = roxmltree::Document::parse(body).ok()?;
    let project_node = doc.descendants().find(|n| n.has_tag_name("Project"))?;
    let units: Vec<_> = project_node.children().filter(|n| n.has_tag_name("Unit")).collect();
    // Code::Blocks on Windows may write "tda\lista.c", and there names ignore case.
    let unit_name = |unit: &roxmltree::Node| unit.attribute("filename").map(|name| name.replace('\\', "/"));
    let same = |a: &str, b: &str| if cfg!(windows) { a.eq_ignore_ascii_case(b) } else { a == b };
    let listed = |file: &str| units.iter().any(|unit| unit_name(unit).is_some_and(|name| same(&name, file)));

    let gone: Vec<_> = units
        .iter()
        .filter(|unit| {
            let Some(name) = unit_name(unit) else { return false };
            let inside = !name.starts_with('/') && !name.contains(':') && !name.split('/').any(|part| part == "..");
            inside && project::has_extension(Path::new(&name), &CODEBLOCKS_UNITS) && !root.join(&name).exists()
        })
        .collect();
    let new: Vec<&String> = files.iter().filter(|file| !listed(file)).collect();
    if gone.is_empty() && new.is_empty() {
        return None;
    }

    let newline = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let mut result = body.to_string();
    // Back to front, so the earlier positions stay valid. A unit alone on its line takes the line.
    for unit in gone.iter().rev() {
        let range = unit.range();
        let line_start = result[..range.start].rfind('\n').map_or(0, |i| i + 1);
        let line_end = result[range.end..].find('\n').map_or(result.len(), |i| range.end + i + 1);
        let alone = result[line_start..range.start].trim().is_empty() && result[range.end..line_end].trim().is_empty();
        result.replace_range(if alone { line_start..line_end } else { range }, "");
    }

    let added: String = new
        .iter()
        .map(|file| {
            let escaped = file.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
            if Language::of(Path::new(file.as_str())) == Some(Language::C) {
                format!("\t\t<Unit filename=\"{escaped}\">{newline}\t\t\t<Option compilerVar=\"CC\" />{newline}\t\t</Unit>{newline}")
            } else {
                format!("\t\t<Unit filename=\"{escaped}\" />{newline}")
            }
        })
        .collect();
    // Before the extensions and the closing tag, where Code::Blocks keeps its units.
    let at = ["<Extensions", "</Project>"].iter().find_map(|tag| result.find(tag))?;
    let at = result[..at].rfind('\n').map_or(at, |i| i + 1);
    result.insert_str(at, &added);
    Some(format!("{bom}{result}"))
}

fn path_text(path: PathBuf) -> String {
    path.to_string_lossy().into_owned()
}

#[tauri::command]
pub async fn export_project(file: String, dest: String) -> Result<(), String> {
    crate::exam::check_path(std::path::Path::new(&dest))?;
    tauri::async_runtime::spawn_blocking(move || {
        let root = Path::new(&file).parent().ok_or("invalid-project")?;
        export(root, Path::new(&dest))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Returns the .cbit file to open.
#[tauri::command]
pub async fn import_zip_project(archive: String, parent: String, c_standard: String) -> Result<String, String> {
    crate::exam::check_path(std::path::Path::new(&archive))?;
    crate::exam::check_path(std::path::Path::new(&parent))?;
    tauri::async_runtime::spawn_blocking(move || {
        import_zip(Path::new(&archive), Path::new(&parent), &c_standard).map(path_text)
    })
        .await
        .map_err(|e| e.to_string())?
}

/// Returns the .cbit file to open.
#[tauri::command]
pub fn import_codeblocks_project(file: String) -> Result<String, String> {
    crate::exam::check_path(std::path::Path::new(&file))?;
    import_codeblocks(Path::new(&file)).map(path_text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::tests::temp_dir;
    use std::io::Write;

    fn write_zip(path: &Path, files: &[(&str, &str)]) {
        let mut zip = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, contents) in files {
            zip.start_file(*name, SimpleFileOptions::default()).unwrap();
            zip.write_all(contents.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn names_from_folders_are_valid_project_names() {
        assert_eq!(project_name("TP 1 (final)"), "TP 1 final");
        assert_eq!(project_name("práctica-2"), "práctica-2");
        assert_eq!(project_name(".hidden"), "hidden");
        assert_eq!(project_name("()"), FALLBACK_NAME);
    }

    #[test]
    fn export_then_import_gives_back_the_project() {
        let dir = temp_dir("zip-roundtrip");
        project::create_project(dir.to_string_lossy().into(), "tp1".into(), false, String::new()).unwrap();
        let root = dir.join("tp1");
        fs::create_dir_all(root.join("bin/obj")).unwrap();
        fs::write(root.join("bin/tp1"), "binary").unwrap();
        fs::write(root.join(".hidden"), "x").unwrap();
        fs::create_dir_all(root.join("lib")).unwrap();
        fs::write(root.join("lib/list.h"), "// list").unwrap();

        // Saved inside the project itself: it must not end up inside the archive.
        let dest = root.join("tp1.zip");
        export(&root, &dest).unwrap();

        let mut archive = zip::ZipArchive::new(File::open(&dest).unwrap()).unwrap();
        let mut names: Vec<String> = (0..archive.len()).map(|i| archive.by_index(i).unwrap().name().unwrap().to_string()).collect();
        names.sort();
        assert_eq!(names, ["tp1/", "tp1/lib/", "tp1/lib/list.h", "tp1/main.c", "tp1/tp1.cbit"]);
        let mut main = String::new();
        archive.by_name("tp1/main.c").unwrap().read_to_string(&mut main).unwrap();
        assert!(main.contains("Hello, world!"));

        let unpacked = dir.join("unpacked");
        fs::create_dir_all(&unpacked).unwrap();
        let cbit = import_zip(&dest, &unpacked, "").unwrap();
        assert_eq!(cbit, unpacked.join("tp1/tp1.cbit"));
        assert!(unpacked.join("tp1/lib/list.h").is_file());
        // Importing again doesn't overwrite the first copy.
        assert_eq!(import_zip(&dest, &unpacked, "").unwrap(), unpacked.join("tp1-2/tp1.cbit"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_zip_of_loose_files_becomes_a_project() {
        let dir = temp_dir("zip-loose");
        let archive = dir.join("Ejercicio 3.zip");
        write_zip(&archive, &[("main.cpp", "int main() {}"), ("util.h", ""), ("../../evil.txt", "x")]);

        let cbit = import_zip(&archive, &dir, "").unwrap();
        assert_eq!(cbit, dir.join("Ejercicio 3/Ejercicio 3.cbit"));
        assert!(dir.join("Ejercicio 3/main.cpp").is_file());
        assert!(!dir.join("evil.txt").exists() && !dir.parent().unwrap().join("evil.txt").exists());
        let text = fs::read_to_string(cbit).unwrap();
        assert!(text.contains("name = \"Ejercicio 3\""), "{text}");
        assert!(text.contains("pthread") && !text.contains("math.h"), "C++ template expected: {text}");
        assert!(import_zip(&dir.join("missing.zip"), &dir, "").is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    const CBP: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>
<CodeBlocks_project_file>
	<FileVersion major="1" minor="6" />
	<Project>
		<Option title="TP Listas" />
		<Option pch_mode="2" />
		<Option compiler="gcc" />
		<Build>
			<Target title="Debug">
				<Option output="bin/Debug/TP Listas" prefix_auto="1" extension_auto="1" />
				<Option type="1" />
				<Compiler>
					<Add option="-g" />
				</Compiler>
			</Target>
			<Target title="Release">
				<Compiler>
					<Add option="-O2" />
				</Compiler>
				<Linker>
					<Add option="-s" />
				</Linker>
			</Target>
		</Build>
		<Compiler>
			<Add option="-Wall -std=c99" />
			<Add directory="include" />
			<Add directory="C:/SDL2/include" />
			<Add directory="$(#sdl2.include)" />
		</Compiler>
		<Linker>
			<Add option="-lmingw32" />
			<Add library="libgdi32.a" />
			<Add library="m" />
			<Add library="vendor/libfoo.a" />
			<Add directory="C:/SDL2/lib" />
		</Linker>
		<Unit filename="main.c">
			<Option compilerVar="CC" />
		</Unit>
	</Project>
</CodeBlocks_project_file>
"#;

    #[test]
    fn codeblocks_settings_are_carried_over() {
        let dir = temp_dir("codeblocks");
        let cbp = dir.join("listas.cbp");
        fs::write(&cbp, format!("\u{feff}{CBP}")).unwrap();
        fs::write(dir.join("main.c"), "int main(void) { return 0; }").unwrap();

        let cbit = import_codeblocks(&cbp).unwrap();
        assert_eq!(cbit, dir.join("TP Listas.cbit"));
        let settings = project::read_project_settings(cbit.to_string_lossy().into()).unwrap();
        assert_eq!(settings.name, "TP Listas");
        assert_eq!(settings.flags, ["-Wall", "-std=c99", "-IC:/SDL2/include", "-g", "vendor/libfoo.a", "-LC:/SDL2/lib"]);
        assert_eq!(settings.libs, ["mingw32", "gdi32", "m"]);
        assert_eq!(settings.include_dirs, ["include"]);

        // Opening the .cbp again finds the .cbit made the first time.
        fs::write(&cbit, "name = \"edited\"").unwrap();
        assert_eq!(import_codeblocks(&cbp).unwrap(), cbit);
        assert_eq!(fs::read_to_string(&cbit).unwrap(), "name = \"edited\"");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn exporting_a_codeblocks_folder_leaves_its_build_output_out() {
        let dir = temp_dir("export-codeblocks");
        let root = dir.join("listas");
        fs::create_dir_all(root.join("obj/Debug")).unwrap();
        fs::write(root.join("obj/Debug/main.o"), "").unwrap();
        fs::write(root.join("listas.cbp"), CBP).unwrap();
        fs::write(root.join("listas.layout"), "").unwrap();
        fs::write(root.join("main.c"), "").unwrap();
        let dest = dir.join("listas.zip");
        export(&root, &dest).unwrap();

        let mut archive = zip::ZipArchive::new(File::open(&dest).unwrap()).unwrap();
        let mut names: Vec<String> =
            (0..archive.len()).map(|i| archive.by_index(i).unwrap().name().unwrap().to_string()).collect();
        names.sort();
        assert_eq!(names, ["listas/", "listas/listas.cbp", "listas/main.c"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_cbp_follows_the_files_in_the_folder() {
        let dir = temp_dir("codeblocks-sync");
        let cbp = dir.join("listas.cbp");
        let windows_style = CBP.replace("<Unit filename=\"main.c\">", "<Unit filename=\"tda\\lista.h\" />\n\t\t<Unit filename=\"main.c\">");
        fs::write(&cbp, format!("\u{feff}{}", windows_style.replace('\n', "\r\n"))).unwrap();
        fs::write(dir.join("main.c"), "").unwrap();
        fs::create_dir_all(dir.join("tda")).unwrap();
        fs::write(dir.join("tda/lista.c"), "").unwrap();
        fs::write(dir.join("tda/lista.h"), "").unwrap();
        fs::create_dir_all(dir.join("obj/Debug")).unwrap();
        fs::write(dir.join("obj/Debug/old.c"), "").unwrap();

        sync_codeblocks(&dir);
        let text = fs::read_to_string(&cbp).unwrap();
        assert!(text.contains("\t\t<Unit filename=\"tda/lista.c\">\r\n\t\t\t<Option compilerVar=\"CC\" />\r\n\t\t</Unit>\r\n"), "{text}");
        assert!(text.starts_with('\u{feff}'));
        assert!(text.contains("<Unit filename=\"tda\\lista.h\" />") && !text.contains("\"tda/lista.h\""), "{text}");
        assert!(!text.contains("old.c"), "Code::Blocks' build output is not a source: {text}");
        assert_eq!(text.matches("filename=\"main.c\"").count(), 1);
        assert!(roxmltree::Document::parse(text.trim_start_matches('\u{feff}')).is_ok());

        // Nothing changed: the file isn't rewritten.
        let before = fs::metadata(&cbp).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        sync_codeblocks(&dir);
        assert_eq!(fs::metadata(&cbp).unwrap().modified().unwrap(), before);

        // Deleted in cbit: gone from the list too, with its whole entry.
        fs::remove_file(dir.join("main.c")).unwrap();
        sync_codeblocks(&dir);
        let text = fs::read_to_string(&cbp).unwrap();
        assert!(!text.contains("main.c") && !text.contains("\r\n\r\n\t\t<Unit"), "{text}");
        assert!(text.contains("tda/lista.c"));
        assert!(roxmltree::Document::parse(text.trim_start_matches('\u{feff}')).is_ok());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn units_outside_the_folder_stay_listed() {
        let text = "<CodeBlocks_project_file><Project>\n\t\t<Unit filename=\"../common/util.c\" />\n\t</Project></CodeBlocks_project_file>";
        assert_eq!(updated_units(text, &[], Path::new("/nowhere")), None);
    }

    #[test]
    fn a_zipped_codeblocks_project_is_converted() {
        let dir = temp_dir("zip-codeblocks");
        let archive = dir.join("entrega.zip");
        write_zip(&archive, &[("listas/listas.cbp", CBP), ("listas/main.c", "int main(void) {}")]);
        assert_eq!(import_zip(&archive, &dir, "").unwrap(), dir.join("listas/TP Listas.cbit"));
        fs::remove_dir_all(dir).unwrap();
    }
}
