# ASL Kernel v1.0.4 — Phase 4 Acceptance Criteria

**Status:** **USER-APPROVED** — **NOT YET IMPLEMENTED**

## 1. Mission 4.1 — Hardware Discovery & Inventory
- All PCI Bus 0..255 devices enumerated without heap allocation (`MAX_PCI_DEVICES = 64`).
- Malformed/absent devices (`VID=0xFFFF`/`0x0000`) and duplicate `PciAddress` entries rejected.
- BAR resources and PCIe/MSI/MSI-X capabilities validated before any MMIO/IoPort access.
- Unknown devices classified as `UNSUPPORTED` without panics.

## 2. Mission 4.2 — Standardized Driver Framework
- Driver registration/deregistration enforces bounded capacity and rejects duplicate driver names.
- Device matching binds at most one driver per device; conflicting BAR or IRQ claims are rejected.
- Initialization failures cleanly roll back claimed resources and transition device to `Failed`.
- DMA buffers use validated alignment and `IovaLease`/lifetime guards; no use-after-free.

## 3. Mission 4.3 — Framework Validation
- 100% pass on new unit tests (inventory, binding, conflict, DMA, IRQ, rollback).
- `cargo check --target x86_64-unknown-none --workspace` and release build pass.
- QEMU boot logs show `[ASL-INV]` and `[ASL-DRV]` markers.
- Phase 1–3 regressions (`asl-storage`, `asl-driver-pci`, `asl-hal`, `asl-net`) pass without reduction.

## 4. Mission 4.4 — Hardware Compatibility Matrix
- HCL document records every discovered QEMU device with exact status labels (`QEMU TESTED` vs `PHYSICAL HARDWARE TESTED` = `NOT VERIFIED` unless tested on bare metal).
