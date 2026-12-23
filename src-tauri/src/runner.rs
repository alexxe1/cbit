//! Runs the user's program in its own terminal window, like Code::Blocks' console runner:
//! after the program exits it prints the exit code and execution time and waits for Enter,
//! so the window doesn't vanish before the student can read the output.
//!
//! cbit's own executable doubles as the runner: `cbit --cbit-run <program> <finished> <press-key>`.

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

pub const RUN_FLAG: &str = "--cbit-run";
/// `cbit --cbit-tty <file>`: a terminal window for the program gdb debugs.
pub const TTY_FLAG: &str = "--cbit-tty";
/// What cbit writes to the window's file when the program ends, followed by the message to show.
const DONE: &str = "done\n";
/// What the window writes to its file when the user closes it.
const CLOSED: &str = "closed\n";
/// Sent to the frontend when the debugger's terminal window is closed.
const CLOSED_EVENT: &str = "debug://terminal-closed";

/// "Process returned {code} ({hex})   execution time: {time} s"
fn finished_message(template: &str, code: i32, seconds: f64) -> String {
    template
        .replace("{code}", &code.to_string())
        .replace("{hex}", &format!("0x{:X}", code as u32))
        .replace("{time}", &format!("{seconds:.3}"))
}

/// Entry point when cbit is started with RUN_FLAG. Returns the process exit code.
pub fn run(args: &[String]) -> i32 {
    let [program, finished, press_key] = args else {
        eprintln!("usage: cbit {RUN_FLAG} <program> <finished-message> <press-key-message>");
        return 2;
    };

    #[cfg(windows)]
    windows_console::prepare();

    let program = Path::new(program);
    let mut command = Command::new(program);
    if let Some(dir) = program.parent() {
        command.current_dir(crate::project::working_dir(dir));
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
    print!("{press_key}");
    let _ = io::stdout().flush();
    wait_for_key();
    0
}

/// Waits for one key, like Code::Blocks' "Press any key to continue". Keys typed while the program
/// ran (an extra Enter after the last scanf) are discarded first, or the window would close at once.
fn wait_for_key() {
    #[cfg(unix)]
    unix_terminal::wait_for_key();
    #[cfg(windows)]
    windows_console::wait_for_key();
    #[cfg(not(any(unix, windows)))]
    let _ = io::stdin().read_line(&mut String::new());
}

#[cfg(unix)]
mod unix_terminal {
    use std::io::{self, Read};

    pub fn wait_for_key() {
        let fd = libc::STDIN_FILENO;
        // SAFETY: termios is plain data, filled in by tcgetattr before it's used.
        let mut original: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(fd, &mut original) } != 0 {
            let _ = io::stdin().read_line(&mut String::new()); // not a terminal
            return;
        }
        // Without ICANON a read returns after one key instead of a whole line.
        let mut single_key = original;
        single_key.c_lflag &= !(libc::ICANON | libc::ECHO);
        single_key.c_cc[libc::VMIN] = 1;
        single_key.c_cc[libc::VTIME] = 0;
        // SAFETY: standard-input file descriptor and termios structs that outlive the calls.
        unsafe {
            libc::tcsetattr(fd, libc::TCSANOW, &single_key);
            libc::tcflush(fd, libc::TCIFLUSH);
        }
        let _ = io::stdin().read(&mut [0u8; 1]);
        unsafe { libc::tcsetattr(fd, libc::TCSANOW, &original) };
    }
}

/// True for the command line of the runner that's running `program`:
/// `cbit --cbit-run <program> <finished> <press-enter>`.
fn is_runner_of(cmd: &[OsString], program: &Path) -> bool {
    let runs = |arg: &OsString| Path::new(arg).canonicalize().is_ok_and(|path| path == program);
    cmd.get(1).is_some_and(|arg| arg == RUN_FLAG) && cmd.get(2).is_some_and(runs)
}

