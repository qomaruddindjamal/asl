# ASL Kernel v1.0.7

**ASL Kernel** adalah **Microkernel** bare-metal `#![no_std]` berbahasa Rust untuk arsitektur `x86_64-unknown-none` dengan bootloader Limine, mengadopsi prinsip **IMA / ARINC 653** dan **AFDX-style IPC (ARINC 664)** (DO-178C-aligned, *bukan* klaim sertifikasi).

> **Urutan Rilis Wajib (`v1.0.3 → v1.0.4 → v1.0.5 → v1.0.6 → v1.0.7`):**
> - **v1.0.3** — Rilis sebelumnya ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.3)).
> - **v1.0.4** — Rilis resmi sebelumnya ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4)).
> - **v1.0.5** — Resmi dirilis ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.5)).
> - **v1.0.6** — Rilis resmi sebelumnya ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.6), tag `v1.0.6` @ `7ac2e92`).
> - **v1.0.7** — **Versi development / release candidate saat ini** (menunggu otorisasi publikasi terpisah; belum dipublikasikan ke GitHub Release).

---

## What's New in v1.0.7 (Verified)
- **Live Ring 3 / CPL3 Execution (`-m 4M` BIOS/Limine):** Pemuatan eksternal `ELF64 ET_EXEC`, validasi `PT_LOAD`, mapping kode `USER/RX`, stack `USER/RW/NX`, isolasi `GS`, dan perbaikan relokasi alamat fisik Limine (`V107_RING3_LIVE_001_REPORT.md`).
- **Ring 3 Syscall Contract & Supervisor Isolation (`-m 4M` BIOS/Limine):** `SYS_EXIT`, `SYS_WRITE`, `SYS_YIELD` (`4 == 0`), `SYS_GETPID` (`8 == 1`), penolakan syscall tercadang (`3, 5, 6, 7 == -3`), serta proteksi halaman supervisor (`0xFFFFFFFF80100000`) dengan penangkapan `#PF` CPL3 (`VECTOR=0x0E`, `ERROR=0x05`) ke Controlled Halt (`cli; hlt`).
- **Secondary Kernel Dual-Role & Live Exceptions:** Standalone `asl-secondary-bin` (`41,528 B`) mendukung **Recovery Mode** (`ASL-SEC-RECOVERY>`, terverifikasi di BIOS/Limine `4 MB`) dan **Replacement Mode**, serta handler eksepsi live `#DE`, `#GP`, dan `#PF + CR2` (`V107_SECONDARY_LIVE_EXCEPTION_VALIDATION.md`).
- **Stage-1 Boot Supervisor & Recovery Lifecycle (UEFI/OVMF `256 MB`):** Aplikasi UEFI `BOOTX64.efi` (`M036`, `9,728 B`) dengan verifikasi `SHA-256` Primary ELF, deteksi missing/corrupt, state NV persisten `ASL_BOOT_STATE`, dan siklus pemulihan eksplisit (`S1–S5, S7, S9, R1–R11` PASS).
- **EFI Runtime Services Identity Mapping (UEFI/OVMF `256 MB`):** Mapping identitas fisik `0x745` halaman (`VA == PA`, `WB` untuk RAM, `UC` untuk MMIO, `US=0`) sebelum startup AP, `IA32_PAT = 0x0000010500070406`, `T1–T4` (`SetVariable`/`GetVariable` + persistensi reboot), `ResetSystem(EfiResetCold)`, dan validasi batas `[rt_code_start, rt_code_end)` (`M023–M034`).
- **Diagnostic Panic-to-Secondary E2E (`M038`, UEFI/OVMF `256 MB`):** Rantai penuh Primary panic → `FLAG_PRIMARY_FAILED` → cold reset → Stage-1 → `ASL-SEC-RECOVERY>` terverifikasi menggunakan artefak diagnostik terisolasi `M038` (terpisah dari produksi `M032`/`M036`).
- **AHCI DMA Read/Write (`V107-STOR-AHCI-001`):** Implementasi dan validasi runtime DMA read/write pada QEMU `q35` (`PHASE-F-READ-DMA` dan `PHASE-G-WRITE-DMA` PASS).
- **Network Hardening & Stability (`V107-NET-HARDEN-001`):** Perbaikan antrean TX VirtIO-Net, kepemilikan perangkat, ARP, ICMP, IPv4/TCP, uji stabilitas runtime (`V107-NET-RUNTIME-STABILITY-VALIDATION-001-REPORT.md`), dan **52/52** regression test `asl-net` yang dipulihkan dari `889378c` (`protocol_peer_integration` `8/8`, `tcp_deterministic_reliability` `16/16`, `virtio_ring_invariants` `15/15`, `virtio_ring_lifecycle` `7/7`, `virtio_tx_queue_safety` `6/6`; `0 failed, 0 ignored, 0 filtered`; 1 warning `unused_assignments` di `asl-net/src/dns.rs:98`).
- **Cockpit Shell Prompt Fix (`V107-SHELL-PROMPT-001`):** Prompt Primary `ASL-KERNEL>_` terverifikasi pada boot BIOS/Limine `4 MB` (`V107_M038S4_BIOS_4MB_MINIMUM_RAM_REPORT.md`).

