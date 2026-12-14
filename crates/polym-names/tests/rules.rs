use polym_names::{NameKind, NameReport, Rule, check, suggest, sync_name};

fn failed(r: &NameReport) -> Vec<Rule> {
    r.rules.iter().filter(|x| !x.met).map(|x| x.rule).collect()
}

#[test]
fn network_names() {
    let r = check(NameKind::Network, "may-ke-toan-an", None);
    assert!(r.ok, "{r:?}");
    assert_eq!(r.suggestion, None);

    assert_eq!(failed(&check(NameKind::Network, "", None)), vec![Rule::NotEmpty]);
    assert!(check(NameKind::Network, &"a".repeat(63), None).ok);
    assert_eq!(failed(&check(NameKind::Network, &"a".repeat(64), None)), vec![Rule::MaxLen(63)]);
    assert_eq!(failed(&check(NameKind::Network, "-a", None)), vec![Rule::NoEdgeDash]);
    assert_eq!(failed(&check(NameKind::Network, "a-", None)), vec![Rule::NoEdgeDash]);
}

#[test]
fn network_suggestions() {
    let r = check(NameKind::Network, "Máy của An", None);
    assert!(!r.ok);
    assert!(failed(&r).contains(&Rule::AllowedChars));
    assert_eq!(r.suggestion.as_deref(), Some("may-cua-an"));

    let r = check(NameKind::Network, "Đặng_Văn  Tú!", None);
    assert_eq!(r.suggestion.as_deref(), Some("dang-van-tu"));
}

#[test]
fn network_must_change() {
    let r = check(NameKind::Network, "MAY-AN", Some("may-an"));
    assert_eq!(failed(&r), vec![Rule::AllowedChars, Rule::Changed]);
    assert_eq!(failed(&check(NameKind::Network, "may-an", Some("May-An"))), vec![Rule::Changed]);
    assert!(check(NameKind::Network, "may-binh", Some("may-an")).ok);
}

// Same cases as `name_rule` in gateway/src/private/peer_name.rs: the gateway lowercases first.
#[test]
fn network_matches_gateway_rule() {
    assert!(check(NameKind::Network, &"May-Ke-Toan-An".to_ascii_lowercase(), None).ok);
    assert!(check(NameKind::Network, "a", None).ok);
    for bad in ["", "-a", "a-", "máy", "a b", "a_b", "a.b"] {
        assert!(!check(NameKind::Network, bad, None).ok, "{bad}");
    }
}

#[test]
fn windows_names() {
    assert!(check(NameKind::Windows, "KETOAN-AN", None).ok);
    assert!(check(NameKind::Windows, &"A".repeat(15), None).ok);
    let r = check(NameKind::Windows, &"A".repeat(16), None);
    assert_eq!(failed(&r), vec![Rule::MaxLen(15)]);
    assert_eq!(failed(&check(NameKind::Windows, "12345", None)), vec![Rule::NotAllDigits]);
    assert_eq!(check(NameKind::Windows, "PC 01", None).suggestion.as_deref(), Some("pc-01"));
    assert_eq!(failed(&check(NameKind::Windows, "ketoan-an", Some("KETOAN-AN"))), vec![Rule::Changed]);
    assert!(check(NameKind::Windows, "12345", None).rules.iter().any(|r| r.rule == Rule::NotAllDigits));
    assert!(!check(NameKind::Network, "12345", None).rules.iter().any(|r| r.rule == Rule::NotAllDigits));
}

#[test]
fn linux_names() {
    assert!(check(NameKind::Linux, "fedora-chu", None).ok);
    assert!(check(NameKind::Linux, "Fedora-Chu", None).ok);
    assert_eq!(failed(&check(NameKind::Linux, &"a".repeat(64), None)), vec![Rule::MaxLen(63)]);
}

#[test]
fn no_rule_for_unchanged_without_current() {
    assert!(!check(NameKind::Network, "a", None).rules.iter().any(|r| r.rule == Rule::Changed));
}

#[test]
fn suggestion_respects_length_and_edges() {
    let long = format!("{} tail", "a".repeat(20));
    let s = suggest(NameKind::Windows, &long);
    assert!(s.len() <= 15 && !s.ends_with('-'), "{s}");
    assert_eq!(suggest(NameKind::Network, "--a  b--"), "a-b");
    assert_eq!(suggest(NameKind::Network, "!!!"), "");
    assert_eq!(check(NameKind::Network, "!!!", None).suggestion, None);
}

#[test]
fn every_suggestion_passes_its_own_rules() {
    let samples = [
        "Máy của An",
        "Đặng_Văn  Tú!",
        "PC 01",
        "  -- x --  ",
        "Phòng Kế Toán Tầng 3 Bên Trái Cạnh Cửa Sổ Lớn",
        "ỨNG DỤNG",
        "123 45",
        "a\u{0301}b",
    ];
    for kind in [NameKind::Network, NameKind::Windows, NameKind::Linux] {
        for raw in samples {
            if let Some(s) = check(kind, raw, None).suggestion {
                assert!(check(kind, &s, None).ok, "{kind:?} {raw:?} -> {s:?}");
            }
        }
    }
}

#[test]
fn sync_name_lowercases() {
    assert_eq!(sync_name("KETOAN-AN"), "ketoan-an");
    assert!(check(NameKind::Network, &sync_name("KETOAN-AN"), None).ok);
}
