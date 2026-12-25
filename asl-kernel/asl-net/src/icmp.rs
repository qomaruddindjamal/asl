//! ICMP (Internet Control Message Protocol) Echo Request/Reply

use crate::{internet_checksum, NetError};

pub const ICMP_MIN_LEN: usize = 8;
pub const ICMP_ECHO_REPLY: u8 = 0;
pub const ICMP_ECHO_REQUEST: u8 = 8;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct IcmpPacket<'a> {
    pub msg_type: u8,
    pub code: u8,
    pub checksum: u16,
    pub identifier: u16,
    pub sequence: u16,
    pub payload: &'a [u8],
}

impl<'a> IcmpPacket<'a> {
    pub fn parse(buf: &'a [u8]) -> Result<Self, NetError> {
        if buf.len() < ICMP_MIN_LEN {
            return Err(NetError::BufferTooSmall);
        }
        if internet_checksum(buf) != 0 {
            return Err(NetError::InvalidChecksum);
        }
        Ok(Self {
            msg_type: buf[0],
            code: buf[1],
            checksum: u16::from_be_bytes([buf[2], buf[3]]),
            identifier: u16::from_be_bytes([buf[4], buf[5]]),
            sequence: u16::from_be_bytes([buf[6], buf[7]]),
            payload: &buf[ICMP_MIN_LEN..],
        })
    }

    pub fn serialize_echo(
        msg_type: u8,
        identifier: u16,
        sequence: u16,
        payload: &[u8],
        out: &mut [u8],
    ) -> Result<usize, NetError> {
        let total = ICMP_MIN_LEN.checked_add(payload.len()).ok_or(NetError::PacketTooLarge)?;
        if out.len() < total {
            return Err(NetError::BufferTooSmall);
        }
        out[0] = msg_type;
        out[1] = 0;
        out[2..4].copy_from_slice(&[0, 0]);
        out[4..6].copy_from_slice(&identifier.to_be_bytes());
        out[6..8].copy_from_slice(&sequence.to_be_bytes());
        out[8..total].copy_from_slice(payload);
        let csum = internet_checksum(&out[..total]);
        out[2..4].copy_from_slice(&csum.to_be_bytes());
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_icmp_echo_roundtrip() {
        let mut buf = [0u8; 32];
        let len = IcmpPacket::serialize_echo(ICMP_ECHO_REQUEST, 42, 1, b"ping", &mut buf).unwrap();
        let pkt = IcmpPacket::parse(&buf[..len]).unwrap();
        assert_eq!(pkt.msg_type, ICMP_ECHO_REQUEST);
        assert_eq!(pkt.identifier, 42);
        assert_eq!(pkt.sequence, 1);
        assert_eq!(pkt.payload, b"ping");
    }
}
