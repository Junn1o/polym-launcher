use polym_core::drives::errors::from_win32;
use polym_core::error::LauncherError;

// specs/004-network-drives/research.md R8
#[test]
fn win32_codes_map_to_launcher_codes() {
    let table: &[(&[u32], LauncherError)] = &[
        (&[53, 67, 64, 1231, 1232, 121], LauncherError::SmbUnreachable),
        (&[1326, 86, 1907, 1909], LauncherError::SmbAuth),
        (&[85, 1202], LauncherError::DriveLetterTaken),
        (&[1219], LauncherError::SmbConflict),
        (&[2401, 2404], LauncherError::DriveInUse),
        (&[5], LauncherError::SmbDenied),
        (&[1240, 1272, 0x8009_0331, 50], LauncherError::SmbSecurity),
    ];
    for (codes, want) in table {
        for &code in *codes {
            let e = from_win32(code);
            assert_eq!(e.code, *want, "{code}");
            assert_eq!(e.win32, Some(code), "mã gốc phải giữ nguyên");
        }
    }
}

#[test]
fn unknown_codes_fall_back_to_other() {
    for code in [2, 1203, 0xdead_beef] {
        let e = from_win32(code);
        assert_eq!(e.code, LauncherError::SmbOther);
        assert_eq!(e.win32, Some(code));
    }
}

#[test]
fn drive_codes_are_user_facing() {
    for e in [
        LauncherError::SmbUnreachable,
        LauncherError::SmbAuth,
        LauncherError::DriveLetterTaken,
        LauncherError::SmbConflict,
        LauncherError::DriveInUse,
        LauncherError::SmbDenied,
        LauncherError::SmbSecurity,
        LauncherError::SmbOther,
        LauncherError::DriveElevated,
    ] {
        assert!(LauncherError::ALL.contains(&e), "{e}");
    }
}
