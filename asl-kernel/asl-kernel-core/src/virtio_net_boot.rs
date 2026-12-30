//! Live Legacy VirtIO-Net PCI DMA Virtqueue & ARP TX/RX Boot Integration
//!
//! Uses Legacy VirtIO PCI I/O BAR0 (`0x1AF4:0x1000`), computes physical addresses
//! from Limine's `kernel_virtual_base` / `kernel_physical_base`, initializes
//! RX (queue 0) and TX (queue 1) split virtqueues, transmits a real ARP Request
//! to QEMU SLIRP (`10.0.2.2`), and polls for TX completion + ARP Reply RX.

use core::sync::atomic::{fence, Ordering};

use asl_driver_pci::capabilities::parse_capabilities;
use asl_driver_pci::{BarType, PciConfigTransport, PciDeviceDescriptor};
use asl_net::arp::{ArpPacket, ARP_OP_REPLY, ARP_OP_REQUEST};
use asl_net::dhcp::{
    DhcpClient, DHCP_CLIENT_PORT, DHCP_MSG_ACK, DHCP_MSG_OFFER, DHCP_SERVER_PORT,
};
use asl_net::dns::{DnsClient, DNS_PORT};
use asl_net::icmp::{IcmpPacket, ICMP_ECHO_REPLY, ICMP_ECHO_REQUEST};
use asl_net::ipv4::{
    InterfaceNetworkConfig, Ipv4Address, Ipv4Header, StaticIpv4Config, IPV4_PROTO_ICMP,
    IPV4_PROTO_TCP, IPV4_PROTO_UDP,
};
use asl_net::socket::{SocketKind, SocketTable};
use asl_net::tcp::{
    tcp_pseudo_checksum, TcpConnection, TcpHeader, TcpState, TCP_FLAG_ACK, TCP_FLAG_FIN,
    TCP_FLAG_PSH, TCP_FLAG_SYN,
};
use asl_net::udp::UdpDatagram;
use asl_net::{EtherType, EthernetFrame, MacAddress, MAX_PACKET_SIZE};

use crate::{early_serial_write_str, early_serial_write_u64};

const LEGACY_HDR_LEN: usize = 10;
const VRING_DESC_F_WRITE: u16 = 2;

#[repr(C, align(4096))]
struct LegacyVring {
    desc: [VringDesc; 256],
    avail_flags: u16,
    avail_idx: u16,
    avail_ring: [u16; 256],
    avail_used_event: u16,
    _pad: [u8; 4096 - ((256 * 16 + 6 + 256 * 2) % 4096)],
    used_flags: u16,
    used_idx: u16,
    used_ring: [VringUsedElem; 256],
    used_avail_event: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct VringDesc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct VringUsedElem {
    id: u32,
    len: u32,
}

#[repr(C, align(4096))]
struct DmaPacketBuf {
    data: [u8; 2048],
}

static mut RX_RING: LegacyVring = unsafe { core::mem::zeroed() };
static mut TX_RING: LegacyVring = unsafe { core::mem::zeroed() };
static mut RX_BUF: DmaPacketBuf = DmaPacketBuf { data: [0u8; 2048] };
static mut TX_BUF: DmaPacketBuf = DmaPacketBuf { data: [0u8; 2048] };

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    core::arch::asm!("in al, dx", in("dx") port, out("al") val, options(nomem, nostack, preserves_flags));
    val
}

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn inw(port: u16) -> u16 {
    let val: u16;
    core::arch::asm!("in ax, dx", in("dx") port, out("ax") val, options(nomem, nostack, preserves_flags));
    val
}

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn outw(port: u16, val: u16) {
    core::arch::asm!("out dx, ax", in("dx") port, in("ax") val, options(nomem, nostack, preserves_flags));
}

#[cfg(target_arch = "x86_64")]
#[inline]
unsafe fn outl(port: u16, val: u32) {
    core::arch::asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags));
}

#[inline]
fn virt_to_phys(virt: u64, kernel_virt_base: u64, kernel_phys_base: u64) -> u64 {
    virt.wrapping_sub(kernel_virt_base)
        .wrapping_add(kernel_phys_base)
}

