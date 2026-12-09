use std::io;
use std::path::{Path, PathBuf};

use polym_core::tools::{LaunchSpec, ProcessOs, Running, ToolCache, ToolFs};

pub struct WinToolFs;

impl ToolFs for WinToolFs {
    fn read_config(&self, path: &Path) -> io::Result<String> {
        std::fs::read_to_string(path)
    }

    fn exists(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn read_icon(&self, path: &Path, max: u64) -> io::Result<Vec<u8>> {
        if std::fs::metadata(path)?.len() > max {
            return Err(io::ErrorKind::InvalidData.into());
        }
        std::fs::read(path)
    }
}

// research.md R3: the last valid launcher.toml, kept verbatim.
pub struct FileCache {
    pub path: PathBuf,
}

impl ToolCache for FileCache {
    fn load(&self) -> Option<String> {
        std::fs::read_to_string(&self.path).ok()
    }

    fn store(&self, text: &str) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("toml.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &self.path)
    }
}

pub struct WinProcessOs;

impl ProcessOs for WinProcessOs {
    fn spawn(&self, _spec: &LaunchSpec) -> Result<Box<dyn Running>, u32> {
        Err(50)
    }
}
