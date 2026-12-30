# V107-RING3-LIVE-FAULT-REGISTER-DIAGNOSTICS-001 — Live `#PF` & User Code Diagnostic Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **PARTIAL** (16-byte user code page dump **matches `/apps/hello-userspace` byte-for-byte**; `#PF` at `0x400078` with `ERROR=0x05`, `CR2=0xFFFFFFFF801CFA80` confirmed live on `QEMU q35 -m 4M`)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Change Summary (Diagnostic Only)

- **Backup:** `asl-kernel-core\src\m33_suite.rs.bak.20261229_220708`
- **`asl-kernel-core/src/m33_suite.rs` (`stage_external_elf_ring3`):** Added a 1-line read-only hex dump of `(*code_page).0[0x78..0x88]` right after `load_ptload_into_page()`.

---

## 2. Live QEMU Evidence (`q35 -m 4M`, `target\ring3_diag.log`)

```text
[ASL-RING3] EXTERNAL ELF HANDOFF VERIFIED (M4 READY)
[ASL-RING3] PT_LOAD VALIDATED entry=0x0000000000400078 vaddr=0x0000000000400000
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
STACK OVERFLOW (GUARD PAGE HIT)
```

---

## 3. ELF vs Loaded Memory Comparison

- **ELF `/apps/hello-userspace` `[0x78..0x88]`:** `8C C8 83 E0 03 48 89 C3 48 C7 C0 02 00 00 00 48`
- **Loaded `M3_3_USER_CODE_PAGE` `[0x78..0x88]`:** `8C C8 83 E0 03 48 89 C3 48 C7 C0 02 00 00 00 48`
- **Result:** **EXACT 16/16 BYTE MATCH** (`mov eax, cs; and eax, 3; mov rbx, rax; mov rax, 2; ...`).

---

## 4. Regression Tests & ISO Artifact

| Check | Result |
|---|---|
| `cargo test --package asl-hal --quiet` | **39/39 PASS** |
| `cargo test --package asl-memory --quiet` | **18/18 PASS** |
| `cargo test --package asl-kernel-core --lib --quiet` | **43/43 PASS** |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-diag-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `5AF5217C00153FECDC365EEEFCC8A68D51C71A2D0D0975F401A27C2ED4210B21`

---

## 5. Preservation Audit

- Zero changes to ELF loader, page-table permissions, GDT, `USER_CS`, `USER_DS`, `IA32_STAR`, register constraints, or kernel stack size.
- Cockpit Shell, AHCI, and VirtIO-Net (with ownership guard): untouched.
- Zero ISO overwrites, zero Git operations; `C:\asl`: untouched (READ-ONLY).
