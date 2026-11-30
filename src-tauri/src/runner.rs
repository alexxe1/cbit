//! Runs the user's program in its own terminal window, like Code::Blocks' console runner:
//! after the program exits it prints the exit code and execution time and waits for Enter,
//! so the window doesn't vanish before the student can read the output.
//!
//! cbit's own executable doubles as the runner: `cbit --cbit-run <program> <finished> <press-enter>`.

use std::ffi::OsString;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::Command;
use std::time::Instant;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

pub const RUN_FLAG: &str = "--cbit-run";

/// "Process returned {code} ({hex})   execution time: {time} s"
fn finished_message(template: &str, code: i32, seconds: f64) -> String {
    template
        .replace("{code}", &code.to_string())
        .replace("{hex}", &format!("0x{:X}", code as u32))
        .replace("{time}", &format!("{seconds:.3}"))
}

/// Entry point when cbit is started with RUN_FLAG. Returns the process exit code.
pub fn run(args: &[String]) -> i32 {
    let [program, finished, press_enter] = args else {
        eprintln!("usage: cbit {RUN_FLAG} <program> <finished-message> <press-enter-message>");
        return 2;
    };

    #[cfg(windows)]
    windows_console::prepare();

    let program = Path::new(program);
    let mut command = Command::new(program);
    if let Some(dir) = program.parent() {
        command.current_dir(dir); // so fopen("datos.txt") finds files next to the program
    }

    let started = Instant::now();
    let code = match command.status() {
        Ok(status) => status.code().unwrap_or(-1),
        Err(error) => {
            eprintln!("{}: {error}", program.display());
            -1
        }
    };

    println!(
        "\n{}",
        finished_message(finished, code, started.elapsed().as_secs_f64())
    );
    print!("{press_enter}");
    let _ = io::stdout().flush();
    let _ = io::stdin().lock().read_line(&mut String::new());
    0
}

/// True for the command line of the runner that's running `program`:
/// `cbit --cbit-run <program> <finished> <press-enter>`.
fn is_runner_of(cmd: &[OsString], program: &Path) -> bool {
    let runs = |arg: &OsString| Path::new(arg).canonicalize().is_ok_and(|path| path == program);
    cmd.get(1).is_some_and(|arg| arg == RUN_FLAG) && cmd.get(2).is_some_and(runs)
}

struct Running {
    system: System,
    /// The program itself.
    programs: Vec<Pid>,
    /// Its runner, which keeps the terminal window open until Enter.
    runners: Vec<Pid>,
}

/// The program runs inside a terminal cbit doesn't control, so its processes are found by their
/// executable file (and the runner's by its command line) instead of by a handle from the launch.
fn find_running(executable: &Path) -> Option<Running> {
    let target = executable.canonicalize().ok()?;
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always),
    );
    let mut programs = Vec::new();
    let mut runners = Vec::new();
    for (pid, process) in system.processes() {
        if process.exe() == Some(target.as_path()) {
            programs.push(*pid);
        } else if is_runner_of(process.cmd(), &target) {
            runners.push(*pid);
        }
    }
    Some(Running { system, programs, runners })
}

/// Whether the program itself is still running (a finished run waiting for Enter doesn't count).
#[tauri::command]
pub fn is_program_running(executable: String) -> bool {
    find_running(Path::new(&executable)).is_some_and(|running| !running.programs.is_empty())
}

/// Stops the program and closes its terminal windows. Returns how many processes were stopped.
#[tauri::command]
pub fn stop_program(executable: String) -> usize {
    let Some(running) = find_running(Path::new(&executable)) else { return 0 };
    // Runners first: once the program dies, they'd otherwise show "Process returned..." and wait.
    running
        .runners
        .iter()
        .chain(&running.programs)
        .filter(|pid| running.system.process(**pid).is_some_and(|process| process.kill()))
        .count()
}

