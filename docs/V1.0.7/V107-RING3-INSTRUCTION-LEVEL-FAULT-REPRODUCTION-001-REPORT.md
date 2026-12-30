# V107-RING3-INSTRUCTION-LEVEL-FAULT-REPRODUCTION-001 — Root Cause Proven Report

**Target Version:** ASL Kernel v1.0.7  
**Mode:** READ-ONLY Forensic Reproduction (zero source changes, zero ISO rebuilds, zero Git operations)  
**Status:** **COMPLETE — ROOT CAUSE 100% PROVEN**  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**ISO Used:** `asl-core-kernel-v1.0.7-ring3-cpl-class-fix-test.iso`  
**Verified SHA-256:** `379C1A066205BA73752085AB8B789A406E67CE4AA67A8FA507A23F6CF141358A`  
**Date:** 2026-12-29

---

## 1. Smoking-Gun QEMU Physical Memory Evidence

```text
(qemu) xp /1gx 0x383000
00383000: 0x0000000000140027

(qemu) xp /16bx 0x24a078
0024a078: 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00
0024a080: 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00
```

- `gva2gpa 0x400078` → **`0x0024A078`**.
- The 16 bytes at physical address **`0x0024A078`** are **all `0x00`**, NOT the `/apps/hello-userspace` bytes (`8C C8 83 E0 03 48 89 C3 ...`) that were copied into `M3_3_USER_CODE_PAGE`.

---

## 2. Exact Root Cause (`asl-kernel-core/src/m33_suite.rs:708-717`)

```rust
let user_code_phys = if code_virt >= 0xFFFF_FFFF_8000_0000 {
    code_virt - 0xFFFF_FFFF_8000_0000
} else {
    code_virt - hhdm
};
```

- `stage_external_elf_ring3()` assumed the kernel physical load offset is `0x0` (`virt - 0xFFFFFFFF80000000`).
- In reality, Limine loads the kernel at `virt = 0xFFFFFFFF80100000` → **`phys = 0x000000000015B000`** (`hv.kernel_physical_base`).
- Therefore, `map_page(0x400000, user_code_phys, ...)` and `map_page(0x7FFF0000, user_stack_phys, ...)` mapped the **wrong physical frames** (off by `0x5B000`), pointing CPL3 at zeroed RAM!

---

## 3. Exact One-Line Fix for Next Mission

Pass `kernel_virt_base` and `kernel_phys_base` (from `handover`) into `stage_external_elf_ring3()` and compute:
```rust
let user_code_phys = code_virt - kernel_virt_base + kernel_phys_base;
let user_stack_phys = stack_virt - kernel_virt_base + kernel_phys_base;
```

---

## 4. Preservation Audit

- Zero source files modified.
- Zero ISO rebuilds or overwrites.
- Zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
