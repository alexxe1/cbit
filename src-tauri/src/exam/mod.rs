//! Exam mode: a .cbitexam file next to a project turns cbit into an exam environment. It never
//! starts on its own: the student sees what will happen and chooses to start.

mod clipboard;
pub mod delivery;
pub mod grading;
mod keys;
mod log;
mod watchdog;

use crate::project::{self, EXTENSION};
use chrono::NaiveDateTime;
use crypto_box::PublicKey;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError, RwLock};
use tauri::{AppHandle, Manager, State};

use log::{Event, Log};

pub const EXAM_EXTENSION: &str = "cbitexam";
const TIME_FORMAT: &str = "%Y-%m-%d %H:%M";
const STATE_FILE: &str = "exams.json";
/// Inside the project, hidden from the tree (a dot folder): what cbit keeps for itself.
const DATA_DIR: &str = ".cbit-exam";
const LOCAL_STATE_FILE: &str = "state.json";

/// What the teacher writes. Everything the student reads comes from here, so nothing in cbit is
/// tied to one university.
#[derive(Debug, Deserialize)]
struct ExamFile {
    title: String,
    #[serde(default)]
    subtitle: String,
    start: String,
    end: String,
    /// The project folder, next to the .cbitexam.
    project: String,
    public_key: String,
    #[serde(default)]
    delivery_note: String,
    #[serde(default)]
    id_label: String,
    #[serde(default = "yes")]
    show_code: bool,
    /// "close" (the default), "simulate" or "off".
    #[serde(default)]
    watchdog: String,
}

impl Exam {
    fn data_dir(&self) -> PathBuf {
        self.project_dir.join(DATA_DIR)
    }
}

fn yes() -> bool {
    true
}

/// A .cbitexam that was read and checked.
struct Exam {
    path: PathBuf,
    folder: PathBuf,
    project_dir: PathBuf,
    project_file: PathBuf,
    /// Hash of the .cbitexam: names the exam in the saved state, and goes in the delivery.
    hash: String,
    key: PublicKey,
    start: NaiveDateTime,
    end: NaiveDateTime,
    watchdog: watchdog::Mode,
    file: ExamFile,
}

pub(crate) fn parse_time(text: &str) -> Result<NaiveDateTime, String> {
    NaiveDateTime::parse_from_str(text.trim(), TIME_FORMAT).map_err(|_| format!("exam-time:{text}"))
}

fn load(path: &Path) -> Result<Exam, String> {
    load_with(path, true)
}

/// Reviewing deliveries only needs the exam's key, times and hash: the teacher may keep the
/// .cbitexam without the project next to it.
fn load_for_review(path: &Path) -> Result<Exam, String> {
    load_with(path, false)
}

fn load_with(path: &Path, needs_project: bool) -> Result<Exam, String> {
    let bytes = fs::read(path).map_err(|_| "exam-unreadable".to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let file: ExamFile = toml::from_str(&text).map_err(|e| {
        let line = e.span().map_or(1, |span| text.as_bytes()[..span.start.min(text.len())].iter().filter(|&&b| b == b'\n').count() + 1);
        format!("exam-syntax:{line}:{}", e.message())
    })?;
    let (start, end) = (parse_time(&file.start)?, parse_time(&file.end)?);
    if end <= start {
        return Err(format!("exam-time:{}", file.end));
    }
    let key = keys::parse_public_key(&file.public_key).ok_or("exam-key")?;
    let watchdog = watchdog::Mode::parse(&file.watchdog).ok_or_else(|| format!("exam-watchdog:{}", file.watchdog))?;
    let folder = path.parent().ok_or("exam-unreadable")?.to_path_buf();
    let relative = Path::new(file.project.trim());
    let inside = relative.components().all(|c| matches!(c, std::path::Component::Normal(_)));
    if !inside || relative.as_os_str().is_empty() {
        return Err(format!("exam-project:{}", file.project));
    }
    let mut project_dir = folder.join(relative);
    // The .cbitexam may also sit inside the project folder itself.
    if !project_dir.is_dir() && folder.file_name() == Some(relative.as_os_str()) {
        project_dir = folder.clone();
    }
    let project_file = fs::read_dir(&project_dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|item| item.path())
        .find(|p| project::has_extension(p, &[EXTENSION]));
    let project_file = match project_file {
        Some(found) => found,
        None if !needs_project => PathBuf::new(),
        None => return Err(format!("exam-project:{}", file.project)),
    };
    Ok(Exam { path: path.to_path_buf(), folder, project_dir, project_file, hash: keys::sha256_hex(&bytes), key, start, end, watchdog, file })
}

/// Saved per exam, in cbit's data folder and next to the .cbitexam. Never blocks anything: another
/// student may sit the same exam on this computer later. It only gets noted in the log.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Progress {
    started: Option<String>,
    finished: Option<String>,
    code: Option<String>,
    /// File hashes when cbit last closed during the exam, to spot edits made in between.
    files: BTreeMap<String, String>,
    /// For the finish screen after cbit closed and opened again.
    #[serde(default)]
    last_build: Option<LastBuild>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LastBuild {
    time: String,
    ok: bool,
}

fn state_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|dir| dir.join(STATE_FILE))
}

