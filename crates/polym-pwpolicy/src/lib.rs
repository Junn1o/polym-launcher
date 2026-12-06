pub const MIN_LEN: usize = 8;
pub const MAX_LEN: usize = 128;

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
        todo!()
    }
}

pub fn evaluate(_password: &str, _confirm: &str) -> PolicyReport {
    todo!()
}
