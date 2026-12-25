//! UDP (User Datagram Protocol) Parsing, Checksum, and Serialization

use crate::ipv4::{Ipv4Address, IPV4_PROTO_UDP};
use crate::NetError;

pub const UDP_HEADER_LEN: usize = 8;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct UdpDatagram<'a> {
    pub src_port: u16,
    pub dst_port: u16,
    pub length: u16,
    pub checksum: u16,
    pub payload: &'a [u8],
}

pub fn udp_pseudo_checksum(src: Ipv4Address, dst: Ipv4Address, udp_segment: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    sum += u16::from_be_bytes([src.0[0], src.0[1]]) as u32;
    sum += u16::from_be_bytes([src.0[2], src.0[3]]) as u32;
    sum += u16::from_be_bytes([dst.0[0], dst.0[1]]) as u32;
    sum += u16::from_be_bytes([dst.0[2], dst.0[3]]) as u32;
    sum += IPV4_PROTO_UDP as u32;
    sum += udp_segment.len() as u32;

    let mut i = 0;
    while i + 1 < udp_segment.len() {
        sum += u16::from_be_bytes([udp_segment[i], udp_segment[i + 1]]) as u32;
        i += 2;
    }
    if i < udp_segment.len() {
        sum += (udp_segment[i] as u32) << 8;
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

impl<'a> UdpDatagram<'a> {
    pub fn parse(src: Ipv4Address, dst: Ipv4Address, buf: &'a [u8]) -> Result<Self, NetError> {
        if buf.len() < UDP_HEADER_LEN {
            return Err(NetError::BufferTooSmall);
        }
        let length = u16::from_be_bytes([buf[4], buf[5]]) as usize;
        if length < UDP_HEADER_LEN || length > buf.len() {
            return Err(NetError::MalformedHeader);
        }
        let checksum = u16::from_be_bytes([buf[6], buf[7]]);
        if checksum != 0 && udp_pseudo_checksum(src, dst, &buf[..length]) != 0 {
            return Err(NetError::InvalidChecksum);
        }
        Ok(Self {
            src_port: u16::from_be_bytes([buf[0], buf[1]]),
            dst_port: u16::from_be_bytes([buf[2], buf[3]]),
            length: length as u16,
            checksum,
            payload: &buf[UDP_HEADER_LEN..length],
        })
    }

    pub fn serialize(
        src: Ipv4Address,
        dst: Ipv4Address,
        src_port: u16,
        dst_port: u16,
        payload: &[u8],
        out: &mut [u8],
    ) -> Result<usize, NetError> {
        let total = UDP_HEADER_LEN.checked_add(payload.len()).ok_or(NetError::PacketTooLarge)?;
        if total > u16::MAX as usize || out.len() < total {
            return Err(NetError::BufferTooSmall);
        }
        out[0..2].copy_from_slice(&src_port.to_be_bytes());
        out[2..4].copy_from_slice(&dst_port.to_be_bytes());
        out[4..6].copy_from_slice(&(total as u16).to_be_bytes());
        out[6..8].copy_from_slice(&[0, 0]);
        out[8..total].copy_from_slice(payload);
        let csum = udp_pseudo_checksum(src, dst, &out[..total]);
        let csum = if csum == 0 { 0xFFFF } else { csum };
        out[6..8].copy_from_slice(&csum.to_be_bytes());
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_udp_roundtrip_and_checksum() {
        let src = Ipv4Address([10, 0, 2, 15]);
        let dst = Ipv4Address([10, 0, 2, 2]);
        let mut buf = [0u8; 64];
        let len = UdpDatagram::serialize(src, dst, 5000, 8080, b"hello", &mut buf).unwrap();
        let dgram = UdpDatagram::parse(src, dst, &buf[..len]).unwrap();
        assert_eq!(dgram.src_port, 5000);
        assert_eq!(dgram.dst_port, 8080);
        assert_eq!(dgram.payload, b"hello");

        buf[8] ^= 0x01;
        assert_eq!(UdpDatagram::parse(src, dst, &buf[..len]), Err(NetError::InvalidChecksum));
    }
}
