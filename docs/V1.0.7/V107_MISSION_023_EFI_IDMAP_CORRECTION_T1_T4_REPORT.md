# V107-MISSION-023-EFI-IDMAP-CORRECTION-T1-T4-REPORT

**Mission ID:** `V107-MISSION-023-EFI-IDMAP-CORRECTION-T1-T4-REPORT`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Isolated Test ELF:** `target\efi_idmap_023_cargo\x86_64-unknown-none\release\asl-kernel` (**`526,936 bytes`**, SHA-256 `B25E7A0C44FD9C70857924F0B69482784C7B1756F5AD86ACA27BBDDD8C1AD140`)  
**Backup:** `asl-kernel-bin\src\main.rs.bak.20261230_094215` (SHA-256 `5085B04C871575CC7B3FC28988098930C598A46DE7466703D0CE534D10EABCEF`)  
**Final Decision:** **`PARTIAL` — Scoped Physical Identity Mapping, `GetVariable`, and `SetVariable` (`T1`, `T2`) ALL `PASS (VERIFIED-ON-VM)`!** (`T4` deleted `ASL_RT_TEST` with `EFI_SUCCESS` per UEFI spec, so `T3` read `EFI_NOT_FOUND` on Boot 2.)

---

## 1. Mission 022 Root-Cause Fix Confirmed

Fixing `diag_alloc_pt_page()` to compute:
```rust
let pa = va.checked_sub(h.kernel_virtual_base)?.checked_add(h.kernel_physical_base)?;
```
immediately resolved the hang after `IDMAP_OK`. The resulting `PML4[0]` entry was:
- `pml4_0 = 0x0000000009AFC003` (valid physical `.bss` page, `P=1, RW=1, US=0`)
- `pt_used = 0x0000000000000009` (9 4 KiB page-table pages allocated out of 32)
- `pages = 0x0000000000000745` (`1,861` 4 KiB pages covering all 5 `EFI_MEMORY_RUNTIME` descriptors)

---

## 2. Live OVMF Serial Evidence (`VERIFIED-ON-VM`)

### Boot 1 ([efi_idmap_023_boot1.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_023_boot1.log))
```text
[ASL-M023] IDMAP_OK pages=0x0000000000000745 pt_used=0x0000000000000009 pml4_0=0x0000000009AFC003
[ASL-M023] RS_PA=0x000000000F5ECB98 GV_PA=0x000000000F6C755D SV_PA=0x000000000F6C8F74
[ASL-M023] PRE_GET rc=0x800000000000000E val=0x0000000000000000
[ASL-M023] T1_WRITE rc=0x0000000000000000 GET rc=0x0000000000000000 val=0x1111222233334444
[ASL-M023] T2_UPDATE rc=0x0000000000000000 GET rc=0x0000000000000000 val=0xAAAABBBBCCCCDDDD
[ASL-M023] T4_INVALID rc=0x0000000000000000
```

### Boot 2 ([efi_idmap_023_boot2.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_023_boot2.log), same `efi_val_014_vars.fd`)
```text
[ASL-M023] IDMAP_OK pages=0x0000000000000745 pt_used=0x0000000000000009 pml4_0=0x0000000009AFC003
[ASL-M023] RS_PA=0x000000000F5ECB98 GV_PA=0x000000000F6C755D SV_PA=0x000000000F6C8F74
[ASL-M023] PRE_GET rc=0x800000000000000E val=0x0000000000000000
```

---

## 3. T1–T4 Test Matrix

| Test | Status | Evidence |
|---|---|---|
| **Identity Map (5 descriptors, 1,861 pages)** | **PASS (`VERIFIED-ON-VM`)** | `IDMAP_OK pages=0x745 pt_used=0x9 pml4_0=0x09AFC003` |
| **T1 — Initial `SetVariable` + `GetVariable`** | **PASS (`VERIFIED-ON-VM`)** | `rc=0x0` (`EFI_SUCCESS`), readback `0x1111222233334444` |
| **T2 — Update `SetVariable` + `GetVariable`** | **PASS (`VERIFIED-ON-VM`)** | `rc=0x0` (`EFI_SUCCESS`), readback `0xAAAABBBBCCCCDDDD` |
| **T3 — Persistence Across Reboot** | **PARTIAL** | Boot 1 ran `T4` (`attr=0`), which per UEFI spec **deletes** the variable (`rc=0x0`), so Boot 2 read `EFI_NOT_FOUND` (`0x800000000000000E`). Re-run without `T4` to confirm Boot 2 readback `0xAAAABBBBCCCCDDDD`. |
| **T4 — `attr=0` Call** | **PASS (UEFI delete semantics)** | Returned `EFI_SUCCESS` (`0x0`) and deleted `ASL_RT_TEST` |
| **Original OVMF VARS unchanged** | **PASS** | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` (before & after) |

---

## 4. Preservation Audit

- Production `asl-kernel-bin\src\main.rs` was **immediately restored** from `asl-kernel-bin\src\main.rs.bak.20261230_094215` right after building the isolated ELF.
- Original OVMF VARS: **UNMODIFIED** (`5D2AC383...5D1E`).
- Disposable `efi_val_014_vars.fd` after Boot 1: `595007867009CD3F527FE3CB8F5F22055CC09BBAF67DD6C7CC5D8E04D62E5446`.
- Primary baseline ELF, Secondary Kernel, Stage-1 `BOOTX64.efi`, baseline ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
