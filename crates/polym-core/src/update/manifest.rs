use semver::Version;
use serde_json::{Map, Value, json};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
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
    Version::parse(s.strip_prefix('v').unwrap_or(s)).ok()
}

// Same rule as gateway/src/private/release.rs::valid_file_name: the gateway serves only plain names.
fn valid_file_name(name: &str) -> bool {
    !name.is_empty() && name != "." && !name.contains(['/', '\\', ':', '\0']) && !name.contains("..")
}

fn package_url(s: &str) -> Option<(Url, String)> {
    let url = Url::parse(s).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let name = url.path_segments()?.next_back()?.to_string();
    valid_file_name(&name).then_some((url, name))
}

fn version_field(o: &Map<String, Value>, key: &'static str) -> Result<Version, ManifestError> {
    o.get(key).and_then(Value::as_str).and_then(parse_version).ok_or(ManifestError::Field(key))
}

fn windows_package(platforms: &Map<String, Value>) -> Result<Option<Package>, ManifestError> {
    let Some(entry) = platforms.get(WINDOWS_KEY) else { return Ok(None) };
    let bad = ManifestError::Field("platforms");
    let url = entry.get("url").and_then(Value::as_str).ok_or(bad.clone())?;
    let signature =
        entry.get("signature").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).ok_or(bad.clone())?;
    let (url, file_name) = package_url(url).ok_or(bad)?;
    Ok(Some(Package { url, signature: signature.to_string(), file_name }))
}

fn fedora_package(o: &Map<String, Value>) -> Result<Option<Url>, ManifestError> {
    match o.get("fedora") {
        None | Some(Value::Null) => Ok(None),
        Some(f) => {
            let url = f.get("url").and_then(Value::as_str).and_then(package_url);
            url.map(|(u, _)| Some(u)).ok_or(ManifestError::Field("fedora"))
        }
    }
}

pub fn parse(bytes: &[u8]) -> Result<Manifest, ManifestError> {
    let v: Value = serde_json::from_slice(bytes).map_err(|_| ManifestError::Json)?;
    let o = v.as_object().ok_or(ManifestError::Json)?;
    let version = version_field(o, "version")?;
    let min_supported = version_field(o, "min_supported")?;
    let platforms = o.get("platforms").and_then(Value::as_object).ok_or(ManifestError::Field("platforms"))?;
    let windows = windows_package(platforms)?;
    let fedora = fedora_package(o)?;
    let notes = o.get("notes").and_then(Value::as_str).unwrap_or_default().to_string();
    let pub_date = o.get("pub_date").and_then(Value::as_str).map(str::to_string);
    Ok(Manifest { version, min_supported, notes, pub_date, windows, fedora })
}

pub fn build(
    version: &str,
    min_supported: &str,
    notes: &str,
    windows: Option<(Url, String)>,
    fedora: Option<Url>,
) -> Result<String, ManifestError> {
    let mut platforms = Map::new();
    if let Some((url, signature)) = windows {
        platforms.insert(WINDOWS_KEY.into(), json!({ "url": url.as_str(), "signature": signature }));
    }
    let pub_date =
        OffsetDateTime::now_utc().format(&Rfc3339).map_err(|_| ManifestError::Field("pub_date"))?;
    let mut m = json!({
        "version": version,
        "min_supported": min_supported,
        "notes": notes,
        "pub_date": pub_date,
        "platforms": platforms,
    });
    if let Some(url) = fedora {
        m["fedora"] = json!({ "url": url.as_str() });
    }
    let text = serde_json::to_string_pretty(&m).map_err(|_| ManifestError::Json)?;
    parse(text.as_bytes())?;
    Ok(text)
}

pub fn decide(current: &Version, m: &Manifest, target: Target) -> Decision {
    if m.version <= *current {
        if *current < m.min_supported {
            tracing::warn!(current = %current, version = %m.version, min = %m.min_supported,
                "phiên bản tối thiểu cao hơn bản mới nhất; không hạ phiên bản");
        }
        return Decision::UpToDate;
    }
    let offer = match target {
        Target::Windows => m.windows.clone().map(Offer::Windows),
        Target::Fedora => m.fedora.clone().map(Offer::Fedora),
    };
    let Some(offer) = offer else { return Decision::NoPackage };
    let available = Available { version: m.version.clone(), notes: m.notes.clone(), offer };
    if *current < m.min_supported {
        if m.min_supported > m.version {
            tracing::warn!(version = %m.version, min = %m.min_supported, "phiên bản tối thiểu cao hơn bản mới nhất");
        }
        Decision::Required(available)
    } else {
        Decision::Optional(available)
    }
}
