use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

use anyhow::Context;
use serde::Deserialize;

pub const DEFAULT_PATH: &str = "/etc/polym/gateway.toml";

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub domain: String,
    pub netbird_api: String,
    pub pat_file: PathBuf,
    pub smb_password_file: PathBuf,
    pub smb_user: String,
    pub onboard_listen: SocketAddr,
    pub trusted_proxy: IpAddr,
    pub private_listen: SocketAddr,
    pub server_wt0_ip: IpAddr,
    pub netbird_container: String,
    pub release_dir: PathBuf,
    pub tool_config: PathBuf,
    pub db_path: PathBuf,
    pub netbird_range: String,
}

impl Config {
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let src =
            std::fs::read_to_string(path).with_context(|| format!("không đọc được {}", path.display()))?;
        Self::parse(&src).with_context(|| format!("cấu hình {} không hợp lệ", path.display()))
    }

    pub fn parse(src: &str) -> anyhow::Result<Self> {
        Ok(toml::from_str(src)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../server/templates/gateway.toml.example");

    #[test]
    fn example_parses() {
        let c = Config::parse(EXAMPLE).unwrap();
        assert_eq!(c.trusted_proxy.to_string(), "172.30.0.10");
        assert_eq!(c.private_listen.port(), 7000);
    }

    #[test]
    fn missing_key_is_named() {
        let src = EXAMPLE.replace("trusted_proxy", "# trusted_proxy");
        let err = format!("{:#}", Config::parse(&src).unwrap_err());
        assert!(err.contains("trusted_proxy"), "{err}");
    }
}
