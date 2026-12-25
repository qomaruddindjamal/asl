# ASL Kernel — Phase 5 Scope & Mission Specification (PROPOSED)

**Status:** **PROPOSED** — **NOT YET AUTHORIZED FOR IMPLEMENTATION**  
**Recommended Target Version:** `v1.0.5` (after `v1.0.4` release)

## Proposed Mission Sequence (Strict Dependency Order)
1. **Mission 5.1 — Interrupt & DMA Operational Completion:** MSI/MSI-X runtime wiring, interrupt-driven VirtIO completion (replacing polling fallback), `IovaLease` lifecycle binding in `DriverManager`, IOMMU (`QM-01`) integration.
2. **Mission 5.2 — Platform & ACPI Expansion:** ACPI MADT (IOAPIC/LAPIC topology) and MCFG (PCIe ECAM base) discovery.
3. **Mission 5.3 — Native Hardware Driver Enablement:** Intel Ethernet (`e1000`/`igb`), SATA/AHCI, USB xHCI + HID (each as separate bounded sub-missions).
4. **Mission 5.4 — Physical Hardware Validation:** Reproducible bare-metal test plan, serial/screen capture, HCL update to `PHYSICAL-HARDWARE-VERIFIED`.
