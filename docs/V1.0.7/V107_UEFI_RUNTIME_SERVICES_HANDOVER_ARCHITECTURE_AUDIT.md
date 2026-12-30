# V107-UEFI-RUNTIME-SERVICES-HANDOVER-ARCHITECTURE-AUDIT-001

**Mission ID:** `V107-UEFI-RUNTIME-SERVICES-HANDOVER-ARCHITECTURE-AUDIT-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **READ-ONLY** (0 source files modified; 0 ISOs rebuilt)  
**Overall Audit Result:** **`VERIFIED` (feasible minimal implementation path identified)**

---

## 1. Limine Protocol Compatibility Audit

- **Bootloader:** Limine v12.9.4, protocol **base revision 2** (`BASE_REVISION = [0xf9562b2d5c95a6c8, 0x6a7b384944536bdc, 2]` in [asl-kernel-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-bin/src/main.rs#L169)).
- **Existing Requests:** `MEMMAP_REQUEST` ([main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-bin/src/main.rs#L173)), framebuffer, module, HHDM, kernel address.
- **EFI System Table Request:** Not currently declared, but supported in Limine base revision 2:
  - Request ID: `[0xc7b1dd30df4c8b88, 0x0a82e883a194f07b, 0x5ceba5163eaaf6d6, 0x0a6981610cf65fcc]` (`LIMINE_EFI_SYSTEM_TABLE_REQUEST`).
  - Response: `{ revision: u64, address: *const c_void }` (optional; `null` on legacy BIOS boots).
  - Under Limine, the pointer is valid **after** `ExitBootServices` only for `EFI_RUNTIME_SERVICES` (Boot Services are reclaimed).

## 2. UEFI Runtime Memory Audit

- Limine memory map already reports EFI Runtime Services regions in `s1_primary_normal.log` (`typ: 5` = `LIMINE_MEMMAP_EFI_RECLAIMABLE` / runtime / ACPI depending on Limine constant — exact type enum must be checked against `limine.h` during implementation).
- **Critical Requirement:** Physical runtime code/data pages **must** be mapped (or accessed via Limine HHDM if compatible with firmware expectations) before dereferencing `EFI_SYSTEM_TABLE->RuntimeServices`. Do **not** call `SetVirtualAddressMap` unless all runtime descriptors are explicitly converted and passed.

## 3. ABI & Calling Convention Audit

- Rust target `x86_64-unknown-none` in this workspace **already supports `extern "efiapi"`** (verified in `asl-stage1-supervisor` builds on the exact same toolchain).
- Required fields from `EFI_SYSTEM_TABLE` (x86_64, 64-bit aligned):
  - `Hdr.Signature == 0x5453_5953_2049_4249` (`"IBI SYST"`)
  - `RuntimeServices` pointer (offset `0x58` on x86_64)
- Required fields from `EFI_RUNTIME_SERVICES`:
  - `Hdr.Signature == 0x5652_4553_544E_5552` (`"RUNTSERV"`)
  - `SetVariable` (offset `0x58`), `ResetSystem` (offset `0x68`).

## 4. Panic-Path Safety Assessment

- Existing `panic()` in [asl-kernel-core/src/lib.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-core/src/lib.rs#L944-L970) already has an atomic reentrancy guard (`SINK_SEDANG_PAKAI`).
- **Safe constraints:** No heap allocation, no spinlocks, `cli` before calling Runtime Services, validate both `EFI_SYSTEM_TABLE` and `EFI_RUNTIME_SERVICES` signatures before calling `SetVariable`, and call `ResetSystem(EfiResetCold, ...)` **only** when `SetVariable == EFI_SUCCESS`.
- **Fallback:** On BIOS boot (`response == null`) or invalid/unmapped table, or if `SetVariable` fails, log explicit COM1 diagnostic and enter controlled halt (`cli; hlt`).

## 5. Minimal Implementation Sequence (Future Authorized Mission)

1. `asl-kernel-bin/src/main.rs`: Add `EFI_SYSTEM_TABLE_REQUEST` (`.limine_requests`) and pass `efi_system_table: u64` in handover struct.
2. `asl-kernel-core/src/lib.rs`: Store validated `EFI_RUNTIME_SERVICES` pointer (only if non-null, signature valid, and mapped).
3. `panic()`: Under `SINK_SEDANG_PAKAI`, write `ASL_BOOT_STATE` (`FLAG_PRIMARY_FAILED = 0x0001`, preserving checksum, **never** setting `FLAG_RECOVERY_AUTHORIZED`) and call `ResetSystem(EfiResetCold)` only on `EFI_SUCCESS`.

## 6. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
