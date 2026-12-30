# V107-EFI-PAT-CACHE-ALIAS-PAGETABLE-PREFLIGHT-017

**Mission ID:** `V107-EFI-PAT-CACHE-ALIAS-PAGETABLE-PREFLIGHT-017`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY** (0 source modifications; 0 rebuilds; 0 Runtime Services calls; 0 firmware writes)  
**Final Readiness Decision:** **`B. READY WITH CONDITIONS`**

---

## 1. `IA32_PAT` (MSR `0x277`) Findings

- **Source Search:** No code in `asl-hal`, `asl-kernel-core`, or `asl-kernel-bin` writes or reads `IA32_PAT` (`0x277`).
- **Live Runtime Value:** **`NOT RECORDED`** in existing serial logs (cannot be read without an authorized diagnostic build).
- **Architectural Reset Default (x86_64):** `0x00070406_00070406` (`PA0=WB`, `PA1=WT`, `PA2=UC-`, `PA3=UC`, `PA4=WB`, `PA5=WT`, `PA6=UC-`, `PA7=UC`).

## 2. Existing HHDM Mapping Flags (from `efi_diag_011_serial.log`)

| Target | VA | PA | Page | Flags (`FL`) | `PAT / PCD / PWT` |
|---|---|---|---|---|---|
| `ST` | `0xFFFF80000F5EC018` | `0x0F5EC018` | 2 MiB | `0x0F400083` | `0 / 0 / 0` (idx 0) |
| `RS` | `0xFFFF80000F5ECB98` | `0x0F5ECB98` | 2 MiB | `0x0F4000A3` | `0 / 0 / 0` (idx 0) |
| `SetVariable` | `0xFFFF80000F6C8F74` | `0x0F6C8F74` | 2 MiB | `0x0F600083` | `0 / 0 / 0` (idx 0) |
| `ResetSystem` | `0xFFFF80000F6D3522` | `0x0F6D3522` | 2 MiB | `0x0F600083` | `0 / 0 / 0` (idx 0) |

- For 2 MiB pages, `PAT` is bit 12 (`0x1000`), `PCD` is bit 4 (`0x10`), `PWT` is bit 3 (`0x08`). All four entries have `PAT=0, PCD=0, PWT=0` (PAT index `0`).

## 3. Physical Function-Pointer Membership

- `SetVariable` = **`0x0F6C8F74`** ∈ `[0x0F5ED000, 0x0F6ED000)` (`EfiRuntimeServicesCode`) — **VERIFIED**
- `ResetSystem` = **`0x0F6D3522`** ∈ `[0x0F5ED000, 0x0F6ED000)` (`EfiRuntimeServicesCode`) — **VERIFIED**
- Note: `GetVariable` address is read at `RS + 0x48` (not identical to `SetVariable` at `RS + 0x58`).

## 4. Mandatory Conditions for Implementation (`B. READY WITH CONDITIONS`)

1. Map strictly the 5 `EFI_MEMORY_RUNTIME` descriptor ranges with `VA == PA`, `US=0` (supervisor-only).
2. Copy the exact `PAT/PCD/PWT` (`0/0/0`) from the existing HHDM `2M` entries for RAM descriptors #1–#4 (matching alias regardless of PAT MSR contents).
3. Use `PCD=1, PWT=1` (`UC`, PAT index `3`) for MMIO descriptor #5 (`0xFFC00000..0x100000000`).
4. Set `NX=0` for `EfiRuntimeServicesCode` (#3) and `NX=1` for data/MMIO (#1, #2, #4, #5).
5. Run under `cli` (interrupts masked) and flush TLB (`invlpg` / reload `CR3`) before invoking firmware code at its physical address.

## 5. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Rebuilds / ISO changes / firmware writes:** **None**.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
