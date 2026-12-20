//! The exam log: one sealed entry per line. Each entry carries the hash of the line before it, so
//! removing or reordering lines shows. Once written, not even this cbit can read a line back.

use super::keys;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use crypto_box::{PublicKey, SecretKey};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

pub const LOG_NAME: &str = "exam.cbitlog";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// Left from the start screen without starting.
    Quit,
    Started {
        resumed: bool,
        /// When it had already been finished on this computer.
        finished_before: Option<String>,
        /// Files changed while cbit was closed.
        changed: Vec<String>,
        /// Started after the end time, as agreed with the teacher.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        late: bool,
        /// The changed files as they were found, to compare with the copy from before.
        #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
        files: BTreeMap<String, String>,
        /// Which cbit ran it: version and program file (the portable one, or one installed).
        #[serde(default, skip_serializing_if = "String::is_empty")]
        version: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        program: String,
    },
    /// cbit closing mid-exam, with a copy of the sources: what changes before it opens again shows.
    Suspended { files: BTreeMap<String, String> },
    Closed { program: String, title: String, forced: bool },
    /// Still open after being forced: Windows doesn't let cbit end it (run as administrator).
    NotClosed { program: String, title: String },
    /// Simulation mode: what would have been closed.
    WouldClose { program: String, title: String },
    /// The sources at each build: a `fopen("D:\\notes.txt")` shows even if it's gone later.
    Build { ok: bool, files: BTreeMap<String, String> },
    Finished {
        id: String,
        last_name: String,
        first_name: String,
        hashes: BTreeMap<String, String>,
        code: String,
        /// What the student wants the teacher to know, such as a late start agreed in class.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        note: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub n: u64,
    pub time: String,
    pub prev: String,
    #[serde(flatten)]
    pub event: Event,
}

pub struct Log {
    path: PathBuf,
    key: PublicKey,
    prev: String,
    next: u64,
}

pub fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

impl Log {
    /// Appends to the log in `folder`, continuing its chain if it exists.
    pub fn open(folder: &Path, key: PublicKey) -> Self {
        let path = folder.join(LOG_NAME);
        let text = fs::read_to_string(&path).unwrap_or_default();
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        let prev = lines.last().map(|l| keys::sha256_hex(l.trim().as_bytes())).unwrap_or_default();
        Self { path, key, prev, next: lines.len() as u64 }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn write(&mut self, event: Event) {
        let entry = Entry { n: self.next, time: now(), prev: self.prev.clone(), event };
        let json = serde_json::to_vec(&entry).expect("entries serialize");
        let line = STANDARD.encode(keys::seal(&self.key, &json));
        if let Some(dir) = self.path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let written = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .and_then(|mut file| writeln!(file, "{line}"));
        if written.is_ok() {
            self.prev = keys::sha256_hex(line.as_bytes());
            self.next += 1;
        }
    }
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Reading {
    pub entries: Vec<Entry>,
    /// Lines that don't decrypt, or whose chain doesn't match the line before: edited or out of place.
    pub broken: Vec<u64>,
}

pub fn read(text: &str, key: &SecretKey) -> Reading {
    let mut reading = Reading { entries: Vec::new(), broken: Vec::new() };
    let mut prev = String::new();
    for (n, line) in text.lines().map(str::trim).filter(|l| !l.is_empty()).enumerate() {
        let entry = STANDARD
            .decode(line)
            .ok()
            .and_then(|bytes| key.unseal(&bytes).ok())
            .and_then(|json| serde_json::from_slice::<Entry>(&json).ok());
        match entry {
            Some(entry) if entry.prev == prev && entry.n == n as u64 => reading.entries.push(entry),
            Some(entry) => {
                reading.broken.push(n as u64);
                reading.entries.push(entry);
            }
            None => reading.broken.push(n as u64),
        }
        prev = keys::sha256_hex(line.as_bytes());
    }
    reading
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cbit-exam-log-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn closed(program: &str) -> Event {
        Event::Closed { program: program.into(), title: String::new(), forced: false }
    }

    #[test]
    fn entries_read_back_with_the_passphrase_only() {
        let dir = folder("read");
        let secret = keys::secret_key("AAAA-BBBB-CCCC-DDDD");
        let mut log = Log::open(&dir, secret.public_key());
        log.write(closed("chrome.exe"));
        // cbit restarted: the chain goes on.
        let mut log = Log::open(&dir, secret.public_key());
        log.write(Event::Quit);
        let text = fs::read_to_string(log.path()).unwrap();
        assert!(!text.contains("chrome"));

        let reading = read(&text, &secret);
        assert!(reading.broken.is_empty());
        assert_eq!(reading.entries.len(), 2);
        assert_eq!(reading.entries[0].event, closed("chrome.exe"));
        assert!(read(&text, &keys::secret_key("AAAA-BBBB-CCCC-DDDE")).entries.is_empty());
    }

    #[test]
    fn removed_or_edited_lines_show() {
        let dir = folder("broken");
        let secret = keys::secret_key("AAAA-BBBB-CCCC-DDDD");
        let mut log = Log::open(&dir, secret.public_key());
        for program in ["a.exe", "b.exe", "c.exe"] {
            log.write(closed(program));
        }
        let text = fs::read_to_string(log.path()).unwrap();
        let lines: Vec<&str> = text.lines().collect();

        let without_middle = format!("{}\n{}\n", lines[0], lines[2]);
        assert_eq!(read(&without_middle, &secret).broken, vec![1]);

        let mut edited = lines[1].to_string();
        edited.replace_range(10..11, if &edited[10..11] == "A" { "B" } else { "A" });
        let tampered = format!("{}\n{edited}\n{}\n", lines[0], lines[2]);
        assert_eq!(read(&tampered, &secret).broken, vec![1, 2]);
    }
}
