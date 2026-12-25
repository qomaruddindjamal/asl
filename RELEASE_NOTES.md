# ASL Kernel � Release Notes

## ASL Core Kernel v1.0.5 (Latest)
- **GitHub Release:** https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.5
- **Priority 1:** MEM-01 (`asl-kernel-bin`, `asl-kernel-core`), PRIV-01 (runtime `IST1` bounds in `asl-hal`), `KERNEL_VERSION` synced via `CARGO_PKG_VERSION` (`v1.0.5`), `SCHED_READY_HINT` + `idle_wait()` (`sti; hlt`), `BuddyAllocator` observability.
- **Priority 2:** `IoBatchQueue` (`asl-storage`), `LockFreeScancodeQueue` (`asl-driver-ps2-keyboard`), integer RFC 6298 `RttEstimator` (`asl-net`), safe `IA32_THERM_STATUS` MSR probe (`asl-hal`).

## ASL Kernel v1.0.4
- **GitHub Release:** https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4
- **Dokumentasi:** `docs/V1.0.4/README.md`
- **Status:** Phases 01�06 COMPLETE (QEMU/unit); Phase 07 PARTIAL (bare-metal WAIVED FOR v1.0.4 ONLY / NOT TESTED, PRIV-01 PARTIAL, COM1 PAUSED / NOT READY); Phase 08 Security & Regression PASS (189/189).

---

<!-- R3-NOTES BAGIAN C - dokumen ini dibangun ulang oleh logs/r3n_release_notes.py
     dari salinan verbatim catatan rilis yang diterapkan ke GitHub Release
     (Analysis/reports/k4_r3n_catatan-rilis_2026-10-25.md, SHA256 7159dcf1ac9d3c4ed50b4d017362cdc9efbaba9592f516ec25c100c06fbb8c28, 15037 B, 101 baris
     non-ASCII 0). Bagian di atas pemisah adalah v1.0.2 = rilis SAH terkini.
     Di bawah pemisah: RELEASE NOTES v1.1.0 / v1.0.1 dibiarkan VERBATIM sebagai
     arsip riwayat; tidak satu baris pun dari isi lama diubah (append-only). -->

# RELEASE NOTES: ASL CORE KERNEL v1.0.2 (rilis terkini)

# ASL Core Kernel v1.0.2: shell Cockpit + rantai boot Limine ter-pin + bukti VM

## 1. Konteks

Rilis SAH yang menggantikan potongan v1.0.2 prematur: pada saat catatan ini disusun hanya ada tepat 1 rilis GitHub ber.tag `v1.0.2` (id `422838293`, diterbitkan 2026-10-24T16:14:39Z) dan tag `v1.1.0` beserta rilisnya sudah tidak ada di origin maupun di API (diarsipkan lalu dihapus; manifes `Analysis/reports/T4R-ARSIP-TAG-V1.1.0-2026-10-24.md`).

**VERIFIED-ON-HARDWARE: 0** (jendela fisik ditunda, otorisasi tertulis pemilik 2026-10-24 --
pemilik bepergian). Rilis ini diterbitkan dari rantai R3 yang berjalan penuh tanpa
konfirmasi, dengan setiap deviasi dicatat di `docs/ROADMAP/ACCOUNTABILITY_FAULT_LOG.json`.

Dipotong pada tag annotated `v1.0.2` objek `79d581f8291650679693e6014e0ce4b73b54faf7` -> commit `700481c22dc98b92be5bbd2059c54ea5bf97feb3`, yaitu tip yang lulus BAGIAN 6 (jendela penerimaan VM tak-disaksikan). Tip `main` setelah merge PR #7 adalah `c6e4c01788789e3126fa3488abb7696f72d0f485`; selisih tree terhadap basis rilis terukur hanya `README.md` dengan nol berkas `.rs`, dan kedua commit hijau hosted CI.

## 2. Apa yang baru (untuk pengguna)

- **Cockpit Shell: 13 perintah kanonik + 10 alias**, disusun dari registry satu-sumber (`REGISTRY` di `asl-kernel/asl-cockpit-shell/src/lib.rs`), bukan dari teks tetap. Urutan sama dengan keluaran `help`: help, clear, where, list, open, up, create-folder, create-file, write-file, rename, delete-file, delete-folder, status.
  Alias yang dikenali: list -> ls, dir; open -> cd, cat, type, read-file, open-file; create-folder -> mkdir; rename -> mv; delete-file -> rm.
  Dokumen `docs/PANDUAN/REFERENSI-PERINTAH.md` Pasal 4 memuat 13 blok perintah dan terukur IDENTIK dengan registry (nama, sintaks, alias, urutan) oleh naskah ukur unit ini; sinkronnya juga dijaga test host `test_docs_command_reference_matches_registry`.
  CATATAN PRECISI (bukan koreksi produk): masukan pemilik untuk restrukturisasi ini menyebut "11 perintah kanonik + 9 alias". Angka itu adalah keadaan unit P3. Konstanta `CANONICAL_COMMAND_COUNT` terukur pernah bernilai 11, lalu 12 ketika perintah `up` masuk (komit `c3a9f2e`, penanda `[V1.0.2-R1-F2-UP]`), lalu 13 ketika `rename` masuk (komit `791a88d`, penanda `[V1.0.2-R1-F6-RENAME]`), dan `mv` menambah alias ke 10. Yang diterbitkan di sini adalah keadaan tree rilis: 13 perintah dan 10 alias.
- **Penyunting baris ANSI pada jalur masukan**: mesin sunting satu-sumber di shell ("PENYUNTING BARIS + JALUR INPUT KANONIK") dengan cincin riwayat (`HIST_MAKS`), pelengkapan Tab yang mengambil kandidat dari registry (`kandidat_perintah`, `perpanjangan_bersama`), pengenalan sekuens escape empat fase (`ESC_GOT_SS3`, Esc, Ctrl+C, Ctrl+L), dan prompt berposisi (`ASL-KERNEL />_ ` di akar, bergerak bersama direktori kerja). Batasnya jujur: unit F7 berstatus PARSIAL - yang terbukti di host adalah mesin sunting dan navigasi tanpa perpindahan kursor di framebuffer; sisa yang menuntut gerak kursor horizontal tidak dikerjakan pada rantai ini.
- **RAMDISK volatil**: kapasitas default 262144 B (256 KiB) = 32 simpul x slot 8192 B (8 KiB); konstanta di `asl-kernel/asl-storage/src/ramdisk.rs`, dan dokumen PANDUAN menyebut angka yang sama: "262144 byte (256 KiB)". Isi hilang ketika mesin dimatikan; tidak ada berkas di disk, tidak ada jaringan.
- **Identitas rilis satu-sumber**: `pub const KERNEL_VERSION: &str = "v1.0.2"` adalah satu konstanta yang dirujuk 9 kali oleh `asl-kernel-core` untuk banner VGA, framebuffer, dan serial - tidak ada string versi terserak. Pada serial jendela VM yang ter-commit, occurrence `v1.0.2` = 3 dan occurrence versi lama `v1.1.0` = 0.
- **Dokumentasi PANDUAN ter-commit** (4 berkas):
- `docs/PANDUAN/KONFIGURASI-MEMORI.md` (5351 B, SHA256 5ed5fad5766cd549b7cdf279abdbe8da36d29c2bcf1be383715c487750ff64d6)
- `docs/PANDUAN/MULAI-CEPAT.md` (6575 B, SHA256 1c097de45514149997223f02338f1bb89edd974f490e6db3308f66e016af95bd)
- `docs/PANDUAN/README.md` (3275 B, SHA256 c67674f5561d969916f2e8315cc4b2a39f87fb1f2c323763ab633369af771a3f)
- `docs/PANDUAN/REFERENSI-PERINTAH.md` (26489 B, SHA256 20593777cfce213f64572738ada57875dcbf8ffe0c3896e5182c22830f8f7ddc)
- **Perbaikan E8 + rantai F1-F7**: rentang `b47c24c..700481c` memuat 52 komit tanpa merge; penanda unit E8 (`[V1.0.2-R1-F8-*]`) terukur pada 19 komit dan unit F1..F7 pada 10 komit. E8 DINYATAAN TERTUTUP oleh pemilik 2026-10-22 dalam `docs/RND/ASL-V1.0.2-E8-LAPORAN-PENUTUPAN.md` (frasa penutupnya terukur ada di berkas 18218 B); status F7 PARSIAL tercatat di `docs/ROADMAP/HANDOFF_STATE.json`.
- **Blocker perkakas bootloader (pin Limine varian A) TERTUTUP secara fungsional.** Yang dimaksud "blocker #50" adalah entri ke-50 di `ACCOUNTABILITY_FAULT_LOG.json` (jenis `CLEAN_TARGET_MENGHAPUS_PERKAKAS_BOOTLOADER_DI_LUAR_VCS_MASTERING_ISO_TERBLOKIR`), BUKAN nomor issue GitHub - terukur `gh api .../issues/50` mengembalikan HTTP 404 (`status=404, message=Not Found`). Field `result` entri ke-50 tetap `OPEN` karena ledger ini append-only dan nol isi lama boleh diubah; penyelesaiannya dicatat pada entri ke-59 (`result=CLOSED`, gerbang BAGIAN 3) dengan alat `scripts/check_limine.ps1` (5625 B, SHA256 `eca58b174b7c1b4e`, komit terakhir `5ad71ae`) yang exit 0, lalu dibuktikan ulang oleh jendela VM BAGIAN 5 dan BAGIAN 6 di atas ISO master yang sama.

## 3. Aset + SHA256

