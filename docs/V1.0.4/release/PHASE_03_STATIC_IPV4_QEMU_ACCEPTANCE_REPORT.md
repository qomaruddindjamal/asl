# ASL Kernel v1.0.4 — Phase 3 Static IPv4 QEMU Acceptance Report

**Mission ID:** `ASL-V1.0.4-PHASE-03-STATIC-IP-QEMU-ACCEPTANCE`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **COMPLETE** (Static IPv4 applied & validated in QEMU without DHCP, followed by DHCP regression PASS; Physical Hardware **NOT TESTED**)

---

## 1. Files Modified & Created
- **Modified:** `asl-kernel/asl-kernel-core/src/virtio_net_boot.rs` (wired `InterfaceNetworkConfig::apply_static` with `10.0.2.15/24`, `gw=10.0.2.2`, `dns=10.0.2.3` prior to DNS/ICMP).
- **Created:** `PHASE_03_STATIC_IPV4_QEMU_ACCEPTANCE_REPORT.md`

## 2. QEMU Evidence (`C:\asl_v1.0.4_phase02\v104_static_ip_qemu.log`)
- `[ASL-NET-CFG] STATIC IPV4 APPLIED (10.0.2.15/24, gw=10.0.2.2, dns=10.0.2.3)`
- `[ASL-DNS] A RECORD RESOLVED: 104.20.23.154` (using Static IPv4, before DHCP)
- `[ASL-ICMP] ECHO REPLY RECEIVED (id=0x4242, seq=1)` (using Static IPv4, before DHCP)
- `[ASL-DHCP] DISCOVER SENT` -> `OFFER RECEIVED` -> `REQUEST SENT` -> `ACK RECEIVED & LEASE BOUND`
- `[ASL-MSIX] LIVE DEVICE INTERRUPT TEST COMPLETE`

## 3. Preservation Lock Verification
- `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
