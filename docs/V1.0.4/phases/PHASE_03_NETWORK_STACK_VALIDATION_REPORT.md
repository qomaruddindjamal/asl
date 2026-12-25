# ASL Kernel v1.0.4 — Phase 3 Network Stack Validation Report

**Mission ID:** `ASL-104-PHASE-03-VALIDATION`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Status:** **PARTIAL** (Unit-test validation complete; live QEMU `virtio-net-pci` kernel-core wiring pending)

---

## 1. Protocol-by-Protocol Validation (`asl-net` — 16/16 Unit Tests PASS)
- **Ethernet (`lib.rs`):** Frame length bounds, EtherType dispatch (`0x0800`/`0x0806`), MTU `1500` enforcement, oversize (`> 1500`) & truncated (`< 14`) rejection.
- **ARP (`arp.rs`):** Request/Reply roundtrip, malformed `htype`/`ptype` rejection, bounded `ArpCache` (`16` entries), TTL expiration & slot reclamation.
- **IPv4 (`ipv4.rs`):** IHL/total length/checksum validation, invalid version (`!= 4`) rejection, fragment rejection (`FragmentationUnsupported`), subnet matching.
- **ICMP (`icmp.rs`):** Echo Request/Reply roundtrip, truncated & bad-checksum rejection.
- **UDP (`udp.rs`):** Length bounds, IPv4 pseudo-header checksum, truncated & malformed length rejection.
- **TCP (`tcp.rs`):** SYN/SYN-ACK/ACK handshake, `Established` data RX, `FIN -> CloseWait`, `RST -> Closed`, RX buffer overflow (`ResourceExhausted`), invalid state transitions.
- **DHCP (`dhcp.rs`):** Discover/Offer/Request/Ack lifecycle, XID validation, lease renewal & expiration, retry timeout exhaustion.
- **Socket API (`socket.rs`):** Bounded `SocketTable` (`MAX_SOCKETS = 8`), port conflict (`PortInUse`), resource exhaustion (`ResourceExhausted`).
- **VirtIO-Net (`virtio_net.rs`):** `VirtioNetDevice` (`NetDevice`), `driver_ok` guard, 16-slot RX/TX ring exhaustion, `PacketTooLarge` & `BufferTooSmall` checks.

## 2. VirtIO-Net & QEMU Integration Gap
- `asl-net` is compiled and unit-tested (`16/16 PASS`), and `cargo check --target x86_64-unknown-none --workspace` passes.
- **Missing Integration Point:** `asl-kernel-core` does not yet attach `asl_net::virtio_net::VirtioNetDevice` to a live `virtio-net-pci` PCI BAR/MMIO transport and IRQ vector from `asl-hal::interrupts` for live QEMU packet TX/RX.
- **Physical Hardware:** **NOT TESTED**.

## 3. Future v1.0.4 Release Acceptance Criteria (Recorded)
- Bootable `v1.0.4` ISO
- ISO sidecar SHA-256 file (`.iso.sha256`)
- `SHA256SUMS`
- Independent checksum verification
- Actual screenshot showing ASL Kernel `v1.0.4` running
- Boot logs and identifiable kernel markers
- Release report
- GitHub release asset download verification
