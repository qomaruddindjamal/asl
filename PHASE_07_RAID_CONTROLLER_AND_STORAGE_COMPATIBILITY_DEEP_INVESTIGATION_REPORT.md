# PHASE 07: RAID CONTROLLER & STORAGE COMPATIBILITY DEEP INVESTIGATION REPORT

**Mission ID:** `PHASE_07_RAID_CONTROLLER_AND_STORAGE_COMPATIBILITY_DEEP_INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (Read-only deep investigation complete; COM1 **PAUSED**, Physical Intel UHD 630 **NOT TESTED**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Hardware, SSD & Windows Driver Inventory

- **Controller:** `Intel(R) Chipset SATA/PCIe RST Premium Controller` (`PCI\VEN_8086&DEV_2822&SUBSYS_12481025&REV_10`)
- **Windows Driver:** `iaStorAC`, `DriverVersion: 18.37.7.1013`, `DriverProviderName: Intel Corporation`, `InfName: oem21.inf`, `DriverDate: 2023-02-06`
- **Physical SSD:** `V-GEN08SM23AR256HY 256GB`, `MediaType: SSD`, `BusType: RAID`, `FirmwareVersion: W0714A0`, `Size: 256,060,514,304` bytes, `HealthStatus: Healthy`

---

## 2. ASL Driver Compatibility & Early Boot Dependency

- **PCI Discovery:** `asl-kernel-core` enumerates Bus 0 PCI devices (`STAGE 11 PCI`) and logs them; unsupported controllers (`8086:2822`) are safely ignored (no driver binding or MMIO/DMA initialization).
- **Storage Drivers:** ASL v1.0.4 has VirtIO-Blk, NVMe (QEMU v1.0.3), ATA PIO, and software RAID 0/1; Intel RST (`8086:2822`), AHCI, and VMD are **UNSUPPORTED**.
- **Boot-Hang Relevance:** Weak/low likelihood as primary cause — ASL does not initialize `8086:2822` or access Disk 0 during early boot, and PCI discovery runs at `STAGE 11` (after `M0`–`M6`), whereas the physical black screen occurred immediately after the first visible kernel message (`STAGE 1`–`2`).

---

## 3. Preservation Lock Verification

- Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, BIOS/RAID settings, internal SSD, source files, and Git history remain untouched; no physical boot, commit, or push occurred.
