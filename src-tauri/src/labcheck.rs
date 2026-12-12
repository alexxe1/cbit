//! Exam mode prototype: a report of what a lab PC is like (folders, OneDrive, write access,
//! compile times, network, running processes), to design exam mode around real lab machines.

use crate::build::Language;
use crate::toolchain;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tauri::{AppHandle, Manager};

const REPORT_NAME: &str = "cbit-diagnostico.txt";
const HOSTS: &[&str] = &["github.com", "miel.unlam.edu.ar", "www.google.com"];
/// Lab PCs are often reset on reboot by tools like these.
const RESTORE_TOOLS: &[&str] = &["dfserv.exe", "frzstate2k.exe", "dflocker64.exe", "shadowdefender.exe", "rollbackrx.exe"];

#[tauri::command]
pub async fn lab_check(app: AppHandle) -> Result<String, String> {
    let desktop = app.path().desktop_dir().map_err(|e| e.to_string())?;
    let path = desktop.join(REPORT_NAME);
    let report = tauri::async_runtime::spawn_blocking(move || build_report(&app, &desktop))
        .await
        .map_err(|e| e.to_string())?;
    std::fs::write(&path, report).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().into_owned())
}

fn build_report(app: &AppHandle, desktop: &Path) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "Diagnóstico de cbit {}  {}", app.package_info().version, crate::watchdog::now());
    let _ = writeln!(out, "Sistema: {}", System::long_os_version().unwrap_or_default());
    let _ = writeln!(out, "PC: {}", System::host_name().unwrap_or_default());
    let user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let _ = writeln!(out, "Usuario: {user}");

    section(&mut out, "Carpetas");
    let paths = app.path();
    let folders: Vec<(&str, Option<PathBuf>)> = vec![
        ("Escritorio", Some(desktop.to_path_buf())),
        ("Documentos", paths.document_dir().ok()),
        ("Datos de cbit", paths.app_data_dir().ok()),
        ("Temporal", Some(std::env::temp_dir())),
        ("cbit.exe", std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf))),
    ];
    for (name, path) in &folders {
        match path {
            Some(path) => {
                let onedrive = if path.to_string_lossy().to_lowercase().contains("onedrive") { "  (OneDrive)" } else { "" };
                let _ = writeln!(out, "{name}: {}{onedrive}", path.display());
            }
            None => {
                let _ = writeln!(out, "{name}: no se pudo obtener");
            }
        }
    }

    section(&mut out, "Escritura y compilación");
    let mut targets = vec![("Escritorio", desktop.to_path_buf()), ("Temporal", std::env::temp_dir())];
    if cfg!(windows) {
        targets.push(("C:\\Examen", PathBuf::from("C:\\Examen")));
    }
    if let Some(Some(dir)) = folders.iter().find(|(name, _)| *name == "cbit.exe").map(|(_, path)| path.clone()) {
        targets.push(("Carpeta de cbit.exe", dir));
    }
    for (name, dir) in targets {
        let _ = writeln!(out, "{name}: {}", try_folder(&dir));
    }

    section(&mut out, "Red");
    for host in HOSTS {
        let _ = writeln!(out, "{host}: {}", reach(host));
    }

    section(&mut out, "Procesos en ejecución");
    let processes = processes();
    let restore: Vec<&str> = processes.keys().map(String::as_str).filter(|name| RESTORE_TOOLS.contains(name)).collect();
    let _ = writeln!(
        out,
        "Restauración al reiniciar (Deep Freeze y similares): {}",
        if restore.is_empty() { "no se encontró".to_string() } else { restore.join(", ") }
    );
    for (name, exe) in &processes {
        let blocked = if crate::watchdog::is_blocked(name) { "  [en la lista del vigilante]" } else { "" };
        let _ = writeln!(out, "{name}  {exe}{blocked}");
    }

    #[cfg(windows)]
    {
        section(&mut out, "Ventanas visibles");
        for window in crate::watchdog::win::visible_windows() {
            let _ = writeln!(out, "{} [{}] \"{}\"", window.program, window.class, window.title);
        }
    }
    out
}

fn section(out: &mut String, title: &str) {
    let _ = writeln!(out, "\n== {title} ==");
}

/// Creates a folder, compiles and runs a small program in it, and removes it.
fn try_folder(dir: &Path) -> String {
    let test = dir.join("cbit-prueba");
    let created_parent = !dir.exists() && std::fs::create_dir_all(dir).is_ok();
    let result = (|| {
        std::fs::create_dir_all(&test).map_err(|e| format!("no se puede escribir ({e})"))?;
        let source = test.join("prueba.c");
        std::fs::write(&source, "#include <stdio.h>\nint main(void) { printf(\"ok\"); return 0; }\n")
            .map_err(|e| format!("no se puede escribir ({e})"))?;
        let program = test.join(if cfg!(windows) { "prueba.exe" } else { "prueba" });
        let start = Instant::now();
        let compiled = toolchain::compiler_command(Language::C)
            .arg(&source)
            .arg("-o")
            .arg(&program)
            .output()
            .map_err(|e| format!("escribe, pero no se pudo ejecutar gcc ({e})"))?;
        let compile_time = start.elapsed();
        if !compiled.status.success() {
            return Err(format!("escribe, gcc falló: {}", String::from_utf8_lossy(&compiled.stderr).trim()));
        }
        let ran = toolchain::background_command(&program)
            .output()
            .map_err(|e| format!("compila en {} ms, pero no se pudo ejecutar ({e})", compile_time.as_millis()))?;
        let output = String::from_utf8_lossy(&ran.stdout);
        Ok(format!(
            "escribe, compila en {} ms, ejecuta {}",
            compile_time.as_millis(),
            if output == "ok" { "bien".to_string() } else { format!("con salida inesperada: {output:?}") }
        ))
    })();
    let _ = std::fs::remove_dir_all(&test);
    if created_parent {
        let _ = std::fs::remove_dir(dir);
    }
    result.unwrap_or_else(|error| error)
}

fn reach(host: &str) -> String {
    let start = Instant::now();
    let Some(address) = (host, 443).to_socket_addrs().ok().and_then(|mut addresses| addresses.next()) else {
        return "no resuelve el nombre".to_string();
    };
    match TcpStream::connect_timeout(&address, Duration::from_secs(5)) {
        Ok(_) => format!("conecta ({} ms)", start.elapsed().as_millis()),
        Err(error) => format!("no conecta ({error})"),
    }
}

/// Executable name (lowercase) → path, one entry per name.
fn processes() -> BTreeMap<String, String> {
    let mut list = BTreeMap::new();
    let Ok(mut system) = System::new() else {
        return list;
    };
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing().with_exe(UpdateKind::Always));
    for process in system.processes().values() {
        let name = process.name().to_string_lossy().to_lowercase();
        let exe = process.exe().map(|exe| exe.display().to_string()).unwrap_or_default();
        list.entry(name).or_insert(exe);
    }
    list
}
