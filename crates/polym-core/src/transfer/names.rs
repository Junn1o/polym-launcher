use std::path::{Path, PathBuf};

const MAX_CHARS: usize = 200;
const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

// A name the sender chose, reduced to one plain Windows file name that cannot leave the folder it is joined to.
pub fn safe_name(raw: &str) -> String {
    let last = raw.rsplit(['/', '\\']).next().unwrap_or("");
    let cleaned: String = last
        .chars()
        .filter(|c| !c.is_control())
        .map(|c| if matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') { '_' } else { c })
        .collect();
    let mut s = cleaned.trim_start().trim_end_matches(['.', ' ']).to_string();
    if s.is_empty() {
        return "file".into();
    }
    if is_reserved(&s) {
        s.insert(0, '_');
    }
    shorten(&s)
}

fn is_reserved(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    RESERVED.contains(&stem.as_str())
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && stem.as_bytes()[3].is_ascii_digit()
            && stem.as_bytes()[3] != b'0')
}

fn shorten(name: &str) -> String {
    if name.chars().count() <= MAX_CHARS {
        return name.to_string();
    }
    let (stem, ext) = split_ext(name);
    let ext_len = ext.map_or(0, |e| e.chars().count() + 1);
    if ext_len >= MAX_CHARS {
        return name.chars().take(MAX_CHARS).collect();
    }
    let mut out: String = stem.chars().take(MAX_CHARS - ext_len).collect();
    if let Some(e) = ext {
        out.push('.');
        out.push_str(e);
    }
    out
}

// The extension is what follows the last dot, unless the dot starts the name (".env").
fn split_ext(name: &str) -> (&str, Option<&str>) {
    match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], Some(&name[i + 1..])),
        _ => (name, None),
    }
}

// `dir\name`, or `dir\stem (n).ext` with the first n that `exists` says is free.
pub fn unique_path(dir: &Path, name: &str, exists: impl Fn(&Path) -> bool) -> PathBuf {
    let first = dir.join(name);
    if !exists(&first) {
        return first;
    }
    let (stem, ext) = split_ext(name);
    (1u32..)
        .map(|n| match ext {
            Some(e) => dir.join(format!("{stem} ({n}).{e}")),
            None => dir.join(format!("{stem} ({n})")),
        })
        .find(|p| !exists(p))
        .expect("some number is free")
}