/// Opens a new terminal window that runs `program` through the runner.
#[tauri::command]
pub fn run_program(
    executable: String,
    finished: String,
    press_enter: String,
) -> Result<(), String> {
    let runner = std::env::current_exe().map_err(|e| e.to_string())?;
    let runner_args = [
        runner.to_string_lossy().into_owned(),
        RUN_FLAG.to_string(),
        executable,
        finished,
        press_enter,
    ];

    let mut command = new_terminal(&runner_args)?;
    command.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
fn new_terminal(command_line: &[String]) -> Result<Command, String> {
    // Each terminal takes the command to run with different flags.
    const TERMINALS: &[(&str, &[&str])] = &[
        ("x-terminal-emulator", &["-e"]), // Debian/Ubuntu/Mint: the user's default terminal
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-x"]),
        ("mate-terminal", &["-x"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("wezterm", &["start", "--"]),
        ("foot", &[]),
        ("xterm", &["-e"]),
    ];

    for (name, flags) in TERMINALS {
        if let Some(path) = find_in_path(name) {
            let mut command = Command::new(path);
            command.args(*flags).args(command_line);
            return Ok(command);
        }
    }
    Err("no-terminal".into()) // error code the frontend translates
}

#[cfg(target_os = "linux")]
fn find_in_path(name: &str) -> Option<std::path::PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}

#[cfg(windows)]
fn new_terminal(command_line: &[String]) -> Result<Command, String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;

    let mut command = Command::new(&command_line[0]);
    command
        .args(&command_line[1..])
        .creation_flags(CREATE_NEW_CONSOLE);
    Ok(command)
}

/// Terminal.app runs `.command` files in a new window; `open` needs no extra permissions,
/// unlike scripting Terminal with AppleScript.
#[cfg(target_os = "macos")]
fn new_terminal(command_line: &[String]) -> Result<Command, String> {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::atomic::{AtomicU32, Ordering};
    static RUNS: AtomicU32 = AtomicU32::new(0);

    let script = std::env::temp_dir().join(format!(
        "cbit-run-{}-{}.command",
        std::process::id(),
        RUNS.fetch_add(1, Ordering::Relaxed)
    ));
    let quoted: Vec<String> = command_line.iter().map(|arg| shell_quote(arg)).collect();
    std::fs::write(&script, format!("#!/bin/sh\nclear\nexec {}\n", quoted.join(" ")))
        .map_err(|e| e.to_string())?;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;

    let mut command = Command::new("open");
    command.args(["-a", "Terminal"]).arg(script);
    Ok(command)
}

/// 'it'\''s' : safe inside a POSIX shell script whatever the argument contains.
#[cfg(any(target_os = "macos", test))]
fn shell_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn new_terminal(_command_line: &[String]) -> Result<Command, String> {
    Err("unsupported".into())
}

#[cfg(windows)]
mod windows_console {
    use windows_sys::Win32::System::Console::{AllocConsole, SetConsoleCP, SetConsoleOutputCP};

    const UTF8: u32 = 65001;

    pub fn prepare() {
        unsafe {
            // Release builds are GUI apps with no console of their own; this does nothing
            // when one is already attached.
            AllocConsole();
            // Source files are UTF-8, so printf("año") should show up right.
            SetConsoleOutputCP(UTF8);
            SetConsoleCP(UTF8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finished_message_fills_in_the_template() {
        let text = finished_message("returned {code} ({hex}) in {time} s", 3, 0.0123);
        assert_eq!(text, "returned 3 (0x3) in 0.012 s");
    }

    #[test]
    fn negative_exit_codes_show_as_unsigned_hex() {
        let text = finished_message("{hex}", -1, 0.0);
        assert_eq!(text, "0xFFFFFFFF");
    }

    #[test]
    fn recognizes_the_runner_of_a_program() {
        let program = std::env::current_exe().unwrap(); // any file that exists will do
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        let path = program.to_string_lossy();

        assert!(is_runner_of(&args(&["cbit", RUN_FLAG, &path, "done", "Enter"]), &program));
        assert!(!is_runner_of(&args(&["cbit", &path]), &program));
        assert!(!is_runner_of(&args(&["cbit", RUN_FLAG, "/some/other/program"]), &program));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_and_stops_a_running_program() {
        // A copy of `sleep` stands in for a student's program.
        let dir = std::env::temp_dir().join(format!("cbit-stop-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let program = dir.join("tp1");
        std::fs::copy(find_in_path("sleep").unwrap(), &program).unwrap();
        let program_path = program.to_string_lossy().into_owned();

        // Other tests spawn processes in parallel; one may briefly inherit the copied file still
        // open for writing, and Linux refuses to run it ("Text file busy"). Retry for that.
        let mut child = (0..20)
            .find_map(|_| match Command::new(&program).arg("30").spawn() {
                Ok(child) => Some(child),
                Err(e) if e.kind() == io::ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    None
                }
                Err(e) => panic!("{e}"),
            })
            .expect("the copied program stayed busy");
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(is_program_running(program_path.clone()));

        assert_eq!(stop_program(program_path.clone()), 1);
        child.wait().unwrap();
        assert!(!is_program_running(program_path));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn shell_quoting_survives_quotes_and_spaces() {
        assert_eq!(shell_quote("Práctica 2/tp1"), "'Práctica 2/tp1'");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
        let output = Command::new("sh").arg("-c").arg(format!("printf %s {}", shell_quote("a 'b' $HOME"))).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&output.stdout), "a 'b' $HOME");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_programs_in_path() {
        assert!(find_in_path("sh").is_some());
        assert!(find_in_path("definitely-not-a-real-program").is_none());
    }
}
