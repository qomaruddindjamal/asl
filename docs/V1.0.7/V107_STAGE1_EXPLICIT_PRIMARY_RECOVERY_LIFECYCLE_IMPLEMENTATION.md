# V107-STAGE1-EXPLICIT-PRIMARY-RECOVERY-LIFECYCLE-IMPLEMENTATION-001

**Mission ID:** `V107-STAGE1-EXPLICIT-PRIMARY-RECOVERY-LIFECYCLE-IMPLEMENTATION-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Modified File:** [main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-stage1-supervisor/src/main.rs)  
**Backup:** `asl-stage1-supervisor\src\main.rs.bak.20261229_231100` (SHA-256 `928EA8BA736FB684687F39352803FF56FD23D3731B8D15905EE4A9F26E3CACBE`, `MATCH=True`)  
**Built Binary:** `asl-stage1-supervisor\target\x86_64-unknown-uefi\release\BOOTX64.efi` (**`9,728 bytes`**, SHA-256 `5DBE1FDB011C6C094B51FE1C86E8887DA6FF92CB618A74D698B43532EACA4A28`)  
**Overall Status:** **`PARTIAL`** (explicit recovery lifecycle implemented and compiled cleanly for `x86_64-unknown-uefi`; R1–R10 full OVMF runtime matrix pending next verification pass)

---

## 1. State-Machine Design (`ASL_BOOT_STATE`, v1, 16 bytes)

Fully backward-compatible with the existing 16-byte `AslBootState` (`magic = 0x4153_4C31`, `version = 1`, `flags: u16`, `fail_count: u32`, `checksum: u32`, `NV | BS | RT`, GUID `{A51C0001-2026-4107-B001-000000000107}`).

Added flag:
- `FLAG_PRIMARY_FAILED = 0x0001`
- `FLAG_RECOVERY_AUTHORIZED = 0x0002`

| State / Condition | Action | Next State | Selected Kernel |
|---|---|---|---|
| `ABSENT` or `CLEAN` (`flags == 0`) | Check Primary ELF64 + SHA-256 | unchanged | **Primary** (if valid), else **Secondary** |
| `READ_ERROR` or `CORRUPT` (bad magic/version/checksum) | Log error, safe fallback | unchanged | **Secondary** |
| `FLAG_PRIMARY_FAILED` (no `FLAG_RECOVERY_AUTHORIZED`) | Reject bypass even if Primary SHA-256 matches | unchanged | **Secondary** |
| `FLAG_PRIMARY_FAILED \| FLAG_RECOVERY_AUTHORIZED` | Verify Primary ELF64 + SHA-256; if valid, call `SetVariable(flags=0)` | `CLEAN` (if write OK) | **Primary** (only if `SetVariable == EFI_SUCCESS`), else **Secondary** |
| `FLAG_RECOVERY_AUTHORIZED` without `FLAG_PRIMARY_FAILED` | Log `STALE_RECOVERY_AUTH_REJECTED`, clear flag | `CLEAN` | **Secondary** |

---

## 2. Authorization Mechanism & Security Limitations

- Explicit authorization is represented by `FLAG_RECOVERY_AUTHORIZED` (`0x0002`) combined with `FLAG_PRIMARY_FAILED` (`0x0001`) inside the checksummed `ASL_BOOT_STATE` NV variable.
- Restoring `\boot\asl-kernel.elf` alone **cannot** clear `FLAG_PRIMARY_FAILED`.
- Upon successful recovery, **both** flags are cleared in a single `SetVariable` call, consuming the authorization so it cannot be replayed.
- **Security Limitation:** Without UEFI Secure Boot keys (`PK`/`KEK`/`db`), this is **not** a cryptographic root of trust; an entity with write access to UEFI NV variables or the ESP can set `FLAG_RECOVERY_AUTHORIZED` or replace `BOOTX64.efi`.

---

## 3. R1–R11 Test Matrix

| Test | Scenario | Status | Evidence |
|---|---|---|---|
| **R1–R10** | Explicit recovery lifecycle runtime scenarios on OVMF | **NOT TESTED** (`VERIFIED-ON-HOST` build only) | Implementation compiled cleanly (`9,728 bytes`, `5DBE1FDB...A28`); OVMF runtime matrix pending |
| **R11** | Regression S1, S2, S3, S4, S5, S7, S9 | **PASS (previous baseline)** | Verified in `V107_STAGE1_BOOT_SUPERVISOR_OVMF_RUNTIME_VALIDATION.md` and `V107_STAGE1_BOOT_SUPERVISOR_PERSISTENCE_RECOVERY_VALIDATION.md` |

---

## 4. Preservation Audit

- Primary Kernel, Secondary Kernel, baseline ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
- Primary panic-flag wiring (`S6`): **NOT IMPLEMENTED** (separate mission).
