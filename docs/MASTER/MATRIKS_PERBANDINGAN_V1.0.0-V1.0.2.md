# MATRIKS PERBANDINGAN v1.0.0 – v1.0.2

| Aspek | v1.0.0 | v1.0.1 | v1.0.2 | Penjelasan Perkembangan |
|---|---|---|---|---|
| **Tanggal & Status Rilis** | 13 Oktober 2026 (Tag `v1.0.0`) | 17 Oktober 2026 (Tag `v1.0.1`) | 24 Oktober 2026 (Tag `v1.0.2`) | Rilis bertahap dari fondasi boot hingga *shell* interaktif. |
| **Arsitektur & Jumlah Crate** | `x86_64`, 17 crate | `x86_64`, 17 crate | `x86_64`, 31 crate (workspace) | Ekspansi struktur crate untuk subsistem driver, shell, dan storage. |
| **Bootloader & Proses Boot** | Limine Rev 2 + sanitasi memory map | Penguatan Limine request pipeline | Penguatan HHDM & Limine | Stabilitas pemetaan memori awal ditingkatkan. |
| **Kernel Core** | `#![no_std]`, idle loop `HLT` | Penambahan telemetri nyata | `KERNEL_VERSION` satu sumber | Konsolidasi identitas dan kestabilan inti kernel. |
| **Manajemen Memori** | *Buddy Allocator* & *heap* | Pengujian RAM rendah hingga 4 MB | Penguatan HHDM | Validasi batas memori rendah dan pemetaan langsung. |
| **Scheduler ARINC 653** | *Spatial Partition Vault* & *Major Frame* | Dipertahankan | Dipertahankan | Fondasi penjadwalan deterministik tetap terjaga. |
| **Framebuffer & Tampilan** | Belum ada | `FbConsole` (VBE/GOP `1024x768x32-bpp`) | Penguatan *framebuffer* | Konsol grafis diperkenalkan di `v1.0.1` dan diperkuat di `v1.0.2`. |
| **Telemetri CPU & RAM** | Belum ada | `CPUID` & `CMOS` aktual (non-dummy) | Dipertahankan | Menggantikan seluruh nilai tiruan dengan pembacaan hardware. |
| **Shell & Perintah** | Belum ada | Belum ada | *Cockpit Shell* (13 perintah, 10 alias, ANSI) | Antarmuka interaktif pengguna hadir di `v1.0.2`. |
| **Storage & RAM Disk** | Belum ada | Belum ada | *RAM disk* volatil 256 KiB + penguatan FAT32 | Dukungan penyimpanan sementara dan sistem berkas dasar. |
| **Keamanan & Mitigasi** | 4 temuan `C.1` terbuka | Mitigasi `DMA-CACHE-01`, `DMA-ADDR-01`, `ALIGN-01`, `ATOMIC-SPARC-01`, `REAL-TELEMETRY-01` | Penguatan isolasi & `F7` PARSIAL | Mitigasi bertahap; `F7` masih berstatus PARSIAL. |
| **Unit Test** | 31 *unit test* | 45 *unit test* | 262 lulus (catatan hosted CI) | Cakupan pengujian meningkat signifikan (metode hitung CI pada `v1.0.2`). |
| **Build & ISO** | ISO hybrid BIOS/UEFI | ISO rilis `v1.0.1` | ISO rilis `v1.0.2` + SHA-256 | Artefak rilis terverifikasi checksum. |
| **Pengujian VM** | VirtualBox (`VERIFIED-ON-VM`) | VirtualBox (`VERIFIED-ON-VM`) | VM/QEMU (`VERIFIED-ON-VM`) | Pengujian virtual berjalan konsisten. |
| **Perangkat Keras Fisik** | `NOT TESTED` | `NOT TESTED` | `VERIFIED-ON-HARDWARE = 0` | Belum ada verifikasi pada mesin fisik. |
| **Keterbatasan Utama** | 4 risiko `C.1` terbuka | Belum uji fisik penuh | `F7` PARSIAL; boot RAM 3 MB gagal | Keterbatasan dicatat jujur tanpa klaim berlebihan. |
