//! Whatever was copied before the exam stays out of it, the Win+V history included.

#[cfg(windows)]
pub fn clear() {
    // A thread of its own: WinRT needs COM set up, and the main thread mustn't wait on it.
    std::thread::spawn(|| {
        use windows::ApplicationModel::DataTransfer::Clipboard;
        use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
        // SAFETY: plain COM setup for this thread.
        if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_err() {
            return;
        }
        let _ = Clipboard::Clear();
        let _ = Clipboard::ClearHistory();
        // ClearHistory leaves pinned items, so those go one by one.
        let Ok(items) = Clipboard::GetHistoryItemsAsync().and_then(|op| op.join()).and_then(|result| result.Items())
        else {
            return;
        };
        for index in (0..items.Size().unwrap_or(0)).rev() {
            if let Ok(item) = items.GetAt(index) {
                let _ = Clipboard::DeleteItemFromHistory(&item);
            }
        }
    });
}

#[cfg(not(windows))]
pub fn clear() {}
