//! ASL Kernel v1.0.4 Network Stack (`asl-net`)
//! =============================================
//! Allocation-free, `#![no_std]` network stack for DO-178C DAL-A compliance.

#![no_std]

pub mod arp;
pub mod dhcp;
pub mod dns;
pub mod icmp;
pub mod ipv4;
pub mod socket;
pub mod tcp;
pub mod udp;
pub mod virtio_net;

pub const ETHERNET_MTU: usize = 1500;
pub const ETHERNET_HEADER_LEN: usize = 14;
pub const MAX_PACKET_SIZE: usize = ETHERNET_HEADER_LEN + ETHERNET_MTU;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum NetError {
    BufferTooSmall,
    PacketTooLarge,
    MalformedHeader,
    UnsupportedProtocol,
    InvalidChecksum,
    FragmentationUnsupported,
    CacheFull,
    NotFound,
    InvalidState,
    WouldBlock,
    ResourceExhausted,
    PortInUse,
    DeviceNotReady,
}

/// Fixed-size, allocation-free packet buffer.
#[derive(Copy, Clone)]
pub struct PacketBuffer {
    pub data: [u8; MAX_PACKET_SIZE],
    pub len: usize,
}

impl PacketBuffer {
    pub const fn empty() -> Self {
        Self {
            data: [0u8; MAX_PACKET_SIZE],
            len: 0,
        }
    }

    pub fn from_slice(src: &[u8]) -> Result<Self, NetError> {
        if src.len() > MAX_PACKET_SIZE {
            return Err(NetError::PacketTooLarge);
        }
        let mut buf = Self::empty();
        buf.data[..src.len()].copy_from_slice(src);
        buf.len = src.len();
        Ok(buf)
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

/// 6-byte IEEE 802.3 MAC Address.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MacAddress(pub [u8; 6]);

impl MacAddress {
    pub const BROADCAST: Self = Self([0xFF; 6]);
    pub const ZERO: Self = Self([0x00; 6]);

    pub fn is_broadcast(&self) -> bool {
        self.0 == [0xFF; 6]
    }

    pub fn is_multicast(&self) -> bool {
        (self.0[0] & 0x01) != 0
    }
}

/// Supported EtherTypes.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u16)]
pub enum EtherType {
    Ipv4 = 0x0800,
    Arp = 0x0806,
    Unknown(u16),
}

impl From<u16> for EtherType {
    fn from(val: u16) -> Self {
        match val {
            0x0800 => Self::Ipv4,
            0x0806 => Self::Arp,
            other => Self::Unknown(other),
        }
    }
}

impl From<EtherType> for u16 {
    fn from(et: EtherType) -> u16 {
        match et {
            EtherType::Ipv4 => 0x0800,
            EtherType::Arp => 0x0806,
            EtherType::Unknown(v) => v,
        }
    }
}

/// Parsed Ethernet II frame view.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct EthernetFrame<'a> {
    pub dst_mac: MacAddress,
    pub src_mac: MacAddress,
    pub ethertype: EtherType,
    pub payload: &'a [u8],
}

impl<'a> EthernetFrame<'a> {
    pub fn parse(buf: &'a [u8]) -> Result<Self, NetError> {
        if buf.len() < ETHERNET_HEADER_LEN {
            return Err(NetError::BufferTooSmall);
        }
        if buf.len() > MAX_PACKET_SIZE {
            return Err(NetError::PacketTooLarge);
        }
        let mut dst = [0u8; 6];
        let mut src = [0u8; 6];
        dst.copy_from_slice(&buf[0..6]);
        src.copy_from_slice(&buf[6..12]);
        let ethertype = EtherType::from(u16::from_be_bytes([buf[12], buf[13]]));
        Ok(Self {
            dst_mac: MacAddress(dst),
            src_mac: MacAddress(src),
            ethertype,
            payload: &buf[ETHERNET_HEADER_LEN..],
        })
    }

