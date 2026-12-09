use std::ffi::OsString;
use std::path::PathBuf;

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
