// polym-helper: the only binary allowed to raise UAC (constitution II). It runs one command and trusts nothing
// the launcher passes in. Exit codes: specs/007-rename-device/contracts/helper-cli.md.

use polym_names::NameKind;

#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    RenameComputer(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Usage,
    InvalidName,
    DomainJoined,
    Win32(u32),
}

pub fn parse_args(args: &[String]) -> Result<Request, Failure> {
    match args {
        [cmd, name] if cmd == "rename-computer" => Ok(Request::RenameComputer(name.clone())),
        _ => Err(Failure::Usage),
    }
}

pub fn exit_code(result: &Result<(), Failure>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(Failure::Usage) => 2,
        Err(Failure::InvalidName) => 3,
        Err(Failure::DomainJoined) => 4,
        Err(Failure::Win32(n)) => 1000i32.saturating_add(i32::try_from(*n).unwrap_or(i32::MAX)),
    }
}

pub fn run(args: &[String]) -> Result<(), Failure> {
    let Request::RenameComputer(name) = parse_args(args)?;
    if !polym_names::check(NameKind::Windows, &name, None).ok {
        return Err(Failure::InvalidName);
    }
    os::rename_computer(&name)
}

#[cfg(windows)]
mod os {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::NetworkManagement::NetManagement::{
        NETSETUP_JOIN_STATUS, NetApiBufferFree, NetGetJoinInformation, NetSetupDomainName,
    };
    use windows_sys::Win32::System::SystemInformation::{
        ComputerNamePhysicalDnsHostname, SetComputerNameExW,
    };

    use super::Failure;

    // Sets both the DNS host name and the NetBIOS name; Windows uses them after the next restart.
    pub fn rename_computer(name: &str) -> Result<(), Failure> {
        if domain_joined()? {
            return Err(Failure::DomainJoined);
        }
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives the call.
        if unsafe { SetComputerNameExW(ComputerNamePhysicalDnsHostname, wide.as_ptr()) } == 0 {
            // SAFETY: reads the calling thread's last error right after the failed call.
            return Err(Failure::Win32(unsafe { GetLastError() }));
        }
        Ok(())
    }

    fn domain_joined() -> Result<bool, Failure> {
        let mut buf = null_mut();
        let mut status: NETSETUP_JOIN_STATUS = 0;
        // SAFETY: both out-pointers are valid; the buffer is released with NetApiBufferFree below.
        let rc = unsafe { NetGetJoinInformation(null(), &mut buf, &mut status) };
        if rc != 0 {
            return Err(Failure::Win32(rc));
        }
        // SAFETY: `buf` was allocated by NetGetJoinInformation.
        unsafe { NetApiBufferFree(buf.cast()) };
        Ok(status == NetSetupDomainName)
    }
}

#[cfg(not(windows))]
mod os {
    use super::Failure;

    pub fn rename_computer(_: &str) -> Result<(), Failure> {
        Err(Failure::Usage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_rename_computer_with_one_name_is_accepted() {
        assert_eq!(
            parse_args(&args(&["rename-computer", "KETOAN-AN"])),
            Ok(Request::RenameComputer("KETOAN-AN".into()))
        );
        for bad in [&[][..], &["rename-computer"], &["rename-computer", "A", "B"], &["install-netbird", "A"]]
        {
            assert_eq!(parse_args(&args(bad)), Err(Failure::Usage), "{bad:?}");
        }
    }

    #[test]
    fn invalid_names_stop_before_windows_is_touched() {
        for bad in ["12345", "KETOAN-AN-PHONG-2", "-AN", "Máy An", ""] {
            assert_eq!(run(&args(&["rename-computer", bad])), Err(Failure::InvalidName), "{bad}");
        }
    }

    #[test]
    fn exit_codes_match_the_contract() {
        assert_eq!(exit_code(&Ok(())), 0);
        assert_eq!(exit_code(&Err(Failure::Usage)), 2);
        assert_eq!(exit_code(&Err(Failure::InvalidName)), 3);
        assert_eq!(exit_code(&Err(Failure::DomainJoined)), 4);
        assert_eq!(exit_code(&Err(Failure::Win32(5))), 1005);
    }
}