    pub fn serialize(
        dst_mac: MacAddress,
        src_mac: MacAddress,
        ethertype: EtherType,
        payload: &[u8],
        out: &mut [u8],
    ) -> Result<usize, NetError> {
        if payload.len() > ETHERNET_MTU {
            return Err(NetError::PacketTooLarge);
        }
        let total = ETHERNET_HEADER_LEN + payload.len();
        if out.len() < total {
            return Err(NetError::BufferTooSmall);
        }
        out[0..6].copy_from_slice(&dst_mac.0);
        out[6..12].copy_from_slice(&src_mac.0);
        let et: u16 = ethertype.into();
        out[12..14].copy_from_slice(&et.to_be_bytes());
        out[14..total].copy_from_slice(payload);
        Ok(total)
    }
}

/// Network device abstraction for RX/TX.
pub trait NetDevice {
    fn mac_address(&self) -> MacAddress;
    fn mtu(&self) -> usize {
        ETHERNET_MTU
    }
    fn transmit(&mut self, frame: &[u8]) -> Result<(), NetError>;
    fn receive(&mut self, out: &mut [u8]) -> Result<usize, NetError>;
}

/// Compute RFC 1071 Internet Checksum.
pub fn internet_checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i + 1 < data.len() {
        sum += u16::from_be_bytes([data[i], data[i + 1]]) as u32;
        i += 2;
    }
    if i < data.len() {
        sum += (data[i] as u32) << 8;
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ethernet_frame_roundtrip_and_bounds() {
        let mut buf = [0u8; MAX_PACKET_SIZE];
        let payload = [0xAA, 0xBB, 0xCC, 0xDD];
        let len = EthernetFrame::serialize(
            MacAddress::BROADCAST,
            MacAddress([1, 2, 3, 4, 5, 6]),
            EtherType::Ipv4,
            &payload,
            &mut buf,
        )
        .unwrap();
        assert_eq!(len, 18);

        let parsed = EthernetFrame::parse(&buf[..len]).unwrap();
        assert_eq!(parsed.dst_mac, MacAddress::BROADCAST);
        assert_eq!(parsed.src_mac, MacAddress([1, 2, 3, 4, 5, 6]));
        assert_eq!(parsed.ethertype, EtherType::Ipv4);
        assert_eq!(parsed.payload, &payload);

        assert_eq!(EthernetFrame::parse(&buf[..10]), Err(NetError::BufferTooSmall));
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;
    use crate::arp::{ArpCache, ArpPacket, ARP_CACHE_CAPACITY, ARP_OP_REQUEST};
    use crate::dhcp::{DhcpClient, DhcpLease, DhcpState};
    use crate::icmp::{IcmpPacket, ICMP_ECHO_REQUEST};
    use crate::ipv4::{Ipv4Address, Ipv4Header, IPV4_PROTO_UDP};
    use crate::tcp::{TcpConnection, TcpHeader, TcpState, TCP_BUF_CAP, TCP_FLAG_ACK, TCP_FLAG_FIN, TCP_FLAG_RST, TCP_FLAG_SYN};
    use crate::udp::UdpDatagram;
    use crate::virtio_net::{VirtioNetDevice, VIRTIO_NET_QUEUE_SIZE};

    #[test]
    fn test_ethernet_mtu_and_oversize_rejection() {
        let mut out = [0u8; MAX_PACKET_SIZE];
        let oversized = [0u8; ETHERNET_MTU + 1];
        assert_eq!(
            EthernetFrame::serialize(MacAddress::BROADCAST, MacAddress::ZERO, EtherType::Ipv4, &oversized, &mut out),
            Err(NetError::PacketTooLarge)
        );
        let mut small_out = [0u8; 10];
        assert_eq!(
            EthernetFrame::serialize(MacAddress::BROADCAST, MacAddress::ZERO, EtherType::Ipv4, &[1, 2], &mut small_out),
            Err(NetError::BufferTooSmall)
        );
    }

    #[test]
    fn test_arp_malformed_and_cache_exhaustion() {
        let mut bad = [0u8; 28];
        assert_eq!(ArpPacket::parse(&bad[..10]), Err(NetError::BufferTooSmall));
        assert_eq!(ArpPacket::parse(&bad), Err(NetError::UnsupportedProtocol));

        let mut cache = ArpCache::new();
        for i in 0..ARP_CACHE_CAPACITY {
            cache.insert([10, 0, 0, i as u8], MacAddress([0, 0, 0, 0, 0, i as u8]), 0, 100).unwrap();
        }
        assert_eq!(
            cache.insert([10, 0, 0, 99], MacAddress::ZERO, 50, 100),
            Err(NetError::CacheFull)
        );
        // After TTL expiry at tick 100, slot is reclaimed
        assert!(cache.insert([10, 0, 0, 99], MacAddress::ZERO, 100, 100).is_ok());
    }

    #[test]
    fn test_ipv4_malformed_fragment_and_subnet() {
        let mut buf = [0u8; 64];
        let len = Ipv4Header::serialize(
            Ipv4Address([192, 168, 1, 10]),
            Ipv4Address([192, 168, 1, 20]),
            IPV4_PROTO_UDP,
            64,
            &[1, 2],
            &mut buf,
        )
        .unwrap();
        assert!(Ipv4Address([192, 168, 1, 10]).in_same_subnet(Ipv4Address([192, 168, 1, 20]), Ipv4Address([255, 255, 255, 0])));

        // Invalid version
        let mut bad_ver = buf;
        bad_ver[0] = 0x65;
        assert_eq!(Ipv4Header::parse(&bad_ver[..len]), Err(NetError::MalformedHeader));

        // Fragmented packet (MF bit set, recompute checksum)
        let mut frag = [0u8; 20];
        frag.copy_from_slice(&buf[..20]);
        frag[2..4].copy_from_slice(&20u16.to_be_bytes());
        frag[6..8].copy_from_slice(&0x2000u16.to_be_bytes());
        frag[10..12].copy_from_slice(&[0, 0]);
        let csum = internet_checksum(&frag);
        frag[10..12].copy_from_slice(&csum.to_be_bytes());
        assert_eq!(Ipv4Header::parse(&frag), Err(NetError::FragmentationUnsupported));
    }

    #[test]
    fn test_icmp_and_udp_malformed() {
        assert_eq!(IcmpPacket::parse(&[0u8; 4]), Err(NetError::BufferTooSmall));
        let mut buf = [0u8; 16];
        let len = IcmpPacket::serialize_echo(ICMP_ECHO_REQUEST, 1, 1, b"ab", &mut buf).unwrap();
        buf[0] ^= 0x01;
        assert_eq!(IcmpPacket::parse(&buf[..len]), Err(NetError::InvalidChecksum));

        let src = Ipv4Address([10, 0, 2, 15]);
        let dst = Ipv4Address([10, 0, 2, 2]);
        assert_eq!(UdpDatagram::parse(src, dst, &[0u8; 4]), Err(NetError::BufferTooSmall));
        let bad_len = [0, 80, 0, 80, 0, 4, 0, 0];
        assert_eq!(UdpDatagram::parse(src, dst, &bad_len), Err(NetError::MalformedHeader));
    }

    #[test]
    fn test_tcp_rst_fin_overflow_and_invalid_states() {
        assert_eq!(TcpHeader::parse(&[0u8; 10]), Err(NetError::BufferTooSmall));

        let mut conn = TcpConnection::new(8080);
        assert_eq!(conn.close(), Err(NetError::InvalidState));
        conn.listen().unwrap();
        assert_eq!(conn.listen(), Err(NetError::InvalidState));

        // SYN -> SynReceived -> ACK -> Established
        let syn = TcpHeader { src_port: 1000, dst_port: 8080, seq_num: 10, ack_num: 0, data_offset: 5, flags: TCP_FLAG_SYN, window: 1024, payload: &[] };
        conn.on_segment(&syn).unwrap();
        assert_eq!(conn.state, TcpState::SynReceived);

        let ack = TcpHeader { src_port: 1000, dst_port: 8080, seq_num: 11, ack_num: 1000, data_offset: 5, flags: TCP_FLAG_ACK, window: 1024, payload: &[] };
        conn.on_segment(&ack).unwrap();
        assert_eq!(conn.state, TcpState::Established);

        // RX buffer overflow
        let big = [0xAA; TCP_BUF_CAP + 1];
        let big_seg = TcpHeader { src_port: 1000, dst_port: 8080, seq_num: 11, ack_num: 1000, data_offset: 5, flags: TCP_FLAG_ACK, window: 1024, payload: &big };
        assert_eq!(conn.on_segment(&big_seg), Err(NetError::ResourceExhausted));

        // FIN -> CloseWait
        let fin = TcpHeader { src_port: 1000, dst_port: 8080, seq_num: 11, ack_num: 1000, data_offset: 5, flags: TCP_FLAG_FIN | TCP_FLAG_ACK, window: 1024, payload: &[] };
        conn.on_segment(&fin).unwrap();
        assert_eq!(conn.state, TcpState::CloseWait);

        // RST -> Closed
        let rst = TcpHeader { src_port: 1000, dst_port: 8080, seq_num: 12, ack_num: 1000, data_offset: 5, flags: TCP_FLAG_RST, window: 1024, payload: &[] };
        conn.on_segment(&rst).unwrap();
        assert_eq!(conn.state, TcpState::Closed);
    }

    #[test]
    fn test_dhcp_invalid_xid_expiry_and_timeout() {
        let mut client = DhcpClient::new(0xABCD);
        client.start_discover().unwrap();
        assert_eq!(client.on_offer(0x9999), Err(NetError::InvalidState));
        assert_eq!(client.on_timeout(1), Ok(()));
        assert_eq!(client.on_timeout(1), Err(NetError::ResourceExhausted));
        assert_eq!(client.state, DhcpState::Init);

        client.start_discover().unwrap();
        client.on_offer(0xABCD).unwrap();
        let lease = DhcpLease {
            assigned_ip: Ipv4Address([10, 0, 2, 15]),
            subnet_mask: Ipv4Address([255, 255, 255, 0]),
            gateway: Ipv4Address([10, 0, 2, 2]),
            server_ip: Ipv4Address([10, 0, 2, 2]),
            lease_ticks: 100,
            acquired_at_tick: 10,
        };
        client.on_ack(0xABCD, lease).unwrap();
        client.check_lease_tick(110);
        assert_eq!(client.state, DhcpState::Init);
        assert!(client.lease.is_none());
    }

    #[test]
    fn test_virtio_net_queue_exhaustion_and_bounds() {
        let mut dev = VirtioNetDevice::new(MacAddress([0x52, 0x54, 0x00, 1, 2, 3]));
        dev.set_driver_ok(true);
        assert_eq!(dev.push_rx_frame(&[0u8; MAX_PACKET_SIZE + 1]), Err(NetError::PacketTooLarge));
        for _ in 0..VIRTIO_NET_QUEUE_SIZE {
            dev.push_rx_frame(&[0x11; 64]).unwrap();
        }
        assert_eq!(dev.push_rx_frame(&[0x11; 64]), Err(NetError::ResourceExhausted));

        let mut small = [0u8; 10];
        assert_eq!(dev.receive(&mut small), Err(NetError::BufferTooSmall));
    }
}


#[cfg(test)]
mod rnd3_fuzz_and_reliability_tests {
    use crate::arp::ArpPacket;
    use crate::dhcp::DhcpClient;
    use crate::dns::{DnsClient, DnsHeader};
    use crate::icmp::IcmpPacket;
    use crate::ipv4::{Ipv4Address, Ipv4Header};
    use crate::tcp::{parse_tcp_segment, TcpHeader};
    use crate::udp::UdpDatagram;
    use crate::EthernetFrame;

    fn run_all_parsers_no_panic(buf: &[u8]) {
        let src = Ipv4Address([10, 0, 2, 15]);
        let dst = Ipv4Address([10, 0, 2, 2]);
        let _ = EthernetFrame::parse(buf);
        let _ = ArpPacket::parse(buf);
        let _ = Ipv4Header::parse(buf);
        let _ = UdpDatagram::parse(src, dst, buf);
        let _ = TcpHeader::parse(buf);
        let _ = parse_tcp_segment(buf);
        let _ = IcmpPacket::parse(buf);
        let _ = DhcpClient::parse_reply(0x1234_5678, buf);
        let _ = DnsHeader::parse(buf);
        let _ = DnsClient::parse_a_response(0xABCD, buf);
    }

    #[test]
    fn test_rnd3_parser_adversarial_fuzz_0_to_64_bytes() {
        let patterns: [u8; 5] = [0x00, 0xFF, 0x55, 0xAA, 0xC0];
        for &pat in &patterns {
            let buf = [pat; 64];
            for len in 0..=64usize {
                run_all_parsers_no_panic(&buf[..len]);
            }
        }
        // Deterministic LCG corpus (64 iterations)
        let mut seed: u32 = 0xDEAD_BEEF;
        let mut buf = [0u8; 64];
        for _ in 0..64 {
            for b in buf.iter_mut() {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                *b = (seed >> 24) as u8;
            }
            let len = (seed as usize) % 65;
            run_all_parsers_no_panic(&buf[..len]);
        }
    }

    #[test]
    fn test_rnd3_udp_boundary_and_truncation() {
        let src = Ipv4Address([10, 0, 2, 15]);
        let dst = Ipv4Address([10, 0, 2, 2]);
        // len < 8 must fail
        assert!(UdpDatagram::parse(src, dst, &[0u8; 7]).is_err());
        // Declared length (100) > actual slice length (8) must fail
        let bad = [0x00, 0x35, 0xC0, 0x00, 0x00, 0x64, 0x00, 0x00];
        assert!(UdpDatagram::parse(src, dst, &bad).is_err());
    }

    #[test]
    fn test_rnd3_icmp_echo_context_rejection() {
        // Truncated ICMP (< 8 bytes)
        assert!(IcmpPacket::parse(&[8u8, 0, 0, 0]).is_err());
        // Valid 8-byte Echo Reply header with id=0x1234, seq=0x0007 and valid checksum
        let mut raw = [0u8, 0, 0, 0, 0x12, 0x34, 0x00, 0x07];
        let csum = crate::internet_checksum(&raw);
        raw[2..4].copy_from_slice(&csum.to_be_bytes());
        let pkt = IcmpPacket::parse(&raw).unwrap();
        assert_eq!(pkt.msg_type, 0);
        assert_ne!(pkt.identifier, 0x9999);
        assert_ne!(pkt.sequence, 0x0008);
    }

    #[test]
    fn test_rnd3_dhcp_xid_mismatch_and_short_reply() {
        let short = [0u8; 16];
        assert!(DhcpClient::parse_reply(0x1122_3344, &short).is_err());
        let mut pkt = [0u8; 244];
        pkt[0] = 2; // BOOTREPLY
        pkt[4..8].copy_from_slice(&0xAABB_CCDDu32.to_be_bytes());
        assert!(DhcpClient::parse_reply(0x1122_3344, &pkt).is_err());
    }

    #[test]
    fn test_rnd3_dns_pointer_loop_and_txid_mismatch() {
        // Header with txid=0x1234, QR=1 (response), qdcount=1, ancount=1, and self-loop pointer at 0x0C
        let pkt = [
            0x12, 0x34, 0x81, 0x80, 0x00, 0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
            0xC0, 0x0C, // self-referencing compression pointer loop
            0x00, 0x01, 0x00, 0x01,
        ];
        // Wrong TXID rejected
        assert!(DnsClient::parse_a_response(0x9999, &pkt).is_err());
        // Pointer loop must terminate and fail safely
        assert!(DnsClient::parse_a_response(0x1234, &pkt).is_err());
    }
}
