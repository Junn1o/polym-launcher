use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, FromRequestParts};
use axum::http::HeaderMap;
use axum::http::request::Parts;

use crate::error::ApiError;
use crate::identity::Caller;
use crate::state::AppState;

fn socket_ip(parts: &Parts) -> Result<IpAddr, ApiError> {
    parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip())
        .ok_or_else(ApiError::internal)
}

// Research R15: Traefik appends the real client address as the last X-Forwarded-For entry;
// earlier entries come from the client and are ignored.
pub fn client_ip(socket: IpAddr, trusted_proxy: IpAddr, headers: &HeaderMap) -> IpAddr {
    if socket != trusted_proxy {
        return socket;
    }
    headers
        .get_all("x-forwarded-for")
        .iter()
        .next_back()
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.rsplit(',').next())
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(socket)
}

pub struct OnboardClientIp(pub IpAddr);

impl FromRequestParts<AppState> for OnboardClientIp {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let socket = socket_ip(parts)?;
        Ok(Self(client_ip(socket, state.config.trusted_proxy, &parts.headers)))
    }
}

impl FromRequestParts<AppState> for Caller {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let ip = socket_ip(parts)?;
        state.identity.resolve(ip).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(values: &[&str]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for v in values {
            h.append("x-forwarded-for", v.parse().unwrap());
        }
        h
    }

    const PROXY: [u8; 4] = [172, 30, 0, 10];

    #[test]
    fn trusted_proxy_uses_last_entry() {
        let ip = client_ip(PROXY.into(), PROXY.into(), &headers(&["6.6.6.6, 1.2.3.4"]));
        assert_eq!(ip, IpAddr::from([1, 2, 3, 4]));
    }

    #[test]
    fn spoofed_header_from_other_peer_ignored() {
        let socket = IpAddr::from([172, 30, 0, 99]);
        assert_eq!(client_ip(socket, PROXY.into(), &headers(&["1.2.3.4"])), socket);
    }

    #[test]
    fn missing_or_garbage_header_falls_back_to_socket() {
        assert_eq!(client_ip(PROXY.into(), PROXY.into(), &HeaderMap::new()), IpAddr::from(PROXY));
        assert_eq!(client_ip(PROXY.into(), PROXY.into(), &headers(&["nope"])), IpAddr::from(PROXY));
    }
}
