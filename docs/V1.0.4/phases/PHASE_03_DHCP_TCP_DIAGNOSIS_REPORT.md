# ASL Kernel v1.0.4 — Phase 3 DHCP Diagnosis & TCP Validation Report

**Mission ID:** `ASL-V1.0.4-PHASE-03-DHCP-REPLY-DIAGNOSIS-TCP-LIVE-VALIDATION`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **PARTIAL** (DHCP Discover -> Offer -> Request -> ACK is **QEMU-VERIFIED**; TCP remains **UNIT-TESTED** only)

---

## 1. DHCP Root Cause & Live QEMU Evidence (`C:\asl_v1.0.4_phase02\v104_dhcp_fixed_qemu.log`)
- **Root Cause:** `virtio_net_boot.rs` passed hardcoded `10.0.2.15` to `UdpDatagram::parse` instead of `ip4.dst` (`255.255.255.255` broadcast), causing the UDP pseudo-header checksum check to reject `DHCPOFFER`.
- **Fix:** Passed `ip4.src, ip4.dst` and `ip5.src, ip5.dst` from `Ipv4Header::parse`.
- **Observed QEMU Markers:**
  ```text
  [ASL-DHCP] DISCOVER SENT
  [ASL-DHCP] OFFER RECEIVED (10.0.2.15)
  [ASL-DHCP] REQUEST SENT
  [ASL-DHCP] ACK RECEIVED & LEASE BOUND
  ```

## 2. TCP & Preservation Lock
- **TCP:** `TcpHeader::serialize` and `tcp_pseudo_checksum` implemented in `asl-net/src/tcp.rs` (**UNIT-TESTED**, `asl-net` 18/18 PASS); live QEMU TCP handshake **NOT TESTED**.
- **Preservation Lock:** `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
