# ASL Kernel

**ASL Core Kernel** adalah mikrokernel *bare-metal* (eksekusi langsung di atas perangkat keras tanpa sistem operasi host) berbasis Rust `#![no_std]` yang dirancang dengan pendekatan modular **Integrated Modular Avionics (IMA)** dan terinspirasi oleh standar keandalan **DO-178C DAL-A** serta **ARINC 653**.

---

## 1. Ringkasan Proyek & Visi
- **Identitas:** ASL Kernel (`https://github.com/qomaruddindjamal/asl.git`)
- **Visi:** Membangun inti sistem operasi modular yang deterministik, aman secara memori, dan terisolasi antar-partisi untuk beban kerja kritis.
- **Status Saat Ini:**
  - Rilis bertanda (*tagged*): `v1.0.0` (13 Oktober 2026), `v1.0.1` (17 Oktober 2026), `v1.0.2` (24 Oktober 2026).
  - Pengembangan aktif: **V1.0.3 (Dalam Pengembangan / Belum Siap Rilis)** pada branch `feature/v1.0.2-r1`.

## 2. Arsitektur Kernel & Daftar Crate
Workspace Rust (`asl-kernel/Cargo.toml`) terdiri atas **31 crate**, dengan subsistem inti yang aktif pada target `x86_64-unknown-none`:
- `asl-kernel-core`: Inti mikrokernel modular (`serial`, `arch_x86`, `console`, `fault`, `shell_host`, `gate3d_suite`, `m33_suite`, `elf64`, `syscall_abi`, `tests`).
- `asl-kernel-bin`: Biner peluncur *bare-metal* (`test = false`) berbasis Limine.
- `asl-bootloader`: Struktur *handover* bootloader agnostik (`AslBootHandover`).
- `asl-hal`: Abstraksi perangkat keras (`x86_fault`, `apic`, `vtd`, `dma_space`, `user_mode`).
- `asl-memory`: *BuddyAllocator*, *SlabCache*, dan pemetaan *PageTable* (`x86_64`).
- `asl-sched`: Penjadwal deterministik `MajorFrameSchedule` dan fondasi *preemptive* `TaskControlBlock`.
- `asl-storage`: `BlockDevice`, `RamDisk`, `raid` (RAID0/1), `partition` (MBR/GPT baca), `vfs`, `fat32`, `ext4`, serta driver `ata`, `ahci`, `nvme`, `virtio_blk`.
- `asl-cockpit-shell`: Antarmuka baris perintah interaktif (13 perintah kanonik, 10 alias).
- `asl-driver-pci`, `asl-driver-ps2-keyboard`, `asl-afdx-ipc`, `asl-security-vault`, `asl-pmd` (`virtio_net`), `asl-do178c-cert`, `asl-fleet-regression`.
- Crate alokasi V1.0.4–V1.0.9 (`asl-mpu`, `asl-nano`, `asl-tcam`, `asl-olt-carrier`, `asl-gpu-uvm`, `asl-undi-npu`, `asl-legacy-sandbox`, `asl-automotive-asil`, `asl-power10-loongson`, `asl-s390x-mainframe`, dll.) dipertahankan di workspace sesuai jadwal rilisnya.

## 3. Status Fitur & Verifikasi
- **Tersedia & Teruji Unit (`VERIFIED-ON-HOST`):**
  - Boot *cold-boot* Limine `x86_64` + `FbConsole` (`1024x768x32-bpp`) + telemetri `CPUID`/`CMOS`.
  - *Cockpit Shell* & *RAM disk* `256 KiB` + VFS/RAID0/RAID1/FAT32/ext4 di memori.
  - Modularisasi `asl-kernel-core` (`lib.rs` 86 baris), validator `elf64.rs` (5 *unit test*), `syscall_abi.rs` (4 *unit test*), `nvme.rs` (3 *unit test*), `virtio_blk.rs` (2 *unit test*), dan `virtio_net.rs` (1 *unit test*).
  - Total *unit test* lokal: **289 lulus, 0 gagal** (`cargo test --workspace --lib`).
