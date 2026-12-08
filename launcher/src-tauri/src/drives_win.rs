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
        let unc = format!(r"\{SERVER}\polym-tool");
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
