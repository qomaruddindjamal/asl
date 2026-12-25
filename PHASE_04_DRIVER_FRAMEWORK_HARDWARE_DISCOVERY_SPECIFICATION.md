# ASL Kernel v1.0.4 — Phase 4: Standardized Driver Framework & Hardware Discovery Specification

**Status:** **USER-APPROVED** — **NOT YET IMPLEMENTED**  
**Execution Order:** Mission 4.1 -> Mission 4.2 -> Mission 4.3 -> Mission 4.4

---

## 1. Mission 4.1 — Hardware Discovery & Inventory (PROPOSED)
- **PCI/PCIe Enumeration Integration:** Reuse `asl_driver_pci::PciScanner` and `asl_driver_pci::capabilities::{parse_capabilities, probe_bar_resource}`.
- **Proposed Inventory Data Structure (`DeviceInventory`):** Fixed-size (`MAX_PCI_DEVICES = 64`), allocation-free table recording `PciAddress`, `vendor_id`, `device_id`, `class_code`, `subclass`, `prog_if`, `revision_id`, `bars: [PciBarResource; 6]`, `PciCapabilities`, and `DeviceState` (`Detected`, `Bound`, `Unsupported`, `Faulted`).
- **ACPI Integration Feasibility:** Reuse `asl_hal::vtd` RSDP/RSDT/XSDT discovery patterns to assess MADT/MCFG/DMAR presence; fail-soft if ACPI tables are absent.
- **Unknown Devices:** Safely recorded as `DeviceState::Unsupported` without panicking or writing unvalidated registers.

## 2. Mission 4.2 — Standardized Driver Framework (PROPOSED)
- **Driver Registration (`DriverRegistry`):** Fixed-size static table of `DriverDescriptor` entries (`name`, `version`, `match_criteria` by VID/DID or Class/Subclass, `probe`, `init`, `shutdown`).
- **Device Matching & Binding:** Deterministic first-match or specific-VID/DID-over-class-match binding; prevents double-binding to the same `PciAddress`.
- **Lifecycle & State Transitions:** `Unbound -> Probing -> Bound -> Initialized -> Operational` (or `Failed` on error, releasing claimed resources).
- **Resource Ownership:** Exclusive BAR/IRQ ownership tracking (`ResourceClaim`) preventing overlapping MMIO/IoPort or IRQ vector claims.
- **DMA & Interrupt Integration:** Reuse `asl_hal::dma_space` / `IovaLease` for DMA safety and `asl_hal::interrupts::InterruptController` for vector allocation/dispatch.

## 3. Mission 4.3 — Framework Validation (PROPOSED)
- Unit tests for inventory bounds, duplicate device rejection, driver registration/deregistration, resource conflict rejection, DMA alignment/lifetime, and init-failure rollback.
- QEMU boot validation with expected `[ASL-DRV]` / `[ASL-INV]` serial markers.

## 4. Mission 4.4 — Hardware Compatibility Matrix (HCL) (PROPOSED)
Standardized HCL record fields: `Vendor ID`, `Device ID`, `Class/Subclass/Prog-If`, `Device Name`, `Revision`, `Driver Name & Version`, `Detection Status`, `Binding Status`, `Operational Status`, `QEMU Evidence`, `Physical Hardware Evidence`, `Known Limitations`.  
Allowed statuses: `DETECTED`, `DRIVER AVAILABLE`, `DRIVER BOUND`, `INITIALIZED`, `OPERATIONAL`, `QEMU TESTED`, `PHYSICAL HARDWARE TESTED`, `PARTIAL`, `UNSUPPORTED`, `NOT VERIFIED`.
