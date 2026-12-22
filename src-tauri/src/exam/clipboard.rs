//! Whatever was copied before the exam stays out of it, the Win+V history included.

/// `log_dir` gets a line with how it went, for when the history isn't cleared on some computer.
#[cfg(windows)]
pub fn clear(log_dir: std::path::PathBuf) {
    // A thread of its own: the main thread mustn't wait on the clipboard.
    std::thread::spawn(move || {
        use windows::Win32::System::WinRT::{RO_INIT_SINGLETHREADED, RoInitialize};
        // The clipboard is OLE underneath, which needs a single-threaded apartment.
        // SAFETY: plain COM setup for this thread.
        let report = match unsafe { RoInitialize(RO_INIT_SINGLETHREADED) } {
            Err(error) => format!("RoInitialize: {error}"),
            Ok(()) => clear_all(),
        };
        note(&log_dir, &report);
    });
}

#[cfg(windows)]
fn clear_all() -> String {
    use windows::ApplicationModel::DataTransfer::{Clipboard, ClipboardHistoryItemsResultStatus};
    // Another program may be holding the clipboard open for a moment.
    let mut cleared = Clipboard::Clear();
    for _ in 0..5 {
        if cleared.is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        cleared = Clipboard::Clear();
    }
    let mut report = format!("Clear: {:?}", cleared.err());
    // Windows can be slow to let go of the newest item; a few tries.
    for attempt in 1..=3 {
        report += &format!("; #{attempt} ClearHistory: {:?}", Clipboard::ClearHistory());
        // ClearHistory leaves pinned items, so those go one by one.
        match Clipboard::GetHistoryItemsAsync().and_then(|op| op.join()) {
            Err(error) => report += &format!(", items: {error}"),
            Ok(result) => {
                let status = result.Status().unwrap_or(ClipboardHistoryItemsResultStatus::AccessDenied);
                if status != ClipboardHistoryItemsResultStatus::Success {
                    report += &format!(", items: {status:?}");
                    break;
                }
                let Ok(items) = result.Items() else { break };
                let count = items.Size().unwrap_or(0);
                report += &format!(", left: {count}");
                if count == 0 {
                    break;
                }
                for index in (0..count).rev() {
                    if let Ok(item) = items.GetAt(index) {
                        let _ = Clipboard::DeleteItemFromHistory(&item);
                    }
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    report
}

#[cfg(windows)]
fn note(log_dir: &std::path::Path, report: &str) {
    use std::io::Write;
    let _ = std::fs::create_dir_all(log_dir);
    if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(log_dir.join("cbit.log")) {
        let _ = writeln!(log, "[{}] exam clipboard: {report}", chrono::Local::now().format("%F %T"));
    }
}

#[cfg(not(windows))]
pub fn clear(_log_dir: std::path::PathBuf) {}
