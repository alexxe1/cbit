//! Runs the user's program in its own terminal window, like Code::Blocks' console runner:
//! after the program exits it prints the exit code and execution time and waits for Enter,
//! so the window doesn't vanish before the student can read the output.
//!
//! cbit's own executable doubles as the runner: `cbit --cbit-run <program> <finished> <press-enter>`.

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

/// Processes running `executable`. The program runs inside a terminal cbit doesn't control,
/// so it's found by its executable file instead of by a handle from when it was started.
fn find_running(executable: &Path) -> Option<(System, Vec<Pid>)> {
    let target = executable.canonicalize().ok()?;
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
    );
    let pids = system
        .processes()
        .iter()
        .filter(|(_, process)| process.exe() == Some(target.as_path()))
        .map(|(pid, _)| *pid)
        .collect();
    Some((system, pids))
}

#[tauri::command]
pub fn is_program_running(executable: String) -> bool {
    find_running(Path::new(&executable)).is_some_and(|(_, pids)| !pids.is_empty())
}

/// Stops every running copy of the program. Returns how many were stopped.
#[tauri::command]
pub fn stop_program(executable: String) -> usize {
    let Some((system, pids)) = find_running(Path::new(&executable)) else { return 0 };
    pids.iter()
        .filter(|pid| system.process(**pid).is_some_and(|process| process.kill()))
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

#[cfg(not(any(target_os = "linux", windows)))]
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

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_programs_in_path() {
        assert!(find_in_path("sh").is_some());
        assert!(find_in_path("definitely-not-a-real-program").is_none());
    }
}
