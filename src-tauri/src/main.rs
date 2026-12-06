// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some(cbit_lib::runner::RUN_FLAG) {
        std::process::exit(cbit_lib::runner::run(&args[2..]));
    }
    #[cfg(unix)]
    if args.get(1).map(String::as_str) == Some(cbit_lib::runner::TTY_FLAG) {
        std::process::exit(cbit_lib::runner::hold_terminal(&args[2..]));
    }
    if args.get(1).map(String::as_str) == Some(cbit_lib::crash::CRASH_FLAG) {
        std::process::exit(cbit_lib::crash::show(&args[2..]));
    }
    cbit_lib::run()
}