/// On Windows `canonicalize` gives `\\?\C:\...`, while a process reports its file as `C:\...`.
fn without_verbatim(path: &Path) -> &Path {
    let text = path.as_os_str().to_str().unwrap_or_default();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if cfg!(windows) && !rest.starts_with("UNC") => Path::new(rest),
        _ => path,
    }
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
        if process.exe().is_some_and(|exe| without_verbatim(exe) == without_verbatim(&target)) {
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
    press_key: String,
) -> Result<(), String> {
    let runner = std::env::current_exe().map_err(|e| e.to_string())?;
    let runner_args = [
        runner.to_string_lossy().into_owned(),
        RUN_FLAG.to_string(),
        executable,
        finished,
        press_key,
    ];

    let mut command = new_terminal(&runner_args)?;
    command.spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Entry point with TTY_FLAG. Writes its terminal's device (/dev/pts/3) to `file`, for gdb's
/// -inferior-tty-set, then waits while the program runs. When cbit writes DONE and a message to
/// the file, it shows the message and waits for a key; if cbit deletes the file, the window closes.
#[cfg(unix)]
pub fn hold_terminal(args: &[String]) -> i32 {
    let [file] = args else {
        eprintln!("usage: cbit {TTY_FLAG} <file>");
        return 2;
    };
    let file = Path::new(file);
    // SAFETY: ttyname returns null or a pointer to a static, null-terminated buffer.
    let name = unsafe { libc::ttyname(libc::STDIN_FILENO) };
    if name.is_null() {
        return 1;
    }
    let device = unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned();
    // gdb makes this terminal the program's controlling terminal (so Ctrl+C and closing the
    // window reach the program), which fails while it's still ours. Giving it up sends SIGHUP
    // to this process, so that's ignored first.
    // SAFETY: plain calls on the standard-input descriptor.
    unsafe {
        libc::signal(libc::SIGHUP, libc::SIG_IGN);
        libc::ioctl(libc::STDIN_FILENO, libc::TIOCNOTTY);
    }
    if write_whole(file, &device).is_err() {
        return 1;
    }
    loop {
        if window_closed() {
            let _ = write_whole(file, CLOSED);
            return 0;
        }
        let Ok(contents) = std::fs::read_to_string(file) else { return 0 };
        if let Some(message) = contents.strip_prefix(DONE) {
            print!("{message}");
            let _ = io::stdout().flush();
            wait_for_key();
            let _ = std::fs::remove_file(file);
            return 0;
        }
    }
}

/// Waits up to 100 ms for the terminal window to close (its end of the terminal hangs up).
#[cfg(unix)]
fn window_closed() -> bool {
    let mut stdin = libc::pollfd { fd: libc::STDIN_FILENO, events: 0, revents: 0 };
    // SAFETY: one valid pollfd, for the duration of the call.
    unsafe { libc::poll(&mut stdin, 1, 100) > 0 && stdin.revents & (libc::POLLHUP | libc::POLLERR) != 0 }
}

/// Writes to a temporary file and renames it, so the reader never sees half of it.
fn write_whole(file: &Path, contents: &str) -> io::Result<()> {
    let partial = file.with_extension("partial");
    std::fs::write(&partial, contents)?;
    std::fs::rename(partial, file)
}

/// The file shared with the debugger's terminal window, while there's one.
static DEBUG_TERMINAL: Mutex<Option<PathBuf>> = Mutex::new(None);

fn debug_terminal() -> std::sync::MutexGuard<'static, Option<PathBuf>> {
    DEBUG_TERMINAL.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Opens a terminal window for the program gdb debugs and returns its device. On Windows gdb
/// opens a console itself (new-console), so it returns None.
#[tauri::command]
pub async fn debug_terminal_open(app: tauri::AppHandle) -> Result<Option<String>, String> {
    if cfg!(not(unix)) {
        return Ok(None);
    }
    debug_terminal_close();
    tauri::async_runtime::spawn_blocking(|| {
        let file = std::env::temp_dir().join(format!(
            "cbit-tty-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |time| time.as_nanos())
        ));
        let runner = std::env::current_exe().map_err(|e| e.to_string())?;
        let command_line = [
            runner.to_string_lossy().into_owned(),
            TTY_FLAG.to_string(),
            file.to_string_lossy().into_owned(),
        ];
        new_terminal(&command_line)?.spawn().map_err(|e| e.to_string())?;
        // Some terminals take a while to open the first window.
        let deadline = Instant::now() + Duration::from_secs(15);
        while Instant::now() < deadline {
            if let Ok(device) = std::fs::read_to_string(&file) {
                *debug_terminal() = Some(file.clone());
                std::thread::spawn(move || watch_window(app, file));
                return Ok(Some(device));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Err("terminal-timeout".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Tells the frontend if the user closes the window. Ends when the file goes away: the session
/// ended, or the window closed after the program's exit message.
fn watch_window(app: tauri::AppHandle, file: PathBuf) {
    use tauri::Emitter;
    while let Ok(contents) = std::fs::read_to_string(&file) {
        if contents == CLOSED {
            let _ = std::fs::remove_file(&file);
            let _ = app.emit(CLOSED_EVENT, ());
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// The program ended: the window shows `message` and closes after a key.
#[tauri::command]
pub fn debug_terminal_finish(message: String) {
    if let Some(file) = debug_terminal().take() {
        let _ = write_whole(&file, &format!("{DONE}{message}"));
    }
}

/// Debugging stopped: the window closes.
#[tauri::command]
pub fn debug_terminal_close() {
    if let Some(file) = debug_terminal().take() {
        let _ = std::fs::remove_file(file);
    }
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
    if let Some(path) = crate::toolchain::path_with_chosen() {
        command.env("PATH", path); // the DLLs of the compiler that built the program
    }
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
#[cfg(any(target_os = "macos", all(test, unix)))]
fn shell_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn new_terminal(_command_line: &[String]) -> Result<Command, String> {
    Err("unsupported".into())
}

#[cfg(windows)]
mod windows_console {
    use windows_sys::Win32::System::Console::{
        AllocConsole, FlushConsoleInputBuffer, GetStdHandle, INPUT_RECORD, KEY_EVENT, ReadConsoleInputW,
        STD_INPUT_HANDLE, SetConsoleCP, SetConsoleOutputCP,
    };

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

    /// Reads console events until a key goes down; mouse and focus events don't count.
    pub fn wait_for_key() {
        // SAFETY: Win32 console calls on this process's own input handle, with a record that
        // ReadConsoleInputW fills in before it's read.
        unsafe {
            let input = GetStdHandle(STD_INPUT_HANDLE);
            FlushConsoleInputBuffer(input);
            let mut record: INPUT_RECORD = std::mem::zeroed();
            let mut read = 0;
            while ReadConsoleInputW(input, &mut record, 1, &mut read) != 0 {
                if u32::from(record.EventType) == KEY_EVENT && record.Event.KeyEvent.bKeyDown != 0 {
                    break;
                }
            }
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
        // Any file that exists will do; find_running hands it over canonical.
        let program = std::env::current_exe().unwrap().canonicalize().unwrap();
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

    #[cfg(unix)]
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
