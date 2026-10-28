use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use winreg::enums::*;
use winreg::RegKey;

#[derive(Debug, Clone)]
pub struct SteamDetector {
    pub library_paths: Vec<PathBuf>,
    pub known_game_exes: HashSet<String>,
}

impl SteamDetector {
    pub fn new() -> Self {
        let mut detector = Self {
            library_paths: Vec::new(),
            known_game_exes: HashSet::new(),
        };
        detector.refresh();
        detector
    }

    pub fn refresh(&mut self) {
        let mut libraries = Vec::new();

        // 1. Locate Steam root path
        if let Some(steam_root) = Self::find_steam_root() {
            libraries.push(steam_root.clone());

            // 2. Parse libraryfolders.vdf
            let vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
            if vdf_path.exists() {
                if let Ok(content) = fs::read_to_string(&vdf_path) {
                    for lib in Self::parse_vdf_libraries(&content) {
                        if !libraries.contains(&lib) {
                            libraries.push(lib);
                        }
                    }
                }
            }
        }

        self.library_paths = libraries;
        self.index_steam_game_exes();
    }

    fn index_steam_game_exes(&mut self) {
        let mut exes = HashSet::new();
        let excluded = [
            "steam.exe",
            "steamwebhelper.exe",
            "steamservice.exe",
            "gameoverlayui.exe",
            "streaming_client.exe",
            "steamerrorreporter.exe",
            "wallpaper64.exe",
            "wallpaper32.exe",
            "wallpaperservice64.exe",
            "wallpaperservice32.exe",
            "webwallpaper64.exe",
            "webwallpaper32.exe",
            "ui32.exe",
            "ui64.exe",
            "gpuservice64.exe",
            "gpuservice32.exe",
        ];

        for lib in &self.library_paths {
            let common = lib.join("steamapps").join("common");
            if common.exists() && common.is_dir() {
                Self::collect_exes_shallow(&common, 0, 2, &mut exes);
            }
        }

        for ex in excluded {
            exes.remove(ex);
        }

        self.known_game_exes = exes;
    }

    fn collect_exes_shallow(dir: &Path, depth: usize, max_depth: usize, out: &mut HashSet<String>) {
        if depth > max_depth {
            return;
        }
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        if ext.eq_ignore_ascii_case("exe") {
                            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                                let lower = name.to_lowercase();
                                let path_str = path.to_string_lossy().to_lowercase();
                                if lower.contains("wallpaper")
                                    || path_str.contains("wallpaper_engine")
                                    || lower == "ui32.exe"
                                    || lower == "ui64.exe"
                                {
                                    continue;
                                }
                                out.insert(lower);
                            }
                        }
                    }
                } else if path.is_dir() && depth < max_depth {
                    Self::collect_exes_shallow(&path, depth + 1, max_depth, out);
                }
            }
        }
    }

    fn find_steam_root() -> Option<PathBuf> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(steam_key) = hkcu.open_subkey("Software\\Valve\\Steam") {
            if let Ok(path_str) = steam_key.get_value::<String, _>("SteamPath") {
                let path = PathBuf::from(path_str.replace('/', "\\"));
                if path.exists() {
                    return Some(path);
                }
            }
        }

        let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
        if let Ok(steam_key) = hklm.open_subkey("SOFTWARE\\WOW6432Node\\Valve\\Steam") {
            if let Ok(path_str) = steam_key.get_value::<String, _>("InstallPath") {
                let path = PathBuf::from(path_str);
                if path.exists() {
                    return Some(path);
                }
            }
        }

        let default_path = PathBuf::from(r"C:\Program Files (x86)\Steam");
        if default_path.exists() {
            return Some(default_path);
        }

        None
    }

    fn parse_vdf_libraries(content: &str) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("\"path\"") {
                let parts: Vec<&str> = trimmed.split('"').collect();
                if parts.len() >= 4 {
                    let raw_path = parts[3];
                    let normalized = raw_path.replace("\\\\", "\\").replace('/', "\\");
                    let p = PathBuf::from(normalized);
                    if p.exists() {
                        paths.push(p);
                    }
                }
            }
        }
        paths
    }

    pub fn is_known_steam_exe(&self, name: &str) -> bool {
        self.known_game_exes.contains(&name.to_lowercase())
    }

    pub fn is_steam_game(&self, exe_path: &Path) -> bool {
        let path_str = exe_path.to_string_lossy().to_lowercase();
        let is_in_common = path_str.contains(r"\steamapps\common\") || path_str.contains("/steamapps/common/");
        if !is_in_common || path_str.contains("wallpaper") {
            return false;
        }

        let file_name = exe_path
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("")
            .to_lowercase();

        let excluded = [
            "steam.exe",
            "steamwebhelper.exe",
            "steamservice.exe",
            "gameoverlayui.exe",
            "streaming_client.exe",
            "steamerrorreporter.exe",
            "wallpaper64.exe",
            "wallpaper32.exe",
            "wallpaperservice64.exe",
            "wallpaperservice32.exe",
            "webwallpaper64.exe",
            "webwallpaper32.exe",
            "ui32.exe",
            "ui64.exe",
            "gpuservice64.exe",
            "gpuservice32.exe",
        ];

        !excluded.contains(&file_name.as_str())
    }
}
