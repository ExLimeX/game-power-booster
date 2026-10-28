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
    fn OpenProcess(dw_desired_access: DWORD, b_inherit_handle: BOOL, dw_process_id: DWORD) -> HANDLE;
    fn WaitForSingleObject(h_handle: HANDLE, dw_milliseconds: DWORD) -> DWORD;
}

#[derive(Debug, Clone)]
pub struct DetectionResult {
    pub is_game: bool,
    pub process_name: String,
    pub reason: String,
}

pub struct GameDetector {
    pub win_api: WinApi,
    pub steam: SteamDetector,
    pub game_store: WindowsGameStore,
    last_fg_hwnd: HANDLE,
    cached_fg: Option<(u32, std::path::PathBuf, String)>,
    last_result: Option<DetectionResult>,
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
            last_game_pid: None,
            last_bg_game_name: None,
            bg_scan_tick: 0,
        }
    }

    pub fn refresh_caches(&mut self) {
        self.steam.refresh();
        self.game_store.refresh();
        self.last_fg_hwnd = std::ptr::null_mut();
        self.cached_fg = None;
        self.last_result = None;
        self.last_game_pid = None;
        self.last_bg_game_name = None;
        self.bg_scan_tick = 0;
    }

    pub fn check_game(&mut self, config: &AppConfig) -> DetectionResult {
        let fg_hwnd = self.win_api.get_raw_foreground_window();

        // 1. Instant Cache Hit Check (< 10 nanoseconds, 0% CPU)
        if !fg_hwnd.is_null() && fg_hwnd == self.last_fg_hwnd {
            if let Some(ref prev) = self.last_result {
                if prev.is_game {
                    // Current foreground is STILL the active game!
                    return prev.clone();
                }
                // Foreground is NOT a game. If boost_only_foreground is true, nothing else to check!
                if config.boost_only_foreground {
                    return prev.clone();
                }
                // If boost_only_foreground is false, check if a previously active background game is still alive:
                if let Some(pid) = self.last_game_pid {
                    unsafe {
                        let h_proc = OpenProcess(SYNCHRONIZE, 0, pid);
                        if !h_proc.is_null() {
                            let wait = WaitForSingleObject(h_proc, 0);
                            CloseHandle(h_proc);
                            if wait == WAIT_TIMEOUT {
                                return DetectionResult {
                                    is_game: true,
                                    process_name: self.last_bg_game_name.clone().unwrap_or_default(),
                                    reason: "Фоновий ігровий процес".to_string(),
                                };
                            }
                        }
                    }
                    // Process exited
                    self.last_game_pid = None;
                    self.last_bg_game_name = None;
                    let not_game = DetectionResult {
                        is_game: false,
                        process_name: String::new(),
                        reason: "Очікування гри".to_string(),
                    };
                    self.last_result = Some(not_game.clone());
                    return not_game;
                }
                // No background game tracked, and foreground window is unchanged -> 100% still not a game
                return prev.clone();
            }
        }

        // 2. Foreground Window has changed or not yet cached
        self.last_fg_hwnd = fg_hwnd;
        self.cached_fg = self.win_api.get_process_for_hwnd(fg_hwnd);

        if let Some((pid, path, file_name)) = self.cached_fg.as_ref() {
            let pid = *pid;
            let lower_name = file_name.to_lowercase();

            if !config.is_excluded(&lower_name) && !is_system_process(&lower_name) {
                // A. Check user custom list
                if config.custom_processes.iter().any(|p| p.eq_ignore_ascii_case(&lower_name)) {
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: format!("Активне вікно: {}", file_name),
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }

                // B. Check Steam (via indexed name or path)
                if config.detect_steam && (self.steam.is_known_steam_exe(&lower_name) || self.steam.is_steam_game(path)) {
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: format!("Steam гра: {}", file_name),
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }

                // C. Check Windows GameConfigStore
                if config.detect_windows_game_bar && (self.game_store.known_exes.contains(&lower_name) || self.game_store.is_windows_game(path)) {
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: format!("Windows гра: {}", file_name),
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }

                // D. Check DirectX 3D Fullscreen ONLY for unknown non-system apps!
                if config.detect_fullscreen_3d && self.win_api.is_d3d_fullscreen() {
                    self.last_game_pid = Some(pid);
                    self.last_bg_game_name = Some(file_name.clone());
                    let res = DetectionResult {
                        is_game: true,
                        process_name: file_name.clone(),
                        reason: "DirectX 3D Fullscreen".to_string(),
                    };
                    self.last_result = Some(res.clone());
                    return res;
                }
            }
        }

        // 3. Foreground window is NOT a game
        // If boost_only_foreground is false, check if a previously active background game is still alive:
        if !config.boost_only_foreground {
            if let Some(pid) = self.last_game_pid {
                unsafe {
                    let h_proc = OpenProcess(SYNCHRONIZE, 0, pid);
                    if !h_proc.is_null() {
                        let wait = WaitForSingleObject(h_proc, 0);
                        CloseHandle(h_proc);
                        if wait == WAIT_TIMEOUT {
                            let res = DetectionResult {
                                is_game: true,
                                process_name: self.last_bg_game_name.clone().unwrap_or_default(),
                                reason: "Фоновий ігровий процес".to_string(),
                            };
                            self.last_result = Some(res.clone());
                            return res;
                        }
                    }
                }
                self.last_game_pid = None;
                self.last_bg_game_name = None;
            }

            // Ultra-lazy fallback process snapshot (only every 30-60s if no game is running)
            self.bg_scan_tick = self.bg_scan_tick.wrapping_add(1);
            if self.bg_scan_tick % 10 == 0 {
                unsafe {
                    let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
                    if !snap.is_null() && snap != (-1isize as HANDLE) {
                        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
                        entry.dw_size = std::mem::size_of::<PROCESSENTRY32W>() as DWORD;

                        if Process32FirstW(snap, &mut entry) != 0 {
                            let mut buf = [0u8; 128];
                            loop {
                                let len = u16_slice_to_ascii_lower(&entry.sz_exe_file, &mut buf);
                                if len > 0 {
                                    if let Ok(lower) = std::str::from_utf8(&buf[..len]) {
                                        if !config.is_excluded(lower) && !is_system_process(lower) {
                                            if config.custom_processes.iter().any(|p| p.eq_ignore_ascii_case(lower))
                                                || (config.detect_steam && self.steam.is_known_steam_exe(lower))
                                                || (config.detect_windows_game_bar && self.game_store.known_exes.contains(lower))
                                            {
                                                let exe_name = String::from_utf16_lossy(&entry.sz_exe_file[..len]);
                                                self.last_game_pid = Some(entry.th32_process_id);
                                                self.last_bg_game_name = Some(exe_name.clone());
                                                CloseHandle(snap);
                                                let res = DetectionResult {
                                                    is_game: true,
                                                    process_name: exe_name,
                                                    reason: format!("Фоновий процес: {}", lower),
                                                };
                                                self.last_result = Some(res.clone());
                                                return res;
                                            }
                                        }
                                    }
                                }

                                if Process32NextW(snap, &mut entry) == 0 {
                                    break;
                                }
                            }
                        }
                        CloseHandle(snap);
                    }
                }
            }
        }

        let res = DetectionResult {
            is_game: false,
            process_name: String::new(),
            reason: "Очікування гри".to_string(),
        };
        self.last_result = Some(res.clone());
        res
    }
}

fn u16_slice_to_ascii_lower(slice: &[u16], out: &mut [u8; 128]) -> usize {
    let mut i = 0;
    while i < slice.len() && i < out.len() && slice[i] != 0 {
        let c = slice[i];
        out[i] = if c < 128 { (c as u8).to_ascii_lowercase() } else { b'?' };
        i += 1;
    }
    i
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
    )
}