fn read_progress(app: &AppHandle, exam: &Exam) -> Progress {
    let saved: Option<Progress> = state_path(app)
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<BTreeMap<String, Progress>>(&text).ok())
        .and_then(|mut all| all.remove(&exam.hash));
    let local: Option<Progress> = fs::read_to_string(exam.data_dir().join(LOCAL_STATE_FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok());
    // Whichever says more: a profile reset loses one, a fresh copy of the folder the other.
    match (saved, local) {
        (Some(a), Some(b)) => if b.finished.is_some() && a.finished.is_none() { b } else { a },
        (a, b) => a.or(b).unwrap_or_default(),
    }
}

fn write_progress(app: &AppHandle, exam: &Exam, progress: &Progress) {
    if let Some(path) = state_path(app) {
        let mut all: BTreeMap<String, Progress> =
            fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        all.insert(exam.hash.clone(), progress.clone());
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(&path, serde_json::to_string_pretty(&all).unwrap_or_default());
    }
    let _ = fs::create_dir_all(exam.data_dir());
    let _ = fs::write(exam.data_dir().join(LOCAL_STATE_FILE), serde_json::to_string_pretty(progress).unwrap_or_default());
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamInfo {
    path: String,
    title: String,
    subtitle: String,
    start: String,
    end: String,
    now: String,
    /// "waiting", "open" or "ended".
    status: &'static str,
    started: Option<String>,
    finished: Option<String>,
    code: Option<String>,
    project_file: String,
    project_name: String,
    delivery_note: String,
    id_label: String,
    show_code: bool,
    last_build: Option<LastBuild>,
    /// The watchdog closes other programs (not only simulating, or off).
    closes_programs: bool,
}

fn info(exam: &Exam, progress: &Progress) -> ExamInfo {
    let now = chrono::Local::now().naive_local();
    let status = if now < exam.start {
        "waiting"
    } else if now < exam.end {
        "open"
    } else {
        "ended"
    };
    ExamInfo {
        path: exam.path.to_string_lossy().into_owned(),
        title: exam.file.title.clone(),
        subtitle: exam.file.subtitle.clone(),
        start: exam.start.format("%Y-%m-%d %H:%M").to_string(),
        end: exam.end.format("%Y-%m-%d %H:%M").to_string(),
        now: now.format("%Y-%m-%d %H:%M:%S").to_string(),
        status,
        started: progress.started.clone(),
        finished: progress.finished.clone(),
        code: progress.code.clone(),
        project_file: exam.project_file.to_string_lossy().into_owned(),
        project_name: exam.file.project.clone(),
        delivery_note: exam.file.delivery_note.clone(),
        id_label: exam.file.id_label.clone(),
        show_code: exam.file.show_code,
        last_build: progress.last_build.clone(),
        closes_programs: exam.watchdog == watchdog::Mode::Close,
    }
}

/// The exam in progress. The project folder is all the student can reach while it lasts.
struct Session {
    exam: Exam,
    log: Log,
    /// Stops when the session ends.
    _watch: Option<watchdog::Watch>,
}

#[derive(Default)]
pub struct ExamState(Mutex<Option<Session>>);

static ACTIVE_ROOT: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Refuses paths outside the exam's project folder while an exam is on.
pub fn check_path(path: &Path) -> Result<(), String> {
    let root = ACTIVE_ROOT.read().unwrap_or_else(PoisonError::into_inner);
    let Some(root) = root.as_ref() else {
        return Ok(());
    };
    // The file may not exist yet: its closest existing folder decides.
    let existing = path.ancestors().find_map(|p| fs::canonicalize(p).ok());
    match existing {
        Some(real) if real.starts_with(root) => Ok(()),
        _ => Err("exam-outside".to_string()),
    }
}

pub fn is_active() -> bool {
    ACTIVE_ROOT.read().unwrap_or_else(PoisonError::into_inner).is_some()
}

/// A .cbitexam given on the command line, or the only one next to cbit (a portable exam folder),
/// in the folder above it, or inside one of that folder's folders (the project's own).
#[tauri::command]
pub fn exam_find() -> Option<String> {
    let from_args = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .find(|p| project::has_extension(p, &[EXAM_EXTENSION]) && p.is_file());
    if let Some(path) = from_args {
        return Some(path.to_string_lossy().into_owned());
    }
    let exe = std::env::current_exe().ok()?;
    let here = exe.parent()?;
    let above = here.parent()?;
    let inside: Vec<PathBuf> = entries(above).filter(|p| p.is_dir() && p != here).flat_map(|d| exams_in(&d)).collect();
    for found in [exams_in(here), exams_in(above), inside] {
        if let [only] = found.as_slice() {
            return Some(only.to_string_lossy().into_owned());
        }
    }
    None
}

/// How long before the start an exam's project already opens as the exam: a student at the lab
/// computer early shouldn't get the project in normal mode.
const OPENS_AS_EXAM_BEFORE: chrono::TimeDelta = chrono::TimeDelta::minutes(60);

/// The .cbitexam a project belongs to, if that exam is about to start, on, or was started here and
/// not handed in: then the project only opens as the exam, whichever file was double-clicked. Days
/// before, the teacher can still open it to prepare it.
#[tauri::command]
pub fn exam_for_project(app: AppHandle, project_file: String) -> Option<String> {
    let project_dir = Path::new(&project_file).parent()?;
    let own = fs::canonicalize(project_dir).ok()?;
    let candidates = exams_in(project_dir).into_iter().chain(project_dir.parent().map(exams_in).unwrap_or_default());
    let now = chrono::Local::now().naive_local();
    candidates
        .filter_map(|path| load(&path).ok())
        .filter(|exam| fs::canonicalize(&exam.project_dir).is_ok_and(|dir| dir == own))
        .find(|exam| opens_as_exam(exam, &read_progress(&app, exam), now))
        .map(|exam| exam.path.to_string_lossy().into_owned())
}

fn opens_as_exam(exam: &Exam, progress: &Progress, now: NaiveDateTime) -> bool {
    let in_progress = progress.started.is_some() && progress.finished.is_none();
    in_progress || (now >= exam.start - OPENS_AS_EXAM_BEFORE && now < exam.end)
}

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir).into_iter().flatten().filter_map(Result::ok).map(|item| item.path())
}

