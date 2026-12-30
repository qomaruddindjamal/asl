# V107-RING3-FAULT-RECOVERY-EXCEPTION-SAFETY-DESIGN-001
## Exception-Context Mapping Validation, Continuation Ownership & Safe Recovery Contract

**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** STRICT READ-ONLY Architecture & Safety Design  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M`)  
**Final Decision:** **`PARTIAL — KEEP FAULTS FATAL`**

---

## 1. Executive Summary

This design audit evaluates whether ASL Kernel v1.0.7 can safely transition from the current CPL3 `#PF` **Controlled Halt** (`cli; hlt` in `asl-hal/src/x86_fault.rs:485`) to an automatic exception-context recovery contract returning control to the kernel continuation (e.g., Cockpit Shell).

Based on the verified source locations and prior safety audits (`V107_RING3_FAULT_RECOVERY_001_REPORT.md`, `V107_RING3_FAULT_RECOVERY_ARCH_001_REPORT.md`, `V107_RING3_FAULT_RECOVERY_FINAL_SAFETY_AUDIT_001_REPORT.md`), the conclusion for **v1.0.7** is:

> **`PARTIAL — KEEP FAULTS FATAL`**  
> Keep CPL3 `#PF` as a Controlled Halt (`cli; hlt`) for v1.0.7 until lock-free exception-context mapping validation, atomic single-use continuation lifecycle, and explicit multi-thread/SMP ownership are implemented and verified in a separately authorized mission.

No source files were modified, no builds were executed, no QEMU sessions were launched, and no Git operations were performed.

---

## 2. Verified Current Baseline (Source Evidence)

| Component | Location | Current Behavior | Recovery Suitability |
| :--- | :--- | :--- | :--- |
| `#PF` Exception Handler | `asl-hal/src/x86_fault.rs:485` | Executes `cli; hlt` (Controlled Halt) | Safe fail-closed baseline |
| `PerCpuSyscallState` | `asl-hal/src/lib.rs:371-399` | Stores `exit_rsp` (`+0x10`), `exit_rip` (`+0x18`), verified via `offset_of!` at lines `439–440`; `set_exit_context()`, `record_exit()` | Lacks atomic generation/consumed state and explicit ownership token |
| Syscall Dispatcher | `asl-kernel-core/src/m33_suite.rs:119-187` | `m3_3_custom_syscall_dispatcher()` (`SYS_EXIT=1`, `SYS_WRITE=2` with bounds check `-14`, `SYS_YIELD=4 -> 0`, `SYS_GETPID=8 -> 1`, reserved `3,5,6,7 -> -3`) | Verified at exact `4 MB` RAM |
| Fault Adapter (Telemetry) | `asl-kernel-core/src/m33_suite.rs:190-199` | `m3_3_user_fault_adapter()` logs telemetry and sets `fault_contained_without_kernel_crash = false` | Telemetry only; does not redirect |
| Legacy Fault Handler | `asl-kernel-core/src/m33_suite.rs:201-222` | `m3_3_user_fault_handler()` advances `ctx.rip += 7` | **UNSAFE — DO NOT USE** |

**Verified Runtime Evidence (Preserved):**
- `V107_RING3_LIVE_001_REPORT.md`: Live Ring 3 execution PASS at `-m 4M`.
- `V107_RING3_LIVE_NEGATIVE_001_REPORT.md`: `SYS_YIELD`, `SYS_GETPID`, reserved syscalls (`-3`), `SYS_EXIT(0)` PASS at `-m 4M`.
- `V107_RING3_SUPERVISOR_ISOLATION_001_REPORT.md`: CPL3 read of `0xFFFFFFFF80100000` triggered `#PF` (`VECTOR=0x0E`, `ERROR=0x05`, `P=1 W=0 U=1`, `CR2=0xFFFFFFFF80100000`), caught cleanly by Controlled Halt.

---

## 3. Exception-Context Mapping Validation Strategies

Any recovery path that redirects execution from a CPL3 `#PF` handler to a kernel continuation (`exit_rip`, `exit_rsp`) must prove that both the code target and stack region are mapped, non-null, canonical, properly aligned, and supervisor-only (`US=0`) without allocating memory, taking locks, or risking a nested `#PF`.

| Strategy | Mechanism | Pros | Cons / Risks | Verdict |
| :--- | :--- | :--- | :--- | :--- |
| **A1 — Direct 4-Level PT Walk in `#PF`** | Walk active `CR3` using HHDM to verify `P=1`, `W`, `NX`, `US=0` for `exit_rip` and `exit_rsp` stack pages inside `#PF` | Verifies live hardware mapping at fault time | Higher complexity in exception context; must handle HHDM validity, large pages (2 MB / 1 GB), and zero-panic arithmetic | Viable for future v1.0.8+ hardening |
| **A2 — Prevalidated Registration** | Validate `exit_rip` / `exit_rsp` at `set_exit_context()` time before entering Ring 3 and record a validated flag + expected `CR3` | Moves heavy validation out of `#PF`; constant-time check inside `#PF` | Vulnerable to stale validation if page tables change before the fault | Good companion to A3/A1 |
| **A3 — Trusted Kernel Continuation Invariant** | Guarantee continuation resides in permanently mapped, immutable kernel `.text` and statically allocated supervisor kernel stack | Minimal `#PF` overhead; deterministic on `4 MB` RAM | Requires strict proof that no teardown/unmap can affect the continuation or its stack | Required baseline invariant |

**Recommended Future Contract:** Combine **A3** (immutable kernel continuation invariant) with **A2** (`CR3` + range prevalidation at registration) and a minimal lock-free **A1** check before committing the redirect.

