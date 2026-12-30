# V107-EFI-RUNTIME-SERVICES-PAGE-TABLE-ACCESS-PROOF-005

**Mission ID:** `V107-EFI-RUNTIME-SERVICES-PAGE-TABLE-ACCESS-PROOF-005`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **READ-ONLY** (0 source modifications; 0 rebuilds; 0 Stage-1 hash sync; 0 panic tests)  
**Primary ELF:** `target\x86_64-unknown-none\release\asl-kernel` (`510,120 bytes`, SHA-256 `13B1AC845B2F9B65B8F59C1C8B6DFE17652FADEED7D2E733F8D877FCFDF2ABF0`)  
**Final Safety Decision:** **`BLOCKED` for live panic execution** until a live OVMF CR3 page-table walk proves accessibility of the actual `EFI_SYSTEM_TABLE`, `EFI_RUNTIME_SERVICES`, `SetVariable`, and `ResetSystem` addresses.

---

## 1. Original EFI Runtime Memory Descriptor Availability

- **Limine `MEMMAP_REQUEST` limitation:** `LimineMemmapEntry` exposes only `(base, length, entry_type)`. It does **not** expose the original UEFI `EFI_MEMORY_DESCRIPTOR.Attribute` bitfield (`EFI_MEMORY_RUNTIME`).
- **Generic classifications** (such as `typ: 1` Reserved, `typ: 3` ACPI NVS, `typ: 5` Bootloader Reclaimable seen in `s1_primary_normal.log`) are **not** sufficient to prove which exact pages carry `EFI_MEMORY_RUNTIME`.
- To inspect original EFI runtime attributes directly, a `LIMINE_EFI_MEMMAP_REQUEST` (or pre-`ExitBootServices` capture) would be required.

## 2. Page-Table Accessibility Classification

| Item | Status | Basis |
|---|---|---|
| **EFI System Table access** | **NOT TESTED** | New Primary ELF (`13B1AC84...ABF0`) has not yet been booted under OVMF with a live CR3 walk |
| **Runtime Services table access** | **NOT TESTED** | Same as above |
| **`SetVariable` code access** | **NOT TESTED** | Requires live CR3 walk + NX/P bit inspection on actual `SetVariable` virtual address |
| **`ResetSystem` code access** | **NOT TESTED** | Requires live CR3 walk + NX/P bit inspection on actual `ResetSystem` virtual address |
| **Runtime data access** | **NOT TESTED** | Requires `EFI_MEMORY_DESCRIPTOR` attributes (`LIMINE_EFI_MEMMAP_REQUEST`) |
| **Page-table permission validation** | **NOT TESTED** | No live CR3 walk captured yet |

## 3. Firmware Pointer Semantics

- **Pointer type:** Under Limine base revision 2 without `SetVirtualAddressMap`, `EFI_SYSTEM_TABLE` and `EFI_RUNTIME_SERVICES` pointers remain **physical / identity-mapped** by Limine's initial page tables.
- **`SetVirtualAddressMap`:** Must **not** be called without converting every `EFI_MEMORY_RUNTIME` descriptor.

## 4. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Rebuilds / ISO changes / Stage-1 hash sync:** **None**.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
