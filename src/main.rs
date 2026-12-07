#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod detector;
mod game_mode;
mod i18n;
mod power;
mod steam;
mod win_api;
mod win_ui;

use std::ffi::c_void;

#[link(name = "kernel32")]
extern "system" {
    fn CreateMutexW(
        lp_mutex_attributes: *mut c_void,
        b_initial_owner: i32,
        lp_name: *const u16,
    ) -> *mut c_void;
    fn CloseHandle(h_object: *mut c_void) -> i32;
    fn GetLastError() -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(lp_class_name: *const u16, lp_window_name: *const u16) -> *mut c_void;
    fn ShowWindow(hwnd: *mut c_void, n_cmd_show: i32) -> i32;
    fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
}

const ERROR_ALREADY_EXISTS: u32 = 183;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;

struct SingleInstanceGuard(*mut c_void);

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }
}

fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    unsafe {
        let mutex_name: Vec<u16> = "Local\\GamePowerBooster_SingleInstance_Mutex\0"
            .encode_utf16()
            .collect();
        let h_mutex = CreateMutexW(std::ptr::null_mut(), 1, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            if !h_mutex.is_null() {
                CloseHandle(h_mutex);
            }
            let class_name: Vec<u16> = "GamePowerBoosterMainWindow\0".encode_utf16().collect();
            let title: Vec<u16> = "Game Power Booster\0".encode_utf16().collect();
            let hwnd = FindWindowW(class_name.as_ptr(), title.as_ptr());
            if !hwnd.is_null() {
                ShowWindow(hwnd, SW_RESTORE);
                ShowWindow(hwnd, SW_SHOW);
                SetForegroundWindow(hwnd);
            }
            return None;
        }
        Some(SingleInstanceGuard(h_mutex))
    }
}

fn main() {
    let _guard = match acquire_single_instance() {
        Some(g) => g,
        None => return,
    };

    win_ui::run_native_app();
}
