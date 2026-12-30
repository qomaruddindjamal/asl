# V107-RING3-FINAL-CPL3-TRANSITION-SYSEXIT-001 — Final `SYS_EXIT` Wiring Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **PARTIAL** (`SYS_EXIT` now invokes `RING3_PERCPU_STATE.record_exit(arg0 as i64)` so `asl_syscall_entry` exits via `gs:[0x18]` instead of `sysretq`; live `iretq` jump to `0x400078` remains ready for isolated execution)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Change Summary

- **Backup:** `asl-kernel-core\src\m33_suite.rs.bak.20261229_215001`
- **`asl-kernel-core/src/m33_suite.rs` (`m3_3_custom_syscall_dispatcher`, arm `1` / `SYS_EXIT`):**
  - Logs `[ASL-RING3] RING3_SYS_EXIT_REQUESTED`.
  - Calls `(*core::ptr::addr_of_mut!(RING3_PERCPU_STATE)).record_exit(arg0 as i64)` so `asl_syscall_entry` sees `gs:[0x28] == 1` and jumps to the saved kernel continuation RIP (`gs:[0x18]`) without executing `sysretq`.
  - Returns `arg0 as i64` as the exit code.

---

## 2. Regression Tests

| Check | Result |
|---|---|
| `cargo test --package asl-hal --quiet` | **39/39 PASS** |
| `cargo test --package asl-memory --quiet` | **18/18 PASS** |
| `cargo test --package asl-kernel-core --lib --quiet` | **43/43 PASS** |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| Live CPL3 `iretq` → `0x400078` → `SYS_EXIT` → continuation in QEMU | **NOT TESTED** |

---

## 3. Preservation Audit

- Cockpit Shell, AHCI, and VirtIO-Net (with ownership guard): untouched.
- Zero ISO overwrites, zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
