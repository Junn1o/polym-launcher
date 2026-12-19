use serde::Serialize;
use tauri::WebviewWindow;

use crate::settings::{Appearance, Mode};

pub const TRANSPARENT: &str = "transparent";

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Caps {
    pub transparent_backdrop: bool,
    pub transparency_effects: bool,
}

#[cfg(windows)]
pub fn caps() -> Caps {
    // Windows 11 only: Acrylic on Windows 10 lags while the window is dragged (specs/011 research R5).
    let build = win::reg_sz(win::HKLM, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber")
        .and_then(|s| s.trim().parse::<u32>().ok())
        .unwrap_or(0);
    let effects = win::reg_dword(
        win::HKCU,
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
    )
    .is_none_or(|v| v != 0);
    Caps { transparent_backdrop: build >= 22000 && effects, transparency_effects: effects }
}

#[cfg(not(windows))]
pub fn caps() -> Caps {
    Caps { transparent_backdrop: false, transparency_effects: true }
}

#[cfg(windows)]
pub fn apply_effects(window: &WebviewWindow, appearance: &Appearance) {
    use tauri::window::{Effect, EffectsBuilder};
    // Acrylic blurs whatever is behind the window, other windows included; Mica only tints with the wallpaper.
    let see_through = appearance.mode != Mode::Classic
        && appearance.wallpaper == TRANSPARENT
        && caps().transparent_backdrop;
    let result = if see_through {
        window.set_effects(EffectsBuilder::new().effect(Effect::Acrylic).build())
    } else {
        window.set_effects(None)
    };
    if let Err(e) = result {
        tracing::warn!(error = %e, "không đổi được hiệu ứng cửa sổ");
    }
}

#[cfg(not(windows))]
pub fn apply_effects(_window: &WebviewWindow, _appearance: &Appearance) {}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    use windows_sys::Win32::Foundation::NO_ERROR;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW,
    };

    pub const HKLM: HKEY = HKEY_LOCAL_MACHINE;
    pub const HKCU: HKEY = HKEY_CURRENT_USER;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn reg_sz(root: HKEY, key: &str, value: &str) -> Option<String> {
        let mut buf = [0u16; 64];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: `buf` holds `size` bytes and the key/value names are NUL-terminated.
        let code = unsafe {
            RegGetValueW(
                root,
                wide(key).as_ptr(),
                wide(value).as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                buf.as_mut_ptr().cast::<c_void>(),
                &mut size,
            )
        };
        if code != NO_ERROR {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..end]))
    }

    pub fn reg_dword(root: HKEY, key: &str, value: &str) -> Option<u32> {
        let mut out = 0u32;
        let mut size = 4u32;
        // SAFETY: `out` is 4 bytes, matching `size`, and the key/value names are NUL-terminated.
        let code = unsafe {
            RegGetValueW(
                root,
                wide(key).as_ptr(),
                wide(value).as_ptr(),
                RRF_RT_REG_DWORD,
                null_mut(),
                (&mut out as *mut u32).cast::<c_void>(),
                &mut size,
            )
        };
        (code == NO_ERROR).then_some(out)
    }
}
