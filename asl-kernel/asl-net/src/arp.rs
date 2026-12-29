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


// ---------------------------------------------------------------------------
// Phase 2.9.9 Stage B: ARP Request Frame Builder & Bounded PendingArpTable
// ---------------------------------------------------------------------------

pub const ARP_RETRY_INTERVAL_TICKS: u64 = 1_000;
pub const ARP_MAX_ATTEMPTS: u8 = 3;
pub const ARP_RESOLUTION_TIMEOUT_TICKS: u64 = 5_000;

/// Builds a 42-byte Ethernet broadcast ARP request frame.
/// Rejects zeroed MAC/IP or broadcast target IP.
pub fn build_arp_request_frame(
    src_mac: [u8; 6],
    src_ip: [u8; 4],
    target_ip: [u8; 4],
    out: &mut [u8; 42],
) -> bool {
    if src_mac == [0u8; 6]
        || src_ip == [0u8; 4]
        || target_ip == [0u8; 4]
        || target_ip == [255u8; 4]
    {
        return false;
    }
    out[0..6].copy_from_slice(&[0xFF; 6]);
    out[6..12].copy_from_slice(&src_mac);
    out[12..14].copy_from_slice(&[0x08, 0x06]);
    out[14..16].copy_from_slice(&1u16.to_be_bytes());
    out[16..18].copy_from_slice(&0x0800u16.to_be_bytes());
    out[18] = 6;
    out[19] = 4;
    out[20..22].copy_from_slice(&ARP_OP_REQUEST.to_be_bytes());
    out[22..28].copy_from_slice(&src_mac);
    out[28..32].copy_from_slice(&src_ip);
    out[32..38].copy_from_slice(&[0u8; 6]);
    out[38..42].copy_from_slice(&target_ip);
    true
}

#[derive(Debug, Clone, Copy)]
struct PendingArpEntry {
    active: bool,
    iface_id: u8,
    next_hop_ip: [u8; 4],
    first_tick: u64,
    last_tx_tick: u64,
    attempts: u8,
}

impl PendingArpEntry {
    const fn empty() -> Self {
        Self {
            active: false,
            iface_id: 0,
            next_hop_ip: [0u8; 4],
            first_tick: 0,
            last_tx_tick: 0,
            attempts: 0,
        }
    }
}

/// Fixed-capacity pending ARP resolution table with duplicate suppression,
/// bounded retry interval, max attempts, and wraparound-safe timeout.
pub struct PendingArpTable<const N: usize> {
    entries: [PendingArpEntry; N],
}

impl<const N: usize> PendingArpTable<N> {
    pub const fn new() -> Self {
        Self {
            entries: [PendingArpEntry::empty(); N],
        }
    }

    pub fn expire(&mut self, now_tick: u64) {
        for e in self.entries.iter_mut() {
            if e.active
                && now_tick.wrapping_sub(e.first_tick) >= ARP_RESOLUTION_TIMEOUT_TICKS
            {
                e.active = false;
            }
        }
    }

    /// Returns `true` if an ARP request should be transmitted now for `(iface_id, next_hop_ip)`.
    pub fn should_send_request(&mut self, iface_id: u8, next_hop_ip: [u8; 4], now_tick: u64) -> bool {
        self.expire(now_tick);
        for e in self.entries.iter() {
            if e.active && e.iface_id == iface_id && e.next_hop_ip == next_hop_ip {
                if e.attempts >= ARP_MAX_ATTEMPTS {
                    return false;
                }
                return e.attempts == 0
                    || now_tick.wrapping_sub(e.last_tx_tick) >= ARP_RETRY_INTERVAL_TICKS;
            }
        }
        self.entries.iter().any(|e| !e.active)
    }

    /// Records a successful ARP request TX submission.
    pub fn record_tx_success(&mut self, iface_id: u8, next_hop_ip: [u8; 4], now_tick: u64) {
        for e in self.entries.iter_mut() {
            if e.active && e.iface_id == iface_id && e.next_hop_ip == next_hop_ip {
                e.last_tx_tick = now_tick;
                e.attempts = e.attempts.saturating_add(1);
                return;
            }
        }
        for e in self.entries.iter_mut() {
            if !e.active {
                e.active = true;
                e.iface_id = iface_id;
                e.next_hop_ip = next_hop_ip;
                e.first_tick = now_tick;
                e.last_tx_tick = now_tick;
                e.attempts = 1;
                return;
            }
        }
    }

    /// Retires a pending resolution when a valid ARP reply/packet is learned.
    pub fn mark_resolved(&mut self, iface_id: u8, ip: [u8; 4]) {
        for e in self.entries.iter_mut() {
            if e.active && e.iface_id == iface_id && e.next_hop_ip == ip {
                e.active = false;
            }
        }
    }
}

#[cfg(test)]
mod pending_arp_tests {
    use super::*;

    #[test]
    fn test_build_arp_request_frame_validation() {
        let mut frame = [0u8; 42];
        assert!(!build_arp_request_frame([0; 6], [10, 0, 2, 15], [10, 0, 2, 2], &mut frame));
        assert!(!build_arp_request_frame([0x52; 6], [0; 4], [10, 0, 2, 2], &mut frame));
        assert!(build_arp_request_frame(
            [0x52, 0x54, 0x00, 0x12, 0x34, 0x56],
            [10, 0, 2, 15],
            [10, 0, 2, 2],
            &mut frame
        ));
        assert_eq!(&frame[0..6], &[0xFF; 6]);
        assert_eq!(&frame[12..14], &[0x08, 0x06]);
        assert_eq!(&frame[38..42], &[10, 0, 2, 2]);
    }

    #[test]
    fn test_pending_arp_table_suppression_retry_and_resolve() {
        let mut tbl: PendingArpTable<4> = PendingArpTable::new();
        let ip = [10, 0, 2, 2];
        assert!(tbl.should_send_request(0, ip, 100));
        tbl.record_tx_success(0, ip, 100);
        // Duplicate suppressed before retry interval
        assert!(!tbl.should_send_request(0, ip, 500));
        // Retry allowed after interval
        assert!(tbl.should_send_request(0, ip, 1100));
        tbl.record_tx_success(0, ip, 1100);
        assert!(tbl.should_send_request(0, ip, 2100));
        tbl.record_tx_success(0, ip, 2100);
        // Max attempts (3) reached
        assert!(!tbl.should_send_request(0, ip, 3100));
        // Resolved retires entry
        tbl.mark_resolved(0, ip);
        assert!(tbl.should_send_request(0, ip, 3200));
    }
}
