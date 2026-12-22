//! A Windows pseudo console whose program can start paused, for debugging in the Terminal tab.
//!
//! On Linux gdb runs the program on cbit's terminal (`-inferior-tty-set`); gdb on Windows can only
//! give it a console window of its own. So cbit starts the program here, paused, gdb attaches to
//! it, and only then does it run. portable-pty can't start a program paused, hence this module;
//! it implements portable-pty's traits so the terminal code treats both alike.
//!
//! "Paused" means at the program's entry point, with Windows' own start-up done. A program merely
//! created suspended hasn't loaded its DLLs yet: that happens when gdb's attach thread first runs,
//! and the loader's own threads, born in the middle of the attach, left gdb waiting forever on
//! slow computers.

use portable_pty::{ChildKiller, MasterPty, PtySize};
use std::ffi::{OsStr, OsString, c_void};
use std::fs::File;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;
use std::ptr;
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::{
    CloseHandle, DBG_CONTINUE, DBG_EXCEPTION_NOT_HANDLED, EXCEPTION_BREAKPOINT, HANDLE, INVALID_HANDLE_VALUE, S_OK,
};
#[cfg(target_arch = "x86_64")]
use windows_sys::Win32::System::Diagnostics::Debug::CONTEXT_CONTROL_AMD64;
#[cfg(target_arch = "x86")]
use windows_sys::Win32::System::Diagnostics::Debug::CONTEXT_CONTROL_X86;
use windows_sys::Win32::System::Diagnostics::Debug::{
    CONTEXT, CREATE_PROCESS_DEBUG_EVENT, ContinueDebugEvent, DEBUG_EVENT, DebugActiveProcessStop,
    DebugSetProcessKillOnExit, EXCEPTION_DEBUG_EVENT, EXIT_PROCESS_DEBUG_EVENT, FlushInstructionCache,
    GetThreadContext, LOAD_DLL_DEBUG_EVENT, ReadProcessMemory, SetThreadContext, WaitForDebugEvent,
    WriteProcessMemory,
};
use windows_sys::Win32::System::Console::{COORD, ClosePseudoConsole, CreatePseudoConsole, HPCON, ResizePseudoConsole};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DEBUG_ONLY_THIS_PROCESS, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess, INFINITE, InitializeProcThreadAttributeList,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, PROCESS_INFORMATION, ResumeThread, STARTF_USESTDHANDLES, STARTUPINFOEXW,
    SuspendThread,
    UpdateProcThreadAttribute, WaitForSingleObject,
};

// The flags portable-pty uses, so this console behaves like the one Run uses.
const INHERIT_CURSOR: u32 = 0x1;
const RESIZE_QUIRK: u32 = 0x2;
const WIN32_INPUT_MODE: u32 = 0x4;

