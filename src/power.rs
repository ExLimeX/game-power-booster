use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use std::fmt;
use std::os::windows::process::CommandExt;
use std::process::Command;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            self.data1,
            self.data2,
            self.data3,
            self.data4[0],
            self.data4[1],
            self.data4[2],
            self.data4[3],
            self.data4[4],
            self.data4[5],
            self.data4[6],
            self.data4[7]
        )
    }
}

impl Guid {
    pub fn from_str_guid(s: &str) -> Option<Self> {
        let clean = s.trim().trim_matches('{').trim_matches('}');
        let parts: Vec<&str> = clean.split('-').collect();
        if parts.len() != 5 {
            return None;
        }

        let d1 = u32::from_str_radix(parts[0], 16).ok()?;
        let d2 = u16::from_str_radix(parts[1], 16).ok()?;
        let d3 = u16::from_str_radix(parts[2], 16).ok()?;

        if parts[3].len() != 4 || parts[4].len() != 12 {
            return None;
        }

        let p3_0 = u8::from_str_radix(&parts[3][0..2], 16).ok()?;
        let p3_1 = u8::from_str_radix(&parts[3][2..4], 16).ok()?;

        let mut d4 = [0u8; 8];
        d4[0] = p3_0;
        d4[1] = p3_1;
        for i in 0..6 {
            d4[2 + i] = u8::from_str_radix(&parts[4][i * 2..i * 2 + 2], 16).ok()?;
        }

        Some(Guid {
            data1: d1,
            data2: d2,
            data3: d3,
            data4: d4,
        })
    }
}

pub const GUID_BALANCED: Guid = Guid {
    data1: 0x381b4222,
    data2: 0xf694,
    data3: 0x41f0,
    data4: [0x96, 0x85, 0xff, 0x5b, 0xb2, 0x60, 0xdf, 0x2e],
};

pub const GUID_HIGH_PERFORMANCE: Guid = Guid {
    data1: 0x8c5e7fda,
    data2: 0xe8bf,
    data3: 0x4a96,
    data4: [0x9a, 0x85, 0xa6, 0xe2, 0x3a, 0x8c, 0x63, 0x5c],
};

pub const GUID_ULTIMATE_PERFORMANCE: Guid = Guid {
    data1: 0xe9a42b02,
    data2: 0xd5df,
    data3: 0x448d,
    data4: [0xaa, 0x00, 0x03, 0xf1, 0x47, 0x49, 0xeb, 0x61],
};

pub const GUID_POWER_SAVER: Guid = Guid {
    data1: 0xa1841308,
    data2: 0x3541,
    data3: 0x4fab,
    data4: [0xbc, 0x81, 0xf7, 0x15, 0x56, 0xf2, 0x0b, 0x4a],
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerSchemeInfo {
    pub guid: Guid,
    pub guid_str: String,
    pub name: String,
}

type PowerGetActiveSchemeFn = unsafe extern "system" fn(
    user_root_power_key: *const c_void,
    active_policy_guid: *mut *mut Guid,
) -> u32;

type PowerSetActiveSchemeFn = unsafe extern "system" fn(
    user_root_power_key: *const c_void,
    scheme_guid: *const Guid,
) -> u32;

type PowerEnumerateFn = unsafe extern "system" fn(
    root_power_key: *const c_void,
    scheme_guid: *const Guid,
    sub_group_of_power_setting_guid: *const Guid,
    access_flags: u32,
    index: u32,
    buffer: *mut u8,
    buffer_size: *mut u32,
) -> u32;

type PowerReadFriendlyNameFn = unsafe extern "system" fn(
    root_power_key: *const c_void,
    scheme_guid: *const Guid,
    sub_group_of_power_setting_guid: *const Guid,
    power_setting_guid: *const Guid,
    buffer: *mut u8,
    buffer_size: *mut u32,
) -> u32;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn LocalFree(hmem: *mut c_void) -> *mut c_void;
}

#[derive(Clone)]
pub struct PowerManager {
    _module: *mut c_void,
    get_active: PowerGetActiveSchemeFn,
    set_active: PowerSetActiveSchemeFn,
    power_enum: Option<PowerEnumerateFn>,
    read_name: Option<PowerReadFriendlyNameFn>,
}

unsafe impl Send for PowerManager {}
unsafe impl Sync for PowerManager {}

