# V107-EFI-RUNTIME-SERVICES-LIVE-PAGE-TABLE-WALK-011

**Mission ID:** `V107-EFI-RUNTIME-SERVICES-LIVE-PAGE-TABLE-WALK-011`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Isolated Build Output:** `C:\asl-v1.0.7\asl-kernel\target\efi_diag_011_cargo\x86_64-unknown-none\release\asl-kernel`  
**Diagnostic ELF:** **`522,704 bytes`**, SHA-256 `9166E479BE1B3DBA3AE1AC9823891050B42561790DCBFDC05E087CB23F0DE6CC`  
**Backup:** `asl-kernel-bin\src\main.rs.bak.20261229_233745` (`E9E0D46A2AC741C8987DB1C78D505ECF8C28F60B36DF4F2210521DDEBFE51B22`)  
**Serial Log:** [efi_diag_011_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_diag_011_serial.log)  
**Overall Status:** **`PASS (Stage B COMPLETE — VERIFIED-ON-VM)`**

---

## 1. Live 4-Level `CR3` Page-Table Walk (`VERIFIED-ON-VM`)

`CR3 = 0x000000000DD0A000`, `CR4 = 0x0000000000000020` (`PAE=1`, `LA57=0` → 4-level paging, HHDM `0xFFFF8000_0000_0000`).

| Target | Virtual Address | Physical Address | Page Size | Flags (`FL`) | `P` / `RW` / `US` / `NX` | EFI Descriptor (from Mission 010) |
|---|---|---|---|---|---|---|
| **`EFI_SYSTEM_TABLE`** | `0xFFFF80000F5EC018` | `0x000000000F5EC018` | **2 MiB** | `0x0F400083` | `1 / 1 / 0 / 0` | `EfiRuntimeServicesData` (`0x0F4ED000..0x0F5ED000`) |
| **`EFI_RUNTIME_SERVICES`** | `0xFFFF80000F5ECB98` | `0x000000000F5ECB98` | **2 MiB** | `0x0F4000A3` | `1 / 1 / 0 / 0` | `EfiRuntimeServicesData` (`0x0F4ED000..0x0F5ED000`) |
| **`SetVariable`** | `0xFFFF80000F6C8F74` | `0x000000000F6C8F74` | **2 MiB** | `0x0F600083` | `1 / 1 / 0 / 0` | `EfiRuntimeServicesCode` (`0x0F5ED000..0x0F6ED000`) |
| **`ResetSystem`** | `0xFFFF80000F6D3522` | `0x000000000F6D3522` | **2 MiB** | `0x0F600083` | `1 / 1 / 0 / 0` | `EfiRuntimeServicesCode` (`0x0F5ED000..0x0F6ED000`) |

## 2. Verified Signatures & Offsets

- `ST_SIG` at `ST + 0x00` = `0x5453595320494249` (**`"IBI SYST"`**)
- `RS` pointer at `ST + 0x58` = `0x000000000F5ECB98` (**physical**, HHDM-accessible)
- `RS_SIG` at `RS + 0x00` = `0x56524553544E5552` (**`"RUNTSERV"`**)
- `SetVariable` at `RS + 0x58` = `0x000000000F6C8F74` (**executable in HHDM, `NX=0`**)
- `ResetSystem` at `RS + 0x68` = `0x000000000F6D3522` (**executable in HHDM, `NX=0`**)

## 3. Critical Pre-Activation Note

All four pointers are **already mapped `P=1, RW=1, US=0, NX=0` as 2 MiB pages in Limine's HHDM** (`0xFFFF8000_0000_0000 + PA`). No additional page-table mapping or `SetVirtualAddressMap` is needed — simply add the HHDM offset (`0xFFFF8000_0000_0000`) to `rs_addr`, `set_var_ptr`, and `reset_ptr` before dereferencing/calling in `try_persist_primary_failed_and_reset()`.

## 4. Preservation Audit

- Zero `SetVariable`, `ResetSystem`, or `panic()` calls.
- Zero page-table modifications, zero Stage-1 hash sync, zero Git operations.
- Baseline ELFs, Secondary Kernel, ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
