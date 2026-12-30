# `V107-NET-HARDEN-001` — Phase N.1 Report

**Mission ID:** `V107-NET-HARDEN-001` (Phase N.1)  
**Target:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel`  
**Status:** **`PARTIAL`** (`asl-net\tests\` cleanup **`COMPLETE`**, `92/92 PASS`, VirtIO-net TX/RX & ARP **`VERIFIED-ON-VM`**; live Shell `ping` command pending)  
**Date:** 2026-12-29

## 1. Test Directory Cleanup (`COMPLETE`)
- Moved all 5 integration test files from `asl-net\tests\` to **`asl-net\validation\`** (zero content lost):
  - `protocol_peer_integration.rs` (`5,204 B`)
  - `tcp_deterministic_reliability.rs` (`9,732 B`)
  - `virtio_ring_invariants.rs` (`1,748 B`)
  - `virtio_ring_lifecycle.rs` (`6,218 B`)
  - `virtio_tx_queue_safety.rs` (`3,719 B`)
- Registered all 5 `[[test]]` targets in `asl-net\Cargo.toml`.
- Removed empty `asl-net\tests\` directory (`Test-Path asl-net\tests == False`).
- Re-ran `cargo test --package asl-net`: **`92/92 PASS` (`0 failed`)**.

## 2. Live QEMU VirtIO-Net Baseline (`VERIFIED-ON-VM`, `QEMU q35 -m 4M`)
- `00:2.0` (`VID=0x1AF4`) bound to `virtio-net-legacy`
- `RX qsz=256, TX qsz=256`
- `LIVE TX COMPLETE: ARP request sent (len=42)`
- `LIVE RX COMPLETE: ARP reply received from 10.0.2.2 (len=64)`
- `STATIC IPV4 APPLIED (10.0.2.15/24, gw=10.0.2.2, dns=10.0.2.3)`

## 3. Remaining Scope (`NOT IMPLEMENTED` / `AWAITING-USER-ACCEPTANCE`)
- Cockpit Shell `ping <IPv4>` / `-c 20` / `-t` / `CTRL+X` / `CTRL+C`: **`NOT IMPLEMENTED`** (no mock/simulated ping output added).
- HTTPS / TLS: **`NOT IMPLEMENTED`**.
- Physical LAN gateway (`192.168.1.1`) / `8.8.8.8` live user acceptance: **`AWAITING-USER-ACCEPTANCE`**.

## 4. Preservation Lock
- **`C:\asl`:** **READ-ONLY**; **`C:\mitranet`:** not accessed; **Cockpit Shell:** **FROZEN** (`49/49 PASS`); **`V107-RING3-LIVE-001`:** `PARTIAL`; **`V107-STOR-AHCI-001`:** `PASS`; **Git:** no commit/push/tag/release.
