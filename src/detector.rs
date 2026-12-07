#![allow(clippy::upper_case_acronyms)]

use crate::config::AppConfig;
use crate::game_mode::WindowsGameStore;
use crate::steam::SteamDetector;
use crate::win_api::WinApi;
use std::ffi::c_void;

type HANDLE = *mut c_void;
type BOOL = i32;
type DWORD = u32;

const SYNCHRONIZE: DWORD = 0x00100000;
const WAIT_TIMEOUT: DWORD = 0x00000102;
const TH32CS_SNAPPROCESS: DWORD = 0x00000002;

#[repr(C)]
struct PROCESSENTRY32W {
    dw_size: DWORD,
    cnt_usage: DWORD,
    th32_process_id: DWORD,
    th32_default_heap_id: usize,
    th32_module_id: DWORD,
    cnt_threads: DWORD,
    th32_parent_process_id: DWORD,
    pc_pri_class_base: i32,
    dw_flags: DWORD,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(dw_flags: DWORD, th32_process_id: DWORD) -> HANDLE;
    fn Process32FirstW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
    fn Process32NextW(h_snapshot: HANDLE, lppe: *mut PROCESSENTRY32W) -> BOOL;
    fn CloseHandle(handle: HANDLE) -> BOOL;
    fn OpenProcess(
        dw_desired_access: DWORD,
        b_inherit_handle: BOOL,
        dw_process_id: DWORD,
    ) -> HANDLE;
    fn WaitForSingleObject(h_handle: HANDLE, dw_milliseconds: DWORD) -> DWORD;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetectionReason {
    Standby,
    CustomWindow(String),
    SteamGame(String),
    WindowsGame(String),
    DirectXFullscreen,
    BackgroundActive,
    BackgroundProcess(String),
}

#[derive(Debug, Clone)]
pub struct DetectionResult {
    pub is_game: bool,
    pub process_name: String,
    pub reason: DetectionReason,
}

impl DetectionResult {
    pub fn standby() -> Self {
        Self {
            is_game: false,
            process_name: String::new(),
            reason: DetectionReason::Standby,
        }
    }
}

pub struct GameDetector {
    pub win_api: WinApi,
    pub steam: SteamDetector,
    pub game_store: WindowsGameStore,
    last_fg_hwnd: HANDLE,
    cached_fg: Option<(u32, std::path::PathBuf, String)>,
    last_result: Option<DetectionResult>,
    last_fg_is_game: bool,
    last_game_pid: Option<u32>,
    last_bg_game_name: Option<String>,
    bg_scan_tick: u32,
}

impl GameDetector {
    pub fn new() -> Self {
        Self {
            win_api: WinApi::new(),
            steam: SteamDetector::new(),
            game_store: WindowsGameStore::new(),
            last_fg_hwnd: std::ptr::null_mut(),
            cached_fg: None,
            last_result: None,
            last_fg_is_game: false,
            last_game_pid: None,
            last_bg_game_name: None,
            bg_scan_tick: 0,
        }
    }

    pub fn invalidate_cache(&mut self) {
        self.last_fg_hwnd = std::ptr::null_mut();
        self.cached_fg = None;
        self.last_result = None;
        self.last_fg_is_game = false;
        self.bg_scan_tick = 0;
    }

    pub fn refresh_caches(&mut self) {
        self.steam.refresh();
        self.game_store.refresh();
        self.invalidate_cache();
        self.last_game_pid = None;
        self.last_bg_game_name = None;
    }

    fn is_pid_alive(pid: u32) -> bool {
        unsafe {
            let h_proc = OpenProcess(SYNCHRONIZE, 0, pid);
            if h_proc.is_null() {
                return false;
            }
            let wait = WaitForSingleObject(h_proc, 0);
            CloseHandle(h_proc);
            wait == WAIT_TIMEOUT
        }
    }

