# V107-CPU-LOAD-REALTIME-001 — Real CPU Load Realtime Implementation Report

**Mission ID:** `V107-CPU-LOAD-REALTIME-001`  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Implementation Summary

- **Backup:** `asl-kernel-core\src\lib.rs.bak.20261229_204409`
- **Modified:** `asl-kernel-core\src\lib.rs`
  - Added `CpuLoadSampler` (monotonic delta accounting: `CPU Load (%) = (ΔTotal - ΔIdle) / ΔTotal × 100`, `u128` overflow-safe math, zero-interval guard, first-sample returns `None` → `UNAVAILABLE`).
  - Added `read_monotonic_tsc()` (`rdtsc` on `x86_64`).
  - Added `v107_cpu_load_tests` (3 unit tests covering initialization, idle/busy/mixed transitions, zero-interval & clamping).
  - Updated `ShellCommand::CpuInfo` to display separately:
    ```text
    CPU
    Model:          <brand>
    CPU Load:       <XX% | UNAVAILABLE>
    Partition Slot: <XX%>
    ```
- **Known limitation:** `CPU_LOAD_SAMPLER.record_idle()` is not yet wired to a true interrupt-driven `hlt` idle loop in the main shell loop, so live `cpuinfo` reads `UNAVAILABLE` on the first sample and `100%` (polling loop busy time) on subsequent samples. Single-core (BSP) only.

---

## 2. Verification Results

| Check | Result |
|---|---|
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| `cargo test --package asl-kernel-core --lib` | **40/40 PASS** (includes 3 new `v107_cpu_load_tests`) |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** |

---

## 3. ISO Artifact

- **New ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-cpu-load-realtime-test.iso`
- **Size:** `4,818,944 bytes`
- **SHA-256:** `5747AD9C35251A0284047E1F5613B2681D7B7D4E12375F575E75E6F8A5B76A7E`
- **Preserved previous ISOs:** `ram-monitor-test.iso`, `hw-impl-test.iso`, `net-n4-test.iso`, `net-n2-test.iso`, `ahci-g-test.iso`.

---

## 4. User Acceptance Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 4M -vga std -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-cpu-load-realtime-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Run `cpuinfo` twice inside Cockpit Shell to observe the first sample (`UNAVAILABLE`) and subsequent sample (`XX%`) alongside `Partition Slot: 20%`.
