# V107-NET-VIRTIO-QUEUE-FIX-001 — VirtIO TX/RX Queue Audit & Diagnostic Report

**Mission ID:** `V107-NET-VIRTIO-QUEUE-FIX-001`  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Prior Runtime Evidence

```text
[ASL-NET-DIAG] ARP_FAIL tx_ok=3 tx_err=0 rx_used_idx=5 rx_last_used_idx=5 rx_count=0
```

- All 3 ARP requests returned `Ok(_)` from `virtio_net_tx_submit()`.
- `RX_RING.used_idx` remained at `5` (unchanged from end of boot).

---

## 2. Change Summary

- **Backups:**
  - `asl-kernel-core\src\virtio_net_boot.rs.bak.20261229_210127`
  - `asl-kernel-core\src\lib.rs.bak.20261229_210127`
- **`asl-kernel-core/src/virtio_net_boot.rs`:** Added read-only `pub fn virtio_net_tx_indices() -> (u16, u16)` returning `(TX_RING.avail_idx, TX_RING.used_idx)`.
- **`asl-kernel-core/src/lib.rs`:** Extended the `ARP_FAIL` diagnostic line to include `tx_avail` and `tx_used` so we can distinguish a stalled TX ring from a stalled RX ring with zero guesswork.

---

## 3. Verification Results

| Check | Result |
|---|---|
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| `cargo test --package asl-kernel-core --lib` | **40/40 PASS** |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

---

## 4. ISO Artifact

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-virtio-queue-fix-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `DC7EC5866DA79F7A21C773915C3BDA9D7B2A77F9B583916249D098F8133DC4EA`
- **Preserved previous ISOs:** untouched.

---

## 5. User Acceptance Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 4M -vga std -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-virtio-queue-fix-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Run `ping -c 20 10.0.2.2` and share the `[ASL-NET-DIAG] ARP_FAIL tx_avail=... tx_used=...` line.
