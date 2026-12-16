// IPC commands + the launch pipeline mirrored from Hypervisor Launcher.cmd:
//   core isolation -> MSI Afterburner -> kvc dse off -> start -> countdown -> kvc dse on

use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::config::{self, AppEntry, Config, Settings};
use crate::kvc;

pub struct AppState {
    pub cfg: Mutex<Config>,
    pub busy: Mutex<bool>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub exe: String,
    pub folder: String,
    pub args: String,
    pub running: bool,
    pub missing: bool,
    pub icon: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SystemState {
    pub elevated: bool,
    pub core_isolation: Option<u32>,
    pub core_isolation_label: String,
    pub kvc_path: String,
    pub kvc_found: bool,
    pub msi_found: bool,
    pub config_path: String,
    pub busy: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LaunchStatus {
    pub busy: bool,
    pub step: u32,
    pub steps: u32,
    pub label: String,
}

/// Pipeline stage names, one per .cmd step (plus the manual step numbers).
pub const STEPS: u32 = 5;
static STEP: AtomicU32 = AtomicU32::new(0);
static LABEL: Mutex<Option<String>> = Mutex::new(None);
static DSE_OFF: AtomicBool = AtomicBool::new(false);

fn ci_label(v: Option<u32>) -> String {
    match v {
        Some(0) => "OFF — memory integrity disabled".into(),
        Some(1) => "ON — memory integrity is active".into(),
        Some(x) => format!("UNKNOWN (0x{x:X})"),
        None => "OFF — enforcement key not set".into(),
    }
}

pub fn file_name(p: &str) -> String {
    Path::new(p)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| p.to_string())
}

fn folder_of(p: &str) -> String {
    Path::new(p).parent().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

/// Icon lookup with a per-entry cache. Extraction is cheap (~1 ms) but we keep
/// the data URL in config so the list does not re-render flickering icons.
fn icon_for(a: &AppEntry) -> String {
    if !a.icon.is_empty() {
        return a.icon.clone();
    }
    crate::icon::icon_data_url(&a.path).unwrap_or_default()
}

fn view(a: &AppEntry, tasks: &HashMap<String, u32>) -> AppView {
    let exe = file_name(&a.path);
    AppView {
        id: a.id,
        name: a.name.clone(),
        path: a.path.clone(),
        running: tasks.contains_key(&exe.to_ascii_lowercase()),
        exe,
        folder: folder_of(&a.path),
        args: a.args.clone(),
        missing: !Path::new(&a.path).is_file(),
        icon: icon_for(a),
    }
}

fn emit_status(app: &AppHandle, st: &AppState) {
    let label = LABEL.lock().ok().and_then(|l| l.clone()).unwrap_or_default();
    let _ = app.emit(
        "launch-status",
        LaunchStatus {
            busy: st.busy.lock().map(|b| *b).unwrap_or(false),
            step: STEP.load(Ordering::Relaxed),
            steps: STEPS,
            label,
        },
    );
}

fn set_step(app: &AppHandle, st: &AppState, n: u32, label: &str) {
    STEP.store(n, Ordering::Relaxed);
    if let Ok(mut l) = LABEL.lock() {
        *l = Some(label.to_string());
    }
    emit_status(app, st);
}

// ------------------------------------------------------------------- views

#[tauri::command]
pub fn list_apps(st: State<'_, AppState>) -> Vec<AppView> {
    let mut cfg = st.cfg.lock().unwrap();
    let tasks = kvc::task_list();

    // Backfill icons for entries saved before icon extraction existed.
    let mut dirty = false;
    for a in cfg.apps.iter_mut() {
        if a.icon.is_empty() && Path::new(&a.path).is_file() {
            if let Some(url) = crate::icon::icon_data_url(&a.path) {
                a.icon = url;
                dirty = true;
            }
        }
    }
    if dirty {
        let _ = cfg.save();
    }

    cfg.apps.iter().map(|a| view(a, &tasks)).collect()
}

/// Stop a running launcher. Graceful first (WM_CLOSE to its top-level windows,
/// which is what clicking the X does), then taskkill /F if it ignores it.
/// Returns how it ended: "closed", "killed", or an error (not running, denied).
#[tauri::command]
pub fn stop_app(st: State<'_, AppState>, id: u64) -> Result<String, String> {
    let entry = {
        let cfg = st.cfg.lock().unwrap();
        cfg.apps.iter().find(|a| a.id == id).cloned()
    }
    .ok_or("Launcher not found.")?;

    let exe = file_name(&entry.path);
    let tasks = kvc::task_list();
    if !tasks.contains_key(&exe.to_ascii_lowercase()) {
        return Ok("closed".into());
    }

    // 1) Ask its windows to close, the same as the titlebar X.
    let graceful = kvc::close_windows_for(&exe);
    if graceful > 0 {
        for _ in 0..40 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if !kvc::task_list().contains_key(&exe.to_ascii_lowercase()) {
                return Ok("closed".into());
            }
        }
    }

    // 2) Still alive: force it.
    kvc::kill_process(&exe);
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        if !kvc::task_list().contains_key(&exe.to_ascii_lowercase()) {
            return Ok("killed".into());
        }
    }
    Err(format!("{exe} is still running — it may be elevated or protected."))
}

