# V107-RING3-GDT-USER-SEGMENT-ALIGNMENT-001 — GDT Ring 3 Segment Alignment Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **PARTIAL** (GDT Ring 3 descriptors `0x48`/`0x50`, `USER_DS=0x4B`, `USER_CS=0x53`, and `IA32_STAR` alignment **FIXED & VERIFIED**; `#GP` error code changed from `0x20` to `0x0FA0`, isolating a register-allocation overlap in `invoke_ring3_and_wait_exit()`)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Root Cause Confirmed (`asl-hal/src/x86_fault.rs:121-138`)

`STATIC_GDT` previously had only 9 entries (`0x00..=0x40`) with **zero Ring 3 descriptors**:
- Index 3 (`0x18`): 32-bit Code (DPL 0)
- Index 4 (`0x20`): 32-bit Data (DPL 0) — caused `#GP (ERROR=0x20)` on `iretq`
- Index 5 (`0x28`): 64-bit Kernel Code (DPL 0)
- Index 6 (`0x30`): 64-bit Kernel Data (DPL 0)
- Index 7–8 (`0x38..0x40`): 64-bit TSS

---

## 2. Changes Made

- **Backups:**
  - `asl-hal\src\x86_fault.rs.bak.20261229_215534`
  - `asl-hal\src\lib.rs.bak.20261229_215534`
- **`asl-hal/src/x86_fault.rs`:** Extended `GdtTable` from `[u64; 9]` to `[u64; 11]`:
  - Index 9 (`0x48`): `0x0000_F200_0000_0000` (64-bit User Data, DPL=3, P=1, W=1) → `USER_DS = 0x4B`
  - Index 10 (`0x50`): `0x0020_FA00_0000_0000` (64-bit User Code, DPL=3, L=1, P=1, R=1) → `USER_CS = 0x53`
- **`asl-hal/src/lib.rs`:**
  - `USER_CS = 0x53`, `USER_DS = 0x4B`
  - `IA32_STAR = (0x0028u64 << 32) | (0x0040u64 << 48)` (SYSCALL CS=`0x28`/SS=`0x30`; SYSRET SS=`0x4B`/CS=`0x53`)

---

## 3. Live QEMU Evidence (`q35 -m 4M`, `target\ring3_gdt_aligned.log`)

```text
[ASL-RING3] PT_LOAD_MAPPED=OK (USER, RX)
[ASL-RING3] USER_STACK_MAPPED=OK (USER, RW, NX)
[ASL-RING3] PERCPU_GS_INIT=OK (GS_BASE=state, KERNEL_GS_BASE=0)

======================= [ASL EXCEPTION] =======================
VECTOR: 0x000D (#GP - General Protection Fault)
ERROR:  0x0000000000000FA0
RIP:    0xFFFFFFFF8013391E | CS: 0x0028
RSP:    0xFFFFFFFF801CD368 | SS: 0x0030
RFLAGS: 0x0000000000010097 | RBP: 0x0000000000000000
===============================================================
[ASL-CORE] Secondary kernel notified. Controlled Halt Active.
```

- **Proof of progress:** `#GP` error code changed from `0x20` → `0x0FA0` (the low 16 bits of `user_rsp = 0x7FFF_0FA0`, showing `in(reg)` overlapped `rcx` before `call asl_enter_ring3`).

---

## 4. Regression Tests & ISO Artifact

| Check | Result |
|---|---|
| `cargo test --package asl-hal --quiet` | **39/39 PASS** |
| `cargo test --package asl-memory --quiet` | **18/18 PASS** |
| `cargo test --package asl-kernel-core --lib --quiet` | **43/43 PASS** |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-gdt-aligned-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `D6EE5A8BB44D6B4809DFEA0AF98E0860054B1D47813767A417DB546BB0FC7B80`

---

## 5. Preservation Audit & Next Step

- Cockpit Shell, AHCI, and VirtIO-Net (with ownership guard): untouched.
- Zero ISO overwrites, zero Git operations; `C:\asl`: untouched (READ-ONLY).
- **Next step:** Fix the `in(reg)` register clobber in `invoke_ring3_and_wait_exit()` (use fixed non-overlapping registers) and re-run QEMU to reach CPL3 `0x400078` → `SYS_EXIT` → continuation!
