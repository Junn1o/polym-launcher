use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::TcpListener;

pub const VPN_INTERFACE: &str = "wt0";
const VPN_CHECK_INTERVAL: Duration = Duration::from_secs(60);

// IP_FREEBIND lets the listener bind before wt0 / the docker bridge has its address (research R1).
pub fn bind(addr: SocketAddr) -> std::io::Result<TcpListener> {
    let socket = Socket::new(Domain::for_address(addr), Type::STREAM, Some(Protocol::TCP))?;
    socket.set_reuse_address(true)?;
    #[cfg(target_os = "linux")]
    {
        if addr.is_ipv4() {
            socket.set_freebind_v4(true)?;
        } else {
            socket.set_freebind_v6(true)?;
        }
    }
    socket.set_nonblocking(true)?;
    socket.bind(&addr.into())?;
    socket.listen(1024)?;
    TcpListener::from_std(socket.into())
}

pub fn interface_ipv4(name: &str) -> Option<Ipv4Addr> {
    if_addrs::get_if_addrs().ok()?.into_iter().find_map(|i| match i.ip() {
        IpAddr::V4(v4) if i.name == name => Some(v4),
        _ => None,
    })
}

pub fn vpn_ip_matches(expected: IpAddr, actual: Option<Ipv4Addr>) -> bool {
    actual.map(IpAddr::V4) == Some(expected)
}

pub fn spawn_vpn_ip_monitor(expected: IpAddr, mismatch: Arc<AtomicBool>) {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(VPN_CHECK_INTERVAL);
        loop {
            tick.tick().await;
            let actual = interface_ipv4(VPN_INTERFACE);
            let bad = !vpn_ip_matches(expected, actual);
            if bad {
                tracing::warn!(
                    expected = %expected,
                    actual = actual.map(|a| a.to_string()).unwrap_or_else(|| "none".into()),
                    "IP của wt0 khác cấu hình; chạy lại server/install.sh để cập nhật"
                );
            }
            mismatch.store(bad, Ordering::Relaxed);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vpn_ip_comparison() {
        let exp: IpAddr = "100.89.253.110".parse().unwrap();
        assert!(vpn_ip_matches(exp, Some("100.89.253.110".parse().unwrap())));
        assert!(!vpn_ip_matches(exp, Some("100.89.253.111".parse().unwrap())));
        assert!(!vpn_ip_matches(exp, None));
    }

    #[tokio::test]
    async fn binds_loopback() {
        let l = bind("127.0.0.1:0".parse().unwrap()).unwrap();
        assert!(l.local_addr().unwrap().port() > 0);
    }
}
