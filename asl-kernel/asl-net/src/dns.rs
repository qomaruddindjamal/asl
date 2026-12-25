//! DNS (Domain Name System) Client & Resolver (`A` Record, `#![no_std]`)
//!
//! Allocation-free, bounds-checked DNS query serialization and response parsing.
//! IPv6 (`AAAA`) and DNSSEC are not implemented.

use crate::ipv4::Ipv4Address;
use crate::NetError;

pub const DNS_PORT: u16 = 53;
pub const DNS_HEADER_LEN: usize = 12;
pub const DNS_TYPE_A: u16 = 1;
pub const DNS_CLASS_IN: u16 = 1;
pub const DNS_RCODE_OK: u8 = 0;
pub const DNS_RCODE_NXDOMAIN: u8 = 3;
pub const MAX_DNS_NAME_LEN: usize = 255;
pub const MAX_POINTER_JUMPS: usize = 8;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DnsHeader {
    pub id: u16,
    pub flags: u16,
    pub qdcount: u16,
    pub ancount: u16,
    pub nscount: u16,
    pub arcount: u16,
}

impl DnsHeader {
    pub fn parse(buf: &[u8]) -> Result<Self, NetError> {
        if buf.len() < DNS_HEADER_LEN {
            return Err(NetError::BufferTooSmall);
        }
        Ok(Self {
            id: u16::from_be_bytes([buf[0], buf[1]]),
            flags: u16::from_be_bytes([buf[2], buf[3]]),
            qdcount: u16::from_be_bytes([buf[4], buf[5]]),
            ancount: u16::from_be_bytes([buf[6], buf[7]]),
            nscount: u16::from_be_bytes([buf[8], buf[9]]),
            arcount: u16::from_be_bytes([buf[10], buf[11]]),
        })
    }

    pub fn is_response(&self) -> bool {
        (self.flags & 0x8000) != 0
    }

    pub fn rcode(&self) -> u8 {
        (self.flags & 0x000F) as u8
    }
}

/// Encode a dotted domain name (e.g. `"example.com"`) into DNS wire format.
pub fn encode_domain_name(name: &str, out: &mut [u8]) -> Result<usize, NetError> {
    if name.is_empty() || name.len() > MAX_DNS_NAME_LEN {
        return Err(NetError::MalformedHeader);
    }
    let mut pos = 0usize;
    for label in name.split('.') {
        let bytes = label.as_bytes();
        if bytes.is_empty() || bytes.len() > 63 {
            return Err(NetError::MalformedHeader);
        }
        if pos + 1 + bytes.len() >= out.len() {
            return Err(NetError::BufferTooSmall);
        }
        out[pos] = bytes.len() as u8;
        pos += 1;
        out[pos..pos + bytes.len()].copy_from_slice(bytes);
        pos += bytes.len();
    }
    if pos >= out.len() {
        return Err(NetError::BufferTooSmall);
    }
    out[pos] = 0;
    Ok(pos + 1)
}

/// Safely skip a DNS wire-format name (handling compression pointers with bounded jumps).
pub fn skip_dns_name(buf: &[u8], start: usize) -> Result<usize, NetError> {
    let mut pos = start;
    let mut jumps = 0usize;
    loop {
        if pos >= buf.len() {
            return Err(NetError::BufferTooSmall);
        }
        let len = buf[pos];
        if len == 0 {
            return Ok(pos + 1);
        }
        if (len & 0xC0) == 0xC0 {
            if pos + 1 >= buf.len() {
                return Err(NetError::BufferTooSmall);
            }
            let ptr = (((len & 0x3F) as usize) << 8) | (buf[pos + 1] as usize);
            if ptr >= buf.len() || jumps >= MAX_POINTER_JUMPS {
                return Err(NetError::MalformedHeader);
            }
            jumps += 1;
            // After a compression pointer, the name in the current record ends at pos + 2
            return Ok(pos + 2);
        }
        if (len & 0xC0) != 0 {
            return Err(NetError::MalformedHeader);
        }
        pos = pos
            .checked_add(1 + (len as usize))
            .ok_or(NetError::MalformedHeader)?;
    }
}

pub struct DnsClient;

impl DnsClient {
    /// Build a standard UDP DNS `A` query for `domain`.
    pub fn build_a_query(txid: u16, domain: &str, out: &mut [u8]) -> Result<usize, NetError> {
        if out.len() < DNS_HEADER_LEN {
            return Err(NetError::BufferTooSmall);
        }
        out[0..2].copy_from_slice(&txid.to_be_bytes());
        out[2..4].copy_from_slice(&0x0100u16.to_be_bytes()); // RD=1
        out[4..6].copy_from_slice(&1u16.to_be_bytes()); // QDCOUNT=1
        out[6..12].fill(0);

        let name_len = encode_domain_name(domain, &mut out[DNS_HEADER_LEN..])?;
        let q_end = DNS_HEADER_LEN + name_len;
        if q_end + 4 > out.len() {
            return Err(NetError::BufferTooSmall);
        }
        out[q_end..q_end + 2].copy_from_slice(&DNS_TYPE_A.to_be_bytes());
        out[q_end + 2..q_end + 4].copy_from_slice(&DNS_CLASS_IN.to_be_bytes());
        Ok(q_end + 4)
    }

