# R&D-12 — Interrupt, ACPI & SMP Audit

- **IDT / Exception Gates (`VERIFIED-ON-VM`):**
  - `M0` initializes IDT/TSS/IST1; vector `0x40` (APIC timer) and vector `0x42` (MSI-X) verified in QEMU `q35`.
- **ACPI (`VERIFIED-ON-VM`, partial DMAR):**
  - `MADT` and `MCFG` discovered and checksum-verified in QEMU `q35`.
  - `DMAR` table absent on default QEMU `q35` (`[ASL-VTD] ACPI present, DMAR table ABSENT (no IOMMU)`).
- **SMP (`VERIFIED-ON-VM` enum only):**
  - `LimineSmpRequest` present in `asl-kernel-bin/src/main.rs:240-254`.
  - Serial confirms `[ASL-SMP] BSP INITIALIZED`, `BSP ONLINE`, `MADT CPU COUNT VERIFIED`, `AP ENUMERATION COMPLETE`.
  - Physical hardware SMP validation: `VERIFIED-ON-HARDWARE: 0 devices`.
