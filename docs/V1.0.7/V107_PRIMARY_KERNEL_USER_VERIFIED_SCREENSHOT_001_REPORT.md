# V107-PRIMARY-KERNEL-USER-VERIFIED-SCREENSHOT-001
## Primary Kernel User-Verified Screenshot Archival Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M`)  
**Boot Mode:** BIOS / Limine (`asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso`)  
**Final Verdict:** **`PASS — ORIGINAL PRIMARY KERNEL SCREENSHOT CAPTURED AND VERIFIED`**

---

## 1. Verified Screenshot Artifact

- **Path:** `C:\asl-v1.0.7\asl-kernel\docs\v1.0.7\evidence\ASL_V107_PRIMARY_4M_QEMU_SCREENDUMP.png`
- **Capture Method:** Genuine QEMU monitor `screendump` (`P6` PPM → lossless PNG, no editing/annotation)
- **File Size:** `10,225 bytes`
- **Dimensions:** `1024x768` (PNG)
- **SHA-256:** `250A0DFC2C118F14FC3363BCBCF29CD212F47D920279C9ED3950A4B490F618D5`
- **Visual Verification:** Confirmed via image inspection — displays:
  - `ASL Kernel v1.0.7` / `Selamat Datang Di ASL Kernel`
  - `[ OK ] Kernel initialized: ASL Core Kernel v1.0.7`
  - `[ OK ] Memory manager initialized: 4 MB RAM detected`
  - `[ OK ] CPU architecture detected: QEMU Virtual CPU version 2.5+ | Partition Slot: 20%`
  - `ASL kernel booted successfully.`
  - `[ OK ] PCI Bus Enumerator: 6 devices discovered`
  - `[ OK ] Secondary Failover Engine: Active-Standby Ready`
  - **`ASL-KERNEL>_`**

## 2. Previous Non-Matching Capture (Preserved, Not Deleted)

- `C:\asl-v1.0.7\asl-kernel\docs\v1.0.7\evidence\ASL_V107_PRIMARY_4M_USER_VERIFIED.png` (`174,120 bytes`, `1920x1080`, `50C0EC1A...2BAC`) — captured PowerShell over Antigravity instead of QEMU; left untouched.

## 3. Preservation Attestation

- Exact `-m 4M` baseline preserved.
- No source, test, Cargo, README, Release Notes, ISO, binary, firmware, or Git mutations.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused.
