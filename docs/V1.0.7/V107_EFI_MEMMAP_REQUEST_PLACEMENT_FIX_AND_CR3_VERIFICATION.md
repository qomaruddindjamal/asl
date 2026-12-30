# V107-EFI-MEMMAP-REQUEST-PLACEMENT-FIX-AND-CR3-VERIFICATION-010

**Mission ID:** `V107-EFI-MEMMAP-REQUEST-PLACEMENT-FIX-AND-CR3-VERIFICATION-010`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Isolated Build Output:** `C:\asl-v1.0.7\asl-kernel\target\efi_diag_010_cargo\x86_64-unknown-none\release\asl-kernel`  
**Diagnostic ELF:** **`514,296 bytes`**, SHA-256 `AFE19EA5EB8052F13A1E52EA8D10C2DEC20B890E494E9F5CD6F0D5D03F661966`  
**Serial Log:** [efi_diag_010_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_diag_010_serial.log)  
**Overall Status:** **`PASS (Stage A COMPLETE — VERIFIED-ON-VM)`**

---

## 1. Root Cause & One-Line Fix

- Direct disassembly/byte inspection of `target\iso_root\EFI\BOOT\BOOTX64.EFI` at `0x38457` showed `LIMINE_EFI_MEMMAP_REQUEST` `id[3]` is **`0xA4FCDFB3E57306C8`** (not `0xA4FDC2E69E839382`).
- Backup: `asl-kernel-bin\src\main.rs.bak.20261229_233530`.
- Single constant replaced in [asl-kernel-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-bin/src/main.rs).

---

## 2. Live OVMF `EFI_MEMORY_RUNTIME` Descriptors (`VERIFIED-ON-VM`)

`ver=1`, `desc_size=0x30 (48 bytes)`, `total_bytes=0x1320 (4,896 bytes)`, **`EFI_RUNTIME_DESC_COUNT = 5`**:

| Type | Name | Physical Start | Virtual Start | Pages | Attributes |
|---|---|---|---|---:|---|
| `0x06` | `EfiRuntimeServicesData` | `0x000000000EA41000` | `0x0` | `0x00C1` | `0x800000000000000F` (`EFI_MEMORY_RUNTIME \| WB\|WT\|WC\|UC`) |
| `0x06` | `EfiRuntimeServicesData` | `0x000000000F4ED000` | `0x0` | `0x0100` | `0x800000000000000F` *(contains `ST = 0x0F5EC018`)* |
| `0x05` | `EfiRuntimeServicesCode` | `0x000000000F5ED000` | `0x0` | `0x0100` | `0x800000000000000F` |
| `0x06` | `EfiRuntimeServicesData` | `0x000000000FEF4000` | `0x0` | `0x0084` | `0x800000000000000F` |
| `0x0B` | `EfiMemoryMappedIO` | `0x00000000FFC00000` | `0x0` | `0x0400` | `0x8000000000000001` *(OVMF pflash NVRAM)* |

- `CR3 = 0x000000000DD0A000`, `CR4 = 0x0000000000000020` (`PAE=1`, `LA57=0` → 4-level paging).
- `ST = 0xFFFF80000F5EC018` (HHDM `0xFFFF8000_0000_0000 + 0x0F5EC018`, inside `EfiRuntimeServicesData` `0x0F4ED000..0x0F5ED000`).

---

## 3. Preservation Audit

- Zero `SetVariable`, `ResetSystem`, or `panic()` calls.
- Zero Stage-1 hash sync, zero changes to Secondary Kernel, baseline ISOs, or `C:\asl`.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
