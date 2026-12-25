# PHASE 07: QEMU UEFI BOOT FAILURE INVESTIGATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-QEMU-UEFI-BOOT-FAILURE-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (Exact Stage A QEMU/OVMF failure identified; experimental UEFI diagnostic ISO verified booting cleanly under OVMF `-M q35 -smp 2 -m 512M` with full Limine SMP & concurrent execution PASS; Phase 07 remains **PARTIAL**, physical hardware validation **NOT TESTED**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Failure Stage & Exact Root Cause

- **Failure Stage:** **Stage A — QEMU/OVMF initialization**
- **Root Cause:** PowerShell `Start-Process -ArgumentList` passed `file=C:\Program Files\qemu\share\edk2-x86_64-code.fd` unquoted, causing QEMU to split the path at the space in `Program Files` (`Could not open 'Files\qemu\share\edk2-x86_64-code.fd': The system cannot find the path specified`).
- **Secondary Finding:** `-bios` rejects the 3.65 MiB `edk2-x86_64-code.fd` (`qemu: could not load PC BIOS`); `-drive if=pflash,format=raw,readonly=on,file=...` is required.

---

## 2. Controlled QEMU UEFI Validation (`v104_phase07_uefi_pflash_qemu.log`)

Using a space-free disposable copy `experimental\uefi_diagnostic\ovmf_code.fd` with `-drive if=pflash,format=raw,readonly=on,file=experimental\uefi_diagnostic\ovmf_code.fd -M q35 -smp 2 -m 512M`:
- `[ASL-LAUNCHER] M1: Entered Limine Entry Stub (profile=release) via Assembly Trampoline.`
- `[ASL-SMP] BSP INITIALIZED` -> `[ASL-SMP] BSP ONLINE`
- `[ASL-SMP] MADT CPU COUNT VERIFIED` -> `[ASL-SMP] AP ENUMERATION COMPLETE`
- `[ASL-SMP] AP START REQUESTED` -> `[ASL-SMP] AP ENTRY` -> `[ASL-SMP] AP ONLINE` -> `[ASL-SMP] ALL EXPECTED APS ONLINE`
- `[ASL-SMP] CONCURRENT TEST START` -> `[ASL-SMP] BSP WORKLOAD COMPLETE` -> `[ASL-SMP] AP WORKLOAD COMPLETE`
- `[ASL-SMP] DISTINCT APIC IDS VERIFIED` -> `[ASL-SMP] DISTINCT CPU EXECUTION VERIFIED` -> `[ASL-SMP] CONCURRENT EXECUTION VERIFIED` -> `[ASL-SMP] MULTICORE TEST COMPLETE`

---

## 3. Preservation Lock Verification

- Official ISO (`asl-kernel\target\asl-core-kernel-v1.0.4.iso`), `fat32_test_writable.img`, and `experimental\uefi_diagnostic\asl-core-kernel-v1.0.4-uefi-diag.iso` remain unchanged.
- No physical firmware changes, no physical boot test, no source modifications, and no commits or pushes occurred.
