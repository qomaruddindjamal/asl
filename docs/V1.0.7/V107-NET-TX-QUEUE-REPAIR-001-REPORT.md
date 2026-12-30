# V107-NET-TX-QUEUE-REPAIR-001 — VirtIO TX Queue Repair Report

**Mission ID:** `V107-NET-TX-QUEUE-REPAIR-001`  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Prior Runtime Diagnostic Evidence

```text
[ASL-NET-DIAG] ARP_FAIL tx_avail=11 tx_used=8 tx_ok=3 tx_err=0 rx_used_idx=6 rx_last_used_idx=6 rx_count=0
```

- `tx_avail` advanced by 3 (`8 -> 11`), matching `tx_ok=3`.
- `tx_used` remained at `8` (boot-time value), showing QEMU had not yet consumed the 3 runtime TX descriptors.

---

## 2. Change Summary

- **Backup:** `asl-kernel-core\src\virtio_net_boot.rs.bak.20261229_210442`
- **`asl-kernel-core/src/virtio_net_boot.rs` (`virtio_net_tx_submit`):** Switched `TX_RING.avail_ring[avail_slot]` and `TX_RING.avail_idx` updates from plain writes to `core::ptr::write_volatile` / `read_volatile` with `Ordering::SeqCst` fences around descriptor publication and index increment.
- Diagnostic line (`tx_avail`, `tx_used`, `tx_ok`, `tx_err`, `rx_used_idx`, `rx_last_used_idx`, `rx_count`) retained for verification.

---

## 3. Verification Results

| Check | Result |
|---|---|
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| `cargo test --package asl-kernel-core --lib` | **40/40 PASS** |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

---

## 4. ISO Artifact

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-tx-queue-repair-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `7F04C49881870A33AA067C42026981A3B411CF7A9B13A94F6B04F35CF523F0BF`
- **Preserved previous ISOs:** untouched.

---

## 5. User Acceptance Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 4M -vga std -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-tx-queue-repair-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Test `ping -c 20 10.0.2.2` and `ping -c 20 8.8.8.8`.
