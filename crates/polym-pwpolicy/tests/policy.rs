use polym_pwpolicy::{PolicyReport, evaluate};

fn ok(p: &str) -> bool {
    evaluate(p, p).ok()
}

#[test]
fn length_boundaries() {
    assert!(!evaluate("Ab1!xyz", "Ab1!xyz").min_len);
    assert!(evaluate("Ab1!xyzw", "Ab1!xyzw").min_len);
    let p128 = format!("Ab1!{}", "x".repeat(124));
    let p129 = format!("Ab1!{}", "x".repeat(125));
    assert!(ok(&p128));
    let r = evaluate(&p129, &p129);
    assert!(!r.max_len);
    assert!(!r.ok());
}

#[test]
fn uppercase_includes_vietnamese_letters() {
    assert!(!evaluate("abc1!xyz", "abc1!xyz").upper);
    assert!(evaluate("Ăbc1!xyz", "Ăbc1!xyz").upper);
    assert!(evaluate("đĐc1!xyz", "đĐc1!xyz").upper);
}

#[test]
fn digit_is_ascii_only() {
    assert!(!evaluate("Abcd!xyz", "Abcd!xyz").digit);
    assert!(!evaluate("Abcd!xy٣", "Abcd!xy٣").digit);
    assert!(evaluate("Abcd!xy3", "Abcd!xy3").digit);
}

#[test]
fn space_counts_as_special() {
    assert!(!evaluate("Abcd1xyz", "Abcd1xyz").special);
    assert!(evaluate("Abcd 1xyz", "Abcd 1xyz").special);
    assert!(ok("Mật Khẩu 2026"));
    assert!(ok("Pass 😀 1x"));
}

#[test]
fn confirm_must_match_exactly() {
    let r = evaluate("Abcd 1xyz", "Abcd 1xyz ");
    assert!(!r.matches);
    assert!(!r.ok());
    assert!(!evaluate("Abcd 1xyz", "").matches);
}

#[test]
fn control_characters_are_refused() {
    for p in ["Abcd 1xyz\n", "Abcd\t1xyz", "Abcd\r1xyz!"] {
        let r = evaluate(p, p);
        assert!(!r.no_control, "{p:?}");
        assert!(!r.ok());
    }
}

#[test]
fn whitespace_is_not_trimmed() {
    let r = evaluate("  Ab1!xy", "  Ab1!xy");
    assert!(r.min_len);
    assert!(r.ok());
}

#[test]
fn empty_password() {
    let r = evaluate("", "");
    assert_eq!(
        r,
        PolicyReport {
            min_len: false,
            upper: false,
            digit: false,
            special: false,
            matches: true,
            max_len: true,
            no_control: true
        }
    );
    assert!(!r.ok());
}
