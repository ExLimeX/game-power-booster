use crate::config::AppConfig;
use crate::detector::{DetectionResult, GameDetector};
use crate::i18n::{Language, I18n};
use crate::power::{
    Guid, PowerManager, PowerSchemeInfo, GUID_BALANCED, GUID_HIGH_PERFORMANCE,
    GUID_POWER_SAVER, GUID_ULTIMATE_PERFORMANCE,
};
use std::ffi::c_void;
use std::ptr::null_mut;

type HWND = *mut c_void;
type HICON = *mut c_void;
type HINSTANCE = *mut c_void;
type HMENU = *mut c_void;
type HFONT = *mut c_void;
type HBRUSH = *mut c_void;
type HDC = *mut c_void;
type DWORD = u32;
type UINT = u32;
type BOOL = i32;
type LPARAM = isize;
type WPARAM = usize;
type LRESULT = isize;

const WM_CREATE: UINT = 0x0001;
const WM_DESTROY: UINT = 0x0002;
const WM_PAINT: UINT = 0x000F;
const WM_COMMAND: UINT = 0x0111;
const WM_SYSCOMMAND: UINT = 0x0112;
const WM_TIMER: UINT = 0x0113;
const WM_CTLCOLORSTATIC: UINT = 0x0138;
const WM_CTLCOLOREDIT: UINT = 0x0133;
const WM_CTLCOLORLISTBOX: UINT = 0x0134;
const WM_CTLCOLORBTN: UINT = 0x0135;
const WM_SETFONT: UINT = 0x0030;
const WM_APP: UINT = 0x8000;
const WM_TRAYICON: UINT = WM_APP + 101;
const WM_APP_CHECK_GAME: UINT = WM_APP + 102;
const ID_TRAY_ICON: UINT = 1001;

const SC_MINIMIZE: WPARAM = 0xF020;
const SC_CLOSE: WPARAM = 0xF060;

const WM_LBUTTONUP: LPARAM = 0x0202;
const WM_LBUTTONDBLCLK: LPARAM = 0x0203;
const WM_RBUTTONUP: LPARAM = 0x0205;

const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_RESTORE: i32 = 9;

const NIM_ADD: DWORD = 0x00000000;
const NIM_MODIFY: DWORD = 0x00000001;
const NIM_DELETE: DWORD = 0x00000002;

const NIF_MESSAGE: UINT = 0x00000001;
const NIF_ICON: UINT = 0x00000002;
const NIF_TIP: UINT = 0x00000004;

const TPM_RETURNCMD: UINT = 0x0100;
const TPM_RIGHTBUTTON: UINT = 0x0002;
const MF_STRING: UINT = 0x0000;
const MF_SEPARATOR: UINT = 0x0800;
const MF_CHECKED: UINT = 0x0008;
const MF_UNCHECKED: UINT = 0x0000;

const BS_AUTOCHECKBOX: DWORD = 0x00000003;
const BS_PUSHBUTTON: DWORD = 0x00000000;
const CBS_DROPDOWNLIST: DWORD = 0x00000003;
const WS_VSCROLL: DWORD = 0x00200000;
const WS_BORDER: DWORD = 0x00800000;
const WS_CHILD: DWORD = 0x40000000;
const WS_VISIBLE: DWORD = 0x10000000;
const WS_TABSTOP: DWORD = 0x00010000;
const ES_AUTOHSCROLL: DWORD = 0x0080;
const LBS_NOTIFY: DWORD = 0x0001;
const LBS_HASSTRINGS: DWORD = 0x0040;
const SS_LEFT: DWORD = 0x00000000;

const CB_ADDSTRING: UINT = 0x0143;
const CB_SETCURSEL: UINT = 0x014E;
const CB_GETCURSEL: UINT = 0x0147;
const LB_ADDSTRING: UINT = 0x0180;
#[allow(dead_code)]
const LB_DELETESTRING: UINT = 0x0182;
const LB_GETCURSEL: UINT = 0x0188;
const LB_RESETCONTENT: UINT = 0x0184;
const BM_GETCHECK: UINT = 0x00F0;
const BM_SETCHECK: UINT = 0x00F1;
const BST_CHECKED: WPARAM = 1;
#[allow(dead_code)]
const BST_UNCHECKED: WPARAM = 0;

// Control IDs
const IDC_CHK_AUTO_SWITCH: i32 = 101;
const IDC_BTN_REFRESH: i32 = 102;
const IDC_CMB_BASE_PLAN: i32 = 103;
const IDC_CMB_GAME_PLAN: i32 = 104;
const IDC_BTN_UNLOCK_ULTIMATE: i32 = 105;

const IDC_CHK_DETECT_STEAM: i32 = 106;
const IDC_CHK_DETECT_GAME_BAR: i32 = 107;
const IDC_CHK_DETECT_FULLSCREEN: i32 = 108;
const IDC_CHK_BOOST_FG: i32 = 109;
const IDC_CHK_CLOSE_TRAY: i32 = 110;
const IDC_CHK_AUTOSTART: i32 = 122;
const IDC_CMB_LANG: i32 = 123;

const IDC_LST_GAMES: i32 = 111;
const IDC_EDT_ADD_GAME: i32 = 112;
const IDC_BTN_ADD_GAME: i32 = 113;
const IDC_BTN_BROWSE_GAME: i32 = 114;
const IDC_BTN_DEL_GAME: i32 = 115;

const IDC_LST_EXCLUSIONS: i32 = 116;
const IDC_EDT_ADD_EXCLUSION: i32 = 117;
const IDC_BTN_ADD_EXCLUSION: i32 = 118;
const IDC_BTN_BROWSE_EXCLUSION: i32 = 119;
const IDC_BTN_DEL_EXCLUSION: i32 = 120;

const IDC_LST_LOGS: i32 = 121;

const IDM_TRAY_OPEN: usize = 201;
const IDM_TRAY_EXIT: usize = 202;
const IDM_TRAY_AUTO: usize = 203;
const IDM_TRAY_FORCE_SAVER: usize = 204;
const IDM_TRAY_FORCE_BALANCED: usize = 205;
const IDM_TRAY_FORCE_PERF: usize = 206;

const IDT_DETECTOR: usize = 301;

type HWINEVENTHOOK = *mut c_void;
type WINEVENTPROC = unsafe extern "system" fn(
    HWINEVENTHOOK,
    DWORD,
    HWND,
    i32,
    i32,
    DWORD,
    DWORD,
);

const EVENT_SYSTEM_FOREGROUND: DWORD = 0x0003;
const WINEVENT_OUTOFCONTEXT: DWORD = 0x0000;
const WINEVENT_SKIPOWNPROCESS: DWORD = 0x0002;

static mut G_MAIN_HWND: HWND = null_mut();

unsafe extern "system" fn win_event_proc(
    _h_hook: HWINEVENTHOOK,
    event: DWORD,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: DWORD,
    _time: DWORD,
) {
    if event == EVENT_SYSTEM_FOREGROUND && id_object == 0 && !hwnd.is_null() {
        if !G_MAIN_HWND.is_null() {
            PostMessageW(G_MAIN_HWND, WM_APP_CHECK_GAME, 0, 0);
        }
    }
}

#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    w_param: WPARAM,
    l_param: LPARAM,
    time: DWORD,
    pt: POINT,
}

#[repr(C)]
struct NOTIFYICONDATAW {
    cb_size: DWORD,
    hwnd: HWND,
    u_id: UINT,
    u_flags: UINT,
    u_callback_message: UINT,
    h_icon: HICON,
    sz_tip: [u16; 128],
    dw_state: DWORD,
    dw_state_mask: DWORD,
    sz_info: [u16; 256],
    u_timeout_or_version: UINT,
    sz_info_title: [u16; 64],
    dw_info_flags: DWORD,
    guid_item: [u8; 16],
    h_balloon_icon: HICON,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: BOOL,
    rc_paint: [i32; 4],
    f_restore: BOOL,
    f_inc_update: BOOL,
    rgb_reserved: [u8; 32],
}

