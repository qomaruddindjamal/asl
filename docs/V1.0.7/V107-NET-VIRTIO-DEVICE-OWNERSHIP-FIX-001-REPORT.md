# V107-NET-VIRTIO-DEVICE-OWNERSHIP-FIX-001 — VirtIO Device Ownership Fix Report

**Mission ID:** `V107-NET-VIRTIO-DEVICE-OWNERSHIP-FIX-001`  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Confirmed Root Cause

- `probe_and_init_virtio_net()` initialized the VirtIO-Net device (`00:02.0`, legacy transport), passed boot ARP + DHCP, and armed `RX_DMA_POOL` (`[ASL-NET-RT] RX_POOL_ARMED`).
- Immediately afterward, `virtio_modern_msix::run_modern_virtio_msix_test()` ran unconditionally at `asl-kernel-core/src/lib.rs:3673` on the **same** VirtIO-Net PCI device, reinitializing its queues and taking over device state.
- As a result, runtime `virtio_net_tx_submit()` incremented `tx_avail` (`8 -> 11 -> 14`) while `tx_used` remained frozen at `8`.

---

## 2. Change Summary

- **Backup:** `asl-kernel-core\src\lib.rs.bak.20261229_211208`
- **`asl-kernel-core/src/lib.rs:3673`:** Added a device-ownership guard so `run_modern_virtio_msix_test()` is skipped when `virtio_net_boot::virtio_net_is_ready()` is `true`:
  ```rust
  if !virtio_net_boot::virtio_net_is_ready() {
      virtio_modern_msix::run_modern_virtio_msix_test(...);
  } else {
      early_serial_write_str("[ASL-VIRTIO-PCI] SKIP run_modern_virtio_msix_test: device owned by virtio_net_boot\n");
  }
  ```

---

## 3. Verification Results

| Check | Result |
|---|---|
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| `cargo test --package asl-kernel-core --lib` | **40/40 PASS** |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

---

## 4. ISO Artifact

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-virtio-device-ownership-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `9D388ACE1F96B8A6B960D9B17255D6FB3DE7F5F1E0982D55F94ADC8D472F5B80`
- **Preserved previous ISOs:** untouched.

---

## 5. User Acceptance Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 4M -vga std -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-virtio-device-ownership-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Run `ping -c 20 10.0.2.2` and `ping -c 20 8.8.8.8`.
