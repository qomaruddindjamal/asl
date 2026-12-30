# V107-NET-PING-ARP-DIAGNOSTIC-001 — ARP Failure Diagnostic Report

**Mission ID:** `V107-NET-PING-ARP-DIAGNOSTIC-001`  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Change Summary (Diagnostic Only — Zero Driver Behavior Changes)

- **Backups:**
  - `asl-kernel-core\src\virtio_net_boot.rs.bak.20261229_205812`
  - `asl-kernel-core\src\lib.rs.bak.20261229_205812`
- **`asl-kernel-core/src/virtio_net_boot.rs`:** Added read-only helper `pub fn virtio_net_rx_indices() -> (u16, u16)` returning `(RX_RING.used_idx, RX_LAST_USED_IDX)`.
- **`asl-kernel-core/src/lib.rs`:** Added local counters `tx_ok`, `tx_err`, and `rx_count` inside `run_shell_ping()`, printing one line only on ARP failure:
  ```text
  [ASL-NET-DIAG] ARP_FAIL tx_ok=<n> tx_err=<n> rx_used_idx=<n> rx_last_used_idx=<n> rx_count=<n>
  ```

---

## 2. Counter Definitions

- `tx_ok`: Count of `virtio_net_tx_submit(&arp_req_frame)` returning `Ok(_)`.
- `tx_err`: Count of `virtio_net_tx_submit(&arp_req_frame)` returning `Err(_)`.
- `rx_used_idx`: Current volatile value of `RX_RING.used_idx`.
- `rx_last_used_idx`: Current value of `RX_LAST_USED_IDX`.
- `rx_count`: Number of times `virtio_net_rx_poll()` returned `Some(len)` during the ARP wait loop.

---

## 3. Verification Results

| Check | Result |
|---|---|
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| `cargo test --package asl-kernel-core --lib` | **40/40 PASS** |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

---

## 4. ISO Artifact

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-ping-arp-diagnostic-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `AC403423C6968EDD9654D92EB29B94C330BA54535E3E8BAC566A74E9D72C400C`
- **Preserved previous ISOs:** untouched.

---

## 5. User Acceptance Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 4M -vga std -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-ping-arp-diagnostic-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Run `ping -c 20 10.0.2.2` and share the `[ASL-NET-DIAG] ARP_FAIL ...` line.