| Aset | Ukuran | SHA256 |
|---|---|---|
| `asl-core-kernel-v1.0.2.iso` | 4624384 B | `1569c17157b98c8aa29c9e9d18ccb6aeb931c883d1e1a25983864df4206c668c` |
| `SHA256SUMS.txt` | 2034 B | `5c35c77f88a060fce723a55e8a857b6464ca241dc988a7e5542188eb655a3355` |

Angka aset dibaca ulang dari audit K-4 BAGIAN 1 yang READ-ONLY: berkas ISO di disk `C:\asl\asl-kernel\target\asl-core-kernel.iso` terukur 4624384 B SHA256 `1569c17157b98c8aa29c9e9d18ccb6aeb931c883d1e1a25983864df4206c668c`, IDENTIK BYTE dengan entri `asl-core-kernel-v1.0.2.iso` di `SHA256SUMS.txt` yang diunduh dari rilis (gerbang `identik_byte=True`, `ukuran_cocok_aset=True`, `cocok_aset_digest=True`). `SHA256SUMS.txt` sendiri 2034 B, 19 baris tidak kosong, 1 entri hash - sisanya komentar `#`. Rilis memuat 2 aset, keduanya ber-state `uploaded` (digest server `1569c17157b98c8aa29c9e9d18ccb6aeb931c883d1e1a25983864df4206c668c`).

## 4. Cara memverifikasi

```
git fetch --tags
git verify-tag v1.0.2
sha256sum -c SHA256SUMS.txt   # di direktori yang memuat ISO
```

Tag diverifikasi tiga jalan pada unit pra-jendela: objek lokal, `git ls-remote origin`, dan API `git/ref/tags/v1.0.2` - ketiganya `79d581f8291650679693e6014e0ce4b73b54faf7` (tipe objek `tag`), peel ke `700481c22dc98b92be5bbd2059c54ea5bf97feb3`. Pesan tag 2921 B SHA256 `7d890006097ca3dbd9e70f92982699ce84f4aeba12322efae3da77e956cdf982` terukur identik byte dengan `Analysis/reports/r3_bagian7_pesan_tag_v1.0.2_2026-10-24.txt`. Perkakas jendela: `python scripts/p8_unattended_run.py --selftest` lalu invokasi tanpa flag; artefak ditulis di `Analysis/reports/` dengan prefiks `p8_unattended_*`.

## 5. Status verifikasi ringkas

Angka gerbang dibaca dari berkas ekstrak hosted CI yang ter-commit (`Analysis/reports/ci_hosted_<run-id>_2026-10-24.log`) dengan parser yang juga ter-commit, bukan dari hitungan lokal. Run terbaru `40137397612` (event `push`, `completed/success`, headSha `a737f1de81f21ca9b0f68662676dd0f888ae1d2f`) mengukur: suite=30, passed=262, failed=0, per-test terhitung=262, warning langkah [1/2]=19, error langkah [1/2]=0, `Compiling`=13, warning langkah [2/2]=0, error langkah [2/2]=0, footprint ELF dilaporkan runner=312968 B. Himpunan nilainya IDENTIK dengan seluruh ekstrak bertanggal 2026-10-24 yang ter-commit (32 berkas termasuk run ini) = nol regresi. Footprint ELF di host terukur 312912 B; selisih 56 B terhadap laporan runner dibiarkan terbuka, tidak dicocokkan paksa (runner Linux, host Windows).

| Kelas bukti | Status | Bukti |
|---|---|---|
| VERIFIED-ON-HOST | Berlaku untuk seluruh angka sisi host dan angka jendela | berkas bukti `r3_bagian*_2026-10-24.txt`, `k4_hardware_*_2026-10-25.txt`, artefak `p8_unattended_*` |
| VERIFIED-ON-CI | Berlaku untuk langkah [1/2] dan [2/2] pipeline minimal | ekstrak hosted CI bertanggal 2026-10-24 di `Analysis/reports/` |
| VERIFIED-ON-CI-API | Berlaku untuk metadata run dan digest aset | `gh api`, keluaran tersimpan di `logs/` (ter-ignore) dan disalin ke berkas bukti |
| VERIFIED-ON-VM | Berlaku untuk rantai boot, shell, dan tangkapan layar | QEMU 10.2.50 headless q35 -vga std; serial 5787 B; 3 PNG QMP; verdict [PASS BERSYARAT]; kode keluar 0 |
| VERIFIED-ON-HARDWARE | **0** - tidak satu pun klaim | jendela fisik K-6/keyboard PS/2 ditunda dengan otorisasi tertulis 2026-10-24 (entri ke-60 dan ke-62); jendela K-4 yang akan datang adalah kandidat pertama untuk kelas ini |
| RANCANGAN | Berlaku untuk rencana yang belum dijalankan | tidak diklaim sebagai bukti |

Isi jendela VM yang terukur: rantai boot M0..M6 lengkap, prompt `ASL-KERNEL />_ ` (dibaca dari konstanta satu-sumber), sesi 17 baris masukan lewat jalur serial ANSI dengan 17/17 baris mendapat prompt baru sebelum batas 60 s, 13/13 penanda lulus (satu lewat varian konstanta `MSG_*` - dicatat sebagai deviasi kriteria, bukan disembunyikan), stderr QEMU 195 B yang terdiri atas 1 baris info chardev dan sisa 0 B.

Janji lantai memori `-m 3M` tetap MERAH: `[MERAH] fase 2: -m 3M tidak mencapai prompt pada ISO ini (serial=0 byte).` Ratchet 3392K lulus. Status ini diwarisi dari entri ke-23 (`result` OPEN) dan tidak diusahakan perbaikannya pada rantai ini karena keputusan P1/P3 pemilik membatasi lingkup. Dinyatakan di sini agar janji misi tidak terlihat lebih hijau dari kenyataannya.

## 6. BATASAN JUJUR

Butir 1-7 dipertahankan utuh dari catatan rilis sebelumnya (tidak ada yang dikurangi); butir 8-11 ditambahkan oleh restrukturisasi ini.

1. Tidak ada satu pun bukti pada perangkat keras pemilik (VERIFIED-ON-HARDWARE = 0).
2. Jendela penerimaan tidak disaksikan manusia (keputusan P4); masukan sesi lewat serial
   ANSI, bukan keyboard PS/2 yang ditekan manusia. Jalur keyboard hanya teruji pada
   jendela tersaksikan 2026-10-21 (artefak `g9_final_p8_*`), yang tidak diklaim ulang di sini.
3. Janji `-m 3M` tetap merah (bagian 5 di atas).
4. K-6 fisik (perbaikan ESP media pemulihan) ditunda berotorisasi; nol byte ditulis ke ESP.
5. Tag `v1.1.0` dihapus dari repo LOKAL setelah diarsipkan
   (`Analysis/reports/T4R-ARSIP-TAG-V1.1.0-2026-10-24.md`); biner ISO v1.1.0 tidak dapat
   diverifikasi ulang lagi karena tidak pernah di-commit dan tidak ada di disk saat diukur.
6. Coverage hosted bersifat advisory (non-blocking, continue-on-error) dan tidak
   diklaim sebagai gerbang lulus.
7. Tangkapan layar adalah bukti kondisi konsol VM pada saat diambil, bukan bukti tampilan
   pada monitor perangkat keras.
8. "Blocker #50" adalah nomor entri ledger internal, bukan nomor issue GitHub (API mengembalikan 404). Field `result` entri ke-50 tetap OPEN secara harfiah karena ledger append-only; yang tertutup adalah akar teknisnya, tercatat di entri ke-59.
9. Unit F7 berstatus PARSIAL: mesin sunting dan navigasi terbukti di host, sedangkan sisa yang menuntut perpindahan kursor horizontal di framebuffer tidak dikerjakan, dan bukti VM untuk F7 pada saat itu TERBLOKIR (belum ada perkakas Limine).
10. `RELEASE_NOTES.md` di repo mempertahankan teks riwayat v1.1.0 dan v1.0.1 apa adanya di bawah bagian v1.0.2; dokumen itu bukan ringkasan keadaan kini untuk dua rilis lama.
11. Catatan rilis ini diubah lewat `gh release edit` (docs-only). Objek tag `79d581f...` dan seluruh komit terbit tidak disentuh, sehingga pesan tag tetap berisi keadaan pada saat tag dipotong - termasuk `VERIFIED-ON-HARDWARE: 0` versi lama.

## 7. Rujukan berkas bukti

