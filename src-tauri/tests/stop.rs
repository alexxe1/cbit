//! Runs cbit's real console runner with a program stuck in a loop, then stops it.

#![cfg(target_os = "linux")]

use cbit_lib::runner::{is_program_running, stop_program, RUN_FLAG};
use std::process::{Command, Stdio};
use std::time::Duration;

#[test]
fn stop_closes_the_program_and_its_runner() {
    if Command::new("gcc").arg("--version").output().is_err() {
        return; // gcc not installed
    }
    let dir = std::env::temp_dir().join(format!("cbit-stop-it-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("loop.c");
    let program = dir.join("loop");
    std::fs::write(&source, "int main(void) { while (1) {} }\n").unwrap();
    assert!(Command::new("gcc").arg(&source).arg("-o").arg(&program).status().unwrap().success());
    let program_path = program.to_string_lossy().into_owned();

    // What the terminal window would run.
    let mut runner = Command::new(env!("CARGO_BIN_EXE_cbit"))
        .args([RUN_FLAG, &program_path, "done", "Press Enter"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert!(is_program_running(program_path.clone()));

    assert_eq!(stop_program(program_path.clone()), 2); // the program and the runner

    let status = runner.wait().unwrap();
    assert!(!status.success(), "the runner was killed, not left waiting for Enter");
    assert!(!is_program_running(program_path));
    std::fs::remove_dir_all(dir).unwrap();
}
