# ASL Kernel v1.0.4 — Phase 3 DHCP & TCP Wire Integration Report

**Mission ID:** `ASL-V1.0.4-PHASE-03-DHCP-TCP-WIRE-INTEGRATION`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **PARTIAL** (BOOTP/DHCP wire serialization & `TcpHeader::serialize` + `tcp_pseudo_checksum` implemented; `[ASL-DHCP] DISCOVER SENT` observed in QEMU without `OFFER`/`ACK` reply; live TCP handshake **NOT TESTED**)

---

## 1. Files Modified & Created
- **Modified:** `asl-kernel/asl-net/src/dhcp.rs` (added `build_discover`, `build_request`, `parse_reply`).
- **Modified:** `asl-kernel/asl-net/src/tcp.rs` (added `tcp_pseudo_checksum`, `TcpHeader::serialize`).
- **Modified:** `asl-kernel/asl-kernel-core/src/virtio_net_boot.rs` (wired live DHCP Discover -> Offer -> Request -> ACK attempt).
- **Created:** `PHASE_03_DHCP_TCP_WIRE_INTEGRATION_REPORT.md`

## 2. Test & QEMU Evidence (`C:\asl_v1.0.4_phase02\v104_dhcp_tcp_qemu.log`)
- `cargo test -p asl-net`: **18/18 PASS**
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`: **PASS**
- QEMU: `[ASL-DHCP] DISCOVER SENT` observed; `OFFER`/`ACK` not received within poll window. All prior markers (ARP, DNS `A` `172.66.147.243`, Socket API, ICMP Echo `10.0.2.2`, Modern VirtIO-Net MSI-X `0x42`) **PASS**.

## 3. Preservation Lock Verification
- `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
