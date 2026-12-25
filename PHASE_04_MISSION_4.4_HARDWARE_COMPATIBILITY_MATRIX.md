# ASL Kernel v1.0.4 — Hardware Compatibility Matrix (HCL)

**Mission ID:** `ASL-104-PHASE-04-MISSION-4.4-HARDWARE-COMPATIBILITY-MATRIX`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  

---

## 1. Executive Summary
This document is the authoritative, evidence-based Hardware Compatibility List (HCL) for ASL Kernel `v1.0.4` (Phases 1–4). All classifications strictly separate **IMPLEMENTED**, **UNIT-TESTED**, **QEMU-VERIFIED**, **PHYSICAL-HARDWARE-VERIFIED** (`0` physical devices tested), **PARTIAL**, **NOT IMPLEMENTED**, and **NOT TESTED**.

## 2. Master Hardware Compatibility Matrix
| Hardware Category | Interface / Standard | Vendor ID | Device ID | Driver / Subsystem | Impl. Status | Unit Test | QEMU Test | Physical Test | Operational Status | Known Limitations | Evidence |
| :--- | :--- | :---: | :---: | :--- | :--- | :---: | :---: | :---: | :--- | :--- | :--- |
| **Network (Virtual)** | Legacy VirtIO PCI | `0x1AF4` | `0x1000` | `asl-net` + `virtio_net_boot.rs` | Implemented | Pass (16/16) | **Pass** | Not Tested | **QEMU-VERIFIED** | Polling completion; MSI-X deferred | `v104_mission43_qemu.log` |
| **Storage (Virtual)** | VirtIO-blk PCI | `0x1AF4` | `N/A` | `asl-storage::virtio_blk` | Implemented | Pass (100/100) | Pass (v1.0.3) | Not Tested | **QEMU-VERIFIED** | QEMU-only | `README.md` (v1.0.3) |
| **Storage (NVMe)** | PCIe NVMe | `N/A` | `N/A` | `asl-storage::nvme` | Implemented | Pass (100/100) | Pass (v1.0.3) | Not Tested | **QEMU-VERIFIED** | QEMU-only | `README.md` (v1.0.3) |
| **Storage (SATA/AHCI)** | SATA / AHCI | `N/A` | `N/A` | `asl-storage` (partial) | Partial | Not Tested | Not Tested | Not Tested | **PARTIAL / NOT TESTED** | No live AHCI binding | `asl-storage` |
| **Platform / PCI** | PCI / PCIe / ECAM / Port I/O | `N/A` | `N/A` | `asl-driver-pci` | Implemented | Pass (12/12) | **Pass** | Not Tested | **QEMU-VERIFIED** | Bus 0..255; 64-device cap | `v104_mission43_qemu.log` |
| **Interrupts (APIC)** | Local APIC & Timer | `N/A` | `N/A` | `asl-hal::apic` | Implemented | Pass (34/34) | **Pass** | Not Tested | **QEMU-VERIFIED** | QEMU-only | `v104_mission43_qemu.log` |
| **Interrupts (IOAPIC)** | IOAPIC MMIO & Vector Alloc | `N/A` | `N/A` | `asl-hal::interrupts` | Implemented | Pass (34/34) | Not Tested | Not Tested | **UNIT-TESTED** | Mock MMIO tested | `asl-hal/src/interrupts.rs` |
| **IOMMU** | Intel VT-d (`DMAR`) | `N/A` | `N/A` | `asl-hal::vtd` | Implemented | Pass (34/34) | Pass (`QM-01`) | Not Tested | **QEMU-VERIFIED** | Fail-soft when DMAR absent | `test_qm01_vtd_qemu.ps1` |
| **Graphics / Display** | Limine GOP Framebuffer | `N/A` | `N/A` | `asl-bootloader` | Partial | Not Tested | **Pass** | Not Tested | **PARTIAL** | No native GPU driver | `v104_mission43_qemu.log` |
| **Ethernet (Physical)** | Intel / Realtek / Broadcom | `N/A` | `N/A` | None | Not Implemented | Not Tested | Not Tested | Not Tested | **NOT IMPLEMENTED** | Planned post-Phase 4 | `V1.0.4_MASTER_ROADMAP_RECONCILIATION_REPORT.md` |
| **USB** | xHCI / HID / Mass Storage | `N/A` | `N/A` | None | Not Implemented | Not Tested | Not Tested | Not Tested | **NOT IMPLEMENTED** | Planned post-Phase 4 | `V1.0.4_MASTER_ROADMAP_RECONCILIATION_REPORT.md` |
| **Audio / Wi-Fi / BT** | HDA / 802.11 / Bluetooth | `N/A` | `N/A` | None | Not Implemented | Not Tested | Not Tested | Not Tested | **NOT IMPLEMENTED** | Planned post-Phase 4 | `V1.0.4_MASTER_ROADMAP_RECONCILIATION_REPORT.md` |

## 3. ACPI & Platform Compatibility
- **Limine Boot Protocol:** **QEMU-VERIFIED** (Base Revision, Memmap, HHDM, Framebuffer).
- **ACPI RSDP & DMAR:** **QEMU-VERIFIED** (`asl-hal::vtd`, fail-soft when DMAR absent).
- **ACPI MADT & MCFG:** **NOT IMPLEMENTED / NOT VERIFIED**.
- **Physical Hardware Tested:** **0 devices** (`PHYSICAL-HARDWARE-VERIFIED`: None).
