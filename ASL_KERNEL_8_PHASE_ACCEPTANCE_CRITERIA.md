# ASL Kernel — Canonical 8-Phase Acceptance Criteria

1. **Phase 1 — Baseline & Architecture Audit:** Baseline verified, regression tests pass.
2. **Phase 2 — PCI/PCIe & Interrupt Infrastructure:** PCI enumeration, BAR handling, APIC/IOAPIC, DMA foundation, and runtime interrupt completion (MSI-X) verified.
3. **Phase 3 — Network Stack:** Ethernet, ARP, IPv4, ICMP, UDP, TCP, DHCP, **DNS**, and Socket API unit-tested and QEMU-verified.
4. **Phase 4 — Memory Management:** PMM, VMM, Allocator, Page Fault handling, Memory protection, and Memory stress testing verified.
5. **Phase 5 — Process & Scheduler:** Process/Thread management, Context switching, Preemptive scheduling, and IPC verified.
6. **Phase 6 — Filesystem:** VFS, RamFS, FAT32, File API, and Storage integration verified.
7. **Phase 7 — SMP & Hardware Validation:** Multicore QEMU, ACPI MADT/MCFG, Physical hardware discovery, and Driver testing verified.
8. **Phase 8 — Security, Regression & Release:** Security validation, full regression, ISO + `.sha256` + `SHA256SUMS` + screenshot + independent download + GitHub Release verified.


---

## Version-Specific Governance Exception (v1.0.4 Only)

- **Waiver ID:** `ASL-V1.0.4-PHASE-07-BAREMETAL-WAIVER-PROPOSAL` (**APPROVED**, 2026-12-26).
- **Scope:** For **ASL Kernel v1.0.4 ONLY**, the physical hardware validation requirement in Phase 7 is **WAIVED FOR v1.0.4 ONLY** (actual physical hardware remains **NOT TESTED**).
- **Non-Precedent:** General Phase 7 physical hardware discovery and driver testing requirements remain unchanged and mandatory for v1.0.5 and all future versions.