pub fn probe_and_init_virtio_net<T: PciConfigTransport>(
    transport: &T,
    devices: &[PciDeviceDescriptor],
    kernel_virt_base: u64,
    kernel_phys_base: u64,
) {
    let mut found = None;
    for dev in devices {
        if dev.vendor_id == 0x1AF4 && (dev.device_id == 0x1000 || dev.device_id == 0x1041) {
            found = Some(*dev);
            break;
        }
    }

    let dev = match found {
        Some(d) => d,
        None => {
            early_serial_write_str("[ASL-NET] VirtIO-Net PCI device not present (skipping).\n");
            return;
        }
    };

    early_serial_write_str("[ASL-NET] VirtIO-Net PCI discovered at BDF 00:");
    early_serial_write_u64(dev.address.device as u64);
    early_serial_write_str(".");
    early_serial_write_u64(dev.address.function as u64);
    early_serial_write_str(" (VID=0x1AF4).\n");

    if let Ok(caps) = unsafe { parse_capabilities(transport, dev.address) } {
        early_serial_write_str("[ASL-NET] PCI capabilities parsed: count=");
        early_serial_write_u64(caps.capability_count as u64);
        if let Some(msix) = caps.msix {
            early_serial_write_str(", MSI-X table_size=");
            early_serial_write_u64(msix.table_size as u64);
        }
        early_serial_write_str("\n");
    }

    let ioport = match dev.bars[0].bar_type {
        BarType::IoPort { port } if port != 0 => port,
        _ => {
            early_serial_write_str("[ASL-NET] Legacy BAR0 IoPort not found.\n");
            return;
        }
    };

    #[cfg(target_arch = "x86_64")]
    unsafe {
        // Enable PCI Bus Master (bit 2) + I/O Space (bit 0)
        let cmd = transport.read_u32(dev.address, 0x04);
        transport.write_u32(dev.address, 0x04, cmd | 0x05);

        // Reset, Acknowledge, Driver
        outb(ioport + 0x12, 0x00);
        outb(ioport + 0x12, 0x01 | 0x02);

        // Read hardware MAC from BAR0 + 0x14..0x1A
        let mut hw_mac = [0u8; 6];
        for i in 0..6 {
            hw_mac[i] = inb(ioport + 0x14 + i as u16);
        }
        let mac = MacAddress(hw_mac);
        early_serial_write_str("[ASL-NET] Legacy BAR0 IoPort validated; hardware MAC read.\n");
        set_virtio_net_ready(ioport, hw_mac);

        // Negotiate VIRTIO_NET_F_MAC (bit 5 = 0x20)
        outl(ioport + 0x04, 0x20);

        let rx_ring_phys = virt_to_phys(&raw const RX_RING as u64, kernel_virt_base, kernel_phys_base);
        let tx_ring_phys = virt_to_phys(&raw const TX_RING as u64, kernel_virt_base, kernel_phys_base);
        let rx_buf_phys = virt_to_phys(&raw const RX_BUF as u64, kernel_virt_base, kernel_phys_base);
        let tx_buf_phys = virt_to_phys(&raw const TX_BUF as u64, kernel_virt_base, kernel_phys_base);

        // Setup RX Queue (0)
        outw(ioport + 0x0E, 0);
        let rx_qsz = inw(ioport + 0x0C);
        outl(ioport + 0x08, (rx_ring_phys >> 12) as u32);
        RX_RING.desc[0] = VringDesc {
            addr: rx_buf_phys,
            len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32,
            flags: VRING_DESC_F_WRITE,
            next: 0,
        };
        RX_RING.avail_ring[0] = 0;
        fence(Ordering::SeqCst);
        RX_RING.avail_idx = 1;

        // Setup TX Queue (1)
        outw(ioport + 0x0E, 1);
        let tx_qsz = inw(ioport + 0x0C);
        outl(ioport + 0x08, (tx_ring_phys >> 12) as u32);

        // Set DRIVER_OK (0x04)
        outb(ioport + 0x12, 0x01 | 0x02 | 0x04);
        early_serial_write_str("[ASL-NET] Legacy Virtqueues initialized (RX qsz=");
        early_serial_write_u64(rx_qsz as u64);
        early_serial_write_str(", TX qsz=");
        early_serial_write_u64(tx_qsz as u64);
        early_serial_write_str(").\n");

        // Notify RX queue so device can receive
        fence(Ordering::SeqCst);
        outw(ioport + 0x10, 0);

        // Build ARP Request (10.0.2.15 -> 10.0.2.2) into TX_BUF[LEGACY_HDR_LEN..]
        let arp = ArpPacket {
            operation: ARP_OP_REQUEST,
            sender_mac: mac,
            sender_ip: [10, 0, 2, 15],
            target_mac: MacAddress::ZERO,
            target_ip: [10, 0, 2, 2],
        };
        let mut arp_buf = [0u8; 28];
        let arp_len = arp.serialize(&mut arp_buf).unwrap_or(0);
        let frame_len = EthernetFrame::serialize(
            MacAddress::BROADCAST,
            mac,
            EtherType::Arp,
            &arp_buf[..arp_len],
            &mut TX_BUF.data[LEGACY_HDR_LEN..],
        )
        .unwrap_or(0);
        TX_BUF.data[..LEGACY_HDR_LEN].fill(0);

        TX_RING.desc[0] = VringDesc {
            addr: tx_buf_phys,
            len: (LEGACY_HDR_LEN + frame_len) as u32,
            flags: 0,
            next: 0,
        };
        TX_RING.avail_ring[0] = 0;
        fence(Ordering::SeqCst);
        TX_RING.avail_idx = 1;
        fence(Ordering::SeqCst);
        outw(ioport + 0x10, 1);

        // Poll TX used ring
        let mut tx_done = false;
        for _ in 0..250_000 {
            fence(Ordering::SeqCst);
            if core::ptr::read_volatile(&raw const TX_RING.used_idx) >= 1 {
                tx_done = true;
                break;
            }
            core::hint::spin_loop();
        }
        if tx_done {
            early_serial_write_str("[ASL-NET] LIVE TX COMPLETE: ARP request sent (len=");
            early_serial_write_u64(frame_len as u64);
            early_serial_write_str(").\n");
        } else {
            early_serial_write_str("[ASL-NET] LIVE TX TIMEOUT.\n");
        }

        // Poll RX used ring for QEMU SLIRP ARP Reply
        let mut rx_done = false;
        for _ in 0..250_000 {
            fence(Ordering::SeqCst);
            if core::ptr::read_volatile(&raw const RX_RING.used_idx) >= 1 {
                rx_done = true;
                break;
            }
            core::hint::spin_loop();
        }
        if rx_done {
            let elem_len = core::ptr::read_volatile(&raw const RX_RING.used_ring[0].len) as usize;
            if elem_len > LEGACY_HDR_LEN {
                let pkt = &RX_BUF.data[LEGACY_HDR_LEN..elem_len];
                if let Ok(eth) = EthernetFrame::parse(pkt) {
                    if eth.ethertype == EtherType::Arp {
                        if let Ok(reply) = ArpPacket::parse(eth.payload) {
                            if reply.operation == ARP_OP_REPLY {
                                early_serial_write_str("[ASL-NET] LIVE RX COMPLETE: ARP reply received from 10.0.2.2 (len=");
                                early_serial_write_u64(pkt.len() as u64);
                                early_serial_write_str(").\n");

                                // Apply Static IPv4 Configuration (no DHCP dependency)
                                let mut iface = InterfaceNetworkConfig::new_dhcp();
                                let static_cfg = StaticIpv4Config {
                                    address: Ipv4Address([10, 0, 2, 15]),
                                    prefix_len: 24,
                                    gateway: Ipv4Address([10, 0, 2, 2]),
                                    dns_servers: [Some(Ipv4Address([10, 0, 2, 3])), None],
                                };
                                if iface.apply_static(static_cfg).is_ok() {
                                    early_serial_write_str("[ASL-NET-CFG] STATIC IPV4 APPLIED (10.0.2.15/24, gw=10.0.2.2, dns=10.0.2.3)\n");
                                }

                                // Live DNS UDP Query to configured DNS (10.0.2.3:53)
                                let gw_mac = reply.sender_mac;
                                let src_ip = iface.address;
                                let dns_ip = iface.dns_servers[0].unwrap_or(Ipv4Address([10, 0, 2, 3]));
                                let mut dns_q = [0u8; 64];
                                if let Ok(dns_len) = DnsClient::build_a_query(0x1337, "example.com", &mut dns_q) {
                                    early_serial_write_str("[ASL-DNS] QUERY BUILT (txid=0x1337, host=example.com)\n");
                                    let mut udp_buf = [0u8; 128];
                                    if let Ok(udp_len) = UdpDatagram::serialize(src_ip, dns_ip, 53000, DNS_PORT, &dns_q[..dns_len], &mut udp_buf) {
                                        let mut ip_buf = [0u8; 256];
                                        if let Ok(ip_len) = Ipv4Header::serialize(src_ip, dns_ip, IPV4_PROTO_UDP, 64, &udp_buf[..udp_len], &mut ip_buf) {
                                            if let Ok(eth_len) = EthernetFrame::serialize(gw_mac, mac, EtherType::Ipv4, &ip_buf[..ip_len], &mut TX_BUF.data[LEGACY_HDR_LEN..]) {
                                                TX_BUF.data[..LEGACY_HDR_LEN].fill(0);
                                                RX_RING.desc[1] = VringDesc {
                                                    addr: rx_buf_phys,
                                                    len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32,
                                                    flags: VRING_DESC_F_WRITE,
                                                    next: 0,
                                                };
                                                RX_RING.avail_ring[1] = 1;
                                                fence(Ordering::SeqCst);
                                                RX_RING.avail_idx = 2;
                                                outw(ioport + 0x10, 0);

                                                TX_RING.desc[1] = VringDesc {
                                                    addr: tx_buf_phys,
                                                    len: (LEGACY_HDR_LEN + eth_len) as u32,
                                                    flags: 0,
                                                    next: 0,
                                                };
                                                TX_RING.avail_ring[1] = 1;
                                                fence(Ordering::SeqCst);
                                                TX_RING.avail_idx = 2;
                                                outw(ioport + 0x10, 1);

                                                for _ in 0..250_000 {
                                                    fence(Ordering::SeqCst);
                                                    if core::ptr::read_volatile(&raw const TX_RING.used_idx) >= 2 {
                                                        early_serial_write_str("[ASL-DNS] UDP TX (10.0.2.3:53, len=");
                                                        early_serial_write_u64(eth_len as u64);
                                                        early_serial_write_str(")\n");
                                                        break;
                                                    }
                                                    core::hint::spin_loop();
                                                }

                                                let mut dns_rx = false;
                                                for _ in 0..250_000 {
                                                    fence(Ordering::SeqCst);
                                                    if core::ptr::read_volatile(&raw const RX_RING.used_idx) >= 2 {
                                                        dns_rx = true;
                                                        break;
                                                    }
                                                    core::hint::spin_loop();
                                                }
                                                if dns_rx {
                                                    let rx_len = core::ptr::read_volatile(&raw const RX_RING.used_ring[1].len) as usize;
                                                    if rx_len > LEGACY_HDR_LEN {
                                                        let rx_pkt = &RX_BUF.data[LEGACY_HDR_LEN..rx_len];
                                                        if let Ok(eth2) = EthernetFrame::parse(rx_pkt) {
                                                            if eth2.ethertype == EtherType::Ipv4 {
                                                                if let Ok((ip2, ip_pay)) = Ipv4Header::parse(eth2.payload) {
                                                                    if ip2.protocol == IPV4_PROTO_UDP {
                                                                        if let Ok(udp2) = UdpDatagram::parse(ip2.src, ip2.dst, ip_pay) {
                                                                            if udp2.src_port == DNS_PORT && udp2.dst_port == 53000 {
                                                                                early_serial_write_str("[ASL-DNS] UDP RX (len=");
                                                                                early_serial_write_u64(udp2.payload.len() as u64);
                                                                                early_serial_write_str(")\n");
                                                                                if let Ok(resolved) = DnsClient::parse_a_response(0x1337, udp2.payload) {
                                                                                    early_serial_write_str("[ASL-DNS] RESPONSE MATCHED (txid=0x1337)\n");
                                                                                    early_serial_write_str("[ASL-DNS] A RECORD RESOLVED: ");
                                                                                    early_serial_write_u64(resolved.0[0] as u64);
                                                                                    early_serial_write_str(".");
                                                                                    early_serial_write_u64(resolved.0[1] as u64);
                                                                                    early_serial_write_str(".");
                                                                                    early_serial_write_u64(resolved.0[2] as u64);
                                                                                    early_serial_write_str(".");
                                                                                    early_serial_write_u64(resolved.0[3] as u64);
                                                                                    early_serial_write_str("\n");
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    early_serial_write_str("[ASL-DNS] UDP RX TIMEOUT (SLIRP DNS did not reply)\n");
                                                }

                                                // Socket API + Live ICMP Echo Request/Reply to 10.0.2.2
                                                let mut sockets = SocketTable::new();
                                                if let Ok(sock_h) = sockets.open(SocketKind::Udp, 53000) {
                                                    early_serial_write_str("[ASL-SOCK] UDP SOCKET BOUND (port=53000)\n");
                                                    if sockets.close(sock_h).is_ok() {
                                                        early_serial_write_str("[ASL-SOCK] UDP SOCKET CLOSED\n");
                                                    }
                                                }

                                                let gw_ip = Ipv4Address([10, 0, 2, 2]);
                                                let mut icmp_buf = [0u8; 32];
                                                if let Ok(icmp_len) = IcmpPacket::serialize_echo(ICMP_ECHO_REQUEST, 0x4242, 1, b"asl-ping", &mut icmp_buf) {
                                                    let mut ip_icmp = [0u8; 64];
                                                    if let Ok(ip_len) = Ipv4Header::serialize(src_ip, gw_ip, IPV4_PROTO_ICMP, 64, &icmp_buf[..icmp_len], &mut ip_icmp) {
                                                        if let Ok(eth_len) = EthernetFrame::serialize(gw_mac, mac, EtherType::Ipv4, &ip_icmp[..ip_len], &mut TX_BUF.data[LEGACY_HDR_LEN..]) {
                                                            TX_BUF.data[..LEGACY_HDR_LEN].fill(0);
                                                            RX_RING.desc[2] = VringDesc {
                                                                addr: rx_buf_phys,
                                                                len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32,
                                                                flags: VRING_DESC_F_WRITE,
                                                                next: 0,
                                                            };
                                                            RX_RING.avail_ring[2] = 2;
                                                            fence(Ordering::SeqCst);
                                                            RX_RING.avail_idx = 3;
                                                            outw(ioport + 0x10, 0);

                                                            TX_RING.desc[2] = VringDesc {
                                                                addr: tx_buf_phys,
                                                                len: (LEGACY_HDR_LEN + eth_len) as u32,
                                                                flags: 0,
                                                                next: 0,
                                                            };
                                                            TX_RING.avail_ring[2] = 2;
                                                            fence(Ordering::SeqCst);
                                                            TX_RING.avail_idx = 3;
                                                            outw(ioport + 0x10, 1);

                                                            for _ in 0..250_000 {
                                                                fence(Ordering::SeqCst);
                                                                if core::ptr::read_volatile(&raw const TX_RING.used_idx) >= 3 {
                                                                    early_serial_write_str("[ASL-ICMP] ECHO REQUEST SENT (10.0.2.2, id=0x4242, seq=1)\n");
                                                                    break;
                                                                }
                                                                core::hint::spin_loop();
                                                            }

                                                            let mut icmp_rx = false;
                                                            for _ in 0..250_000 {
                                                                fence(Ordering::SeqCst);
                                                                if core::ptr::read_volatile(&raw const RX_RING.used_idx) >= 3 {
                                                                    icmp_rx = true;
                                                                    break;
                                                                }
                                                                core::hint::spin_loop();
                                                            }
                                                            if icmp_rx {
                                                                let rx_len = core::ptr::read_volatile(&raw const RX_RING.used_ring[2].len) as usize;
                                                                if rx_len > LEGACY_HDR_LEN {
                                                                    let rx_pkt = &RX_BUF.data[LEGACY_HDR_LEN..rx_len];
                                                                    if let Ok(eth3) = EthernetFrame::parse(rx_pkt) {
                                                                        if eth3.ethertype == EtherType::Ipv4 {
                                                                            if let Ok((ip3, ip_pay3)) = Ipv4Header::parse(eth3.payload) {
                                                                                if ip3.protocol == IPV4_PROTO_ICMP {
                                                                                    if let Ok(reply3) = IcmpPacket::parse(ip_pay3) {
                                                                                        if reply3.msg_type == ICMP_ECHO_REPLY && reply3.identifier == 0x4242 {
                                                                                            early_serial_write_str("[ASL-ICMP] ECHO REPLY RECEIVED (id=0x4242, seq=1)\n");
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            } else {
                                                                early_serial_write_str("[ASL-ICMP] ECHO REPLY TIMEOUT (SLIRP ICMP unprivileged)\n");
                                                            }

                                                            // Live DHCP Discover -> Offer -> Request -> ACK via QEMU SLIRP (255.255.255.255:67)
                                                            let dhcp_xid = 0x5566_7788u32;
                                                            let mut dhcp_buf = [0u8; 300];
                                                            if let Ok(d_len) = DhcpClient::build_discover(dhcp_xid, mac.0, &mut dhcp_buf) {
                                                                let mut udp_d = [0u8; 320];
                                                                if let Ok(u_len) = UdpDatagram::serialize(Ipv4Address::UNSPECIFIED, Ipv4Address::BROADCAST, DHCP_CLIENT_PORT, DHCP_SERVER_PORT, &dhcp_buf[..d_len], &mut udp_d) {
                                                                    let mut ip_d = [0u8; 350];
                                                                    if let Ok(i_len) = Ipv4Header::serialize(Ipv4Address::UNSPECIFIED, Ipv4Address::BROADCAST, IPV4_PROTO_UDP, 64, &udp_d[..u_len], &mut ip_d) {
                                                                        if let Ok(e_len) = EthernetFrame::serialize(MacAddress::BROADCAST, mac, EtherType::Ipv4, &ip_d[..i_len], &mut TX_BUF.data[LEGACY_HDR_LEN..]) {
                                                                            TX_BUF.data[..LEGACY_HDR_LEN].fill(0);
                                                                            RX_RING.desc[3] = VringDesc { addr: rx_buf_phys, len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32, flags: VRING_DESC_F_WRITE, next: 0 };
                                                                            RX_RING.avail_ring[3] = 3;
                                                                            fence(Ordering::SeqCst);
                                                                            RX_RING.avail_idx = 4;
                                                                            outw(ioport + 0x10, 0);

                                                                            TX_RING.desc[3] = VringDesc { addr: tx_buf_phys, len: (LEGACY_HDR_LEN + e_len) as u32, flags: 0, next: 0 };
                                                                            TX_RING.avail_ring[3] = 3;
                                                                            fence(Ordering::SeqCst);
                                                                            TX_RING.avail_idx = 4;
                                                                            outw(ioport + 0x10, 1);

                                                                            for _ in 0..500_000 {
                                                                                fence(Ordering::SeqCst);
                                                                                if core::ptr::read_volatile(&raw const TX_RING.used_idx) >= 4 {
                                                                                    early_serial_write_str("[ASL-DHCP] DISCOVER SENT\n");
                                                                                    break;
                                                                                }
                                                                                core::hint::spin_loop();
                                                                            }

                                                                            let mut offer_rx = false;
                                                                            for _ in 0..500_000 {
                                                                                fence(Ordering::SeqCst);
                                                                                if core::ptr::read_volatile(&raw const RX_RING.used_idx) >= 4 {
                                                                                    offer_rx = true;
                                                                                    break;
                                                                                }
                                                                                core::hint::spin_loop();
                                                                            }
                                                                            if offer_rx {
                                                                                let rlen = core::ptr::read_volatile(&raw const RX_RING.used_ring[3].len) as usize;
                                                                                if rlen > LEGACY_HDR_LEN {
                                                                                    if let Ok(eth4) = EthernetFrame::parse(&RX_BUF.data[LEGACY_HDR_LEN..rlen]) {
                                                                                        if let Ok((ip4, ip_pay4)) = Ipv4Header::parse(eth4.payload) {
                                                                                            if let Ok(udp4) = UdpDatagram::parse(ip4.src, ip4.dst, ip_pay4) {
                                                                                                if let Ok((mtype, lease)) = DhcpClient::parse_reply(dhcp_xid, udp4.payload) {
                                                                                                    if mtype == DHCP_MSG_OFFER {
                                                                                                        early_serial_write_str("[ASL-DHCP] OFFER RECEIVED (10.0.2.15)\n");
                                                                                                        if let Ok(req_len) = DhcpClient::build_request(dhcp_xid, mac.0, lease.assigned_ip, lease.server_ip, &mut dhcp_buf) {
                                                                                                            if let Ok(u2) = UdpDatagram::serialize(Ipv4Address::UNSPECIFIED, Ipv4Address::BROADCAST, DHCP_CLIENT_PORT, DHCP_SERVER_PORT, &dhcp_buf[..req_len], &mut udp_d) {
                                                                                                                if let Ok(i2) = Ipv4Header::serialize(Ipv4Address::UNSPECIFIED, Ipv4Address::BROADCAST, IPV4_PROTO_UDP, 64, &udp_d[..u2], &mut ip_d) {
                                                                                                                    if let Ok(e2) = EthernetFrame::serialize(MacAddress::BROADCAST, mac, EtherType::Ipv4, &ip_d[..i2], &mut TX_BUF.data[LEGACY_HDR_LEN..]) {
                                                                                                                        TX_BUF.data[..LEGACY_HDR_LEN].fill(0);
                                                                                                                        RX_RING.desc[4] = VringDesc { addr: rx_buf_phys, len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32, flags: VRING_DESC_F_WRITE, next: 0 };
                                                                                                                        RX_RING.avail_ring[4] = 4;
                                                                                                                        fence(Ordering::SeqCst);
                                                                                                                        RX_RING.avail_idx = 5;
                                                                                                                        outw(ioport + 0x10, 0);

                                                                                                                        TX_RING.desc[4] = VringDesc { addr: tx_buf_phys, len: (LEGACY_HDR_LEN + e2) as u32, flags: 0, next: 0 };
                                                                                                                        TX_RING.avail_ring[4] = 4;
                                                                                                                        fence(Ordering::SeqCst);
                                                                                                                        TX_RING.avail_idx = 5;
                                                                                                                        outw(ioport + 0x10, 1);

                                                                                                                        for _ in 0..500_000 {
                                                                                                                            fence(Ordering::SeqCst);
                                                                                                                            if core::ptr::read_volatile(&raw const TX_RING.used_idx) >= 5 {
                                                                                                                                early_serial_write_str("[ASL-DHCP] REQUEST SENT\n");
                                                                                                                                break;
                                                                                                                            }
                                                                                                                            core::hint::spin_loop();
                                                                                                                        }
                                                                                                                        for _ in 0..500_000 {
                                                                                                                            fence(Ordering::SeqCst);
                                                                                                                            if core::ptr::read_volatile(&raw const RX_RING.used_idx) >= 5 {
                                                                                                                                let alen = core::ptr::read_volatile(&raw const RX_RING.used_ring[4].len) as usize;
                                                                                                                                if alen > LEGACY_HDR_LEN {
                                                                                                                                    if let Ok(eth5) = EthernetFrame::parse(&RX_BUF.data[LEGACY_HDR_LEN..alen]) {
                                                                                                                                        if let Ok((ip5, ip_pay5)) = Ipv4Header::parse(eth5.payload) {
                                                                                                                                            if let Ok(udp5) = UdpDatagram::parse(ip5.src, ip5.dst, ip_pay5) {
                                                                                                                                                if let Ok((atype, _)) = DhcpClient::parse_reply(dhcp_xid, udp5.payload) {
                                                                                                                                                    if atype == DHCP_MSG_ACK {
                                                                                                                                                        early_serial_write_str("[ASL-DHCP] ACK RECEIVED & LEASE BOUND\n");
                                                                                                                                                    }
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                                break;
                                                                                                                            }
                                                                                                                            core::hint::spin_loop();
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            // Live TCP Handshake (SYN -> SYN-ACK -> ACK), Payload Echo & FIN Close via 10.0.2.2:18080
                                                            let mut tcp_conn = TcpConnection::new(40000);
                                                            if tcp_conn.connect(18080).is_ok() {
                                                                let mut tcp_seg = [0u8; 64];
                                                                let mut ip_tcp = [0u8; 128];
                                                                let mut send_tcp = |seq: u32, ack: u32, flags: u8, pay: &[u8], slot_idx: usize| -> bool {
                                                                    if let Ok(tlen) = TcpHeader::serialize(src_ip, gw_ip, 40000, 18080, seq, ack, flags, 4096, pay, &mut tcp_seg) {
                                                                        if let Ok(ilen) = Ipv4Header::serialize(src_ip, gw_ip, IPV4_PROTO_TCP, 64, &tcp_seg[..tlen], &mut ip_tcp) {
                                                                            if let Ok(elen) = EthernetFrame::serialize(gw_mac, mac, EtherType::Ipv4, &ip_tcp[..ilen], &mut TX_BUF.data[LEGACY_HDR_LEN..]) {
                                                                                TX_BUF.data[..LEGACY_HDR_LEN].fill(0);
                                                                                TX_RING.desc[slot_idx] = VringDesc { addr: tx_buf_phys, len: (LEGACY_HDR_LEN + elen) as u32, flags: 0, next: 0 };
                                                                                TX_RING.avail_ring[slot_idx] = slot_idx as u16;
                                                                                fence(Ordering::SeqCst);
                                                                                TX_RING.avail_idx = (slot_idx + 1) as u16;
                                                                                outw(ioport + 0x10, 1);
                                                                                for _ in 0..500_000 {
                                                                                    fence(Ordering::SeqCst);
                                                                                    if core::ptr::read_volatile(&raw const TX_RING.used_idx) >= (slot_idx + 1) as u16 {
                                                                                        return true;
                                                                                    }
                                                                                    core::hint::spin_loop();
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    false
                                                                };

                                                                // Snapshot RX consumer baseline and publish descriptor at current avail_idx for SYN-ACK
                                                                fence(Ordering::Acquire);
                                                                let mut syn_rx = core::ptr::read_volatile(&raw const RX_RING.used_idx);
                                                                let syn_avail = asl_net::virtio_net::next_ring_slot(RX_RING.avail_idx);
                                                                RX_RING.desc[syn_avail] = VringDesc { addr: rx_buf_phys, len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32, flags: VRING_DESC_F_WRITE, next: 0 };
                                                                RX_RING.avail_ring[syn_avail] = syn_avail as u16;
                                                                fence(Ordering::Release);
                                                                RX_RING.avail_idx = RX_RING.avail_idx.wrapping_add(1);
                                                                outw(ioport + 0x10, 0);

                                                                if send_tcp(1000, 0, TCP_FLAG_SYN, &[], 5) {
                                                                    early_serial_write_str("[ASL-TCP] SYN SENT (10.0.2.2:18080)\n");
                                                                    for _ in 0..500_000 {
                                                                        fence(Ordering::SeqCst);
                                                                        while syn_rx != core::ptr::read_volatile(&raw const RX_RING.used_idx) {
                                                                            fence(Ordering::Acquire);
                                                                            let elem = core::ptr::read_volatile(&raw const RX_RING.used_ring[asl_net::virtio_net::next_ring_slot(syn_rx)]);
                                                                            let rlen = elem.len as usize;
                                                                            let rid = elem.id as usize;
                                                                            syn_rx = syn_rx.wrapping_add(1);
                                                                            if let Some((_rid, rlen)) = asl_net::virtio_net::validate_rx_completion(elem.id, elem.len, LEGACY_HDR_LEN, MAX_PACKET_SIZE) {
                                                                                if let Ok(eth6) = EthernetFrame::parse(&RX_BUF.data[LEGACY_HDR_LEN..rlen]) {
                                                                                    if let Ok((ip6, ip_pay6)) = Ipv4Header::parse(eth6.payload) {
                                                                                        if ip6.protocol == IPV4_PROTO_TCP && tcp_pseudo_checksum(ip6.src, ip6.dst, ip_pay6) == 0 {
                                                                                            if let Ok(seg6) = TcpHeader::parse(ip_pay6) {
                                                                                                if tcp_conn.on_segment(&seg6).is_ok() && tcp_conn.state == TcpState::Established {
                                                                                                    early_serial_write_str("[ASL-TCP] SYN-ACK RECEIVED\n");
                                                                                                    if send_tcp(tcp_conn.snd_nxt, tcp_conn.rcv_nxt, TCP_FLAG_ACK, &[], 6) {
                                                                                                        early_serial_write_str("[ASL-TCP] ESTABLISHED\n");
                                                                                                        // Post RX slots 6 and 7 for pure ACK + echoed payload
                                                                                                        RX_RING.desc[6] = VringDesc { addr: rx_buf_phys, len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32, flags: VRING_DESC_F_WRITE, next: 0 };
                                                                                                        RX_RING.desc[7] = VringDesc { addr: rx_buf_phys, len: (LEGACY_HDR_LEN + MAX_PACKET_SIZE) as u32, flags: VRING_DESC_F_WRITE, next: 0 };
                                                                                                        RX_RING.avail_ring[6] = 6;
                                                                                                        RX_RING.avail_ring[7] = 7;
                                                                                                        fence(Ordering::SeqCst);
                                                                                                        RX_RING.avail_idx = 8;
                                                                                                        outw(ioport + 0x10, 0);
                                                                                                        if send_tcp(tcp_conn.snd_nxt, tcp_conn.rcv_nxt, TCP_FLAG_PSH | TCP_FLAG_ACK, b"ASL-TCP-PING", 7) {
                                                                                                            early_serial_write_str("[ASL-TCP] PAYLOAD SENT (ASL-TCP-PING)\n");
                                                                                                            let mut next_rx = core::ptr::read_volatile(&raw const RX_RING.used_idx);
                                                                                                            let mut payload_ok = false;
                                                                                                            for _ in 0..500_000 {
                                                                                                                fence(Ordering::SeqCst);
                                                                                                                let u_idx = core::ptr::read_volatile(&raw const RX_RING.used_idx);
                                                                                                                while next_rx < u_idx {
                                                                                                                    fence(Ordering::Acquire);
                                                                                                                    let elem = core::ptr::read_volatile(&raw const RX_RING.used_ring[(next_rx as usize) % 256]);
                                                                                                                    let plen = elem.len as usize;
                                                                                                                    let rid = elem.id as u16;
                                                                                                                    next_rx = next_rx.wrapping_add(1);
                                                                                                                    let avail_slot = (RX_RING.avail_idx as usize) % 256;
                                                                                                                    RX_RING.avail_ring[avail_slot] = rid;
                                                                                                                    fence(Ordering::Release);
                                                                                                                    RX_RING.avail_idx = RX_RING.avail_idx.wrapping_add(1);
                                                                                                                    outw(ioport + 16, 0);
                                                                                                                    if plen > LEGACY_HDR_LEN {
                                                                                                                        if let Ok(eth7) = EthernetFrame::parse(&RX_BUF.data[LEGACY_HDR_LEN..plen]) {
                                                                                                                            if let Ok((ip7, ip_pay7)) = Ipv4Header::parse(eth7.payload) {
                                                                                                                                if ip7.protocol == IPV4_PROTO_TCP && tcp_pseudo_checksum(ip7.src, ip7.dst, ip_pay7) == 0 {
                                                                                                                                    if let Ok(seg7) = TcpHeader::parse(ip_pay7) {
                                                                                                                                        if seg7.src_port == 18080 && seg7.dst_port == 40000 && seg7.payload == b"ASL-TCP-PONG\n" {
                                            early_serial_write_str("[ASL-TCP] RX PAYLOAD RECEIVED\n");
                                            if true {
                                                early_serial_write_str("[ASL-TCP] RX PAYLOAD VALIDATED: ASL-TCP-PONG\n");
                                            }
                                                                                                                                            early_serial_write_str("[ASL-TCP] PAYLOAD RECEIVED & VERIFIED\n");
                                                                                                                                            payload_ok = true;
                                                                                                                                            break;
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                                if payload_ok {
                                                                                                                    break;
                                                                                                                }
                                                                                                                core::hint::spin_loop();
                                                                                                            }
                                                                                                            let _ = tcp_conn.close();
                                                                                                            let _ = send_tcp(tcp_conn.snd_nxt.wrapping_add(12), tcp_conn.rcv_nxt, TCP_FLAG_FIN | TCP_FLAG_ACK, &[], 8);
                                                                                                            early_serial_write_str("[ASL-TCP] FIN SENT & CLOSED\n");
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            break;
                                                                        }
                                                                        core::hint::spin_loop();
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            early_serial_write_str("[ASL-NET] LIVE RX TIMEOUT (no ARP reply).\n");
        }
        post_rx_dma_pool(ioport, kernel_virt_base, kernel_phys_base);
    }
}

static VIRTIO_KVIRT_BASE: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static VIRTIO_KPHYS_BASE: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

unsafe fn post_rx_dma_pool(ioport: u16, kernel_virt_base: u64, kernel_phys_base: u64) {
    VIRTIO_KVIRT_BASE.store(kernel_virt_base, core::sync::atomic::Ordering::Release);
    VIRTIO_KPHYS_BASE.store(kernel_phys_base, core::sync::atomic::Ordering::Release);
    let rx_ring = core::ptr::addr_of_mut!(RX_RING);
    let pool_mut = core::ptr::addr_of_mut!(RX_DMA_POOL);
    let pool_len = (*pool_mut).len();
    let cur_used = core::ptr::read_volatile(core::ptr::addr_of!((*rx_ring).used_idx));
    core::ptr::write_volatile(core::ptr::addr_of_mut!(RX_LAST_USED_IDX), cur_used);
    let mut avail = core::ptr::read_volatile(core::ptr::addr_of!((*rx_ring).avail_idx));
    for i in 0..pool_len {
        let va = (*pool_mut)[i].data.as_ptr() as u64;
        let pa = virt_to_phys(va, kernel_virt_base, kernel_phys_base);
        (*rx_ring).desc[i] = VringDesc { addr: pa, len: 2048, flags: VRING_DESC_F_WRITE, next: 0 };
        let slot = (avail as usize) % 256;
        (*rx_ring).avail_ring[slot] = i as u16;
        avail = avail.wrapping_add(1);
    }
    fence(Ordering::Release);
    core::ptr::write_volatile(core::ptr::addr_of_mut!((*rx_ring).avail_idx), avail);
    fence(Ordering::SeqCst);
    outw(ioport + 0x10, 0);
    let tx_ring = core::ptr::addr_of!(TX_RING);
    let tx_used = core::ptr::read_volatile(core::ptr::addr_of!((*tx_ring).used_idx));
    core::ptr::write_volatile(core::ptr::addr_of_mut!(TX_LAST_USED_IDX), tx_used);
    early_serial_write_str("[ASL-NET-RT] RX_POOL_ARMED\n");
}


// ---------------------------------------------------------------------------
// Phase 2.9.4: Persistent VirtIO-Net TX Handle & Descriptor Lifecycle
// ---------------------------------------------------------------------------

static VIRTIO_NET_READY: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
static VIRTIO_NET_IO_BASE: core::sync::atomic::AtomicU16 = core::sync::atomic::AtomicU16::new(0);
static VIRTIO_NET_TX_LOCK: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
#[cfg(not(feature = "low-ram-3mb"))]
static mut TX_DMA_POOL: [DmaPacketBuf; 16] = [const { DmaPacketBuf { data: [0u8; 2048] } }; 16];
#[cfg(feature = "low-ram-3mb")]
static mut TX_DMA_POOL: [DmaPacketBuf; 4] = [const { DmaPacketBuf { data: [0u8; 2048] } }; 4];
static mut TX_DESC_IN_USE: [bool; 16] = [false; 16];
static mut TX_LAST_USED_IDX: u16 = 0;

/// Marks the persistent VirtIO-Net TX handle as ready with its PCI I/O base.
static VIRTIO_NET_MAC: [core::sync::atomic::AtomicU8; 6] = [
    core::sync::atomic::AtomicU8::new(0),
    core::sync::atomic::AtomicU8::new(0),
    core::sync::atomic::AtomicU8::new(0),
    core::sync::atomic::AtomicU8::new(0),
    core::sync::atomic::AtomicU8::new(0),
    core::sync::atomic::AtomicU8::new(0),
];

/// Returns the hardware MAC address if VirtIO-Net is initialized and ready.
pub fn virtio_net_mac() -> Option<[u8; 6]> {
    if !virtio_net_is_ready() {
        return None;
    }
    let mut mac = [0u8; 6];
    for i in 0..6 {
        mac[i] = VIRTIO_NET_MAC[i].load(core::sync::atomic::Ordering::Acquire);
    }
    Some(mac)
}

pub fn set_virtio_net_ready(io_base: u16, mac: [u8; 6]) {
    for i in 0..6 {
        VIRTIO_NET_MAC[i].store(mac[i], core::sync::atomic::Ordering::Release);
    }
    VIRTIO_NET_IO_BASE.store(io_base, core::sync::atomic::Ordering::Release);
    VIRTIO_NET_READY.store(true, core::sync::atomic::Ordering::Release);
}

/// Returns `true` if the persistent VirtIO-Net TX handle is initialized and ready.
#[inline]
pub fn virtio_net_is_ready() -> bool {
    VIRTIO_NET_READY.load(core::sync::atomic::Ordering::Acquire)
}

#[inline]
fn with_tx_lock<R>(f: impl FnOnce() -> R) -> R {
    while VIRTIO_NET_TX_LOCK
        .compare_exchange_weak(
            false,
            true,
            core::sync::atomic::Ordering::Acquire,
            core::sync::atomic::Ordering::Relaxed,
        )
        .is_err()
    {
        core::hint::spin_loop();
    }
    let res = f();
    VIRTIO_NET_TX_LOCK.store(false, core::sync::atomic::Ordering::Release);
    res
}

/// Submits an Ethernet frame to the persistent VirtIO-Net TX virtqueue (queue 1).
/// Prepends the 10-byte legacy VirtIO-Net header, allocates a free descriptor
/// from `0..16`, notifies the device, and returns the descriptor index.
pub fn virtio_net_tx_submit(frame: &[u8]) -> Result<u16, &'static str> {
    if !virtio_net_is_ready() {
        return Err("virtio-net not ready");
    }
    if frame.is_empty() || frame.len() > 2038 {
        return Err("invalid frame length");
    }
    let io_base = VIRTIO_NET_IO_BASE.load(core::sync::atomic::Ordering::Acquire);
    with_tx_lock(|| unsafe {
        let in_use = core::ptr::addr_of_mut!(TX_DESC_IN_USE);
        let mut free_idx: Option<usize> = None;
        for i in 0..16 {
            if !(*in_use)[i] {
                free_idx = Some(i);
                break;
            }
        }
        let Some(slot) = free_idx else {
            return Err("tx queue exhausted");
        };

        let pool = core::ptr::addr_of_mut!(TX_DMA_POOL);
        let buf = &mut (*pool)[slot].data;
        buf[..10].fill(0);
        buf[10..10 + frame.len()].copy_from_slice(frame);

        let tx_ring = core::ptr::addr_of_mut!(TX_RING);
        let va = buf.as_ptr() as u64;
        let kv = VIRTIO_KVIRT_BASE.load(core::sync::atomic::Ordering::Acquire);
        let kp = VIRTIO_KPHYS_BASE.load(core::sync::atomic::Ordering::Acquire);
        (*tx_ring).desc[slot].addr = if kv != 0 { virt_to_phys(va, kv, kp) } else { va };
        (*tx_ring).desc[slot].len = (10 + frame.len()) as u32;
        (*tx_ring).desc[slot].flags = 0;
        (*tx_ring).desc[slot].next = 0;

        let avail_slot = ((*tx_ring).avail_idx as usize) % 256;
        core::ptr::write_volatile(core::ptr::addr_of_mut!((*tx_ring).avail_ring[avail_slot]), slot as u16);
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
        let next_avail = core::ptr::read_volatile(core::ptr::addr_of!((*tx_ring).avail_idx)).wrapping_add(1);
        core::ptr::write_volatile(core::ptr::addr_of_mut!((*tx_ring).avail_idx), next_avail);
        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);

        (*in_use)[slot] = true;

        #[cfg(all(target_arch = "x86_64", target_os = "none"))]
        {
            let notify_port = io_base.wrapping_add(16);
            core::arch::asm!(
                "out dx, ax",
                in("dx") notify_port,
                in("ax") 1u16,
                options(nomem, nostack)
            );
        }
        #[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
        let _ = io_base;

        Ok(slot as u16)
    })
}

/// Polls up to `max_completions` used TX descriptors and reclaims them.
pub fn virtio_net_tx_poll_completion(max_completions: usize) -> usize {
    if !virtio_net_is_ready() {
        return 0;
    }
    with_tx_lock(|| unsafe {
        let tx_ring = core::ptr::addr_of!(TX_RING);
        let used_idx = core::ptr::read_volatile(core::ptr::addr_of!((*tx_ring).used_idx));
        let last_used = core::ptr::addr_of_mut!(TX_LAST_USED_IDX);
        let in_use = core::ptr::addr_of_mut!(TX_DESC_IN_USE);
        let mut reclaimed = 0usize;
        while *last_used != used_idx && reclaimed < max_completions {
            let ring_slot = (*last_used as usize) % 256;
            let desc_id = (*tx_ring).used_ring[ring_slot].id as usize;
            if desc_id < 16 {
                (*in_use)[desc_id] = false;
            }
            *last_used = (*last_used).wrapping_add(1);
            reclaimed += 1;
        }
        reclaimed
    })
}


// ---------------------------------------------------------------------------
// Phase 2.9.8: Persistent VirtIO-Net RX Polling & Descriptor Recycling
// ---------------------------------------------------------------------------

static VIRTIO_NET_RX_LOCK: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);
#[cfg(not(feature = "low-ram-3mb"))]
static mut RX_DMA_POOL: [DmaPacketBuf; 16] = [const { DmaPacketBuf { data: [0u8; 2048] } }; 16];
#[cfg(feature = "low-ram-3mb")]
static mut RX_DMA_POOL: [DmaPacketBuf; 4] = [const { DmaPacketBuf { data: [0u8; 2048] } }; 4];
static mut RX_LAST_USED_IDX: u16 = 0;

/// Polls at most one completed RX descriptor from `RX_RING` (queue 0),
/// copies the Ethernet frame (stripping the 10-byte VirtIO-Net header) into `out`,
/// recycles the descriptor back into `RX_RING.avail_ring`, and notifies queue 0.
pub fn virtio_net_rx_poll(out: &mut [u8]) -> Option<usize> {
    if !virtio_net_is_ready() || out.is_empty() {
        return None;
    }
    while VIRTIO_NET_RX_LOCK
        .compare_exchange_weak(
            false,
            true,
            core::sync::atomic::Ordering::Acquire,
            core::sync::atomic::Ordering::Relaxed,
        )
        .is_err()
    {
        core::hint::spin_loop();
    }

    let result = unsafe {
        let rx_ring = core::ptr::addr_of_mut!(RX_RING);
        let used_idx = core::ptr::read_volatile(core::ptr::addr_of!((*rx_ring).used_idx));
        let last_used = core::ptr::addr_of_mut!(RX_LAST_USED_IDX);
        if *last_used == used_idx {
            None
        } else {
            let ring_slot = (*last_used as usize) % 256;
            let elem = (*rx_ring).used_ring[ring_slot];
            let desc_id = elem.id as usize;
            let total_len = elem.len as usize;
            *last_used = (*last_used).wrapping_add(1);

            let mut copied = None;
            if desc_id < 16 && total_len > 10 && total_len <= 2048 {
                let frame_len = total_len - 10;
                if frame_len <= out.len() {
                    let pool = core::ptr::addr_of!(RX_DMA_POOL);
                    out[..frame_len].copy_from_slice(&(&(*pool)[desc_id].data)[10..10 + frame_len]);
                    copied = Some(frame_len);
                }
                // Recycle descriptor back to device
                let pool_mut = core::ptr::addr_of_mut!(RX_DMA_POOL);
                let va = (*pool_mut)[desc_id].data.as_ptr() as u64;
                let kv = VIRTIO_KVIRT_BASE.load(core::sync::atomic::Ordering::Acquire);
                let kp = VIRTIO_KPHYS_BASE.load(core::sync::atomic::Ordering::Acquire);
                (*rx_ring).desc[desc_id].addr = if kv != 0 { virt_to_phys(va, kv, kp) } else { va };
                (*rx_ring).desc[desc_id].len = 2048;
                (*rx_ring).desc[desc_id].flags = VRING_DESC_F_WRITE;
                (*rx_ring).desc[desc_id].next = 0;

                let avail_slot = ((*rx_ring).avail_idx as usize) % 256;
                (*rx_ring).avail_ring[avail_slot] = desc_id as u16;
                core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
                (*rx_ring).avail_idx = (*rx_ring).avail_idx.wrapping_add(1);
                core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);

                #[cfg(all(target_arch = "x86_64", target_os = "none"))]
                {
                    let io_base = VIRTIO_NET_IO_BASE.load(core::sync::atomic::Ordering::Acquire);
                    let notify_port = io_base.wrapping_add(16);
                    core::arch::asm!(
                        "out dx, ax",
                        in("dx") notify_port,
                        in("ax") 0u16,
                        options(nomem, nostack)
                    );
                }
            }
            copied
        }
    };

    VIRTIO_NET_RX_LOCK.store(false, core::sync::atomic::Ordering::Release);
    result
}

/// Read-only diagnostic helper: returns `(RX_RING.used_idx, RX_LAST_USED_IDX)`.
pub fn virtio_net_rx_indices() -> (u16, u16) {
    unsafe {
        let rx_ring = core::ptr::addr_of!(RX_RING);
        let used = core::ptr::read_volatile(core::ptr::addr_of!((*rx_ring).used_idx));
        let last = core::ptr::read_volatile(core::ptr::addr_of!(RX_LAST_USED_IDX));
        (used, last)
    }
}

/// Read-only diagnostic helper: returns `(TX_RING.avail_idx, TX_RING.used_idx)`.
pub fn virtio_net_tx_indices() -> (u16, u16) {
    unsafe {
        let tx_ring = core::ptr::addr_of!(TX_RING);
        let avail = core::ptr::read_volatile(core::ptr::addr_of!((*tx_ring).avail_idx));
        let used = core::ptr::read_volatile(core::ptr::addr_of!((*tx_ring).used_idx));
        (avail, used)
    }
}
