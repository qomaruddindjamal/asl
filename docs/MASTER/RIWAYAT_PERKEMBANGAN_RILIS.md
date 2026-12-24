# RIWAYAT PERKEMBANGAN RILIS ASL CORE KERNEL (v1.0.0 – v1.0.2)

Dokumen ini merangkum sejarah perkembangan resmi **ASL Core Kernel** dari rilis awal `v1.0.0` (13 Oktober 2026) hingga `v1.0.2` (24 Oktober 2026) dalam Bahasa Indonesia baku berdasarkan bukti tag Git (`v1.0.0`, `v1.0.1`, `v1.0.2`) dan catatan rilis resmi.

---

## 1. v1.0.0 — 13 Oktober 2026 (Fondasi Kernel Bare-Metal)
- **Tujuan Rilis:** Membangun fondasi *bare-metal* (eksekusi langsung di atas perangkat keras tanpa sistem operasi host) berbasis Rust `#![no_std]`.
- **Fitur Utama:**
  - Protokol boot *Limine Base Protocol Revision 2* dengan adapter *handover* dan sanitasi *memory map*.
  - *Buddy Allocator* (pengelola alokasi memori fisik berbasis blok kelipatan dua) dan *heap* kernel.
  - *ARINC 653 Spatial Partition Vault* dan *Major Frame Scheduler* (penjadwal deterministik berbasis partisi waktu/ruang).
  - *Idle loop* aman menggunakan instruksi `HLT`.
- **Pengujian & Bukti:** 17 crate, 31 *unit test*, ISO hybrid BIOS/UEFI, serta pengujian VM VirtualBox (`VERIFIED-ON-VM`).
- **Keterbatasan:** Empat temuan risiko `C.1` masih terbuka menurut catatan rilis.
- **Dokumen Detail:** [`docs/V1.0.0/RINGKASAN_RILIS.md`](../V1.0.0/RINGKASAN_RILIS.md)

## 2. v1.0.1 — 17 Oktober 2026 (Telemetri Nyata & Tampilan Framebuffer)
- **Tujuan Rilis:** Menghadirkan antarmuka visual *Linear Framebuffer* serta mengganti seluruh data tiruan (*dummy*) dengan telemetri perangkat keras aktual.
- **Perkembangan dari v1.0.0:**
  - *Linear Framebuffer* dan `FbConsole` pada resolusi VBE/GOP `1024x768x32-bpp`.
  - Telemetri CPU (`CPUID`) dan RAM (`CMOS`) aktual.
  - Penguatan *Limine request pipeline* dan pengujian konfigurasi RAM rendah hingga `4 MB`.
  - Mitigasi keamanan: `DMA-CACHE-01`, `DMA-ADDR-01`, `ALIGN-01`, `ATOMIC-SPARC-01`, dan `REAL-TELEMETRY-01`.
- **Pengujian & Bukti:** 17 crate, 45 *unit test*.
- **Keterbatasan:** Status mitigasi mengikuti catatan rilis dan bukti yang tersedia; belum ada pengujian perangkat keras fisik penuh.
- **Dokumen Detail:** [`docs/V1.0.1/RINGKASAN_RILIS.md`](../V1.0.1/RINGKASAN_RILIS.md)

## 3. v1.0.2 — 24 Oktober 2026 (Cockpit Shell, RAM Disk & Hosted CI)
- **Tujuan Rilis:** Menyediakan antarmuka baris perintah interaktif (*Cockpit Shell*), penyimpanan volatil *RAM disk*, serta penguatan *HHDM* (*Higher Half Direct Map*), *framebuffer*, dan *FAT32*.
- **Perkembangan dari v1.0.1:**
  - *Cockpit Shell* dengan **13 perintah kanonik** dan **10 alias**, *registry* perintah satu sumber, serta penyunting baris ANSI dengan riwayat dan pelengkapan otomatis.
  - *RAM disk* volatil `256 KiB`.
  - `KERNEL_VERSION` satu sumber dan empat dokumen panduan pengguna.
- **Pengujian & Bukti:** Hosted CI mencatat **262 pengujian lulus** pada laporan rilis (`VERIFIED-ON-CI`), ISO rilis dengan SHA-256, serta bukti pengujian VM/QEMU (`VERIFIED-ON-VM`).
- **Keterbatasan Wajib:** `F7` masih **PARSIAL**; pengujian perangkat keras fisik berstatus **`VERIFIED-ON-HARDWARE = 0`**; janji boot dengan RAM `3 MB` belum terpenuhi; pengujian VM tidak dapat diklaim sebagai pengujian perangkat keras fisik.
- **Dokumen Detail:** [`docs/V1.0.2/RINGKASAN_RILIS.md`](../V1.0.2/RINGKASAN_RILIS.md)
