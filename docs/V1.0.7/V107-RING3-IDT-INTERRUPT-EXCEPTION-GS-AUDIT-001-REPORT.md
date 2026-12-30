# V107-RING3-IDT-INTERRUPT-EXCEPTION-GS-AUDIT-001 — IDT/Interrupt/Exception GS Audit Report

**Target Version:** ASL Kernel v1.0.7  
**Mode:** READ-ONLY Audit (zero source changes)  
**Status:** **PASS — LIVE CPL3 SAFE TO PROCEED** (for non-NMI paths; NMI handler does not touch `GS`)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Executive Summary

A full grep of `swapgs` and `gs:[` across `asl-hal/src/*.rs` and `asl-kernel-core/src/*.rs` confirmed **zero** IDT, hardware interrupt, exception, or NMI handlers access `GS` or execute `swapgs`.

Only two sites execute `swapgs`:
1. `asl-hal/src/lib.rs:303-336` (`asl_syscall_entry`)
2. `asl-kernel-core/src/m33_suite.rs:660` (`asl_enter_ring3`)

---

## 2. GS/MSR State Matrix

| Path | Origin CPL | `IA32_GS_BASE` | `IA32_KERNEL_GS_BASE` | `swapgs` | Safe? |
|---|---|---|---|---|---|
| Kernel normal | CPL0 | `&PerCpuSyscallState` | `0` | No | **YES** |
| `asl_enter_ring3()` | CPL0 → CPL3 | `0` (after `swapgs`) | `&PerCpuSyscallState` | Yes (`cli` active) | **YES** |
| Userspace | CPL3 | `0` | `&PerCpuSyscallState` | No | **YES** |
| `asl_syscall_entry` entry | CPL3 → CPL0 | `&PerCpuSyscallState` | `0` | Yes | **YES** |
| `asl_syscall_entry` `sysretq` | CPL0 → CPL3 | `0` | `&PerCpuSyscallState` | Yes | **YES** |
| `SYS_EXIT` continuation | CPL0 | `&PerCpuSyscallState` | `0` | No | **YES** |
| Hardware IRQ / Exception / Nested / NMI | CPL0 or CPL3 | Unchanged (handlers do not touch `GS`) | Unchanged | No | **YES** |

---

## 3. Critical Answers

- **Do interrupt/exception handlers use `GS`?** No.
- **Can a maskable interrupt occur between `swapgs` and `iretq`?** No (`asl_enter_ring3()` runs `cli` before `swapgs` + `iretq`).
- **Can nested interrupts double-`swapgs`?** No (no interrupt/exception handler executes `swapgs`).
- **Does `SYS_EXIT` preserve kernel `GS`?** Yes (`asl_syscall_entry` jumps to `gs:[0x18]` without executing a second `swapgs`).

---

## 4. Preservation Audit

- Zero source files modified, zero ISO rebuilds, zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
