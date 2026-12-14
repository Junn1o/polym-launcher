// The machine name on Windows (specs/007 research R5-R7). Reading needs no rights; renaming goes through
// polym-helper.exe, the one binary allowed to raise UAC.

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use async_trait::async_trait;
use polym_core::error::LauncherError;
use polym_core::rename::{HostFailure, HostOs, Platform};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError, NO_ERROR};
use windows_sys::Win32::NetworkManagement::NetManagement::{
    NETSETUP_JOIN_STATUS, NetApiBufferFree, NetGetJoinInformation, NetSetupDomainName,
};
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows_sys::Win32::System::SystemInformation::{ComputerNamePhysicalDnsHostname, GetComputerNameExW};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, GetExitCodeProcess, INFINITE, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

const TCPIP: &str = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters";
const HELPER: &str = "polym-helper.exe";

pub struct WinHostOs;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn read_tcpip(value: &str) -> Option<String> {
    let mut buf = vec![0u16; 256];
    let mut size = (buf.len() * 2) as u32;
    // SAFETY: `buf` holds `size` bytes and the key/value names are NUL-terminated.
    let code = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide(TCPIP).as_ptr(),
            wide(value).as_ptr(),
            RRF_RT_REG_SZ,
            null_mut(),
            buf.as_mut_ptr().cast::<c_void>(),
            &mut size,
        )
    };
    (code == NO_ERROR).then(|| from_wide(&buf))
}

fn helper_path() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.parent()?.join(HELPER);
    path.is_file().then_some(path)
}

// contracts/helper-cli.md, exit codes.
fn from_exit(code: u32) -> Result<(), HostFailure> {
    match code {
        0 => Ok(()),
        4 => Err(LauncherError::RenameDomainJoined.into()),
        n if n >= 1000 => Err(HostFailure { error: LauncherError::RenameFailed, win32: Some(n - 1000) }),
        _ => Err(LauncherError::RenameFailed.into()),
    }
}

fn run_elevated(helper: &Path, name: &str) -> Result<(), HostFailure> {
    let file = wide(&helper.to_string_lossy());
    let verb = wide("runas");
    // The name already passed the Windows rule (letters, digits, dashes), so it needs no escaping.
    let params = wide(&format!("rename-computer {name}"));
    // SAFETY: an all-zero SHELLEXECUTEINFOW is a valid "no options" value.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = params.as_ptr();
    info.nShow = SW_HIDE;
    // SAFETY: every string in `info` outlives the call.
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        // SAFETY: reads the last error right after the failed call.
        let err = unsafe { GetLastError() };
        return Err(if err == ERROR_CANCELLED {
            LauncherError::RenameCancelled.into()
        } else {
            HostFailure { error: LauncherError::RenameElevationBlocked, win32: Some(err) }
        });
    }
    if info.hProcess.is_null() {
        return Err(LauncherError::RenameFailed.into());
    }
    let mut code = 0u32;
    // SAFETY: hProcess is a live handle owned here and closed once.
    let ok = unsafe {
        WaitForSingleObject(info.hProcess, INFINITE);
        let ok = GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        ok
    };
    if ok == 0 {
        return Err(LauncherError::RenameFailed.into());
    }
    from_exit(code)
}

#[async_trait]
impl HostOs for WinHostOs {
    fn platform(&self) -> Platform {
        Platform::Windows
    }

    fn current(&self) -> Result<String, LauncherError> {
        let mut buf = vec![0u16; 256];
        let mut size = buf.len() as u32;
        // SAFETY: `size` is the length of `buf` in characters.
        if unsafe { GetComputerNameExW(ComputerNamePhysicalDnsHostname, buf.as_mut_ptr(), &mut size) } == 0 {
            return Err(LauncherError::RenameFailed);
        }
        Ok(from_wide(&buf))
    }

    // "NV Hostname" holds the name Windows will use after the next restart.
    fn pending(&self) -> Option<String> {
        let next = read_tcpip("NV Hostname")?;
        (Some(&next) != read_tcpip("Hostname").as_ref()).then_some(next)
    }

    fn domain_joined(&self) -> bool {
        let mut buf = null_mut();
        let mut status: NETSETUP_JOIN_STATUS = 0;
        // SAFETY: both out-pointers are valid; the buffer is released right after.
        let rc = unsafe { NetGetJoinInformation(null(), &mut buf, &mut status) };
        if rc != 0 {
            tracing::warn!(code = rc, "không đọc được trạng thái domain của máy");
            return false;
        }
        // SAFETY: `buf` was allocated by NetGetJoinInformation.
        unsafe { NetApiBufferFree(buf.cast()) };
        status == NetSetupDomainName
    }

    async fn rename(&self, name: &str) -> Result<(), HostFailure> {
        let helper = helper_path().ok_or(LauncherError::RenameHelperMissing)?;
        let name = name.to_string();
        tokio::task::spawn_blocking(move || run_elevated(&helper, &name))
            .await
            .map_err(|_| HostFailure::from(LauncherError::RenameFailed))?
    }

    // Research R7: shutdown.exe needs no UAC and no token privileges from the launcher.
    async fn restart(&self) -> Result<(), LauncherError> {
        let status = std::process::Command::new("shutdown.exe")
            .args(["/r", "/t", "0", "/d", "p:2:4"])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|_| LauncherError::RenameFailed)?;
        if status.success() { Ok(()) } else { Err(LauncherError::RenameFailed) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_exit_codes() {
        assert_eq!(from_exit(0), Ok(()));
        assert_eq!(from_exit(4).unwrap_err().error, LauncherError::RenameDomainJoined);
        assert_eq!(from_exit(2).unwrap_err(), HostFailure::from(LauncherError::RenameFailed));
        assert_eq!(from_exit(3).unwrap_err(), HostFailure::from(LauncherError::RenameFailed));
        assert_eq!(
            from_exit(1005).unwrap_err(),
            HostFailure { error: LauncherError::RenameFailed, win32: Some(5) }
        );
    }

    // Reads this machine only; never renames it.
    #[test]
    #[ignore]
    fn reads_this_machine() {
        let os = WinHostOs;
        let name = os.current().unwrap();
        assert!(!name.is_empty());
        println!("current={name} pending={:?} domain={}", os.pending(), os.domain_joined());
    }
}