- **Dalam Pengembangan / Belum Terverifikasi Runtime (`PARTIAL` / `NOT VERIFIED`):**
  - Eksekusi live QEMU **Ring 3 (`iretq`)** & **4 syscall** (`Q1`: **PARTIAL** — *cold-boot* PASS, Ring 3 **NOT VERIFIED**).
  - Eksekusi live QEMU **NVMe** (`Q2`: **PARTIAL** — penemuan PCI Bus 0 PASS, inisialisasi kontroler/R-W/Flush **NOT VERIFIED**).
  - Uji live QEMU **VirtIO-blk (`Q3`)** dan **VirtIO-net (`Q4`)** belum diotorisasi (`NOT AUTHORIZED`).
  - Pengujian perangkat keras fisik: **`VERIFIED-ON-HARDWARE = 0`**.

## 4. Sistem Boot, Build & Pengujian
- **Target Utama:** `x86_64-unknown-none` (BIOS/UEFI via Limine, teruji di QEMU `10.2.50` dan VirtualBox).
- **Perintah Build & Uji Lokal:**
  ```powershell
  cd C:\asl\asl-kernel
  cargo test --workspace --lib
  cargo build --package asl-kernel-bin --target x86_64-unknown-none --release
  ```

## 5. Struktur Direktori Utama
- `asl-kernel/` — Workspace Rust (31 crate).
- `docs/` — Pusat dokumentasi resmi (`MASTER/`, `V1.0.0/`–`V2.0/`, `COMPARISON/`, `V1.0.3/EVIDENCE/`).
- `scripts/`, `tools/`, `.github/workflows/` — Skrip build, utilitas audit, dan CI minimal.

## 6. Perbandingan Versi (v1.0.0 – v1.0.3)

| Aspek | V1.0.0 | V1.0.1 | V1.0.2 | V1.0.3 (Pengembangan) |
|---|---|---|---|---|
| **Fokus Pengembangan** | Fondasi kernel *bare-metal* | Telemetri nyata & *Framebuffer* | *Cockpit Shell* & *RAM disk* | Modularisasi, Ring 3 ELF64, NVMe/VirtIO |
| **Arsitektur** | `x86_64`, 17 crate | `x86_64`, 17 crate | `x86_64`, 31 crate | `x86_64`, 31 crate (`lib.rs` 86 baris) |
| **Fitur Utama** | Limine Rev 2, ARINC 653, `HLT` | `FbConsole`, `CPUID`/`CMOS` | 13 perintah shell, `256 KiB` RAM disk | `elf64`, `syscall_abi`, `nvme`, `virtio_blk/net` |
| **Unit Test** | 31 *unit test* | 45 *unit test* | 262 lulus (catatan hosted CI) | 289 lulus (`cargo test --workspace --lib`) |
| **QEMU/VM Verification** | VirtualBox (`PASS`) | VirtualBox 64/4 MB (`PASS`) | VM/QEMU (`PASS`) | Cold-boot `PASS`; Ring 3 & NVMe `PARTIAL` |
| **Hardware Fisik** | `NOT TESTED` | `NOT TESTED` | `VERIFIED-ON-HARDWARE = 0` | `VERIFIED-ON-HARDWARE = 0` |
| **Status Versi** | Rilis (`v1.0.0`) | Rilis (`v1.0.1`) | Rilis (`v1.0.2`) | **Dalam Pengembangan (NO-GO)** |

*(Progresi roadmap selanjutnya: `V1.0.4 → V1.0.5 → V1.0.6 → V1.0.7 → V1.0.8 → V1.0.9 → V2.0`.)*

## 7. Dokumentasi & Referensi
- Indeks lengkap: [`docs/MASTER/DOCUMENTATION_INDEX.md`](docs/MASTER/DOCUMENTATION_INDEX.md)
- Sejarah rilis Bahasa Indonesia: [`docs/MASTER/RIWAYAT_PERKEMBANGAN_RILIS.md`](docs/MASTER/RIWAYAT_PERKEMBANGAN_RILIS.md)
- Roadmap & Status Rilis: [`docs/MASTER/ASL_MASTER_ROADMAP.md`](docs/MASTER/ASL_MASTER_ROADMAP.md), [`docs/MASTER/RELEASE_STATUS_MATRIX.md`](docs/MASTER/RELEASE_STATUS_MATRIX.md)
- Keamanan & Lisensi: [`SECURITY.md`](SECURITY.md), [`LICENSE`](LICENSE)
