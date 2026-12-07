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
                        if let Some(file_name) =
                            Path::new(&lower).file_name().and_then(|f| f.to_str())
                        {
                            if !is_system_binary(file_name) {
                                full_paths.insert(lower.clone());
                                exes.insert(file_name.to_string());
                            }
                        }
                    }

                    if let Ok(parent_dir) = game_key.get_value::<String, _>("ExeParentDirectory") {
                        let dir_clean = parent_dir
                            .trim()
                            .trim_matches(['\\', '/'])
                            .to_lowercase();
                        if !is_generic_dir(&dir_clean) {
                            dirs.insert(dir_clean);
                        }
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
        if let Some(file_name) = exe_path.file_name().and_then(|f| f.to_str()) {
            let file_lower = file_name.to_lowercase();
            if is_system_binary(&file_lower) {
                return false;
            }
            if self.known_exes.contains(&file_lower) {
                return true;
            }
        }

        let path_str = exe_path.to_string_lossy().to_lowercase();
        if self.known_full_paths.contains(&path_str) {
            return true;
        }

        // Check immediate parent directory name only (avoids matching generic substrings)
        if let Some(parent_name) = exe_path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
        {
            let parent_lower = parent_name.to_lowercase();
            if !is_generic_dir(&parent_lower) && self.known_dirs.contains(&parent_lower) {
                return true;
            }
        }

        false
    }
}

fn is_generic_dir(dir: &str) -> bool {
    dir.is_empty()
        || matches!(
            dir,
            "bin"
                | "bin32"
                | "bin64"
                | "win32"
                | "win64"
                | "x64"
                | "x86"
                | "release"
                | "debug"
                | "game"
                | "games"
                | "windows"
                | "system32"
                | "syswow64"
                | "program files"
                | "program files (x86)"
                | "common"
                | "binaries"
                | "shipping"
                | "retail"
                | "app"
                | "data"
                | "client"
                | "launcher"
                | "steamapps"
        )
}

fn is_system_binary(name: &str) -> bool {
    matches!(
        name,
        "explorer.exe"
            | "svchost.exe"
            | "dwm.exe"
            | "taskmgr.exe"
            | "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "chrome.exe"
            | "msedge.exe"
            | "firefox.exe"
            | "discord.exe"
            | "devenv.exe"
            | "code.exe"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generic_dir_no_false_positives() {
        let mut store = WindowsGameStore {
            known_exes: HashSet::new(),
            known_full_paths: HashSet::new(),
            known_dirs: HashSet::new(),
        };
        store.known_dirs.insert("bin".to_string());
        store.known_dirs.insert("forzahorizon5".to_string());

        assert!(!store.is_windows_game(Path::new(r"C:\Tools\bin\myapp.exe")));
        assert!(store.is_windows_game(Path::new(r"C:\XboxGames\ForzaHorizon5\ForzaHorizon5.exe")));
    }

    #[test]
    fn test_system_binary_rejected_even_if_in_game_dir() {
        let mut store = WindowsGameStore {
            known_exes: HashSet::new(),
            known_full_paths: HashSet::new(),
            known_dirs: HashSet::new(),
        };
        store.known_dirs.insert("forzahorizon5".to_string());

        assert!(!store.is_windows_game(Path::new(r"C:\XboxGames\ForzaHorizon5\explorer.exe")));
    }
}
