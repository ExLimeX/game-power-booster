#![allow(clippy::upper_case_acronyms)]

use std::ffi::c_void;
use std::path::PathBuf;

type HWND = *mut c_void;
type HANDLE = *mut c_void;
type DWORD = u32;
type BOOL = i32;
type HRESULT = i32;

const PROCESS_QUERY_LIMITED_INFORMATION: DWORD = 0x1000;
const PROCESS_QUERY_INFORMATION: DWORD = 0x0400;

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(desired_access: DWORD, inherit_handle: BOOL, process_id: DWORD) -> HANDLE;
    fn CloseHandle(object: HANDLE) -> BOOL;
    fn QueryFullProcessImageNameW(
        process: HANDLE,
        flags: DWORD,
        exe_name: *mut u16,
        size: *mut DWORD,
    ) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> HWND;
    fn GetWindowThreadProcessId(hwnd: HWND, pid: *mut DWORD) -> DWORD;
}

#[link(name = "shell32")]
extern "system" {
    fn SHQueryUserNotificationState(pquns: *mut u32) -> HRESULT;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct WinApi;

impl WinApi {
    pub fn new() -> Self {
        Self
    }

    /// Check if DirectX / Fullscreen 3D application is currently active.
    /// QUNS_PRESENTATION_MODE = 3
    /// QUNS_RUNNING_D3D_FULL_SCREEN = 4
    pub fn is_d3d_fullscreen(&self) -> bool {
        let mut state: u32 = 0;
        let hr = unsafe { SHQueryUserNotificationState(&mut state) };
        if hr == 0 {
            return state == 3 || state == 4;
        }
        false
    }

    pub fn get_raw_foreground_window(&self) -> HWND {
        unsafe { GetForegroundWindow() }
    }

    pub fn get_process_for_hwnd(&self, hwnd: HWND) -> Option<(u32, PathBuf, String)> {
        if hwnd.is_null() {
            return None;
        }

        unsafe {
            let mut pid: DWORD = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return None;
            }

            let mut handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle.is_null() {
                handle = OpenProcess(PROCESS_QUERY_INFORMATION, 0, pid);
            }
            if handle.is_null() {
                return None;
            }

            let mut buffer = [0u16; 1024];
            let mut size: DWORD = buffer.len() as DWORD;
            let success = QueryFullProcessImageNameW(handle, 0, buffer.as_mut_ptr(), &mut size);
            CloseHandle(handle);

            if success != 0 && size > 0 {
                let path_str = String::from_utf16_lossy(&buffer[..size as usize]);
                let path = PathBuf::from(&path_str);
                let file_name = path
                    .file_name()
                    .and_then(|f| f.to_str())
                    .unwrap_or("")
                    .to_string();
                if !file_name.is_empty() {
                    return Some((pid, path, file_name));
                }
            }
        }
        None
    }
}
