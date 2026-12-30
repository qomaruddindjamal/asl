# V107-STAGE1-RECOVERY-FAILURE-AND-REGRESSION-CLOSURE-001

**Mission ID:** `V107-STAGE1-RECOVERY-FAILURE-AND-REGRESSION-CLOSURE-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Firmware:** `edk2-x86_64-code.fd` + disposable writable copies of `edk2-i386-vars.fd`  
**QEMU Config:** `q35`, `-m 256M` (OVMF DXE/BDS firmware requirement; BIOS kernel-only tests remain `4M`), `-drive file=fat:rw:<esp>,format=raw`  
**Production `BOOTX64.efi`:** `9,728 bytes`, SHA-256 `5DBE1FDB011C6C094B51FE1C86E8887DA6FF92CB618A74D698B43532EACA4A28` (unmodified)  
**Overall Status:** **`PASS` (Explicit Primary Recovery Lifecycle R1–R11 closed on QEMU/OVMF; `S6` Primary panic-flag wiring remains a separate unimplemented task)**

---

## 1. R5 & R7 Live OVMF Results (`VERIFIED-ON-VM`)

| Test | Scenario | Status | Serial Evidence |
|---|---|---|---|
| **R5a** | Invalid / unsupported auth bit (`FLAG_PRIMARY_FAILED \| 0x0004 = 0x0005`) | **PASS** | `STATE=PRIMARY_FAILED_FLAG_ACTIVE (no recovery auth -> Secondary)` → `[ASL-SEC] MODE=RECOVERY READY` ([r5a_invalid_auth.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_closure_tests/r5a_invalid_auth.log)) |
| **R5b** | Unsupported state version (`version=2`, valid checksum) | **PASS** | `STATE=CORRUPT (safe fallback to Secondary)` → `[ASL-SEC] MODE=RECOVERY READY` ([r5b_unsupported_ver.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_closure_tests/r5b_unsupported_ver.log)) |
| **R7** | Recovery `SetVariable` failure (disposable fault-injected supervisor returning `EFI_WRITE_PROTECTED = 0x8000_0000_0000_0008`) | **PASS (FI)** | `[ASL-STAGE1-TEST-FI] INJECTING SetVariable FAILURE (EFI_WRITE_PROTECTED)` → `RECOVERY_REJECTED: SET_VARIABLE_FAILED -> SECONDARY` → `[ASL-SEC] MODE=RECOVERY READY`. No `PRIMARY_RECOVERED` emitted. ([r7_setvar_fail.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_closure_tests/r7_setvar_fail.log)) |

### R7 Fault-Injection Methodology & Note
- Disposable copy: `target\stage1_closure_tests\supervisor_r7_fi\target\x86_64-unknown-uefi\release\BOOTX64.efi` (`9,216 bytes`, SHA-256 `7F98EDAC2F367C63BD64E55BB82026E8F945FD7871F500B4EE8E615A546A36E5`).
- This is a **test-harness fault injection** (simulating `EFI_WRITE_PROTECTED`), not a naturally occurring OVMF flash failure.
- `r7_vars.fd` changed from `AAB1E40D...4287` to `555EC8B8...2C2C` due to OVMF updating its own boot variables (`BootOrder`/`BootCurrent`) during boot; `ASL_BOOT_STATE` was **never** written because the `SetVariable` call was bypassed.

---

## 2. R11 Complete Regression Matrix

| Test | Description | Status | Evidence Artifact |
|---|---|---|---|
| **S1** | Normal Primary boot | **PASS** | `s1_primary_normal.log` |
| **S2** | Primary missing → Secondary | **PASS** | `s2_primary_missing.log` |
| **S3 / S4** | Primary corrupt / SHA-256 mismatch → Secondary | **PASS** | `s3_primary_corrupt.log` |
| **S5** | Persistent `FLAG_PRIMARY_FAILED` across reboot | **PASS** | `s5_boot2_persist.log` |
| **S7** | Secondary missing → controlled halt (no boot loop) | **PASS** | `s7_secondary_failure.log` |
| **S9** | UEFI NV variable persistence (`NV\|BS\|RT`) | **PASS** | `s5_vars.fd` hash delta |
| **R1** | Clean state (`ABSENT`) → Primary | **PASS** | `r1.log` |
| **R2 / R3** | Restored Primary without auth → Secondary | **PASS** | `r3.log` |
| **R4** | Explicit recovery auth + valid Primary → clear & Primary | **PASS** | `r4.log` |
| **R5a / R5b** | Invalid auth bit / unsupported version → Secondary | **PASS** | `r5a_invalid_auth.log`, `r5b_unsupported_ver.log` |
| **R6** | Auth + corrupt Primary → rejected & Secondary | **PASS** | `r6.log` |
| **R7** | `SetVariable` failure (FI) → rejected & Secondary | **PASS (FI)** | `r7_setvar_fail.log` |
| **R8** | Reboot after R4 (same `r4_vars.fd`) → Clean & Primary | **PASS** | `r8.log` |
| **R9** | Stale auth without failure flag → rejected & cleared & Secondary | **PASS** | `r9.log` |
| **R10** | Corrupt checksum → safe Secondary fallback | **PASS** | `r10.log` |

---

## 3. Read-Only Code-Path Audit (`asl-stage1-supervisor\src\main.rs`)

- **Recovery `SetVariable` failure:** Only sets `select_primary = true` inside `if cst == EFI_SUCCESS`. All other returns emit `RECOVERY_REJECTED: SET_VARIABLE_FAILED -> SECONDARY` and leave `select_primary = false`.
- **Stale auth replay:** `FLAG_RECOVERY_AUTHORIZED` without `FLAG_PRIMARY_FAILED` sets `force_secondary = true` unconditionally and attempts cleanup `SetVariable(flags=0)`.
- **Corrupt / unsupported state:** Checked via `state_size != 16 || !state.is_valid()` (`magic == "ASL1"`, `version == 1`, checksum match); forces `force_secondary = true`.

---

## 4. Preservation Audit

- **Production source changes:** **None** (0 files modified).
- **Primary Kernel, Secondary Kernel, baseline ISOs, and `C:\asl`:** **UNMODIFIED**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
- **Remaining v1.0.7 task:** **`S6` — Primary panic-flag wiring** (not authorized/started here).
