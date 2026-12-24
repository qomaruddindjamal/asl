# ASL Kernel v1.0.3

**ASL Kernel v1.0.3** adalah kernel sistem operasi bare-metal `#![no_std]` berbahasa Rust untuk arsitektur `x86_64-unknown-none` dengan bootloader Limine.

## Rilis Resmi: Released — ASL Kernel v1.0.3
- **GitHub Release:** [ASL Kernel v1.0.3](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.3)
- **Tag:** `v1.0.3` (`d8d34dcd80595469c28cf52a6a01630f6636f38e`)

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
