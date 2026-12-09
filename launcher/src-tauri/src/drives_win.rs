use std::ffi::c_void;
use std::net::Ipv4Addr;
use std::sync::mpsc;
use std::time::Duration;

use polym_core::drives::{DriveOs, LetterState};
use polym_core::secret::Secret;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_CONNECTION_UNAVAIL, ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS,
    ERROR_NOT_FOUND, GetLastError, HANDLE, NO_ERROR,
};
use windows_sys::Win32::NetworkManagement::WNet::{
    CONNECT_UPDATE_PROFILE, NETRESOURCEW, RESOURCE_CONNECTED, RESOURCETYPE_DISK, WNetAddConnection2W,
    WNetCancelConnection2W, WNetCloseEnum, WNetEnumResourceW, WNetGetConnectionW, WNetOpenEnumW,
};
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_DOMAIN_PASSWORD, CREDENTIALW, CredDeleteW, CredWriteW,
};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows_sys::Win32::Storage::FileSystem::{
    GetFileAttributesW, GetLogicalDrives, INVALID_FILE_ATTRIBUTES,
};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_SZ,
    RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW, RegDeleteKeyW, RegDeleteTreeW, RegGetValueW,
    RegSetValueExW,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use zeroize::Zeroizing;

const ZONE_RANGES: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap\Ranges";
const ZONE_KEY: &str = "Polym";
const MOUNT_POINTS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\MountPoints2";
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
const INTRANET_ZONE: u32 = 1;

// Drive calls in the user's own session (constitution II): Win32 instead of `net use`/`cmdkey`,
// so the password never reaches a command line and errors stay numeric (research.md R1).
pub struct WinDriveOs;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn device(letter: char) -> Vec<u16> {
    wide(&format!("{letter}:"))
}

fn last_error() -> u32 {
    unsafe { GetLastError() }
}

fn check(code: u32) -> Result<(), u32> {
    if code == NO_ERROR { Ok(()) } else { Err(code) }
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

unsafe fn pwstr(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut len = 0;
    while unsafe { *p.add(len) } != 0 {
        len += 1;
    }
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, len) })
}

fn is_local(letter: char) -> bool {
    let bit = letter as u32 - 'A' as u32;
    let drives = unsafe { GetLogicalDrives() };
    drives & (1 << bit) != 0
}

// Remembered network drives live in HKCU\Network\<letter> even while disconnected.
fn remembered(letter: char) -> Option<String> {
    read_string(&format!(r"Network\{letter}"), "RemotePath")
}

fn connection(letter: char) -> Result<String, u32> {
    let mut buf = vec![0u16; 1024];
    let mut len = buf.len() as u32;
    let code = unsafe { WNetGetConnectionW(device(letter).as_ptr(), buf.as_mut_ptr(), &mut len) };
    match code {
        NO_ERROR => Ok(from_wide(&buf)),
        ERROR_CONNECTION_UNAVAIL => Err(ERROR_CONNECTION_UNAVAIL),
        other => Err(other),
    }
}

// A dead SMB session can block for a long time; give up after PROBE_TIMEOUT.
fn reachable(letter: char) -> bool {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let root = wide(&format!(r"{letter}:\"));
        let _ = tx.send(unsafe { GetFileAttributesW(root.as_ptr()) } != INVALID_FILE_ATTRIBUTES);
    });
    rx.recv_timeout(PROBE_TIMEOUT).unwrap_or(false)
}

fn raw_state(letter: char, probe: bool) -> LetterState {
    match connection(letter) {
        Ok(remote) => {
            let available = !probe || reachable(letter);
            LetterState::Network { remote, available }
        }
        Err(_) => {
            if let Some(remote) = remembered(letter) {
                LetterState::Network { remote, available: false }
            } else if is_local(letter) {
                LetterState::Local
            } else {
                LetterState::Free
            }
        }
    }
}

fn read_string(subkey: &str, value: &str) -> Option<String> {
    let mut buf = vec![0u16; 1024];
    let mut size = (buf.len() * 2) as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(subkey).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast::<c_void>(),
            &mut size,
        )
    };
    (code == NO_ERROR).then(|| from_wide(&buf))
}

fn with_key<T>(subkey: &str, f: impl FnOnce(HKEY) -> Result<T, u32>) -> Result<T, u32> {
    let mut key: HKEY = std::ptr::null_mut();
    check(unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            wide(subkey).as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE | KEY_READ,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    })?;
    let result = f(key);
    unsafe { RegCloseKey(key) };
    result
}

