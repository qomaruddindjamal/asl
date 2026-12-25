# ASL Kernel v1.0.4

**ASL Kernel** adalah kernel sistem operasi bare-metal `#![no_std]` berbahasa Rust untuk arsitektur `x86_64-unknown-none` dengan bootloader Limine.

## Rilis Resmi: Released � ASL Kernel v1.0.4
- **GitHub Release:** [ASL Kernel v1.0.4](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4)
- **Tag:** `v1.0.4` | **Dokumentasi:** [docs/V1.0.4/README.md](docs/V1.0.4/README.md)

## Perbandingan Versi (v1.0.0 – v1.0.3)

| Fitur / Kemampuan | v1.0.0 | v1.0.1 | v1.0.2 | v1.0.3 |
|---|---|---|---|---|
| Status Rilis | Released | Released | Released | **Released — ASL Kernel v1.0.3** |
| Fondasi Kernel (`no_std`, Limine) | Ya | Ya | Ya | Ya |
| ELF64 & Ring 3 (CPL 3, 4 Syscalls) | Tidak | Tidak | Stub / Parsial | **QEMU Verified** |
| NVMe (Admin/IO SQ/CQ, 4 KiB R/W/Flush) | Tidak | Tidak | Tidak | **QEMU Verified** |
| VirtIO-blk (Modern PCI, 4 KiB R/W/Flush) | Tidak | Tidak | Stub | **QEMU Verified** |
| VirtIO-net (MAC, TX, Inbound L2 RX) | Tidak | Tidak | Stub | **QEMU Verified (L2 Terisolasi)** |
| Physical Hardware Tested | 0 devices | 0 devices | 0 devices | **0 devices** |

| Dimensi Verifikasi | Status |
|---|---|
| Focused Unit Tests (`asl-storage` + `asl-pmd`) | **110 passed, 0 failed** (100 `asl-storage` + 10 `asl-pmd`) |
| Workspace Library Tests (`cargo test --workspace --lib`) | **PASS** (exit code 0) |
| Bare-Metal Release Build (`--features test-gate3d`) | **PASS** (0 warnings, 0 errors) |
| Q1 Runtime (ELF64 & Ring 3) | **QEMU Verified** (`M6: Kernel Cold Boot Complete`) |
| Q2 Runtime (NVMe) | **QEMU Verified** (`[Q2-NVME] DATA_INTEGRITY_PASS`) |
| Q3 Runtime (VirtIO-blk & VirtIO-net) | **QEMU Verified** (`[Q3-VIRTIO-BLK] DATA_INTEGRITY_PASS`, `[Q3-VIRTIO-NET-061R] INBOUND_RX_PASS`) |
| **Physical Hardware Tested** | **0 devices** |

## Kemampuan Terverifikasi (V1.0.3)

### Fondasi Kernel
- Arsitektur `#![no_std]` (`x86_64-unknown-none`), integrasi Limine, HHDM (`0xFFFF_8000_0000_0000`), dan `BuddyAllocator`.

### Q1 — ELF64 & Ring 3 (`asl-kernel-core/src/m33_suite.rs`, `elf64.rs`)
- Pemuatan ELF64 statis, pemetaan halaman kode & stack pengguna ter-align 4 KiB, transisi CPL 0 → CPL 3 via `iretq`, serta syscall `SYS_YIELD`, `SYS_EXIT`, `SYS_WRITE`, dan `SYS_GETPID`.

### Q2 — NVMe (`asl-storage/src/nvme.rs`, `gate3d_suite.rs`)
- Penemuan PCI/BAR0, inisialisasi controller (`CAP`, `CC`, `CSTS.RDY`), Admin SQ/CQ (`AQA`, `ASQ`, `ACQ`), `Identify Controller`, `Active Namespace List`, `Identify Namespace`, pembuatan I/O CQ/SQ, serta validasi 4 KiB Write, Flush, Read, dan Read-After-Write byte-per-byte.

### Q3 — VirtIO (`asl-storage/src/virtio.rs`, `virtio_blk.rs`, `asl-pmd/src/virtio_net.rs`, `gate3d_suite.rs`)
- Transport Modern VirtIO PCI (capability list `0x34` → `0x09`: Common, Notify, ISR, Device Config) & Split Virtqueue (`VirtqDesc`, `VirtqAvail`, `VirtqUsed`).
- **VirtIO-blk:** `DRIVER_OK`, kapasitas (`32768 × 512 B = 16 MiB`), 4 KiB Write, Flush, Read, dan Read-After-Write.
- **VirtIO-net:** Penemuan MAC, link status, antrean RX (Queue 0) & TX (Queue 1), transmisi frame L2 (`0x88B5`), dan penerimaan frame inbound dari peer L2 terisolasi (`-netdev socket`).

## Instruksi Build & Pengujian

```powershell
cargo test -p asl-storage --lib
cargo test -p asl-pmd --lib
cargo test --workspace --lib
cargo build --package asl-kernel-bin --target x86_64-unknown-none --release --features test-gate3d
```