---

## Version-to-Version Comparison (`v1.0.6` vs `v1.0.7`)

| Area | v1.0.6 | v1.0.7 | Improvement |
|---|---|---|---|
| **Kernel Architecture & Core** | Hybrid Modular Microkernel baseline (`37/37` lib tests) | **Microkernel** (`43/43` `asl-kernel-core` lib tests; M032 ELF `527,184 B`) | Validasi `ET_EXEC` & relokasi fisik Limine |
| **Ring 3 / Userspace** | `LimineModuleRequest` + `ET_EXEC` validation only | Live CPL3 (`USER/RX`, `USER/RW/NX`, GS isolation), syscall `1..8`, supervisor `#PF` capture (`4 MB` BIOS/Limine) | Eksekusi userspace nyata & isolasi supervisor |
| **Storage (`asl-storage`)** | AHCI mock MMIO probing (`104/104`) | AHCI DMA Read/Write verified on QEMU `q35` | Transisi dari mock probing ke DMA nyata |
| **Networking (`asl-net`)** | Hardening + 389 fuzz inputs (`40/40`) | VirtIO-Net TX queue fix, device ownership fix, ARP/ICMP/IPv4/TCP runtime stability | Stabilitas runtime jaringan terverifikasi |
| **ASL Shell (`asl-cockpit-shell`)** | `v1.0.6` (`49/49 PASS`) | Prompt fix (`ASL-KERNEL>_`) terverifikasi pada BIOS/Limine `4 MB` | Perbaikan defect prompt double-underscore |
| **Secondary Kernel** | `14/14 PASS` parity | Standalone `asl-secondary-bin` (`41,528 B`), Dual-Role + live `#DE`/`#GP`/`#PF+CR2` | Recovery Mode BIOS `4 MB` & handler eksepsi live |
| **Stage-1 & EFI Runtime** | Belum tersedia | `BOOTX64.efi` (`M036`, `9,728 B`), `0x745` ID map, `T1–T4`, `ResetSystem`, `R1–R11` (OVMF `256 MB`) | Boot supervisor & fondasi failover |
| **Boot / Runtime Verification** | QEMU `q35` `-m 4M` | BIOS/Limine `-m 4M` (Primary & Secondary Recovery PASS); UEFI/OVMF `-m 256M` PASS | Bukti BIOS dan UEFI dipisahkan secara eksplisit |

---

## Hardware & Architecture Support
- **Implemented & Verified on Host (`VERIFIED-ON-HOST`):** Suite unit test `asl-kernel-core` (`43/43 PASS`), kompilasi release Primary `M032`, Secondary `asl-secondary-bin`, dan Stage-1 `M036`.
- **Verified in QEMU BIOS/Limine (`-m 4M`):** Primary Kernel (`ASL-KERNEL>_`), Secondary Recovery Mode (`ASL-SEC-RECOVERY>`, `2,460 KB` usable), Ring 3 live `ET_EXEC`, syscalls (`SYS_EXIT`, `SYS_WRITE`, `SYS_YIELD`, `SYS_GETPID`, reserved `-3`), dan supervisor `#PF` Controlled Halt.
- **Verified in QEMU UEFI/OVMF (`-m 256M`, `-smp 2`):** Stage-1 `M036` hash verification, `0x745` EFI Runtime ID map, `T1–T4`, `ResetSystem`, `S1–S5/S7/S9/R1–R11`, dan diagnostic panic-to-Secondary E2E (`M038`).
- **Verified on Physical Hardware (`VERIFIED-ON-HARDWARE`):** **`0 devices`**.
- **Planned / Not Yet Implemented:** Automatic CPL3 fault recovery (`v1.0.8+`), USB `xHCI`/HID (`v1.0.8`), Display/Audio (`v1.0.9`), Multi-ISA (`AArch64`, `RISC-V`) & IOMMU/hardware certification (`v1.1.0`).

---

## Verification & Build Instructions

> Catatan: Perintah di bawah adalah instruksi terdokumentasi; reproduktibilitas clean-room bit-for-bit belum diverifikasi secara independen pada misi dokumentasi ini.