impl PowerManager {
    pub fn new() -> Option<Self> {
        unsafe {
            let module = LoadLibraryA(b"powrprof.dll\0".as_ptr());
            if module.is_null() {
                return None;
            }
            let get_ptr = GetProcAddress(module, b"PowerGetActiveScheme\0".as_ptr());
            let set_ptr = GetProcAddress(module, b"PowerSetActiveScheme\0".as_ptr());
            if get_ptr.is_null() || set_ptr.is_null() {
                return None;
            }

            let enum_ptr = GetProcAddress(module, b"PowerEnumerate\0".as_ptr());
            let name_ptr = GetProcAddress(module, b"PowerReadFriendlyName\0".as_ptr());

            Some(Self {
                _module: module,
                get_active: std::mem::transmute(get_ptr),
                set_active: std::mem::transmute(set_ptr),
                power_enum: if !enum_ptr.is_null() { Some(std::mem::transmute(enum_ptr)) } else { None },
                read_name: if !name_ptr.is_null() { Some(std::mem::transmute(name_ptr)) } else { None },
            })
        }
    }

    pub fn get_active_scheme(&self) -> Option<Guid> {
        unsafe {
            let mut guid_ptr: *mut Guid = std::ptr::null_mut();
            let res = (self.get_active)(std::ptr::null(), &mut guid_ptr);
            if res == 0 && !guid_ptr.is_null() {
                let guid = *guid_ptr;
                LocalFree(guid_ptr as *mut c_void);
                Some(guid)
            } else {
                None
            }
        }
    }

    pub fn set_active_scheme(&self, scheme: &Guid) -> bool {
        unsafe {
            let res = (self.set_active)(std::ptr::null(), scheme);
            res == 0
        }
    }

    pub fn get_available_schemes(&self) -> Vec<PowerSchemeInfo> {
        let mut list = Vec::new();
        if let (Some(enum_fn), Some(read_fn)) = (self.power_enum, self.read_name) {
            let mut index = 0;
            loop {
                let mut guid: Guid = unsafe { std::mem::zeroed() };
                let mut size = std::mem::size_of::<Guid>() as u32;
                // ACCESS_SCHEME = 16
                let res = unsafe {
                    enum_fn(
                        std::ptr::null(),
                        std::ptr::null(),
                        std::ptr::null(),
                        16,
                        index,
                        &mut guid as *mut Guid as *mut u8,
                        &mut size,
                    )
                };
                if res != 0 {
                    break;
                }

                let mut name_buf = [0u16; 128];
                let mut name_size = (name_buf.len() * 2) as u32;
                let name_res = unsafe {
                    read_fn(
                        std::ptr::null(),
                        &guid,
                        std::ptr::null(),
                        std::ptr::null(),
                        name_buf.as_mut_ptr() as *mut u8,
                        &mut name_size,
                    )
                };

                let name = if name_res == 0 {
                    let len = (name_size / 2).saturating_sub(1) as usize;
                    String::from_utf16_lossy(&name_buf[..len])
                } else {
                    Self::scheme_name(&guid).to_string()
                };

                let guid_str = guid.to_string();
                list.push(PowerSchemeInfo {
                    guid,
                    guid_str,
                    name,
                });

                index += 1;
            }
        }

        // Fallback default list if enumeration failed
        if list.is_empty() {
            list.push(PowerSchemeInfo {
                guid: GUID_BALANCED,
                guid_str: GUID_BALANCED.to_string(),
                name: "Збалансований (Balanced)".to_string(),
            });
            list.push(PowerSchemeInfo {
                guid: GUID_HIGH_PERFORMANCE,
                guid_str: GUID_HIGH_PERFORMANCE.to_string(),
                name: "Висока продуктивність (High Performance)".to_string(),
            });
            list.push(PowerSchemeInfo {
                guid: GUID_ULTIMATE_PERFORMANCE,
                guid_str: GUID_ULTIMATE_PERFORMANCE.to_string(),
                name: "Максимальна продуктивність (Ultimate Performance)".to_string(),
            });
            list.push(PowerSchemeInfo {
                guid: GUID_POWER_SAVER,
                guid_str: GUID_POWER_SAVER.to_string(),
                name: "Економія енергії (Power Saver)".to_string(),
            });
        }

        list
    }

    pub fn unlock_ultimate_performance() -> bool {
        let status = Command::new("powercfg")
            .args(&["-duplicatescheme", "e9a42b02-d5df-448d-aa00-03f14749eb61"])
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .status();
        status.map(|s| s.success()).unwrap_or(false)
    }

    pub fn scheme_name(guid: &Guid) -> &'static str {
        if *guid == GUID_BALANCED {
            "Збалансований (Balanced)"
        } else if *guid == GUID_HIGH_PERFORMANCE {
            "Висока продуктивність (High Performance)"
        } else if *guid == GUID_ULTIMATE_PERFORMANCE {
            "Максимальна (Ultimate Performance)"
        } else if *guid == GUID_POWER_SAVER {
            "Економія енергії (Power Saver)"
        } else {
            "Кастомний профіль"
        }
    }
}