> **Catatan `test-gate3d`:** Fitur `test-gate3d` mengaktifkan suite validasi runtime Q1/Q2/Q3 saat boot di QEMU. Keberhasilan build dan pengujian QEMU tidak membuktikan kompatibilitas perangkat keras fisik secara universal (`PHYSICAL HARDWARE TESTED: 0 devices`).

## Dokumentasi V1.0.3
- [Changelog V1.0.2 vs V1.0.3](docs/V1.0.3/ASL_v1.0.2_vs_v1.0.3_CHANGELOG.md)
- [Referensi Teknis & Batasan V1.0.3](docs/V1.0.3/ASL_V1.0.3_TECHNICAL_REFERENCE.md)
- [Draft Release Notes GitHub V1.0.3](docs/V1.0.3/ASL_V1.0.3_GITHUB_RELEASE_NOTES.md)
- [Indeks Dokumentasi V1.0.3](docs/V1.0.3/ASL_V1.0.3_DOCUMENTATION_INDEX.md)

---

## Pengembangan v1.0.4 — Phase 2 (PCI/PCIe & APIC/MSI-X)

**Status:** Dalam Pengembangan (`work/v1.0.4-phase-02-pci`) — Belum Dirilis  
**Laporan Teknis:** [PHASE_02_PCI_INTERRUPT_IMPLEMENTATION_REPORT.md](PHASE_02_PCI_INTERRUPT_IMPLEMENTATION_REPORT.md)

### Perbandingan Kemampuan (v1.0.3 vs v1.0.4 Phase 2)

| Fitur / Kemampuan | v1.0.3 | v1.0.4 (Phase 2) | Klasifikasi Verifikasi |
|---|---|---|---|
| PCI Bus Enumeration (Bus 0..255, BDF) | Dasar | **Diperluas** | **QEMU Verified** (6 devices on Bus 0) + **Unit-Test Verified** |
| PCI BAR Resource Probing & Validation | Parsial | **Lengkap** (Mem32/Mem64/IO, size probe) | **Implemented** + **Unit-Test Verified** |
| PCI Capability List & PCIe Capability Parsing | Tidak | **Lengkap** (loop-bounded, `>= 0x40`) | **Implemented** + **Unit-Test Verified** |
| MSI & MSI-X Capability & Table/PBA Validation | Tidak | **Lengkap** (BAR bounds & vector check) | **Implemented** + **Unit-Test Verified** |
| Local APIC & Timer | Aktif | **Dipertahankan** | **QEMU Verified** + **Unit-Test Verified** |
| IOAPIC Infrastructure (`IOREGSEL`/`IOWIN`, routing, masking) | Tidak | **Lengkap** (mock MMIO + hardware trait) | **Implemented** + **Unit-Test Verified** |
| Interrupt Controller & Vector Allocator (`0x21..=0xFE`) | Tidak | **Lengkap** (allocation-free dispatch) | **Implemented** + **Unit-Test Verified** |
| MSI Message Encoding (`0xFEE0_0000`) | Tidak | **Lengkap** | **Implemented** + **Unit-Test Verified** |
| Intel VT-d DMA Remapping (`QM-01`) | Aktif | **Dipertahankan** | **QEMU Verified** (`marker_found=True`) |
| NVMe & VirtIO Regressions (`asl-storage`) | **100/100 PASS** | **100/100 PASS** | **Unit-Test Verified** |
| Live Hardware MSI/MSI-X IRQ Firing | Tidak | **Planned** | **Planned** / **Physical Hardware NOT TESTED** |
| Physical Hardware Tested | 0 devices | **0 devices** | **Physical Hardware NOT TESTED** |

---

## Pengembangan v1.0.4 — Phase 3 (Full Network Stack)

**Status:** Dalam Pengembangan (`work/v1.0.4-phase-02-pci`) — Belum Dirilis  
**Laporan Teknis:** [PHASE_03_NETWORK_STACK_IMPLEMENTATION_REPORT.md](PHASE_03_NETWORK_STACK_IMPLEMENTATION_REPORT.md)

| Fitur / Kemampuan (`asl-net`) | Status | Klasifikasi Verifikasi |
|---|---|---|
| Network Core & Ethernet II (`PacketBuffer`, `NetDevice`, `MTU=1500`) | **Implemented** | **Unit-Test Verified** |
| ARP & Bounded ARP Cache (`16` entries, TTL expiry) | **Implemented** | **Unit-Test Verified** |
| IPv4 Header, Checksum & Fragment Rejection | **Implemented** | **Unit-Test Verified** |
| ICMP Echo Request/Reply | **Implemented** | **Unit-Test Verified** |
| UDP Datagram & Pseudo-Header Checksum | **Implemented** | **Unit-Test Verified** |
| TCP State Machine & Bounded RX/TX Buffers | **Implemented** | **Unit-Test Verified** |
| DHCP Client State Machine & Lease Renewal | **Implemented** | **Unit-Test Verified** |
| Bounded Socket API (`MAX_SOCKETS = 8`, UDP/TCP) | **Implemented** | **Unit-Test Verified** |
| VirtIO-Net Driver (`VirtioNetDevice`, 16-slot RX/TX) | **Implemented** | **Unit-Test Verified** |
| IPv4 Fragmentation Reassembly | **Unsupported** | Safely rejected (`FragmentationUnsupported`) |
| Live QEMU SLIRP/TAP & Physical NIC | **Planned** | **Physical Hardware NOT TESTED** |

