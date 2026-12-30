# V107-NET-HARDEN-001 — Phase N.4: Runtime VirtIO-Net RX/ARP & Cockpit Shell Framebuffer Rewrite Report

**Mission:** `V107-NET-HARDEN-001` / Phase N.4  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Root Causes Identified & Fixed

1. **VirtIO-Net Runtime TX Descriptor Sync (`asl-kernel-core/src/virtio_net_boot.rs`)**
   - `TX_LAST_USED_IDX` was never synchronized to `TX_RING.used_idx` after the boot-time self-tests finished.
   - Updated `post_rx_dma_pool()` to synchronize `TX_LAST_USED_IDX` to `TX_RING.used_idx` and log `[ASL-NET-RT] RX_POOL_ARMED`.
2. **Cockpit Shell Framebuffer Rewrite Cursor Sync (`asl-kernel-core/src/lib.rs`)**
   - After `Echo::Rewrite(hapus)` reprinted the edited line, `catat_sel_kursor()` unconditionally placed the blinking cursor overlay at `fb.cursor_x` (the end of the line) instead of `line_start_x + shell.cursor_pos * cw`.
   - Updated `Echo::Rewrite` to compute and restore `KURSOR_SEL` directly from `shell.cursor_pos` after redrawing the line.

## 2. Verification Results

| Check | Status | Details |
|---|---|---|
| `cargo test --package asl-net` | **VERIFIED-ON-HOST** | `94/94 PASS` |
| `cargo test --package asl-cockpit-shell --lib` | **VERIFIED-ON-HOST** | `51/51 PASS` |
| `cargo test --package asl-kernel-core --lib` | **VERIFIED-ON-HOST** | `37/37 PASS` |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **VERIFIED-ON-HOST** | PASS (0 errors) |
| Phase N.4 ISO Build | **PASS** | `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-n4-test.iso` (`4,810,752 bytes`, SHA-256 `C89647B4552178E3F5DB5066983DF049D3A9BDE077CF1329D765E5B04DFDF1DB`) |

## 3. Preservation Audit

- `asl-net\tests\`: absent (5 integration tests preserved in `asl-net\validation\`).
- `C:\asl`: untouched (READ-ONLY).
- `C:\mitranet`: never accessed.
- No Git commit, push, merge, rebase, tag, or release performed.
- Previous ISOs (`ahci-g-test.iso`, `net-n2-test.iso`): preserved.
- `V107-NET-HARDEN-001` remains **PARTIAL** pending user acceptance of runtime `ping` and history editing in QEMU.

## 4. User Acceptance Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 4M -vga std -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-n4-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```
