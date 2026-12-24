# GITHUB PUBLICATION MANIFEST (`ASL-GITHUB-PUBLICATION-MANIFEST-020`)
**Workspace:** `C:\asl` | **Remote:** `https://github.com/qomaruddindjamal/asl.git`  
**Date:** 2026-12-24

## 1. Ringkasan Audit & Baseline
- **Local Branch & HEAD:** `feature/v1.0.2-r1` (`18ebd2c076371d90685d2459c3dc4abbc540f233`)
- **`origin/main` & `origin/HEAD`:** `c6e4c01788789e3126fa3488abb7696f72d0f485`
- **Konsistensi README:** **VERIFIED** (31 crate, 289 unit tests PASS, V1.0.3 `NO-GO`, `Q1`/`Q2` `PARTIAL`, `VERIFIED-ON-HARDWARE = 0`, roadmap `V1.0.2 → V1.0.3 → V1.0.4 → V1.0.5 → V1.0.6 → V1.0.7 → V1.0.8 → V1.0.9 → V2.0`).

## 2. Klasifikasi File untuk Publikasi

| Klasifikasi | Jumlah | Ruang Lingkup & Alasan |
|---|---|---|
| **APPROVED_CANDIDATE** | **57** | `README.md`, `README_ASL_CORE.md`, `docs/MASTER/*` (10 file), `docs/V1.0.0/*` (3), `docs/V1.0.1/*` (3), `docs/V1.0.2/*` (9 + `EVIDENCE_INDEX.md`), `docs/V1.0.3/*` (8 + `EVIDENCE_INDEX.md`), `docs/V1.0.4/`–`V2.0/` (14), `docs/COMPARISON/*` (6). Seluruhnya Bahasa Indonesia/teknis terverifikasi, tanpa rahasia. |
| **NEEDS_REVIEW** | **76** | 76 file `.md` di `docs/V1.0.3/EVIDENCE/` (salinan laporan R&D; perlu konfirmasi pemilik apakah ikut di-commit ke repo atau cukup ringkasannya). |
| **EXCLUDE_SOURCE** | **21** | Seluruh file `.rs` yang berubah/baru di `asl-kernel/` (`M-A1`, `M-B1`, `M-D1`) — bukan bagian publikasi dokumentasi. |
| **EXCLUDE_BINARY** | **1** | `docs/V1.0.3/EVIDENCE/q2_nvme_16m.img` (16 MiB, diabaikan `.gitignore:*.img`). |
| **EXCLUDE_LOG** | **2** | `docs/V1.0.3/EVIDENCE/q1_serial.log`, `q2_serial.log` (diabaikan `.gitignore:*.log`). |
| **EXCLUDE_SENSITIVE** | **0** | Tidak ditemukan kredensial/rahasia baru pada kandidat publikasi. |
| **HISTORICAL_PRESERVE** | **7** | Dokumen arsitektur awal di root (`asl_core.md`, `master_150_architectures.md`, dll.) — dipertahankan apa adanya. |

## 3. Usulan Branch & Urutan Pull Request
1. Buat branch `docs/v1.0.3-consolidation` dari `origin/main` (`c6e4c01`).
2. Stage & commit hanya file **APPROVED_CANDIDATE** (+ `NEEDS_REVIEW` jika disetujui pemilik).
3. Push `docs/v1.0.3-consolidation` dan buka Pull Request ke `main`.

## 4. Checklist Persetujuan Pemilik
- [ ] Setujui `APPROVED_CANDIDATE` (57 file).
- [ ] Tentukan apakah 76 `.md` di `docs/V1.0.3/EVIDENCE/` ikut dipublikasikan.
- [ ] Otorisasi pembuatan branch `docs/v1.0.3-consolidation` dan PR ke `main`.
