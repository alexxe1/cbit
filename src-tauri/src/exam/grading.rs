//! Grading: every delivery unpacked into a folder of the teacher's, with a `.cbitgrade` file that
//! keeps the review and the teacher's marks, so grading can stop and go on another day.

use super::delivery::{self, Delivery};
use super::check_path;
use crate::project;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub const GRADING_EXTENSION: &str = "cbitgrade";
const MAX_ENTRY: u64 = 32 * 1024 * 1024;
const MAX_TOTAL: u64 = 256 * 1024 * 1024;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Mark {
    grade: String,
    comment: String,
    done: bool,
    /// Set aside: added by mistake, or not to be graded. Kept on disk and in the file.
    ignored: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct StudentFile {
    delivery: Delivery,
    /// Relative to the .cbitgrade, with `/`: the folder can move as a whole.
    folder: String,
    project: Option<String>,
    #[serde(default)]
    mark: Mark,
}

#[derive(Debug, Serialize, Deserialize)]
struct GradingFile {
    version: u32,
    title: String,
    end: String,
    exam: String,
    students: Vec<StudentFile>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StudentView {
    delivery: Delivery,
    folder: String,
    project: Option<String>,
    mark: Mark,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GradingView {
    path: String,
    title: String,
    end: String,
    students: Vec<StudentView>,
}

fn absolute(base: &Path, relative: &str) -> String {
    relative.split('/').fold(base.to_path_buf(), |path, part| path.join(part)).to_string_lossy().into_owned()
}

fn relative(base: &Path, path: &Path) -> String {
    let inner = path.strip_prefix(base).unwrap_or(path);
    inner.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

fn view(path: &Path, file: GradingFile) -> GradingView {
    let base = path.parent().unwrap_or(Path::new("."));
    GradingView {
        path: path.to_string_lossy().into_owned(),
        title: file.title,
        end: file.end,
        students: file
            .students
            .into_iter()
            .map(|s| StudentView {
                delivery: s.delivery,
                folder: absolute(base, &s.folder),
                project: s.project.map(|p| absolute(base, &p)),
                mark: s.mark,
            })
            .collect(),
    }
}

fn read(path: &Path) -> Result<GradingFile, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|_| "grading-unreadable".to_string())
}

fn write(path: &Path, file: &GradingFile) -> Result<(), String> {
    let text = serde_json::to_string_pretty(file).map_err(|e| e.to_string())?;
    let partial = path.with_extension("cbitgrade.partial");
    fs::write(&partial, text).and_then(|()| fs::rename(&partial, path)).map_err(|e| e.to_string())
}

/// A folder name not taken yet: "x", "x (2)", "x (3)"...
fn free_folder(parent: &Path, name: &str) -> PathBuf {
    let mut candidate = parent.join(name);
    let mut n = 2;
    while candidate.exists() {
        candidate = parent.join(format!("{name} ({n})"));
        n += 1;
    }
    candidate
}

/// Unpacks a delivery, without the folder a re-zipped one gains and never outside `dest`.
fn extract(zip: &Path, dest: &Path) -> io::Result<()> {
    let mut archive = zip::ZipArchive::new(File::open(zip)?).map_err(io::Error::other)?;
    let names: Vec<String> = archive.file_names().filter_map(Result::ok).map(String::from).collect();
    let wrapper = delivery::wrapper(names.iter().map(String::as_str));
    let mut total = 0;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(io::Error::other)?;
        let name = entry.name().map_err(io::Error::other)?.to_string();
        if entry.is_dir() || delivery::skipped(&name) || entry.size() > MAX_ENTRY {
            continue;
        }
        let Some(inside) = entry.enclosed_name() else { continue };
        let inside = match &wrapper {
            Some(top) => inside.strip_prefix(top.trim_end_matches('/')).map(Path::to_path_buf).unwrap_or(inside),
            None => inside,
        };
        total += entry.size();
        if total > MAX_TOTAL {
            break;
        }
        let out = dest.join(inside);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut bytes = Vec::new();
        entry.by_ref().take(MAX_ENTRY).read_to_end(&mut bytes)?;
        fs::write(out, bytes)?;
    }
    Ok(())
}

/// The student's .cbit: in the project folder inside the delivery.
fn find_project(dir: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut folders = vec![dir.to_path_buf()];
    for _ in 0..3 {
        let mut next = Vec::new();
        for folder in folders {
            for item in fs::read_dir(&folder).into_iter().flatten().filter_map(Result::ok) {
                let path = item.path();
                if item.file_name().to_string_lossy().starts_with('.') {
                    continue;
                }
                if path.is_dir() {
                    next.push(path);
                } else if project::has_extension(&path, &["cbit"]) {
                    found.push(path);
                }
            }
        }
        if !found.is_empty() {
            break;
        }
        folders = next;
    }
    found.sort();
    found.into_iter().next()
}

/// Reviews the deliveries, unpacks each into `folder` and starts its .cbitgrade there.
#[tauri::command]
pub async fn grading_create(
    original: String,
    paths: Vec<String>,
    passphrase: String,
    folder: String,
) -> Result<GradingView, String> {
    let folder = PathBuf::from(folder);
    check_path(&folder)?;
    let (review, zips) = delivery::review(&original, &paths, &passphrase)?;
    let name = Some(delivery::file_name_part(&review.title)).filter(|n| !n.is_empty()).unwrap_or("grading".into());
    let path = folder.join(format!("{name}.{GRADING_EXTENSION}"));
    if path.exists() {
        return Err(format!("grading-exists:{}", path.file_name().unwrap_or_default().to_string_lossy()));
    }
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;

    let mut students = Vec::new();
    for (delivery, zip) in review.deliveries.into_iter().zip(&zips) {
        let stem = zip.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let dest = free_folder(&folder, &stem);
        let project = match extract(zip, &dest) {
            Ok(()) => find_project(&dest).map(|p| relative(&folder, &p)),
            Err(_) => None,
        };
        students.push(StudentFile { delivery, folder: relative(&folder, &dest), project, mark: Mark::default() });
    }
    let file = GradingFile { version: 1, title: review.title, end: review.end, exam: original, students };
    write(&path, &file)?;
    Ok(view(&path, file))
}

#[tauri::command]
pub fn grading_open(path: String) -> Result<GradingView, String> {
    let path = PathBuf::from(path);
    check_path(&path)?;
    Ok(view(&path, read(&path)?))
}

/// Saves the teacher's mark for one student, leaving the rest of the file as it was.
#[tauri::command]
pub fn grading_mark(path: String, index: usize, mark: Mark) -> Result<(), String> {
    let path = PathBuf::from(path);
    check_path(&path)?;
    let mut file = read(&path)?;
    let student = file.students.get_mut(index).ok_or("grading-unreadable")?;
    student.mark = mark;
    write(&path, &file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbit-grading-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn zip_with(path: &Path, files: &[(&str, &str)]) {
        let mut writer = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, text) in files {
            writer.start_file(*name, SimpleFileOptions::default()).unwrap();
            writer.write_all(text.as_bytes()).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn a_rezipped_delivery_unpacks_without_its_extra_folder_and_never_outside() {
        let dir = temp_dir("extract");
        let zip = dir.join("1_A_B.zip");
        zip_with(
            &zip,
            &[
                ("1_A_B/exam.cbitlog", "x"),
                ("1_A_B/parcial/main.c", "int main(void) { return 0; }"),
                ("1_A_B/parcial/parcial.cbit", "name = \"parcial\""),
                ("1_A_B/../../escaped.txt", "no"),
                ("__MACOSX/1_A_B/._main.c", "junk"),
            ],
        );
        let dest = free_folder(&dir, "1_A_B");
        extract(&zip, &dest).unwrap();
        assert!(dest.join("parcial/main.c").is_file());
        assert!(!dir.join("escaped.txt").exists() && !dir.parent().unwrap().join("escaped.txt").exists());
        assert!(!dest.join("__MACOSX").exists());
        assert_eq!(find_project(&dest), Some(dest.join("parcial/parcial.cbit")));
        assert_eq!(free_folder(&dir, "1_A_B"), dir.join("1_A_B (2)"));
    }

    #[test]
    fn marks_are_saved_and_read_back() {
        let dir = temp_dir("marks");
        let path = dir.join("parcial.cbitgrade");
        let delivery: Delivery = serde_json::from_value(serde_json::json!({
            "file": "1_A_B.zip", "exam": "same", "log": "ok", "brokenLines": 0, "files": "same",
            "code": "AAAA-BBBB-CCCC", "rezipped": false, "entries": [], "error": null
        }))
        .unwrap();
        let file = GradingFile {
            version: 1,
            title: "Parcial".into(),
            end: "2027-04-20 21:00".into(),
            exam: "x.cbitexam".into(),
            students: vec![StudentFile {
                delivery,
                folder: "1_A_B".into(),
                project: Some("1_A_B/parcial/parcial.cbit".into()),
                mark: Mark::default(),
            }],
        };
        write(&path, &file).unwrap();
        let mark = Mark { grade: "8".into(), comment: "Bien".into(), done: true, ignored: false };
        grading_mark(path.to_string_lossy().into_owned(), 0, mark.clone()).unwrap();
        let opened = grading_open(path.to_string_lossy().into_owned()).unwrap();
        assert_eq!(opened.students[0].mark, mark);
        assert_eq!(opened.students[0].project.as_deref(), Some(&*absolute(&dir, "1_A_B/parcial/parcial.cbit")));
    }
}
