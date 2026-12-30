# V107-RING3-LIVE-INVOCATION-AND-RETURN-001 — Live CPL3 Invocation & `#GP` Selector Finding Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **PARTIAL / BLOCKED** (live `asl_enter_ring3()` executed on `QEMU q35 -m 4M` and caught an exact `#GP` with selector error code `0x20` — GDT selector mismatch)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Change Summary

- **Backups:**
  - `asl-kernel-core\src\m33_suite.rs.bak.20261229_215145`
  - `asl-kernel-core\src\lib.rs.bak.20261229_215145`
- **`asl-kernel-core/src/m33_suite.rs`:** Added `invoke_ring3_and_wait_exit(entry: u64) -> i64`, saving `exit_rsp` / `exit_rip` (`lea r8, [rip + 2f]`) directly into `RING3_PERCPU_STATE`, invoking `asl_enter_ring3(entry, 0x7FFF_0FA0, USER_CS, USER_DS)`, and resuming at label `2:` on `SYS_EXIT`.
- **`asl-kernel-core/src/lib.rs`:** Called `invoke_ring3_and_wait_exit(staged.entry_vaddr)` immediately after `stage_external_elf_ring3()` succeeds.

---

## 2. Exact Live QEMU Evidence (`q35 -m 4M`, `target\ring3_live_inv_return.log`)

```text
[ASL-RING3] EXTERNAL ELF HANDOFF VERIFIED (M4 READY)
[ASL-RING3] PT_LOAD VALIDATED entry=0x0000000000400078 vaddr=0x0000000000400000
[ASL-RING3] PT_LOAD_MAPPED=OK (USER, RX)
[ASL-RING3] USER_STACK_MAPPED=OK (USER, RW, NX)
[ASL-RING3] PERCPU_GS_INIT=OK (GS_BASE=state, KERNEL_GS_BASE=0)

======================= [ASL EXCEPTION] =======================
VECTOR: 0x000D (#GP - General Protection Fault)
ERROR:  0x0000000000000020
RIP:    0xFFFFFFFF8013391E | CS: 0x0028
RSP:    0xFFFFFFFF801CD368 | SS: 0x0030
RFLAGS: 0x0000000000010097 | RBP: 0x0000000000000000
===============================================================
[ASL-CORE] Secondary kernel notified. Controlled Halt Active.
```

---

## 3. Root Cause Identified

- Active kernel segment selectors are **`CS = 0x28`**, **`SS = 0x30`**.
- `iretq` inside `asl_enter_ring3()` attempted to load `USER_CS = 0x23` (descriptor index `0x20`, RPL `3`) and `USER_DS = 0x1B` (descriptor index `0x18`, RPL `3`).
- The CPU raised `#GP` with **`ERROR = 0x0000000000000020`**, proving GDT descriptor `0x20` is **not** a valid Ring 3 code segment in the active GDT.

---

## 4. ISO Artifact & Next Step

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-live-inv-return-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `A6BA729C40642A903A05C623115F3E06E73AB68887E5249BBA4660EE6F4BF019`
- **Next step:** Inspect the active GDT descriptors in `asl-hal`, install/verify valid Ring 3 user code/data selectors matching `CS=0x28`/`SS=0x30`, update `USER_CS`/`USER_DS` and `IA32_STAR`, and re-run the same QEMU test.

---

## 5. Preservation Audit

- Cockpit Shell, AHCI, and VirtIO-Net (with ownership guard): untouched.
- Zero ISO overwrites, zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
