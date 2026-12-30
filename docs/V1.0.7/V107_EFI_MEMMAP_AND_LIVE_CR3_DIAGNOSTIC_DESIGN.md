# V107-EFI-MEMMAP-AND-LIVE-CR3-DIAGNOSTIC-DESIGN-006

**Mission ID:** `V107-EFI-MEMMAP-AND-LIVE-CR3-DIAGNOSTIC-DESIGN-006`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **READ-ONLY** (0 source modifications; 0 rebuilds; 0 Runtime Services calls; 0 panic tests)

---

## 1. Limine `LIMINE_EFI_MEMMAP_REQUEST` Protocol Specification (Base Revision 2)

- **Request ID:** `[0xc7b1dd30df4c8b88, 0x0a82e883a194f07b, 0x7df62a431d6872d5, 0xa4fdc2e69e839382]`
- **Request Struct (`#[repr(C)]`):** `{ id: [u64; 4], revision: u64, response: *const LimineEfiMemmapResponse }`
- **Response Struct (`#[repr(C)]`):**
  - `revision: u64`
  - `memmap: *const c_void`
  - `memmap_size: u64`
  - `desc_size: u64`
  - `desc_version: u64`
- **UEFI `EFI_MEMORY_DESCRIPTOR` Layout (iterate by `desc_size`, NOT `size_of`):**
  - `typ: u32` (offset `0x00`; `5` = `EfiRuntimeServicesCode`, `6` = `EfiRuntimeServicesData`)
  - `_pad: u32` (offset `0x04`)
  - `physical_start: u64` (offset `0x08`)
  - `virtual_start: u64` (offset `0x10`)
  - `number_of_pages: u64` (offset `0x18`)
  - `attribute: u64` (offset `0x20`; `EFI_MEMORY_RUNTIME = 0x8000_0000_0000_0000`)
- **Compatibility:** Fully compatible with `BASE_REVISION = 2` and all existing requests in [asl-kernel-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-bin/src/main.rs#L169-L196). Returns `null` on legacy BIOS.

---

## 2. EFI Pointer Semantics Verification

- **Status:** **`PARTIAL`** — Limine hands over `EFI_SYSTEM_TABLE` without calling `SetVirtualAddressMap`, so pointers are expected to remain physical/identity-mapped on OVMF.
- **Unverified:** Exact PML4/PDPT/PD/PT `P`, `RW`, and `NX` bits for `EFI_SYSTEM_TABLE`, `EFI_RUNTIME_SERVICES`, `SetVariable`, and `ResetSystem` have **not** yet been walked live under OVMF.

---

## 3. Non-Invasive Live CR3 Diagnostic Design

Read-only diagnostic (never calls `SetVariable`, `ResetSystem`, or `panic()`, never modifies page tables or NV vars):
1. Read `CR3` and `CR4` (confirm 4-level vs 5-level paging) and `EFER.NXE`.
2. Read `EFI_SYSTEM_TABLE` pointer from `EFI_SYSTEM_TABLE_REQUEST.response`.
3. Walk `CR3` for:
   - `st_addr` (`EFI_SYSTEM_TABLE`)
   - `rs_addr` (`st_addr + 0x58`)
   - `set_var_ptr` (`rs_addr + 0x58`)
   - `reset_ptr` (`rs_addr + 0x68`)
4. Log `VADDR -> PADDR | P | RW | US | NX` for each address to COM1.
5. Cross-check against `EFI_MEMORY_RUNTIME` descriptors from `LIMINE_EFI_MEMMAP_REQUEST`.

---

## 4. Recommended Minimal Implementation Sequence

- **Stage A:** Add `LIMINE_EFI_MEMMAP_REQUEST` to `asl-kernel-bin/src/main.rs` (read-only logging of `EFI_MEMORY_RUNTIME` descriptors).
- **Stage B:** Add read-only `CR3` page-table walk diagnostic for the four EFI addresses.
- **Stage C:** Map missing runtime code/data pages **only** if Stage B shows an unmapped or NX-blocked page.
- **Stage D:** Verify signatures and permissions live on OVMF (still without calling `SetVariable`).
- **Stage E:** Synchronize `EXPECTED_PRIMARY_SHA256` in backed-up `BOOTX64.efi`.
- **Stage F:** Execute live crash-to-Secondary OVMF test (`panic()` → `SetVariable` → `ResetSystem` → Stage-1 → Secondary Recovery Mode).

---

## 5. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Rebuilds / ISO changes / Stage-1 hash sync:** **None**.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
