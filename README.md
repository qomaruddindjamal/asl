# ASL Kernel v1.0.5 (In Development)

**ASL Kernel** adalah kernel sistem operasi bare-metal `#![no_std]` berbahasa Rust untuk arsitektur `x86_64-unknown-none` dengan bootloader Limine.

## Status Pengembangan v1.0.5 (In Development — Not Released)
- **Branch:** `feat/v1.0.5-priority1` (Workspace: `C:\asl-v1.0.5`)
- **Priority 1 (Verified):** `MEM-01` (`asl-kernel-bin`, `asl-kernel-core`), `PRIV-01` (runtime `IST1` bounds in `asl-hal`), `KERNEL_VERSION` via `CARGO_PKG_VERSION` (`1.0.5`), `SCHED_READY_HINT` + `idle_wait()` (`sti; hlt`), `BuddyAllocator` observability.
- **Priority 2 (Verified):** `IoBatchQueue` (`asl-storage`), `LockFreeScancodeQueue` (`asl-driver-ps2-keyboard`), integer RFC 6298 `RttEstimator` (`asl-net`), safe `IA32_THERM_STATUS` probe (`asl-hal`).
- **Audit & Cleanup:** [docs/V1.0.5/audit/PHASE_00_BASELINE_FORENSIC_AUDIT_REPORT.md](docs/V1.0.5/audit/PHASE_00_BASELINE_FORENSIC_AUDIT_REPORT.md) | [docs/V1.0.5/audit/WORKSPACE_CLEANUP_REPORT.md](docs/V1.0.5/audit/WORKSPACE_CLEANUP_REPORT.md)

---

## Rilis Resmi Terbaru: Released — ASL Kernel v1.0.4
- **GitHub Release:** [ASL Kernel v1.0.4](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4)
- **Phases 01–06:** **COMPLETE** (QEMU/Unit-Test Scope; `Physical Hardware Tested: 0 devices`)
- **Phase 07:** **PARTIAL** (Bare-metal **WAIVED FOR v1.0.4 ONLY / NOT TESTED**; `PRIV-01` / `IST1` runtime bounds **PARTIAL**; COM1 **PAUSED / NOT READY**)
- **Phase 08:** **PASS** (Security & Regression **189/189 PASS**)

---

## Historical Release — ASL Kernel v1.0.3
- **GitHub Release:** [ASL Kernel v1.0.3](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.3) | **Tag:** `v1.0.3` (`d8d34dcd80595469c28cf52a6a01630f6636f38e`)
- **Q1 (ELF64 & Ring 3)**, **Q2 (NVMe)**, **Q3 (VirtIO)** — QEMU Verified (`Physical Hardware Tested: 0 devices`).
