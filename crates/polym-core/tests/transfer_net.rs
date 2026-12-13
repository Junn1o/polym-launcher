use std::net::IpAddr;

use polym_core::transfer::net::{Cidr, NETBIRD_RANGE};

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

#[test]
fn parses_ranges() {
    assert_eq!(Cidr::parse("100.64.0.0/10").unwrap(), NETBIRD_RANGE);
    assert!(Cidr::parse("100.64.0.0").is_none());
    assert!(Cidr::parse("100.64.0.0/33").is_none());
    assert!(Cidr::parse("x/10").is_none());
    assert!(Cidr::parse("127.0.0.0/8").is_some());
}

#[test]
fn checks_membership() {
    assert!(NETBIRD_RANGE.contains(ip("100.89.0.35")));
    assert!(NETBIRD_RANGE.contains(ip("100.64.0.0")));
    assert!(NETBIRD_RANGE.contains(ip("100.127.255.255")));
    assert!(!NETBIRD_RANGE.contains(ip("100.128.0.0")));
    assert!(!NETBIRD_RANGE.contains(ip("100.63.255.255")));
    assert!(!NETBIRD_RANGE.contains(ip("192.168.1.10")));
    assert!(!NETBIRD_RANGE.contains(ip("::1")));
    assert!(!NETBIRD_RANGE.contains(ip("::ffff:100.89.0.35")));
    assert!(Cidr::parse("0.0.0.0/0").unwrap().contains(ip("8.8.8.8")));
}
