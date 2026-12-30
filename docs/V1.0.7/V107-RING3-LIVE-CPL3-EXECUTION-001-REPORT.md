# V107-RING3-LIVE-CPL3-EXECUTION-001 — GS/MSR Audit & Execution Readiness Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **PARTIAL / BLOCKED** (stop condition triggered — GS/MSR isolation contract requires setting user `GS_BASE` to `0` before live CPL3 execution)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Critical GS/MSR Audit Finding (`asl-hal/src/lib.rs:410-416`)

`init_per_cpu_syscall_state()` currently executes:
```rust
wrmsr(IA32_GS_BASE, addr);        // 0xC000_0101 -> &PerCpuSyscallState
wrmsr(IA32_KERNEL_GS_BASE, addr); // 0xC000_0102 -> &PerCpuSyscallState
```

- **Consequence:** After `asl_enter_ring3()` runs `swapgs` immediately before `iretq`, **userspace (CPL3) still has `IA32_GS_BASE` pointing to the kernel's `PerCpuSyscallState` address** instead of `0`.
- **Risk:** Although supervisor page permissions prevent direct dereference if `USER` is cleared, exposing the kernel per-CPU state pointer in CPL3 `IA32_GS_BASE` violates the standard `swapgs` isolation contract and complicates nested interrupt/exception handling.
- **Required minimal correction:** Program `IA32_GS_BASE = addr` and `IA32_KERNEL_GS_BASE = 0` inside `init_per_cpu_syscall_state()` (leaving `asl_enter_ring3()`'s `swapgs` to move `addr` into `IA32_KERNEL_GS_BASE` and `0` into CPL3 `IA32_GS_BASE`).

Per mission stop condition, live CPL3 boot invocation was **NOT** forced before this contract decision is approved.

---

## 2. Preservation Audit

- Zero source files modified, zero ISOs rebuilt, zero Git operations.
- Cockpit Shell, AHCI, and VirtIO-Net (with ownership guard): untouched.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
