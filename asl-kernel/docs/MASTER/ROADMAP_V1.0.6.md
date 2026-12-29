# Roadmap Pekerjaan Resmi — ASL Kernel v1.0.6

**Mission ID:** `ASL-V1.0.6-ROADMAP-FORMALIZATION`  
**Tanggal:** 2026-12-29  
**Workspace:** `C:\asl-v1.0.6\asl-kernel\`  
**Urutan Rilis Wajib:** `v1.0.3 → v1.0.4 (Published on main) → v1.0.5 (Pending Release) → v1.0.6 (Current Dev)`

---

## 1. Tabel Status Item Roadmap `v1.0.6`

### A. `SELESAI` (10 Item)
| Misi / Item | Ringkasan & Bukti |
|---|---|
| `R&D-1` | Multi-Bus Recursive PCIe Bridge & Klasifikasi Modern (`asl-driver-pci` **15/15 PASS**) |
| `R&D-2` | AHCI SATA Controller Discovery & Port Probing (`asl-storage` **104/104 PASS**) |
| `R&D-3` | Hardening 6 Celah Jaringan `asl-net` (**40/40 PASS**, 389 fuzz input 0 panic) |
| `R&D-4` | Konversi Userland `MitraOS` ke `ET_EXEC` (`0x400000`, `13,312 B`, tanpa `PT_INTERP`) |
| `R&D-5` & `R&D-6` | `LimineModuleRequest` & Validasi `ET_EXEC` Live di QEMU (`[ASL-MOD]`, `[ASL-ELF64]`) |
| `R&D-9` | Deduplikasi `P6_RAMFS` vs `RAMDISK_FS` (`.bss` `-262,144 B` / `-256.0 KiB`) |
| `Fase A/B` | Paritas `asl-kernel-core-secondary` (**14/14 PASS**, `SINKRON`) & *Code Freeze* workspace (**379/379 PASS**) |
| `R&D-10` & `R&D-10B` | Feature flag `low-ram-3mb` (`.bss` **`1,018,376 B` / `994.5 KiB`**, `-352.0 KiB` dari baseline) & ISO terpisah (`4,810,752 B`, SHA-256 `2496FA9EC6B74F5FC96FC7BADDB749679FF95B4838973C1F370C7B06C95C4A8E`, lulus `-m 4M`) |
| `R&D-11` | `inspect_et_exec_pt_load` + `rnd11_et_exec_tests` (`asl-kernel-core` **37/37 PASS**) & ISO default `27EDE13D...` |

### B. `PARTIAL` (3 Item)
| Item | Status & Deviasi |
|---|---|
| Lantai RAM Boot `3M` (`3072K`) | Masih **`GAGAL`** (`0 B` serial); lantai boot aktual **`4M` (`4096K`, `4,383 B` serial)** |
| Eksekusi Nyata Ring 3 (`iretq` → `0x400000` → `SYS_WRITE`) | `/apps/hello-userspace` sudah terdeteksi & tervalidasi (`PT_LOAD` inspector **37/37 PASS**); lompatan `iretq` live tertunda |
| Validasi Driver Perangkat Keras Fisik | `VERIFIED-ON-HARDWARE = 0` device |

### C. `TERTUNDA` (2 Item)
| Item | Target |
|---|---|
| Validasi *bare-metal* fisik lintas arsitektur (G31, AMD, ARM, & 150 arsitektur) | `v1.0.7+` |
| Dokumentasi rilis, `SHA256SUMS.txt`, tag annotated & publikasi GitHub `v1.0.6` | `Fase C/D` |

---

## 2. Baseline Telemetri Terkunci (Nol Selisih)

- **Full workspace unit test:** **`381 passed, 0 failed, 0 ignored`** (31 crate/suite)
- **ELF default:** `470,120 B` | SHA-256 `5635DC735A623380EBFFD15AD228E0F1B208AB9A17E0AB4003A64482658496A1`
- **ISO default:** `4,810,752 B` | SHA-256 `27EDE13D7A1AB2C8B2F3B53083E1AC62FB74A4ED06504CCB4BC31577B750F19A`
- **ELF `low-ram-3mb`:** `470,392 B` | SHA-256 `FD0B85FA45CEBE7CC9A15645EAA6D8190857D59C582F5EF664A9CCB5A83A5D72`
- **ISO `low-ram-3mb`:** `4,810,752 B` | SHA-256 `2496FA9EC6B74F5FC96FC7BADDB749679FF95B4838973C1F370C7B06C95C4A8E`
- **Modul `/apps/hello-userspace`:** `13,312 B` | SHA-256 `995D09393B968F8369D19DA2DE49BBD79AF3C80726A04CC2C336E31FE2CB0A1E`

---

## 3. Urutan Misi Berikutnya

1. **Langkah 1 (`R&D-11`):** Eksekusi nyata Ring 3 (`iretq` → `0x400000` → `SYS_WRITE` → `SYS_EXIT`) modul `/apps/hello-userspace` di QEMU (uji mulai `-m 3M`, naik per `1M`).
2. **Langkah 2 (`Fase C`):** Pembekuan kode final, `SHA256SUMS.txt`, catatan rilis Bahasa Indonesia, dan audit manifest publikasi.
3. **Langkah 3 (`Fase D`):** PR, verifikasi CI, potong tag `v1.0.6`, dan publikasi ke GitHub Releases **setelah otorisasi pemilik**.
