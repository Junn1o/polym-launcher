pub const DEFAULT_DOMAIN: &str = "vpn.junnio.online";
// shortcut: the server's NetBird IP is fixed at build time, so a new server IP needs a rebuild;
// look the server peer up in `netbird status --json` when that happens.
pub const DEFAULT_PRIVATE_BASE: &str = "http://100.89.253.110:7000";

pub fn domain() -> &'static str {
    option_env!("POLYM_DOMAIN").unwrap_or(DEFAULT_DOMAIN)
}

pub fn private_base() -> &'static str {
    option_env!("POLYM_PRIVATE_BASE").unwrap_or(DEFAULT_PRIVATE_BASE)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub domain: String,
    pub api_base: String,
    pub onboard_base: String,
    pub private_base: String,
}

impl Site {
    pub fn new(domain: &str) -> Self {
        Self::with_bases(
            domain,
            &format!("https://{domain}"),
            &format!("https://{domain}/polym/onboard"),
            private_base(),
        )
    }

    pub fn with_bases(domain: &str, api_base: &str, onboard_base: &str, private_base: &str) -> Self {
        Self {
            domain: domain.to_ascii_lowercase(),
            api_base: api_base.trim_end_matches('/').to_string(),
            onboard_base: onboard_base.trim_end_matches('/').to_string(),
            private_base: private_base.trim_end_matches('/').to_string(),
        }
    }

    pub fn management_url(&self) -> String {
        format!("https://{}:443", self.domain)
    }
}

impl Default for Site {
    fn default() -> Self {
        Self::new(domain())
    }
}
