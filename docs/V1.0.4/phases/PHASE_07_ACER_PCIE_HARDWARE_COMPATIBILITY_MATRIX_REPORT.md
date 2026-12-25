# PHASE 07: ACER PCIe HARDWARE COMPATIBILITY MATRIX REPORT

**Mission ID:** `PHASE_07_ACER_PCIE_HARDWARE_COMPATIBILITY_MATRIX`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (Read-only PCI/PCIe inventory and ASL compatibility matrix complete; COM1 software **COMPLETE (QEMU)**, COM1 physical **PARTIAL / PAUSED**, Physical COM1 capture **NOT READY**, Physical Intel UHD 630 **NOT TESTED**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Acer Veriton N4660G PCI/PCIe Hardware Compatibility Matrix

| Device | PCI ID | ASL Support | Evidence | Physical Test | Gap | Scope |
|---|---|---|---|---|---|---|
| Intel UHD Graphics 630 | `8086:3E92` (`REV_00`) | **PARTIAL** (GOP framebuffer only) | `FB_CONSOLE` / `validate_framebuffer_memmap` | **NOT TESTED** | No native i915 GPU driver | v1.0.4 GOP only |
| Realtek PCIe GbE | `10EC:8168` (`REV_0E`) | **UNSUPPORTED** (PCI discovery only) | ASL has VirtIO-Net only | **NOT TESTED** | No RTL8168 driver | Out of v1.0.4 scope |
| Intel Wireless-AC 9560 | `8086:A370` (`REV_10`) | **UNSUPPORTED** | CNVi Wi-Fi; no Wi-Fi stack | **NOT TESTED** | No Wi-Fi/iwlwifi driver | Out of v1.0.4 scope |
| Intel RST Premium | `8086:2822` (`REV_10`) | **UNSUPPORTED** | `iaStorAC` in Windows | **NOT TESTED** | No Intel RST driver | Out of v1.0.4 scope |
| Intel USB 3.1 xHCI | `8086:A36D` (`REV_10`) | **UNSUPPORTED** | No xHCI driver in v1.0.4 | **NOT TESTED** | No USB host driver | Out of v1.0.4 scope |
| Intel B360 LPC / SMBus / Host Bridge | `8086:A308`, `A323`, `3EC2` | **PARTIAL** (PCI discovery) | Bus 0 enumeration | **NOT TESTED** | Platform bridges | Chipset |
| Intel HD Audio | `8086:A348` (`REV_10`) | **UNSUPPORTED** | No audio driver | **NOT TESTED** | No HDA driver | Out of v1.0.4 scope |

---

## 2. v1.0.4 Scope & Preservation Lock

- **Scope Assessment:** None of the missing physical Acer drivers (`8168`, `A370`, `2822`, `A36D`, `A348`) are required for v1.0.4 acceptance (v1.0.4 uses VirtIO-Net/VirtIO-Blk in QEMU and GOP framebuffer).
- **Recommended Next Item:** Await user-approved bare-metal diagnostic capture (or Acer COM1 FRU/pinout confirmation) to resolve the physical `STAGE 1`–`2` black screen.
- **Preservation Lock:** Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
