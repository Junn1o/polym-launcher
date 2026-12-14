// Name rules shared by the rename screen, polym-core and polym-helper (research R3). The network rule matches
// `normalize_name` in gateway/src/private/peer_name.rs once the name is lowercase.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
pub enum NameKind {
    Network,
    Windows,
    Linux,
}

impl NameKind {
    pub fn max_len(self) -> usize {
        match self {
            NameKind::Windows => 15,
            NameKind::Network | NameKind::Linux => 63,
        }
    }

    fn allowed(self, c: char) -> bool {
        match self {
            NameKind::Network => c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-',
            NameKind::Windows | NameKind::Linux => c.is_ascii_alphanumeric() || c == '-',
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", content = "n", rename_all = "snake_case"))]
pub enum Rule {
    NotEmpty,
    MaxLen(usize),
    AllowedChars,
    NoEdgeDash,
    NotAllDigits,
    Changed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct RuleResult {
    pub rule: Rule,
    pub met: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct NameReport {
    pub ok: bool,
    pub rules: Vec<RuleResult>,
    pub suggestion: Option<String>,
}

pub fn check(kind: NameKind, name: &str, current: Option<&str>) -> NameReport {
    let mut rules = vec![
        RuleResult { rule: Rule::NotEmpty, met: !name.is_empty() },
        RuleResult { rule: Rule::MaxLen(kind.max_len()), met: name.chars().count() <= kind.max_len() },
        RuleResult { rule: Rule::AllowedChars, met: name.chars().all(|c| kind.allowed(c)) },
        RuleResult { rule: Rule::NoEdgeDash, met: !name.starts_with('-') && !name.ends_with('-') },
    ];
    if kind == NameKind::Windows {
        let all_digits = !name.is_empty() && name.chars().all(|c| c.is_ascii_digit());
        rules.push(RuleResult { rule: Rule::NotAllDigits, met: !all_digits });
    }
    if let Some(current) = current {
        rules.push(RuleResult { rule: Rule::Changed, met: !name.eq_ignore_ascii_case(current) });
    }
    let ok = rules.iter().all(|r| r.met);
    let suggestion = if ok {
        None
    } else {
        Some(suggest(kind, name)).filter(|s| !s.is_empty() && s != name && valid(kind, s))
    };
    NameReport { ok, rules, suggestion }
}

fn valid(kind: NameKind, name: &str) -> bool {
    check(kind, name, None).ok
}

pub fn suggest(kind: NameKind, raw: &str) -> String {
    let mut out = String::new();
    for c in raw.chars().flat_map(char::to_lowercase) {
        let c = match c {
            ' ' | '_' | '-' | '\t' => '-',
            c => fold(c),
        };
        let keep = c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if keep && !(c == '-' && (out.is_empty() || out.ends_with('-'))) {
            out.push(c);
        }
    }
    let mut out: String = out.chars().take(kind.max_len()).collect();
    while out.ends_with('-') {
        out.pop();
    }
    out
}

pub fn sync_name(host: &str) -> String {
    host.to_ascii_lowercase()
}

// Vietnamese letters to their base letter; combining marks (decomposed input) are dropped by the caller.
fn fold(c: char) -> char {
    const GROUPS: [(&str, char); 7] = [
        ("àáạảãâầấậẩẫăằắặẳẵ", 'a'),
        ("èéẹẻẽêềếệểễ", 'e'),
        ("ìíịỉĩ", 'i'),
        ("òóọỏõôồốộổỗơờớợởỡ", 'o'),
        ("ùúụủũưừứựửữ", 'u'),
        ("ỳýỵỷỹ", 'y'),
        ("đ", 'd'),
    ];
    GROUPS.iter().find(|(set, _)| set.contains(c)).map_or(c, |&(_, base)| base)
}
