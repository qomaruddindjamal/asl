# PHASE 07: PHYSICAL RAID CONTROLLER COMPATIBILITY INVESTIGATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-PHYSICAL-RAID-CONTROLLER-COMPATIBILITY-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (Physical RAID controller identified as `Intel(R) Chipset SATA/PCIe RST Premium Controller` `VEN_8086&DEV_2822` using `iaStorAC`; physical RAID compatibility in ASL remains **NOT TESTED**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Hardware, PCI IDs & Windows Driver Details

- **Controller:** `Intel(R) Chipset SATA/PCIe RST Premium Controller` (`Intel Corporation`)
- **PCI DeviceID:** `PCI\VEN_8086&DEV_2822&SUBSYS_12481025&REV_10\3&11583659&0&B8`
  - **Vendor ID:** `0x8086` | **Device ID:** `0x2822` | **Subsystem:** `0x12481025` (Acer) | **Revision:** `0x10`
- **Windows Driver:** `iaStorAC` (Intel Rapid Storage Technology, `Status: OK`)
- **Physical Disk:** `V-GEN08SM23AR256HY 256GB` (`256,060,514,304` bytes, `BusType=RAID`, `GPT`)

---

## 2. ASL Driver Compatibility Matrix

| Subsystem | Classification | Notes |
|---|---|---|
| Actual Acer Controller (`VEN_8086&DEV_2822`) | **UNSUPPORTED** | No Intel RST (`0x2822`) driver in ASL v1.0.4 |
| AHCI | **UNSUPPORTED** | No AHCI controller driver in `asl-storage` |
| NVMe | **IMPLEMENTED** | Unit-tested in `asl-storage`; QEMU PASS in v1.0.3 |
| Intel RST / VMD | **UNSUPPORTED** | Not implemented |
| Software RAID 0/1 | **IMPLEMENTED** | Unit-tested in `asl-storage` (metadata/striping/mirroring) |
| VirtIO Block | **IMPLEMENTED** | QEMU PASS (v1.0.4 Phase 6) |

---

## 3. Physical Boot-Hang Correlation

- **Low Likelihood as Primary Cause:** ASL v1.0.4 does **not** initialize `VEN_8086&DEV_2822` or mount internal Disk 0 during early boot, and PCI discovery occurs at `STAGE 11` (after `M0`–`M6`), whereas the physical black screen occurred immediately after the first visible kernel message (`STAGE 1`–`2`).
- **Preservation Lock:** Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, BIOS/RAID settings, internal SSD, source files, and Git history remain untouched; no physical boot, commit, or push occurred.
