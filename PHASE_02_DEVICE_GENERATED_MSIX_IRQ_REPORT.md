# ASL Kernel v1.0.4 — Phase 2 Device-Generated MSI-X IRQ Report

**Mission ID:** `ASL-V1.0.4-PHASE-02-DEVICE-GENERATED-MSIX-IRQ`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **PARTIAL** (MSI-X vector `0x42` IDT registration, MSI-X table entry programming, PCI MSI-X enablement, and Queue 1 Notify executed in QEMU; device-generated external MSI-X IRQ not observed without Modern VirtIO MMIO queue completion)

---

## 1. QEMU Evidence (`C:\asl_v1.0.4_phase02\v104_device_msix_qemu.log`)
```text
[ASL-MSIX] VECTOR 0x42 REGISTERED
[ASL-MSIX] TABLE ENTRY PROGRAMMED & UNMASKED (vec=0x42)
[ASL-MSIX] DEVICE EVENT GENERATED (Queue 1 Notify)
[ASL-MSIX] DEVICE IRQ NOT OBSERVED (Legacy I/O BAR0 mode)
[ASL-NET] LIVE TX COMPLETE: ARP request sent (len=42).
[ASL-NET] LIVE RX COMPLETE: ARP reply received from 10.0.2.2 (len=64).
[ASL-DNS] A RECORD RESOLVED: 172.66.147.243
ASL-KERNEL />_
```

## 2. Modern VirtIO PCI MMIO Transport & Physical Hardware Status
- **Modern VirtIO PCI MMIO Transport:** **NOT IMPLEMENTED** (Legacy I/O BAR0 + polling preserved).
- **Physical Hardware:** **NOT TESTED** (`0` devices).

## 3. Preservation Lock Verification
- `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
