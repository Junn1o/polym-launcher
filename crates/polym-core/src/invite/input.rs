use crate::error::LauncherError;
use crate::secret::{InviteToken, TOKEN_BODY_LEN, TOKEN_PREFIX};

const INVISIBLE: [char; 6] = ['\u{200B}', '\u{200C}', '\u{200D}', '\u{2060}', '\u{FEFF}', '\u{00AD}'];

pub fn parse_invite_input(raw: &str, domain: &str) -> Result<InviteToken, LauncherError> {
    let cleaned: String = raw.chars().filter(|c| !c.is_whitespace() && !INVISIBLE.contains(c)).collect();
    let lower = cleaned.to_ascii_lowercase();
    let candidate = if lower.starts_with("https://") || lower.starts_with("http://") {
        token_from_link(&cleaned, domain).ok_or(LauncherError::NotInvite)?
    } else {
        cleaned
    };
    if valid_shape(&candidate) {
        Ok(InviteToken::new_unchecked(candidate))
    } else {
        Err(LauncherError::NotInvite)
    }
}

fn token_from_link(link: &str, domain: &str) -> Option<String> {
    let url = url::Url::parse(link).ok()?;
    if !url.host_str()?.eq_ignore_ascii_case(domain) || url.path().trim_end_matches('/') != "/invite" {
        return None;
    }
    url.query_pairs().find(|(k, _)| k == "token").map(|(_, v)| v.into_owned())
}

// docs/spikes.md S1: `nbi_` followed by 36 characters with a checksum. The checksum is left to the server.
fn valid_shape(token: &str) -> bool {
    token
        .strip_prefix(TOKEN_PREFIX)
        .is_some_and(|body| body.len() == TOKEN_BODY_LEN && body.bytes().all(|b| b.is_ascii_alphanumeric()))
}
