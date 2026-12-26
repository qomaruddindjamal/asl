use asl_net::dhcp::{DhcpClient, DHCP_CLIENT_PORT, DHCP_SERVER_PORT};
use asl_net::dns::DnsClient;
use asl_net::icmp::{IcmpPacket, ICMP_ECHO_REPLY, ICMP_ECHO_REQUEST};
use asl_net::ipv4::{Ipv4Address, Ipv4Header, IPV4_PROTO_ICMP, IPV4_PROTO_UDP};
use asl_net::udp::UdpDatagram;

#[test]
fn test_udp_roundtrip_and_truncated_rejection() {
    let src = Ipv4Address([10, 0, 2, 15]);
    let dst = Ipv4Address([10, 0, 2, 2]);
    let mut buf = [0u8; 64];
    let n = UdpDatagram::serialize(src, dst, 40000, 18080, b"PING", &mut buf).unwrap();
    let parsed = UdpDatagram::parse(src, dst, &buf[..n]).unwrap();
    assert_eq!(parsed.src_port, 40000);
    assert_eq!(parsed.dst_port, 18080);
    assert_eq!(parsed.payload, b"PING");
    assert!(UdpDatagram::parse(src, dst, &buf[..4]).is_err());
}

#[test]
fn test_icmp_echo_request_and_reply_roundtrip() {
    let mut req_buf = [0u8; 64];
    let req_len = IcmpPacket::serialize_echo(ICMP_ECHO_REQUEST, 0x4242, 1, b"ASL", &mut req_buf).unwrap();
    let req = IcmpPacket::parse(&req_buf[..req_len]).unwrap();
    assert_eq!(req.msg_type, ICMP_ECHO_REQUEST);
    assert_eq!(req.identifier, 0x4242);
    assert_eq!(req.sequence, 1);
    assert_eq!(req.payload, b"ASL");

    let mut rep_buf = [0u8; 64];
    let rep_len = IcmpPacket::serialize_echo(ICMP_ECHO_REPLY, req.identifier, req.sequence, req.payload, &mut rep_buf).unwrap();
    let rep = IcmpPacket::parse(&rep_buf[..rep_len]).unwrap();
    assert_eq!(rep.msg_type, ICMP_ECHO_REPLY);
    assert_eq!(rep.identifier, 0x4242);
    assert_eq!(rep.sequence, 1);
    assert_eq!(rep.payload, b"ASL");
    assert!(IcmpPacket::parse(&rep_buf[..3]).is_err());
}

#[test]
fn test_dhcp_discover_over_udp_ipv4_framing() {
    let mut dhcp_buf = [0u8; 300];
    let mac = [0x52, 0x54, 0x00, 0x12, 0x34, 0x56];
    let dlen = DhcpClient::build_discover(0x5566_7788, mac, &mut dhcp_buf).unwrap();
    let mut udp_buf = [0u8; 320];
    let ulen = UdpDatagram::serialize(
        Ipv4Address::UNSPECIFIED,
        Ipv4Address::BROADCAST,
        DHCP_CLIENT_PORT,
        DHCP_SERVER_PORT,
        &dhcp_buf[..dlen],
        &mut udp_buf,
    )
    .unwrap();
    let mut ip_buf = [0u8; 350];
    let ilen = Ipv4Header::serialize(
        Ipv4Address::UNSPECIFIED,
        Ipv4Address::BROADCAST,
        IPV4_PROTO_UDP,
        64,
        &udp_buf[..ulen],
        &mut ip_buf,
    )
    .unwrap();
    let (ip, ip_pay) = Ipv4Header::parse(&ip_buf[..ilen]).unwrap();
    assert_eq!(ip.protocol, IPV4_PROTO_UDP);
    let udp = UdpDatagram::parse(ip.src, ip.dst, ip_pay).unwrap();
    assert_eq!(udp.src_port, DHCP_CLIENT_PORT);
    assert_eq!(udp.dst_port, DHCP_SERVER_PORT);
    assert!(udp.payload.len() >= 240);
}

#[test]
fn test_dns_query_build_and_cross_protocol_isolation() {
    let mut qbuf = [0u8; 128];
    let qlen = DnsClient::build_a_query(0x1337, "example.com", &mut qbuf).unwrap();
    assert!(qlen > 12);
    // Transaction ID stored big-endian at bytes 0..2
    assert_eq!(u16::from_be_bytes([qbuf[0], qbuf[1]]), 0x1337);
    // Malformed short DNS response must fail parsing safely
    assert!(DnsClient::parse_a_response(0x1337, &qbuf[..4]).is_err());

    // Confirm IPv4 protocol demultiplexing separates ICMP from UDP
    let mut ip_icmp = [0u8; 64];
    let ilen = Ipv4Header::serialize(
        Ipv4Address([10, 0, 2, 15]),
        Ipv4Address([10, 0, 2, 2]),
        IPV4_PROTO_ICMP,
        64,
        b"12345678",
        &mut ip_icmp,
    )
    .unwrap();
    let (hdr, _) = Ipv4Header::parse(&ip_icmp[..ilen]).unwrap();
    assert_eq!(hdr.protocol, IPV4_PROTO_ICMP);
    assert_ne!(hdr.protocol, IPV4_PROTO_UDP);
}

#[test]
fn test_udp_invalid_checksum_rejected() {
    let src = Ipv4Address([10, 0, 2, 15]);
    let dst = Ipv4Address([10, 0, 2, 2]);
    let mut buf = [0u8; 64];
    let n = UdpDatagram::serialize(src, dst, 40000, 18080, b"TEST", &mut buf).unwrap();
    buf[n - 1] ^= 0xFF; // corrupt payload to break checksum
    assert!(UdpDatagram::parse(src, dst, &buf[..n]).is_err());
}

#[test]
fn test_icmp_invalid_checksum_rejected() {
    let mut buf = [0u8; 64];
    let n = IcmpPacket::serialize_echo(ICMP_ECHO_REQUEST, 0x1111, 1, b"DATA", &mut buf).unwrap();
    buf[n - 1] ^= 0xFF; // corrupt payload to break checksum
    assert!(IcmpPacket::parse(&buf[..n]).is_err());
}

#[test]
fn test_dhcp_parse_reply_rejects_short_buffer() {
    let short = [0u8; 32];
    assert!(DhcpClient::parse_reply(0x5566_7788, &short).is_err());
}

#[test]
fn test_dns_parse_a_response_rejects_txid_mismatch_and_loop() {
    let mut pkt = [0u8; 32];
    pkt[0..2].copy_from_slice(&0x2222u16.to_be_bytes()); // wrong txid
    pkt[2..4].copy_from_slice(&0x8180u16.to_be_bytes()); // response flag
    pkt[4..6].copy_from_slice(&1u16.to_be_bytes()); // QDCOUNT=1
    pkt[6..8].copy_from_slice(&1u16.to_be_bytes()); // ANCOUNT=1
    // Self-referential compression pointer at offset 12 -> 12
    pkt[12] = 0xC0;
    pkt[13] = 12;
    assert!(DnsClient::parse_a_response(0x1337, &pkt).is_err());
    assert!(DnsClient::parse_a_response(0x2222, &pkt).is_err());
}
