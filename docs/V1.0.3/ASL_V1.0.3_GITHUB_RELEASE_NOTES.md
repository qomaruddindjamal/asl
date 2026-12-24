# ASL Core Kernel V1.0.3 — Draft Release Notes (Belum Dipublikasikan)

## Ringkasan Rilis
ASL Core Kernel V1.0.3 menyelesaikan integrasi terkontrol dan validasi runtime QEMU untuk tiga milestone utama: **Q1 (ELF64 & Ring 3)**, **Q2 (NVMe)**, dan **Q3 (Modern VirtIO-blk & VirtIO-net L2)**.

## Apa yang Baru
- **Q1 (ELF64 & Ring 3):** Perbaikan alignment halaman pengguna 4 KiB dan validasi syscall `SYS_YIELD`, `SYS_EXIT`, `SYS_WRITE`, `SYS_GETPID` dari CPL 3.
- **Q2 (NVMe):** Inisialisasi controller, Admin SQ/CQ, Identify Controller/Namespace, I/O CQ/SQ, serta 4 KiB Write, Flush, Read, dan Read-After-Write.
- **Q3 (VirtIO):** Transport Modern VirtIO PCI, Split Virtqueue, VirtIO-blk 4 KiB Write/Flush/Read/RAW, serta VirtIO-net L2 MAC, Link Status, TX, dan Inbound RX.

## Hasil Pengujian (Pasca-Integrasi)
- `cargo test -p asl-storage --lib`: **100 passed, 0 failed**
- `cargo test -p asl-pmd --lib`: **10 passed, 0 failed**
- `cargo test --workspace --lib`: **PASS** (exit code 0)
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release --features test-gate3d`: **PASS** (0 warnings, 0 errors)
- **QEMU Runtime:** Q1, Q2 NVMe (`DATA_INTEGRITY_PASS`), Q3 VirtIO-blk (`DATA_INTEGRITY_PASS`), dan Q3 VirtIO-net (`INBOUND_RX_PASS`) terverifikasi.

## Batasan
- `PHYSICAL HARDWARE TESTED: 0 devices` (seluruh validasi runtime menggunakan QEMU).
- VirtIO-net divalidasi pada Layer 2 Ethernet terisolasi (belum mencakup stack IP penuh).
