//! Runs the user's program in its own terminal window, like Code::Blocks' console runner:
//! after the program exits it prints the exit code and execution time and waits for Enter,
//! so the window doesn't vanish before the student can read the output.
//!
//! cbit's own executable doubles as the runner: `cbit --cbit-run <program> <finished> <press-enter>`.

use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::Command;
use std::time::Instant;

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
    fn finds_programs_in_path() {
        assert!(find_in_path("sh").is_some());
        assert!(find_in_path("definitely-not-a-real-program").is_none());
    }
}
