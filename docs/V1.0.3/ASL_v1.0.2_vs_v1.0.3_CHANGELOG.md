# ASL Kernel — Perbandingan V1.0.2 vs V1.0.3

| Area | Status di V1.0.3 | Keterangan & Asal Misi |
|---|---|---|
| Kernel architecture (`no_std`, Limine) | EXISTING | Dipertahankan dari V1.0.2 |
| Boot & initialization | EXISTING | Dipertahankan dari V1.0.2 |
| Memory management (`BuddyAllocator`, HHDM) | EXISTING | Digunakan oleh Q1/Q2/Q3 tanpa perubahan arsitektur |
| ELF64 loading (`elf64.rs`) | TESTED | Divalidasi di QEMU (Q1 Missions 029–048) |
| Ring 3 execution (`m33_suite.rs`, `iretq`) | IMPROVED / TESTED | Perbaikan alignment 4 KiB & `BuddyAllocator` (Missions 041–048) |
| Syscalls (`SYS_YIELD`, `EXIT`, `WRITE`, `GETPID`) | TESTED | Divalidasi dari CPL 3 di QEMU (Missions 045–048) |
| NVMe driver (`nvme.rs`) | NEW / TESTED | Init, Admin SQ/CQ, Identify, I/O CQ/SQ, 4 KiB R/W/Flush (Missions 049–057) |
| VirtIO PCI transport (`virtio.rs`) | NEW / TESTED | Modern PCI caps + Split Virtqueue (Mission 059) |
| VirtIO-blk (`virtio_blk.rs`) | NEW / TESTED | Capacity, 4 KiB Write/Flush/Read/RAW (Mission 060) |
| VirtIO-net (`virtio_net.rs`) | NEW / TESTED | MAC, Link, TX & Inbound RX L2 via socket peer (Missions 061–061R) |
| DMA handling | TESTED | Identity physical DMA (`DMAR ABSENT` di QEMU `q35`) |
| Testing infrastructure | IMPROVED | 110 focused tests (`asl-storage` 100 + `asl-pmd` 10) + QEMU gate |
| Physical hardware compatibility | NOT VERIFIED | `PHYSICAL HARDWARE TESTED: 0 devices` |
