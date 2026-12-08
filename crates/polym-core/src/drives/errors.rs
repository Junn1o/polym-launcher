use crate::drives::DriveError;
use crate::error::LauncherError;

// specs/004-network-drives/research.md R8. The raw code always travels with the result for the admin.
pub fn from_win32(code: u32) -> DriveError {
    let kind = match code {
        53 | 67 | 64 | 121 | 1231 | 1232 => LauncherError::SmbUnreachable,
        86 | 1326 | 1907 | 1909 => LauncherError::SmbAuth,
        85 | 1202 => LauncherError::DriveLetterTaken,
        1219 => LauncherError::SmbConflict,
        2401 | 2404 => LauncherError::DriveInUse,
        5 => LauncherError::SmbDenied,
        // SEC_E_ALGORITHM_MISMATCH; the security group is not verified on a real machine yet.
        50 | 1240 | 1272 | 0x8009_0331 => LauncherError::SmbSecurity,
        _ => LauncherError::SmbOther,
    };
    DriveError { code: kind, win32: Some(code) }
}
