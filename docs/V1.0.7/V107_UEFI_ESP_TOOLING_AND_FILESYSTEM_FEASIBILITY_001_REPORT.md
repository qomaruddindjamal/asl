# V107-UEFI-ESP-TOOLING-AND-FILESYSTEM-FEASIBILITY-001
## UEFI ESP Tooling & FAT32 Filesystem Feasibility Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Mission Type:** STRICT READ-ONLY FEASIBILITY INVESTIGATION  
**Final Verdict:** **`FEASIBLE — WITH EXPLICIT USER APPROVAL REQUIRED FOR CREATION METHOD`**

---

## 1. Read-Only Host Tooling Inventory

| Tool | Status | Path | Notes |
| :--- | :--- | :--- | :--- |
| `diskpart` | **FOUND** | `C:\Windows\system32\diskpart.exe` | Windows built-in (GPT + FAT32 VHD/VHDX) — **not executed** |
| `format` | **FOUND** | `C:\Windows\system32\format.com` | Windows built-in — **not executed** |
| `mountvol` | **FOUND** | `C:\Windows\system32\mountvol.exe` | Windows built-in — **not executed** |
| `qemu-img` | **FOUND** | `C:\Windows\system32\qemu-img.exe` | Can create raw/VHD images |
| `python` | **FOUND** | `C:\Python314\python.exe` | Python 3.14 available |
| `xorriso` | **FOUND** | `C:\Windows\system32\xorriso.exe` | ISO-9660 only (not FAT32) |
| `7z` | **FOUND** | `C:\Windows\system32\7z.exe` | Read-only archive listing/inspection |
| `mmd`, `mcopy`, `mkfs.fat` | **MISSING** | — | Not on PATH; WSL has no installed Linux distro |

## 2. FAT32 Validity & Recommended Image Size

- **FAT32 minimum valid volume size:** `33 MB`–`34 MB` (512-byte sectors, >= `65,525` clusters) per FAT32 spec; smaller volumes (e.g., `16 MB`) default to FAT16 unless forced.
- **Recommended size for `asl-core-kernel-v1.0.7-uefi-esp.img`:** **`40 MB` or `64 MB` FAT32** (comfortably valid FAT32 with ample headroom for the ~`964 KB` payload + `limine.conf` writes).

## 3. Raw FAT32 vs GPT ESP Comparison

| Option | Format | OVMF Boot Support | Windows Built-in Tooling |
| :--- | :--- | :--- | :--- |
| **Option A — GPT ESP Disk Image (`64 MB`)** | GPT + single FAT32 ESP partition (`EFI System Partition`) | Native OVMF boot via `-drive format=raw,file=...` | Possible via `qemu-img` + `diskpart` (requires Admin; **no software install needed**) |
| **Option B — Raw FAT32 Superfloppy (`64 MB`)** | Unpartitioned FAT32 image | Supported in QEMU via `-drive format=raw` or `vvfat` | Best built with `mkfs.fat` + `mtools` (currently missing) |

## 4. `M036` Volume-Selection Findings & Risks

- `asl-stage1-supervisor/src/main.rs` (`lines 335–557`) reads `\boot\asl-kernel.elf`, validates `\boot\asl-secondary-kernel.elf`, writes `\boot\limine.conf`, and chainloads `\EFI\BOOT\LIMINE.EFI` from the **same writable FAT volume** (`root`).
- **Risk:** In QEMU/OVMF, attach the ESP as the **only** writable FAT filesystem handle so `M036` cannot select a competing volume.

## 5. Proposed Next Action (Awaiting Explicit Approval)

No action has been executed. User decision is required to choose **one** specific next mission:
- **Choice 1 (No install):** Approve ESP creation using Windows built-in `diskpart`/`qemu-img` (`64 MB` GPT FAT32 ESP → `target/asl-core-kernel-v1.0.7-uefi-esp.img`) populated with `M036`, `LIMINE.EFI`, `M032`, and `Secondary`.
- **Choice 2 (Tooling install):** Separately approve installing `dosfstools`/`mtools` (or a WSL distro) to build a raw FAT32 image.
- **Choice 3 (Keep separate files):** Distribute the existing `M036` ESP directory files alongside `target/asl-core-kernel-v1.0.7-unified.iso` without creating a `.img`.

## 6. Preservation Attestation

- **Only file created:** `docs/v1.0.7/V107_UEFI_ESP_TOOLING_AND_FILESYSTEM_FEASIBILITY_001_REPORT.md`.
- No tools installed, no downloads, no ESP created/formatted/mounted, no binaries copied, no source/Cargo/ISO/Git mutations.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.
