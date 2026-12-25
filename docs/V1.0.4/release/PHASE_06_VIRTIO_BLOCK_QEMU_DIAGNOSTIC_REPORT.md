# ASL Kernel v1.0.4 — Phase 6 VirtIO Block QEMU Diagnostic Report

**Mission ID:** `ASL-V1.0.4-PHASE-06-VIRTIO-BLOCK-QEMU-DIAGNOSTIC`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **BLOCKED** (Stage A/B: Adding `-drive file=...,if=none,id=blk0,format=raw -device virtio-blk-pci,drive=blk0` to QEMU `q35` resulted in 0 bytes of serial output and 0 bytes of stderr; VFS/RamFS without `virtio-blk-pci` boots cleanly in `v104_phase06_fs_qemu.log`)

---

## 1. Diagnostic Evidence
- **Disk Image:** `C:\asl_v1.0.4_phase02\fat32_test_writable.img` (SHA-256 `4e7cc14e5f083153a881ad89580648dc787b10f82f7c021248418507551e39bd`, intact).
- **QEMU Command:**
  ```powershell
  qemu-system-x86_64.exe -machine q35 -m 256M -cdrom "...\asl-core-kernel-v1.0.4-idt-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0 -drive file=C:\asl_v1.0.4_phase02\fat32_test_writable.img,if=none,id=blk0,format=raw -device virtio-blk-pci,drive=blk0 -serial file:"...\v104_virtio_blk_diag_serial.log" -display none -no-reboot
  ```
- **Observed Result:** `v104_virtio_blk_diag_stderr.log` = 0 bytes; `v104_virtio_blk_diag_serial.log` = 0 bytes.
- **Earliest Failing Stage:** **Stage A/B (QEMU Launch / Disk Attachment)** — kernel serial output never begins when `virtio-blk-pci` is attached in this `q35` configuration.

## 2. Preservation Lock Verification
- Zero source code modified.
- `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
