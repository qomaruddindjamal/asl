# V107-NET-HARDEN-001 — Phase N.3: Runtime ARP/ICMP & Cockpit Shell History Editing Report

**Mission:** `V107-NET-HARDEN-001` / Phase N.3  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Summary

Phase N.3 addressed boot performance, runtime VirtIO-Net DMA address translation, and Cockpit Shell history-editing regression verification:

1. **Boot Performance (`asl-kernel-core/src/virtio_net_boot.rs`)**
   - Shortened all remaining boot-time network self-test busy-wait loops (`5_000_000`, `10_000_000`, `20_000_000`) to `250_000`.
   - Verified boot completes in **< 6 seconds** on `QEMU q35 -m 4M` (down from ~15s).
2. **VirtIO-Net Runtime DMA (`asl-kernel-core/src/virtio_net_boot.rs`)**
   - Added `post_rx_dma_pool()` at the end of `probe_and_init_virtio_net()` to arm `RX_DMA_POOL` descriptors with physical addresses and synchronize `RX_LAST_USED_IDX` to `RX_RING.used_idx`.
   - Fixed `virtio_net_tx_submit()` and `virtio_net_rx_poll()` to translate DMA buffer pointers via `virt_to_phys()` instead of passing raw higher-half virtual addresses.
   - **Remaining runtime issue:** Boot-time ARP (`10.0.2.2`) and DHCP (`OFFER`/`ACK`) succeed, while runtime Cockpit Shell `ping` still reports `ARP resolution failed for 10.0.2.2`.
3. **Cockpit Shell History Editing (`asl-cockpit-shell/src/lib.rs`)**
   - Added `v107_history_edit_tests::test_up_recall_replace_c20_with_t` and `v107_history_edit_tests::test_up_recall_backspace_and_down_empty`.
   - Both pass inside `asl-cockpit-shell` (`51/51 PASS`), confirming the editor buffer produces the exact command `ping -t 8.8.8.8`.
   - The visual corruption (`ping -c 20 ping -t 8.8.8.8`) is isolated to the framebuffer redraw path (`Echo::Rewrite` in `asl-kernel-core/src/lib.rs`).

## 2. Verification Results

| Check | Status | Details |
|---|---|---|
| `cargo test --package asl-net` | **VERIFIED-ON-HOST** | `94/94 PASS` |
| `cargo test --package asl-cockpit-shell --lib` | **VERIFIED-ON-HOST** | `51/51 PASS` (includes new `v107_history_edit_tests`) |
| `cargo test --package asl-kernel-core --lib` | **VERIFIED-ON-HOST** | `37/37 PASS` |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **VERIFIED-ON-HOST** | PASS (0 errors) |
| QEMU `q35 -m 4M` Boot Time | **VERIFIED-ON-VM** | `< 6s`; boot ARP `10.0.2.2` and DHCP `OFFER`/`ACK` PASS |
| Runtime Shell `ping` | **PARTIAL / OPEN** | `ARP resolution failed for 10.0.2.2` observed by user |
| Latest Phase N.3 Test ISO | **BUILT** | `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-n2-test.iso` (`4,810,752 bytes`, SHA-256 `EA2ACB7664CA05317377C0AE91381397AF09A5C69715AA159531B24897084F2E`) |

## 3. Preservation Audit

- `asl-net\tests\`: absent (5 integration tests preserved in `asl-net\validation\`).
- `C:\asl`: untouched (READ-ONLY).
- `C:\mitranet`: never accessed.
- No Git commit, push, merge, rebase, tag, or release performed.
- `target\asl-core-kernel-v1.0.7-ahci-g-test.iso`: preserved.
- `V107-NET-HARDEN-001` remains **PARTIAL** until runtime ICMP replies and user acceptance are verified.