---

## Pengembangan v1.0.4 — Phase 4 (Standardized Driver Framework & Hardware Discovery)

**Status:** **COMPLETE** (Missions 4.1–4.4 Verified; Belum Dirilis)  
**Hardware Compatibility Matrix (HCL):** [PHASE_04_MISSION_4.4_HARDWARE_COMPATIBILITY_MATRIX.md](PHASE_04_MISSION_4.4_HARDWARE_COMPATIBILITY_MATRIX.md)

- **4.1 Hardware Discovery & Inventory:** `HardwareInventory` (`MAX_PCI_DEVICES = 64`), **Unit-Test Verified** + **QEMU Verified** (`[ASL-INV] Device Inventory Count: 6`).
- **4.2 Standardized Driver Framework:** `DriverRegistry` (`MAX_DRIVERS = 16`), `DriverManager`, `ResourceTable` (`MAX_RESOURCE_CLAIMS = 64`), IRQ & DMA integration, **Unit-Test Verified** + **QEMU Verified** (`[ASL-DRV] Device Bound: 00:2.0 -> virtio-net-legacy`).
- **4.3 Framework Validation:** `asl-driver-pci` (`12/12`), `asl-hal` (`34/34`), `asl-net` (`16/16`), `asl-storage` (`100/100`), QEMU `q35` boot **PASS**.
- **4.4 Hardware Compatibility Matrix:** Evidence-based HCL; **Physical Hardware Tested: 0 devices (`NOT TESTED`)**.


---

## Perbandingan Versi (v1.0.3 → v1.0.4)

**Status Rilis v1.0.4:** **Released — ASL Kernel v1.0.4** ([GitHub Release v1.0.4](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4) | Dokumentasi: [docs/V1.0.4/README.md](docs/V1.0.4/README.md))  
(Phases 01–06 **COMPLETE** dalam cakupan QEMU/unit; Phase 07 **PARTIAL** — bare-metal **WAIVED FOR v1.0.4 ONLY / NOT TESTED**, `PRIV-01` / `IST1` runtime bounds **PARTIAL**, COM1 **PAUSED / NOT READY**; Phase 08 Security & Regression **PASS**).

| Area | v1.0.3 | v1.0.4 | Status & Bukti |
|---|---|---|---|
| **A. PCI / PCIe / Interrupts** | Dasar | Modern VirtIO PCI capability discovery, MSI-X interrupt path, device-generated IRQ dispatch & EOI, Used Ring & interrupt validation | **COMPLETE** (QEMU + Unit-Test Verified) |
| **B. Network** | L2 TX/RX terisolasi | Ethernet II, ARP, IPv4, ICMP, UDP, DNS, DHCP (Discover/Offer/Request/ACK), Static IPv4, TCP (handshake, payload echo, close), VirtIO-Net | **COMPLETE** (QEMU + `asl-net` 19/19 PASS) |
| **C. Memory Management** | HHDM & `BuddyAllocator` dasar | MMIO mapping & validation, active CR3/PML4 mapping, buddy allocator & heap, guard pages & `#PF` diagnostics | **COMPLETE** (QEMU + `asl-memory` 18/18 PASS) |
| **D. Process & Scheduler** | Ring 3 Q1 | Kernel-space multitasking, timer preemption, AFDX IPC; *user-mode process isolation: NOT TESTED dalam Phase 5* | **COMPLETE** (`asl-sched` 12/12, `asl-afdx-ipc` 4/4 PASS) |
| **E. Filesystem & Storage** | NVMe & VirtIO-blk 4 KiB | VFS, RamFS, VirtIO-blk I/O, FAT32 mount, enumerasi, create, write, readback *(tanpa klaim durabilitas reboot/power-loss)* | **COMPLETE** (QEMU + `asl-storage` 100/100 PASS) |
| **F. SMP & ACPI** | Tidak ada | MADT/MCFG discovery, QEMU SMP (1/2/4/6 CPU, 8 GiB), concurrent AP execution; *physical hardware: NOT TESTED* | **PARTIAL** (QEMU **PASS**; Bare-metal **WAIVED FOR v1.0.4 ONLY / NOT TESTED**) |
| **G. Security & Reliability** | Dasar | `#UD`/`#GP`/`#PF`/`#DF` handlers (**PASS**), `IST1` source config (**PASS**), `IST1` runtime bounds (**PARTIAL**), `MEM-01` (**LOW**), Regression (**189/189 PASS**) | **PARTIAL** (Security & Regression **PASS**; `PRIV-01` **PARTIAL**) |
| **H. Governance & Compatibility** | 0 physical devices | Bare-metal waiver (**v1.0.4 ONLY**), Physical hardware (**NOT TESTED**), Physical COM1 (**PAUSED / NOT READY**) | **HOLD** (Publikasi menunggu otorisasi rilis terpisah) |
