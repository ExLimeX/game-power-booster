use crate::i18n::{I18n, Language};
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
        let clean = s.trim().trim_matches(|c| c == '{' || c == '}');
        let parts: Vec<&str> = clean.split('-').collect();
        if parts.len() != 5 {
            return None;
        }

        if parts[3].len() != 4 || parts[4].len() != 12 {
            return None;
        }
        if !parts[3].is_ascii() || !parts[4].is_ascii() {
            return None;
        }

        let d1 = u32::from_str_radix(parts[0], 16).ok()?;
        let d2 = u16::from_str_radix(parts[1], 16).ok()?;
        let d3 = u16::from_str_radix(parts[2], 16).ok()?;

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

#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(hmem: *mut c_void) -> *mut c_void;
}

#[link(name = "powrprof")]
extern "system" {
    fn PowerGetActiveScheme(
        user_root_power_key: *const c_void,
        active_policy_guid: *mut *mut Guid,
    ) -> u32;
    fn PowerSetActiveScheme(
        user_root_power_key: *const c_void,
        scheme_guid: *const Guid,
    ) -> u32;
    fn PowerEnumerate(
        root_power_key: *const c_void,
        scheme_guid: *const Guid,
        sub_group_of_power_setting_guid: *const Guid,
        access_flags: u32,
        index: u32,
        buffer: *mut u8,
        buffer_size: *mut u32,
    ) -> u32;
    fn PowerReadFriendlyName(
        root_power_key: *const c_void,
        scheme_guid: *const Guid,
        sub_group_of_power_setting_guid: *const Guid,
        power_setting_guid: *const Guid,
        buffer: *mut u8,
        buffer_size: *mut u32,
    ) -> u32;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct PowerManager;

impl PowerManager {
    pub fn new() -> Self {
        Self
    }

    pub fn get_active_scheme(&self) -> Option<Guid> {
        unsafe {
            let mut guid_ptr: *mut Guid = std::ptr::null_mut();
            let res = PowerGetActiveScheme(std::ptr::null(), &mut guid_ptr);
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
        unsafe { PowerSetActiveScheme(std::ptr::null(), scheme) == 0 }
    }

    pub fn get_available_schemes(&self, lang: Language) -> Vec<PowerSchemeInfo> {
        let mut list = Vec::new();
        let mut index = 0;
        loop {
            let mut guid: Guid = unsafe { std::mem::zeroed() };
            let mut size = std::mem::size_of::<Guid>() as u32;
            // ACCESS_SCHEME = 16
            let res = unsafe {
                PowerEnumerate(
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
                PowerReadFriendlyName(
                    std::ptr::null(),
                    &guid,
                    std::ptr::null(),
                    std::ptr::null(),
                    name_buf.as_mut_ptr() as *mut u8,
                    &mut name_size,
                )
            };

            let name = if name_res == 0 && name_size >= 2 {
                let len = (name_size as usize / 2)
                    .min(name_buf.len())
                    .saturating_sub(1);
                let s = String::from_utf16_lossy(&name_buf[..len])
                    .trim_end_matches('\0')
                    .to_string();
                if s.is_empty() {
                    I18n::scheme_name(lang, &guid).to_string()
                } else {
                    s
                }
            } else {
                I18n::scheme_name(lang, &guid).to_string()
            };

            let guid_str = guid.to_string();
            list.push(PowerSchemeInfo {
                guid,
                guid_str,
                name,
            });

            index += 1;
        }

        // Fallback default list if enumeration failed
        if list.is_empty() {
            for guid in [
                GUID_BALANCED,
                GUID_HIGH_PERFORMANCE,
                GUID_ULTIMATE_PERFORMANCE,
                GUID_POWER_SAVER,
            ] {
                list.push(PowerSchemeInfo {
                    guid,
                    guid_str: guid.to_string(),
                    name: I18n::scheme_name(lang, &guid).to_string(),
                });
            }
        }

        list
    }

    pub fn scheme_name_localized(
        &self,
        guid: &Guid,
        schemes: &[PowerSchemeInfo],
        lang: Language,
    ) -> String {
        if let Some(info) = schemes.iter().find(|s| s.guid == *guid) {
            return info.name.clone();
        }
        I18n::scheme_name(lang, guid).to_string()
    }

    pub fn unlock_ultimate_performance() -> Option<Guid> {
        let output = Command::new("powercfg")
            .args(["-duplicatescheme", "e9a42b02-d5df-448d-aa00-03f14749eb61"])
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        for token in stdout.split_whitespace() {
            if let Some(guid) = Guid::from_str_guid(token.trim_matches(|c: char| !c.is_ascii_hexdigit() && c != '-')) {
                return Some(guid);
            }
        }

        let stderr = String::from_utf8_lossy(&output.stderr);
        for token in stderr.split_whitespace() {
            if let Some(guid) = Guid::from_str_guid(token.trim_matches(|c: char| !c.is_ascii_hexdigit() && c != '-')) {
                return Some(guid);
            }
        }

        Some(GUID_ULTIMATE_PERFORMANCE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_guid_roundtrip_and_braces() {
        let g = Guid::from_str_guid("381b4222-f694-41f0-9685-ff5bb260df2e").unwrap();
        assert_eq!(g, GUID_BALANCED);
        assert_eq!(g.to_string(), "381b4222-f694-41f0-9685-ff5bb260df2e");

        let braced = Guid::from_str_guid("  {E9A42B02-D5DF-448D-AA00-03F14749EB61} ").unwrap();
        assert_eq!(braced, GUID_ULTIMATE_PERFORMANCE);
    }

    #[test]
    fn test_guid_invalid_and_non_ascii_no_panic() {
        assert!(Guid::from_str_guid("").is_none());
        assert!(Guid::from_str_guid("381b4222-f694-41f0-9685").is_none());
        assert!(Guid::from_str_guid("zzzzzzzz-f694-41f0-9685-ff5bb260df2e").is_none());
        // Multi-byte UTF-8 where byte length is 4 (2 chars x 2 bytes) and 12 (6 chars x 2 bytes)
        assert!(Guid::from_str_guid("381b4222-f694-41f0-аб-абвгде").is_none());
    }
}