fn check(ok: i32) -> io::Result<()> {
    if ok != 0 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

fn coord(size: PtySize) -> COORD {
    COORD { X: size.cols as i16, Y: size.rows as i16 }
}

fn wide(text: &OsStr) -> Vec<u16> {
    text.encode_wide().chain([0]).collect()
}

pub struct PseudoConsole {
    handle: HPCON,
    size: Mutex<PtySize>,
    output: File,
    input: Mutex<Option<File>>,
}

// SAFETY: a pseudo console handle can be used from any thread.
unsafe impl Send for PseudoConsole {}
unsafe impl Sync for PseudoConsole {}

impl PseudoConsole {
    pub fn new(size: PtySize) -> io::Result<PseudoConsole> {
        let pipe = || -> io::Result<(File, File)> {
            let (mut read, mut write): (HANDLE, HANDLE) = (ptr::null_mut(), ptr::null_mut());
            // SAFETY: CreatePipe fills both handles in when it succeeds; each File then owns one.
            unsafe {
                check(CreatePipe(&mut read, &mut write, ptr::null(), 0))?;
                Ok((File::from_raw_handle(read), File::from_raw_handle(write)))
            }
        };
        let (console_input, input) = pipe()?;
        let (output, console_output) = pipe()?;
        let mut handle: HPCON = 0;
        // SAFETY: the pipe handles are valid; the console keeps its own copies of its ends, so
        // ours are dropped when this function returns.
        let result = unsafe {
            CreatePseudoConsole(
                coord(size),
                console_input.as_raw_handle(),
                console_output.as_raw_handle(),
                INHERIT_CURSOR | RESIZE_QUIRK | WIN32_INPUT_MODE,
                &mut handle,
            )
        };
        if result != S_OK {
            return Err(io::Error::from_raw_os_error(result));
        }
        Ok(PseudoConsole { handle, size: Mutex::new(size), output, input: Mutex::new(Some(input)) })
    }

    /// Starts `command_line` in this console. `path` replaces the PATH variable.
    pub fn spawn(
        &self,
        command_line: &OsStr,
        dir: Option<&Path>,
        path: Option<&OsStr>,
        paused: bool,
    ) -> io::Result<Process> {
        let mut size = 0;
        // SAFETY: the first call only reports the size the attribute list needs.
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), 1, 0, &mut size) };
        let mut attributes = vec![0u8; size];
        let list = attributes.as_mut_ptr().cast::<c_void>();
        // SAFETY: `list` points to `size` writable bytes. The pseudo console attribute takes the
        // handle itself as its value, not a pointer to it.
        unsafe {
            check(InitializeProcThreadAttributeList(list, 1, 0, &mut size))?;
            let updated = UpdateProcThreadAttribute(
                list,
                0,
                PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
                self.handle as *const c_void,
                size_of::<HPCON>(),
                ptr::null_mut(),
                ptr::null(),
            );
            if updated == 0 {
                let error = io::Error::last_os_error();
                DeleteProcThreadAttributeList(list);
                return Err(error);
            }
        }

        // SAFETY: STARTUPINFOEXW is plain data; zero is valid for every field.
        let mut startup: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
        startup.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        // cbit has no standard handles of its own to pass on; the program uses the console's.
        startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        startup.StartupInfo.hStdInput = INVALID_HANDLE_VALUE;
        startup.StartupInfo.hStdOutput = INVALID_HANDLE_VALUE;
        startup.StartupInfo.hStdError = INVALID_HANDLE_VALUE;
        startup.lpAttributeList = list;

        let mut command_line = wide(command_line);
        let environment = environment_block(path);
        let dir = dir.map(|dir| wide(dir.as_os_str()));
        let mut flags = EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT;
        if paused {
            flags |= DEBUG_ONLY_THIS_PROCESS;
        }
        // SAFETY: every pointer is valid for the call; PROCESS_INFORMATION is filled in on success.
        let mut info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
        let created = unsafe {
            let created = CreateProcessW(
                ptr::null(),
                command_line.as_mut_ptr(),
                ptr::null(),
                ptr::null(),
                0,
                flags,
                environment.as_ptr().cast(),
                dir.as_ref().map_or(ptr::null(), |dir| dir.as_ptr()),
                &startup.StartupInfo,
                &mut info,
            );
            DeleteProcThreadAttributeList(list);
            created
        };
        check(created)?;
        // SAFETY: CreateProcessW succeeded, so both handles are open and now owned here.
        let (process, thread) =
            unsafe { (OwnedHandle::from_raw_handle(info.hProcess), OwnedHandle::from_raw_handle(info.hThread)) };
        let job = kill_with_job(&process)?;
        if paused {
            stop_at_entry(&process, &thread, info.dwProcessId)?;
        }
        Ok(Process { pid: info.dwProcessId, process, thread, job: Arc::new(job) })
    }
}

