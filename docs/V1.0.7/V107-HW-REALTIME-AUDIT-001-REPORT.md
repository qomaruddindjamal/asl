# ASL Kernel v1.0.7 — Hardware Detection & Live Resource Monitoring Forensic Audit

**Mission ID:** `V107-HW-REALTIME-AUDIT-001`  
**Mode:** READ-ONLY FORENSIC AUDIT (zero source modifications)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Baseline ISO:** `target\asl-core-kernel-v1.0.7-net-n4-test.iso`  
**Date:** 2026-12-29

---

## 1. Executive Summary

| Subsystem | Classification | Runtime Status |
|---|---|---|
| **PCI Bus Enumerator** | `REAL-HARDWARE-DATA` / `VIRTUAL-HARDWARE-DATA` | Reads real PCI Configuration Space via `asl-driver-pci/src/discovery.rs`; checks `Vendor ID == 0xFFFF`, supports multifunction & recursive bridge scan. |
| **RAM Detection** | `VIRTUAL-HARDWARE-DATA` (under QEMU) | Reads Limine memory map via `handover.calculate_installed_memory() / (1024 * 1024)`. Not hardcoded. Does **not** distinguish all memory classes or live allocator usage in the boot banner. |
| **CPU Identification** | `VIRTUAL-HARDWARE-DATA` (under QEMU) | Reads x86 `CPUID` leaves `0x80000002..0x80000004` via `get_x86_cpu_brand()` (`asl-kernel-core/src/lib.rs:520`). |
| **CPU Load (%)** | `STATIC-CONFIGURATION` | **NOT REALTIME.** Computed once from ARINC 653 scheduler partition slot 0 duration ÷ major frame duration (`slots[0].duration_microseconds * 100 / major_frame_duration_us`), which always evaluates to `20%`. |

---

## 2. PCI Bus Enumerator (`asl-driver-pci/src/discovery.rs`)

- **Source trace:** PCI Configuration Space → `scan_multibus_recursive()` (`asl-driver-pci/src/discovery.rs:106`) → `dev in 0..32`, checks `vendor0 == 0xFFFF` (line 135) and per-function `id & 0xFFFF == 0xFFFF` (line 147) → hardware inventory → Shell / boot banner.
- **No static/dummy device list:** Enumerator queries configuration registers dynamically.
- **BAR/capability support:** `asl-driver-pci/src/capabilities.rs` validates BAR memory/IO types and guards against `0xFFFF`/`0x0000`.
- **QEMU q35 baseline result:** 6 devices discovered on Bus 0 (consistent with Phase N.4 boot log `[ASL-CORE] PCI Discovery: Found 6 devices on Bus 0.`).

---

## 3. RAM Detection (`asl-kernel-core/src/lib.rs:2686, 2772`)

- **Source trace:** Limine memory map → `handover.calculate_installed_memory()` → integer division by `1024 * 1024` → boot banner (`4 MB RAM detected` under QEMU `-m 4M`).
- **Classification:** `VIRTUAL-HARDWARE-DATA` (QEMU virtual RAM, not physical host RAM).
- **Limitation:** The boot banner displays a single total MB value. Separate accounting for usable vs. reserved vs. reclaimable vs. kernel/module vs. live allocator-used memory is not shown in real time in the banner (`PARTIAL`).

---

## 4. CPU Identification (`asl-kernel-core/src/lib.rs:520, 2715, 2790`)

- **Source trace:** x86 `CPUID` leaves `0x80000002..0x80000004` → `get_x86_cpu_brand()` → trimmed string (`QEMU Virtual CPU version 2.5+`).
- **Classification:** `VIRTUAL-HARDWARE-DATA` (under QEMU).
- **Fallback:** `"x86_64 Processor"` only if UTF-8 decoding fails (`lib.rs:2722`).

---

## 5. CPU Load (`asl-kernel-core/src/lib.rs:2725-2731, 2806`)

- **Exact code:**
  ```rust
  let major_frame = kernel.scheduler.major_frame_duration_us as u64;
  let cpu_load_pct = if major_frame > 0 && kernel.scheduler.slot_count > 0 {
      (kernel.scheduler.slots[0].duration_microseconds as u64 * 100) / major_frame
  } else {
      0
  };
  ```
- **Classification:** `STATIC-CONFIGURATION` — **NOT** real runtime CPU utilization.
- **Root cause:** No monotonic idle-time vs. busy-time delta accounting (`(Total - Idle) / Total * 100`) is connected to the displayed `CPU Load: 20%` metric.

---

## 6. Findings & Recommended Order of Fixes

1. **CPU Load (HIGH — misleading label):** Either rename the static metric to `Partition Slot: 20%` or implement real monotonic idle/busy delta sampling before labeling it `CPU Load`.
2. **RAM Breakdown (MEDIUM):** Extend `meminfo` / banner only when live allocator accounting (total / usable / reserved / allocated / free) is exposed consistently.
3. **PCI Enumeration (LOW / VERIFIED):** Real configuration-space scan is already in place; document any Bus > 0 traversal limits when multi-bus devices are added.

---

## 7. Preservation Audit

- Zero source files modified.
- Zero ISOs rebuilt or overwritten.
- `C:\asl`: untouched (READ-ONLY).
- `C:\mitranet`: never accessed.
- No Git commit, push, merge, rebase, tag, or release performed.
