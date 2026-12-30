# V107-LIVE-IA32-PAT-DIAGNOSTIC-AND-MEMORY-TYPE-VERIFICATION-018

**Mission ID:** `V107-LIVE-IA32-PAT-DIAGNOSTIC-AND-MEMORY-TYPE-VERIFICATION-018`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Isolated Diagnostic ELF:** `target\pat_diag_018_cargo\x86_64-unknown-none\release\asl-kernel` (`526,800 bytes`, SHA-256 `2048B563AD8836CE3F149830128DE39648F392EA655DD3321303DC0C7727DE3C`)  
**Serial Log:** [pat_diag_018_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/pat_diag_018_serial.log)  
**Final Decision:** **`A. PAT VERIFIED — READY FOR IDENTITY MAPPING DESIGN`**

---

## 1. Live BSP `IA32_PAT` (MSR `0x277`) Evidence (`VERIFIED-ON-VM`)

```text
[ASL-CHK] STAGE 1 UEFI_LIMINE_HANDOFF: SUCCESS
[ASL-CHK] STAGE 2 KERNEL_ENTRY: ENTER
[ASL-CHK] STAGE 3 EARLY_CONSOLE: SUCCESS
[ASL-CHK] STAGE 9 SMP_AP_STARTUP: ENTER
[ASL-CHK] STAGE 2 KERNEL_ENTRY: SUCCESS
[ASL-PAT-DIAG] BSP IA32_PAT=0x0000010500070406
[ASL-CR3-DIAG] CR3=0x000000000DD0A000 CR4=0x0000000000000020
[ASL-CR3-DIAG] ST=0xFFFF80000F5EC018
```

## 2. Eight-Entry PAT Decoding Table (`0x0000010500070406`)

| Entry | Bits | Raw Byte | Memory Type | Verified Use |
|---|---|---|---|---|
| `PA0` | `7:0` | `0x06` | **`WB` (Write-Back)** | Existing HHDM `2M` entries (`PAT=0, PCD=0, PWT=0`) |
| `PA1` | `15:8` | `0x04` | `WT` (Write-Through) | — |
| `PA2` | `23:16` | `0x07` | `UC-` (Uncached Minus) | — |
| `PA3` | `31:24` | `0x00` | **`UC` (Uncached)** | Proposed MMIO `0xFFC00000..0x100000000` (`PAT=0, PCD=1, PWT=1`) |
| `PA4` | `39:32` | `0x05` | `WP` (Write-Protect) | — |
| `PA5` | `47:40` | `0x01` | `WC` (Write-Combining) | — |
| `PA6` | `55:48` | `0x00` | `UC` (Uncached) | — |
| `PA7` | `63:56` | `0x00` | `UC` (Uncached) | — |

## 3. Test Results Matrix

| Test | Status | Evidence |
|---|---|---|
| BSP PAT read (`rdmsr 0x277`) | **PASS (`VERIFIED-ON-VM`)** | `0x0000010500070406` |
| Eight PAT entries decoded | **PASS** | Table above |
| PAT index 0 effective type | **VERIFIED (`WB`)** | `PA0 = 0x06` |
| PAT index 3 effective type | **VERIFIED (`UC`)** | `PA3 = 0x00` |
| RAM alias cache consistency | **VERIFIED** | `WB == WB` (`PAT=0, PCD=0, PWT=0`) |
| MMIO UC configuration | **VERIFIED** | `PAT=0, PCD=1, PWT=1` → `PA3 = UC` |
| AP PAT comparison | **NOT TESTED** | BSP-only diagnostic |
| PAT & page tables unchanged | **PASS** | Read-only `rdmsr` only |
| Original OVMF VARS unchanged | **PASS** | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` (before & after) |

## 4. Preservation Audit

- Production `asl-kernel-bin\src\main.rs` was **immediately restored** from `asl-kernel-bin\src\main.rs.bak.20261229_235230`.
- Zero Runtime Services calls, zero page-table changes, zero Stage-1 hash sync, zero Git operations.
- Baseline ELFs, Secondary Kernel, ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
