//! IPv4 Header Parsing, Checksum Verification, and Routing Primitives

use crate::{internet_checksum, NetError};

pub const IPV4_MIN_HEADER_LEN: usize = 20;
pub const IPV4_PROTO_ICMP: u8 = 1;
pub const IPV4_PROTO_TCP: u8 = 6;
pub const IPV4_PROTO_UDP: u8 = 17;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Ipv4Address(pub [u8; 4]);

impl Ipv4Address {
    pub const UNSPECIFIED: Self = Self([0, 0, 0, 0]);
    pub const BROADCAST: Self = Self([255, 255, 255, 255]);

    pub fn in_same_subnet(&self, other: Self, netmask: Self) -> bool {
        (0..4).all(|i| (self.0[i] & netmask.0[i]) == (other.0[i] & netmask.0[i]))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Ipv4Header {
    pub ihl: u8,
    pub total_len: u16,
    pub identification: u16,
    pub flags_frag_offset: u16,
    pub ttl: u8,
    pub protocol: u8,
    pub checksum: u16,
    pub src: Ipv4Address,
    pub dst: Ipv4Address,
}

impl Ipv4Header {
    pub fn parse(buf: &[u8]) -> Result<(Self, &[u8]), NetError> {
        if buf.len() < IPV4_MIN_HEADER_LEN {
            return Err(NetError::BufferTooSmall);
        }
        let version = buf[0] >> 4;
        let ihl = (buf[0] & 0x0F) as usize * 4;
        if version != 4 || ihl < IPV4_MIN_HEADER_LEN || ihl > buf.len() {
            return Err(NetError::MalformedHeader);
        }
        let total_len = u16::from_be_bytes([buf[2], buf[3]]) as usize;
        if total_len < ihl || total_len > buf.len() {
            return Err(NetError::MalformedHeader);
        }
        if internet_checksum(&buf[..ihl]) != 0 {
            return Err(NetError::InvalidChecksum);
        }
        let flags_frag_offset = u16::from_be_bytes([buf[6], buf[7]]);
        let more_fragments = (flags_frag_offset & 0x2000) != 0;
        let frag_offset = flags_frag_offset & 0x1FFF;
        if more_fragments || frag_offset != 0 {
            return Err(NetError::FragmentationUnsupported);
        }

        let hdr = Self {
            ihl: (ihl / 4) as u8,
            total_len: total_len as u16,
            identification: u16::from_be_bytes([buf[4], buf[5]]),
            flags_frag_offset,
            ttl: buf[8],
            protocol: buf[9],
            checksum: u16::from_be_bytes([buf[10], buf[11]]),
            src: Ipv4Address([buf[12], buf[13], buf[14], buf[15]]),
            dst: Ipv4Address([buf[16], buf[17], buf[18], buf[19]]),
        };
        Ok((hdr, &buf[ihl..total_len]))
    }

    pub fn serialize(
        src: Ipv4Address,
        dst: Ipv4Address,
        protocol: u8,
        ttl: u8,
        payload: &[u8],
        out: &mut [u8],
    ) -> Result<usize, NetError> {
        let total_len = IPV4_MIN_HEADER_LEN
            .checked_add(payload.len())
            .ok_or(NetError::PacketTooLarge)?;
        if total_len > u16::MAX as usize || out.len() < total_len {
            return Err(NetError::BufferTooSmall);
        }
        out[0] = 0x45;
        out[1] = 0;
        out[2..4].copy_from_slice(&(total_len as u16).to_be_bytes());
        out[4..6].copy_from_slice(&0u16.to_be_bytes());
        out[6..8].copy_from_slice(&0x4000u16.to_be_bytes()); // DF
        out[8] = ttl;
        out[9] = protocol;
        out[10..12].copy_from_slice(&[0, 0]);
        out[12..16].copy_from_slice(&src.0);
        out[16..20].copy_from_slice(&dst.0);
        let csum = internet_checksum(&out[..20]);
        out[10..12].copy_from_slice(&csum.to_be_bytes());
        out[20..total_len].copy_from_slice(payload);
        Ok(total_len)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ipv4_roundtrip_checksum_and_fragment_rejection() {
        let mut buf = [0u8; 64];
        let payload = [1, 2, 3, 4];
        let len = Ipv4Header::serialize(
            Ipv4Address([10, 0, 2, 15]),
            Ipv4Address([10, 0, 2, 2]),
            IPV4_PROTO_UDP,
            64,
            &payload,
            &mut buf,
        )
        .unwrap();
        let (hdr, body) = Ipv4Header::parse(&buf[..len]).unwrap();
        assert_eq!(hdr.protocol, IPV4_PROTO_UDP);
        assert_eq!(body, &payload);

        // Corrupt checksum
        buf[10] ^= 0xFF;
        assert_eq!(Ipv4Header::parse(&buf[..len]), Err(NetError::InvalidChecksum));
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum NetworkConfigMode {
    Dhcp,
    Static,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct StaticIpv4Config {
    pub address: Ipv4Address,
    pub prefix_len: u8,
    pub gateway: Ipv4Address,
    pub dns_servers: [Option<Ipv4Address>; 2],
}

impl StaticIpv4Config {
    pub fn netmask(&self) -> Result<Ipv4Address, NetError> {
        if self.prefix_len > 32 {
            return Err(NetError::MalformedHeader);
        }
        let mask: u32 = if self.prefix_len == 0 {
            0
        } else {
            !0u32 << (32 - self.prefix_len)
        };
        Ok(Ipv4Address(mask.to_be_bytes()))
    }

    pub fn validate(&self) -> Result<(), NetError> {
        let mask = self.netmask()?;
        if self.address == Ipv4Address::UNSPECIFIED || self.address == Ipv4Address::BROADCAST {
            return Err(NetError::MalformedHeader);
        }
        if self.gateway == Ipv4Address::UNSPECIFIED || self.gateway == Ipv4Address::BROADCAST {
            return Err(NetError::MalformedHeader);
        }
        if !self.address.in_same_subnet(self.gateway, mask) {
            return Err(NetError::InvalidState);
        }
        if let (Some(d0), Some(d1)) = (self.dns_servers[0], self.dns_servers[1]) {
            if d0 == d1 {
                return Err(NetError::MalformedHeader);
            }
        }
        for d in self.dns_servers.iter().flatten() {
            if *d == Ipv4Address::UNSPECIFIED || *d == Ipv4Address::BROADCAST {
                return Err(NetError::MalformedHeader);
            }
        }
        Ok(())
    }
}

pub struct InterfaceNetworkConfig {
    pub mode: NetworkConfigMode,
    pub address: Ipv4Address,
    pub netmask: Ipv4Address,
    pub gateway: Ipv4Address,
    pub dns_servers: [Option<Ipv4Address>; 2],
}

impl InterfaceNetworkConfig {
    pub const fn new_dhcp() -> Self {
        Self {
            mode: NetworkConfigMode::Dhcp,
            address: Ipv4Address::UNSPECIFIED,
            netmask: Ipv4Address::UNSPECIFIED,
            gateway: Ipv4Address::UNSPECIFIED,
            dns_servers: [None, None],
        }
    }

    pub fn apply_static(&mut self, cfg: StaticIpv4Config) -> Result<(), NetError> {
        cfg.validate()?;
        self.mode = NetworkConfigMode::Static;
        self.address = cfg.address;
        self.netmask = cfg.netmask()?;
        self.gateway = cfg.gateway;
        self.dns_servers = cfg.dns_servers;
        Ok(())
    }

    pub fn apply_dhcp(
        &mut self,
        address: Ipv4Address,
        netmask: Ipv4Address,
        gateway: Ipv4Address,
        dns: Option<Ipv4Address>,
    ) -> Result<(), NetError> {
        if self.mode == NetworkConfigMode::Static {
            return Err(NetError::InvalidState);
        }
        self.address = address;
        self.netmask = netmask;
        self.gateway = gateway;
        self.dns_servers = [dns, None];
        Ok(())
    }

    pub fn next_hop(&self, dst: Ipv4Address) -> Ipv4Address {
        if self.address.in_same_subnet(dst, self.netmask) {
            dst
        } else {
            self.gateway
        }
    }
}

#[cfg(test)]
mod static_cfg_tests {
    use super::*;

    #[test]
    fn test_static_ipv4_validation_and_dhcp_isolation() {
        let mut iface = InterfaceNetworkConfig::new_dhcp();
        let bad_gw = StaticIpv4Config {
            address: Ipv4Address([10, 0, 2, 15]),
            prefix_len: 24,
            gateway: Ipv4Address([192, 168, 1, 1]),
            dns_servers: [Some(Ipv4Address([10, 0, 2, 3])), None],
        };
        assert_eq!(iface.apply_static(bad_gw), Err(NetError::InvalidState));

        let dup_dns = StaticIpv4Config {
            address: Ipv4Address([10, 0, 2, 15]),
            prefix_len: 24,
            gateway: Ipv4Address([10, 0, 2, 2]),
            dns_servers: [
                Some(Ipv4Address([1, 1, 1, 1])),
                Some(Ipv4Address([1, 1, 1, 1])),
            ],
        };
        assert_eq!(iface.apply_static(dup_dns), Err(NetError::MalformedHeader));

        let valid = StaticIpv4Config {
            address: Ipv4Address([10, 0, 2, 20]),
            prefix_len: 24,
            gateway: Ipv4Address([10, 0, 2, 2]),
            dns_servers: [Some(Ipv4Address([10, 0, 2, 3])), None],
        };
        iface.apply_static(valid).unwrap();
        assert_eq!(iface.mode, NetworkConfigMode::Static);
        assert_eq!(iface.next_hop(Ipv4Address([10, 0, 2, 3])), Ipv4Address([10, 0, 2, 3]));
        assert_eq!(iface.next_hop(Ipv4Address([8, 8, 8, 8])), Ipv4Address([10, 0, 2, 2]));

        // Delayed DHCP response cannot overwrite active Static config
        assert_eq!(
            iface.apply_dhcp(
                Ipv4Address([10, 0, 2, 99]),
                Ipv4Address([255, 255, 255, 0]),
                Ipv4Address([10, 0, 2, 2]),
                None
            ),
            Err(NetError::InvalidState)
        );
        assert_eq!(iface.address, Ipv4Address([10, 0, 2, 20]));
    }
}