fn exams_in(dir: &Path) -> Vec<PathBuf> {
    entries(dir).filter(|p| project::has_extension(p, &[EXAM_EXTENSION]) && p.is_file()).collect()
}

#[tauri::command]
pub fn exam_load(app: AppHandle, path: String) -> Result<ExamInfo, String> {
    let exam = load(Path::new(&path))?;
    Ok(info(&exam, &read_progress(&app, &exam)))
}

/// Starts the exam, or picks it up again after cbit closed. Once its time is over, a new start
/// needs `late`, which goes into the log for the teacher.
#[tauri::command]
pub fn exam_start(app: AppHandle, state: State<ExamState>, path: String, late_allowed: bool) -> Result<ExamInfo, String> {
    let exam = load(Path::new(&path))?;
    let mut progress = read_progress(&app, &exam);
    let now = chrono::Local::now().naive_local();
    let resumed = progress.started.is_some() && progress.finished.is_none();
    if now < exam.start {
        return Err("exam-waiting".into());
    }
    let late = now >= exam.end && !resumed;
    if late && !late_allowed {
        return Err("exam-ended".into());
    }

    let changed = if resumed {
        let current = delivery::file_hashes(&exam.project_dir);
        changed_files(&progress.files, &current)
    } else {
        Vec::new()
    };
    let finished_before = if resumed { None } else { progress.finished.clone() };
    if !resumed {
        progress = Progress { started: Some(log::now()), ..Progress::default() };
    }
    progress.files = delivery::file_hashes(&exam.project_dir);
    write_progress(&app, &exam, &progress);

    let mut log = Log::open(&exam.data_dir(), exam.key.clone());
    let files = delivery::source_texts(&exam.project_dir).into_iter().filter(|(name, _)| changed.contains(name)).collect();
    let version = app.package_info().version.to_string();
    let program = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    log.write(Event::Started { resumed, finished_before, changed, late, files, version, program });
    let root = fs::canonicalize(&exam.project_dir).map_err(|e| e.to_string())?;
    *ACTIVE_ROOT.write().unwrap_or_else(PoisonError::into_inner) = Some(root);
    let result = info(&exam, &progress);
    // Also when resuming: anything could have been copied while cbit was closed.
    clipboard::clear(app.path().app_log_dir().unwrap_or_default());
    let watch = watchdog::start(app.clone(), exam.watchdog, exam.project_dir.clone());
    *state.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(Session { exam, log, _watch: watch });
    Ok(result)
}

