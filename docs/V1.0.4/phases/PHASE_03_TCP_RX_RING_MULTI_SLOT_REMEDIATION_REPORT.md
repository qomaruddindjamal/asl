# ASL Kernel v1.0.4 — Phase 3 TCP RX_RING Multi-Slot Remediation Report

**Mission ID:** `ASL-V1.0.4-PHASE-03-TCP-RX-RING-MULTI-SLOT-REMEDIATION`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **COMPLETE** (Phase 3 Network Stack — Ethernet II, ARP, IPv4, ICMP Echo, UDP, DNS `A`, DHCP, Static IPv4, Socket API, TCP, Legacy VirtIO-Net, and Modern VirtIO-Net MSI-X `0x42` all **QEMU-VERIFIED**; Physical Hardware **NOT TESTED**)

---

## 1. Root Cause & Remediation
- **Root Cause:** `virtio_net_boot.rs` previously posted only `RX_RING.desc[6]` after sending `ASL-TCP-PING`, which was consumed by the peer's pure `ACK` before the echoed `PSH|ACK` arrived.
- **Fix (`asl-kernel/asl-kernel-core/src/virtio_net_boot.rs`):** Posted both `RX_RING.desc[6]` and `RX_RING.desc[7]` (`avail_idx = 8`) and polled `next_rx` across `6..used_idx` until `seg7.payload == b"ASL-TCP-PING"` with `tcp_pseudo_checksum == 0`.

## 2. Live QEMU Evidence (`C:\asl_v1.0.4_phase02\v104_tcp_rx_fixed_qemu.log`)
```text
[ASL-SOCK] UDP SOCKET BOUND (port=53000)
[ASL-SOCK] UDP SOCKET CLOSED
[ASL-ICMP] ECHO REQUEST SENT (10.0.2.2, id=0x4242, seq=1)
[ASL-ICMP] ECHO REPLY RECEIVED (id=0x4242, seq=1)
[ASL-DHCP] DISCOVER SENT
[ASL-DHCP] OFFER RECEIVED (10.0.2.15)
[ASL-DHCP] REQUEST SENT
[ASL-DHCP] ACK RECEIVED & LEASE BOUND
[ASL-TCP] SYN SENT (10.0.2.2:18082)
[ASL-TCP] SYN-ACK RECEIVED
[ASL-TCP] ESTABLISHED
[ASL-TCP] PAYLOAD SENT (ASL-TCP-PING)
[ASL-TCP] PAYLOAD RECEIVED & VERIFIED
[ASL-TCP] FIN SENT & CLOSED
[ASL-MSIX] LIVE DEVICE INTERRUPT TEST COMPLETE
ASL-KERNEL />_
```

## 3. Preservation Lock Verification
- `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
