//! kvc.exe + Windows system helpers.
//!
//! Two behaviours worth knowing about the kvc build shipped in this folder:
//!  * With stdout redirected to a pipe it prints nothing — only the exit code
//!    is meaningful.
//!  * When it wants a reboot it blocks on an interactive prompt and ignores
//!    piped stdin, so every call runs under a hard timeout and is killed.

use std::collections::HashMap;
use std::io;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::config::Settings;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

// ---------------------------------------------------------------- kvc lookup

/// Auto-detect kvc.exe: explicit setting, next to our exe, then up to four
/// parent folders (cargo builds live in target/<profile>/), then the data dir.
pub fn resolve_kvc(settings: &Settings) -> Option<PathBuf> {
    let explicit = settings.kvc_path.trim();
    if !explicit.is_empty() {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return Some(p);
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("kvc.exe"));
            let mut up = dir;
            for _ in 0..4 {
                match up.parent() {
                    Some(p) => {
                        // Shipped layout: assets/kvc.exe beside the project root.
                        candidates.push(p.join("assets").join("kvc.exe"));
                        candidates.push(p.join("kvc.exe"));
                        up = p;
                    }
                    None => break,
                }
            }
        }
    }
    // `current_dir` is the packaged app's directory when launched by the shell.
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("kvc.exe"));
        candidates.push(cwd.join("assets").join("kvc.exe"));
    }
    candidates.push(crate::config::data_dir().join("kvc.exe"));
    candidates.into_iter().find(|p| p.is_file())
}

pub struct KvcResult {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
    pub elapsed_ms: u64,
    pub timed_out: bool,
}