type WNDPROC = unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> LRESULT;

#[repr(C)]
struct WNDCLASSEXW {
    cb_size: UINT,
    style: UINT,
    lpfn_wnd_proc: WNDPROC,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: HINSTANCE,
    h_icon: HICON,
    h_cursor: HICON,
    hbr_background: HBRUSH,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: HICON,
}

#[repr(C)]
struct OPENFILENAMEW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: HINSTANCE,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: *mut c_void,
    lp_template_name: *const u16,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

const GWLP_USERDATA: i32 = -21;

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(lp_module_name: *const u16) -> HINSTANCE;
    fn GetLastError() -> DWORD;
    fn GetCurrentProcess() -> HWND;
    fn GetCurrentThread() -> HWND;
    fn SetPriorityClass(h_process: HWND, dw_priority_class: DWORD) -> BOOL;
    fn SetThreadPriority(h_thread: HWND, n_priority: i32) -> BOOL;
    fn SetProcessWorkingSetSize(
        h_process: HWND,
        dw_minimum_working_set_size: usize,
        dw_maximum_working_set_size: usize,
    ) -> BOOL;
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(lp_wnd_class: *const WNDCLASSEXW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: DWORD,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: DWORD,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: HWND,
        h_menu: HMENU,
        h_instance: HINSTANCE,
        lp_param: *mut c_void,
    ) -> HWND;
    fn DefWindowProcW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn DestroyWindow(hwnd: HWND) -> BOOL;
    fn ShowWindow(hwnd: HWND, n_cmd_show: i32) -> BOOL;
    fn SetForegroundWindow(hwnd: HWND) -> BOOL;
    fn IsWindowVisible(hwnd: HWND) -> BOOL;
    fn GetMessageW(lp_msg: *mut MSG, hwnd: HWND, w_msg_filter_min: UINT, w_msg_filter_max: UINT) -> BOOL;
    fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    fn PostQuitMessage(n_exit_code: i32);
    fn SendMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn SetWindowTextW(hwnd: HWND, lp_string: *const u16) -> BOOL;
    fn GetWindowTextW(hwnd: HWND, lp_string: *mut u16, n_max_count: i32) -> i32;
    fn SetTimer(hwnd: HWND, n_id_event: usize, u_elapse: UINT, lp_timer_func: *mut c_void) -> usize;
    fn KillTimer(hwnd: HWND, u_id_event: usize) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn DestroyMenu(h_menu: HMENU) -> BOOL;
    fn AppendMenuW(h_menu: HMENU, u_flags: UINT, u_id_new_item: usize, lp_new_item: *const u16) -> BOOL;
    fn TrackPopupMenu(h_menu: HMENU, u_flags: UINT, x: i32, y: i32, n_reserved: i32, hwnd: HWND, prc_rect: *const c_void) -> i32;
    fn GetCursorPos(lp_point: *mut POINT) -> BOOL;
    fn LoadCursorW(h_instance: HINSTANCE, lp_cursor_name: *const u16) -> HICON;
    fn SetWindowLongPtrW(hwnd: HWND, n_index: i32, dw_new_long: isize) -> isize;
    fn GetWindowLongPtrW(hwnd: HWND, n_index: i32) -> isize;
    fn CreateIconFromResourceEx(
        pb_icon_bits: *const u8,
        cb_icon_bits: DWORD,
        f_icon: BOOL,
        dw_version: DWORD,
        cx_desired: i32,
        cy_desired: i32,
        u_flags: UINT,
    ) -> HICON;
    fn InvalidateRect(hwnd: HWND, lp_rect: *const c_void, b_erase: BOOL) -> BOOL;
    fn UpdateWindow(hwnd: HWND) -> BOOL;
    fn BeginPaint(hwnd: HWND, lp_paint: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(hwnd: HWND, lp_paint: *const PAINTSTRUCT) -> BOOL;
    fn PostMessageW(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
    fn SetWinEventHook(
        event_min: DWORD,
        event_max: DWORD,
        hmod_win_event_proc: HINSTANCE,
        pfn_win_event_proc: WINEVENTPROC,
        id_process: DWORD,
        id_thread: DWORD,
        dw_flags: DWORD,
    ) -> HWINEVENTHOOK;
    fn UnhookWinEvent(h_win_event_hook: HWINEVENTHOOK) -> BOOL;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn DeleteObject(ho: *mut c_void) -> BOOL;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
    fn SetBkColor(hdc: HDC, color: u32) -> u32;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: DWORD,
        b_underline: DWORD,
        b_strike_out: DWORD,
        i_char_set: DWORD,
        i_out_precision: DWORD,
        i_clip_precision: DWORD,
        i_quality: DWORD,
        i_pitch_and_family: DWORD,
        psz_face_name: *const u16,
    ) -> HFONT;
}

#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(dw_message: DWORD, lp_data: *const NOTIFYICONDATAW) -> BOOL;
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OPENFILENAMEW) -> BOOL;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, dw_attribute: DWORD, pv_attribute: *const c_void, cb_attribute: DWORD) -> i32;
}

const GREEN_ICO: &[u8] = include_bytes!("../assets/lightning_green.ico");
const YELLOW_ICO: &[u8] = include_bytes!("../assets/lightning_yellow.ico");

fn load_hicon_from_ico_bytes(bytes: &[u8], desired_size: u8) -> HICON {
    if bytes.len() < 6 {
        return null_mut();
    }
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    let mut best_entry = 0;
    let mut found = false;

    for i in 0..count {
        let entry_offset = 6 + i * 16;
        if entry_offset + 16 > bytes.len() {
            break;
        }
        let w = bytes[entry_offset];
        let w = if w == 0 { 255 } else { w };
        if w == desired_size {
            best_entry = i;
            found = true;
            break;
        }
    }

    let target = if found { best_entry } else { 0 };
    let entry_offset = 6 + target * 16;
    if entry_offset + 16 > bytes.len() {
        return null_mut();
    }
    let size = u32::from_le_bytes([
        bytes[entry_offset + 8],
        bytes[entry_offset + 9],
        bytes[entry_offset + 10],
        bytes[entry_offset + 11],
    ]) as usize;
    let offset = u32::from_le_bytes([
        bytes[entry_offset + 12],
        bytes[entry_offset + 13],
        bytes[entry_offset + 14],
        bytes[entry_offset + 15],
    ]) as usize;

    if offset + size <= bytes.len() {
        unsafe {
            CreateIconFromResourceEx(
                bytes.as_ptr().add(offset),
                size as DWORD,
                1,
                0x00030000,
                desired_size as i32,
                desired_size as i32,
                0,
            )
        }
    } else {
        null_mut()
    }
}

fn to_utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn get_edit_text(hwnd_edit: HWND) -> String {
    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd_edit, buf.as_mut_ptr(), buf.len() as i32) };
    if len > 0 {
        String::from_utf16_lossy(&buf[..len as usize]).trim().to_string()
    } else {
        String::new()
    }
}

fn browse_executable_file(hwnd_owner: HWND, lang: Language) -> Option<String> {
    let mut file_buf = [0u16; 1024];
    let filter = to_utf16("Executable Files (*.exe)\0*.exe\0All Files (*.*)\0*.*\0");
    let title = to_utf16(I18n::dlg_browse_title(lang));

    let mut ofn: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    ofn.l_struct_size = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwnd_owner = hwnd_owner;
    ofn.lpstr_filter = filter.as_ptr();
    ofn.lpstr_file = file_buf.as_mut_ptr();
    ofn.n_max_file = file_buf.len() as u32;
    ofn.lpstr_title = title.as_ptr();
    ofn.flags = 0x00000800 | 0x00001000; // OFN_PATHMUSTEXIST | OFN_FILEMUSTEXIST

    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let full_path = String::from_utf16_lossy(&file_buf[..len]);
        if let Some(name) = std::path::Path::new(&full_path).file_name().and_then(|f| f.to_str()) {
            return Some(name.to_lowercase());
        }
    }
    None
}

