# ASL Kernel — Phase 5 Acceptance Criteria (PROPOSED)

**Status:** **PROPOSED** — **NOT YET AUTHORIZED FOR IMPLEMENTATION**

- **Mission 5.1:** MSI-X vector allocation & IRQ-driven VirtIO completion demonstrated in QEMU without polling fallback; `IovaLease` bound to `DriverManager` lifecycle; all Phase 1–4 regressions pass.
- **Mission 5.2:** ACPI MADT and MCFG parsed safely with unit tests + QEMU `q35` boot logs; fail-soft when absent.
- **Mission 5.3:** Each native driver registered via `DriverRegistry`, bound via `DriverManager`, unit-tested, and QEMU-verified where QEMU models exist.
- **Mission 5.4:** Physical hardware boot logs, device IDs, and genuine captures recorded before any `PHYSICAL-HARDWARE-VERIFIED` claim.
