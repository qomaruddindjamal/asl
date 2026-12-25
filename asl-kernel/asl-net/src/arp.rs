//! ARP (Address Resolution Protocol) & Bounded ARP Cache

use crate::{MacAddress, NetError};

pub const ARP_PACKET_LEN: usize = 28;
pub const ARP_OP_REQUEST: u16 = 1;
pub const ARP_OP_REPLY: u16 = 2;
pub const ARP_CACHE_CAPACITY: usize = 16;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ArpPacket {
    pub operation: u16,
    pub sender_mac: MacAddress,
    pub sender_ip: [u8; 4],
    pub target_mac: MacAddress,
    pub target_ip: [u8; 4],
}

impl ArpPacket {
    pub fn parse(buf: &[u8]) -> Result<Self, NetError> {
        if buf.len() < ARP_PACKET_LEN {
            return Err(NetError::BufferTooSmall);
        }
        let htype = u16::from_be_bytes([buf[0], buf[1]]);
        let ptype = u16::from_be_bytes([buf[2], buf[3]]);
        let hlen = buf[4];
        let plen = buf[5];
        if htype != 1 || ptype != 0x0800 || hlen != 6 || plen != 4 {
            return Err(NetError::UnsupportedProtocol);
        }
        let operation = u16::from_be_bytes([buf[6], buf[7]]);
        if operation != ARP_OP_REQUEST && operation != ARP_OP_REPLY {
            return Err(NetError::MalformedHeader);
        }
        let mut sender_mac = [0u8; 6];
        let mut sender_ip = [0u8; 4];
        let mut target_mac = [0u8; 6];
        let mut target_ip = [0u8; 4];
        sender_mac.copy_from_slice(&buf[8..14]);
        sender_ip.copy_from_slice(&buf[14..18]);
        target_mac.copy_from_slice(&buf[18..24]);
        target_ip.copy_from_slice(&buf[24..28]);
        Ok(Self {
            operation,
            sender_mac: MacAddress(sender_mac),
            sender_ip,
            target_mac: MacAddress(target_mac),
            target_ip,
        })
    }

    pub fn serialize(&self, out: &mut [u8]) -> Result<usize, NetError> {
        if out.len() < ARP_PACKET_LEN {
            return Err(NetError::BufferTooSmall);
        }
        out[0..2].copy_from_slice(&1u16.to_be_bytes());
        out[2..4].copy_from_slice(&0x0800u16.to_be_bytes());
        out[4] = 6;
        out[5] = 4;
        out[6..8].copy_from_slice(&self.operation.to_be_bytes());
        out[8..14].copy_from_slice(&self.sender_mac.0);
        out[14..18].copy_from_slice(&self.sender_ip);
        out[18..24].copy_from_slice(&self.target_mac.0);
        out[24..28].copy_from_slice(&self.target_ip);
        Ok(ARP_PACKET_LEN)
    }
}

#[derive(Copy, Clone)]
struct ArpEntry {
    valid: bool,
    ip: [u8; 4],
    mac: MacAddress,
    expires_at_tick: u64,
}

impl ArpEntry {
    const fn empty() -> Self {
        Self {
            valid: false,
            ip: [0; 4],
            mac: MacAddress::ZERO,
            expires_at_tick: 0,
        }
    }
}

/// Bounded ARP Cache with tick-based TTL expiry.
pub struct ArpCache {
    entries: [ArpEntry; ARP_CACHE_CAPACITY],
}

impl ArpCache {
    pub const fn new() -> Self {
        Self {
            entries: [ArpEntry::empty(); ARP_CACHE_CAPACITY],
        }
    }

    pub fn insert(&mut self, ip: [u8; 4], mac: MacAddress, now_tick: u64, ttl_ticks: u64) -> Result<(), NetError> {
        let expires = now_tick.saturating_add(ttl_ticks);
        for entry in &mut self.entries {
            if entry.valid && entry.ip == ip {
                entry.mac = mac;
                entry.expires_at_tick = expires;
                return Ok(());
            }
        }
        for entry in &mut self.entries {
            if !entry.valid || entry.expires_at_tick <= now_tick {
                entry.valid = true;
                entry.ip = ip;
                entry.mac = mac;
                entry.expires_at_tick = expires;
                return Ok(());
            }
        }
        Err(NetError::CacheFull)
    }

    pub fn lookup(&self, ip: [u8; 4], now_tick: u64) -> Option<MacAddress> {
        for entry in &self.entries {
            if entry.valid && entry.ip == ip && entry.expires_at_tick > now_tick {
                return Some(entry.mac);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_arp_roundtrip_and_cache_expiry() {
        let pkt = ArpPacket {
            operation: ARP_OP_REQUEST,
            sender_mac: MacAddress([1, 2, 3, 4, 5, 6]),
            sender_ip: [10, 0, 2, 15],
            target_mac: MacAddress::ZERO,
            target_ip: [10, 0, 2, 2],
        };
        let mut buf = [0u8; 28];
        assert_eq!(pkt.serialize(&mut buf).unwrap(), 28);
        assert_eq!(ArpPacket::parse(&buf).unwrap(), pkt);

        let mut cache = ArpCache::new();
        cache.insert([10, 0, 2, 2], MacAddress([0xAA; 6]), 100, 50).unwrap();
        assert_eq!(cache.lookup([10, 0, 2, 2], 120), Some(MacAddress([0xAA; 6])));
        assert_eq!(cache.lookup([10, 0, 2, 2], 150), None);
    }
}
