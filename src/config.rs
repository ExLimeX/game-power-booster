use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use winreg::enums::*;
use winreg::RegKey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub custom_processes: Vec<String>,
    #[serde(default = "default_exclusions")]
    pub excluded_processes: Vec<String>,
    pub detect_steam: bool,
    pub detect_fullscreen_3d: bool,
    pub detect_windows_game_bar: bool,
    pub boost_only_foreground: bool,
    #[serde(default = "default_base_plan")]
    pub base_plan_guid: String,
    #[serde(default = "default_game_plan")]
    pub game_plan_guid: String,
    pub target_plan: String, // Legacy fallback
    pub auto_switch_enabled: bool,
    pub check_interval_secs: u64,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default = "default_false")]
    pub autostart: bool,
    #[serde(default = "default_language")]
    pub language: String,
}

fn default_language() -> String {
    crate::i18n::detect_system_language().code().to_string()
}

fn default_false() -> bool {
    false
}

fn default_true() -> bool {
    true
}

fn default_base_plan() -> String {
    "381b4222-f694-41f0-9685-ff5bb260df2e".to_string() // Balanced
}

fn default_game_plan() -> String {
    "e9a42b02-d5df-448d-aa00-03f14749eb61".to_string() // Ultimate Performance (or High)
}

fn default_exclusions() -> Vec<String> {
    vec![
        "wallpaper64.exe".to_string(),
        "wallpaper32.exe".to_string(),
        "wallpaperservice64.exe".to_string(),
        "wallpaperservice32.exe".to_string(),
        "webwallpaper64.exe".to_string(),
        "webwallpaper32.exe".to_string(),
        "ui32.exe".to_string(),
        "ui64.exe".to_string(),
        "gpuservice64.exe".to_string(),
        "gpuservice32.exe".to_string(),
    ]
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            custom_processes: vec![
                "cyberpunk2077.exe".to_string(),
                "witcher3.exe".to_string(),
                "cs2.exe".to_string(),
                "dota2.exe".to_string(),
            ],
            excluded_processes: default_exclusions(),
            detect_steam: true,
            detect_fullscreen_3d: true,
            detect_windows_game_bar: true,
            boost_only_foreground: false,
            base_plan_guid: default_base_plan(),
            game_plan_guid: default_game_plan(),
            target_plan: "Ultimate".to_string(),
            auto_switch_enabled: true,
            check_interval_secs: 2,
            close_to_tray: true,
            autostart: false,
            language: default_language(),
        }
    }
}

impl AppConfig {
    pub fn is_autostart_registered() -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(run_key) = hkcu.open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run") {
            if let Ok(val) = run_key.get_value::<String, _>("GamePowerBooster") {
                return !val.is_empty();
            }
        }
        false
    }

    pub fn set_autostart_registered(enable: bool) -> bool {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(run_key) = hkcu.open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_WRITE | KEY_READ,
        ) {
            if enable {
                if let Ok(exe_path) = std::env::current_exe() {
                    let cmd = format!("\"{}\" --minimized", exe_path.to_string_lossy());
                    return run_key.set_value("GamePowerBooster", &cmd).is_ok();
                }
            } else {
                let _ = run_key.delete_value("GamePowerBooster");
                return true;
            }
        }
        false
    }

    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            let dir = PathBuf::from(appdata).join("GamePowerBooster");
            let _ = fs::create_dir_all(&dir);
            dir.join("config.json")
        } else {
            PathBuf::from("config.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(data) = fs::read_to_string(&path) {
                if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&data) {
                    let mut changed = false;
                    // Ensure Wallpaper Engine is in exclusions if it was missing in old config
                    for def_ex in default_exclusions() {
                        if !cfg.excluded_processes.iter().any(|e| e.eq_ignore_ascii_case(&def_ex)) {
                            cfg.excluded_processes.push(def_ex);
                            changed = true;
                        }
                    }
                    let is_auto = Self::is_autostart_registered();
                    if cfg.autostart != is_auto {
                        cfg.autostart = is_auto;
                        changed = true;
                    }
                    if cfg.language.is_empty() {
                        cfg.language = default_language();
                        changed = true;
                    }
                    if !data.contains("\"language\"") {
                        changed = true;
                    }
                    if changed {
                        let _ = cfg.save();
                    }
                    return cfg;
                }
            }
        }
        let default = Self::default();
        let _ = default.save();
        default
    }

    pub fn save(&self) -> Result<(), std::io::Error> {
        let path = Self::config_path();
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)
    }

    pub fn add_process(&mut self, name: &str) -> bool {
        let clean = name.trim().to_lowercase();
        if clean.is_empty() {
            return false;
        }
        let clean = if clean.ends_with(".exe") {
            clean
        } else {
            format!("{}.exe", clean)
        };

        if !self.custom_processes.iter().any(|p| p.to_lowercase() == clean) {
            self.custom_processes.push(clean);
            let _ = self.save();
            true
        } else {
            false
        }
    }

    pub fn remove_process(&mut self, index: usize) {
        if index < self.custom_processes.len() {
            self.custom_processes.remove(index);
            let _ = self.save();
        }
    }

    pub fn add_exclusion(&mut self, name: &str) -> bool {
        let clean = name.trim().to_lowercase();
        if clean.is_empty() {
            return false;
        }
        let clean = if clean.ends_with(".exe") {
            clean
        } else {
            format!("{}.exe", clean)
        };

        if !self.excluded_processes.iter().any(|p| p.to_lowercase() == clean) {
            self.excluded_processes.push(clean);
            let _ = self.save();
            true
        } else {
            false
        }
    }

    pub fn remove_exclusion(&mut self, index: usize) {
        if index < self.excluded_processes.len() {
            self.excluded_processes.remove(index);
            let _ = self.save();
        }
    }

    pub fn is_excluded(&self, name: &str) -> bool {
        let lower = name.trim().to_lowercase();
        if lower.contains("wallpaper") {
            return true;
        }
        self.excluded_processes.iter().any(|e| e.to_lowercase() == lower)
    }
}
