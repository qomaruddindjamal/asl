# V107-LIMINE-EFI-MEMMAP-ABSENCE-AND-CR3-WALK-AUDIT-009

**Mission ID:** `V107-LIMINE-EFI-MEMMAP-ABSENCE-AND-CR3-WALK-AUDIT-009`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **READ-ONLY** (0 source modifications; 0 rebuilds; 0 Runtime Services calls; 0 panic tests)

---

## 1. Binary Magic-ID Provenance (`target\iso_root\EFI\BOOT\BOOTX64.EFI`)

Direct byte scan of the actual Limine UEFI binary used by this project:

| Limine Request ID (`id[2]`) | Value | Offset in `BOOTX64.EFI` | Supported |
|---|---|---|---|
| `EFI_SYSTEM_TABLE_REQUEST[2]` | `0x5ceba5163eaaf6d6` | **`0x3792E`** | **YES (`VERIFIED`)** |
| `EFI_MEMMAP_REQUEST[2]` | `0x7df62a431d6872d5` | **`0x38457`** | **YES (`VERIFIED`)** |
| `MEMMAP_REQUEST[2]` | `0x67cf3d9d378a806f` | **`0x392F8`** | **YES (`VERIFIED`)** |

## 2. Root Cause of `EFI_MEMMAP=ABSENT`

- Limine **definitely supports** `LIMINE_EFI_MEMMAP_REQUEST` (magic ID present at offset `0x38457` in `BOOTX64.EFI`).
- Therefore, `EFI_MEMMAP=ABSENT` in `efi_diag_008_serial.log` was **not** caused by lack of Limine support — it indicates the request placement/word `id[3]` check or linker-section ordering in the diagnostic build caused Limine to leave `response = null`.

## 3. Starting Live Values (from `efi_diag_008_serial.log`)

- `CR3 = 0x000000000DD0B000`
- `CR4 = 0x0000000000000020` (`PAE=1`, `LA57=0` → 4-level paging)
- `EFI_SYSTEM_TABLE = 0xFFFF80000F5EC018` (HHDM `0xFFFF8000_0000_0000 + 0x0F5EC018`)

## 4. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Rebuilds / ISO changes / Stage-1 hash sync:** **None**.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
