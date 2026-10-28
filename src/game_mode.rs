use std::collections::HashSet;
use std::path::Path;
use winreg::enums::*;
use winreg::RegKey;

#[derive(Debug, Clone)]
pub struct WindowsGameStore {
    pub known_exes: HashSet<String>,
    pub known_full_paths: HashSet<String>,
    pub known_dirs: HashSet<String>,
}

impl WindowsGameStore {
    pub fn new() -> Self {
        let mut store = Self {
            known_exes: HashSet::new(),
            known_full_paths: HashSet::new(),
            known_dirs: HashSet::new(),
        };
        store.refresh();
        store
    }

    pub fn refresh(&mut self) {
        let mut exes = HashSet::new();
        let mut full_paths = HashSet::new();
        let mut dirs = HashSet::new();

        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(children_key) = hkcu.open_subkey(r"System\GameConfigStore\Children") {
            for subkey_name in children_key.enum_keys().filter_map(|r| r.ok()) {
                if let Ok(game_key) = children_key.open_subkey(&subkey_name) {
                    if let Ok(full_path) = game_key.get_value::<String, _>("MatchedExeFullPath") {
                        let lower = full_path.to_lowercase();
                        full_paths.insert(lower.clone());
                        if let Some(file_name) = Path::new(&lower).file_name().and_then(|f| f.to_str()) {
                            exes.insert(file_name.to_string());
                        }
                    }

                    if let Ok(parent_dir) = game_key.get_value::<String, _>("ExeParentDirectory") {
                        dirs.insert(parent_dir.to_lowercase());
                    }
                }
            }
        }

        self.known_exes = exes;
        self.known_full_paths = full_paths;
        self.known_dirs = dirs;
    }

    /// Check if path or file name matches Windows GameConfigStore entries
    pub fn is_windows_game(&self, exe_path: &Path) -> bool {
        let path_str = exe_path.to_string_lossy().to_lowercase();
        if self.known_full_paths.contains(&path_str) {
            return true;
        }

        if let Some(file_name) = exe_path.file_name().and_then(|f| f.to_str()) {
            let file_lower = file_name.to_lowercase();
            // Don't match generic executables like explorer.exe or cmd.exe
            if !is_system_binary(&file_lower) && self.known_exes.contains(&file_lower) {
                return true;
            }
        }

        // Check if parent folder matches known game directory
        for dir in &self.known_dirs {
            let search_pattern = format!(r"\{}\", dir);
            if path_str.contains(&search_pattern) {
                return true;
            }
        }

        false
    }
}

fn is_system_binary(name: &str) -> bool {
    let system_binaries = [
        "explorer.exe",
        "svchost.exe",
        "dwm.exe",
        "taskmgr.exe",
        "cmd.exe",
        "powershell.exe",
        "pwsh.exe",
        "chrome.exe",
        "msedge.exe",
        "firefox.exe",
        "discord.exe",
        "devenv.exe",
        "code.exe",
    ];
    system_binaries.contains(&name)
}
