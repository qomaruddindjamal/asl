# ASL Kernel v1.0.4 — Phase 6 QEMU VirtIO Block Host Launch Isolation Report

**Mission ID:** `ASL-V1.0.4-PHASE-06-QEMU-VIRTIO-BLOCK-HOST-LAUNCH-ISOLATION`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Final Decision:** **COMPLETE** (Root cause isolated: QEMU launches and stays running, but `-device virtio-blk-pci,drive=blk0` on `q35` prevents SeaBIOS/Limine from reaching kernel serial output)

---

## 1. Controlled Launch Matrix (`QEMU emulator version 10.2.50`)
| Case | Configuration | `HasExited` | `SerialBytes` | Result |
| :--- | :--- | :---: | :---: | :--- |
| **A** | Baseline (`-cdrom` + `virtio-net-pci`, no disk) | `False` | `5185` | **PASS** |
| **B** | `-drive file=fat32_test_writable.img,if=none,id=blk0,format=raw` (no `virtio-blk-pci`) | `False` | `5343` | **PASS** |
| **D** | `-drive ... -device virtio-blk-pci,drive=blk0` | `False` | `0` | **HANG BEFORE SERIAL** |

## 2. Root Cause & Minimal Next Remediation
- **Root Cause:** QEMU itself launches and stays running (`HasExited=False`), and `fat32_test_writable.img` is valid (Case B boots cleanly). Attaching `-device virtio-blk-pci,drive=blk0` causes SeaBIOS/Limine to hang or attempt booting from the `virtio-blk-pci` device before reaching `_asl_kernel_entry`.
- **Minimal Next Remediation:** Pass `-boot order=d` (force CD-ROM boot) or `bootindex=1` on `-cdrom` / `disable-legacy=on` on `virtio-blk-pci` in the QEMU launch command.

## 3. Preservation Lock Verification
- Zero source code modified; `fat32_test_writable.img`, `asl-core-kernel-v1.0.4.iso`, `release-preparation/v1.0.4/`, `C:\asl`, and all protected worktrees remain untouched; no commits, pushes, tags, or releases were performed.
