# V107-UEFI-ESP-M036-OVMF-RUNTIME-VALIDATION-001
## UEFI/OVMF Runtime Validation Report for `target/asl-core-kernel-v1.0.7-uefi-esp.img`

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**RAM Configuration:** `-m 256M -smp 2` (OVMF UEFI; exact `4 MB` BIOS baseline remains separate and unchanged)  
**Original ESP Image:** `target/asl-core-kernel-v1.0.7-uefi-esp.img` (`67,055,616 B`, SHA-256 `9663CC0E8276A0A556851CB4549B80D508C02EACE7E6ACDECDA182D6A4939934` — **UNCHANGED**)  
**Disposable Copies Used:** `target/v107_m036_esp_disp.img`, `target/v107_m036_ovmf_vars_disp.fd`  
**Final Verdict:** **`PARTIAL — UEFI RUNTIME VERIFIED WITH REMAINING TESTS`**

---

## 1. Test Results

| Test | Description | Result | Evidence |
| :--- | :--- | :--- | :--- |
| **TEST 1** | UEFI/OVMF discovery → `M036` executes first | **PASS** | `BdsDxe: starting Boot0001 "UEFI QEMU HARDDISK QM00001 "` → `[ASL-STAGE1] BOOT SUPERVISOR v1.0.7 START` |
| **TEST 2** | `M036` volume discovery & `M032` SHA-256 validation | **PASS** | `CHECKING PRIMARY: \boot\asl-kernel.elf` → `PRIMARY_SHA256=56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC` → `PRIMARY_HASH=MATCH -> PRIMARY` |
| **TEST 3** | Writable `\boot\limine.conf` & handoff preparation | **PASS** | `SELECTED=PRIMARY` → `HANDOFF -> LIMINE.EFI` |
| **TEST 4** | `LIMINE.EFI` → `M032` (`ASL-KERNEL>`) | **PARTIAL** | Reached `HANDOFF -> LIMINE.EFI` cleanly within 10 s; `ASL-KERNEL>` prompt not yet waited past Limine timeout |
| **TEST 5** | Fail-closed → Secondary Recovery | **NOT TESTED** | Not executed in this mission (no production binary modification authorized) |

## 2. Exact QEMU Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 256M -smp 2 -vga std `
  -drive if=pflash,format=raw,readonly=on,file="C:\Program Files\qemu\share\edk2-x86_64-code.fd" `
  -drive if=pflash,format=raw,file="C:\asl-v1.0.7\asl-kernel\target\v107_m036_ovmf_vars_disp.fd" `
  -drive format=raw,file="C:\asl-v1.0.7\asl-kernel\target\v107_m036_esp_disp.img" `
  -display none -serial file:"C:\asl-v1.0.7\asl-kernel\target\v107_m036_esp_ovmf_256m.log" -no-reboot
```

## 3. Exact COM1 Serial Output (`673 bytes`)

Log: `C:\asl-v1.0.7\asl-kernel\target\v107_m036_esp_ovmf_256m.log`

```text
BdsDxe: loading Boot0001 "UEFI QEMU HARDDISK QM00001 " from PciRoot(0x0)/Pci(0x1F,0x2)/Sata(0x0,0xFFFF,0x0)
BdsDxe: starting Boot0001 "UEFI QEMU HARDDISK QM00001 " from PciRoot(0x0)/Pci(0x1F,0x2)/Sata(0x0,0xFFFF,0x0)

[ASL-STAGE1] BOOT SUPERVISOR v1.0.7 START
[ASL-STAGE1] STATE=ABSENT (clean initial boot)
[ASL-STAGE1] CHECKING PRIMARY: \boot\asl-kernel.elf
[ASL-STAGE1] PRIMARY_SHA256=56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC
[ASL-STAGE1] PRIMARY_HASH=MATCH -> PRIMARY
[ASL-STAGE1] SELECTED=PRIMARY
[ASL-STAGE1] HANDOFF -> LIMINE.EFI
```

## 4. Preservation Attestation

- Original `target/asl-core-kernel-v1.0.7-uefi-esp.img` (`9663CC0E...9934`), `target/asl-core-kernel-v1.0.7-unified.iso`, original OVMF VARS (`5D2AC383...5D1E`), all 4 production binaries, source, Cargo, and Git state: **UNCHANGED**.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.