```powershell
# Host unit test suite (asl-kernel-core)
cargo test -p asl-kernel-core --lib

# QEMU BIOS/Limine Ring 3 baseline test (exact 4 MB RAM)
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -vga std -m 4M -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso" -no-reboot
```

---

## Known Limitations
- **CPL3 Page Fault:** Menggunakan Controlled Halt (`cli; hlt` pada `asl-hal/src/x86_fault.rs:485`); pemulihan otomatis CPL3 dan kelanjutan Shell ditunda ke versi berikutnya.
- **Unsafe Legacy Helper:** `m3_3_user_fault_handler()` (`ctx.rip += 7`) berstatus **UNSAFE — DO NOT USE**.
- **UEFI/OVMF `4 MB`:** Uji UEFI/OVMF tepat `4 MB` tidak mencapai eksekusi Stage-1 terkonfirmasi (COM1 0 byte; akar penyebab belum terbukti). Bukti BIOS/Limine `4 MB` tidak digeneralisasi ke UEFI `4 MB`.
- **Normal Secondary BIOS `4 MB`:** Hanya **Secondary Recovery Mode** yang diuji pada BIOS/Limine `4 MB`; mode non-Recovery belum diuji terpisah.
- **Production Panic Trigger:** Binary produksi `M032` tidak memiliki pemicu panic eksternal runtime. Uji E2E panic-to-Secondary diverifikasi memakai artefak diagnostik terisolasi `M038` pada OVMF `256 MB`, bukan produksi `M032`.
- **Reproducibility:** Build clean-room bit-for-bit lintas host belum dibuktikan.
- **Physical Hardware:** `VERIFIED-ON-HARDWARE = 0 devices`.
- **Release ISO Identity:** ISO baseline `asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso` belum disetujui secara final sebagai ISO rilis produksi.
- **GitHub Remote:** Status remote GitHub belum diverifikasi; remote `origin` saat ini menunjuk ke workspace kanonik READ-ONLY `C:\asl` (jangan push ke `origin`).
- **User-Verified Evidence (BIOS/Limine `4 MB`):**
  - Primary Kernel: `docs/v1.0.7/evidence/ASL_V107_PRIMARY_4M_QEMU_SCREENDUMP.png` (`1024x768`, `10,225 B`, SHA-256 `250A0DFC2C118F14FC3363BCBCF29CD212F47D920279C9ED3950A4B490F618D5`, prompt `ASL-KERNEL>_`).
  - Secondary Recovery Kernel: `asl-kernel/target/v107_sec_recovery_user_verify_4m.log` (`612 B`, SHA-256 `FA5F9E703CE067D40F8D0D53D147D47E536E2C07D93144115050A9FAB6325B9E`, prompt `ASL-SEC-RECOVERY>`; layar VGA hitam karena output serial COM1-only).
  - Recovery Mode: Peran di dalam Dual-Role Secondary Kernel (`asl-secondary-bin`), bukan kernel/ISO ketiga terpisah (`V107_RECOVERY_MODE_USER_VERIFICATION_001_REPORT.md` tetap dipertahankan sebagai catatan historis).

---

## Release Assets (Proposed — Pending Publication Authorization)
Aset rilis produksi yang diusulkan (checksum terverifikasi di `SHA256SUMS.txt`; **belum dipublikasikan**):
- **Distribusi Utama (BIOS `4 MB` & UEFI `256 MB` langsung):** `target/asl-core-kernel-v1.0.7-unified.iso` (`4,976,640 B` / `4.75 MiB`, SHA-256 `C5F4B1356ED71B851C970157BF2F0FBA583B60F01585C40782757828D625265F`)
- **Distribusi Opsional (khusus pengawasan `M036` Stage-1 & fail-closed A/B/C):** `target/v107_esp_hello_module_fix.img` (`67,055,616 B` / `63.95 MiB`, SHA-256 `998604EF44BF4D89615A894EF94CF85825A5B8FEE16FA11D11FD3432ACBEB8B2`)
- **Binary Produksi:**
  - `target/efi_m032_cargo/x86_64-unknown-none/release/asl-kernel` (Primary ELF `M032`, `527,184 B`)
  - `target/stage1_m036_cargo/x86_64-unknown-uefi/release/BOOTX64.efi` (Stage-1 Supervisor `M036`, `9,728 B`)
  - `asl-kernel/asl-secondary-bin/target/x86_64-unknown-none/release/asl-secondary-kernel` (Secondary Dual-Role ELF, `41,528 B`)
  - `asl-kernel/target/iso_root/EFI/BOOT/BOOTX64.EFI` (`LIMINE.EFI`, `385,024 B`)
- **Dokumentasi:** `README.md`, `RELEASE_NOTES_V1.0.7.md`, `SHA256SUMS.txt`, `LICENSE`