---

## 4. Continuation Ownership & Lifecycle Contract

### 4.1 Ownership (`PerCpuSyscallState`)
1. **Per-CPU Isolation:** A fault on CPU `k` may only read/consume CPU `k`'s `PerCpuSyscallState`. Cross-CPU continuation access is forbidden.
2. **Thread/Invocation Identity:** Current `PerCpuSyscallState` does not carry an invocation ID or generation counter. Without one, a stale continuation from a prior Ring 3 run could be erroneously reused.
3. **SMP Safety:** Reads/writes to the continuation state must be atomic (`Acquire`/`Release`) and safe with interrupts disabled (`cli`) inside `#PF`.

### 4.2 Nested Exception & Interrupt Safety
- Entry into `#PF` must execute with `IF=0` (interrupt gate).
- A recovery redirect must **never** acquire mutexes, invoke the heap allocator, or perform blocking serial I/O before consuming the continuation token.
- Any fault originating from CPL0 (`(error_code & 0x4) == 0` or `cs & 3 != 3`) must **immediately** bypass user recovery and execute Controlled Halt (or Secondary failover path where applicable).

### 4.3 Single-Use Consumption (`D1` / `D2` / `D3`)
| Rule | State Transition | Requirement |
| :--- | :--- | :--- |
| **D1 — Armed** | `IDLE → ARMED` | Written atomically *before* `sysretq` / `iretq` into Ring 3; binds `(cr3, exit_rip, exit_rsp, generation)`. |
| **D2 — Consume Exactly Once** | `ARMED → CONSUMED` | Inside `#PF`, atomically transition using `compare_exchange`. If not `ARMED` (or `CR3` mismatch), abort recovery and execute Controlled Halt. |
| **D3 — Disarm on Normal Exit** | `ARMED → IDLE` | `SYS_EXIT` must disarm the continuation before returning to the shell so no later fault can reuse it. |

---

## 5. Safe Recovery Decision Tree

```text
#PF Entry (Interrupt Gate, IF=0)
  │
  ├─ Is origin CPL3 (CS & 3 == 3 AND error_code & U-bit)?
  │    └─ NO  → Controlled Halt (cli; hlt)  [Kernel fault — never recover]
  │
  ├─ Is PerCpuSyscallState state == ARMED (atomic CAS → CONSUMED)?
  │    └─ NO  → Controlled Halt (cli; hlt)  [No active/unique continuation]
  │
  ├─ Does active CR3 match armed CR3?
  │    └─ NO  → Controlled Halt (cli; hlt)  [Address-space mismatch]
  │
  ├─ Are exit_rip & exit_rsp canonical, aligned, supervisor-only (US=0), and valid (A3/A2/A1)?
  │    └─ NO  → Controlled Halt (cli; hlt)  [Invalid continuation target]
  │
  └─ Redirect exception frame / trampoline to (exit_rip, exit_rsp) with fault status code
       (Log telemetry safely without locks or heap allocation)
```

---

## 6. Approach Comparison

| Approach | Summary | Complexity | Risk | 4 MB Impact | Recommendation |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Approach A — Keep Faults Fatal (Controlled Halt)** | Retain `cli; hlt` in `x86_fault.rs:485` for CPL3 `#PF` in v1.0.7 | None | Lowest (fail-closed, zero stale-continuation risk) | Zero | **Recommended for v1.0.7** |
| **Approach B — Single-Use Trampoline Redirect** | Add atomic `ARMED/CONSUMED/IDLE` + `CR3` check + A2/A3 validation in `PerCpuSyscallState` and `#PF` | Medium | Low–Medium if strictly tested on single-CPU and SMP | Minimal (no heap) | Recommended for a dedicated v1.0.8+ mission |
| **Approach C — Full Preemptive Process Isolation** | Per-process address spaces, scheduler kill-and-reap, full deferred reclamation | High | High scope expansion | Needs careful budget audit on `4 MB` | Out of scope for v1.0.7 |

---

## 7. Implementation Readiness Boundary

Before authorizing **Approach B** in a future mission, the following prerequisites must be implemented and verified at `-m 4M`:
1. Atomic state machine (`IDLE`, `ARMED`, `CONSUMED`) and `generation` + `cr3` fields in `PerCpuSyscallState`.
2. `SYS_EXIT` disarming transition (`ARMED → IDLE`).
3. Lock-free, allocation-free validation of `exit_rip` and `exit_rsp` (A3 invariant + A2 registration check + optional A1 walk).
4. Negative tests proving: CPL0 `#PF` never recovers, double-fault / non-armed continuation halts cleanly, and `CR3` mismatch halts cleanly.
5. Preservation of `4 MB` RAM lock (`-machine q35 -m 4M`).

---

## 8. Preservation Verification

- **Source code modified:** NONE (STRICT READ-ONLY).
- **Builds / QEMU runs executed:** NONE.
- **Git operations:** NONE.
- **Canonical `C:\asl`:** Untouched (READ-ONLY).
- **Forbidden `C:\mitranet`:** Not accessed.
- **Protected Artifacts (unchanged baselines):**
  - Original OVMF VARS: `C:\Program Files\qemu\share\edk2-i386-vars.fd` (`5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E`)
  - M032 Production Primary ELF: `527,184 bytes` (`56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC`)
  - Stage-1 M036 `BOOTX64.efi`: `9,728 bytes` (`934BEF1C9CB395F2237E01747B2905E0BAABC8FE34CDD854989BDD35E2682587`)
  - Secondary ELF: `41,528 bytes` (`D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28`)
  - Baseline Ring 3 ISO: `target\asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso` (`4,823,040 bytes`, `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B`)
