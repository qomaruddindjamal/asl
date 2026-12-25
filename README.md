# ASL Kernel v1.0.4

**ASL Kernel** adalah kernel sistem operasi bare-metal `#![no_std]` berbahasa Rust untuk arsitektur `x86_64-unknown-none` dengan bootloader Limine.

## Rilis Resmi: Released — ASL Kernel v1.0.4
- **GitHub Release:** [ASL Kernel v1.0.4](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4)
- **Tag:** `v1.0.4` | **Dokumentasi:** [docs/V1.0.4/README.md](docs/V1.0.4/README.md)

---

## v1.0.4 Release Summary

- **Phases 01–06:** **COMPLETE** (QEMU/Unit-Test Scope)
  - **Phase 2 (PCI/PCIe & Interrupts):** **COMPLETE** — QEMU/Unit-Test Scope (`asl-hal`: **36/36 PASS**)
  - **Phase 3 (Network Stack):** **COMPLETE** — QEMU/Unit-Test Scope (`asl-net`: **19/19 PASS**)
  - **Phase 4 (Memory Management):** **COMPLETE** — QEMU/Unit-Test Scope (`asl-memory`: **18/18 PASS**)
- **Phase 07 (SMP & Hardware Validation):** **PARTIAL** (QEMU + OVMF **PASS**; Bare-metal validation **WAIVED FOR v1.0.4 ONLY / NOT TESTED**; `PRIV-01` / `IST1` runtime bounds **PARTIAL**; Physical COM1 **PAUSED / NOT READY**)
- **Phase 08 (Security, Regression & Release):** **PASS** (Security Acceptance **PASS**; Regression baseline **189/189 PASS**; `v1.0.4` officially released)
- **Physical Hardware Tested:** **0 devices** (`v1.0.5` belum dirilis)

---

## Perbandingan Versi (v1.0.3 -> v1.0.4)

| Area | v1.0.3 | v1.0.4 | Status & Bukti |
|---|---|---|---|
| **A. PCI / PCIe / Interrupts** | Dasar | Modern VirtIO PCI capability discovery, MSI-X interrupt path, device-generated IRQ dispatch & EOI, Used Ring & interrupt validation | **COMPLETE** (QEMU + `asl-hal` 36/36 PASS; live hardware MSI/MSI-X **NOT TESTED**) |
| **B. Network** | L2 TX/RX terisolasi | Ethernet II, ARP, IPv4, ICMP, UDP, DNS, DHCP, Static IPv4, TCP (handshake, payload echo, close), VirtIO-Net *(IPv4 fragmentation tidak didukung)* | **COMPLETE** (QEMU + `asl-net` 19/19 PASS; physical NIC **NOT TESTED**) |
| **C. Memory Management** | HHDM & `BuddyAllocator` dasar | MMIO mapping & validation, active CR3/PML4 mapping, buddy allocator & heap, guard pages & `#PF` diagnostics | **COMPLETE** (QEMU + `asl-memory` 18/18 PASS) |
| **D. Process & Scheduler** | Ring 3 Q1 | Kernel-space multitasking, timer preemption, AFDX IPC; *user-mode process isolation: NOT TESTED dalam Phase 5* | **COMPLETE** (`asl-sched` 12/12, `asl-afdx-ipc` 4/4 PASS) |
| **E. Filesystem & Storage** | NVMe & VirtIO-blk 4 KiB | VFS, RamFS, VirtIO-blk I/O, FAT32 mount, enumerasi, create, write, readback *(tanpa klaim durabilitas reboot/power-loss)* | **COMPLETE** (QEMU + `asl-storage` 100/100 PASS) |
| **F. SMP & ACPI** | Tidak ada | MADT/MCFG discovery, QEMU SMP (1/2/4/6 CPU, 8 GiB), concurrent AP execution; *physical hardware: NOT TESTED* | **PARTIAL** (QEMU **PASS**; Bare-metal **WAIVED FOR v1.0.4 ONLY / NOT TESTED**) |
| **G. Security & Reliability** | Dasar | `#UD`/`#GP`/`#PF`/`#DF` handlers (**PASS**), `IST1` source config (**PASS**), `PRIV-01`/`IST1` runtime bounds (**PARTIAL**), `MEM-01` (**LOW**), Regression (**189/189 PASS**) | **PARTIAL** (Security & Regression **PASS**; `PRIV-01` **PARTIAL**) |
| **H. Governance & Compatibility** | 0 physical devices | Bare-metal waiver (**v1.0.4 ONLY**), Physical hardware (**NOT TESTED**), Physical COM1 (**PAUSED / NOT READY**) | **Released — ASL Kernel v1.0.4** |

---

## Phase Details (v1.0.4)

