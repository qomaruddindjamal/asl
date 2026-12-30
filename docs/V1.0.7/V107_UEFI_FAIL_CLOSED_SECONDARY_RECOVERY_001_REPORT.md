# V107-UEFI-FAIL-CLOSED-SECONDARY-RECOVERY-001
## UEFI `M036` Fail-Closed & Secondary Recovery Runtime Verification Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**RAM Configuration:** `-m 256M -smp 2` (OVMF UEFI; exact `4 MB` BIOS baseline remains separate and unchanged)  
**Source ESP (Unchanged):** `target\v107_esp_hello_module_fix.img` (`998604EF...B8B2`)  
**Final Verdict:** **`PARTIAL — SOME FAIL-CLOSED SCENARIOS VERIFIED`**

---

## 1. Test Results Matrix

| Test | Scenario | Result | Evidence |
| :--- | :--- | :--- | :--- |
| **TEST A** | Primary Hash Mismatch (1-byte flip at offset `1024`) | **PASS** | `PRIMARY_SHA256=2FBF2456...2CA4` → `PRIMARY_HASH=MISMATCH -> SECONDARY` → `SELECTED=SECONDARY` → `VERSION=1.0.7 DUAL_ROLE=TRUE CORE_SERVICES=TRUE`, `IDT (#DE, #GP, #PF)`, `usable_kb=208376`, `MODE=RECOVERY READY` → **`ASL-SEC-RECOVERY>`** |
| **TEST B** | Primary Missing | **NOT TESTED** | `diskpart` drive-letter `W:` was not immediately available during copy modification, so `\boot\asl-kernel.elf` remained unmodified in `v107_fc_b_missing.img` |
| **TEST C** | Primary Corrupt / Invalid ELF | **NOT TESTED** | Same `diskpart` `W:` timing issue; `\boot\asl-kernel.elf` remained unmodified in `v107_fc_c_corrupt.img` |
| **TEST D** | `R7` `SetVariable` Failure | **NOT TESTED** | Requires firmware fault-injection hook outside production-only authorization |

## 2. Verified `TEST A` Serial Output (`v107_fc_A_HASH_MISMATCH.log`)

```text
BdsDxe: loading Boot0001 "UEFI QEMU HARDDISK QM00001 " from PciRoot(0x0)/Pci(0x1F,0x2)/Sata(0x0,0xFFFF,0x0)
BdsDxe: starting Boot0001 "UEFI QEMU HARDDISK QM00001 " from PciRoot(0x0)/Pci(0x1F,0x2)/Sata(0x0,0xFFFF,0x0)

[ASL-STAGE1] BOOT SUPERVISOR v1.0.7 START
[ASL-STAGE1] STATE=ABSENT (clean initial boot)
[ASL-STAGE1] CHECKING PRIMARY: \boot\asl-kernel.elf
[ASL-STAGE1] PRIMARY_SHA256=2FBF24567436337AF861465D366D139C55C7A35545C885CBEA6306164EEB2CA4
[ASL-STAGE1] PRIMARY_HASH=MISMATCH -> SECONDARY
[ASL-STAGE1] SELECTED=SECONDARY (Limine chainload)
[ASL-STAGE1] HANDOFF -> LIMINE.EFI

[ASL-SEC] SECONDARY KERNEL INDEPENDENT BOOT START
[ASL-SEC] VERSION=1.0.7 DUAL_ROLE=TRUE CORE_SERVICES=TRUE
[ASL-SEC] STACK INITIALIZED (64 KB independent stack)
[ASL-SEC] IDT INITIALIZED (#DE, #GP, #PF handlers active)
[ASL-SEC] PMM INITIALIZED (entries=35, usable_kb=208376, regions=8)
[ASL-SEC] MODE=RECOVERY READY (interactive shell active; no controlled halt)
CPU (Secondary)
  Model: QEMU Virtual CPU version 2.5+
  CS:    0x0028
RAM (Secondary)
  Entries:   35
  Total:     13114908 KB
  Usable:    208376 KB
  Reserved:  12906532 KB
  Allocated: 0 KB
  Free:      208376 KB
ASL-SEC-RECOVERY> 
```

## 3. Preservation Attestation

- Original ESP, `v107_esp_hello_module_fix.img`, `unified.iso`, original OVMF VARS, all 4 production binaries (`M032`, `M036`, `Secondary`, `LIMINE.EFI`), source, Cargo, and Git state: **UNCHANGED**.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.
