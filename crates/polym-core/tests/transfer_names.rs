use std::collections::HashSet;
use std::path::{Path, PathBuf};

use polym_core::transfer::names::{safe_name, unique_path};

#[test]
fn keeps_plain_names() {
    assert_eq!(safe_name("bao-cao.xlsx"), "bao-cao.xlsx");
    assert_eq!(safe_name("Bản vẽ tầng 2.dwg"), "Bản vẽ tầng 2.dwg");
}

#[test]
fn strips_any_path() {
    assert_eq!(safe_name(r"..\x.txt"), "x.txt");
    assert_eq!(safe_name(r"C:\Windows\x.txt"), "x.txt");
    assert_eq!(safe_name("/etc/passwd"), "passwd");
    assert_eq!(safe_name(r"a/b\c"), "c");
    assert_eq!(safe_name(".."), "file");
    assert_eq!(safe_name(r"x\.."), "file");
}

#[test]
fn replaces_reserved_characters_and_controls() {
    assert_eq!(safe_name("a<b>c:d\"e|f?g*h.txt"), "a_b_c_d_e_f_g_h.txt");
    assert_eq!(safe_name("a\u{0}b\u{1f}c.txt"), "abc.txt");
}

#[test]
fn trims_trailing_dots_and_spaces() {
    assert_eq!(safe_name("x.txt. . "), "x.txt");
    assert_eq!(safe_name("   "), "file");
    assert_eq!(safe_name(""), "file");
}

#[test]
fn prefixes_reserved_device_names() {
    assert_eq!(safe_name("CON"), "_CON");
    assert_eq!(safe_name("con.txt"), "_con.txt");
    assert_eq!(safe_name("COM1.log"), "_COM1.log");
    assert_eq!(safe_name("LPT9"), "_LPT9");
    assert_eq!(safe_name("console.txt"), "console.txt");
    assert_eq!(safe_name("COM10"), "COM10");
}

#[test]
fn shortens_long_names_keeping_the_extension() {
    let long = format!("{}.xlsx", "a".repeat(300));
    let s = safe_name(&long);
    assert_eq!(s.chars().count(), 200);
    assert!(s.ends_with(".xlsx"));

    let s = safe_name(&"ă".repeat(300));
    assert_eq!(s.chars().count(), 200);
}

fn taken(names: &[&str]) -> impl Fn(&Path) -> bool {
    let set: HashSet<PathBuf> = names.iter().map(|n| Path::new("d").join(n)).collect();
    move |p| set.contains(p)
}

#[test]
fn numbers_clashing_names() {
    let dir = Path::new("d");
    assert_eq!(unique_path(dir, "x.xlsx", taken(&[])), dir.join("x.xlsx"));
    assert_eq!(unique_path(dir, "x.xlsx", taken(&["x.xlsx"])), dir.join("x (1).xlsx"));
    assert_eq!(unique_path(dir, "x.xlsx", taken(&["x.xlsx", "x (1).xlsx"])), dir.join("x (2).xlsx"));
    assert_eq!(unique_path(dir, "README", taken(&["README"])), dir.join("README (1)"));
    assert_eq!(unique_path(dir, ".env", taken(&[".env"])), dir.join(".env (1)"));
    assert_eq!(unique_path(dir, "a.tar.gz", taken(&["a.tar.gz"])), dir.join("a.tar (1).gz"));
}
