use std::fmt;

use zeroize::Zeroizing;

pub struct Secret(Zeroizing<String>);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(Zeroizing::new(value))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl<'de> serde::Deserialize<'de> for Secret {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Secret::new)
    }
}

pub const TOKEN_PREFIX: &str = "nbi_";
pub const TOKEN_BODY_LEN: usize = 36;
const SHOWN: usize = 6;

#[derive(Clone, PartialEq, Eq)]
pub struct InviteToken(String);

impl InviteToken {
    // Callers must have checked the shape; see invite::input::parse_invite_input.
    pub(crate) fn new_unchecked(value: String) -> Self {
        Self(value)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn short(&self) -> String {
        shorten(&self.0)
    }
}

pub fn shorten(token: &str) -> String {
    let head: String = token.chars().take(SHOWN).collect();
    format!("{head}…")
}

impl fmt::Debug for InviteToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.short())
    }
}

impl fmt::Display for InviteToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.short())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_never_formats_its_value() {
        let s = Secret::new("Mat-khau 123".into());
        assert_eq!(format!("{s:?} {s}"), "*** ***");
        assert_eq!(s.expose(), "Mat-khau 123");
    }

    #[test]
    fn token_formats_shortened() {
        let t = InviteToken::new_unchecked(format!("nbi_{}", "a".repeat(36)));
        assert_eq!(format!("{t:?}"), "nbi_aa…");
        assert_eq!(format!("{t}"), "nbi_aa…");
        assert_eq!(t.expose().len(), 40);
    }
}
