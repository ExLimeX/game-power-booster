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
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn OpenProcess(desired_access: DWORD, inherit_handle: BOOL, process_id: DWORD) -> HANDLE;
    fn CloseHandle(object: HANDLE) -> BOOL;
    fn QueryFullProcessImageNameW(
        process: HANDLE,
        flags: DWORD,
        exe_name: *mut u16,
        size: *mut DWORD,
    ) -> BOOL;
}

type GetForegroundWindowFn = unsafe extern "system" fn() -> HWND;
type GetWindowThreadProcessIdFn = unsafe extern "system" fn(hwnd: HWND, pid: *mut DWORD) -> DWORD;
type SHQueryUserNotificationStateFn = unsafe extern "system" fn(pquns: *mut u32) -> HRESULT;

#[derive(Clone)]
pub struct WinApi {
    get_foreground_window: Option<GetForegroundWindowFn>,
    get_window_thread_process_id: Option<GetWindowThreadProcessIdFn>,
    sh_query_user_notification_state: Option<SHQueryUserNotificationStateFn>,
}

unsafe impl Send for WinApi {}
unsafe impl Sync for WinApi {}

impl WinApi {
    pub fn new() -> Self {
        unsafe {
            let user32 = LoadLibraryA(b"user32.dll\0".as_ptr());
            let shell32 = LoadLibraryA(b"shell32.dll\0".as_ptr());

            let get_fg = if !user32.is_null() {
                let ptr = GetProcAddress(user32, b"GetForegroundWindow\0".as_ptr());
                if !ptr.is_null() {
                    Some(std::mem::transmute(ptr))
                } else {
                    None
                }
            } else {
                None
            };

            let get_pid = if !user32.is_null() {
                let ptr = GetProcAddress(user32, b"GetWindowThreadProcessId\0".as_ptr());
                if !ptr.is_null() {
                    Some(std::mem::transmute(ptr))
                } else {
                    None
                }
            } else {
                None
            };

            let sh_query = if !shell32.is_null() {
                let ptr = GetProcAddress(shell32, b"SHQueryUserNotificationState\0".as_ptr());
                if !ptr.is_null() {
                    Some(std::mem::transmute(ptr))
                } else {
                    None
                }
            } else {
                None
            };

            Self {
                get_foreground_window: get_fg,
                get_window_thread_process_id: get_pid,
                sh_query_user_notification_state: sh_query,
            }
        }
    }

    /// Check if DirectX / Fullscreen 3D application is currently active.
    /// QUNS_PRESENTATION_MODE = 3
    /// QUNS_RUNNING_D3D_FULL_SCREEN = 4
    pub fn is_d3d_fullscreen(&self) -> bool {
        if let Some(func) = self.sh_query_user_notification_state {
            let mut state: u32 = 0;
            let hr = unsafe { func(&mut state) };
            if hr == 0 {
                // 3 = Presentation mode, 4 = Direct3D Full Screen
                return state == 3 || state == 4;
            }
        }
        false
    }

    pub fn get_raw_foreground_window(&self) -> HWND {
        if let Some(get_fg) = self.get_foreground_window {
            unsafe { get_fg() }
        } else {
            std::ptr::null_mut()
        }
    }

    pub fn get_process_for_hwnd(&self, hwnd: HWND) -> Option<(u32, PathBuf, String)> {
        if hwnd.is_null() {
            return None;
        }
        let get_pid = self.get_window_thread_process_id?;

        unsafe {
            let mut pid: DWORD = 0;
            get_pid(hwnd, &mut pid);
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

    /// Get PID, executable path, and file name of the active foreground window.
    #[allow(dead_code)]
    pub fn get_foreground_process(&self) -> Option<(u32, PathBuf, String)> {
        let hwnd = self.get_raw_foreground_window();
        self.get_process_for_hwnd(hwnd)
    }

    /// Get executable path for a specific PID
    #[allow(dead_code)]
    pub fn get_process_path(pid: u32) -> Option<PathBuf> {
        unsafe {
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
                return Some(PathBuf::from(path_str));
            }
        }
        None
    }
}