fn changed_files(before: &BTreeMap<String, String>, after: &BTreeMap<String, String>) -> Vec<String> {
    let mut names: Vec<String> = after
        .iter()
        .filter(|(name, hash)| before.get(*name) != Some(*hash))
        .map(|(name, _)| name.clone())
        .chain(before.keys().filter(|name| !after.contains_key(*name)).cloned())
        .collect();
    names.sort();
    names
}

/// Leaving from the start screen goes in the log too.
#[tauri::command]
pub fn exam_quit(path: String) -> Result<(), String> {
    let exam = load(Path::new(&path))?;
    Log::open(&exam.data_dir(), exam.key.clone()).write(Event::Quit);
    Ok(())
}

/// After each build: a copy of the sources goes in the log.
#[tauri::command]
pub fn exam_build(app: AppHandle, state: State<ExamState>, ok: bool) {
    if let Some(session) = state.0.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
        let files = delivery::source_texts(&session.exam.project_dir);
        session.log.write(Event::Build { ok, files });
        let mut progress = read_progress(&app, &session.exam);
        progress.last_build = Some(LastBuild { time: chrono::Local::now().naive_local().format("%Y-%m-%d %H:%M:%S").to_string(), ok });
        write_progress(&app, &session.exam, &progress);
    }
}

/// cbit is closing mid-exam: remember the files, to spot edits before it opens again.
#[tauri::command]
pub fn exam_suspend(app: AppHandle, state: State<ExamState>) {
    if let Some(session) = state.0.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
        session.log.write(Event::Suspended { files: delivery::source_texts(&session.exam.project_dir) });
        remember_files(&app, &session.exam);
    }
}

/// cbit changed a file of the exam: its new hash is the one to compare with on the next start.
/// Without this, if cbit is killed instead of closed, its own edits would look made from outside.
pub fn files_changed() {
    let Some(app) = APP.get() else { return };
    let state = app.state::<ExamState>();
    if let Some(session) = state.0.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
        remember_files(app, &session.exam);
    }
}

/// Set once at startup, so file commands can reach the exam state without an AppHandle of their own.
static APP: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();

pub fn init(app: &AppHandle) {
    let _ = APP.set(app.clone());
}

fn remember_files(app: &AppHandle, exam: &Exam) {
    let mut progress = read_progress(app, exam);
    progress.files = delivery::file_hashes(&exam.project_dir);
    write_progress(app, exam, &progress);
}

