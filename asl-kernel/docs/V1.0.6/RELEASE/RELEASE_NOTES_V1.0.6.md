# Catatan Rilis — ASL Kernel v1.0.6

**Status:** Release Candidate (Persiapan Publikasi Fase C — menunggu otorisasi eksplisit Fase D)  
**Tanggal:** 2026-12-29  
**Urutan Rilis Wajib:** `v1.0.3 → v1.0.4 (Published on main) → v1.0.5 (Pending Release) → v1.0.6 (Current)`

---

## Ringkasan Peningkatan Nyata `v1.0.6`
1. **Multi-Bus Recursive PCIe Bridge Discovery (`R&D-1`):** Enumerasi iteratif/rekursif berbatas (`MAX_BUS_DEPTH = 8`) dengan 256-bus cycle guard bitmap dan klasifikasi perangkat modern (`asl-driver-pci`: **15/15 PASS**).
2. **AHCI SATA Controller Discovery & Port Probing (`R&D-2`):** Trait `AhciMmioReader`, `is_ahci_controller`, dan `probe_ports` (`asl-storage`: **104/104 PASS**).
3. **Hardening 6 Celah Jaringan (`R&D-3`):** Penguatan TCP, UDP, ICMP, DHCP, DNS, dan fuzzing deterministik 389 input (`0 panic`) (`asl-net`: **40/40 PASS**).
4. **Integrasi Userland `MitraOS` `ET_EXEC` (`R&D-4`–`R&D-6`, `R&D-11`):** Biner statis `ET_EXEC` (`0x400000`, tanpa `PT_INTERP`), `LimineModuleRequest` live di QEMU (`[ASL-MOD]`, `[ASL-ELF64]`), dan `inspect_et_exec_pt_load` (`asl-kernel-core`: **37/37 PASS**).
5. **Optimasi `.bss` (`R&D-9`, `R&D-10`, `R&D-10B`):** Deduplikasi `P6_RAMFS` → `RAMDISK_FS` (`-256.0 KiB`) dan feature flag `low-ram-3mb` (`TX/RX_DMA_POOL` → 4 slot; total `.bss` **`1,018,376 B` / `994.5 KiB`**, `-352.0 KiB` dari baseline).
6. **Paritas `asl-kernel-core-secondary` (`Fase A/B`):** **14/14 PASS** (`SINKRON`, hook `asl_fault_notifier` + isolasi fisik `.asl_secondary`).
7. **Full Workspace Unit Test:** **`381 passed, 0 failed, 0 ignored`** (31 crate/suite).

---

## Tabel Artefak & Checksum SHA-256
| Artefak | Ukuran | SHA-256 |
|---|---|---|
| `asl-core-kernel.iso` | `4,810,752` B | `27EDE13D7A1AB2C8B2F3B53083E1AC62FB74A4ED06504CCB4BC31577B750F19A` |
| `asl-core-kernel-lowram3m.iso` | `4,810,752` B | `2496FA9EC6B74F5FC96FC7BADDB749679FF95B4838973C1F370C7B06C95C4A8E` |
| `asl-kernel` (default ELF) | `470,120` B | `5635DC735A623380EBFFD15AD228E0F1B208AB9A17E0AB4003A64482658496A1` |
| `asl-kernel` (`low-ram-3mb` ELF) | `470,392` B | `FD0B85FA45CEBE7CC9A15645EAA6D8190857D59C582F5EF664A9CCB5A83A5D72` |
| `apps/hello-userspace` | `13,312` B | `995D09393B968F8369D19DA2DE49BBD79AF3C80726A04CC2C336E31FE2CB0A1E` |

*(Catatan: File `target\x86_64-unknown-none\release\asl-kernel` saat ini berisi build default terakhir `5635DC73...`; checksum `low-ram-3mb` `FD0B85FA...` tercatat dari hasil ukur langsung `R&D-10` dan ISO-nya tersimpan di `asl-core-kernel-lowram3m.iso`.)*

---

## Batasan Jujur
- **Lantai RAM `-m 3M` (`3072K`):** **`GAGAL`** (`0 B` serial). Lantai boot aktual yang lulus di QEMU adalah **`4M` (`4096K`, `4,383 B` serial)**.
- **Eksekusi Nyata Ring 3 (`iretq` → `0x400000` → `SYS_WRITE`):** Ditunda ke **`v1.0.7`**.
- **Validasi Hardware Fisik:** **`VERIFIED-ON-HARDWARE = 0 device`**.


## Daftar Aset Wajib GitHub Release (Planned — Belum Dipublikasikan)
- `asl-core-kernel.iso` (`4,810,752` B, asset ISO utama rekomendasi)
- `asl-kernel` (`470,120` B, ELF default)
- `SHA256SUMS.txt`
- `RELEASE_NOTES_V1.0.6.md`
- `ASL_V1.0.6_BOOT_SUCCESS.png` *(bukti tangkapan layar boot QEMU aktual — wajib diambil sebelum publikasi)*
- `ASL_V1.0.6_SHELL_RUNTIME.png` *(bukti tangkapan layar shell `ASL-KERNEL />_` aktual — wajib diambil sebelum publikasi)*
- `ASL_V1.0.6_SERIAL_VERIFICATION.png` *(bukti tangkapan layar log serial `v1.0.6` aktual — wajib diambil sebelum publikasi)*

> **Catatan `asl-core-kernel-lowram3m.iso`:** Bukan ISO rekomendasi; konfigurasi `-m 3M` (`3072K`) **belum berhasil boot** (`0 B` serial). Hanya lulus pada `-m 4M` (`4096K`).
