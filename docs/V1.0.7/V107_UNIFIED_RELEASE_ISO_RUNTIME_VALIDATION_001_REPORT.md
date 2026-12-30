# V107-UNIFIED-RELEASE-ISO-RUNTIME-VALIDATION-001
## Runtime Validation Report for `target/asl-core-kernel-v1.0.7-unified.iso`

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Unified ISO:** `target/asl-core-kernel-v1.0.7-unified.iso` (`4,976,640 B`, SHA-256 `C5F4B1356ED71B851C970157BF2F0FBA583B60F01585C40782757828D625265F`)  
**Final Verdict:** **`PARTIAL — SOME RUNTIME TESTS REMAIN`**

---

## 1. Pre-Flight Verification

- Unified ISO size (`4,976,640 B`) and SHA-256 (`C5F4B135...265F`) verified **MATCH**.
- Historical baseline ISO (`ring3-reloc-fix-test.iso`) untouched.
- Original OVMF VARS (`5D2AC383...5D1E`) untouched; disposable copy `target/v107_unified_t3_ovmf_vars.fd` used for Test 3.

## 2. Test Results Summary

| Test | Boot Path / RAM | Result | User Confirmation | Key Evidence |
| :--- | :--- | :--- | :--- | :--- |
| **TEST 1** | BIOS/Limine Primary (`M032`, `-m 4M`) | **PASS** | **CONFIRMED (user screenshots)** | `Limine 12.9.4 (x86-64, BIOS)` → `ASL-KERNEL>_` (VGA + PowerShell COM1 serial, `4,427 B` log `v107_unified_t1_bios_primary_4m.log`, `[ASL-EFI-DIAG] EFI_MEMMAP=ABSENT`, `4 MB RAM detected`) |
| **TEST 2** | BIOS/Limine Secondary Recovery (`-m 4M`) | **PASS** | **CONFIRMED (user screenshot)** | `ASL-SEC-RECOVERY>` in PowerShell COM1 serial (`VERSION=1.0.7 DUAL_ROLE=TRUE CORE_SERVICES=TRUE`, `usable_kb=2412`, `Free: 2412 KB`; VGA black expected) |
| **TEST 3** | UEFI/OVMF (`256 MB`, `-smp 2`, disposable VARS) | **PARTIAL** | **CONFIRMED (user screenshot)** | Booted directly into **`Limine 12.9.4 (x86-64, UEFI)`** menu showing `Primary` + `Secondary Recovery` (via `limine-uefi-cd.bin` El Torito FAT image, **not** outer ISO9660 `EFI\BOOT\BOOTX64.EFI` `M036` Stage-1) |
| **TEST 4** | UEFI/OVMF Fail-Closed (`M036` → Secondary) | **NOT TESTED** | Pending | Not executed because UEFI El Torito FAT image inside `limine-uefi-cd.bin` currently holds Limine UEFI directly rather than `M036` |

## 3. Preservation Attestation

- No Rust source, test source, Cargo manifest/lockfile, production binary, ISO, original OVMF VARS, or historical baseline ISO modified.
- No Git operations performed; `C:\asl` untouched; `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.

## 4. Recommended Next Step

Either:
1. Keep BIOS/Limine `4 MB` + UEFI/Limine `256 MB` unified ISO as-is (with `M036` ESP distributed separately), **or**
2. Authorize a small packaging-only update to embed `M036` + `LIMINE.EFI` inside a new UEFI El Torito FAT image if single-ISO UEFI `M036` auto-invocation is desired.