fn end_session(state: &ExamState) -> Option<Session> {
    *ACTIVE_ROOT.write().unwrap_or_else(PoisonError::into_inner) = None;
    state.0.lock().unwrap_or_else(PoisonError::into_inner).take()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn exam_folder(name: &str, start: &str, end: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbit-exam-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("parcial1")).unwrap();
        fs::write(dir.join("parcial1/parcial1.cbit"), "name = \"parcial1\"\n").unwrap();
        fs::write(dir.join("parcial1/main.c"), "int main(void) { return 0; }\n").unwrap();
        let key = keys::public_key_text(&keys::secret_key("AAAA-BBBB-CCCC-DDDD").public_key());
        let text = format!(
            "title = \"Primer parcial\"\nstart = \"{start}\"\nend = \"{end}\"\nproject = \"parcial1\"\npublic_key = \"{key}\"\n"
        );
        fs::write(dir.join("Primer parcial.cbitexam"), text).unwrap();
        dir
    }

    #[test]
    fn a_syntax_error_says_its_line() {
        let dir = crate::build::tests::temp_dir("exam-syntax");
        let path = dir.join("roto.cbitexam");
        fs::write(&path, "title = \"Parcial\"\nesto no es TOML\n").unwrap();
        let error = load(&path).err().unwrap();
        assert!(error.starts_with("exam-syntax:2:"), "{error}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_project_opens_as_its_exam_only_around_it_or_while_unfinished() {
        let dir = exam_folder("opens", "2030-05-10 19:00", "2030-05-10 21:00");
        let exam = load(&dir.join("Primer parcial.cbitexam")).unwrap();
        let at = |text: &str| parse_time(text).unwrap();
        let fresh = Progress::default();
        assert!(!opens_as_exam(&exam, &fresh, at("2030-05-08 10:00")), "the teacher prepares it days before");
        assert!(opens_as_exam(&exam, &fresh, at("2030-05-10 18:30")));
        assert!(opens_as_exam(&exam, &fresh, at("2030-05-10 20:00")));
        assert!(!opens_as_exam(&exam, &fresh, at("2030-05-10 21:30")));
        let unfinished = Progress { started: Some("2030-05-10 19:05:00".into()), ..Progress::default() };
        assert!(opens_as_exam(&exam, &unfinished, at("2030-05-11 09:00")));
        let finished = Progress { finished: Some("2030-05-10 20:40:00".into()), ..unfinished };
        assert!(!opens_as_exam(&exam, &finished, at("2030-05-11 09:00")));
    }

    #[test]
    fn a_valid_exam_loads() {
        let dir = exam_folder("valid", "2027-04-20 19:00", "2027-04-20 21:00");
        let exam = load(&dir.join("Primer parcial.cbitexam")).unwrap();
        assert_eq!(exam.file.title, "Primer parcial");
        assert!(exam.file.show_code);
        assert!(exam.project_file.ends_with("parcial1/parcial1.cbit"));
    }

    #[test]
    fn an_exam_file_inside_its_project_folder_loads() {
        let dir = exam_folder("inside", "2027-04-20 19:00", "2027-04-20 21:00");
        let moved = dir.join("parcial1/Primer parcial.cbitexam");
        fs::rename(dir.join("Primer parcial.cbitexam"), &moved).unwrap();
        let exam = load(&moved).unwrap();
        assert_eq!(exam.project_dir, dir.join("parcial1"));
    }

    #[test]
    fn mistakes_in_the_exam_file_are_reported() {
        let dir = exam_folder("bad-time", "20/04/2027 19:00", "2027-04-20 21:00");
        let error = load(&dir.join("Primer parcial.cbitexam")).err().unwrap();
        assert!(error.starts_with("exam-time"), "{error}");

        let dir = exam_folder("reversed", "2027-04-20 21:00", "2027-04-20 19:00");
        assert!(load(&dir.join("Primer parcial.cbitexam")).is_err());

        let dir = exam_folder("outside", "2027-04-20 19:00", "2027-04-20 21:00");
        let path = dir.join("Primer parcial.cbitexam");
        let text = fs::read_to_string(&path).unwrap().replace("\"parcial1\"", "\"../parcial1\"");
        fs::write(&path, text).unwrap();
        assert!(load(&path).err().unwrap().starts_with("exam-project"));
    }

    #[test]
    fn changed_files_lists_edits_additions_and_removals() {
        let before = BTreeMap::from([("a.c".to_string(), "1".to_string()), ("b.c".to_string(), "2".to_string())]);
        let after = BTreeMap::from([("a.c".to_string(), "1".to_string()), ("b.c".to_string(), "3".to_string()), ("c.c".to_string(), "4".to_string())]);
        assert_eq!(changed_files(&before, &after), vec!["b.c", "c.c"]);
        assert_eq!(changed_files(&after, &before), vec!["b.c", "c.c"]);
    }
}
