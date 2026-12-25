# ASL Kernel v1.0.4 — Phase 6 QEMU VirtIO Block CD-ROM Boot Remediation Report

**Mission ID:** `ASL-V1.0.4-PHASE-06-QEMU-VIRTIO-BLOCK-CDROM-BOOT-REMEDIATION`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **COMPLETE** (`-boot order=d` resolves the SeaBIOS/Limine hang; `7` PCI devices discovered on Bus 0 including `[ASL-VIRTIO-BLK] DEVICE DISCOVERED`, `SerialBytes=5221`)

---

## 1. Controlled Boot Result (`C:\asl_v1.0.4_phase02\v104_cdrom_boot_order_d.log`)
- **Command:** `qemu-system-x86_64.exe -machine q35 -m 256M -boot order=d -cdrom "...\asl-core-kernel-v1.0.4-idt-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0 -drive file="C:\asl_v1.0.4_phase02\fat32_test_writable.img",if=none,id=blk0,format=raw -device virtio-blk-pci,drive=blk0 -serial file:"...\v104_cdrom_boot_order_d.log" -display none -no-reboot`
- **Observed Output:** `HasExited=False`, `SerialBytes=5221`, `[ASL-CORE] PCI Discovery: Found 7 devices on Bus 0.`, `[ASL-VIRTIO-BLK] DEVICE DISCOVERED`, `[ASL-VFS]`/`[ASL-RAMFS]` **PASS**.

## 2. Preservation Lock Verification
- Zero kernel source code modified; `fat32_test_writable.img`, `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
