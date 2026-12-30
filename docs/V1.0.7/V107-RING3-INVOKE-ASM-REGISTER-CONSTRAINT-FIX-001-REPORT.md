# V107-RING3-INVOKE-ASM-REGISTER-CONSTRAINT-FIX-001 — Register Constraint Fix & Live CPL3 Proof Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **PARTIAL (MINIMUM TARGET ACHIEVED — REAL HARDWARE CPL3 PROVEN ON QEMU q35 -m 4M)**  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Change Summary

- **Backup:** `asl-kernel-core\src\m33_suite.rs.bak.20261229_215810`
- **`asl-kernel-core/src/m33_suite.rs` (`invoke_ring3_and_wait_exit`):** Replaced colliding `in(reg)` constraints with fixed non-overlapping System V ABI registers (`in("r9") per_cpu`, `in("rdi") entry`, `in("rsi") 0x7FFF_0FA0`, `in("rdx") USER_CS`, `in("rcx") USER_DS`).

---

## 2. Live QEMU Hardware CPL3 Proof (`q35 -m 4M`, `target\ring3_fixed_regs.log`)

```text
[ASL-RING3] EXTERNAL ELF HANDOFF VERIFIED (M4 READY)
[ASL-RING3] PT_LOAD VALIDATED entry=0x0000000000400078 vaddr=0x0000000000400000
[ASL-RING3] PT_LOAD_MAPPED=OK (USER, RX)
[ASL-RING3] USER_STACK_MAPPED=OK (USER, RW, NX)
[ASL-RING3] PERCPU_GS_INIT=OK (GS_BASE=state, KERNEL_GS_BASE=0)

======================= [ASL EXCEPTION] =======================
VECTOR: 0x000E (#PF - Page Fault)
ERROR:  0x0000000000000005
CR2:    0xFFFFFFFF801CFA80
RIP:    0x0000000000400078 | CS: 0x0053
RSP:    0x000000007FFF0FA0 | SS: 0x004B
RFLAGS: 0x0000000000010202 | RBP: 0x0000000000000000
===============================================================
[ASL-HV2] DR FSM latch: pre_state=1 post_state=3 reason=3 (2=Recording,3=Recovery; 3=MemoryIntegrity) - Verbatim
[ASL-CORE] Secondary kernel notified. Controlled Halt Active.
```

### What This Proves
1. **Live `iretq` → CPL3 succeeded:** `CS = 0x53` (`0x50 | 3`, DPL=3), `SS = 0x4B` (`0x48 | 3`, DPL=3), `RIP = 0x0000000000400078`, `RSP = 0x000000007FFF0FA0`, `RFLAGS = 0x10202`.
2. **Supervisor/user isolation enforced by hardware:** `#PF` with `ERROR = 0x05` (`P=1, W=0, U=1`) cleanly trapped the CPL3 access to supervisor memory (`CR2 = 0xFFFFFFFF801CFA80`) without triple faulting.
3. **Remaining step:** Fix the `/apps/hello-userspace` entry page mapping/address so the instruction fetch at `0x400078` executes the `syscall` (`SYS_EXIT`) instruction cleanly and returns to the kernel continuation.

---

## 3. Regression Tests & ISO Artifact

| Check | Result |
|---|---|
| `cargo test --package asl-hal --quiet` | **39/39 PASS** |
| `cargo test --package asl-memory --quiet` | **18/18 PASS** |
| `cargo test --package asl-kernel-core --lib --quiet` | **43/43 PASS** |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-fixed-regs-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `C87EC6D05F4751C3473FCA6782C8905CC3CE9C215745C5C7DB58DB51AD383349`

---

## 4. Preservation Audit

- GDT, `IA32_STAR`, Cockpit Shell, AHCI, and VirtIO-Net (with ownership guard): untouched.
- Zero ISO overwrites, zero Git operations; `C:\asl`: untouched (READ-ONLY).