/// Cheap "is it still running?" poll: one tasklist call, ids only.
/// The UI hits this every couple of seconds while the window is visible.
#[tauri::command]
pub fn running_states(st: State<'_, AppState>) -> Vec<(u64, bool)> {
    let cfg = st.cfg.lock().unwrap();
    let tasks = kvc::task_list();
    cfg.apps
        .iter()
        .map(|a| {
            let exe = file_name(&a.path).to_ascii_lowercase();
            (a.id, tasks.contains_key(&exe))
        })
        .collect()
}

#[tauri::command]
pub fn system_state(st: State<'_, AppState>) -> SystemState {
    let ci = kvc::core_isolation();
    let cfg = st.cfg.lock().unwrap();
    let kvc_path = kvc::resolve_kvc(&cfg.settings).map(|p| p.display().to_string()).unwrap_or_default();
    let msi = if cfg.settings.msi_path.trim().is_empty() {
        config::default_msi_path()
    } else {
        cfg.settings.msi_path.clone()
    };
    SystemState {
        elevated: kvc::is_elevated(),
        core_isolation: ci,
        core_isolation_label: ci_label(ci),
        kvc_found: !kvc_path.is_empty(),
        kvc_path,
        msi_found: Path::new(&msi).is_file(),
        config_path: config::config_path().display().to_string(),
        busy: *st.busy.lock().unwrap(),
    }
}

#[tauri::command]
pub fn get_settings(st: State<'_, AppState>) -> Settings {
    st.cfg.lock().unwrap().settings.clone()
}

#[tauri::command]
pub fn save_settings(st: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    let mut cfg = st.cfg.lock().unwrap();
    cfg.settings = settings;
    cfg.save()
}

// ---------------------------------------------------------------- app CRUD

#[tauri::command]
pub fn save_app(st: State<'_, AppState>, entry: AppEntry) -> Result<Vec<AppView>, String> {
    if entry.name.trim().is_empty() {
        return Err("Give the launcher a name.".into());
    }
    if entry.path.trim().is_empty() || !Path::new(entry.path.trim()).is_file() {
        return Err("Pick an executable that exists.".into());
    }
    let mut cfg = st.cfg.lock().unwrap();
    let id = if entry.id == 0 { cfg.take_id() } else { entry.id };
    let mut e = entry;
    e.id = id;
    e.path = e.path.trim().to_string();
    // Re-extract the icon whenever the target exe changes.
    let previous = cfg.apps.iter().find(|a| a.id == id).map(|a| a.path.clone());
    if previous.as_deref() != Some(e.path.as_str()) {
        e.icon = crate::icon::icon_data_url(&e.path).unwrap_or_default();
    }
    match cfg.apps.iter_mut().find(|a| a.id == id) {
        Some(slot) => *slot = e,
        None => cfg.apps.push(e),
    }
    cfg.save()?;
    let tasks = kvc::task_list();
    Ok(cfg.apps.iter().map(|a| view(a, &tasks)).collect())
}

#[tauri::command]
pub fn delete_app(st: State<'_, AppState>, id: u64) -> Result<Vec<AppView>, String> {
    let mut cfg = st.cfg.lock().unwrap();
    cfg.apps.retain(|a| a.id != id);
    cfg.save()?;
    let tasks = kvc::task_list();
    Ok(cfg.apps.iter().map(|a| view(a, &tasks)).collect())
}

// ---------------------------------------------------------------- pipeline

fn log(app: &AppHandle, level: &str, msg: impl Into<String>) {
    let _ = app.emit("log-line", serde_json::json!({ "level": level, "msg": msg.into() }));
}

/// Mirrors `Hypervisor Launcher.cmd` step for step.
#[tauri::command]
pub async fn launch_app(app: AppHandle, id: u64) -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(move || launch_blocking(app, id))
        .await
        .map_err(|e| e.to_string())?
}

