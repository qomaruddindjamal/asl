# ASL MASTER ROADMAP
**Canonical Progression:** `V1.0.2 → V1.0.3 → V1.0.4 → V1.0.5 → V1.0.6 → V1.0.7 → V1.0.8 → V1.0.9 → V2.0`

## V1.0.3 Milestones
- **M-A1:** Kernel Core Modularization (`A1`) + V1.0.3 Crate Tests (`A2`) — **COMPLETE**
- **M-B1:** ELF64 `ET_EXEC` Loader & Ring 3 `iretq` + 4 Syscalls — **PARTIAL** (unit tests PASS; live QEMU Ring 3 NOT VERIFIED)
- **M-D1:** NVMe, Modern VirtIO-blk & Modern VirtIO-net — **PARTIAL** (unit tests PASS; live QEMU device I/O NOT VERIFIED)
- **M-C1, M-E1, M-F1, M-G1, M-H1, M-L1, M-M1:** Planned/Blocked per `MASTER_ROADMAP_ASL_KERNEL_V1.0.3_FINAL.md`.

---

## V1.0.4 — Phase 4: Standardized Driver Framework & Hardware Discovery

**Status:** **USER-APPROVED** — **NOT YET IMPLEMENTED** (Separate implementation authorization required)  
**Prerequisites:** Phase 1 (PASS), Phase 2 (COMPLETE), Phase 3 (COMPLETE)

### Approved Mission Breakdown (Strict Execution Order)
1. **Mission 4.1 — Hardware Discovery & Inventory:** PCI/PCIe device inventory, VID/DID, class/subclass/prog-if, BAR/resource discovery, ACPI device info assessment, hardware diagnostic reporting.
2. **Mission 4.2 — Standardized Driver Framework:** Driver registration, device matching/binding, lifecycle management, resource ownership, DMA integration, interrupt integration, error handling & diagnostic logging.
3. **Mission 4.3 — Framework Validation:** Unit tests, QEMU device enumeration, driver binding tests, resource conflict tests, DMA safety tests, Phase 1–3 regression tests.
4. **Mission 4.4 — Hardware Compatibility Matrix:** Standardized HCL record format, device identification, driver availability/operational status, QEMU vs physical hardware evidence, unsupported device inventory.

### Specifications & Acceptance Criteria
- [PHASE_04_DRIVER_FRAMEWORK_HARDWARE_DISCOVERY_SPECIFICATION.md](../../PHASE_04_DRIVER_FRAMEWORK_HARDWARE_DISCOVERY_SPECIFICATION.md)
- [PHASE_04_ACCEPTANCE_CRITERIA.md](../../PHASE_04_ACCEPTANCE_CRITERIA.md)

---

## Phase 5 — Native Hardware, MSI-X & ACPI Expansion (PROPOSED — v1.0.5)
- **Status:** **PROPOSED** — **NOT YET AUTHORIZED**
- **Specifications:** [PHASE_05_SCOPE_AND_MISSION_SPECIFICATION.md](../../PHASE_05_SCOPE_AND_MISSION_SPECIFICATION.md), [PHASE_05_ACCEPTANCE_CRITERIA.md](../../PHASE_05_ACCEPTANCE_CRITERIA.md)
- **Missions:** `5.1` Interrupt & DMA Operational Completion -> `5.2` Platform & ACPI Expansion (MADT/MCFG) -> `5.3` Native Hardware Drivers -> `5.4` Physical Hardware Validation

---

## Canonical 8-Phase Roadmap Reconciliation (Authoritative)
- **Phase 1:** Baseline & Architecture Audit
- **Phase 2:** PCI/PCIe & Interrupt Infrastructure (includes historical Phase 2 + Driver Framework/Discovery)
- **Phase 3:** Network Stack (Eth, ARP, IPv4, ICMP, UDP, TCP, DHCP, **DNS [NOT IMPLEMENTED]**, Socket API)
- **Phase 4:** Memory Management (PMM, VMM, Allocator, Page Fault, Protection, Stress)
- **Phase 5:** Process & Scheduler (Process, Thread, Context Switch, Preemptive Scheduling, IPC — supersedes old Phase 5 proposal)
- **Phase 6:** Filesystem (VFS, RamFS, FAT32, File API, Storage)
- **Phase 7:** SMP & Hardware Validation (Multicore QEMU, ACPI/APIC, Physical Hardware, Driver Testing)
- **Phase 8:** Security, Regression & Release

See [MASTER_ROADMAP_8_PHASE_RECONCILIATION_REPORT.md](../../MASTER_ROADMAP_8_PHASE_RECONCILIATION_REPORT.md) and [MASTER_ROADMAP_HISTORICAL_PHASE_CROSSWALK.md](../../MASTER_ROADMAP_HISTORICAL_PHASE_CROSSWALK.md).


---

## Governance Exception Note (2026-12-26) — v1.0.4 Bare-Metal Validation Waiver

- **Waiver ID:** `ASL-V1.0.4-PHASE-07-BAREMETAL-WAIVER-PROPOSAL` (**APPROVED**).
- **Scope:** **ASL Kernel v1.0.4 ONLY**. Physical hardware validation in Phase 7 is **WAIVED FOR v1.0.4 ONLY** (actual physical hardware remains **NOT TESTED**).
- **Status:** Phase 07 remains **PARTIAL**; BSP/AP runtime `IST1` bounds remain **PARTIAL**; physical COM1 remains **PAUSED / NOT READY**; Phase 08 and v1.0.4 publication remain **HOLD**.
- **Future Versions:** Physical hardware validation remains mandatory for v1.0.5+.
