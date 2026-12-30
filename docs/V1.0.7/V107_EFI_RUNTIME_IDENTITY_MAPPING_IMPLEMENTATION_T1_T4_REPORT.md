# V107-EFI-RUNTIME-IDENTITY-MAPPING-IMPLEMENTATION-T1-T4-REPORT (Mission 021)

**Mission ID:** `V107-EFI-RUNTIME-IDENTITY-MAPPING-IMPLEMENTATION-T1-T4-REPORT-021`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Isolated Build Output:** `C:\asl-v1.0.7\asl-kernel\target\efi_idmap_021_cargo\x86_64-unknown-none\release\asl-kernel`  
**Built Test ELF:** **`526,936 bytes`**, SHA-256 `EF80BB7C7411118A9086CDF6BE0E309E4AC7EB91B127AD7D25FF2E75C183B52A`  
**Backup:** `asl-kernel-bin\src\main.rs.bak.20261230_093730` (SHA-256 `5085B04C871575CC7B3FC28988098930C598A46DE7466703D0CE534D10EABCEF`)  
**Final Decision:** **`PARTIAL / BLOCKED`** — scoped physical identity mapping of all 5 `EFI_MEMORY_RUNTIME` descriptors succeeded (`IDMAP_OK pages=0x0000000000000745` = `1,861` 4 KiB pages) and local `CR3` TLB reload completed without fault, but execution stopped between `IDMAP_OK` and `RS_PA=` before T1–T4 could run.

---

## 1. Test Results Matrix (`VERIFIED-ON-VM`)

| Test | Description | Status | Evidence |
|---|---|---|---|
| **Identity Map (5 descriptors)** | Map `193 + 256 + 256 + 132 + 1024 = 1,861` (`0x745`) 4 KiB pages (`VA == PA`, `US=0`) + `CR3` reload | **PASS** | `[ASL-M021] IDMAP_OK pages=0x0000000000000745` in [efi_idmap_021_boot1.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_021_boot1.log) & [efi_idmap_021_boot2.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_021_boot2.log) |
| **T1 — Initial Write & Readback** | `SetVariable` + `GetVariable` (`ASL_RT_TEST`) | **BLOCKED** | Execution stopped between `IDMAP_OK` and `RS_PA=` |
| **T2 — Update** | Update `ASL_RT_TEST` payload | **BLOCKED** | Blocked by T1 |
| **T3 — Persistence Across Reboot** | Reboot with same disposable `efi_val_014_vars.fd` | **BLOCKED** | Blocked by T1 |
| **T4 — Invalid Attributes** | `SetVariable` with `attr=0` | **BLOCKED** | Blocked by T1 |
| **Original OVMF VARS unchanged** | `C:\Program Files\qemu\share\edk2-i386-vars.fd` | **PASS** | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` (before & after — **MATCH**) |

---

## 2. Exact Serial Evidence

- **Boot 1 ([efi_idmap_021_boot1.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_021_boot1.log)):**
  ```text
  [ASL-M021] IDMAP_OK pages=0x0000000000000745
  ```
- **Boot 2 ([efi_idmap_021_boot2.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_021_boot2.log)):**
  ```text
  [ASL-M021] IDMAP_OK pages=0x0000000000000745
  ```

---

## 3. Root-Cause Lead & Next Step

Because `IDMAP_OK` completed and `RS_PA=` did not print, the fault occurred while dereferencing `st_sig = *(st_a as *const u64)`, `rs_pa = *((st_a + 0x58) as *const u64)`, or `rs_sig = *(rs_pa as *const u64)` right after `mov cr3, cr3`. The most likely cause is `diag_alloc_pt_page()` translating `DIAG_PT_POOL` VA using `va.checked_sub(hhdm)` or `ASL_HANDOVER_STORAGE` (which may yield a wrong PA for the newly installed `PML4[0]` tables). Next minimal mission: print `va`/`pa` for each allocated PT page and verify `PML4[0]` with the 4-level walker before reading `rs_sig`.

---

## 4. Preservation Audit

- Production `asl-kernel-bin\src\main.rs` was **immediately restored** from backup `asl-kernel-bin\src\main.rs.bak.20261230_093730` right after building the isolated ELF.
- Original OVMF VARS: **UNMODIFIED** (`5D2AC383...5D1E`).
- Primary baseline ELF, Secondary Kernel, Stage-1 `BOOTX64.efi`, baseline ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