fn launch_blocking(app: AppHandle, id: u64) -> Result<serde_json::Value, String> {
    let st = app.state::<AppState>();
    {
        let mut busy = st.busy.lock().unwrap();
        if *busy {
            return Err("A launch is already running.".into());
        }
        *busy = true;
    }
    STEP.store(0, Ordering::Relaxed);
    if let Ok(mut l) = LABEL.lock() {
        *l = None;
    }
    emit_status(&app, &st);

    let (settings, entry) = {
        let cfg = st.cfg.lock().unwrap();
        (cfg.settings.clone(), cfg.apps.iter().find(|a| a.id == id).cloned())
    };

    macro_rules! finish {
        ($res:expr) => {{
            *st.busy.lock().unwrap() = false;
            STEP.store(0, Ordering::Relaxed);
            if let Ok(mut l) = LABEL.lock() {
                *l = None;
            }
            emit_status(&app, &st);
            return $res;
        }};
    }

    let Some(entry) = entry else { finish!(Err("Launcher not found.".into())); };

    let kvc_path = kvc::resolve_kvc(&settings);
    let step1 = if settings.handle_msi { 1 } else { 0 };

    // === [1] Checking Core Isolation (Memory Integrity) =====================
    set_step(&app, &st, 1, "Checking Core Isolation (Memory Integrity)");
    log(&app, "info", "Checking Core Isolation (Memory Integrity)");
    match kvc::core_isolation() {
        Some(1) => {
            log(&app, "error", "ERROR: Core Isolation (Memory Integrity) is ON");
            log(&app, "warn", "Windows Security → Device security → Core isolation → turn off → restart → retry.");
            finish!(Err("Core Isolation is enabled.".into()));
        }
        Some(_) => log(&app, "ok", "Core Isolation is off — safe to continue."),
        None => log(&app, "info", "Core Isolation key not found. Assuming it's off."),
    }

    // === [2] Checking MSI Afterburner status ===============================
    let mut msi_was_running = false;
    if settings.handle_msi {
        set_step(&app, &st, 2, "Checking MSI Afterburner status");
        log(&app, "info", "Checking MSI Afterburner status");
        let tasks = kvc::task_list();
        if kvc::is_running(&tasks, "MSIAfterburner.exe") {
            msi_was_running = true;
            log(&app, "info", "MSI Afterburner is running. Closing it for a bit...");
            kvc::kill_process("MSIAfterburner.exe");
            std::thread::sleep(Duration::from_millis(900));
        } else {
            log(&app, "warn", "MSI Afterburner isn't running");
        }
    }

    // === [3] Disabling DSE =================================================
    set_step(&app, &st, 3, "Disabling DSE");
    log(&app, "info", "Disabling DSE — temporarily disabling Driver Signature Enforcement.");
    let Some(kvc_exe) = kvc_path.as_ref() else {
        log(&app, "error", "kvc.exe not found — place it next to the app or pick it in Settings.");
        finish!(Err("kvc.exe not found.".into()));
    };
    log(&app, "cmd", "kvc.exe dse off");
    let dse_off = match kvc::run_kvc(
        kvc_exe,
        &["dse", "off"],
        Duration::from_secs(settings.kvc_timeout_secs.clamp(10, 600) as u64),
    ) {
        Ok(r) if r.code == 0 && !r.timed_out => {
            DSE_OFF.store(true, Ordering::Relaxed);
            log(&app, "ok", format!("DSE disabled (exit 0, {} ms).", r.elapsed_ms));
            for line in r.stdout.lines().chain(r.stderr.lines()).filter(|l| !l.trim().is_empty()) {
                log(&app, "info", line.trim().to_string());
            }
            true
        }
        Ok(r) if r.timed_out => {
            log(&app, "error", format!("kvc dse off timed out after {} ms.", r.elapsed_ms));
            log(&app, "warn", "It may be waiting on a reboot prompt — run `kvc.exe dse off` once by hand.");
            false
        }
        Ok(r) => {
            log(&app, "error", format!("kvc dse off failed (exit {}).", r.code));
            false
        }
        Err(e) => {
            log(&app, "error", format!("kvc dse off error: {e}"));
            false
        }
    };
    emit_status(&app, &st);

    // === launch ===========================================================
    set_step(&app, &st, 4, "Launching");
    if !Path::new(&entry.path).is_file() {
        log(&app, "error", format!("Loader executable not found: {}", entry.path));
        restore(&app, &st, &settings, Some(kvc_exe), dse_off, msi_was_running);
        finish!(Err("Executable not found.".into()));
    }
    let args = kvc::split_args(&entry.args);
    log(&app, "info", format!("Loader executable found: {}", entry.path));
    log(&app, "info", format!("start \"\" \"{}\" {}", entry.path, args.join(" ")));
    let pid = match kvc::start_detached(&entry.path, &args, Some(Path::new(&folder_of(&entry.path)))) {
        Ok(pid) => pid,
        Err(e) => {
            log(&app, "error", format!("Launch failed: {e}"));
            restore(&app, &st, &settings, Some(kvc_exe), dse_off, msi_was_running);
            finish!(Err(format!("Launch failed: {e}")));
        }
    };
    log(&app, "ok", format!("Process started (pid {pid})."));

    // The .cmd's "Launching [n/3]" countdown before restoring DSE.
    let total = settings.countdown_secs.min(60) as u32;
    for n in 1..=total {
        let bar = "#".repeat(n as usize);
        log(&app, "info", format!("Launching {name} [{n}/{total}] {bar}", name = entry.name));
        emit_progress_label(&app, &st, 4, format!("Launching [{n}/{total}]"));
        std::thread::sleep(Duration::from_secs(1));
    }

    // === [4] Enabling DSE ==================================================
    set_step(&app, &st, 5, "Enabling DSE");
    log(&app, "info", "Enabling DSE — re-enabling Driver Signature Enforcement after launch.");
    let still_off = restore(&app, &st, &settings, Some(kvc_exe), dse_off, msi_was_running);

    let _ = step1;
    finish!(Ok(serde_json::json!({ "pid": pid, "dseOff": still_off, "ok": !still_off })));
}

