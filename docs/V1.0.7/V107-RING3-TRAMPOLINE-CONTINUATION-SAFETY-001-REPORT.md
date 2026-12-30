# V107-RING3-TRAMPOLINE-CONTINUATION-SAFETY-001 — Safety Audit Report

**Parent Mission:** `V107-RING3-REAL-IRETQ-SYSCALL-EXIT-001`  
**Status:** **VERIFIED-STATIC (SAFE DESIGN)** — live boot invocation remains staged pending explicit authorization  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. `asl_enter_ring3()` & `iretq` Frame Audit

- Pushes `(user_ss, user_rsp, RFLAGS=0x202, user_cs, entry)` in exact x86_64 `iretq` order (`SS`, `RSP`, `RFLAGS`, `CS`, `RIP`).
- `USER_CS = 0x23` (DPL=3), `USER_DS = 0x1B` (DPL=3) from `asl-hal/src/lib.rs:447-448`.
- `RFLAGS = 0x202` sets `IF=1` and reserved bit 1 only (no `IOPL` escalation).

---

## 2. `swapgs` & `GS_BASE` / `KERNEL_GS_BASE` Audit (`asl-hal/src/lib.rs:301-340`)

- `asl_enter_ring3()` executes `swapgs` immediately before `iretq`, moving `&PerCpuSyscallState` into `IA32_KERNEL_GS_BASE`.
- `asl_syscall_entry` executes `swapgs` on entry from CPL3 so `gs:[...]` addresses `PerCpuSyscallState`.
- On normal syscall return, `asl_syscall_entry` executes `swapgs` before `sysretq`.
- On `SYS_EXIT` (`gs:[0x28] == 1`), it leaves kernel GS active, loads `exit_code` into `RAX` (`gs:[0x20]`), restores continuation `RSP` (`gs:[0x10]`), and jumps to continuation `RIP` (`gs:[0x18]`).

---

## 3. Calling Convention & Continuation Safety

- `asl_syscall_entry` maps `R10 -> R8` (arg3), preserving `RCX` (return RIP) and `R11` (saved RFLAGS).
- Per-CPU kernel stack switching saves user RSP to `gs:[0x08]` and switches to `gs:[0x00]`.
- `SYS_EXIT` never executes `sysretq` and never uses a user-controlled continuation pointer.

---

## 4. Prerequisite Before Enabling Live Boot Invocation

- Call `init_per_cpu_syscall_state()` and `state.set_exit_context(exit_rsp, exit_rip)` so `IA32_GS_BASE` / `IA32_KERNEL_GS_BASE` are armed prior to calling `asl_enter_ring3()`.
- Load `/apps/hello-userspace` into the mapped `0x400000` user page via `validate_et_exec_ptload()` + `load_ptload_into_page()`.

---

## 5. Preservation Audit

- Zero source files modified, zero ISOs rebuilt, zero Git operations.
- Cockpit Shell, AHCI, and VirtIO-Net (with ownership guard): untouched.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
