pub const DEFAULT_DOMAIN: &str = "vpn.junnio.online";

pub fn domain() -> &'static str {
    option_env!("POLYM_DOMAIN").unwrap_or(DEFAULT_DOMAIN)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    pub domain: String,
    pub api_base: String,
    pub onboard_base: String,
}

impl Site {
    pub fn new(domain: &str) -> Self {
        Self::with_bases(domain, &format!("https://{domain}"), &format!("https://{domain}/polym/onboard"))
    }

    pub fn with_bases(domain: &str, api_base: &str, onboard_base: &str) -> Self {
        Self {
            domain: domain.to_ascii_lowercase(),
            api_base: api_base.trim_end_matches('/').to_string(),
            onboard_base: onboard_base.trim_end_matches('/').to_string(),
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
