# ASL Kernel V1.0.3 — Referensi Teknis & Batasan

## 1. Q1 — ELF64 & Ring 3
- **Lokasi:** `asl-kernel/asl-kernel-core/src/m33_suite.rs`, `elf64.rs`, `asl-hal/src/user_mode.rs`
- **Status:** `QEMU Verified` (Missions 045–048, Mission 065)
- **Deskripsi:** Memuat ELF64 statis, memetakan halaman kode & stack pengguna ter-align 4 KiB, transisi CPL 0 → CPL 3 via `iretq`, dan mengeksekusi `SYS_YIELD`, `SYS_EXIT`, `SYS_WRITE`, `SYS_GETPID`.

## 2. Q2 — NVMe
- **Lokasi:** `asl-kernel/asl-storage/src/nvme.rs`, `asl-kernel/asl-kernel-core/src/gate3d_suite.rs`
- **Status:** `QEMU Verified` (Missions 049–057, Mission 065)
- **Deskripsi:** Penemuan PCI (`0x1B36:0x0010`), BAR0 MMIO, `CC.EN` reset & `CSTS.RDY` polling, `AQA`/`ASQ`/`ACQ`, `Identify Controller` (`0x06`/`0x01`), `Active Namespace List` (`0x02`), `Identify Namespace` (`0x00`), `Create I/O CQ/SQ` (`0x05`/`0x01`), serta 4 KiB Write/Flush/Read/Read-After-Write.

## 3. Q3 — VirtIO-blk & VirtIO-net
- **Lokasi:** `asl-kernel/asl-storage/src/virtio.rs`, `virtio_blk.rs`, `asl-kernel/asl-pmd/src/virtio_net.rs`, `gate3d_suite.rs`
- **Status:** `QEMU Verified` (Missions 059–062, Mission 065)
- **Deskripsi:** Modern VirtIO PCI capability walker (`0x34` → `0x09`), Split Virtqueue (`VirtqDesc` 16B, `VirtqUsedElem` 8B), VirtIO-blk 4 KiB Write/Flush/Read/RAW, serta VirtIO-net MAC/Link/TX dan Inbound RX L2 (`EtherType 0x88B5`) melalui peer socket terisolasi (`127.0.0.1:19400`).

## 4. Batasan yang Diketahui (Known Limitations)
1. **Perangkat Keras Fisik:** `PHYSICAL HARDWARE TESTED: 0 devices`. Seluruh validasi runtime dilakukan pada QEMU virtual devices (`q35`).
2. **Kompatibilitas Universal:** Keberhasilan di QEMU tidak menjamin kompatibilitas pada semua controller NVMe, NIC, atau platform PCI fisik.
3. **Jaringan:** Validasi VirtIO-net terbatas pada Ethernet Layer 2 terisolasi (bukan stack IP/TCP/UDP/DHCP penuh).
4. **Mode Eksekusi:** Driver NVMe dan VirtIO menggunakan bounded polling, bukan interrupt-driven I/O.
5. **Benchmark:** Tidak ada klaim performa atau benchmark produksi.
