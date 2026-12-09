use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use polym_toolcfg::{Tool, ToolKind};

use crate::error::LauncherError;
use crate::tools::ToolFs;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Output {
    // console = true: stdout and stderr piped into the log tab.
    Piped,
    // console = false: stdout dropped, stderr kept in a file for the error details.
    StderrFile(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub output: Output,
    pub hidden: bool,
}

pub struct Context<'a> {
    pub tool_letter: char,
    pub share_letter: char,
    pub email: Option<&'a str>,
    pub run_dir: &'a Path,
    pub run_id: u64,
}

// A path on the tool drive letter, never UNC: bat files and some tools break on `\\server\...` (design 3.8).
fn on_drive(letter: char, rel: &str) -> String {
    format!("{letter}:\\{}", rel.replace('/', "\\"))
}

fn folder_of(path: &str) -> String {
    let (dir, _) = path.rsplit_once('\\').expect("path has a drive prefix");
    if dir.ends_with(':') { format!("{dir}\\") } else { dir.to_string() }
}

// research.md R5. `.bat` is spawned as the program: Rust std runs it through cmd.exe and escapes the arguments.
pub fn plan(
    tool: &Tool,
    runtimes: &BTreeMap<String, String>,
    c: &Context,
) -> Result<LaunchSpec, LauncherError> {
    let entry = on_drive(c.tool_letter, &tool.entry);
    let user_args = tool.args.iter().map(Into::into);
    let mut env = vec![
        ("POLYM_SHARE".to_string(), format!("{}:\\", c.share_letter)),
        ("POLYM_USER".to_string(), c.email.unwrap_or_default().to_string()),
    ];
    let (program, args) = match tool.kind {
        ToolKind::Python => {
            let rt = tool
                .runtime
                .as_ref()
                .and_then(|r| runtimes.get(r))
                .ok_or(LauncherError::ToolRuntimeMissing)?;
            env.extend([
                ("PYTHONDONTWRITEBYTECODE".to_string(), "1".to_string()),
                ("PYTHONNOUSERSITE".to_string(), "1".to_string()),
                ("PYTHONIOENCODING".to_string(), "utf-8".to_string()),
            ]);
            if tool.console {
                env.push(("PYTHONUNBUFFERED".to_string(), "1".to_string()));
            }
            let args = ["-B".into(), entry.clone().into()].into_iter().chain(user_args).collect();
            (on_drive(c.tool_letter, rt), args)
        }
        ToolKind::Exe | ToolKind::Bat => (entry.clone(), user_args.collect()),
    };
    let output = if tool.console {
        Output::Piped
    } else {
        Output::StderrFile(c.run_dir.join(format!("{}.err", c.run_id)))
    };
    Ok(LaunchSpec {
        program: program.into(),
        args,
        cwd: folder_of(&entry).into(),
        env,
        output,
        hidden: !tool.console,
    })
}

pub fn check(kind: ToolKind, spec: &LaunchSpec, fs: &dyn ToolFs) -> Result<(), LauncherError> {
    let entry = match kind {
        ToolKind::Python => {
            if !fs.exists(&spec.program) {
                return Err(LauncherError::ToolRuntimeMissing);
            }
            Path::new(spec.args.get(1).ok_or(LauncherError::ToolEntryMissing)?)
        }
        ToolKind::Exe | ToolKind::Bat => spec.program.as_path(),
    };
    if fs.exists(entry) { Ok(()) } else { Err(LauncherError::ToolEntryMissing) }
}
