# PHASE 07: UEFI BOOT CHAIN INVESTIGATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-UEFI-BOOT-CHAIN-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (Read-only investigation complete; Phase 07 overall remains **PARTIAL**, physical hardware validation **NOT TESTED**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Existing BIOS & UEFI Boot Architecture

`asl-kernel/target/iso_root/boot/limine/` contains:
- `limine-bios-cd.bin` (`26,624` bytes) & `limine-bios.sys` (`339,788` bytes, Limine 12.9.4 x86-64 BIOS)
- `limine-uefi-cd.bin` (`3,145,728` bytes, El Torito EFI System Partition image)
- `BOOTX64.EFI` (`385,024` bytes)
- `limine.conf` (`197` bytes, `protocol: limine`, `path: boot():/boot/asl-kernel.elf`, `kaslr: no`)

**Root Cause of Missing `iso_root/EFI/BOOT`:** `xorriso` embeds `limine-uefi-cd.bin` as the El Torito EFI boot image (`-efi-boot boot/limine/limine-uefi-cd.bin`), so `iso_root/EFI/BOOT/` is not created in the staging directory. For USB/disk UEFI removable-media boot, UEFI firmware requires `\EFI\BOOT\BOOTX64.EFI` on a FAT32 partition.

---

## 2. Secure Boot Trust-Chain & COM1 Readiness

- **Secure Boot:** `Confirm-SecureBootUEFI = True` on Acer Veriton N4660G. `BOOTX64.EFI` / `limine-uefi-cd.bin` are unsigned Limine 12.9.4 binaries, so UEFI Secure Boot rejects them.
- **COM1 Debug Readiness:** `asl-kernel-bin/src/main.rs` initializes `SERIAL` (COM1 `0x3F8`) immediately at entry and emits `[ASL-SMP]` diagnostics before jumping to `asl_kernel_core`. Hardware `COM1` (`ACPI\PNP0501\0`) is present and `OK`.

---

## 3. Proposed Implementation Options (Not Executed)

- **Option A (UEFI + Temporary Secure Boot Disable):** Least risky for bare-metal validation; requires user-approved temporary Secure Boot disable in UEFI setup and one-time Boot Menu selection.
- **Option B (Signed Boot Chain / Shim + MOK):** Requires signing `BOOTX64.EFI` or enrolling a MOK/DB certificate in UEFI firmware.
- **Option C (Separate Diagnostic USB/ISO):** Preserves the frozen official `asl-core-kernel-v1.0.4.iso` while testing bare-metal SMP.
- **Recommendation:** **Option C + Option A** (separate disposable diagnostic USB/ISO with `\EFI\BOOT\BOOTX64.EFI` + user-approved temporary Secure Boot disable during bare-metal test).

---

## 4. Preservation Lock Verification

- No source files, configuration files, binaries, ISO images, firmware settings, boot settings, disks, or Git history were modified.
