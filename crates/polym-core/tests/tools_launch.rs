mod support;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use polym_core::error::LauncherError;
use polym_core::tools::launch::{Context, check, plan};
use polym_core::tools::{Output, ToolKind};
use support::FakeToolFs;

const CFG: &str = r##"schema = 1

[runtimes]
"python-3.12" = "_runtime/python-3.12/python.exe"

[[tool]]
id = "resize"
name = "Resize"
kind = "python"
runtime = "python-3.12"
entry = "resize/1.5.0/main.py"
args = ["--gui", "a b"]

[[tool]]
id = "live"
name = "Live"
kind = "python"
runtime = "python-3.12"
entry = "live/main.py"
console = true

[[tool]]
id = "app"
name = "App"
kind = "exe"
entry = "app/2.0/app.exe"
args = ["-x"]

[[tool]]
id = "cleanup"
name = "Cleanup"
kind = "bat"
entry = "cleanup/run.bat"
console = true

[[tool]]
id = "root"
name = "Root"
kind = "exe"
entry = "root.exe"
"##;

fn ctx(tool_letter: char) -> Context<'static> {
    Context {
        tool_letter,
        share_letter: 'P',
        email: Some("an@congty.vn"),
        run_dir: Path::new("/runs"),
        run_id: 7,
    }
}

fn spec_for(id: &str, c: &Context) -> polym_core::tools::LaunchSpec {
    let cfg = polym_toolcfg::parse(CFG).unwrap();
    let tool = cfg.tools.iter().find(|t| t.id == id).unwrap();
    plan(tool, &cfg.runtimes, c).unwrap()
}

fn env<'a>(spec: &'a polym_core::tools::LaunchSpec, key: &str) -> Option<&'a str> {
    spec.env.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str())
}

fn os(v: &[&str]) -> Vec<OsString> {
    v.iter().map(OsString::from).collect()
}

#[test]
fn python_runs_the_drive_runtime_with_no_bytecode_and_no_user_site() {
    let s = spec_for("resize", &ctx('T'));
    assert_eq!(s.program, PathBuf::from(r"T:\_runtime\python-3.12\python.exe"));
    assert_eq!(s.args, os(&["-B", r"T:\resize\1.5.0\main.py", "--gui", "a b"]));
    assert_eq!(s.cwd, PathBuf::from(r"T:\resize\1.5.0"));
    assert_eq!(env(&s, "PYTHONDONTWRITEBYTECODE"), Some("1"));
    assert_eq!(env(&s, "PYTHONNOUSERSITE"), Some("1"));
    assert_eq!(env(&s, "PYTHONIOENCODING"), Some("utf-8"));
    assert_eq!(env(&s, "PYTHONUNBUFFERED"), None, "chỉ bật khi có log");
    assert!(s.hidden);
    assert_eq!(s.output, Output::StderrFile(PathBuf::from("/runs").join("7.err")));
}

#[test]
fn console_python_is_unbuffered_and_piped() {
    let s = spec_for("live", &ctx('T'));
    assert_eq!(env(&s, "PYTHONUNBUFFERED"), Some("1"));
    assert_eq!(s.output, Output::Piped);
    assert!(!s.hidden);
}

#[test]
fn exe_runs_directly_in_its_folder() {
    let s = spec_for("app", &ctx('T'));
    assert_eq!(s.program, PathBuf::from(r"T:\app\2.0\app.exe"));
    assert_eq!(s.args, os(&["-x"]));
    assert_eq!(s.cwd, PathBuf::from(r"T:\app\2.0"));
    assert_eq!(env(&s, "PYTHONDONTWRITEBYTECODE"), None);
}

#[test]
fn bat_is_the_program_itself_with_a_letter_cwd() {
    let s = spec_for("cleanup", &ctx('T'));
    assert_eq!(s.program, PathBuf::from(r"T:\cleanup\run.bat"));
    assert!(s.args.is_empty());
    assert_eq!(s.cwd, PathBuf::from(r"T:\cleanup"));
    assert!(!s.cwd.to_string_lossy().starts_with(r"\\"));
}

#[test]
fn entry_at_the_drive_root_runs_in_the_root() {
    let s = spec_for("root", &ctx('T'));
    assert_eq!(s.cwd, PathBuf::from(r"T:\"));
}

#[test]
fn every_tool_gets_share_and_user() {
    let s = spec_for("app", &ctx('T'));
    assert_eq!(env(&s, "POLYM_SHARE"), Some(r"P:\"));
    assert_eq!(env(&s, "POLYM_USER"), Some("an@congty.vn"));
    let c = Context { email: None, ..ctx('T') };
    assert_eq!(env(&spec_for("app", &c), "POLYM_USER"), Some(""));
}

#[test]
fn paths_follow_the_tool_letter() {
    let s = spec_for("resize", &ctx('U'));
    assert_eq!(s.program, PathBuf::from(r"U:\_runtime\python-3.12\python.exe"));
    assert_eq!(s.cwd, PathBuf::from(r"U:\resize\1.5.0"));
}

#[test]
fn check_reports_missing_runtime_then_missing_entry() {
    let s = spec_for("resize", &ctx('T'));
    let fs = FakeToolFs::default();
    assert_eq!(check(ToolKind::Python, &s, &fs), Err(LauncherError::ToolRuntimeMissing));
    fs.add(r"T:\_runtime\python-3.12\python.exe");
    assert_eq!(check(ToolKind::Python, &s, &fs), Err(LauncherError::ToolEntryMissing));
    fs.add(r"T:\resize\1.5.0\main.py");
    assert_eq!(check(ToolKind::Python, &s, &fs), Ok(()));

    let s = spec_for("app", &ctx('T'));
    assert_eq!(check(ToolKind::Exe, &s, &fs), Err(LauncherError::ToolEntryMissing));
}