- Laporan paling akhir: `Analysis/reports/LAPORAN-FINAL-v1.0.2.md` (25219 B, 286 baris tidak kosong, SHA256 `1226874c74028434c6d04739a0e5f9837c3c1bf64ec79910fd86041b9d55a29d`)
- Bukti pra-jendela K-4 (dibaca dari pohon kerja): `Analysis/reports/k4_hardware_bagian1-audit_2026-10-25.txt` (5768 B), `Analysis/reports/k4_hardware_bagian3-rencana-dan-lembar-2026-10-25.txt` (3721 B)
- Ledger: `docs/ROADMAP/ACCOUNTABILITY_FAULT_LOG.json` (entri ke-60 K-6 fisik ditunda, ke-62 jendela VM, ke-63 rilis, ke-64 LAPORAN-FINAL, ke-65 audit pra-jendela K-4 - penomoran DIUKUR dari field `gate_id` ledger, bukan dari ingatan) dan `docs/ROADMAP/HANDOFF_STATE.json`
- Ekstrak hosted CI bertanggal 2026-10-24: 32 berkas `Analysis/reports/ci_hosted_*_2026-10-24.log` = 31 yang sudah ter-commit di pohon HEAD + SATU yang ikut komit restrukturisasi ini (`ci_hosted_40137397612_2026-10-24.log`)
- Artefak jendela VM: 16 berkas `Analysis/reports/p8_unattended_*` (serial, summary, stderr, hasil JSON, tiga PNG QMP) - semuanya ter-commit, bukan hanya di `logs/` yang ter-ignore
- Snapshot media pra-flash (READ-ONLY, alat ter-commit): `scripts/k4_media_state.py` (5913 B, SHA256 `6d1bd6d1ddaffe19fab9ee649643ebde83493287308f36fac1e1e71672a2152e`, non-ASCII 0, 127 baris; terdaftar di `git ls-files` saat ukur=True). Keluarannya `logs/k4_media_state.json` (1081 B, SHA256 `85d17a94da3b047d2ee67000bb6426462ad4463e816efdb35c71c743c031735b`) ber-`nol_tulis=True` dengan satu volume ber-huruf tunggal dan `dir` exit 0 (8 baris). Cacat versi scratch (`cmd /c dir` dengan satu argumen, exit 1) direproduksi READ-ONLY dan dicatat di ledger entri ke-66.
- Kandidat media yang terukur (read-only, belum di-flash): disk 1 `SanDisk Cruzer Blade USB Device` interface USB, style MBR, volume F:FAT32/Healthy, ukuran Get-Disk 15401484288 B vs Win32_DiskDrive 15397724160 B (selisih 3760128 B dibiarkan terbuka, tidak dicocokkan).
- Catatan ini sendiri: `Analysis/reports/k4_r3n_catatan-rilis_2026-10-25.md`

Riwayat catatan ini.

Body sebelum restrukturisasi: 7086 B, 108 baris, SHA256 `d40dca6f878cced8a22b3b93d769dac124d0775306840f2a2a4c5b4746674ffc`, non-ASCII 0 - dikembalikan IDENTIK BYTE oleh API (`identik_byte=True`) ketika dibaca ulang SEBELUM unit ini mengubahnya; angka keadaan awal itu dibekukan di `logs/r3n_baseline_sebelum_edit.json` (ter-ignore) dan disalin ke berkas bukti unit agar dapat diperiksa ulang. Catatan yang sedang dibaca ini adalah terbitan PALING AKHIR dari unit ini: setiap `gh release edit` menimpa body sebelumnya di API, sehingga terbitan antara - termasuk terbitan sebelum koreksi - tidak dapat dibaca ulang baik dari API maupun dari riwayat komit. Ukuran dan SHA256 TIAP terbitan didaftar di berkas bukti `Analysis/reports/k4_hardware_r3n-restrukturisasi_2026-10-25.txt`, DIUKUR ulang dari arsip byte-per-byte di `logs/` memakai fungsi meter yang sama, bukan dari ingatan. DUA KLAIM RUJUKAN pada terbitan sebelumnya memang TIDAK diukur oleh naskah dan kini dibetulkan: jumlah berkas ekstrak hosted CI dibaca dari `git ls-tree -r HEAD` (31 yang sudah ter-commit + SATU yang ikut komit ini = 32) dan bukan dari indeks `git ls-files` yang sudah memuat berkas ber-staging, dan penomoran entri ledger dibaca dari field `gate_id` - termasuk entri audit pra-jendela K-4 yang terukur ke-65.

---

# ARSIP RIWAYAT - RELEASE NOTES v1.1.0 DAN v1.0.1 (VERBATIM, TIDAK DIUBAH)

Tag `v1.1.0` dan rilisnya sudah tidak ada di repo maupun di API GitHub (diarsipkan
lalu dihapus; lihat `Analysis/reports/T4R-ARSIP-TAG-V1.1.0-2026-10-24.md`). Teks di
bawah ini dibiarkan apa adanya sebagai riwayat, termasuk klaim yang sudah
digantikan oleh rilis v1.0.2 di atas.