fn emit_progress_label(app: &AppHandle, st: &AppState, step: u32, label: String) {
    STEP.store(step, Ordering::Relaxed);
    if let Ok(mut l) = LABEL.lock() {
        *l = Some(label);
    }
    emit_status(app, st);
}

/// `kvc.exe dse on` + the .cmd's MSI restore step. Returns true if DSE stayed off.
fn restore(
    app: &AppHandle,
    st: &AppState,
    settings: &Settings,
    kvc_exe: Option<&PathBuf>,
    dse_was_off: bool,
    msi_was_running: bool,
) -> bool {
    let mut still_off = dse_was_off;
    if dse_was_off && kvc_exe.is_some() {
        log(app, "cmd", "kvc.exe dse on");
        if let Some(kvc_exe) = kvc_exe {
            match kvc::run_kvc(
                kvc_exe,
                &["dse", "on"],
                Duration::from_secs(settings.kvc_timeout_secs.clamp(10, 600) as u64),
            ) {
                Ok(r) if r.code == 0 && !r.timed_out => {
                    still_off = false;
                    DSE_OFF.store(false, Ordering::Relaxed);
                    log(app, "ok", "DSE enabled — driver signature enforcement restored.");
                    for line in r.stdout.lines().chain(r.stderr.lines()).filter(|l| !l.trim().is_empty()) {
                        log(app, "info", line.trim().to_string());
                    }
                }
                Ok(r) => log(app, "error", format!("kvc dse on failed (exit {}).", r.code)),
                Err(e) => log(app, "error", format!("kvc dse on error: {e}")),
            }
        }
    }

    if msi_was_running {
        let msi = if settings.msi_path.trim().is_empty() {
            config::default_msi_path()
        } else {
            settings.msi_path.clone()
        };
        log(app, "info", "Restarting MSI Afterburner...");
        if Path::new(&msi).is_file() {
            match kvc::start_detached(&msi, &[], None) {
                Ok(_) => log(app, "ok", "MSI Afterburner restarted."),
                Err(e) => log(app, "warn", format!("Could not restart MSI Afterburner: {e}")),
            }
        } else {
            log(app, "warn", format!("MSI Afterburner not found at {msi}"));
        }
    }

    log(app, "info", "All done.");
    emit_status(app, st);
    still_off
}

// ------------------------------------------------------------------ extras

/// Manual "Enabling DSE" when a launch aborted between off and on.
#[tauri::command]
pub fn restore_dse(st: State<'_, AppState>) -> Result<serde_json::Value, String> {
    if *st.busy.lock().unwrap() {
        return Err("Wait for the current launch to finish.".into());
    }
    let settings = st.cfg.lock().unwrap().settings.clone();
    let kvc = kvc::resolve_kvc(&settings).ok_or("kvc.exe not found — set it in Settings.")?;
    *st.busy.lock().unwrap() = true;
    let out = kvc::run_kvc(
        &kvc,
        &["dse", "on"],
        Duration::from_secs(settings.kvc_timeout_secs.clamp(10, 600) as u64),
    );
    *st.busy.lock().unwrap() = false;
    match out {
        Ok(r) => {
            if r.code == 0 && !r.timed_out {
                DSE_OFF.store(false, Ordering::Relaxed);
            }
            Ok(serde_json::json!({ "ok": r.code == 0 && !r.timed_out, "code": r.code, "timedOut": r.timed_out }))
        }
        Err(e) => Err(e.to_string()),
    }
}
