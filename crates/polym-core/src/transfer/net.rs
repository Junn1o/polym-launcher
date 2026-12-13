use std::net::{IpAddr, Ipv4Addr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cidr {
    base: u32,
    mask: u32,
}

// The CGNAT range NetBird hands peer addresses out of (research R2).
pub const NETBIRD_RANGE: Cidr = Cidr { base: 0x6440_0000, mask: 0xffc0_0000 };

impl Cidr {
    pub fn parse(s: &str) -> Option<Self> {
        let (ip, bits) = s.split_once('/')?;
        let ip: Ipv4Addr = ip.parse().ok()?;
        let bits: u32 = bits.parse().ok()?;
        if bits > 32 {
            return None;
        }
        let mask = if bits == 0 { 0 } else { u32::MAX << (32 - bits) };
        Some(Self { base: u32::from(ip) & mask, mask })
    }

    // IPv6 sources, mapped IPv4 included, are never in range: the listener only binds an IPv4 NetBird address.
    pub fn contains(&self, ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(v4) => u32::from(v4) & self.mask == self.base,
            IpAddr::V6(_) => false,
        }
    }
}