struct AppState {
    config: AppConfig,
    detector: GameDetector,
    power: Option<PowerManager>,
    available_schemes: Vec<PowerSchemeInfo>,
    current_status: DetectionResult,
    last_game_state: bool,
    is_first_check: bool,
    active_scheme_name: String,
    
    // GDI Resources
    font_normal: HFONT,
    font_bold: HFONT,
    font_title: HFONT,
    brush_dark_bg: HBRUSH,
    brush_card_idle: HBRUSH,
    brush_card_game: HBRUSH,
    brush_edit_bg: HBRUSH,
    icon_green: HICON,
    icon_yellow: HICON,

    // Controls
    hwnd_banner: HWND,
    hwnd_banner_title: HWND,
    hwnd_banner_desc: HWND,
    hwnd_banner_plan: HWND,
    hwnd_chk_auto: HWND,
    hwnd_btn_refresh: HWND,
    hwnd_cmb_lang: HWND,
    lbl_base: HWND,
    hwnd_cmb_base: HWND,
    lbl_game: HWND,
    hwnd_cmb_game: HWND,
    hwnd_btn_unlock: HWND,
    lbl_settings: HWND,
    hwnd_chk_detect_steam: HWND,
    hwnd_chk_detect_game_bar: HWND,
    hwnd_chk_detect_fullscreen: HWND,
    hwnd_chk_boost_fg: HWND,
    hwnd_chk_close_tray: HWND,
    hwnd_chk_autostart: HWND,
    lbl_games: HWND,
    hwnd_lst_games: HWND,
    hwnd_edt_add_game: HWND,
    btn_add_game: HWND,
    btn_browse_game: HWND,
    btn_del_game: HWND,
    lbl_ex: HWND,
    hwnd_lst_exclusions: HWND,
    hwnd_edt_add_exclusion: HWND,
    btn_add_ex: HWND,
    btn_browse_ex: HWND,
    btn_del_ex: HWND,
    lbl_logs: HWND,
    hwnd_lst_logs: HWND,
    h_hook: HWINEVENTHOOK,
}

impl AppState {
    fn apply_language(&self, hwnd: HWND) {
        let lang = Language::from_code(&self.config.language);
        unsafe {
            SetWindowTextW(hwnd, to_utf16("Game Power Booster").as_ptr());
            SetWindowTextW(self.hwnd_chk_auto, to_utf16(I18n::chk_auto_switch(lang)).as_ptr());
            SetWindowTextW(self.hwnd_btn_refresh, to_utf16(I18n::btn_refresh(lang)).as_ptr());
            SetWindowTextW(self.lbl_base, to_utf16(I18n::lbl_base_plan(lang)).as_ptr());
            SetWindowTextW(self.lbl_game, to_utf16(I18n::lbl_game_plan(lang)).as_ptr());
            SetWindowTextW(self.hwnd_btn_unlock, to_utf16(I18n::btn_unlock_ultimate(lang)).as_ptr());
            SetWindowTextW(self.lbl_settings, to_utf16(I18n::lbl_settings(lang)).as_ptr());
            SetWindowTextW(self.hwnd_chk_detect_steam, to_utf16(I18n::chk_detect_steam(lang)).as_ptr());
            SetWindowTextW(self.hwnd_chk_detect_game_bar, to_utf16(I18n::chk_detect_game_bar(lang)).as_ptr());
            SetWindowTextW(self.hwnd_chk_detect_fullscreen, to_utf16(I18n::chk_detect_fullscreen(lang)).as_ptr());
            SetWindowTextW(self.hwnd_chk_boost_fg, to_utf16(I18n::chk_boost_fg(lang)).as_ptr());
            SetWindowTextW(self.hwnd_chk_close_tray, to_utf16(I18n::chk_close_tray(lang)).as_ptr());
            SetWindowTextW(self.hwnd_chk_autostart, to_utf16(I18n::chk_autostart(lang)).as_ptr());
            SetWindowTextW(self.lbl_games, to_utf16(I18n::lbl_games(lang)).as_ptr());
            SetWindowTextW(self.btn_add_game, to_utf16(I18n::btn_add(lang)).as_ptr());
            SetWindowTextW(self.btn_browse_game, to_utf16(I18n::btn_browse(lang)).as_ptr());
            SetWindowTextW(self.btn_del_game, to_utf16(I18n::btn_del_game(lang)).as_ptr());
            SetWindowTextW(self.lbl_ex, to_utf16(I18n::lbl_exclusions(lang)).as_ptr());
            SetWindowTextW(self.btn_add_ex, to_utf16(I18n::btn_add(lang)).as_ptr());
            SetWindowTextW(self.btn_browse_ex, to_utf16(I18n::btn_browse(lang)).as_ptr());
            SetWindowTextW(self.btn_del_ex, to_utf16(I18n::btn_del_exclusion(lang)).as_ptr());
            SetWindowTextW(self.lbl_logs, to_utf16(I18n::lbl_logs(lang)).as_ptr());
        }
        self.update_banner_ui();
        self.update_tray_icon(hwnd);
    }

    fn run_detector_tick(&mut self, hwnd: HWND) {
        if !self.config.auto_switch_enabled {
            return;
        }

        let res = self.detector.check_game(&self.config);
        let game_active = res.is_game;

        let state_changed = game_active != self.last_game_state || self.is_first_check;
        if state_changed {
            self.is_first_check = false;
            self.last_game_state = game_active;
            self.current_status = res;

            if let Some(p) = &self.power {
                let lang = Language::from_code(&self.config.language);
                if game_active {
                    let target = Guid::from_str_guid(&self.config.game_plan_guid)
                        .unwrap_or(GUID_HIGH_PERFORMANCE);
                    p.set_active_scheme(&target);
                    self.add_log(&I18n::log_game_plan_active(lang, &self.current_status.reason));
                } else {
                    let target = Guid::from_str_guid(&self.config.base_plan_guid)
                        .unwrap_or(GUID_BALANCED);
                    p.set_active_scheme(&target);
                    self.add_log(I18n::log_base_plan_active(lang));
                }

                let active_name = self
                    .power
                    .as_ref()
                    .and_then(|p| p.get_active_scheme())
                    .map(|g| PowerManager::scheme_name(&g).to_string())
                    .unwrap_or_else(|| I18n::unknown(lang).to_string());
                self.active_scheme_name = active_name;
            }

            self.update_tray_icon(hwnd);

            unsafe {
                if IsWindowVisible(hwnd) != 0 {
                    self.update_banner_ui();
                }
            }
        }
    }

    fn add_log(&mut self, text: &str) {
        let now = chrono_timestamp();
        let formatted = format!("[{}] {}", now, text);
        let u16_text = to_utf16(&formatted);
        unsafe {
            SendMessageW(self.hwnd_lst_logs, LB_ADDSTRING, 0, u16_text.as_ptr() as LPARAM);
            // Auto-scroll to bottom
            let count = SendMessageW(self.hwnd_lst_logs, 0x018B /* LB_GETCOUNT */, 0, 0);
            if count > 0 {
                SendMessageW(self.hwnd_lst_logs, 0x0197 /* LB_SETTOPINDEX */, (count - 1) as WPARAM, 0);
            }
        }
    }

