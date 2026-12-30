# V107-RING3-CPL-CLASSIFICATION-FIX-AND-FAULT-TRACE-001 — CPL0 Guard-Page Classification Fix Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **COMPLETE** (for false-positive classification fix; overall Ring 3 remains **PARTIAL** until live `SYSCALL` → `SYS_EXIT` → continuation completes)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Change Summary

- **Pre-change SHA-256 (`asl-kernel-core/src/lib.rs`):** `B5EFA3C9F1A5E86813F9A73B8B8FAA3C32864261D231F127D47A3DB57CA787EA`
- **Backup:** `asl-kernel-core\src\lib.rs.bak.20261229_221127`
- **Exact diff (`asl-kernel-core/src/lib.rs:890`):**
  ```diff
  -    let stack_overflow_hit = classify_stack_overflow(ctx.cr2, ctx.rsp, s_bottom);
  +    let stack_overflow_hit = (ctx.cs & 3) == 0 && classify_stack_overflow(ctx.cr2, ctx.rsp, s_bottom);
  ```

---

## 2. Live QEMU Verification (`q35 -m 4M`, `target\ring3_cpl_class_fix.log`)

```text
[ASL-RING3-DIAG] USER_CODE_0x400078: 8C C8 83 E0 03 48 89 C3 48 C7 C0 02 00 00 00 48 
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
[ASL-CORE] Secondary kernel notified. Controlled Halt Active.
```

- False-positive `STACK OVERFLOW (GUARD PAGE HIT)` is **eliminated** on CPL3 faults.
- Original `#PF` diagnostics remain completely intact.

---

## 3. Regression Tests & ISO Artifact

| Check | Result |
|---|---|
| `cargo test --package asl-hal --quiet` | **39/39 PASS** |
| `cargo test --package asl-memory --quiet` | **18/18 PASS** |
| `cargo test --package asl-kernel-core --lib --quiet` | **43/43 PASS** |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-cpl-class-fix-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `379C1A066205BA73752085AB8B789A406E67CE4AA67A8FA507A23F6CF141358A`

---

## 4. Preservation Audit

- ELF loader, page-table permissions, GDT, `USER_CS`, `USER_DS`, `IA32_STAR`, register constraints, kernel stack size, Cockpit Shell, AHCI, and VirtIO-Net: untouched.
- Zero ISO overwrites, zero Git operations; `C:\asl`: untouched (READ-ONLY).