/// Debugs the program just created until its entry point, leaves its main thread suspended there,
/// and lets it go, for gdb to attach. Must run on the thread that created it.
fn stop_at_entry(process: &OwnedHandle, thread: &OwnedHandle, pid: u32) -> io::Result<()> {
    let process = process.as_raw_handle() as HANDLE;
    let gone = || io::Error::other("the program ended before it started");
    let mut entry = 0usize;
    let mut original = 0u8;
    // SAFETY: plain debugging calls on a process this thread created as its debugger; every
    // buffer passed is as long as the size given, and file handles from events are closed once.
    unsafe {
        DebugSetProcessKillOnExit(0);
        let mut event: DEBUG_EVENT = std::mem::zeroed();
        loop {
            check(WaitForDebugEvent(&mut event, 20_000))?;
            let mut status = DBG_CONTINUE;
            match event.dwDebugEventCode {
                CREATE_PROCESS_DEBUG_EVENT => {
                    let info = event.u.CreateProcessInfo;
                    if !info.hFile.is_null() {
                        CloseHandle(info.hFile);
                    }
                    entry = info.lpStartAddress.map_or(0, |start| start as usize);
                    let int3 = 0xCCu8;
                    check(ReadProcessMemory(process, entry as *const c_void, (&raw mut original).cast(), 1, ptr::null_mut()))?;
                    check(WriteProcessMemory(process, entry as *const c_void, (&raw const int3).cast(), 1, ptr::null_mut()))?;
                    FlushInstructionCache(process, entry as *const c_void, 1);
                }
                LOAD_DLL_DEBUG_EVENT => {
                    let file = event.u.LoadDll.hFile;
                    if !file.is_null() {
                        CloseHandle(file);
                    }
                }
                EXIT_PROCESS_DEBUG_EVENT => {
                    ContinueDebugEvent(event.dwProcessId, event.dwThreadId, DBG_CONTINUE);
                    return Err(gone());
                }
                EXCEPTION_DEBUG_EVENT => {
                    let record = event.u.Exception.ExceptionRecord;
                    let at_entry = record.ExceptionCode == EXCEPTION_BREAKPOINT && record.ExceptionAddress as usize == entry;
                    if at_entry {
                        break;
                    }
                    // Windows' own breakpoint at start-up is expected; anything else is the program's.
                    if record.ExceptionCode != EXCEPTION_BREAKPOINT {
                        status = DBG_EXCEPTION_NOT_HANDLED;
                    }
                }
                _ => {}
            }
            check(ContinueDebugEvent(event.dwProcessId, event.dwThreadId, status))?;
        }
        // At the entry point: put the instruction back, step back onto it, and hold the thread.
        check(WriteProcessMemory(process, entry as *const c_void, (&raw const original).cast(), 1, ptr::null_mut()))?;
        FlushInstructionCache(process, entry as *const c_void, 1);
        let thread = thread.as_raw_handle() as HANDLE;
        let mut context: CONTEXT = std::mem::zeroed();
        #[cfg(target_arch = "x86_64")]
        {
            context.ContextFlags = CONTEXT_CONTROL_AMD64;
            check(GetThreadContext(thread, &mut context))?;
            context.Rip = entry as u64;
        }
        #[cfg(target_arch = "x86")]
        {
            context.ContextFlags = CONTEXT_CONTROL_X86;
            check(GetThreadContext(thread, &mut context))?;
            context.Eip = entry as u32;
        }
        check(SetThreadContext(thread, &context))?;
        if SuspendThread(thread) == u32::MAX {
            return Err(io::Error::last_os_error());
        }
        check(ContinueDebugEvent(event.dwProcessId, event.dwThreadId, DBG_CONTINUE))?;
        check(DebugActiveProcessStop(pid))?;
    }
    Ok(())
}

