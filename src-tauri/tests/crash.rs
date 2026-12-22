//! The panic hook: a crash leaves its report where the crash window and a tester can find it.
//! In its own test binary, since the hook replaces the process-wide one.

use cbit_lib::crash;

#[test]
fn a_panic_writes_the_report() {
    let dir = std::env::temp_dir().join(format!("cbit-crash-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crash::install(dir.clone());

    let crashed = std::thread::spawn(|| panic!("terminal session vanished")).join();
    assert!(crashed.is_err());

    let last = std::fs::read_to_string(dir.join("last-crash.txt")).unwrap();
    assert!(last.starts_with(&format!("cbit {} crashed", env!("CARGO_PKG_VERSION"))), "{last}");
    assert!(last.contains("terminal session vanished"));
    assert!(last.replace('\\', "/").contains("tests/crash.rs"), "says where it happened: {last}");
    let log = std::fs::read_to_string(dir.join("cbit.log")).unwrap();
    assert!(log.contains("terminal session vanished"));
    std::fs::remove_dir_all(dir).unwrap();
}
