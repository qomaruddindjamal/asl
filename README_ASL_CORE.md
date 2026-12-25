# README_ASL_CORE

Dokumen ini merupakan ringkasan khusus untuk inti mikrokernel **`asl-kernel-core`** di dalam workspace `asl-kernel/`.

- **Dokumentasi Utama Proyek:** Lihat [`README.md`](README.md).
- **Arsitektur & Modul `asl-kernel-core`:**
  - `lib.rs` (86 baris) mengorkestrasi modul `serial`, `arch_x86`, `console`, `fault`, `shell_host`, `gate3d_suite`, `m33_suite`, `elf64`, `syscall_abi`, dan `tests`.
- **Status V1.0.3:** Modularisasi `M-A1` berstatus **COMPLETE**; `M-B1` (ELF64 & Ring 3) berstatus **PARTIAL** (unit test PASS, eksekusi live QEMU `NOT VERIFIED`).
- **Indeks Dokumentasi Resmi:** [`docs/MASTER/DOCUMENTATION_INDEX.md`](docs/MASTER/DOCUMENTATION_INDEX.md).

- **Latest Version:** `v1.0.5`
