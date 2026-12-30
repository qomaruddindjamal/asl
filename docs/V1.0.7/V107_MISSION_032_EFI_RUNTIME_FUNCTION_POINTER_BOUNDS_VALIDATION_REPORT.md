# V107-MISSION-032-EFI-RUNTIME-FUNCTION-POINTER-BOUNDS-VALIDATION-REPORT

**Mission ID:** `V107-MISSION-032-EFI-RUNTIME-FUNCTION-POINTER-BOUNDS-VALIDATION-REPORT`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Isolated Build Output:** `C:\asl-v1.0.7\asl-kernel\target\efi_m032_cargo\x86_64-unknown-none\release\asl-kernel`  
**Built ELF:** **`527,184 bytes`**, SHA-256 `56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC`  
**Final Decision:** **`READY FOR SEPARATELY AUTHORIZED RUNTIME VALIDATION`**

---

## 1. Mission 031 Findings Addressed

1. **Explicit `EfiRuntimeServicesCode` Bounds Validation (`[rt_code_start, rt_code_end)`):**
   - Added `set_efi_runtime_code_range(start: u64, end_excl: u64)` in [asl-kernel-core/src/lib.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-core/src/lib.rs).
   - Populated in [asl-kernel-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-bin/src/main.rs) inside `init_efi_runtime_identity_mapping()` when `typ == 5 && pages > 0`, using `pages.checked_mul(4096)` and `pstart.checked_add(bytes)`.
   - Checked in `try_persist_primary_failed_and_reset()` before transmuting or calling `set_var_ptr` or `reset_ptr`:
     - Rejects missing/empty range (`rt_code_start == 0 || rt_code_end <= rt_code_start`).
     - Rejects `set_var_ptr < rt_code_start || set_var_ptr >= rt_code_end`.
     - Rejects `reset_ptr < rt_code_start || reset_ptr >= rt_code_end`.
     - Retains null and alignment (`& 0x1`) checks and fail-closed `return` without calling `ResetSystem`.
2. **Dead Code Cleanup:**
   - Removed the unused `to_hhdm` closure flagged by Mission 031 in `try_persist_primary_failed_and_reset()`.

---

## 2. Modified Files, Backups & SHA-256

| File | Backup | Before SHA-256 | After SHA-256 |
|---|---|---|---|
| `asl-kernel-bin/src/main.rs` | `asl-kernel-bin\src\main.rs.bak.20261230_101640` | `9702ABBB09A1446CB56B17E9DE95739529DB29F1F2388026DA163B86678641B0` | `FC8CC8128DC19BEE092BA055D096614A2377DA171B35CAF5DC855ED883DA6F74` |
| `asl-kernel-core/src/lib.rs` | `asl-kernel-core\src\lib.rs.bak.20261230_101640` | `0DB2B934E96F8FD3D8D6410AE507FA92AE445A18EB57BDE98AF9398769163BFB` | `FE8040A7CBFAD626B4C2F73C14E406924D9D7B778F84A53C47C84D5EF4DCAB76` |

---

## 3. Build & Validation Matrix

| Check | Status | Evidence |
|---|---|---|
| Isolated release build (`x86_64-unknown-none`) | **PASS — VERIFIED ON HOST** | `10.46s`, `527,184 bytes`, SHA-256 `56312415...D8EC` |
| `EfiRuntimeServicesCode` bounds check (`[start, end_excl)`) | **PASS — VERIFIED FROM SOURCE** | `set_efi_runtime_code_range` + checked arithmetic in `main.rs` and `lib.rs` |
| Unused `to_hhdm` closure removed | **PASS — VERIFIED FROM SOURCE** | Removed from `try_persist_primary_failed_and_reset()` |
| Fail-closed ordering (`SetVariable` → `EFI_SUCCESS` → `ResetSystem`) | **PASS — VERIFIED FROM SOURCE** | Unchanged control flow in `lib.rs` |
| Live runtime validation (end-to-end crash-to-Secondary) | **NOT TESTED** | Awaits separate authorization & Stage-1 hash sync |

---

## 4. Preservation Audit

- Mission 030 Primary ELF (`target\efi_m030_prod_cargo`), Stage-1 `BOOTX64.efi`, `EXPECTED_PRIMARY_SHA256`, Secondary ELF, baseline ISOs, and original OVMF VARS: **UNMODIFIED**.
- Canonical `C:\asl`: **UNTOUCHED (READ-ONLY)**.
- Forbidden retired workspace (`C:\mitranet`): **NOT ACCESSED**.
- Git operations: **NONE**.

**STOP — AWAITING EXPLICIT USER REVIEW AND AUTHORIZATION.**
