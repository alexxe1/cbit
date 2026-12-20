//! Finishing an exam (the .zip the student hands in) and reviewing deliveries (the teacher's side).

use super::log::{self, Entry, Event};
use super::{ExamState, end_session, keys, load_for_review, read_progress, write_progress};
use crate::project::{self, Hidden};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::PoisonError;
use tauri::{AppHandle, Manager, State};
use zip::write::SimpleFileOptions;

const MAX_DEPTH: usize = 8;
const TEXT_EXTENSIONS: &[&str] = &["c", "h", "cpp", "hpp", "cc", "cxx", "hh", "txt", "md", "csv", "cbit"];
/// Copies of the sources in the log stay small: a student's exam, not data files.
const MAX_SNAPSHOT_FILE: u64 = 256 * 1024;
const MAX_SNAPSHOT_TOTAL: usize = 2 * 1024 * 1024;
const MAX_ENTRY: u64 = 32 * 1024 * 1024;

/// What gets handed in from the project folder: what the tree shows, plus the .cbit.
fn project_files(root: &Path) -> Vec<(String, PathBuf)> {
    fn walk(dir: &Path, prefix: &str, hidden: &Hidden, depth: usize, out: &mut Vec<(String, PathBuf)>) {
        let Ok(read) = fs::read_dir(dir) else { return };
        let mut items: Vec<_> = read.filter_map(Result::ok).collect();
        items.sort_by_key(|item| item.file_name());
        for item in items {
            let path = item.path();
            if hidden.hides(&path, depth == 0) {
                continue;
            }
            let name = format!("{prefix}{}", item.file_name().to_string_lossy());
            if path.is_dir() && depth < MAX_DEPTH {
                walk(&path, &format!("{name}/"), hidden, depth + 1, out);
            } else if path.is_file() {
                out.push((name, path));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, "", &Hidden::new(root), 0, &mut out);
    out
}

pub(super) fn file_hashes(root: &Path) -> BTreeMap<String, String> {
    project_files(root)
        .into_iter()
        .filter_map(|(name, path)| fs::read(path).ok().map(|bytes| (name, keys::sha256_hex(&bytes))))
        .collect()
}

pub(super) fn source_texts(root: &Path) -> BTreeMap<String, String> {
    let mut total = 0;
    let mut texts = BTreeMap::new();
    for (name, path) in project_files(root) {
        let small = fs::metadata(&path).is_ok_and(|m| m.len() <= MAX_SNAPSHOT_FILE);
        if !small || !project::has_extension(&path, TEXT_EXTENSIONS) {
            continue;
        }
        let Ok(bytes) = fs::read(&path) else { continue };
        total += bytes.len();
        if total > MAX_SNAPSHOT_TOTAL {
            break;
        }
        texts.insert(name, String::from_utf8_lossy(&bytes).into_owned());
    }
    texts
}

/// The delivery code covers the .cbitexam and every file handed in, not the log (which is sealed).
fn code_for(exam_hash: &str, hashes: &BTreeMap<String, String>) -> String {
    let mut text = format!("exam\t{exam_hash}\n");
    for (name, hash) in hashes {
        text.push_str(&format!("{name}\t{hash}\n"));
    }
    keys::delivery_code(&keys::sha256_hex(text.as_bytes()))
}

/// "Pérez Gómez" -> "Perez_Gomez": the name goes in a file name that has to survive any system.
pub(super) fn file_name_part(text: &str) -> String {
    let folded: String = text
        .trim()
        .chars()
        .map(|c| match keys::fold_accent(c) {
            c if c.is_ascii_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join("_")
}

fn write_zip(dest: &Path, exam_path: &Path, log_path: &Path, project_dir: &Path) -> io::Result<()> {
    let partial = dest.with_extension("zip.partial");
    let result = (|| {
        let mut zip = zip::ZipWriter::new(File::create(&partial)?);
        let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let folder = project_dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        for (name, path) in project_files(project_dir) {
            zip.start_file(format!("{folder}/{name}"), options).map_err(io::Error::other)?;
            io::copy(&mut File::open(path)?, &mut zip)?;
        }
        for path in [exam_path, log_path] {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            zip.start_file(name, options).map_err(io::Error::other)?;
            io::copy(&mut File::open(path)?, &mut zip)?;
        }
        zip.finish().map_err(io::Error::other)?.flush()
    })();
    match result {
        Ok(()) => fs::rename(&partial, dest),
        Err(error) => {
            let _ = fs::remove_file(&partial);
            Err(error)
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finished {
    zip: String,
    code: String,
    finished: String,
}

#[tauri::command]
pub fn exam_finish(
    app: AppHandle,
    state: State<ExamState>,
    id: String,
    last_name: String,
    first_name: String,
    note: String,
) -> Result<Finished, String> {
    let parts = [&id, &last_name, &first_name].map(|p| file_name_part(p));
    if parts.iter().any(String::is_empty) {
        return Err("exam-details".into());
    }
    let mut guard = state.0.lock().unwrap_or_else(PoisonError::into_inner);
    let session = guard.as_mut().ok_or("exam-not-started")?;
    let exam = &session.exam;
    let hashes = file_hashes(&exam.project_dir);
    let code = code_for(&exam.hash, &hashes);
    session.log.write(Event::Finished {
        id: id.trim().into(),
        last_name: last_name.trim().into(),
        first_name: first_name.trim().into(),
        hashes,
        code: code.clone(),
        note: note.trim().into(),
    });

    let name = format!("{}.zip", parts.join("_"));
    let desktop = app.path().desktop_dir().ok().filter(|d| d.is_dir());
    let mut written = None;
    for dir in desktop.iter().chain(std::iter::once(&exam.folder)) {
        let dest = dir.join(&name);
        if write_zip(&dest, &exam.path, session.log.path(), &exam.project_dir).is_ok() {
            written = Some(dest);
            break;
        }
    }
    let zip = written.ok_or("exam-zip")?;

    let finished = log::now();
    let mut progress = read_progress(&app, exam);
    progress.finished = Some(finished.clone());
    progress.code = Some(code.clone());
    write_progress(&app, exam, &progress);
    drop(guard);
    end_session(&state);
    Ok(Finished { zip: zip.to_string_lossy().into_owned(), code, finished })
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct NewExam {
    project_dir: String,
    title: String,
    start: String,
    end: String,
    id_label: String,
    delivery_note: String,
    show_code: bool,
    watchdog: String,
    /// Of the interface: the passphrase's words are in it.
    language: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Created {
    path: String,
    passphrase: String,
}

/// For a teacher: writes the .cbitexam next to the project folder, with a fresh key pair whose
/// passphrase only the teacher gets to see.
#[tauri::command]
pub async fn exam_create(exam: NewExam) -> Result<Created, String> {
    let project_dir = PathBuf::from(&exam.project_dir);
    let has_project = fs::read_dir(&project_dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .any(|item| project::has_extension(&item.path(), &[project::EXTENSION]));
    let folder = project_dir.parent().filter(|_| has_project).ok_or_else(|| format!("exam-project:{}", exam.project_dir))?;
    let project_name = project_dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let file_name = file_name_part(&exam.title);
    if file_name.is_empty() {
        return Err("exam-details".into());
    }
    for time in [&exam.start, &exam.end] {
        super::parse_time(time)?;
    }

    let passphrase = keys::new_passphrase(&exam.language);
    let key = keys::public_key_text(&keys::secret_key(&passphrase).public_key());
    let mut doc = toml_edit::DocumentMut::new();
    doc["title"] = toml_edit::value(exam.title.trim());
    doc["start"] = toml_edit::value(exam.start.trim());
    doc["end"] = toml_edit::value(exam.end.trim());
    doc["project"] = toml_edit::value(project_name);
    if !exam.id_label.trim().is_empty() {
        doc["id_label"] = toml_edit::value(exam.id_label.trim());
    }
    if !exam.delivery_note.trim().is_empty() {
        doc["delivery_note"] = toml_edit::value(exam.delivery_note.trim());
    }
    doc["show_code"] = toml_edit::value(exam.show_code);
    doc["watchdog"] = toml_edit::value(exam.watchdog.trim());
    doc["public_key"] = toml_edit::value(key);

    let path = folder.join(format!("{file_name}.{}", super::EXAM_EXTENSION));
    // Replacing one would lose the passphrase that reads what was already handed in.
    if path.exists() {
        return Err(format!("exam-exists:{}", path.file_name().unwrap_or_default().to_string_lossy()));
    }
    fs::write(&path, doc.to_string()).map_err(|e| e.to_string())?;
    super::load(&path)?; // what it wrote has to open
    Ok(Created { path: path.to_string_lossy().into_owned(), passphrase })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Delivery {
    pub file: String,
    /// "same", "different" or "missing": the .cbitexam inside against the teacher's.
    exam: String,
    /// "ok", "broken" or "missing".
    log: String,
    broken_lines: usize,
    /// "same", "different" or "unknown": the files against what the log saw at the end.
    files: String,
    code: String,
    rezipped: bool,
    entries: Vec<Entry>,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub title: String,
    pub end: String,
    pub deliveries: Vec<Delivery>,
}

struct Unpacked {
    exam: Option<Vec<u8>>,
    log: Option<String>,
    hashes: BTreeMap<String, String>,
    /// Not the zip cbit made: it was unpacked and packed again.
    rezipped: bool,
}

/// Unzipped and zipped again, a delivery usually gains a folder around everything: "x/".
pub(super) fn wrapper<'a>(names: impl Iterator<Item = &'a str> + Clone) -> Option<String> {
    let top = names.clone().find(|name| !skipped(name))?.split_once('/')?.0;
    let top = format!("{top}/");
    let mut all = names.clone().filter(|name| !skipped(name));
    let inside = all.all(|name| name.starts_with(&top));
    let has_log = names.filter_map(|name| name.strip_prefix(&top)).any(|rest| rest == log::LOG_NAME);
    (inside && has_log).then_some(top)
}

/// What the zip tools of macOS and the hidden folders of cbit leave behind.
pub(super) fn skipped(name: &str) -> bool {
    name.starts_with("__MACOSX/") || name.split('/').any(|part| part.starts_with('.'))
}

fn unpack(path: &Path) -> io::Result<Unpacked> {
    let mut archive = zip::ZipArchive::new(File::open(path)?).map_err(io::Error::other)?;
    let mut files = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(io::Error::other)?;
        if entry.is_dir() || entry.size() > MAX_ENTRY {
            continue;
        }
        let name = entry.name().map_err(io::Error::other)?.to_string();
        if skipped(&name) {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        files.push((name, bytes));
    }

    // Unzipped and zipped again, a delivery usually gains a folder around everything.
    let wrapper = files.first().and_then(|(name, _)| name.split_once('/')).map(|(top, _)| format!("{top}/"));
    let rezipped = wrapper.filter(|top| {
        files.iter().all(|(name, _)| name.starts_with(top.as_str()))
            && files.iter().any(|(name, _)| &name[top.len()..] == log::LOG_NAME)
    });

    let mut unpacked = Unpacked { exam: None, log: None, hashes: BTreeMap::new(), rezipped: rezipped.is_some() };
    for (name, bytes) in files {
        let name = rezipped.as_deref().map_or(name.as_str(), |top| &name[top.len()..]);
        match name.split_once('/') {
            Some((_, inner)) => {
                unpacked.hashes.insert(inner.to_string(), keys::sha256_hex(&bytes));
            }
            None if name == log::LOG_NAME => unpacked.log = Some(String::from_utf8_lossy(&bytes).into_owned()),
            None if project::has_extension(Path::new(name), &[super::EXAM_EXTENSION]) => unpacked.exam = Some(bytes),
            None => {}
        }
    }
    Ok(unpacked)
}

pub(super) fn review_one(path: &Path, exam_hash: &str, key: &crypto_box::SecretKey) -> Delivery {
    let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mut delivery = Delivery {
        file,
        exam: "missing".into(),
        log: "missing".into(),
        broken_lines: 0,
        files: "unknown".into(),
        code: String::new(),
        rezipped: false,
        entries: Vec::new(),
        error: None,
    };
    let unpacked = match unpack(path) {
        Ok(unpacked) => unpacked,
        Err(error) => {
            delivery.error = Some(error.to_string());
            return delivery;
        }
    };
    delivery.rezipped = unpacked.rezipped;
    let delivered_exam_hash = unpacked.exam.as_deref().map(keys::sha256_hex);
    if let Some(hash) = &delivered_exam_hash {
        delivery.exam = if hash == exam_hash { "same" } else { "different" }.into();
    }
    delivery.code = code_for(delivered_exam_hash.as_deref().unwrap_or(""), &unpacked.hashes);
    if let Some(text) = &unpacked.log {
        let reading = log::read(text, key);
        delivery.broken_lines = reading.broken.len();
        delivery.log = if reading.broken.is_empty() && !reading.entries.is_empty() { "ok" } else { "broken" }.into();
        let last_hashes = reading.entries.iter().rev().find_map(|entry| match &entry.event {
            Event::Finished { hashes, .. } => Some(hashes),
            _ => None,
        });
        if let Some(hashes) = last_hashes {
            delivery.files = if *hashes == unpacked.hashes { "same" } else { "different" }.into();
        }
        delivery.entries = reading.entries;
    }
    delivery
}

/// `paths`: delivered .zip files, or folders holding them.
pub(super) fn review(original: &str, paths: &[String], passphrase: &str) -> Result<(Review, Vec<PathBuf>), String> {
    let exam = load_for_review(Path::new(original))?;
    let key = keys::secret_key(passphrase);
    if key.public_key() != exam.key {
        return Err("exam-passphrase".into());
    }
    let mut zips: Vec<PathBuf> = Vec::new();
    for path in paths.iter().map(PathBuf::from) {
        if path.is_dir() {
            let mut found: Vec<PathBuf> = fs::read_dir(&path)
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|item| item.path())
                .filter(|p| p.is_file() && project::has_extension(p, &["zip"]))
                .collect();
            found.sort();
            zips.extend(found);
        } else {
            zips.push(path);
        }
    }
    let deliveries = zips.iter().map(|zip| review_one(zip, &exam.hash, &key)).collect();
    let review =
        Review { title: exam.file.title.clone(), end: exam.end.format("%Y-%m-%d %H:%M").to_string(), deliveries };
    Ok((review, zips))
}

#[cfg(test)]
mod tests {
    use super::super::tests::exam_folder;
    use super::super::{Session, load};
    use super::*;
    use crate::exam::log::Log;

    #[test]
    fn names_become_safe_file_names() {
        assert_eq!(file_name_part(" Pérez  Gómez "), "Perez_Gomez");
        assert_eq!(file_name_part("Núñez/../x"), "Nunez_x");
        assert_eq!(file_name_part("  "), "");
    }

    #[test]
    fn a_delivery_reviews_clean_and_edits_after_it_show() {
        let dir = exam_folder("deliver", "2020-01-01 00:00", "2999-01-01 00:00");
        let exam = load(&dir.join("Primer parcial.cbitexam")).unwrap();
        let mut session = Session { log: Log::open(&exam.data_dir(), exam.key.clone()), exam, _watch: None };
        session.log.write(Event::Started { resumed: false, finished_before: None, changed: Vec::new(), late: false, files: BTreeMap::new(), version: "1.5.0".into(), program: String::new() });
        session.log.write(Event::Build { ok: true, files: source_texts(&session.exam.project_dir) });
        let hashes = file_hashes(&session.exam.project_dir);
        assert_eq!(hashes.len(), 2);
        let code = code_for(&session.exam.hash, &hashes);
        session.log.write(Event::Finished {
            id: "40123456".into(),
            last_name: "Pérez".into(),
            first_name: "Juan".into(),
            hashes,
            code: code.clone(),
            note: String::new(),
        });
        let zip = dir.join("40123456_Perez_Juan.zip");
        write_zip(&zip, &session.exam.path, session.log.path(), &session.exam.project_dir).unwrap();

        let key = keys::secret_key("AAAA-BBBB-CCCC-DDDD");
        let delivery = review_one(&zip, &session.exam.hash, &key);
        assert_eq!((&*delivery.exam, &*delivery.log, &*delivery.files), ("same", "ok", "same"));
        assert_eq!(delivery.code, code);
        assert_eq!(delivery.entries.len(), 3);

        // The teacher keeps only the .cbitexam, without the project next to it.
        let alone = dir.join("teacher");
        fs::create_dir_all(&alone).unwrap();
        let original = alone.join("Primer parcial.cbitexam");
        fs::copy(&session.exam.path, &original).unwrap();
        let (review, _) =
            review(&original.to_string_lossy(), &[zip.to_string_lossy().into_owned()], "AAAA-BBBB-CCCC-DDDD").unwrap();
        assert_eq!(review.deliveries[0].log, "ok");

        // The student edits main.c after finishing and zips the folder again.
        fs::write(session.exam.project_dir.join("main.c"), "// changed\n").unwrap();
        write_zip(&zip, &session.exam.path, session.log.path(), &session.exam.project_dir).unwrap();
        let delivery = review_one(&zip, &session.exam.hash, &key);
        assert_eq!(delivery.files, "different");
        assert_ne!(delivery.code, code);

        // Or unpacks the zip, which wraps it all in a folder, and packs that folder again.
        let rezipped = dir.join("rezipped.zip");
        let mut original = zip::ZipArchive::new(File::open(&zip).unwrap()).unwrap();
        let mut writer = zip::ZipWriter::new(File::create(&rezipped).unwrap());
        for i in 0..original.len() {
            let mut entry = original.by_index(i).unwrap();
            let name = format!("40123456_Perez_Juan/{}", entry.name().unwrap());
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            writer.start_file(name, SimpleFileOptions::default()).unwrap();
            io::Write::write_all(&mut writer, &bytes).unwrap();
        }
        writer.start_file("40123456_Perez_Juan/.DS_Store", SimpleFileOptions::default()).unwrap();
        writer.finish().unwrap();
        let delivery = review_one(&rezipped, &session.exam.hash, &key);
        assert_eq!((&*delivery.exam, &*delivery.log, &*delivery.files), ("same", "ok", "different"));
        assert!(delivery.rezipped);
        // Grading unpacks both into a folder of the teacher's, each with its project found.
        let folder = dir.join("grading");
        let original = session.exam.path.to_string_lossy().into_owned();
        let view = tauri::async_runtime::block_on(super::super::grading::grading_create(
            original.clone(),
            vec![zip.to_string_lossy().into_owned(), rezipped.to_string_lossy().into_owned()],
            "AAAA-BBBB-CCCC-DDDD".into(),
            folder.to_string_lossy().into_owned(),
        ))
        .unwrap();
        let json = serde_json::to_value(&view).unwrap();
        for student in json["students"].as_array().unwrap() {
            assert!(Path::new(student["project"].as_str().unwrap()).is_file());
        }
        let again = tauri::async_runtime::block_on(super::super::grading::grading_create(
            original,
            vec![zip.to_string_lossy().into_owned()],
            "AAAA-BBBB-CCCC-DDDD".into(),
            folder.to_string_lossy().into_owned(),
        ));
        assert!(matches!(again, Err(e) if e.starts_with("grading-exists")));
    }

    #[test]
    fn a_created_exam_opens_and_its_passphrase_reads_its_log() {
        let dir = exam_folder("create", "2027-04-20 19:00", "2027-04-20 21:00");
        let exam = NewExam {
            project_dir: dir.join("parcial1").to_string_lossy().into_owned(),
            title: "Segundo parcial".into(),
            start: "2027-06-01 19:00".into(),
            end: "2027-06-01 21:00".into(),
            id_label: "Legajo".into(),
            delivery_note: "Súbelo al campus \"Tarea 2\".".into(),
            show_code: false,
            watchdog: "simulate".into(),
            language: "es".into(),
        };
        let again = exam.clone();
        let created = tauri::async_runtime::block_on(exam_create(exam)).unwrap();
        let loaded = load(Path::new(&created.path)).unwrap();
        assert!(!loaded.file.show_code);
        assert_eq!(created.passphrase.split(' ').count(), 5);
        let second = tauri::async_runtime::block_on(exam_create(again));
        assert!(matches!(second, Err(e) if e.starts_with("exam-exists:")));
        assert_eq!(loaded.file.id_label, "Legajo");
        assert_eq!(loaded.file.delivery_note, "Súbelo al campus \"Tarea 2\".");
        assert_eq!(keys::secret_key(&created.passphrase).public_key(), loaded.key);
    }
}