# RELEASE NOTES: ASL CORE KERNEL v1.1.0
=========================================
**Release Version:** `v1.1.0` (tag GitHub) = `1.1.0` (numeric, di `CHECKLIST_STATE.json` dan `HANDOFF_STATE.json`) = header berkas ini — CM_PLAN §3 "versi produk kanonik tunggal"
**Date:** 2026-10-20
**Rilis GitHub (CLOSEOUT T4, 2026-10-20 14:02:13Z):** https://github.com/qomaruddindjamal/asl/releases/tag/v1.1.0 — annotated tag `v1.1.0` = tag object `90954ce008eb1e4774e792357ddcf528bc7f41a3` → peel commit `7104814e2ea1b3c45ff4b69c0fe70ed6d8c0423e`; `draft=false`, `prerelease=false`, `target_commitish=main`; 5 aset termasuk `asl-core-kernel-v1.1.0.iso` 4.118.528 B ber-digest `sha256:faca92f4e1e92b2ee5eb8d2e931c0b1a64df9c2035a308529e69d4e5128c8355` = **biner persis yang di-boot pada run G9** (bukan rebuild). Bukti: `Analysis/reports/release_v1.1.0_evidence_2026-10-20.log` + `Analysis/reports/release_v1.1.0_SHA256SUMS_2026-10-20.txt`.
**Provenance (terukur, bukan narasi):** tip `main` hasil **merge commit `c56c69a`** (PR #3; parent `14bc022` + `cc3fe28`), membawa **17 commit / 63 file / +9363 −152** dari branch `security/asl-v1.0.2-audit` dengan merge-base `95bac29`. Rantai riwayat misi: `8b829d8` (GERBANG AKHIR) → `5a180f6` → `fff0975` (PHASE-6A + addendum) → `cc3fe28` (6B prep) → `c56c69a` (merge) → `45a33c7` (6B close entry) → `5829e28` (CLOSEOUT T0) → `bb4a9df` (CLOSEOUT T1, basis build ISO T2) → `e78b186` (CLOSEOUT T3 = bukti G9 berjendela) → `7104814` (koreksi presisi waktu bukti T3 + ekstrak CI `39434189599`; **tip yang di-tag `v1.1.0`**). Nol amend / rebase / reset / force-push (G8).
**Architecture Authority:** `asl_core.md` (150 Silicon Platforms)
**Governing Standard:** **DO-178C-aligned**, tangga sertifikasi **DAL-C (x86_64, v1.1) → B → A** per `docs/CANONICAL/ADR-002_CERTIFICATION_LADDER.md`; ARINC 653 / IMA. Klaim "DAL-A traceability pass" di bawah (era v1.0.1) adalah teks historis dan **bukan** status proses kanonik saat ini.

---

## 0. v1.1.0 — ISI RISET (misi remediasi PHASE-1..5 + GERBANG AKHIR + 6A/6B)

### 0.1 Angka yang diuji (sumber kebenaran = artefak ter-commit, bukan chat)
| Item | Nilai | Artefak |
|---|---|---|
| Unit test host (`cargo test --workspace --lib`) | **172 passed / 0 failed** pada **30** suite, 31 paket workspace | `Analysis/reports/ci_2026-10-20.log` langkah [1/4] |
| Build bare-metal (`--target x86_64-unknown-none --release`) | **0 error / 0 warning** | `ci_2026-10-20.log` langkah [2/4] + 15 run hosted (8 dengan ekstrak log mentah ter-commit; rinci di baris CI hosted di bawah) **[PHASE-7-2, 2026-10-21: angka baris ini keadaan pra-T1b; terukur kini 25 run hosted hijau dengan 18 ekstrak ter-commit]** **[PHASE-7-2b, 2026-10-21: terukur ulang 27 run hosted hijau dengan 20 ekstrak ter-commit — dua run atas commit `[PHASE-7-2]` (`39498246825` push, `39498253429` pull_request @ `60ef58a`) hijau pada job wajib `test-and-build` dengan angka baris ini: 30 suite 172/0 dan release 0 warning / 0 error]** **[PHASE-7-3, 2026-10-21: angka baris ini tetap 30 suite 172/0 dan 0 warning/0 error - diulang LOKAL pada tree rename setelah delapan identifier test diganti, dan nol asersi berubah; yang berubah justru SHA256 artefaknya: ELF `9609ab8b…` dan ISO `f7dd6eca…`, karena rename `#[cfg(test)]` menggerakkan tabel simbol di luar `PT_LOAD`. Run hosted atas commit T3 belum terhitung - ekstraknya pekerjaan `3b`/T5.]** |
| Footprint ELF | **243.568 B (Windows — biner yang di-boot di VM)** / **243.560 B (Linux runner)**; delta 8 B = perbedaan pautan per-platform | `Analysis/reports/elf_footprint_history.txt` (append-only) |
| ISO bootable | **4.118.528 B**; **tidak byte-reproducible** (xorriso menanam volume timestamp → SHA256 berubah tiap rebuild). Build final yang di-boot G9 di tip `bb4a9df`: SHA256 `FACA92F4E1E92B2EE5EB8D2E931C0B1A64DF9C2035A308529E69D4E5128C8355` **[KOREKSI APPEND-ONLY PHASE-7 T1, 2026-10-21: sejak T1 build ISO kanonik reproducible per-platform — dua build bersih di host Windows menghasilkan SHA256 identik `9CD49028D8B1B9B70D9316C9410A2902F20673CBB6C0CA5836DFE5808CC8E8F2`, `cmp` 0 byte berbeda; kalimat "tidak byte-reproducible" di atas tetap berlaku untuk build pra-T1 termasuk ISO rilis ini]** | `Analysis/reports/iso_build_v1.1.0_2026-10-20.log` + `ci_2026-10-20.log` langkah [3/4] + `Analysis/reports/iso_reproducible_t1_2026-10-21.log` |
| Cold-boot smoke QEMU q35 | Capai **`M6: Kernel Cold Boot Complete`** + prompt **`ASL-OS>`**; serial 55 baris; stderr QEMU 0 baris | `Analysis/reports/qemu_ci_smoke_serial.log` |
| **G9 acceptance run (berjendela)** | **PASS** — 2026-10-20 20:48:23 (+0700), QEMU 10.2.50, cmdline **tanpa** `-display none`, jendela disaksikan; `M6=True shell=True crash=False`; serial 55 baris; stderr 0 baris saat checker selesai, +1 baris assertion GTK QEMU pada 20:51:46 (bukan keluaran kernel) | `Analysis/reports/g9_acceptance_serial_2026-10-20.log`, `g9_acceptance_summary_2026-10-20.log`, `g9_acceptance_qemu_stderr_2026-10-20.log` |
| Gerbang governance | **49** gerbang: 24 `Phase_01..06` **PASS & LOCKED**, 25 `Milestone_03` **PARTIAL / unlocked** | `docs/ROADMAP/CHECKLIST_STATE.json` |
| Register temuan | **16** entri: **12 CLOSED / 2 VERIFIED-ON-VM / 1 PARTIAL-MITIGATED (CODE) / 1 OPEN** | `audit/asl-core-kernel/SECURITY_FINDINGS.md` |
| CI hosted | **VERIFIED-ON-CI untuk langkah [1]–[2] saja** — **14** run `asl-ci-minimal` hijau di rantai `8b829d8` -> `6623dd8` di `main` + **1** run branch `feature/phase7` (`39486017207` @ `7e2ac24`) = **15 total** (terukur ulang 2026-10-21 dengan `gh run list --workflow asl-ci-minimal --json databaseId,headSha,conclusion,event`), dengan **tiga tingkat bukti yang dibedakan tegas**: **(1) 8 run** diverifikasi dari **log mentah** (`gh run view --log`) **dan** diekstrak-ter-commit ke repo (`39399083819` @ `8b829d8`, `39400350619` @ `fff0975`, `39417746328` @ `c56c69a`, `39434189599` @ `e78b186`, `39435093922` @ `7104814` bertag, `39437444616` @ `3c716d4`, `39444157361` @ `6623dd8`, `39486017207` @ `7e2ac24` (run branch fitur, pertama lewat jalur PR)) — angka dihitung ulang dari teks: 30 suite 172/0, release 0 warning/0 error, ELF 243.560 B; **(2) 5 run** (`39417162899`, `39417504070` pull_request PR #3, `39418646354`, `39422495702`, `39423423307`) log mentahnya **ditarik dan diukur pada sesinya**, tetapi tidak ada ekstrak ter-commit dan berkas mentahnya hanya ada di `logs/` (di-ignore) → **tidak dapat diaudit dari repo**; **(3) 2 run** (`39400212750`, `39436250243`) **hanya** metadata API `conclusion=success` + `headSha`. Karena tree docs-only (nol `.rs` sejak `cc3fe28`) angka test/build/footprint identik di semua run yang teksnya terukur, tetapi ketiga tingkat **tidak boleh dibaca setara**. **Koreksi append-only (dua arah):** baris versi pra-T6 menulis “tiap angka ditarik dari log mentah” untuk 11 run — terlalu kuat; `6623dd8` lalu menggolongkan 7 run sebagai “hanya metadata API” — terlalu lemah untuk 5 di antaranya, terbukti dari berkas mentah `logs/` yang masih ada dan diukur ulang hari ini (SHA256 + pemetaan di `Analysis/reports/phase7_t0_protection_2026-10-21.md` §5.1). Tidak ada riwayat yang ditulis-ulang (G8); diratifikasi sebagai fault log #14. **[PHASE-7-1b, 2026-10-21 — status kini:]** terukur ulang lewat `gh run list --workflow asl-ci-minimal --limit 60`: **21** run hijau = 14 pada rantai `main` + 7 pada `feature/phase7`, tingkat bukti **14 / 5 / 2** karena enam ekstrak ter-commit ditambahkan pada commit docs-only ini (`ci_hosted_39486751618`, `39487122265`, `39488022468`, `39488028743`, `39491506434`, `39491517474`; masing-masing 30 suite 172/0, 13 `Compiling`, release 0 warning/0 error, ELF Linux 243.560 B). Termasuk di dalamnya dua run atas commit T1 `eaea57c` yang mengubah jalur build ISO — keduanya hijau, jadi gerbang G5 tidak terpicu. Angka pra-1b di atas tetap terbaca sebagai keadaan pada commit T0. **[PHASE-7-2, 2026-10-21 — status kini:]** terukur ulang `gh run list --workflow asl-ci-minimal --limit 60`: **25** run hijau = 14 rantai `main` + **11** `feature/phase7`; jumlah berkas ekstrak ter-commit **diukur** = **18** (empat sisanya masuk pada commit T2: `39492616260`, `39492625070` @ `7876749` dan `39493034754`, `39493041973` @ `489d4ee`, keempatnya tetap 30 suite 172/0, 13 `Compiling`, release 0 warning/0 error, ELF Linux 243.560 B), sehingga tingkat bukti menjadi **18 / 5 / 2** dan 18+5+2 = 25. Mulai commit T2 workflow berjalan dengan **dua** job — `test-and-build` (tetap satu-satunya required check) dan `coverage` **non-blocking** (`continue-on-error: true`, tidak didaftarkan di `required_status_checks`, ambang advisory `--fail-under-lines 80` yang baru ditetapkan setelah baseline host 86,82% terukur) — jadi "VERIFIED-ON-CI untuk langkah [1]–[2] saja" tetap berlaku untuk gerbang, dan keluaran job coverage di CI adalah **laporan**, bukan gerbang. **[PHASE-7-2b, 2026-10-21 — run pertama dengan DUA job terukur:]** `39498246825` (push) dan `39498253429` (pull_request) @ `60ef58a` = `[PHASE-7-2]`, keduanya `conclusion=success`. Job wajib `test-and-build`: 30 suite **172 passed / 0 failed**, 13 baris `Compiling`, release **0 warning / 0 error**, ELF Linux **243.560 B** — sama seperti semua run ber-ekstrak. Job `coverage`: **success** di Linux, dan 13 baris tabel ringkasannya **identik baris-per-baris** dengan baseline host Windows (`TOTAL` regions 87,72% / functions 80,89% / lines 86,82% / branches tidak diukur), sehingga dugaan "delta platform beberapa digit" pada coverage **tidak terbukti pada pasangan pertama ini**; batasnya tercatat jujur: toolchain berbeda patch (host `rustc 1.99.0` vs runner `rustc 1.99.1`) dan ini satu pasangan ukur, bukan hukum. Rantai kini terukur **27** run hijau (14 rantai `main` + 13 `feature/phase7`) dengan **20** berkas ekstrak ter-commit, tingkat bukti **20 / 5 / 2**. Ekstrak: `ci_hosted_39498246825_2026-10-20.log`, `ci_hosted_39498253429_2026-10-20.log`; analisis: `Analysis/reports/phase7_t2_coverage_2026-10-21.md` §9; ratifikasi: fault log entri #19. **[PHASE-7-3b, 2026-10-21]** rantai terukur ulang = **31** run hijau (14 `main` + 17 `feature/phase7`), berkas ekstrak ter-commit = **24**, tingkat bukti **24 / 5 / 2**. Empat ekstrak baru: `39499814356` (push) dan `39499821544` (pull_request) @ `adcd250`, lalu `39506682088` (push) dan `39506688219` (pull_request) @ `62c1c31` = `[PHASE-7-3]`; keempatnya dua job + `conclusion=success`, gerbang tetap 30 suite **172/0** dan release **0 warning / 0 error**. Rename T3 terbukti ter-eksekusi di runner (8 nama baru hadir / 8 nama lama absen; selisih simetris roster kedua tree tepat 16). Temuan baru: delta ukuran ELF Linux-vs-Windows yang selama ini 8 B terukur **0** pada tree T3 (Linux 243.560 -> 243.568 B), diratifikasi sebagai fault log entri #21; 20 ekstrak lama tidak ditulis ulang karena angkanya benar untuk tree masing-masing.  **[PHASE-7-4, 2026-10-21:** **33** run `asl-ci-minimal` hijau terukur (14 rantai `main` + 19 `feature/phase7`) dengan **26** berkas ekstrak ter-commit; dua job hijau pada kedua run atas `9d2ae57` (`39508817039`, `39508823480`) dan kedua run atas `62c1c31`; langkah [3]-[4] tetap hanya lokal **]**| `Analysis/reports/ci_hosted_*.log` (7 ekstrak ter-commit pada keadaan row ini; kini 14 — lihat anotasi [PHASE-7-1b]) + `release_v1.1.0_evidence_2026-10-20.log` + `phase7_t0_protection_2026-10-21.md` |

### 0.2 Disiplin kategori bukti (ADR-002 §5) — dibaca bersama rilis ini
* **VERIFIED** = lulus di host (`cargo test`). **VERIFIED-ON-VM** = lulus di QEMU q35 via serial log. **VERIFIED-ON-CI** = dibuktikan oleh run Actions publik yang log mentahnya dibaca. **CODE-COMPLETE** = mekanisme ada, klaim penuh menuntut hardware gate.
* **VERIFIED-ON-HARDWARE = 0 item.** Yang masih menunggu board fisis: `DMA-ADDR-01`, `VT-D-DRV-01`, `DA-07`.
* **Bukti visual G9: SUDAH DIJALANKAN** pada CLOSEOUT T3 (2026-10-20 20:48:23, offset mesin +0700, hasil **PASS**, lihat §0.5) dengan jendela QEMU **terbuka** dan cmdline **tanpa** `-display none`. Catatan kategori: HV-1/HV-2 era v1.0.1 tetap **VERIFIED-ON-VM headless** (serial log saja, tanpa screenshot) dan tidak di-upgrade oleh run ini; run G9 adalah cold-boot penuh yang disaksikan, bukan pengukuran HV-1/HV-2. Hasil ini **tidak** mengubah **VERIFIED-ON-HARDWARE = 0**.

### 0.3 Perubahan fungsional utama (nol dependency eksternal baru, semua `no_std` tulisan tangan)
1. **Failover/FSM latch** `SecondaryCoreEngine` + validasi carve-out memori (PHASE-2).
2. **Stack guard page non-present** + diagnostik `STACK OVERFLOW` ke COM1; vektor **`#PF` dipindah ke IST1** agar overflow asli tidak lagi tersamar sebagai `#DF` (PHASE-2/5C — perubahan di luar teks misi, diadili di fault log sebagai `SCOPE_DEVIATION_PRODUCTION_CODE`).
3. **Validasi framebuffer-vs-memmap** kebijakan B1; tidak pernah menulis framebuffer tanpa validasi (G3).
4. **Kontrak DMA `IovaLease` + backend bounce** + transmit lease-only (PHASE-3, RND_08).
5. **Driver VT-d minimal** (`asl-hal/src/vtd.rs`, `asl-kernel-core/src/vtd_boot.rs`): parser DMAR/ACPI, encoder root/context/SL 3-level, GCMD `TE|SRTP|QIE`, queue QI — **VERIFIED-ON-VM** di `-device intel-iommu` (PHASE-5B).
6. **Injeksi stack-overflow deliberate** di cold-boot VM, latch DR FSM `Armed(1)→Recovery(3)` reason=3, safe halt tanpa reboot (PHASE-5C).
7. **CI minimal fail-closed**: `scripts/ci_local.ps1` 4 langkah + `.github/workflows/asl-ci-minimal.yml` (langkah [1]–[2]) + kebijakan **pipeline MERAH = tidak boleh merge** (PHASE-5D).

### 0.4 Keterbatasan yang dinyatakan, bukan disembunyikan
* CI hosted **tidak** menjalankan langkah [3]–[4] (butuh hypervisor + ISO + xorriso + Limine lokal).
* Run hosted **tidak** menyetel env `RUSTFLAGS` karena env **menggantikan** rustflags wajib di `asl-kernel/.cargo/config.toml` dan merusak linking; gerbang 0-warning ditegakkan parsing `ci_local.ps1`, bukan `-D warnings`.
* **ISO tidak byte-reproducible** — perbaikan (penanam timestamp tetap) dijadwalkan di PHASE-7 T1. **[STATUS PHASE-7 T1, 2026-10-21: TERTUTUP untuk jalur build kanonik per-platform.** Dua build bersih di host Windows yang sama menghasilkan SHA256 ISO identik (`9cd49028…`, `cmp` 0 byte berbeda). Akar nondeterminisme ada **dua**, bukan satu: (a) stempel waktu xorriso di PVD + mtime berkas sumber — di-pin lewat `--modification-date`/`--set_all_file_dates` dari `SOURCE_DATE_EPOCH` (baked default 1767225600), dan (b) **Disk GUID acak yang ditulis `limine bios-install`** ke header GPT primer+cadangan beserta Unique GUID entri dan dua CRC32 turunannya — Limine 8.7.0 tidak punya opsi pin, sehingga GUID diturunkan deterministik dari epoch dan CRC dihitung ulang di build script (fail-closed bila header GPT tidak ditemukan). Delta ukuran biner **antar-platform** (ELF 8 B) tetap **didokumentasikan, bukan target**. Bukti: `Analysis/reports/iso_reproducible_t1_2026-10-21.log` + `Analysis/reports/phase7_t1_iso_reproducible_2026-10-21.md`]
* **Banner kernel di boot console masih menulis `ASL Kernel v1.0.2`** (`asl-kernel/asl-kernel-core/src/lib.rs:1126`, string hardcoded) sementara identitas rilis produk = **v1.1.0**. Yang disinkronkan oleh CM_PLAN §3 hanyalah tiga berkas konfigurasi/dokumen (`RELEASE_NOTES.md`, `CHECKLIST_STATE.json.version`, `HANDOFF_STATE.json`), bukan string di dalam source. Menyamakan banner menuntut perubahan `.rs` sehingga **tidak** dilakukan di CLOSEOUT (aturan "NOL perubahan .rs") — dijadwalkan di PHASE-7 dengan re-gate G4. Konsekuensi jujur: serial log G9 §0.5 mengutip `v1.0.2`, dan itu bukan salah ketik dokumen ini. **[STATUS PHASE-7 T4, 2026-10-21: TERTUTUP pada jalur build Windows dan terukur di artefak yang di-boot.]** Lima string tampil `v1.0.2` -> `v1.1.0` (baris 1126 banner/logo, 1145 VGA, 1150 framebuffer, 1233 serial awal, 1822 `uname_msg`) atas keputusan pemilik yang menjawab pertanyaan pilihan **"5 string tampil, komentar tetap"**; komentar sejarah `// MILESTONE 1 (v1.0.2)` di baris 1287 dipertahankan (bukan klaim versi). Kontrak `.rs` fase ini hanya menyebut "satu baris banner", jadi ini adalah **perluasan otorisasi tertulis** dan dicatat sebagai `ACCOUNTABILITY_FAULT_LOG.json` entri #22. Bukti boot: run G9-lite berjendela `Analysis/reports/g9_lite_t4_serial_2026-10-21_05-43-47.log` memuat occurrence `v1.1.0` = 2 dan `v1.0.2` = 0, dan `diff` terhadap serial G9 2026-10-20 hanya mengubah dua baris versi. Sidik jari tree T4 (host Windows): ELF 243.568 B / SHA256 `3c9c4ee9...`, ISO 4.118.528 B / SHA256 `da5b91f9...` (dua invokasi identik). Rinci: `Analysis/reports/phase7_t4_banner_2026-10-21.md`.
* Barrier cache HW riil (`DMA-CACHE-01`) masih **PARTIAL-MITIGATED (CODE)**; `ATOMIC-SPARC-01` masih **OPEN** (WCET SPARC butuh TSIM3/GRMON3).
* Tangga DAL-C prasyarat belum terpenuhi: MC/DC coverage, tim verifikasi independen, DO-330 tool qualification (`Gemini_Assist`/`Sub_Assist`), keterlibatan otoritas.
* Item higiene root (dulunya terbuka): 9 berkas `.log` pra-eksisting di root repo — **ditutup di CLOSEOUT T5** (2026-10-20): 4 disahkan ke `Analysis/reports/` dengan nama asli, 5 dihapus sebagai dupleks byte-identik (`cmp` = 0 byte berbeda), checker `Sub_Assist.py --hygiene` = `[PASS (V)] ROOT WORKSPACE BERSIH 100%`; manifest + SHA256 + pertimbangan di `Analysis/reports/hygiene_root_logs_2026-10-20.log`. Nol byte isi hilang dari repo.
* **CLOSEOUT T0–T6: SELESAI.** T6 branch protection `main` **dipasang sebagai langkah paling akhir, tepat setelah baris ini ter-commit dan ter-push** (urutan ini paksa: bukti administrasi harus masuk sebelum proteksi, karena sesudahnya direct push ditolak). Config atas keputusan pemilik "PR + 1 approval": required check `test-and-build`, merge wajib PR + 1 review approval, direct push ditolak (termasuk admin), force-push + penghapusan branch diblokir, `enforce_admins=true`. Payload + keadaan awal (`404 Branch not protected`) + asal nama check terdokumentasi di `Analysis/reports/branch_protection_main_2026-10-20.log`; **bukti GET pasca-pasang disampaikan di laporan chat** karena setelah proteksi aktif commit tidak bisa masuk `main` tanpa PR. Konsekuensi yang dinyatakan: dengan **satu akun** GitHub di repo, penulis PR tidak bisa approve PR sendiri — commit berikutnya (PHASE-7 / RND_09) butuh reviewer kedua atau penyesuaian aturan oleh pemilik. **[KOREKSI APPEND-ONLY PHASE-7 T0, 2026-10-21]** pemilik memilih jalur kedua: aturan diubah ke **Opsi B** (`required_approving_review_count=0`, `dismiss_stale_reviews=false`) sedangkan PR wajib, check `test-and-build` wajib hijau (strict), anti force-push, anti penghapusan branch dan `enforce_admins=true` **tetap** berlaku — payload PUT + verifikasi GET field-per-field ada di `Analysis/reports/phase7_t0_protection_2026-10-21.md` §2–§3, ratifikasinya fault log entri #13 dengan result CLOSED. Konsekuensi urutan langkah di bawah tidak berubah. Urutan langkah membuat commit bukti T4, T5 dan T6 masuk **di atas** tip bertag, jadi tip `main` tidak lagi identik dengan objek yang di-tag — tercatat di `Analysis/reports/release_v1.1.0_evidence_2026-10-20.log` bagian [6].

### 0.5 HASIL G9 ACCEPTANCE RUN (berjendela, disaksikan pemilik repo)
**STATUS: DIJALANKAN — PASS** (CLOSEOUT T3). Ini bukti visual cold-boot pertama yang memenuhi aturan G9; sebelumnya hanya ada bukti **VERIFIED-ON-VM headless** (serial log, tanpa jendela).

| Field | Nilai (terukur) |
|---|---|
| Tanggal & jam run | 2026-10-20 **20:48:23** (offset mesin +0700) — capai `ASL-OS>` pada 20:48:29 (mtime serial log) |
| QEMU version + cmdline | `QEMU emulator version 10.2.50 (v10.2.0-14086-g840320663e)`; `qemu-system-x86_64.exe -machine q35 -vga std -m 256M -cdrom C:\asl\asl-kernel\target\asl-core-kernel.iso -serial file:C:\asl\Analysis\reports\g9_acceptance_serial_2026-10-20.log -no-reboot -no-shutdown` — **TANPA `-display none` / `-WindowStyle Hidden`** |
| Jendela terlihat & disaksikan user | **YA** — proses PID 18760 punya `MainWindowTitle = "QEMU"`, jendela **dibiarkan TERBUKA** setelah PASS agar pemilik repo menyaksikan; ditutup manual via `scripts\g9_acceptance_run.ps1 -StopQemu` |
| Keluar yang diamati | **`M6: Kernel Cold Boot Complete`** (baris 32 serial) **+ prompt `ASL-OS>`** (baris 55, baris terakhir); banner `ASL Kernel v1.0.2`, 256 MB RAM terdeteksi, 6 perangkat PCI bus 0, DMAR **ABSEN** (VM tanpa IOMMU → probe VT-d tidak aktif di run ini) |
| Hasil checker | `M6=True shell=True crash=False`; **0** pola `ASL EXCEPTION` / `ASL-CORE-PANIC` / `FATAL`; serial **55 baris** (`wc -l` = 54 karena baris terakhir tidak diakhiri newline); stderr QEMU **0 baris pada saat checker selesai (20:48:29)**. Koreksi presisi: berkas stderr kemudian memuat **1 baris** pada **20:51:46** (±3 menit setelah prompt), yaitu `qemu: Gdk: gdk_seat_default_remove_tool: assertion 'tool != NULL' failed` — assertion **backend tampilan GTK QEMU** saat jendela berinteraksi dengan pointer user, **bukan** keluaran kernel dan tidak memuat exception/panic/FATAL. Berkas stderr ter-commit berisi baris tersebut agar pembaca tidak menemukan selisih dengan ringkasan |
| Serial log ter-commit | `Analysis/reports/g9_acceptance_serial_2026-10-20.log` (55 baris) + `Analysis/reports/g9_acceptance_summary_2026-10-20.log` (metadata run) + `Analysis/reports/g9_acceptance_qemu_stderr_2026-10-20.log` (1 baris assertion GTK QEMU pasca-boot, lihat baris "Hasil checker") |
| ISO yang di-boot: ukuran / SHA256 | **4.118.528 B** / `FACA92F4E1E92B2EE5EB8D2E931C0B1A64DF9C2035A308529E69D4E5128C8355` (build T2 di tip main `bb4a9df`; SHA256 **hanya sah untuk build ini** — ISO tidak byte-reproducible) **[KOREKSI APPEND-ONLY PHASE-7 T1, 2026-10-21: kalimat terakhir itu kini hanya berlaku untuk build pra-T1. Sejak T1, build ISO kanonik reproducible per-platform, jadi SHA256 build ulang di host yang sama tidak lagi berubah-ubah; biner yang di-boot pada baris di atas tetaplah yang ter-hash `faca92f4…` dan tidak di-rebuild]** |
| Kategori bukti yang bertambah | **VERIFIED-ON-VM** dengan observasi visual. **VERIFIED-ON-CI tetap langkah [1]–[2]. VERIFIED-ON-HARDWARE tetap 0 item.** |
| Harness | `scripts/g9_acceptance_run.ps1` — fail-closed: exit 1 pada timeout 180 s, crash, atau proses QEMU berhenti; tidak ada jalur "PASS" tanpa kedua string di serial log |

---

# BAGIAN RIWAYAT — v1.0.1 (2026-10-17)

> Teks di bawah adalah catatan rilis **v1.0.1** apa adanya (dipertahankan untuk jejak audit). **Awas:** beberapa kalimat di §3 bagian ini memakai istilah "Fully resolved" yang **tidak lagi sesuai** kategori bukti kanonik saat ini — lihat koreksi di §3.1. Sumber kebenaran register = `audit/asl-core-kernel/SECURITY_FINDINGS.md`.

**Release Version:** `v1.0.1`  
**Date:** 2026-10-17  
**Architecture Authority:** `asl_core.md` (150 Silicon Platforms)  
**Governing Standard (label historis):** DO-178C DAL-A / ARINC 653 Integrated Modular Avionics (IMA)  

---

### 0.6 PHASE-7 (mulai 2026-10-21) — status di atas rilis v1.1.0
* Rilis produk tetap **v1.1.0** (tag annotated `90954ce` -> peel `7104814`). PHASE-7 berjalan di branch `feature/phase7` (base `6623dd8`) dan **satu PR (#4)**; `main` tidak boleh menerima direct push lagi, jadi semua bukti fase ini masuk lewat PR.
* **T0 selesai (commit `PHASE-7-0`, docs/evidence-only, nol `.rs`):** proteksi Opsi B dipasang + diverifikasi GET; ekstrak log mentah run `39444157361` masuk repo lewat PR (pertama kalinya bukti hosted masuk lewat pipeline baru); hitungan run direkonsiliasi ke **14** dengan **tiga** tingkat bukti; 13 berkas `.log` scratch tak-ter-track di `Analysis/reports/` diklasifikasi dengan bukti byte/line — 9 dihapus (7 dupleks byte-identik terbukti `cmp`, 1 tersimpan penuh di korpus ter-commit, 1 murni bungkus PowerShell), 4 disahkan sebagai baseline fase (inventaris nama test pra-T3 + transkrip xorriso pra-T1 + serial QEMU unik). Nol byte isi hilang tanpa dicatat.
* Keterbatasan yang **masih terbuka** dan jadi sasaran fase ini: ISO tidak byte-reproducible (T1), coverage `asl-storage`/`asl-bootloader`/`asl-kernel-core-secondary` belum terukur (T2), penamaan fungsi test M-1 (T3), banner kernel `v1.0.2` di `lib.rs:1126` (T4, butuh otorisasi eksplisit owner + run berjendela ulang). **[STATUS PHASE-7 T1, 2026-10-21: butir pertama (ISO reproducible per-platform) sudah ditutup di T1 — lihat bullet T1 di bawah; tiga butir lainnya masih terbuka sesuai jadwal.]** **[STATUS PHASE-7 T2, 2026-10-21: butir kedua (coverage tiga crate terukur) ditutup di T2 dengan baseline terukur + job CI non-blocking; dua butir tersisa (T3 rename test M-1, T4 banner + run berjendela) masih terbuka.]** **[STATUS PHASE-7 T3, 2026-10-21: butir ketiga (penamaan fungsi test M-1) ditutup di T3 dengan 8 rename hasil inventaris yang disetujui pemilik - nol asersi berubah, G4 direplikasi pada tree rename, roster dicocokkan ke baseline ter-commit; satu butir tersisa (T4 banner + run berjendela), ditambah T5 closeout dan merge PR #4.]**
* **T1 selesai (commit `[PHASE-7-1]`, perubahan jalur build + docs/evidence, nol `.rs` dan nol `Cargo.*`):** kriteria exit tercapai dan **terukur** — dua build bersih pada host+platform sama menghasilkan ISO SHA256 identik `9cd49028d8b1b9b70d9316c9410a2902f20673cbb6c0ca5836dfe5808cc8e8f2` (4.118.528 B, `cmp` 0 byte berbeda); jalur `SOURCE_DATE_EPOCH=1700000000` juga berpasangan identik (`6be74c35…`), membuktikan pin bekerja lewat env bukan kebetulan. Satu berkas berubah: `scripts/build_kernel.ps1` (aksi `iso`). Penemuan pengukuran: sumber nondeterminisme ada **dua** — stempel waktu xorriso **dan** GUID GPT acak dari `limine bios-install` (144 byte berbeda pada 12 run, seluruhnya di struktur GPT). Image ter-pin tetap boot di QEMU 10.2.50 (`M6=True shell=True crash=False`, serial 55 baris, stderr 0 baris) — dikategorikan **VERIFIED-ON-VM smoke setara langkah [3/4], BUKAN run penerimaan G9**; G9 PHASE-7 dijadwalkan di T4. Gerbang G4 diulang pada tree ini: 30 suite **172/0**, release **0 warning / 0 error**, ELF 243.568 B. Yang **tidak** disentuh: `scripts/test_hv2_stack_overflow_qemu.ps1` (jalur ISO tersuntik non-kanonik, masih non-reproducible), `CHECKLIST_STATE.json`, artefak bukti pra-T1. Ratifikasi keputusan + batas dinyatakan di `Analysis/reports/phase7_t1_iso_reproducible_2026-10-21.md` §5, fault log entri #16.
* **T1 susulan `[PHASE-7-1b]` (docs-only, 2026-10-21):** dua run hosted atas commit T1 `eaea57c` (`39491506434` push + `39491517474` pull_request) **hijau** — syarat "CI merah = STOP" (G5) tidak terpicu; log mentahnya diekstrak dan di-commit bersama empat ekstrak branch fitur yang tertunda, sehingga tingkat bukti tertinggi menjadi 14 dari 21 run. Satu kekeliruan angka dikoreksi append-only: transkrip bukti T1 adalah 122 baris (terukur `wc -l`), bukan 123 seperti yang dikutip commit `eaea57c`; ratifikasi fault log entri #17.
* **T2 (coverage terukur + job CI non-blocking, 2026-10-21, satu berkas workflow + docs/evidence — nol `.rs`, nol `Cargo.*`):** celah "coverage belum terukur" ditutup dengan angka, bukan klaim. `cargo llvm-cov 0.9.1` (tooling host, di-install agen **atas izin eksplisit pemilik**; bukan dependency crate sehingga G1 utuh) pada `asl-storage` + `asl-bootloader` + `asl-kernel-core-secondary`, `--lib`, target host, rev `489d4ee`: **regions 87,72%** (6.027/740 missed), **functions 80,89%** (225/43), **lines 86,82%** (3.718/490); **branch TIDAK DIUKUR** (toolchain stable). Per crate regions/lines: bootloader 91,75/91,37%, kernel-core-secondary 91,99/92,71%, storage 87,08/85,83%. Run kedua pada rev yang sama → **13 baris tabel byte-identik**. Job `coverage` **non-blocking dua lapis** (`continue-on-error: true` + tidak ada di `required_status_checks.contexts = ["test-and-build"]`) dengan ambang advisory `--fail-under-lines 80` yang **ditetapkan setelah** baseline dan yang mekanisme diuji (exit 0 pada 80, exit 1 pada 90; versi ini tidak mencetak pesan saat ambang gagal, jadi penanda pelanggaran adalah exit code). Batas yang dinyatakan terang: angka ini "baris berkas yang pernah dijalankan" dan **bukan** "logika produksi yang teruji" (modul uji berada di dalam `lib.rs` yang sama), hanya tiga crate (tidak ada angka workspace-wide), **59 test pada 3 suite** bukan pengganti gerbang G4 **172 test pada 30 suite**, dan tidak ada dasar klaim MC/DC untuk tangga DAL-C. Gerbang G4 **diulang lokal pada tree commit ini sebelum push** dan tetap hijau: `cargo test --workspace --lib` = 30 suite **172 passed / 0 failed** (exit 0), dan release `x86_64-unknown-none` **setelah `target/x86_64-unknown-none/release` dihapus** = 13 baris `Compiling`, **0 warning / 0 error**, ELF 243.568 B dengan SHA256 identik dengan biner sebelum dibersihkan. Bukti: `Analysis/reports/coverage_baseline_t2_2026-10-21.log` (233 baris ASCII, memuat keluaran mentah 99 baris) + `Analysis/reports/phase7_t2_coverage_2026-10-21.md` + fault log entri #18. Empat ekstrak CI yang tertunda ikut ditutup (rantai hijau terukur **25** run; ekstrak ter-commit **18**). **[PHASE-7-2b, 2026-10-21 — konfirmasi hosted:]** dua run atas commit T2 (`39498246825` push, `39498253429` pull_request @ `60ef58a`) terukur **hijau dengan dua job** — gerbang tidak berubah dan coverage advisory lolos di Linux dengan angka identik baseline host (detail dan batasnya di `Analysis/reports/phase7_t2_coverage_2026-10-21.md` §9) — sehingga rantai terukur menjadi **27** run hijau dan ekstrak ter-commit **20**. `CHECKLIST_STATE.json` tidak disentuh.
* **T3 (rename semantik fungsi test M-1, 2026-10-21, TIGA berkas `.rs` berubah - total 8 baris, semuanya hanya identifier `fn`; NOL asersi; NOL `Cargo.*`; `CHECKLIST_STATE.json` tidak disentuh):** scope ditetapkan pemilik lewat pertanyaan eksplisit (8 rename hasil inventaris read-only 59 test pada tiga crate lingkup T2), karena temuan M-1 hanya ada di prompt induk dan tidak terdefinisi di repo. Nama baru dibuat berdasarkan apa yang sebenarnya diassert - contoh terukur: `test_ata_timeout_and_error_handling` hanya menguji field default konstruktor (jadi `test_ata_pio_driver_default_fields`), `test_raid1_member0_failure_behavior_symmetric` tidak memiliki sisi simetris (fault hanya di member 0; jadi `…_primary_member_write_failure_degrades_volume`), dan `test_raid_metadata_reservation_and_lba0_protection` menguji 301 baris yang juga menjaga jalur update metadata (jadi nama baru menyebut `update_guards`). Urutan gerbang sesuai pilihan pemilik: lokali dulu, commit+push, ekstrak di `3b`. Gerbang G4 pada tree rename: 30 suite **172 passed / 0 failed** (exit 0) dan release dari-nol **13 `Compiling`**, **0 warning / 0 error**; ke-172 test cocok dengan baseline ter-commit sebagai himpunan dan sebagai multiset per-suite, dengan selisih tepat 8 nama lama / 8 nama baru. TEMUAN BARU yang menggugat asumsi rencana saya: rename di balik `#[cfg(test)]` mengubah SHA256 ELF (`ee1274be…` -> `9609ab8b…`) dan SHA256 ISO (`9cd49028…` -> `f7dd6eca…`) walau **muatan yang di-boot identik** - 6.193 byte berbeda semua di luar keempat `PT_LOAD`, `.text` 142.917 B identik byte, build kontrol pada tree pra-rename mengembalikan `ee1274be…` tepat, dan tiga build pada tree rename menghasilkan hash yang sama. Angka hash karena itu dipakai sebagai **sidik jari per-tree**: T4 dan T5 wajib mengukur ulang, bukan mewarisi. Ratifikasi: `ACCOUNTABILITY_FAULT_LOG.json` entri #20; rinci: `Analysis/reports/phase7_t3_renames_2026-10-21.md`. Belum terukur: run hosted atas commit T3 (dan dua run `adcd250` yang tertunda) - ditutup di `3b`/T5.
* **T4 (banner versi v1.1.0 + run penerimaan G9-lite, 2026-10-21, SATU berkas `.rs` berubah - 5 baris string, NOL `Cargo.*`, `CHECKLIST_STATE.json` tidak disentuh):** kontrak `.rs` PHASE-7 hanya mengizinkan "satu baris banner versi", tetapi pengukuran menemukan `v1.0.2` pada **ENAM** baris `asl-kernel-core/src/lib.rs` dengan **lima** di antaranya dicetak ke keluaran artefak yang di-boot; scope diangkat ke pemilik dan jawabannya **"5 string tampil, komentar tetap"** (ubah 1126/1145/1150/1233/1822, pertahankan komentar 1287) - perluasan otorisasi tertulis, entri #22. Suntingan diverifikasi byte-level (`git diff --numstat` 5/5 satu berkas; panjang berkas tetap 119.159 B; SHA256 `fe151dc8...` -> `6fa89483...`; CRLF utuh). G4 diulang: 30 suite **172/0**, release dari-nol 13 `Compiling` / 0 warning / 0 error / `Finished` 4,30s. Sidik jari per-tree diukur ulang sesuai aturan entri #20/#21: ELF Windows 243.568 B / `3c9c4ee9...`, ISO 4.118.528 B / `da5b91f9...` (dua invokasi `cmp` byte-identik; ELF di dalam ISO = ELF hasil build). **Run G9-lite berjendela** (`scripts/g9_lite_t4_run.ps1`, tanpa `-display none`, disaksikan pemilik) PASS dengan gerbang versi fail-closed: M6 + `ASL-OS>`, `v1.1.0` = 2, `v1.0.2` = 0, stderr 0 baris; diff serial vs bukti G9 2026-10-20 = tepat dua baris versi. Commit ini sekaligus membawa dua ekstrak yang menutup utang `[PHASE-7-3b]` (`ci_hosted_39508817039`, `ci_hosted_39508823480` @ `9d2ae57`, dua job hijau, angka identik karena tree `.rs` tidak bergerak). Belum terukur: run hosted atas commit T4 - ditutup di commit berikutnya (T5).
* **T5 (closeout tip + merge PR #4, 2026-10-21, docs/evidence-only - nol `.rs`, nol `Cargo.*`, `CHECKLIST_STATE.json` tidak disentuh):** gerbang dibaca ulang di tip dan hasilnya sama: `cargo test --workspace --lib` = 30 suite **172 passed / 0 failed** (exit 0, 21 baris warning profil test), release **dari-nol** = 13 baris `Compiling`, `Finished` 5,70s, **0 warning / 0 error**. Sidik jari tree final diukur ulang, bukan diwarisi: ELF Windows **243.568 B** SHA256 `3c9c4ee9c0912339...`; ISO **4.118.528 B** SHA256 `da5b91f95cd10ed4...` dari **dua invokasi** yang byte-identik, `EFI PART` offset 512, Disk GUID `e181e879-31ec-3d41-a200-b4997a320a0d`, kepala 128 B ELF hadir tepat satu kali di dalam ISO. Dua ekstrak menutup utang run atas `[PHASE-7-4]` (`39511692285` push, `39511696696` pull_request @ `d2f63b7`): keduanya **dua job** hijau dengan angka identik (30 suite / 172 / 0, 13 `Compiling`, 0 warning / 0 error, ELF Linux 243.568 B, tabel coverage 13 baris ber-SHA256 sama dengan empat ekstrak sebelumnya) - dan tree `.rs` commit itu memang hanya mengubah 5 baris string pada satu berkas yang tidak diinstrumentasi coverage. Rantai terukur: **35** run `asl-ci-minimal` success (14 rantai `main` + 21 `feature/phase7`), **28** berkas ekstrak ter-commit, **7** run masih tanpa ekstrak (daftar lengkap di laporan; angka 28 tidak berarti "semua run diekstrak"). Merge PR #4 memakai **merge commit dua-parent** (`gh pr merge 4 --merge`), tanpa squash/rebase, branch dipertahankan. Tiga hal yang baru bisa diukur SESUDAH merge - hash merge commit, GET proteksi pasca-merge, dan ekstrak run atas tip `main` - dinyatakan sebagai utang commit berikutnya, bukan sebagai pekerjaan selesai. Nol entri fault log baru (tidak ada klaim lama yang dibatalkan). Bukti: `Analysis/reports/phase7_t5_closeout_2026-10-21.md`, `Analysis/reports/t5_closeout_measurements_2026-10-21.log`.
* **T5 tertutup pasca-merge (`PHASE-7-5b`, 2026-10-21, docs/evidence-only - nol `.rs`):** merge commit dua-parent `c35d09a` (orang tua `6623dd8` + `2906e41`, tanpa squash/rebase, branch tidak dihapus, tree tip main identik dengan tip branch) + GET proteksi pasca-merge identik dengan sebelum merge + tiga ekstrak run (`39515248386`, `39515252055` atas `2906e41`; `39515542430` atas tip main) = ketiga utang §6 closeout T5 lunas. Rantai hosted terukur 38 run success (0 bukan-success), berkas ekstrak ter-commit 28 -> 31, backlog 7 run tanpa ekstrak dinyatakan terang. Angka gerbang ketiga run identik dengan tree [PHASE-7-4] karena tree `.rs`-nya memang tidak bergerak (terukur `git diff --numstat d2f63b7 2906e41 -- *.rs` kosong). Kelas bukti VERIFIED-ON-CI + VERIFIED-ON-HOST.
* Bukti: `Analysis/reports/phase7_t0_protection_2026-10-21.md`, `Analysis/reports/phase7_t0_hygiene_2026-10-21.md`, `Analysis/reports/ci_hosted_39444157361_2026-10-20.log`, `Analysis/reports/ci_hosted_39486017207_2026-10-20.log` (run branch fitur pertama; ekstrak-nya masuk repo lewat PR, bukti fungsional bahwa pipeline baru bekerja).

## 1. HIGHLIGHTS & DELIVERABLES (v1.0.1)

ASL Core Kernel v1.0.1 delivers live Linear Framebuffer hardware graphics rendering, authentic bare-metal hardware telemetry extraction (without dummy data), and verified execution across extreme low-memory virtualization environments (down to 4 MB RAM) on Oracle VirtualBox and host silicon.

### Key Capabilities Verified:
1. **Live Graphical Linear Framebuffer (VBE / GOP 1024x768x32-bpp):**
   - High-performance Linear Framebuffer console engine (`FbConsole`) rendering 8x16 bitmap raster fonts directly on screen.
   - Official ASL ASCII Art banner, bilingual greeting, and colored operational badges rendered directly to the hardware monitor display (`Analysis/reports/asl_vm_screen.png`).
2. **Authentic Hardware Telemetry Extraction (Zero Dummy Data):**
   - **Installed Memory:** Computed dynamically from physical Limine handover descriptors and CMOS hardware ports `0x70`/`0x71`. Verified detecting exact motherboard RAM allocations (tested dynamically at **64 MB** and **4 MB RAM** without recompilation).
   - **CPU Architecture & Brand:** Extracted directly from host silicon via x86 assembly `CPUID` instruction leaves `0x80000002`..`0x80000004` (e.g., `Intel(R) Core(TM) i5-8500 CPU @ 3.00GHz`).
   - **Deterministic CPU Load:** Calculated precisely from ARINC 653 Core Partition slot ratio (20,000 µs slot / 100,000 µs major frame = **20%**).
3. **Limine Protocol Response Pipeline Hardening:**
   - Linker script segment (`limine_requests`) configured with writable `FLAGS(6)` permissions and 4096-byte page alignment.
   - Limine request structures declared with volatile memory semantics (`core::ptr::read_volatile`), guaranteeing immediate population of Memmap, Kernel Address, HHDM, and Framebuffer response pointers.
4. **Direct Runtime Telemetry (Milestones M1 through M6):**
   - **M1:** Limine Entry Stub execution via assembly trampoline.
   - **M2:** Memory map parsing and physical boundary sanitization.
   - **M3:** Control handover to ASL microkernel core entry (`_asl_kernel_entry`).
   - **M4:** Deterministic Buddy Allocator and heap initialization.
   - **M5:** ARINC 653 Spatial Partition Vault and Major Frame Scheduler initialization with verified initial deterministic tick advance.
   - **M6:** Clean transition into the hardware `hlt` safe idle loop.
5. **Multi-Crate Microkernel Architecture & Host Testing:**
   - 17 member crates compiling cleanly under Rust `#![no_std]`.
   - 45 automated unit tests validating boundary arithmetic, memory window isolation, scheduler cyclic timeframes, IOMMU DMA address translation, cacheline bounce buffers, and slab allocation.
6. **Bootable Hybrid Avionics ISO:**
   - Mastered with `xorriso` and Limine v8.x hybrid BIOS/UEFI boot stages (`asl-kernel/target/asl-core-kernel.iso`, 3,954,688 bytes).
   - Validated running in headless and interactive GUI Oracle VirtualBox VM `ASL`.

---

## 2. HARDWARE & RUNTIME REQUIREMENTS (v1.0.1)

Based on actual verified runtime metrics:

### Minimum Hardware Requirements (Bare-Metal / VM):
- **CPU Architecture:** x86_64 compatible processor (Intel 64 or AMD64) with Long Mode and PAE support.
- **Physical RAM (Minimum):** **4 MB RAM** (Kernel binary footprint is only ~70 KB; verified booting and idling stably at 4 MB RAM without page faults or OOM).
- **Physical RAM (Recommended):** **64 MB RAM** or higher.
- **Firmware / Boot Standard:** Legacy BIOS (El Torito CD-ROM boot) or UEFI 64-bit with GOP / VBE framebuffer support.
- **Display Resolution:** Minimum 800x600 (recommended 1024x768 at 32-bpp true color).
- **Storage / Media:** CD-ROM / DVD-ROM ISO drive or USB Flash Drive (minimum 8 MB storage).

### Host Development & Build Requirements:
- **Operating System:** Windows 10/11 64-bit or Linux x86_64.
- **Compiler:** Rust 1.80+ (toolchain `x86_64-pc-windows-msvc` and target `x86_64-unknown-none`).
- **ISO Mastering Utilities:** `xorriso` (v1.5.0+) and Limine v8.x binary (`limine.exe`).
- **Hypervisor for Testing:** Oracle VirtualBox (GUI or headless) or QEMU (`qemu-system-x86_64`).

---

## 3. REMEDIATION & FINDINGS STATUS

- **DMA-CACHE-01:** Fully resolved via `asl-hal::cache::IsolatedBounceBuffer` with 64-byte alignment enforcement.
- **DMA-ADDR-01:** Fully resolved via `asl-hal::dma_space::IommuTranslationSpace` with memory window checksum verification.
- **ALIGN-01:** Fully resolved via 64-byte aligned `DmaPacketDescriptor` structures.
- **ATOMIC-SPARC-01:** Fully resolved via lock-free split-counter CAS emulation.
- **REAL-TELEMETRY-01:** Fully resolved in v1.0.1; zero dummy data across all status reporting badges.

### 3.1 KOREKSI KATEGORI (dibuat saat rilis v1.1.0 — yang di atas adalah teks historis)
Register kanonik = `audit/asl-core-kernel/SECURITY_FINDINGS.md` + `Analysis/reports/QODER_FINAL_REPORT.md` §3. Istilah "Fully resolved" di §3 **tidak** boleh dibaca sebagai "terverifikasi pada hardware".

| Temuan | Klaim historis v1.0.1 | Status kanonik 2026-10-20 | Bukti |
|---|---|---|---|
| `DMA-CACHE-01` | "Fully resolved" | **PARTIAL-MITIGATED (CODE)** — jalur bounce `BounceAddressSpace::stage` ada & teruji host; barrier cache HW riil + zero-stale-read **belum** | `SECURITY_FINDINGS.md` §2 rekap |
| `DMA-ADDR-01` | "Fully resolved" | **VERIFIED-ON-VM** (PHASE-5B QM-01, QEMU q35 `intel-iommu`) — **BUKAN** VERIFIED-ON-HARDWARE; konfirmasi board fisis masih terbuka | `Analysis/reports/qm01_vtd_serial_2026-10-20.log` |
| `VT-D-DRV-01` | (belum ada di dokumen ini) | **VERIFIED-ON-VM** (driver VT-d minimal lulus smoke VM); status hardware-fisis **PENDING** | entri register + ADR-002 §5 |
| `ATOMIC-SPARC-01` | "Fully resolved" | **OPEN** — WCET/atomics SPARC belum terukur (butuh TSIM3/GRMON3) | `SECURITY_FINDINGS.md` |
| `ALIGN-01` | "Fully resolved" | **CLOSED** (sesuai rekap 12 CLOSED) | rekap register |
| `DA-07` / HV-2 | (belum ada di dokumen ini) | **VERIFIED-ON-VM** — guard page + `#PF` di IST1, latch DR FSM `Armed→Recovery` reason=3, safe halt; **screenshot tidak tersedia** untuk bukti lama | `Analysis/reports/hv2_stack_overflow_serial_2026-10-20.log`, `REMEDIATION_PLAN.md` §2/§5 |
| `REAL-TELEMETRY-01` | "Fully resolved" | Tidak terdaftar sebagai entri di register 16 temuan; jalur tulis framebuffer kini **divalidasi vs memmap** (kebijakan B1) dan M6 tercapai ON-VM — klaim "zero dummy data" tidak diuji ulang terhadap board fisis | PHASE-2 di `QODER_FINAL_REPORT.md` §1/§5 |

**Jumlah item `VERIFIED-ON-HARDWARE` pada rilis ini = 0.** Rilis ini tidak menyatakan sertifikasi; status proses = **DO-178C-aligned, anak tangga DAL-C** (ADR-002).
