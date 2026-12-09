use polym_toolcfg::{Summary, validate_str};

const VALID: &str = r##"schema = 1

[ui]
title = "Polym"
accent = "#2F6FED"
home_pinned = ["resize"]

[runtimes]
"python-3.12" = "_runtime/python-3.12/python.exe"

[[category]]
id = "design"
name = "Thiết kế"
order = 1

[[category]]
id = "util"
name = "Tiện ích"

[[tool]]
id = "resize"
name = "Resize ảnh"
category = "design"
icon = "icons/resize.png"
kind = "python"
runtime = "python-3.12"
entry = "resize/1.5.0/main.py"
args = ["--gui"]
platforms = ["windows"]

[[tool]]
id = "cleanup"
name = "Dọn file tạm"
category = "util"
icon = "lucide:trash-2"
kind = "bat"
entry = "cleanup/run.bat"
console = true
"##;

fn errs(src: &str) -> Vec<(usize, String)> {
    validate_str(src).expect_err("phải lỗi").into_iter().map(|e| (e.line, e.message)).collect()
}

fn line_of(src: &str, needle: &str) -> usize {
    src.lines().position(|l| l.contains(needle)).expect("needle") + 1
}

#[test]
fn valid_file_passes() {
    assert_eq!(validate_str(VALID), Ok(Summary { tools: 2, categories: 2 }));
}

#[test]
fn syntax_error_has_line() {
    let src = VALID.replace("order = 1\n\n[[category]]", "order = = 1\n\n[[category]]");
    let e = errs(&src);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].0, line_of(&src, "order = = 1"));
}

#[test]
fn wrong_schema_rejected() {
    let src = VALID.replace("schema = 1", "schema = 2");
    let e = errs(&src);
    assert_eq!(e[0].0, 1);
    assert!(e[0].1.contains("schema"));
}

#[test]
fn duplicate_tool_id_rejected() {
    let src = VALID.replace("id = \"cleanup\"", "id = \"resize\"");
    let e = errs(&src);
    assert!(e.iter().any(|(l, m)| *l == 32 && m.contains("trùng")), "{e:?}");
}

#[test]
fn duplicate_category_id_rejected() {
    let src = VALID
        .replace("id = \"util\"", "id = \"design\"")
        .replace("category = \"util\"", "category = \"design\"");
    let e = errs(&src);
    assert!(
        e.iter().any(|(l, m)| *l == line_of(&src, "name = \"Tiện ích\"") - 1 && m.contains("trùng")),
        "{e:?}"
    );
}

#[test]
fn unknown_category_rejected() {
    let src = VALID.replace("category = \"util\"", "category = \"khong-co\"");
    let e = errs(&src);
    assert!(e.iter().any(|(l, m)| *l == line_of(&src, "khong-co") && m.contains("khong-co")), "{e:?}");
}

#[test]
fn bad_kind_rejected() {
    let src = VALID.replace("kind = \"bat\"", "kind = \"ps1\"");
    let e = errs(&src);
    assert!(e.iter().any(|(l, _)| *l == line_of(&src, "ps1")), "{e:?}");
}

#[test]
fn python_without_runtime_rejected() {
    let src = VALID.replace("runtime = \"python-3.12\"\n", "");
    let e = errs(&src);
    assert!(e.iter().any(|(_, m)| m.contains("runtime")), "{e:?}");
}

#[test]
fn python_with_unknown_runtime_rejected() {
    let src = VALID.replace("runtime = \"python-3.12\"", "runtime = \"python-9\"");
    let e = errs(&src);
    assert!(e.iter().any(|(l, _)| *l == line_of(&src, "python-9")), "{e:?}");
}

#[test]
fn entry_escaping_drive_rejected() {
    for bad in ["../evil.bat", r"C:\Windows\evil.bat", "/etc/evil.sh", r"\\host\x.bat", "a/../../b.bat"] {
        let src = VALID.replace("cleanup/run.bat", &bad.replace('\\', r"\\"));
        let e = errs(&src);
        let entry_line = line_of(&src, "kind = \"bat\"") + 1;
        assert!(e.iter().any(|(l, m)| *l == entry_line && m.contains("entry")), "{bad}: {e:?}");
    }
}

#[test]
fn icon_escaping_drive_rejected() {
    let src = VALID.replace("icons/resize.png", "../icons/x.png");
    let e = errs(&src);
    assert!(e.iter().any(|(l, m)| *l == line_of(&src, "../icons") && m.contains("icon")), "{e:?}");
}

#[test]
fn unknown_fields_ignored() {
    let src = VALID.replace("console = true", "console = true\nfuture_field = 42\n[future_table]\nx = 1");
    assert!(validate_str(&src).is_ok());
}

#[test]
fn bad_accent_is_not_error() {
    let src = VALID.replace("#2F6FED", "xanh lá");
    assert!(validate_str(&src).is_ok());
    let src = VALID.replace("accent = \"#2F6FED\"", "accent = 5");
    assert!(validate_str(&src).is_ok());
}

#[test]
fn multiple_errors_reported_together() {
    let src = VALID
        .replace("kind = \"bat\"", "kind = \"ps1\"")
        .replace("category = \"design\"", "category = \"nope\"");
    assert!(errs(&src).len() >= 2);
}

#[test]
fn order_is_none_when_not_declared() {
    let cfg = polym_toolcfg::parse(VALID).expect("valid");
    let design = cfg.categories.iter().find(|c| c.id == "design").unwrap();
    let util = cfg.categories.iter().find(|c| c.id == "util").unwrap();
    assert_eq!(design.order, Some(1));
    assert_eq!(util.order, None);
    assert!(cfg.tools.iter().all(|t| t.order.is_none()));

    let with_order = VALID.replace("id = \"cleanup\"", "id = \"cleanup\"\norder = 3");
    let cfg = polym_toolcfg::parse(&with_order).expect("valid");
    assert_eq!(cfg.tools.iter().find(|t| t.id == "cleanup").unwrap().order, Some(3));
}

#[test]
fn unsupported_schema_is_flagged() {
    let e = polym_toolcfg::parse(&VALID.replace("schema = 1", "schema = 2")).unwrap_err();
    assert!(e.iter().any(|e| e.unsupported_schema));
    let e = polym_toolcfg::parse(&VALID.replace("schema = 1", "schema = 1\nbad =")).unwrap_err();
    assert!(e.iter().all(|e| !e.unsupported_schema));
}
