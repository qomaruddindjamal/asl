# V107-CPU-LOAD-VALIDATION-001 — CPU Load Validation Report

**Mission ID:** `V107-CPU-LOAD-VALIDATION-001`  
**Mode:** Validation (no source changes)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**ISO Reused:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-cpu-load-idle-integration-test.iso`  
**ISO Size:** `4,818,944 bytes`  
**ISO SHA-256:** `F7EDF529313A892CBB48B9217A4575369C5CBA4143C1CBA94C8B99C876C84472`  
**Date:** 2026-12-29

---

## 1. QEMU Visual Runtime Evidence (`q35`, 4 MB RAM, `-vga std`)

| Sample | Observed `CPU Load` | Observed `Partition Slot` | Notes |
|---|---|---|---|
| 1 | `UNAVAILABLE` | `20%` | First sample initializes `CpuLoadSampler` baseline timestamp (`rdtsc`). |
| 2 | `73%` | `20%` | Idle polling shell loop (`~27%` in `pause`, `~73%` polling PS/2, COM1, RTC). |
| 3 | `74%` | `20%` | Repeated sampling. |
| 4 | `74%` | `20%` | Repeated sampling. |
| 5 | `74%` | `20%` | Repeated sampling. |
| 6 | `73%` | `20%` | Repeated sampling. |
| 7 | `74%` | `20%` | Repeated sampling; shell remained responsive throughout. |

---

## 2. Regression Test Results

| Command | Result |
|---|---|
| `cargo test --package asl-kernel-core --lib` | **40/40 PASS** |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **PASS** (0 errors) |
| `cargo test --package asl-cockpit-shell --lib` | **51/51 PASS** |
| `cargo test --package asl-memory` | **18/18 PASS** |
| `cargo test --package asl-net` | **94/94 PASS** |
| `cargo test --package asl-driver-pci` | **15/15 PASS** |

---

## 3. Accuracy & Limitations

- `CPU Load` is genuinely derived from monotonic `rdtsc` deltas via `CpuLoadSampler` and reacts to `pause` idle accounting.
- Because the Cockpit Shell still uses a polling loop (not an interrupt-driven `hlt` idle loop), idle `CPU Load` settles around **73–74%** rather than near `0%`.
- `Partition Slot: 20%` remains strictly separated as the static ARINC 653 scheduler configuration ratio.
- Single-core (BSP) accounting only.

---

## 4. Preservation Audit

- Zero source modifications in this mission.
- No ISO rebuilt or overwritten.
- `C:\asl`: untouched (READ-ONLY).
- `C:\mitranet`: never accessed.
- No Git commit, push, merge, rebase, tag, or release performed.