- **Phase 2 — PCI/PCIe & Interrupt Infrastructure:** **COMPLETE** (QEMU/Unit-Test Scope). Referensi: [PHASE_02_FINAL_INDEPENDENT_ACCEPTANCE_AUDIT_REPORT.md](docs/V1.0.4/audit/PHASE_02_FINAL_INDEPENDENT_ACCEPTANCE_AUDIT_REPORT.md), [PHASE_02_LIVE_MSIX_COMPLETION_REPORT.md](docs/V1.0.4/phases/PHASE_02_LIVE_MSIX_COMPLETION_REPORT.md). Live hardware MSI/MSI-X tetap **NOT TESTED**.
- **Phase 3 — Full Network Stack:** **COMPLETE** (QEMU/Unit-Test Scope). Referensi: [PHASE_03_FINAL_NETWORK_ACCEPTANCE_AUDIT_REPORT.md](docs/V1.0.4/audit/PHASE_03_FINAL_NETWORK_ACCEPTANCE_AUDIT_REPORT.md), [PHASE_03_TCP_RX_RING_MULTI_SLOT_REMEDIATION_REPORT.md](docs/V1.0.4/phases/PHASE_03_TCP_RX_RING_MULTI_SLOT_REMEDIATION_REPORT.md). Physical NIC tetap **NOT TESTED**; IPv4 fragmentation tidak didukung.
- **Phase 4 — Memory Management:** **COMPLETE** (QEMU/Unit-Test Scope). Referensi: [PHASE_04_ACCEPTANCE_AUDIT_REPORT.md](docs/V1.0.4/audit/PHASE_04_ACCEPTANCE_AUDIT_REPORT.md), [PHASE_04_FINAL_VERIFICATION_REPORT.md](docs/V1.0.4/phases/PHASE_04_FINAL_VERIFICATION_REPORT.md).

---

## Instruksi Build & Pengujian

```powershell
cargo test -p asl-hal -p asl-memory -p asl-net -p asl-storage -p asl-sched -p asl-afdx-ipc
cargo check --workspace --target x86_64-unknown-none
cargo build --package asl-kernel-bin --target x86_64-unknown-none --release
```

> **Catatan:** Keberhasilan build dan pengujian QEMU/unit-test tidak membuktikan kompatibilitas perangkat keras fisik secara universal (`Physical Hardware Tested: 0 devices`).

---

## Historical Release — ASL Kernel v1.0.3

- **GitHub Release:** [ASL Kernel v1.0.3](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.3) | **Tag:** `v1.0.3` (`d8d34dcd80595469c28cf52a6a01630f6636f38e`)

| Fitur / Kemampuan | v1.0.0 | v1.0.1 | v1.0.2 | v1.0.3 |
|---|---|---|---|---|
| Status Rilis | Released | Released | Released | **Released — ASL Kernel v1.0.3** |
| Fondasi Kernel (`no_std`, Limine) | Ya | Ya | Ya | Ya |
| ELF64 & Ring 3 (CPL 3, 4 Syscalls) | Tidak | Tidak | Stub / Parsial | **QEMU Verified** |
| NVMe (Admin/IO SQ/CQ, 4 KiB R/W/Flush) | Tidak | Tidak | Tidak | **QEMU Verified** |
| VirtIO-blk (Modern PCI, 4 KiB R/W/Flush) | Tidak | Tidak | Stub | **QEMU Verified** |
| VirtIO-net (MAC, TX, Inbound L2 RX) | Tidak | Tidak | Stub | **QEMU Verified (L2 Terisolasi)** |
| Physical Hardware Tested | 0 devices | 0 devices | 0 devices | **0 devices** |

- **Q1 (ELF64 & Ring 3):** `M6: Kernel Cold Boot Complete`, `SYS_YIELD`, `SYS_EXIT`, `SYS_WRITE`, `SYS_GETPID` (QEMU Verified).
- **Q2 (NVMe):** Admin/IO SQ/CQ, 4 KiB Write/Flush/Read (`[Q2-NVME] DATA_INTEGRITY_PASS`).
- **Q3 (VirtIO):** Split Virtqueue, VirtIO-blk (`[Q3-VIRTIO-BLK] DATA_INTEGRITY_PASS`), VirtIO-net L2 (`[Q3-VIRTIO-NET-061R] INBOUND_RX_PASS`).
- **Dokumentasi V1.0.3:** [docs/V1.0.3/ASL_v1.0.2_vs_v1.0.3_CHANGELOG.md](docs/V1.0.3/ASL_v1.0.2_vs_v1.0.3_CHANGELOG.md) | [docs/V1.0.3/ASL_V1.0.3_TECHNICAL_REFERENCE.md](docs/V1.0.3/ASL_V1.0.3_TECHNICAL_REFERENCE.md) | [docs/V1.0.3/ASL_V1.0.3_GITHUB_RELEASE_NOTES.md](docs/V1.0.3/ASL_V1.0.3_GITHUB_RELEASE_NOTES.md) | [docs/V1.0.3/ASL_V1.0.3_DOCUMENTATION_INDEX.md](docs/V1.0.3/ASL_V1.0.3_DOCUMENTATION_INDEX.md)