    fn refresh_lists(&self) {
        unsafe {
            // Games list
            SendMessageW(self.hwnd_lst_games, LB_RESETCONTENT, 0, 0);
            for g in &self.config.custom_processes {
                let u = to_utf16(g);
                SendMessageW(self.hwnd_lst_games, LB_ADDSTRING, 0, u.as_ptr() as LPARAM);
            }

            // Exclusions list
            SendMessageW(self.hwnd_lst_exclusions, LB_RESETCONTENT, 0, 0);
            for e in &self.config.excluded_processes {
                let u = to_utf16(e);
                SendMessageW(self.hwnd_lst_exclusions, LB_ADDSTRING, 0, u.as_ptr() as LPARAM);
            }
        }
    }

    fn update_banner_ui(&self) {
        let lang = Language::from_code(&self.config.language);
        let is_auto = self.config.auto_switch_enabled;
        let is_game = self.current_status.is_game;
        let title = if is_auto {
            if is_game {
                I18n::banner_game_active(lang)
            } else {
                I18n::banner_standby(lang)
            }
        } else {
            I18n::banner_forced(lang)
        };
        let desc = if is_auto {
            if is_game {
                I18n::banner_active_game(lang, &self.current_status.process_name, &self.current_status.reason)
            } else {
                I18n::banner_waiting(lang).to_string()
            }
        } else {
            I18n::banner_auto_disabled(lang, &self.active_scheme_name)
        };
        let plan = I18n::banner_current_plan(lang, &self.active_scheme_name);

        unsafe {
            SetWindowTextW(self.hwnd_banner_title, to_utf16(title).as_ptr());
            SetWindowTextW(self.hwnd_banner_desc, to_utf16(&desc).as_ptr());
            SetWindowTextW(self.hwnd_banner_plan, to_utf16(&plan).as_ptr());

            // Redraw entire banner area cleanly to avoid any color mismatch artifacts
            InvalidateRect(self.hwnd_banner, null_mut(), 1);
            InvalidateRect(self.hwnd_banner_title, null_mut(), 1);
            InvalidateRect(self.hwnd_banner_desc, null_mut(), 1);
            InvalidateRect(self.hwnd_banner_plan, null_mut(), 1);
            UpdateWindow(self.hwnd_banner);
            UpdateWindow(self.hwnd_banner_title);
            UpdateWindow(self.hwnd_banner_desc);
            UpdateWindow(self.hwnd_banner_plan);
        }
    }

    fn update_tray_icon(&self, hwnd: HWND) {
        let lang = Language::from_code(&self.config.language);
        let is_perf = if self.config.auto_switch_enabled {
            self.current_status.is_game
        } else {
            let active_guid = self.power.as_ref().and_then(|p| p.get_active_scheme());
            active_guid == Some(GUID_HIGH_PERFORMANCE) || active_guid == Some(GUID_ULTIMATE_PERFORMANCE)
        };

        let mut nid: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
        nid.hwnd = hwnd;
        nid.u_id = ID_TRAY_ICON;
        nid.u_flags = NIF_ICON | NIF_TIP;
        nid.h_icon = if is_perf { self.icon_yellow } else { self.icon_green };

        let tip_text = if self.config.auto_switch_enabled {
            if self.current_status.is_game {
                I18n::tray_tip_game(lang, &self.current_status.process_name, &self.active_scheme_name)
            } else {
                I18n::tray_tip_standby(lang, &self.active_scheme_name)
            }
        } else {
            I18n::tray_tip_forced(lang, &self.active_scheme_name)
        };

        let tip_u16 = to_utf16(&tip_text);
        let len = tip_u16.len().min(127);
        nid.sz_tip[..len].copy_from_slice(&tip_u16[..len]);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }
}