/// The program and anything it starts end when the job's last handle closes, so stopping the
/// session can't leave a paused program behind.
fn kill_with_job(process: &OwnedHandle) -> io::Result<OwnedHandle> {
    // SAFETY: plain Win32 calls; the job handle is owned as soon as it exists.
    unsafe {
        let job = CreateJobObjectW(ptr::null(), ptr::null());
        if job.is_null() {
            return Err(io::Error::last_os_error());
        }
        let job = OwnedHandle::from_raw_handle(job);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        check(SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const limits).cast(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        ))?;
        check(AssignProcessToJobObject(job.as_raw_handle(), process.as_raw_handle()))?;
        Ok(job)
    }
}

/// cbit's environment, with PATH replaced: "NAME=value\0...\0\0".
fn environment_block(path: Option<&OsStr>) -> Vec<u16> {
    let mut block = Vec::new();
    let mut add = |name: &OsStr, value: &OsStr| {
        block.extend(name.encode_wide());
        block.push(u16::from(b'='));
        block.extend(value.encode_wide());
        block.push(0);
    };
    let mut has_path = false;
    for (name, value) in std::env::vars_os() {
        let is_path = name.to_string_lossy().eq_ignore_ascii_case("PATH");
        has_path |= is_path;
        add(&name, if is_path { path.unwrap_or(&value) } else { &value });
    }
    if let (false, Some(path)) = (has_path, path) {
        add(OsStr::new("PATH"), path);
    }
    block.push(0);
    block
}

impl Drop for PseudoConsole {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreatePseudoConsole and is closed only here.
        unsafe { ClosePseudoConsole(self.handle) };
    }
}

impl MasterPty for PseudoConsole {
    fn resize(&self, size: PtySize) -> anyhow::Result<()> {
        // SAFETY: the handle is open for as long as self exists.
        let result = unsafe { ResizePseudoConsole(self.handle, coord(size)) };
        if result != S_OK {
            anyhow::bail!("resize failed: {result}");
        }
        *self.size.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = size;
        Ok(())
    }

    fn get_size(&self) -> anyhow::Result<PtySize> {
        Ok(*self.size.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
    }

    fn try_clone_reader(&self) -> anyhow::Result<Box<dyn io::Read + Send>> {
        Ok(Box::new(self.output.try_clone()?))
    }

    fn take_writer(&self) -> anyhow::Result<Box<dyn io::Write + Send>> {
        let input = self.input.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
        Ok(Box::new(input.ok_or_else(|| anyhow::anyhow!("the writer was already taken"))?))
    }
}

pub struct Process {
    pub pid: u32,
    process: OwnedHandle,
    thread: OwnedHandle,
    job: Arc<OwnedHandle>,
}

impl Process {
    /// Lets a program started paused run.
    pub fn resume(&self) -> io::Result<()> {
        // SAFETY: the thread handle is open for as long as self exists.
        if unsafe { ResumeThread(self.thread.as_raw_handle()) } == u32::MAX {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Waits for the program to end and returns its exit code.
    pub fn wait(&self) -> Option<u32> {
        let mut code = 0;
        // SAFETY: the process handle is open for as long as self exists.
        unsafe {
            WaitForSingleObject(self.process.as_raw_handle(), INFINITE);
            check(GetExitCodeProcess(self.process.as_raw_handle(), &mut code)).ok()?;
        }
        Some(code)
    }

    pub fn killer(&self) -> JobKiller {
        JobKiller(Arc::clone(&self.job))
    }
}

#[derive(Debug, Clone)]
pub struct JobKiller(Arc<OwnedHandle>);

impl ChildKiller for JobKiller {
    fn kill(&mut self) -> io::Result<()> {
        // SAFETY: the job handle is open while any killer or the Process holds it.
        check(unsafe { TerminateJobObject(self.0.as_raw_handle(), 1) })
    }

    fn clone_killer(&self) -> Box<dyn ChildKiller + Send + Sync> {
        Box::new(self.clone())
    }
}

/// `"C:\path\program.exe"`: quoted, since folders often have spaces.
pub fn quoted(program: &Path) -> OsString {
    let mut line = OsString::from("\"");
    line.push(program.as_os_str());
    line.push("\"");
    line
}