fn set_sz(key: HKEY, name: &str, value: &str) -> Result<(), u32> {
    let data = wide(value);
    check(unsafe {
        RegSetValueExW(
            key,
            wide(name).as_ptr(),
            0,
            REG_SZ,
            data.as_ptr().cast::<u8>(),
            (data.len() * 2) as u32,
        )
    })
}

fn write_zone(subkey: &str, ip: Ipv4Addr) -> Result<(), u32> {
    with_key(subkey, |key| {
        set_sz(key, ":Range", &ip.to_string())?;
        let zone = INTRANET_ZONE.to_le_bytes();
        check(unsafe { RegSetValueExW(key, wide("file").as_ptr(), 0, REG_DWORD, zone.as_ptr(), 4) })
    })
}

#[cfg(test)]
fn read_zone(subkey: &str) -> Option<String> {
    read_string(subkey, ":Range")
}

// RegDeleteTreeW empties the key; RegDeleteKeyW then removes the key itself.
fn delete_key(subkey: &str) -> Result<(), u32> {
    let name = wide(subkey);
    match unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, name.as_ptr()) } {
        NO_ERROR => match unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, name.as_ptr()) } {
            NO_ERROR | ERROR_FILE_NOT_FOUND => Ok(()),
            other => Err(other),
        },
        ERROR_FILE_NOT_FOUND => Ok(()),
        other => Err(other),
    }
}

fn label_key(ip: Ipv4Addr, share: &str) -> String {
    format!(r"{MOUNT_POINTS}\##{ip}#{share}")
}

