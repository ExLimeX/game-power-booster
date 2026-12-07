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

const EXCLUDED_STEAM_EXES: &[&str] = &[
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

        if let Some(steam_root) = Self::find_steam_root() {
            libraries.push(steam_root.clone());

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

        for lib in &self.library_paths {
            let common = lib.join("steamapps").join("common");
            if common.exists() && common.is_dir() {
                Self::collect_exes_shallow(&common, 0, 4, &mut exes);
            }
        }

        for ex in EXCLUDED_STEAM_EXES {
            exes.remove(*ex);
        }

        self.known_game_exes = exes;
    }

    fn collect_exes_shallow(
        dir: &Path,
        depth: usize,
        max_depth: usize,
        out: &mut HashSet<String>,
    ) {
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
                                if is_excluded_steam_helper(&lower) {
                                    continue;
                                }
                                out.insert(lower);
                            }
                        }
                    }
                } else if path.is_dir() && depth < max_depth {
                    if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                        let dir_lower = dir_name.to_lowercase();
                        if is_redist_or_non_game_dir(&dir_lower) {
                            continue;
                        }
                    }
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

    fn parse_vdf_raw_paths(content: &str) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("\"path\"") {
                let parts: Vec<&str> = trimmed.split('"').collect();
                if parts.len() >= 4 {
                    let raw_path = parts[3];
                    let normalized = raw_path.replace("\\\\", "\\").replace('/', "\\");
                    if !normalized.is_empty() {
                        paths.push(PathBuf::from(normalized));
                    }
                }
            }
        }
        paths
    }

    fn parse_vdf_libraries(content: &str) -> Vec<PathBuf> {
        Self::parse_vdf_raw_paths(content)
            .into_iter()
            .filter(|p| p.exists())
            .collect()
    }

    pub fn is_known_steam_exe(&self, name: &str) -> bool {
        self.known_game_exes.contains(&name.to_lowercase())
    }

    pub fn is_steam_game(&self, exe_path: &Path) -> bool {
        let path_str = exe_path.to_string_lossy().to_lowercase();
        let is_in_common =
            path_str.contains(r"\steamapps\common\") || path_str.contains("/steamapps/common/");
        if !is_in_common || path_str.contains("wallpaper") {
            return false;
        }

        let file_name = exe_path
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("")
            .to_lowercase();

        !is_excluded_steam_helper(&file_name)
    }
}

fn is_redist_or_non_game_dir(dir_lower: &str) -> bool {
    dir_lower.contains("wallpaper_engine")
        || matches!(
            dir_lower,
            "_commonredist"
                | "directx"
                | "vcredist"
                | "dotnet"
                | "redist"
                | "easyanticheat"
                | "battleye"
                | "__installer"
                | "support"
        )
}

fn is_excluded_steam_helper(lower: &str) -> bool {
    if lower.is_empty() || lower.contains("wallpaper") {
        return true;
    }
    if EXCLUDED_STEAM_EXES.contains(&lower) {
        return true;
    }
    lower.starts_with("unins")
        || lower.starts_with("setup")
        || lower.starts_with("vc_redist")
        || lower.starts_with("dxsetup")
        || lower.starts_with("ue4prereq")
        || lower.starts_with("ueprereq")
        || lower.starts_with("crashreport")
        || lower.starts_with("crashhandler")
        || lower.starts_with("unitycrashhandler")
        || lower.starts_with("dotnetfx")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_vdf_raw_paths() {
        let sample = r#"
        "libraryfolders"
        {
            "0"
            {
                "path"      "C:\\Program Files (x86)\\Steam"
            }
            "1"
            {
                "path"      "D:\\SteamLibrary"
            }
        }
        "#;
        let parsed = SteamDetector::parse_vdf_raw_paths(sample);
        assert_eq!(
            parsed,
            vec![
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"D:\SteamLibrary"),
            ]
        );
    }

    #[test]
    fn test_is_steam_game_and_helpers() {
        let det = SteamDetector {
            library_paths: Vec::new(),
            known_game_exes: HashSet::new(),
        };
        assert!(det.is_steam_game(Path::new(r"D:\SteamLibrary\steamapps\common\CS2\game\bin\win64\cs2.exe")));
        assert!(!det.is_steam_game(Path::new(r"C:\Steam\steamapps\common\wallpaper_engine\wallpaper64.exe")));
        assert!(!det.is_steam_game(Path::new(r"D:\SteamLibrary\steamapps\common\Game\vc_redist.x64.exe")));
    }
}
