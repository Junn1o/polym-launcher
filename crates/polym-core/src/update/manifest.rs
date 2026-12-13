use semver::Version;
use url::Url;

pub const WINDOWS_KEY: &str = "windows-x86_64";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Package {
    pub url: Url,
    pub signature: String,
    pub file_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub version: Version,
    pub min_supported: Version,
    pub notes: String,
    pub pub_date: Option<String>,
    pub windows: Option<Package>,
    pub fedora: Option<Url>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    #[error("manifest không phải JSON hợp lệ")]
    Json,
    #[error("manifest thiếu hoặc sai trường {0}")]
    Field(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Windows,
    Fedora,
}

impl Target {
    pub fn current() -> Self {
        if cfg!(windows) { Self::Windows } else { Self::Fedora }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Offer {
    Windows(Package),
    Fedora(Url),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Available {
    pub version: Version,
    pub notes: String,
    pub offer: Offer,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    UpToDate,
    Optional(Available),
    Required(Available),
    NoPackage,
}

pub fn parse_version(s: &str) -> Option<Version> {
    todo!("{s}")
}

pub fn parse(bytes: &[u8]) -> Result<Manifest, ManifestError> {
    todo!("{}", bytes.len())
}

pub fn build(
    version: &str,
    min_supported: &str,
    notes: &str,
    windows: Option<(Url, String)>,
    fedora: Option<Url>,
) -> Result<String, ManifestError> {
    todo!("{version}{min_supported}{notes}{windows:?}{fedora:?}")
}

pub fn decide(current: &Version, m: &Manifest, target: Target) -> Decision {
    todo!("{current}{m:?}{target:?}")
}