    fn scan_background_processes(&mut self, config: &AppConfig) -> Option<DetectionResult> {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap.is_null() || snap == (-1isize as HANDLE) {
                return None;
            }

            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dw_size = std::mem::size_of::<PROCESSENTRY32W>() as DWORD;

            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    let (exe_name, lower) = decode_exe_name(&entry.sz_exe_file);
                    if !lower.is_empty() && !config.is_excluded(&lower) && !is_system_process(&lower)
                    {
                        let matched = config
                            .custom_processes
                            .iter()
                            .any(|p| p.eq_ignore_ascii_case(&lower))
                            || (config.detect_steam && self.steam.is_known_steam_exe(&lower))
                            || (config.detect_windows_game_bar
                                && self.game_store.known_exes.contains(&lower));

                        if matched {
                            self.last_game_pid = Some(entry.th32_process_id);
                            self.last_bg_game_name = Some(exe_name.clone());
                            CloseHandle(snap);
                            let res = DetectionResult {
                                is_game: true,
                                process_name: exe_name,
                                reason: DetectionReason::BackgroundProcess(lower),
                            };
                            self.last_result = Some(res.clone());
                            return Some(res);
                        }
                    }

                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        None
    }

    pub fn check_game(&mut self, config: &AppConfig) -> DetectionResult {
        let fg_hwnd = self.win_api.get_raw_foreground_window();

        // 1. Instant Cache Hit Check (< 10 nanoseconds, 0% CPU when foreground is a known game)
        if !fg_hwnd.is_null() && fg_hwnd == self.last_fg_hwnd {
            if self.last_fg_is_game {
                if let Some(ref prev) = self.last_result {
                    return prev.clone();
                }
            } else {
                // Re-check DirectX 3D fullscreen in case an app transitioned to fullscreen in-place
                if config.detect_fullscreen_3d {
                    if let Some((pid, _, ref file_name)) = self.cached_fg {
                        let lower_name = file_name.to_lowercase();
                        if !config.is_excluded(&lower_name)
                            && !is_system_process(&lower_name)
                            && self.win_api.is_d3d_fullscreen()
                        {
                            self.last_fg_is_game = true;
                            self.last_game_pid = Some(pid);
                            self.last_bg_game_name = Some(file_name.clone());
                            let res = DetectionResult {
                                is_game: true,
                                process_name: file_name.clone(),
                                reason: DetectionReason::DirectXFullscreen,
                            };
                            self.last_result = Some(res.clone());
                            return res;
                        }
                    }
                }

                if !config.boost_only_foreground {
                    if let Some(pid) = self.last_game_pid {
                        if Self::is_pid_alive(pid) {
                            let res = DetectionResult {
                                is_game: true,
                                process_name: self.last_bg_game_name.clone().unwrap_or_default(),
                                reason: DetectionReason::BackgroundActive,
                            };
                            self.last_result = Some(res.clone());
                            return res;
                        }
                        self.last_game_pid = None;
                        self.last_bg_game_name = None;
                        let standby = DetectionResult::standby();
                        self.last_result = Some(standby.clone());
                        return standby;
                    }

                    // Lazy background fallback scan every ~60s on timer ticks
                    self.bg_scan_tick = self.bg_scan_tick.wrapping_add(1);
                    if self.bg_scan_tick.is_multiple_of(6) {
                        if let Some(res) = self.scan_background_processes(config) {
                            return res;
                        }
                    }
                }

                let standby = DetectionResult::standby();
                self.last_result = Some(standby.clone());
                return standby;
            }
        }

        // 2. Foreground Window has changed or cache was invalidated
        self.last_fg_hwnd = fg_hwnd;
        self.cached_fg = self.win_api.get_process_for_hwnd(fg_hwnd);
        self.last_fg_is_game = false;

        if let Some((pid, path, file_name)) = self.cached_fg.as_ref() {
            let pid = *pid;
            let lower_name = file_name.to_lowercase();

            if !config.is_excluded(&lower_name) && !is_system_process(&lower_name) {
                // A. Check user custom list
                if config
                    .custom_processes
                    .iter()
                    .any(|p| p.eq_ignore_ascii_case(&lower_name))
                {
                    self.last_fg_is_game = true;
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: DetectionReason::CustomWindow(file_name.clone()),
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }

                // B. Check Steam (via indexed name or path)
                if config.detect_steam
                    && (self.steam.is_known_steam_exe(&lower_name)
                        || self.steam.is_steam_game(path))
                {
                    self.last_fg_is_game = true;
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: DetectionReason::SteamGame(file_name.clone()),
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }

                // C. Check Windows GameConfigStore
                if config.detect_windows_game_bar
                    && (self.game_store.known_exes.contains(&lower_name)
                        || self.game_store.is_windows_game(path))
                {
                    self.last_fg_is_game = true;
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: DetectionReason::WindowsGame(file_name.clone()),
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }

                // D. Check DirectX 3D Fullscreen ONLY for unknown non-system apps
                if config.detect_fullscreen_3d && self.win_api.is_d3d_fullscreen() {
                    self.last_fg_is_game = true;
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: DetectionReason::DirectXFullscreen,
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }
            }
        }

        // 3. Foreground window is NOT a game
        if !config.boost_only_foreground {
            if let Some(pid) = self.last_game_pid {
                if Self::is_pid_alive(pid) {
                    let res = DetectionResult {
                        is_game: true,
                        process_name: self.last_bg_game_name.clone().unwrap_or_default(),
                        reason: DetectionReason::BackgroundActive,
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }
                self.last_game_pid = None;
                self.last_bg_game_name = None;
            }

            self.bg_scan_tick = self.bg_scan_tick.wrapping_add(1);
            if self.bg_scan_tick.is_multiple_of(6) {
                if let Some(res) = self.scan_background_processes(config) {
                    return res;
                }
            }
        }

        let res = DetectionResult::standby();
        self.last_result = Some(res.clone());
        res
    }
}

fn decode_exe_name(slice: &[u16]) -> (String, String) {
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    if end == 0 {
        return (String::new(), String::new());
    }
    let sub = &slice[..end];
    if sub.iter().all(|&c| c < 128) && end <= 260 {
        let mut raw = [0u8; 260];
        let mut lower = [0u8; 260];
        for (i, &c) in sub.iter().enumerate() {
            let b = c as u8;
            raw[i] = b;
            lower[i] = b.to_ascii_lowercase();
        }
        let s = String::from_utf8_lossy(&raw[..end]).into_owned();
        let l = String::from_utf8_lossy(&lower[..end]).into_owned();
        return (s, l);
    }
    let s = String::from_utf16_lossy(sub);
    let l = s.to_lowercase();
    (s, l)
}

fn is_system_process(lower: &str) -> bool {
    matches!(
        lower,
        "system"
            | "idle"
            | "registry"
            | "smss.exe"
            | "csrss.exe"
            | "wininit.exe"
            | "services.exe"
            | "lsass.exe"
            | "svchost.exe"
            | "fontdrvhost.exe"
            | "dwm.exe"
            | "spoolsv.exe"
            | "taskhostw.exe"
            | "explorer.exe"
            | "sihost.exe"
            | "ctfmon.exe"
            | "searchindexer.exe"
            | "runtimebroker.exe"
            | "shellexperiencehost.exe"
            | "startmenuexperiencehost.exe"
            | "searchhost.exe"
            | "textinputhost.exe"
            | "conhost.exe"
            | "audiodg.exe"
            | "wlanext.exe"
            | "dashost.exe"
            | "securityhealthservice.exe"
            | "msmpeng.exe"
            | "nissrv.exe"
            | "smartscreen.exe"
            | "chrome.exe"
            | "msedge.exe"
            | "firefox.exe"
            | "opera.exe"
            | "brave.exe"
            | "discord.exe"
            | "spotify.exe"
            | "telegram.exe"
            | "steam.exe"
            | "steamwebhelper.exe"
            | "gameoverlayui.exe"
            | "steamservice.exe"
            | "powershell.exe"
            | "cmd.exe"
            | "pwsh.exe"
            | "taskmgr.exe"
            | "code.exe"
            | "game-power-booster.exe"
            | "game-power-booster-x86.exe"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_exe_name_ascii_and_unicode() {
        let mut buf = [0u16; 260];
        let name = "MyGame_X64.EXE";
        for (i, u) in name.encode_utf16().enumerate() {
            buf[i] = u;
        }
        let (raw, lower) = decode_exe_name(&buf);
        assert_eq!(raw, "MyGame_X64.EXE");
        assert_eq!(lower, "mygame_x64.exe");

        let mut ubuf = [0u16; 260];
        let uname = "Ігра.exe";
        for (i, u) in uname.encode_utf16().enumerate() {
            ubuf[i] = u;
        }
        let (uraw, ulower) = decode_exe_name(&ubuf);
        assert_eq!(uraw, "Ігра.exe");
        assert_eq!(ulower, "ігра.exe");
    }

    #[test]
    fn test_is_system_process() {
        assert!(is_system_process("explorer.exe"));
        assert!(is_system_process("game-power-booster.exe"));
        assert!(is_system_process("game-power-booster-x86.exe"));
        assert!(!is_system_process("witcher3.exe"));
    }
}