impl DriveOs for WinDriveOs {
    fn is_elevated(&self) -> bool {
        unsafe {
            let mut token: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut len = 0;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                (&mut elevation as *mut TOKEN_ELEVATION).cast::<c_void>(),
                size_of::<TOKEN_ELEVATION>() as u32,
                &mut len,
            );
            CloseHandle(token);
            ok != 0 && elevation.TokenIsElevated != 0
        }
    }

    fn letter_state(&self, letter: char) -> LetterState {
        raw_state(letter, true)
    }

    fn remote(&self, letter: char) -> Option<String> {
        connection(letter).ok().or_else(|| remembered(letter))
    }

    fn free_letters(&self) -> Vec<char> {
        ('D'..='Z').filter(|c| raw_state(*c, false) == LetterState::Free).collect()
    }

    fn map(&self, letter: char, unc: &str, user: &str, password: Option<&Secret>) -> Result<(), u32> {
        let mut local = device(letter);
        let mut remote = wide(unc);
        let mut res: NETRESOURCEW = unsafe { std::mem::zeroed() };
        res.dwType = RESOURCETYPE_DISK;
        res.lpLocalName = local.as_mut_ptr();
        res.lpRemoteName = remote.as_mut_ptr();
        let user = wide(user);
        let pass = password.map(|p| Zeroizing::new(wide(p.expose())));
        let pass_ptr = pass.as_ref().map_or(std::ptr::null(), |p| p.as_ptr());
        check(unsafe { WNetAddConnection2W(&res, pass_ptr, user.as_ptr(), CONNECT_UPDATE_PROFILE) })
    }

    fn unmap(&self, letter: char) -> Result<(), u32> {
        check(unsafe { WNetCancelConnection2W(device(letter).as_ptr(), CONNECT_UPDATE_PROFILE, 0) })
    }

    fn unmap_server(&self, ip: Ipv4Addr) -> Result<(), u32> {
        let prefix = format!(r"\\{ip}\").to_lowercase();
        let mut targets = Vec::new();
        unsafe {
            let mut handle: HANDLE = std::ptr::null_mut();
            check(WNetOpenEnumW(RESOURCE_CONNECTED, RESOURCETYPE_DISK, 0, std::ptr::null(), &mut handle))?;
            let mut buf = vec![0u64; 2048];
            loop {
                let mut count = u32::MAX;
                let mut size = (buf.len() * 8) as u32;
                match WNetEnumResourceW(handle, &mut count, buf.as_mut_ptr().cast::<c_void>(), &mut size) {
                    NO_ERROR => {
                        let items =
                            std::slice::from_raw_parts(buf.as_ptr().cast::<NETRESOURCEW>(), count as usize);
                        for r in items {
                            let remote = pwstr(r.lpRemoteName);
                            if remote.to_lowercase().starts_with(&prefix) {
                                let local = pwstr(r.lpLocalName);
                                targets.push(if local.is_empty() { remote } else { local });
                            }
                        }
                    }
                    ERROR_NO_MORE_ITEMS => break,
                    ERROR_MORE_DATA => buf.resize(buf.len() * 2, 0),
                    other => {
                        WNetCloseEnum(handle);
                        return Err(other);
                    }
                }
            }
            WNetCloseEnum(handle);
        }
        let mut first_error = Ok(());
        for name in targets {
            let code = unsafe { WNetCancelConnection2W(wide(&name).as_ptr(), CONNECT_UPDATE_PROFILE, 0) };
            if code != NO_ERROR && first_error.is_ok() {
                first_error = Err(code);
            }
        }
        first_error
    }

    fn save_credential(&self, ip: Ipv4Addr, user: &str, password: &Secret) -> Result<(), u32> {
        let mut target = wide(&ip.to_string());
        let mut user = wide(user);
        let mut blob = Zeroizing::new(password.expose().encode_utf16().collect::<Vec<u16>>());
        let mut cred: CREDENTIALW = unsafe { std::mem::zeroed() };
        cred.Type = CRED_TYPE_DOMAIN_PASSWORD;
        cred.TargetName = target.as_mut_ptr();
        cred.UserName = user.as_mut_ptr();
        cred.CredentialBlobSize = (blob.len() * 2) as u32;
        cred.CredentialBlob = blob.as_mut_ptr().cast::<u8>();
        cred.Persist = CRED_PERSIST_LOCAL_MACHINE;
        if unsafe { CredWriteW(&cred, 0) } == 0 { Err(last_error()) } else { Ok(()) }
    }

    fn delete_credential(&self, ip: Ipv4Addr) -> Result<(), u32> {
        if unsafe { CredDeleteW(wide(&ip.to_string()).as_ptr(), CRED_TYPE_DOMAIN_PASSWORD, 0) } != 0 {
            return Ok(());
        }
        match last_error() {
            ERROR_NOT_FOUND => Ok(()),
            other => Err(other),
        }
    }

    fn set_zone(&self, ip: Ipv4Addr) -> Result<(), u32> {
        write_zone(&format!(r"{ZONE_RANGES}\{ZONE_KEY}"), ip)
    }

    fn clear_zone(&self) -> Result<(), u32> {
        delete_key(&format!(r"{ZONE_RANGES}\{ZONE_KEY}"))
    }

    fn set_label(&self, ip: Ipv4Addr, share: &str, label: &str) {
        if let Err(code) = with_key(&label_key(ip, share), |key| set_sz(key, "_LabelFromReg", label)) {
            tracing::warn!(win32 = code, share, "không đặt được nhãn ổ");
        }
    }

    fn clear_label(&self, ip: Ipv4Addr, share: &str) {
        let code = unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                wide(&label_key(ip, share)).as_ptr(),
                wide("_LabelFromReg").as_ptr(),
            )
        };
        if code != NO_ERROR && code != ERROR_FILE_NOT_FOUND {
            tracing::warn!(win32 = code, share, "không xoá được nhãn ổ");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::Ipv4Addr;

    use polym_core::drives::{DriveOs, LetterState};

    use super::*;

    const SERVER: Ipv4Addr = Ipv4Addr::new(100, 89, 253, 110);

    // Touches the real machine: needs the VPN connected and a saved credential for the server.
    #[test]
    #[ignore]
    fn drives_map_and_unmap_a_free_letter() {
        let os = WinDriveOs;
        assert!(!os.is_elevated());
        let letter = *os.free_letters().last().expect("còn ký tự trống");
        let unc = format!(r"\\{SERVER}\polym-tool");
        os.map(letter, &unc, "polym", None).unwrap();
        match os.letter_state(letter) {
            LetterState::Network { remote, available } => {
                assert!(remote.eq_ignore_ascii_case(&unc), "{remote}");
                assert!(available);
            }
            other => panic!("{other:?}"),
        }
        os.unmap(letter).unwrap();
        assert_eq!(os.letter_state(letter), LetterState::Free);
        assert!(matches!(os.letter_state('C'), LetterState::Local));
    }

    #[test]
    #[ignore]
    fn drives_zone_key_round_trip() {
        let key = format!(r"{ZONE_RANGES}\Polym-selftest");
        write_zone(&key, SERVER).unwrap();
        assert_eq!(read_zone(&key).as_deref(), Some("100.89.253.110"));
        delete_key(&key).unwrap();
        assert_eq!(read_zone(&key), None);
    }
}
