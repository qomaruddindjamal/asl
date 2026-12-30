# V107_RING3_FAULT_RECOVERY_DESIGN_REFINEMENT_001_REPORT

**Mission ID:** `V107-RING3-FAULT-RECOVERY-DESIGN-REFINEMENT-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY** (0 source modifications; 0 builds; 0 QEMU runs; 0 Git operations)  
**RAM Baseline:** **Exact `4 MB` (`-machine q35 -m 4M`)**  
**Final Decision:** **`READY FOR IMPLEMENTATION REVIEW`**

---

## 1. Executive Summary

Source refinement of `PerCpuSyscallState` ([asl-hal/src/lib.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-hal/src/lib.rs#L371-L405)), `x86_fault.rs` ([asl-hal/src/x86_fault.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-hal/src/x86_fault.rs#L485)), and `m33_suite.rs` ([asl-kernel-core/src/m33_suite.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-core/src/m33_suite.rs#L190-L222)) confirms that **Approach A (Reuse existing `PerCpuSyscallState` `exit_rsp`/`exit_rip` continuation)** is minimal, deterministic, and safe when gated by explicit continuation validation and CPL3-only classification.

---

## 2. Actual Source Evidence

| Symbol | File & Lines | Verified Details | Status |
|---|---|---|---|
| `PerCpuSyscallState` | [asl-hal/src/lib.rs:371-386](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-hal/src/lib.rs#L371-L386) | `#[repr(C)]`, `exit_rsp` at offset `0x10`, `exit_rip` at offset `0x18` (`offset_of!` unit-tested at lines 439–440) | **EXISTING** |
| `set_exit_context()` | [asl-hal/src/lib.rs:392-394](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-hal/src/lib.rs#L392-L394) | Stores `exit_rsp` and `exit_rip` for the active Ring 3 invocation | **EXISTING** |
| `record_exit()` | [asl-hal/src/lib.rs:399](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-hal/src/lib.rs#L399) | Records exit code and marks exit pending | **EXISTING** |
| `x86_fault.rs` halt | [asl-hal/src/x86_fault.rs:485](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-hal/src/x86_fault.rs#L485) | Executes `cli; hlt` after logging `[ASL EXCEPTION]` | **EXISTING** |
| `m3_3_user_fault_adapter` | [m33_suite.rs:190-199](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-core/src/m33_suite.rs#L190-L199) | Telemetry only; sets `fault_contained_without_kernel_crash = false` | **EXISTING** |
| `ctx.rip += 7` legacy handler | [m33_suite.rs:201-222](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-core/src/m33_suite.rs#L201-L222) | **Unsafe** for general termination; must not be reused | **EXISTING (DO NOT USE)** |

---

## 3. Continuation Context Validation Contract

Before redirecting a CPL3 fault to `(exit_rsp, exit_rip)`:
1. **`(ctx.cs & 3) == 3`** (never redirect CPL0 kernel faults).
2. **`exit_rsp != 0 && exit_rip != 0`** (continuation is armed).
3. **Canonical higher-half check:** both `exit_rsp >= 0xFFFF_8000_0000_0000` and `exit_rip >= 0xFFFF_8000_0000_0000`.
4. **Alignment:** `(exit_rsp & 0xF) == 0`.
5. **Single-use consumption:** clear `exit_rip = 0` and `exit_rsp = 0` before jumping so a stale continuation can never be replayed.
6. **Fail-closed fallback:** if any check fails, fall through to existing `cli; hlt`.

---

## 4. Design Comparison: Approach A vs. Approach B

| Criterion | Approach A: Reuse `PerCpuSyscallState` Continuation | Approach B: Dedicated Per-Thread Fault-Exit |
|---|---|---|
| Minimal change surface | **Best** (reuses proven `SYS_EXIT` trampoline) | Larger (new per-thread struct & scheduler hook) |
| Proven at `4 MB` RAM | **Yes** (`ring3_live_001_4m_verify.log`) | Not yet built |
| Safety for single active CPL3 task | **High** (with clear-on-use + `(cs & 3) == 3`) | High |
| Multi-threaded SMP scalability | Needs per-CPU ownership guard | Better long-term |

**Recommendation:** **Approach A** for v1.0.7 minimal safe closure; defer Approach B until multi-threaded userspace scheduling is introduced.

---

## 5. Telemetry State Machine (Proposed)

- `FAULT_DETECTED` → `FAULT_CLASSIFIED` (`CPL3` vs `CPL0`) → `RECOVERY_ELIGIBLE` (continuation valid) → `RECOVERY_ATTEMPTED` (`record_exit(-(128 + vector))`) → `RECOVERY_COMPLETED` (**only** after kernel continuation resumes; sets `fault_contained_without_kernel_crash = true`).
- Any failed check transitions to `RECOVERY_REJECTED` / `RECOVERY_FAILED_FATAL` → `cli; hlt`.

---

## 6. Preservation Verification

- **RAM Baseline:** strictly **`4 MB`** (`-m 4M`).
- **Source modifications / builds / QEMU runs / Git operations:** **None**.
- **Baseline ISO (`712201A8...9B0B`), Primary, Secondary, Recovery, Stage-1, Shell, and `C:\asl`:** **UNMODIFIED**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.

**STOP — AWAITING EXPLICIT USER REVIEW AND AUTHORIZATION.**
