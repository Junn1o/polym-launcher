use polym_core::error::LauncherError;
use polym_core::invite::input::parse_invite_input;

const DOMAIN: &str = "vpn.junnio.online";

fn token() -> String {
    format!("nbi_{}", "aB3".repeat(12))
}

#[test]
fn full_link() {
    let t = token();
    let got = parse_invite_input(&format!("https://vpn.junnio.online/invite?token={t}"), DOMAIN).unwrap();
    assert_eq!(got.expose(), t);
}

#[test]
fn link_with_extra_params_and_uppercase_host() {
    let t = token();
    let got =
        parse_invite_input(&format!("https://VPN.Junnio.Online/invite?utm=x&token={t}&a=b"), DOMAIN).unwrap();
    assert_eq!(got.expose(), t);
}

#[test]
fn bare_token_with_surrounding_whitespace() {
    let t = token();
    assert_eq!(parse_invite_input(&format!("  {t}\n"), DOMAIN).unwrap().expose(), t);
}

#[test]
fn hidden_characters_and_line_breaks_from_chat_apps() {
    let t = token();
    let (a, b) = t.split_at(12);
    let messy = format!("\u{FEFF}https://vpn.junnio.online/invite?token={a}\u{200B}\r\n{b}\u{00AD}");
    assert_eq!(parse_invite_input(&messy, DOMAIN).unwrap().expose(), t);
    let messy = format!("\u{2060}{a}\u{200D}{b}\u{200C}");
    assert_eq!(parse_invite_input(&messy, DOMAIN).unwrap().expose(), t);
}

#[test]
fn other_host_is_not_an_invite() {
    let t = token();
    assert_eq!(
        parse_invite_input(&format!("https://evil.example/invite?token={t}"), DOMAIN).unwrap_err(),
        LauncherError::NotInvite
    );
}

#[test]
fn link_without_token_or_wrong_path() {
    assert_eq!(
        parse_invite_input("https://vpn.junnio.online/invite", DOMAIN).unwrap_err(),
        LauncherError::NotInvite
    );
    let t = token();
    assert_eq!(
        parse_invite_input(&format!("https://vpn.junnio.online/peers?token={t}"), DOMAIN).unwrap_err(),
        LauncherError::NotInvite
    );
}

#[test]
fn wrong_shape() {
    for bad in [
        "",
        "xin chào",
        "nbi_short",
        &format!("nbx_{}", "a".repeat(36)),
        &format!("nbi_{}", "a".repeat(35)),
        &format!("nbi_{}", "a".repeat(37)),
        &format!("nbi_{}-", "a".repeat(35)),
    ] {
        assert_eq!(parse_invite_input(bad, DOMAIN).unwrap_err(), LauncherError::NotInvite, "{bad:?}");
    }
}
