pub const MIN_LEN: usize = 8;
pub const MAX_LEN: usize = 128;

// NetBird docs (users.mdx, Accept an invite): at least 8 characters, one uppercase letter, one digit and one
// special character, where special means anything that is not a letter or digit, spaces included. The two
// hidden rules match the gateway: it hands the password to a wrapper that reads a single line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct PolicyReport {
    pub min_len: bool,
    pub upper: bool,
    pub digit: bool,
    pub special: bool,
    pub matches: bool,
    pub max_len: bool,
    pub no_control: bool,
}

impl PolicyReport {
    pub fn ok(&self) -> bool {
        self.min_len
            && self.upper
            && self.digit
            && self.special
            && self.matches
            && self.max_len
            && self.no_control
    }
}

pub fn evaluate(password: &str, confirm: &str) -> PolicyReport {
    let len = password.chars().count();
    PolicyReport {
        min_len: len >= MIN_LEN,
        upper: password.chars().any(char::is_uppercase),
        digit: password.chars().any(|c| c.is_ascii_digit()),
        special: password.chars().any(|c| !c.is_alphanumeric()),
        matches: password == confirm,
        max_len: len <= MAX_LEN,
        no_control: !password.chars().any(char::is_control),
    }
}
