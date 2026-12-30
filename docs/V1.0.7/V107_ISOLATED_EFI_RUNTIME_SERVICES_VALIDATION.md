# V107-ISOLATED-EFI-RUNTIME-SERVICES-VALIDATION-014

**Mission ID:** `V107-ISOLATED-EFI-RUNTIME-SERVICES-VALIDATION-014`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Overall Status:** **`BLOCKED / FAILED`** — isolated `GetVariable`/`SetVariable` call through HHDM faulted/hung inside OVMF runtime code before returning (`PRE_GET` never printed). **Original OVMF VARS remained 100% unmodified.**

---

## 1. OVMF Variable Store Isolation Proof

| File | Path | SHA-256 (Before) | SHA-256 (After) | Unchanged |
|---|---|---|---|---|
| **Original OVMF VARS** | `C:\Program Files\qemu\share\edk2-i386-vars.fd` | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` | **YES (`True`)** |
| **Disposable VARS** | `target\efi_val_014_vars.fd` | `5D2AC383...5D1E` | `225997F7A1FAEE11A647E68EFA4DF40B72D77684352CA81CAF158E8B6E17FC9C` | N/A (isolated copy) |

## 2. Test Variable (Isolated from `ASL_BOOT_STATE`)

- Name: `ASL_RT_TEST` (UTF-16)
- GUID: `{A51C0002-2026-4107-B001-000000000140}`
- Attributes: `0x00000007` (`NV | BS | RT`)
- Test ELF: `target\efi_runtime_validation_014_cargo\x86_64-unknown-none\release\asl-kernel` (`530,896 bytes`, SHA-256 `5C8A9BBC679E96AFE5BE3A2AFF0B64211B631FFA128D5E54AF43E3DDA92923E9`)

## 3. T1–T5 Results (`VERIFIED-ON-VM`)

| Test | Description | Status | Evidence |
|---|---|---|---|
| **T1** | Initial `SetVariable` + `GetVariable` | **FAILED / BLOCKED** | Execution stopped inside `get_var()` before `[ASL-RT014] PRE_GET` was printed ([efi_val_014_boot1.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_val_014_boot1.log)) |
| **T2** | Update `SetVariable` | **BLOCKED** | Blocked by T1 |
| **T3** | Persistence across reboot | **BLOCKED** | Blocked by T1 |
| **T4** | Invalid input | **BLOCKED** | Blocked by T1 |
| **T5** | Controlled failure | **NOT TESTED** | Not run after T1 hang |

## 4. Root Cause Identified

OVMF's Runtime Services driver code (`SetVariable`/`GetVariable` at physical `0x0F6C8F74`) uses **internal physical addresses** (e.g. `0x00000000_0FXXXXXX`, `0x00000000_FFC00000` pflash MMIO) because `SetVirtualAddressMap` was not called. Invoking it via HHDM (`0xFFFF8000_0F6C8F74`) without either **low identity mapping** (`VA == PA` for the `EFI_MEMORY_RUNTIME` ranges) or a proper **`SetVirtualAddressMap`** conversion causes an immediate fault/hang inside firmware code.

## 5. Preservation Audit

- Production `asl-kernel-bin/src/main.rs` was **immediately restored** from backup `asl-kernel-bin\src\main.rs.bak.20261229_234415` right after building the isolated test ELF.
- Original OVMF VARS: **UNMODIFIED**.
- `ASL_BOOT_STATE`, Stage-1 `BOOTX64.efi`, Secondary Kernel, baseline ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