    /// Parse a DNS response, verify `expected_txid`, and extract the first `A` record IPv4.
    pub fn parse_a_response(expected_txid: u16, buf: &[u8]) -> Result<Ipv4Address, NetError> {
        let hdr = DnsHeader::parse(buf)?;
        if hdr.id != expected_txid || !hdr.is_response() {
            return Err(NetError::InvalidState);
        }
        match hdr.rcode() {
            DNS_RCODE_OK => {}
            DNS_RCODE_NXDOMAIN => return Err(NetError::NotFound),
            _ => return Err(NetError::MalformedHeader),
        }

        let mut pos = DNS_HEADER_LEN;
        for _ in 0..hdr.qdcount {
            pos = skip_dns_name(buf, pos)?;
            if pos + 4 > buf.len() {
                return Err(NetError::BufferTooSmall);
            }
            pos += 4;
        }

        for _ in 0..hdr.ancount {
            pos = skip_dns_name(buf, pos)?;
            if pos + 10 > buf.len() {
                return Err(NetError::BufferTooSmall);
            }
            let rtype = u16::from_be_bytes([buf[pos], buf[pos + 1]]);
            let rclass = u16::from_be_bytes([buf[pos + 2], buf[pos + 3]]);
            let rdlength = u16::from_be_bytes([buf[pos + 8], buf[pos + 9]]) as usize;
            pos += 10;
            if pos + rdlength > buf.len() {
                return Err(NetError::BufferTooSmall);
            }
            if rtype == DNS_TYPE_A && rclass == DNS_CLASS_IN && rdlength == 4 {
                return Ok(Ipv4Address([
                    buf[pos],
                    buf[pos + 1],
                    buf[pos + 2],
                    buf[pos + 3],
                ]));
            }
            pos += rdlength;
        }

        Err(NetError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dns_query_serialization_and_a_response_with_compression() {
        let mut q = [0u8; 64];
        let qlen = DnsClient::build_a_query(0x1337, "asl.org", &mut q).unwrap();
        let hdr = DnsHeader::parse(&q[..qlen]).unwrap();
        assert_eq!(hdr.id, 0x1337);
        assert_eq!(hdr.qdcount, 1);

        // Build synthetic DNS response with compressed name pointer (0xC0 0x0C)
        let mut resp = [0u8; 64];
        resp[..qlen].copy_from_slice(&q[..qlen]);
        resp[2..4].copy_from_slice(&0x8180u16.to_be_bytes()); // QR=1, RD=1, RA=1, RCODE=0
        resp[6..8].copy_from_slice(&1u16.to_be_bytes()); // ANCOUNT=1
        let mut p = qlen;
        resp[p..p + 2].copy_from_slice(&[0xC0, 0x0C]); // Name ptr to offset 12
        p += 2;
        resp[p..p + 2].copy_from_slice(&DNS_TYPE_A.to_be_bytes());
        resp[p + 2..p + 4].copy_from_slice(&DNS_CLASS_IN.to_be_bytes());
        resp[p + 4..p + 8].copy_from_slice(&60u32.to_be_bytes()); // TTL
        resp[p + 8..p + 10].copy_from_slice(&4u16.to_be_bytes()); // RDLENGTH=4
        resp[p + 10..p + 14].copy_from_slice(&[93, 184, 216, 34]);
        p += 14;

        let ip = DnsClient::parse_a_response(0x1337, &resp[..p]).unwrap();
        assert_eq!(ip, Ipv4Address([93, 184, 216, 34]));

        // Wrong TXID rejected
        assert_eq!(
            DnsClient::parse_a_response(0x9999, &resp[..p]),
            Err(NetError::InvalidState)
        );

        // NXDOMAIN rejected with NotFound
        resp[3] = 0x83;
        assert_eq!(
            DnsClient::parse_a_response(0x1337, &resp[..p]),
            Err(NetError::NotFound)
        );
    }

    #[test]
    fn test_dns_malformed_and_truncated_rejection() {
        assert_eq!(DnsClient::parse_a_response(1, &[0u8; 4]), Err(NetError::BufferTooSmall));
        assert_eq!(encode_domain_name("", &mut [0u8; 16]), Err(NetError::MalformedHeader));
    }
}
