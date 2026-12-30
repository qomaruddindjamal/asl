# V107_RING3_FAULT_RECOVERY_ARCH_001_REPORT

**Mission ID:** `V107-RING3-FAULT-RECOVERY-ARCH-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY ARCHITECTURE DESIGN & SAFETY AUDIT** (0 source modifications; 0 builds; 0 QEMU runs; 0 Git operations)  
**RAM Baseline:** **Exact `4 MB` (`-machine q35 -m 4M`)**  
**Final Decision:** **`READY FOR IMPLEMENTATION REVIEW`**

---

## 1. Executive Summary

The existing Ring 3 exit path (`RING3_PERCPU_STATE::record_exit()` → `gs:[0x18]` kernel continuation → Cockpit Shell) already provides a **safe, proven return trampoline** from CPL3 back to CPL0 at `4 MB` RAM. The minimal, microkernel-clean architecture for automatic CPL3 fault recovery is to reuse that **exact continuation trampoline** exclusively when `(ctx.cs & 3) == 3`, while keeping **all CPL0 faults** strictly fatal (`cli; hlt` / panic).

---

## 2. Existing Architecture vs. Proposed Design

| Component | Location | Status | Notes |
|---|---|---|---|
| **CPL3 vs CPL0 classification** | `asl-hal/src/x86_fault.rs` (`(ctx.cs & 3) == 0` guard check) | **EXISTING** | Already distinguishes CPL0 from CPL3 |
| **User fault telemetry adapter** | `asl-kernel-core/src/m33_suite.rs:190-199` | **EXISTING** | Records `vector`, `error_code`, `cr2` (only when `vector == 14`) |
| **Kernel continuation trampoline** | `RING3_PERCPU_STATE` (`record_exit()`, `gs:[0x18]`) | **EXISTING** | Proven live on `SYS_EXIT(0)` at `4 MB` RAM |
| **CPL3 fault redirect to continuation** | `x86_fault.rs` / `m33_suite.rs` | **MISSING** | Currently falls through to `cli; hlt` |
| **Legacy `ctx.rip += 7` handler** | `m33_suite.rs:201-222` | **UNSAFE** | Must **not** be used for general fault termination |

---

## 3. Proposed Recovery Flow

```mermaid
flowchart TD
    A["CPU Exception (#PF / #GP / #UD)"] --> B{"(ctx.cs & 3) == 3 ?"}
    B -->|"No (CPL0 kernel fault)"| C["Existing Fatal Path: Log + Controlled Halt (cli; hlt)"]
    B -->|"Yes (CPL3 user fault)"| D["Record Telemetry: vector, error_code, cr2, rip, cs"]
    D --> E{"RING3_PERCPU_STATE exit context valid?"}
    E -->|"No"| C
    E -->|"Yes"| F["record_exit(-128 - vector as i64)"]
    F --> G["Restore kernel RSP/RIP/flags via continuation trampoline"]
    G --> H["Resume Kernel -> Cockpit Shell (ASL-KERNEL>_)"]
```

---

## 4. Minimal Phased Implementation Plan (For Separate Authorization)

1. **Step 1 — Continuation Validation Helper:** Add a read-only check verifying `RING3_PERCPU_STATE` continuation `rip != 0` and `rsp != 0` before any redirect.
2. **Step 2 — CPL3-Only Redirect Hook:** Inside the `#PF` / `#GP` / `#UD` handler in `asl-hal/src/x86_fault.rs`, call the registered user-fault recovery callback **only** when `(ctx.cs & 3) == 3`. If it returns `false` or continuation is invalid, fall through to the existing `cli; hlt`.
3. **Step 3 — Wire `m3_3_user_fault_adapter`:** Record `fault_origin_cpl = 3`, `fault_contained_without_kernel_crash = true`, and redirect to the `SYS_EXIT` continuation with exit code `-(128 + vector as i64)` (e.g., `-142` for `#PF`).
4. **Step 4 — Live `4 MB` Validation:** Re-run `sup-probe.elf` (`target\ring3_supervisor_isolation_m001\`) on `QEMU q35 -m 4M` and verify: `#PF` (`ERROR=0x05`, `CR2=0xFFFFFFFF80100000`) → `RING3_KERNEL_CONTINUATION_RESUMED exit_code=-142` → `ASL-KERNEL>_` active and responsive.

---

## 5. Safety & Failure Matrix

| Scenario | Safe Response |
|---|---|
| CPL3 `#PF` (Supervisor page read/write) | Record telemetry, terminate CPL3 via continuation (`-142`), resume Shell |
| CPL3 `#GP` / `#UD` | Record telemetry, terminate CPL3 via continuation, resume Shell |
| CPL0 `#PF` / kernel fault | **Remains fatal** (`cli; hlt` / panic) |
| Invalid / null continuation context | **Remains fatal** (`cli; hlt`) |
| Nested / Double Fault (`#DF`) | **Remains fatal** (IST1 controlled halt) |

---

## 6. Preservation Verification

- **RAM Baseline:** strictly **`4 MB`** (`-m 4M`).
- **Source changes / builds / QEMU runs / Git operations:** **None**.
- **Baseline ISO (`712201A8...9B0B`), Primary, Secondary, Recovery, Stage-1, Shell, and `C:\asl`:** **UNMODIFIED**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.

**STOP — AWAITING EXPLICIT USER REVIEW AND AUTHORIZATION.**
