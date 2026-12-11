use polym_core::tools::Platform;
use polym_core::tools::view::{OTHER_CATEGORY, build};

const CFG: &str = r##"schema = 1

[ui]
home_pinned = ["zeta", "missing", "linux-only", "alpha"]

[runtimes]
"py" = "_runtime/py/python.exe"

[[category]]
id = "b"
name = "Bê"

[[category]]
id = "a"
name = "A"

[[category]]
id = "first"
name = "Z cuối tên nhưng order 1"
order = 1

[[tool]]
id = "zeta"
name = "Zeta"
category = "first"
kind = "exe"
entry = "zeta/z.exe"

[[tool]]
id = "alpha"
name = "Alpha"
category = "first"
kind = "exe"
entry = "alpha/a.exe"

[[tool]]
id = "two"
name = "Thứ hai"
category = "first"
order = 2
kind = "exe"
entry = "two/t.exe"

[[tool]]
id = "one"
name = "Thứ nhất"
category = "first"
order = 1
kind = "bat"
entry = "one/run.bat"
console = true

[[tool]]
id = "linux-only"
name = "Linux"
category = "a"
kind = "exe"
entry = "l/l"
platforms = ["linux"]

[[tool]]
id = "win"
name = "Win"
category = "a"
kind = "python"
runtime = "py"
entry = "w/main.py"
platforms = ["windows", "linux"]
icon = "lucide:wrench"
description = "Mô tả"

[[tool]]
id = "loose"
name = "Không nhóm"
kind = "exe"
entry = "loose/x.exe"

[[tool]]
id = "b-tool"
name = "B"
category = "b"
kind = "exe"
entry = "b/b.exe"
"##;

fn ids(tools: &[polym_core::tools::ToolCard]) -> Vec<&str> {
    tools.iter().map(|t| t.id.as_str()).collect()
}

#[test]
fn categories_sort_by_order_then_name_and_other_goes_last() {
    let cfg = polym_toolcfg::parse(CFG).unwrap();
    let layout = build(&cfg, Platform::Windows);
    let cats: Vec<&str> = layout.categories.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(cats, ["first", "a", "b", OTHER_CATEGORY]);
    assert_eq!(layout.categories.last().unwrap().name, "Khác");
    assert_eq!(ids(&layout.categories.last().unwrap().tools), ["loose"]);
}

#[test]
fn tools_sort_by_order_then_name() {
    let cfg = polym_toolcfg::parse(CFG).unwrap();
    let layout = build(&cfg, Platform::Windows);
    assert_eq!(ids(&layout.categories[0].tools), ["one", "two", "alpha", "zeta"]);
}

#[test]
fn platforms_filter_tools_and_drop_empty_categories() {
    let cfg = polym_toolcfg::parse(CFG).unwrap();
    let win = build(&cfg, Platform::Windows);
    assert_eq!(ids(&win.categories[1].tools), ["win"]);

    let linux = build(&cfg, Platform::Linux);
    let a = linux.categories.iter().find(|c| c.id == "a").unwrap();
    assert_eq!(ids(&a.tools), ["linux-only", "win"]);
}

#[test]
fn empty_categories_are_hidden() {
    let src = CFG.replace("category = \"b\"\n", "");
    let cfg = polym_toolcfg::parse(&src).unwrap();
    let layout = build(&cfg, Platform::Windows);
    assert!(layout.categories.iter().all(|c| c.id != "b"));
}

#[test]
fn pinned_keeps_declared_order_and_skips_unknown_or_filtered() {
    let cfg = polym_toolcfg::parse(CFG).unwrap();
    let layout = build(&cfg, Platform::Windows);
    assert_eq!(ids(&layout.pinned), ["zeta", "alpha"]);
}

#[test]
fn card_carries_icon_kind_and_console() {
    let cfg = polym_toolcfg::parse(CFG).unwrap();
    let layout = build(&cfg, Platform::Windows);
    let win = &layout.categories[1].tools[0];
    assert_eq!(win.icon.as_deref(), Some("lucide:wrench"));
    assert_eq!(win.kind, "python");
    assert_eq!(win.description, "Mô tả");
    let one = &layout.categories[0].tools[0];
    assert_eq!((one.kind, one.console), ("bat", true));
}