fn chrono_timestamp() -> String {
    #[repr(C)]
    struct SystemTime {
        w_year: u16,
        w_month: u16,
        w_day_of_week: u16,
        w_day: u16,
        w_hour: u16,
        w_minute: u16,
        w_second: u16,
        w_milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(lp_system_time: *mut SystemTime);
    }
    unsafe {
        let mut st = SystemTime {
            w_year: 0,
            w_month: 0,
            w_day_of_week: 0,
            w_day: 0,
            w_hour: 0,
            w_minute: 0,
            w_second: 0,
            w_milliseconds: 0,
        };
        GetLocalTime(&mut st);
        format!("{:02}:{:02}:{:02}", st.w_hour, st.w_minute, st.w_second)
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    let state_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState;

    match msg {
        WM_CREATE => {
            // DWM Dark Mode
            let dark_val: i32 = 1;
            DwmSetWindowAttribute(hwnd, 20, &dark_val as *const _ as *const _, 4);

            let font_name = to_utf16("Segoe UI");
            let hinst = GetModuleHandleW(null_mut());

            let font_normal = CreateFontW(16, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr());
            let font_bold = CreateFontW(16, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr());
            let font_title = CreateFontW(20, 0, 0, 0, 700, 0, 0, 0, 1, 0, 0, 5, 0, font_name.as_ptr());

            let brush_dark_bg = CreateSolidBrush(0x00181A20); // Dark graphite
            let brush_card_idle = CreateSolidBrush(0x003C2D23); // Slate blue
            let brush_card_game = CreateSolidBrush(0x00244C18); // Forest green
            let brush_edit_bg = CreateSolidBrush(0x002B2522); // Dark edit bg

            let icon_green = load_hicon_from_ico_bytes(GREEN_ICO, 32);
            let icon_yellow = load_hicon_from_ico_bytes(YELLOW_ICO, 32);

            let config = AppConfig::load();
            let detector = GameDetector::new();
            let power = PowerManager::new();

            let available_schemes = power
                .as_ref()
                .map(|p| p.get_available_schemes())
                .unwrap_or_default();

            let active_name = power
                .as_ref()
                .and_then(|p| p.get_active_scheme())
                .map(|g| {
                    available_schemes
                        .iter()
                        .find(|s| s.guid == g)
                        .map(|s| s.name.clone())
                        .unwrap_or_else(|| PowerManager::scheme_name(&g).to_string())
                })
                .unwrap_or_else(|| "Невідомо".to_string());

            let initial_status = DetectionResult {
                is_game: false,
                process_name: String::new(),
                reason: "Очікування ігор...".to_string(),
            };

            let lang = Language::from_code(&config.language);

            // Status Card Banner (x: 20, y: 15, w: 560, h: 80)
            let hwnd_banner = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                20, 15, 560, 80, hwnd, null_mut(), hinst, null_mut()
            );

            let hwnd_banner_title = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::banner_standby(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                35, 25, 530, 24, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(hwnd_banner_title, WM_SETFONT, font_title as WPARAM, 1);

            let hwnd_banner_desc = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::banner_waiting(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                35, 50, 530, 20, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(hwnd_banner_desc, WM_SETFONT, font_normal as WPARAM, 1);

            let hwnd_banner_plan = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(&I18n::banner_current_plan(lang, &active_name)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                35, 70, 530, 20, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(hwnd_banner_plan, WM_SETFONT, font_bold as WPARAM, 1);

            // Auto switch Checkbox
            let hwnd_chk_auto = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::chk_auto_switch(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX | WS_TABSTOP,
                20, 105, 335, 24, hwnd, IDC_CHK_AUTO_SWITCH as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_chk_auto, WM_SETFONT, font_bold as WPARAM, 1);
            if config.auto_switch_enabled {
                SendMessageW(hwnd_chk_auto, BM_SETCHECK, BST_CHECKED, 0);
            }

            // Button "Оновити" / "Refresh"
            let hwnd_btn_refresh = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_refresh(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                365, 103, 90, 26, hwnd, IDC_BTN_REFRESH as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_btn_refresh, WM_SETFONT, font_normal as WPARAM, 1);

            // Language combobox
            let hwnd_cmb_lang = CreateWindowExW(
                0, to_utf16("COMBOBOX").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                465, 103, 115, 200, hwnd, IDC_CMB_LANG as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_cmb_lang, WM_SETFONT, font_normal as WPARAM, 1);

            let mut lang_sel = 0;
            for (idx, l) in Language::ALL.iter().enumerate() {
                let name_u16 = to_utf16(l.display_name());
                SendMessageW(hwnd_cmb_lang, CB_ADDSTRING, 0, name_u16.as_ptr() as LPARAM);
                if *l == lang {
                    lang_sel = idx;
                }
            }
            SendMessageW(hwnd_cmb_lang, CB_SETCURSEL, lang_sel, 0);

            // Power Plan Labels & Combos
            let lbl_base = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::lbl_base_plan(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                20, 140, 265, 18, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(lbl_base, WM_SETFONT, font_normal as WPARAM, 1);

            let hwnd_cmb_base = CreateWindowExW(
                0, to_utf16("COMBOBOX").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                20, 160, 265, 200, hwnd, IDC_CMB_BASE_PLAN as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_cmb_base, WM_SETFONT, font_normal as WPARAM, 1);

            let lbl_game = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::lbl_game_plan(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                315, 140, 265, 18, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(lbl_game, WM_SETFONT, font_normal as WPARAM, 1);

            let hwnd_cmb_game = CreateWindowExW(
                0, to_utf16("COMBOBOX").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | CBS_DROPDOWNLIST | WS_VSCROLL | WS_TABSTOP,
                315, 160, 265, 200, hwnd, IDC_CMB_GAME_PLAN as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_cmb_game, WM_SETFONT, font_normal as WPARAM, 1);

            // Populate scheme dropdowns
            let mut base_sel = 0;
            let mut game_sel = 0;
            for (idx, s) in available_schemes.iter().enumerate() {
                let name_u16 = to_utf16(&s.name);
                SendMessageW(hwnd_cmb_base, CB_ADDSTRING, 0, name_u16.as_ptr() as LPARAM);
                SendMessageW(hwnd_cmb_game, CB_ADDSTRING, 0, name_u16.as_ptr() as LPARAM);
                if s.guid.to_string().eq_ignore_ascii_case(&config.base_plan_guid) {
                    base_sel = idx;
                }
                if s.guid.to_string().eq_ignore_ascii_case(&config.game_plan_guid) {
                    game_sel = idx;
                }
            }
            SendMessageW(hwnd_cmb_base, CB_SETCURSEL, base_sel, 0);
            SendMessageW(hwnd_cmb_game, CB_SETCURSEL, game_sel, 0);

            // Unlock Ultimate Button
            let hwnd_btn_unlock = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_unlock_ultimate(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                20, 195, 560, 26, hwnd, IDC_BTN_UNLOCK_ULTIMATE as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_btn_unlock, WM_SETFONT, font_normal as WPARAM, 1);

            // Detection & Behavior Settings
            let lbl_settings = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::lbl_settings(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                20, 226, 560, 18, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(lbl_settings, WM_SETFONT, font_bold as WPARAM, 1);

            let hwnd_chk_detect_steam = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::chk_detect_steam(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX | WS_TABSTOP,
                20, 248, 270, 22, hwnd, IDC_CHK_DETECT_STEAM as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_chk_detect_steam, WM_SETFONT, font_normal as WPARAM, 1);
            if config.detect_steam {
                SendMessageW(hwnd_chk_detect_steam, BM_SETCHECK, BST_CHECKED, 0);
            }

            let hwnd_chk_detect_game_bar = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::chk_detect_game_bar(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX | WS_TABSTOP,
                310, 248, 270, 22, hwnd, IDC_CHK_DETECT_GAME_BAR as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_chk_detect_game_bar, WM_SETFONT, font_normal as WPARAM, 1);
            if config.detect_windows_game_bar {
                SendMessageW(hwnd_chk_detect_game_bar, BM_SETCHECK, BST_CHECKED, 0);
            }

            let hwnd_chk_detect_fullscreen = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::chk_detect_fullscreen(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX | WS_TABSTOP,
                20, 272, 270, 22, hwnd, IDC_CHK_DETECT_FULLSCREEN as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_chk_detect_fullscreen, WM_SETFONT, font_normal as WPARAM, 1);
            if config.detect_fullscreen_3d {
                SendMessageW(hwnd_chk_detect_fullscreen, BM_SETCHECK, BST_CHECKED, 0);
            }

            let hwnd_chk_boost_fg = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::chk_boost_fg(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX | WS_TABSTOP,
                310, 272, 270, 22, hwnd, IDC_CHK_BOOST_FG as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_chk_boost_fg, WM_SETFONT, font_normal as WPARAM, 1);
            if config.boost_only_foreground {
                SendMessageW(hwnd_chk_boost_fg, BM_SETCHECK, BST_CHECKED, 0);
            }

            let hwnd_chk_close_tray = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::chk_close_tray(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX | WS_TABSTOP,
                20, 296, 270, 22, hwnd, IDC_CHK_CLOSE_TRAY as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_chk_close_tray, WM_SETFONT, font_normal as WPARAM, 1);
            if config.close_to_tray {
                SendMessageW(hwnd_chk_close_tray, BM_SETCHECK, BST_CHECKED, 0);
            }

            let hwnd_chk_autostart = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::chk_autostart(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_AUTOCHECKBOX | WS_TABSTOP,
                310, 296, 270, 22, hwnd, IDC_CHK_AUTOSTART as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_chk_autostart, WM_SETFONT, font_normal as WPARAM, 1);
            if config.autostart {
                SendMessageW(hwnd_chk_autostart, BM_SETCHECK, BST_CHECKED, 0);
            }

            // Custom Games Column
            let lbl_games = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::lbl_games(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                20, 328, 270, 18, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(lbl_games, WM_SETFONT, font_bold as WPARAM, 1);

            let hwnd_lst_games = CreateWindowExW(
                0, to_utf16("LISTBOX").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | LBS_NOTIFY | LBS_HASSTRINGS | WS_VSCROLL | WS_BORDER | WS_TABSTOP,
                20, 348, 270, 100, hwnd, IDC_LST_GAMES as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_lst_games, WM_SETFONT, font_normal as WPARAM, 1);

            let hwnd_edt_add_game = CreateWindowExW(
                0, to_utf16("EDIT").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP,
                20, 455, 125, 24, hwnd, IDC_EDT_ADD_GAME as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_edt_add_game, WM_SETFONT, font_normal as WPARAM, 1);

            let btn_add_game = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_add(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                150, 454, 65, 26, hwnd, IDC_BTN_ADD_GAME as HMENU, hinst, null_mut()
            );
            SendMessageW(btn_add_game, WM_SETFONT, font_normal as WPARAM, 1);

            let btn_browse_game = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_browse(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                220, 454, 70, 26, hwnd, IDC_BTN_BROWSE_GAME as HMENU, hinst, null_mut()
            );
            SendMessageW(btn_browse_game, WM_SETFONT, font_normal as WPARAM, 1);

            let btn_del_game = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_del_game(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                20, 484, 270, 24, hwnd, IDC_BTN_DEL_GAME as HMENU, hinst, null_mut()
            );
            SendMessageW(btn_del_game, WM_SETFONT, font_normal as WPARAM, 1);

            // Exclusions Column
            let lbl_ex = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::lbl_exclusions(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                310, 328, 270, 18, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(lbl_ex, WM_SETFONT, font_bold as WPARAM, 1);

            let hwnd_lst_exclusions = CreateWindowExW(
                0, to_utf16("LISTBOX").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | LBS_NOTIFY | LBS_HASSTRINGS | WS_VSCROLL | WS_BORDER | WS_TABSTOP,
                310, 348, 270, 100, hwnd, IDC_LST_EXCLUSIONS as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_lst_exclusions, WM_SETFONT, font_normal as WPARAM, 1);

            let hwnd_edt_add_exclusion = CreateWindowExW(
                0, to_utf16("EDIT").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | WS_BORDER | ES_AUTOHSCROLL | WS_TABSTOP,
                310, 455, 125, 24, hwnd, IDC_EDT_ADD_EXCLUSION as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_edt_add_exclusion, WM_SETFONT, font_normal as WPARAM, 1);

            let btn_add_ex = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_add(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                440, 454, 65, 26, hwnd, IDC_BTN_ADD_EXCLUSION as HMENU, hinst, null_mut()
            );
            SendMessageW(btn_add_ex, WM_SETFONT, font_normal as WPARAM, 1);

            let btn_browse_ex = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_browse(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                510, 454, 70, 26, hwnd, IDC_BTN_BROWSE_EXCLUSION as HMENU, hinst, null_mut()
            );
            SendMessageW(btn_browse_ex, WM_SETFONT, font_normal as WPARAM, 1);

            let btn_del_ex = CreateWindowExW(
                0, to_utf16("BUTTON").as_ptr(), to_utf16(I18n::btn_del_exclusion(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON | WS_TABSTOP,
                310, 484, 270, 24, hwnd, IDC_BTN_DEL_EXCLUSION as HMENU, hinst, null_mut()
            );
            SendMessageW(btn_del_ex, WM_SETFONT, font_normal as WPARAM, 1);

            // Log ListBox
            let lbl_logs = CreateWindowExW(
                0, to_utf16("STATIC").as_ptr(), to_utf16(I18n::lbl_logs(lang)).as_ptr(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                20, 516, 560, 18, hwnd, null_mut(), hinst, null_mut()
            );
            SendMessageW(lbl_logs, WM_SETFONT, font_bold as WPARAM, 1);

            let hwnd_lst_logs = CreateWindowExW(
                0, to_utf16("LISTBOX").as_ptr(), null_mut(),
                WS_CHILD | WS_VISIBLE | LBS_HASSTRINGS | WS_VSCROLL | WS_BORDER | WS_TABSTOP,
                20, 536, 560, 150, hwnd, IDC_LST_LOGS as HMENU, hinst, null_mut()
            );
            SendMessageW(hwnd_lst_logs, WM_SETFONT, font_normal as WPARAM, 1);

            // Create Tray Icon
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hwnd = hwnd;
            nid.u_id = ID_TRAY_ICON;
            nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.u_callback_message = WM_TRAYICON;
            nid.h_icon = icon_green;

            let tip = to_utf16(&I18n::tray_tip_standby(lang, &active_name));
            let len = tip.len().min(127);
            nid.sz_tip[..len].copy_from_slice(&tip[..len]);
            Shell_NotifyIconW(NIM_ADD, &nid);

            G_MAIN_HWND = hwnd;
            let h_hook = SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                null_mut(),
                win_event_proc,
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );

            let mut state = Box::new(AppState {
                config,
                detector,
                power,
                available_schemes,
                current_status: initial_status,
                last_game_state: false,
                is_first_check: true,
                active_scheme_name: active_name,

                font_normal,
                font_bold,
                font_title,
                brush_dark_bg,
                brush_card_idle,
                brush_card_game,
                brush_edit_bg,
                icon_green,
                icon_yellow,

                hwnd_banner,
                hwnd_banner_title,
                hwnd_banner_desc,
                hwnd_banner_plan,
                hwnd_chk_auto,
                hwnd_btn_refresh,
                hwnd_cmb_lang,
                lbl_base,
                hwnd_cmb_base,
                lbl_game,
                hwnd_cmb_game,
                hwnd_btn_unlock,
                lbl_settings,
                hwnd_chk_detect_steam,
                hwnd_chk_detect_game_bar,
                hwnd_chk_detect_fullscreen,
                hwnd_chk_boost_fg,
                hwnd_chk_close_tray,
                hwnd_chk_autostart,
                lbl_games,
                hwnd_lst_games,
                hwnd_edt_add_game,
                btn_add_game,
                btn_browse_game,
                btn_del_game,
                lbl_ex,
                hwnd_lst_exclusions,
                hwnd_edt_add_exclusion,
                btn_add_ex,
                btn_browse_ex,
                btn_del_ex,
                lbl_logs,
                hwnd_lst_logs,
                h_hook,
            });

            state.refresh_lists();
            let lang = Language::from_code(&state.config.language);
            state.add_log(I18n::log_started(lang));
            state.add_log(&I18n::log_plans_found(lang, state.available_schemes.len()));
            state.add_log(&I18n::banner_current_plan(lang, &state.active_scheme_name));

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(state) as isize);

            // Set 10.0s lazy fallback detection timer (EVENT_SYSTEM_FOREGROUND handles instant 0ms switching)
            SetTimer(hwnd, IDT_DETECTOR, 10000, null_mut());
            0
        }

        WM_TIMER => {
            if !state_ptr.is_null() && w_param == IDT_DETECTOR {
                let state = &mut *state_ptr;
                state.run_detector_tick(hwnd);
            }
            0
        }

        WM_APP_CHECK_GAME => {
            if !state_ptr.is_null() {
                let state = &mut *state_ptr;
                state.run_detector_tick(hwnd);
            }
            0
        }

        WM_COMMAND => {
            if !state_ptr.is_null() {
                let state = &mut *state_ptr;
                let id = (w_param & 0xFFFF) as i32;
                let lang = Language::from_code(&state.config.language);

                match id {
                    IDC_CHK_AUTO_SWITCH => {
                        let chk = SendMessageW(state.hwnd_chk_auto, BM_GETCHECK, 0, 0);
                        state.config.auto_switch_enabled = (chk as usize) == BST_CHECKED;
                        let _ = state.config.save();
                        state.update_banner_ui();
                        state.update_tray_icon(hwnd);
                    }
                    IDC_BTN_REFRESH => {
                        state.detector.refresh_caches();
                        if let Some(p) = &state.power {
                            state.available_schemes = p.get_available_schemes();
                        }
                        state.add_log(I18n::log_cache_refreshed(lang));
                    }
                    IDC_CMB_LANG => {
                        let sel = SendMessageW(state.hwnd_cmb_lang, CB_GETCURSEL, 0, 0) as usize;
                        if sel < Language::ALL.len() {
                            let new_lang = Language::ALL[sel];
                            if state.config.language != new_lang.code() {
                                state.config.language = new_lang.code().to_string();
                                let _ = state.config.save();
                                state.apply_language(hwnd);
                                state.add_log(&I18n::log_lang_changed(new_lang));
                            }
                        }
                    }
                    IDC_CMB_BASE_PLAN => {
                        let sel = SendMessageW(state.hwnd_cmb_base, CB_GETCURSEL, 0, 0) as usize;
                        if sel < state.available_schemes.len() {
                            state.config.base_plan_guid = state.available_schemes[sel].guid.to_string();
                            let _ = state.config.save();
                        }
                    }
                    IDC_CMB_GAME_PLAN => {
                        let sel = SendMessageW(state.hwnd_cmb_game, CB_GETCURSEL, 0, 0) as usize;
                        if sel < state.available_schemes.len() {
                            state.config.game_plan_guid = state.available_schemes[sel].guid.to_string();
                            let _ = state.config.save();
                        }
                    }
                    IDC_BTN_UNLOCK_ULTIMATE => {
                        if PowerManager::unlock_ultimate_performance() {
                            state.add_log(I18n::log_ultimate_unlocked(lang));
                            if let Some(p) = &state.power {
                                state.available_schemes = p.get_available_schemes();
                            }
                            // Refresh combos
                            SendMessageW(state.hwnd_cmb_base, CB_ADDSTRING, 0, to_utf16("Ultimate Performance").as_ptr() as LPARAM);
                            SendMessageW(state.hwnd_cmb_game, CB_ADDSTRING, 0, to_utf16("Ultimate Performance").as_ptr() as LPARAM);
                            state.config.game_plan_guid = GUID_ULTIMATE_PERFORMANCE.to_string();
                            let _ = state.config.save();
                        }
                    }
                    IDC_CHK_DETECT_STEAM => {
                        let chk = SendMessageW(state.hwnd_chk_detect_steam, BM_GETCHECK, 0, 0);
                        state.config.detect_steam = (chk as usize) == BST_CHECKED;
                        let _ = state.config.save();
                    }
                    IDC_CHK_DETECT_GAME_BAR => {
                        let chk = SendMessageW(state.hwnd_chk_detect_game_bar, BM_GETCHECK, 0, 0);
                        state.config.detect_windows_game_bar = (chk as usize) == BST_CHECKED;
                        let _ = state.config.save();
                    }
                    IDC_CHK_DETECT_FULLSCREEN => {
                        let chk = SendMessageW(state.hwnd_chk_detect_fullscreen, BM_GETCHECK, 0, 0);
                        state.config.detect_fullscreen_3d = (chk as usize) == BST_CHECKED;
                        let _ = state.config.save();
                    }
                    IDC_CHK_BOOST_FG => {
                        let chk = SendMessageW(state.hwnd_chk_boost_fg, BM_GETCHECK, 0, 0);
                        state.config.boost_only_foreground = (chk as usize) == BST_CHECKED;
                        let _ = state.config.save();
                    }
                    IDC_CHK_CLOSE_TRAY => {
                        let chk = SendMessageW(state.hwnd_chk_close_tray, BM_GETCHECK, 0, 0);
                        state.config.close_to_tray = (chk as usize) == BST_CHECKED;
                        let _ = state.config.save();
                    }
                    IDC_CHK_AUTOSTART => {
                        let chk = SendMessageW(state.hwnd_chk_autostart, BM_GETCHECK, 0, 0);
                        let is_checked = (chk as usize) == BST_CHECKED;
                        state.config.autostart = is_checked;
                        let success = AppConfig::set_autostart_registered(is_checked);
                        let _ = state.config.save();
                        if success {
                            if is_checked {
                                state.add_log(I18n::log_autostart_added(lang));
                            } else {
                                state.add_log(I18n::log_autostart_removed(lang));
                            }
                        } else {
                            state.add_log(I18n::log_autostart_error(lang));
                        }
                    }
                    IDC_BTN_ADD_GAME => {
                        let text = get_edit_text(state.hwnd_edt_add_game);
                        if state.config.add_process(&text) {
                            state.refresh_lists();
                            SetWindowTextW(state.hwnd_edt_add_game, to_utf16("").as_ptr());
                            state.add_log(&I18n::log_game_added(lang, &text));
                        }
                    }
                    IDC_BTN_BROWSE_GAME => {
                        if let Some(file_name) = browse_executable_file(hwnd, lang) {
                            if state.config.add_process(&file_name) {
                                state.refresh_lists();
                                state.add_log(&I18n::log_game_browse_added(lang, &file_name));
                            }
                        }
                    }
                    IDC_BTN_DEL_GAME => {
                        let sel = SendMessageW(state.hwnd_lst_games, LB_GETCURSEL, 0, 0);
                        if sel >= 0 {
                            state.config.remove_process(sel as usize);
                            state.refresh_lists();
                        }
                    }
                    IDC_BTN_ADD_EXCLUSION => {
                        let text = get_edit_text(state.hwnd_edt_add_exclusion);
                        if state.config.add_exclusion(&text) {
                            state.refresh_lists();
                            SetWindowTextW(state.hwnd_edt_add_exclusion, to_utf16("").as_ptr());
                            state.add_log(&I18n::log_ex_added(lang, &text));
                        }
                    }
                    IDC_BTN_BROWSE_EXCLUSION => {
                        if let Some(file_name) = browse_executable_file(hwnd, lang) {
                            if state.config.add_exclusion(&file_name) {
                                state.refresh_lists();
                                state.add_log(&I18n::log_ex_browse_added(lang, &file_name));
                            }
                        }
                    }
                    IDC_BTN_DEL_EXCLUSION => {
                        let sel = SendMessageW(state.hwnd_lst_exclusions, LB_GETCURSEL, 0, 0);
                        if sel >= 0 {
                            state.config.remove_exclusion(sel as usize);
                            state.refresh_lists();
                        }
                    }
                    _ => {}
                }
            }
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let _hdc = BeginPaint(hwnd, &mut ps);
            EndPaint(hwnd, &ps);
            0
        }

        WM_CTLCOLORSTATIC => {
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                let hdc = w_param as HDC;
                let c_hwnd = l_param as HWND;

                if c_hwnd == state.hwnd_banner
                    || c_hwnd == state.hwnd_banner_title
                    || c_hwnd == state.hwnd_banner_desc
                    || c_hwnd == state.hwnd_banner_plan
                {
                    let is_green = if state.config.auto_switch_enabled {
                        state.current_status.is_game
                    } else {
                        let active_guid = state.power.as_ref().and_then(|p| p.get_active_scheme());
                        active_guid == Some(GUID_HIGH_PERFORMANCE)
                            || active_guid == Some(GUID_ULTIMATE_PERFORMANCE)
                    };

                    let card_color = if is_green { 0x00244C18 } else { 0x003C2D23 };
                    let card_brush = if is_green {
                        state.brush_card_game
                    } else {
                        state.brush_card_idle
                    };

                    SetTextColor(hdc, 0x00F0F0F0);
                    SetBkColor(hdc, card_color);
                    SetBkMode(hdc, 2); // 2 = OPAQUE (seamlessly fills font background with exact card_color)
                    return card_brush as LRESULT;
                }

                SetBkMode(hdc, 1);
                SetTextColor(hdc, 0x00F0F0F0);
                return state.brush_dark_bg as LRESULT;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }

        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                let hdc = w_param as HDC;
                SetTextColor(hdc, 0x00F0F0F0);
                SetBkColor(hdc, 0x002B2522);
                return state.brush_edit_bg as LRESULT;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }

        WM_CTLCOLORBTN => {
            if !state_ptr.is_null() {
                let state = &*state_ptr;
                return state.brush_dark_bg as LRESULT;
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }

        WM_SYSCOMMAND => {
            let cmd = w_param & 0xFFF0;
            if cmd == SC_MINIMIZE {
                ShowWindow(hwnd, SW_HIDE);
                SetProcessWorkingSetSize(GetCurrentProcess(), !0, !0);
                return 0;
            }
            if cmd == SC_CLOSE {
                if !state_ptr.is_null() {
                    let state = &*state_ptr;
                    if state.config.close_to_tray {
                        ShowWindow(hwnd, SW_HIDE);
                        SetProcessWorkingSetSize(GetCurrentProcess(), !0, !0);
                        return 0;
                    }
                }
            }
            DefWindowProcW(hwnd, msg, w_param, l_param)
        }

        WM_TRAYICON => {
            if l_param == WM_LBUTTONUP || l_param == WM_LBUTTONDBLCLK {
                ShowWindow(hwnd, SW_RESTORE);
                ShowWindow(hwnd, SW_SHOW);
                SetForegroundWindow(hwnd);
            } else if l_param == WM_RBUTTONUP {
                if !state_ptr.is_null() {
                    let state = &mut *state_ptr;
                    let lang = Language::from_code(&state.config.language);
                    let menu = CreatePopupMenu();
                    if !menu.is_null() {
                        let title_u16 = to_utf16(I18n::tray_open(lang));
                        let auto_u16 = to_utf16(I18n::tray_auto(lang));
                        let saver_u16 = to_utf16(I18n::tray_force_saver(lang));
                        let bal_u16 = to_utf16(I18n::tray_force_balanced(lang));
                        let perf_u16 = to_utf16(I18n::tray_force_perf(lang));
                        let exit_u16 = to_utf16(I18n::tray_exit(lang));

                        AppendMenuW(menu, MF_STRING, IDM_TRAY_OPEN, title_u16.as_ptr());
                        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());

                        let auto_flag = if state.config.auto_switch_enabled {
                            MF_CHECKED
                        } else {
                            MF_UNCHECKED
                        };
                        AppendMenuW(menu, MF_STRING | auto_flag, IDM_TRAY_AUTO, auto_u16.as_ptr());
                        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());

                        let active_guid = state.power.as_ref().and_then(|p| p.get_active_scheme());
                        let is_saver = active_guid == Some(GUID_POWER_SAVER);
                        let is_balanced = active_guid == Some(GUID_BALANCED);
                        let is_perf = active_guid == Some(GUID_HIGH_PERFORMANCE)
                            || active_guid == Some(GUID_ULTIMATE_PERFORMANCE);

                        let saver_flag = if is_saver { MF_CHECKED } else { MF_UNCHECKED };
                        let bal_flag = if is_balanced { MF_CHECKED } else { MF_UNCHECKED };
                        let perf_flag = if is_perf { MF_CHECKED } else { MF_UNCHECKED };

                        AppendMenuW(menu, MF_STRING | saver_flag, IDM_TRAY_FORCE_SAVER, saver_u16.as_ptr());
                        AppendMenuW(menu, MF_STRING | bal_flag, IDM_TRAY_FORCE_BALANCED, bal_u16.as_ptr());
                        AppendMenuW(menu, MF_STRING | perf_flag, IDM_TRAY_FORCE_PERF, perf_u16.as_ptr());

                        AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
                        AppendMenuW(menu, MF_STRING, IDM_TRAY_EXIT, exit_u16.as_ptr());

                        let mut pt = POINT { x: 0, y: 0 };
                        GetCursorPos(&mut pt);
                        SetForegroundWindow(hwnd);

                        let cmd = TrackPopupMenu(
                            menu,
                            TPM_RETURNCMD | TPM_RIGHTBUTTON,
                            pt.x,
                            pt.y,
                            0,
                            hwnd,
                            null_mut(),
                        );
                        DestroyMenu(menu);

                        if cmd == IDM_TRAY_OPEN as i32 {
                            ShowWindow(hwnd, SW_RESTORE);
                            ShowWindow(hwnd, SW_SHOW);
                            SetForegroundWindow(hwnd);
                        } else if cmd == IDM_TRAY_AUTO as i32 {
                            state.config.auto_switch_enabled = true;
                            let _ = state.config.save();
                            SendMessageW(state.hwnd_chk_auto, BM_SETCHECK, BST_CHECKED, 0);
                            state.is_first_check = true;
                            state.add_log(I18n::tray_auto(lang));
                            state.update_banner_ui();
                            state.update_tray_icon(hwnd);
                        } else if cmd == IDM_TRAY_FORCE_SAVER as i32 {
                            state.config.auto_switch_enabled = false;
                            let _ = state.config.save();
                            SendMessageW(state.hwnd_chk_auto, BM_SETCHECK, BST_UNCHECKED, 0);
                            if let Some(p) = &state.power {
                                p.set_active_scheme(&GUID_POWER_SAVER);
                            }
                            state.active_scheme_name = PowerManager::scheme_name(&GUID_POWER_SAVER).to_string();
                            state.add_log(I18n::tray_force_saver(lang));
                            state.update_banner_ui();
                            state.update_tray_icon(hwnd);
                        } else if cmd == IDM_TRAY_FORCE_BALANCED as i32 {
                            state.config.auto_switch_enabled = false;
                            let _ = state.config.save();
                            SendMessageW(state.hwnd_chk_auto, BM_SETCHECK, BST_UNCHECKED, 0);
                            if let Some(p) = &state.power {
                                p.set_active_scheme(&GUID_BALANCED);
                            }
                            state.active_scheme_name = PowerManager::scheme_name(&GUID_BALANCED).to_string();
                            state.add_log(I18n::tray_force_balanced(lang));
                            state.update_banner_ui();
                            state.update_tray_icon(hwnd);
                        } else if cmd == IDM_TRAY_FORCE_PERF as i32 {
                            state.config.auto_switch_enabled = false;
                            let _ = state.config.save();
                            SendMessageW(state.hwnd_chk_auto, BM_SETCHECK, BST_UNCHECKED, 0);
                            let target = state
                                .available_schemes
                                .iter()
                                .find(|s| s.guid == GUID_ULTIMATE_PERFORMANCE)
                                .map(|s| s.guid)
                                .unwrap_or(GUID_HIGH_PERFORMANCE);
                            if let Some(p) = &state.power {
                                p.set_active_scheme(&target);
                            }
                            state.active_scheme_name = PowerManager::scheme_name(&target).to_string();
                            state.add_log(I18n::tray_force_perf(lang));
                            state.update_banner_ui();
                            state.update_tray_icon(hwnd);
                        } else if cmd == IDM_TRAY_EXIT as i32 {
                            if let Some(p) = &state.power {
                                let _ = p.set_active_scheme(&GUID_BALANCED);
                            }
                            DestroyWindow(hwnd);
                        }
                    }
                }
            }
            0
        }

        WM_DESTROY => {
            // Remove tray icon
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
            nid.hwnd = hwnd;
            nid.u_id = ID_TRAY_ICON;
            Shell_NotifyIconW(NIM_DELETE, &nid);

            KillTimer(hwnd, IDT_DETECTOR);
            G_MAIN_HWND = null_mut();

            if !state_ptr.is_null() {
                let state = Box::from_raw(state_ptr);
                if !state.h_hook.is_null() {
                    UnhookWinEvent(state.h_hook);
                }
                DeleteObject(state.font_normal as *mut _);
                DeleteObject(state.font_bold as *mut _);
                DeleteObject(state.font_title as *mut _);
                DeleteObject(state.brush_dark_bg as *mut _);
                DeleteObject(state.brush_card_idle as *mut _);
                DeleteObject(state.brush_card_game as *mut _);
                DeleteObject(state.brush_edit_bg as *mut _);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            }

            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, w_param, l_param),
    }
}

pub fn run_native_app() {
    unsafe {
        // Set IDLE / Low Process Priority
        // This guarantees the app will NEVER compete for CPU cycles with any game
        SetPriorityClass(GetCurrentProcess(), 0x00000040); // IDLE_PRIORITY_CLASS
        SetThreadPriority(GetCurrentThread(), -15); // THREAD_PRIORITY_IDLE

        // Immediately purge unneeded working set memory
        SetProcessWorkingSetSize(GetCurrentProcess(), !0, !0);

        let h_instance = GetModuleHandleW(null_mut());
        let class_name = to_utf16("GamePowerBoosterMainWindow");
        let window_title = to_utf16("Game Power Booster");

        let icon_green = load_hicon_from_ico_bytes(GREEN_ICO, 32);

        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as UINT,
            style: 0,
            lpfn_wnd_proc: wnd_proc,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance,
            h_icon: icon_green,
            h_cursor: LoadCursorW(null_mut(), 32512 as *const u16), // IDC_ARROW
            hbr_background: CreateSolidBrush(0x00181A20),
            lpsz_menu_name: null_mut(),
            lpsz_class_name: class_name.as_ptr(),
            h_icon_sm: icon_green,
        };
        let atom = RegisterClassExW(&wc);
        if atom == 0 {
            let err = GetLastError();
            if err != 1410 { // 1410 = ERROR_CLASS_ALREADY_EXISTS
                return;
            }
        }

        // Fixed size dialog-like window (width: 615, height: 755)
        // WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX (no resize, no maximize box)
        let dw_style = 0x00CA0000;
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            window_title.as_ptr(),
            dw_style,
            100, 100, 615, 755,
            null_mut(), null_mut(), h_instance, null_mut()
        );

        if hwnd.is_null() {
            return;
        }

        let is_minimized = std::env::args().any(|arg| arg == "--minimized" || arg == "--tray");
        if !is_minimized {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        } else {
            SetProcessWorkingSetSize(GetCurrentProcess(), !0, !0);
        }

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
