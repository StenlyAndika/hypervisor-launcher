// Persisted state: launcher entries + the .cmd pipeline options.
// JSON at %APPDATA%\com.stenly.hypervisorlauncher\config.json

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppEntry {
    pub id: u64,
    pub name: String,
    pub path: String,
    /// Arguments, split the way the .cmd did (on whitespace).
    pub args: String,
    /// Cached PNG data URL of the exe's own icon. Empty = not extracted yet.
    #[serde(default)]
    pub icon: String,
}

impl Default for AppEntry {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            path: String::new(),
            args: String::new(),
            icon: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// The "Checking MSI Afterburner status" step from the .cmd.
    pub handle_msi: bool,
    /// The 3-second countdown the .cmd ran after `start "" "%loader%"`.
    pub countdown_secs: u32,
    /// Kill limit for a single kvc.exe call (it blocks on reboot prompts).
    pub kvc_timeout_secs: u32,
    /// "" = auto-detect next to the app.
    pub kvc_path: String,
    /// MSIAfterburner.exe used to restore the previous state.
    pub msi_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            handle_msi: true,
            countdown_secs: 3,
            kvc_timeout_secs: 180,
            kvc_path: String::new(),
            msi_path: default_msi_path(),
        }
    }
}

pub fn default_msi_path() -> String {
    for c in [
        r"C:\Program Files (x86)\MSI Afterburner\MSIAfterburner.exe",
        r"C:\Program Files\MSI Afterburner\MSIAfterburner.exe",
    ] {
        if std::path::Path::new(c).is_file() {
            return c.to_string();
        }
    }
    r"C:\Program Files (x86)\MSI Afterburner\MSIAfterburner.exe".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub apps: Vec<AppEntry>,
    pub settings: Settings,
    pub next_id: u64,
}

pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("com", "stenly", "HypervisorLauncher")
        .map(|d| d.config_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_path() -> PathBuf {
    data_dir().join("config.json")
}

impl Config {
    pub fn load() -> Self {
        let path = config_path();
        let mut cfg = match std::fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str::<Config>(&text) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!("config.json parse error: {e} — starting fresh");
                    let _ = std::fs::rename(&path, path.with_extension("json.bak"));
                    Config::default()
                }
            },
            Err(_) => Config::default(),
        };
        if cfg.next_id == 0 {
            cfg.next_id = cfg.apps.iter().map(|a| a.id).max().unwrap_or(0) + 1;
        }
        cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
    }

    pub fn take_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }
}