/// Run kvc.exe with args from its own directory, hidden, with a hard timeout.
pub fn run_kvc(kvc: &Path, args: &[&str], timeout: Duration) -> io::Result<KvcResult> {
    let dir = kvc.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut child = Command::new(kvc)
        .args(args)
        .current_dir(dir)
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let start = Instant::now();
    loop {
        match child.try_wait()? {
            Some(status) => {
                let out = drain(&mut child);
                return Ok(KvcResult {
                    code: status.code().unwrap_or(-1),
                    stdout: out.0,
                    stderr: out.1,
                    elapsed_ms: start.elapsed().as_millis() as u64,
                    timed_out: false,
                });
            }
            None if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                let out = drain(&mut child);
                return Ok(KvcResult {
                    code: -1,
                    stdout: out.0,
                    stderr: out.1,
                    elapsed_ms: start.elapsed().as_millis() as u64,
                    timed_out: true,
                });
            }
            None => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

fn drain(child: &mut Child) -> (String, String) {
    let mut out = String::new();
    let mut err = String::new();
    if let Some(s) = child.stdout.as_mut() {
        use std::io::Read;
        let mut buf = Vec::new();
        let _ = s.read_to_end(&mut buf);
        out = String::from_utf8_lossy(&buf).to_string();
    }
    if let Some(s) = child.stderr.as_mut() {
        use std::io::Read;
        let mut buf = Vec::new();
        let _ = s.read_to_end(&mut buf);
        err = String::from_utf8_lossy(&buf).to_string();
    }
    (out, err)
}

// ------------------------------------------------------------- system state

/// HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\
/// HypervisorEnforcedCodeIntegrity\Enabled — None when the value is absent.
pub fn core_isolation() -> Option<u32> {
    let out = Command::new("reg")
        .args([
            "query",
            r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            "/v",
            "Enabled",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let mut it = line.split_whitespace();
        if it.next().map(|t| t.eq_ignore_ascii_case("Enabled")) == Some(true) {
            let raw = it.last()?.trim();
            let v = match raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => raw.parse::<u32>().ok()?,
            };
            return Some(v);
        }
    }
    None
}

/// Map of `process name -> pid` for every running user process.
pub fn task_list() -> HashMap<String, u32> {
    let mut map = HashMap::new();
    let out = match Command::new("tasklist")
        .args(["/NH", "/FO", "CSV"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .output()
    {
        Ok(o) => o,
        Err(_) => return map,
    };
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        // "chrome.exe","1234","Console","1","100,000 K"
        let mut parts = line.split("\",\"");
        let name = parts.next().unwrap_or("").trim_matches('"').to_ascii_lowercase();
        let pid: u32 = parts.next().and_then(|p| p.trim_matches('"').parse().ok()).unwrap_or(0);
        if !name.is_empty() && pid > 0 {
            map.insert(name, pid);
        }
    }
    map
}

pub fn is_running(map: &HashMap<String, u32>, exe_name: &str) -> bool {
    map.contains_key(&exe_name.to_ascii_lowercase())
}

/// Post WM_CLOSE to every top-level window owned by a process with this exe
/// name. This is the polite "click the X" path; returns how many windows we hit.
#[cfg(windows)]
pub fn close_windows_for(exe_name: &str) -> u32 {
    use windows::core::BOOL;
    use windows::Win32::Foundation::LPARAM;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
    };

    let target = exe_name.to_ascii_lowercase();
    // Resolve the pid from the running task list (name -> pid).
    let Some(pid) = task_list().get(&target).copied() else {
        return 0;
    };

    struct Ctx {
        pid: u32,
        hits: u32,
    }
    let mut ctx = Ctx { pid, hits: 0 };
    let _ = &target;

    unsafe extern "system" fn enum_proc(
        hwnd: windows::Win32::Foundation::HWND,
        lparam: LPARAM,
    ) -> BOOL {
        let ctx = &mut *(lparam.0 as *mut Ctx);
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == ctx.pid && IsWindowVisible(hwnd).as_bool() {
            // Only top-level, visible windows: posting WM_CLOSE to every child
            // would make some apps misbehave.
            let _ = PostMessageW(Some(hwnd), WM_CLOSE, Default::default(), Default::default());
            ctx.hits += 1;
        }
        BOOL::from(true)
    }

    let _ = unsafe { EnumWindows(Some(enum_proc), LPARAM(&mut ctx as *mut Ctx as isize)) };
    ctx.hits
}

#[cfg(not(windows))]
pub fn close_windows_for(_exe_name: &str) -> u32 {
    0
}

pub fn kill_process(exe_name: &str) {
    let _ = Command::new("taskkill")
        .args(["/IM", exe_name, "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn start_detached(path: &str, args: &[String], cwd: Option<&Path>) -> io::Result<u32> {
    let mut cmd = Command::new(path);
    if !args.is_empty() {
        cmd.args(args);
    }
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    Ok(child.id())
}

/// Split a command-line string into arguments, honouring "quoted segments".
pub fn split_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote = false;
    let mut has = false;
    for ch in s.chars() {
        match ch {
            '"' => {
                quote = !quote;
                has = true;
            }
            c if c.is_whitespace() && !quote => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            c => {
                cur.push(c);
                has = true;
            }
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

// ---------------------------------------------------------------- elevation

#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentProcess() -> isize;
    fn CloseHandle(h: isize) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn OpenProcessToken(process: isize, access: u32, token: *mut isize) -> i32;
    fn GetTokenInformation(token: isize, class: u32, info: *mut core::ffi::c_void, len: u32, ret: *mut u32) -> i32;
}

const TOKEN_QUERY: u32 = 0x0008;
const TOKEN_ELEVATION: u32 = 20;

/// True when this process holds an elevated (administrator) token.
pub fn is_elevated() -> bool {
    unsafe {
        let mut token: isize = 0;
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elevation: u32 = 0;
        let mut ret: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TOKEN_ELEVATION,
            &mut elevation as *mut u32 as *mut core::ffi::c_void,
            4,
            &mut ret,
        );
        CloseHandle(token);
        ok != 0 && elevation != 0
    }
}
