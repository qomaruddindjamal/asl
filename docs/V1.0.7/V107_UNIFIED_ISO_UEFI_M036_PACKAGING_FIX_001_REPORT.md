# V107-UNIFIED-ISO-UEFI-M036-PACKAGING-FIX-001
## M036-First UEFI El Torito FAT Packaging Investigation Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**RAM Baseline:** EXACTLY 4 MB (`-m 4M` for BIOS/Limine; `256 MB` for UEFI/OVMF)  
**Final Verdict:** **`BLOCKED — EXISTING M036 BOOT CONTRACT CANNOT BE SATISFIED BY PACKAGING`**

---

## 1. Executive Summary

Investigation of `asl-stage1-supervisor/src/main.rs` and available host tooling identified **two hard blockers** preventing packaging-only generation of `target/asl-core-kernel-v1.0.7-unified-m036.iso`:

1. **Read-Only El Torito vs Writable `M036` Contract (`VERIFIED`):** `M036` (`write_limine_conf()` at line `335`) attempts to write `\boot\limine.conf` on its own boot FAT volume to switch between Primary (`PRIMARY_LIMINE_CONF`) and Secondary Recovery (`SECONDARY_LIMINE_CONF`). A read-only ISO-9660 El Torito FAT image **cannot** be written at runtime to switch configs on failover — `M036` is designed for a **writable FAT32 ESP**.
2. **Missing FAT Image Tooling (`VERIFIED`):** Host Windows PATH lacks `mkfs.fat`, `mkfs.vfat`, `mmd`, `mcopy`, and `mdir`; `wsl` has no installed Linux distributions. Per mission rules, no software was installed.

No new ISO was generated. Existing `target/asl-core-kernel-v1.0.7-unified.iso` (`C5F4B135...265F`) and historical baseline ISO remain byte-for-byte unchanged.

## 2. Verified `M036` Boot Contract (`asl-stage1-supervisor/src/main.rs`)

| Requirement | Line | Classification |
| :--- |---:| :--- |
| `EXPECTED_PRIMARY_SHA256` compiled into `M036` | `12` | **VERIFIED** |
| Writes `\boot\limine.conf` on boot FAT volume (`write_limine_conf`) | `335–375` | **VERIFIED** (requires writable volume to switch Primary/Secondary) |
| Checks & hashes `\boot\asl-kernel.elf` | `471–480` | **VERIFIED** |
| Validates `\boot\asl-secondary-kernel.elf` if Secondary selected | `518–523` | **VERIFIED** |
| Opens & chainloads `\EFI\BOOT\LIMINE.EFI` from same FAT volume | `526–557` | **VERIFIED** |

## 3. Preservation Attestation

- Existing `target/asl-core-kernel-v1.0.7-unified.iso` (`C5F4B135...265F`) and baseline ISO (`712201A8...9B0B`): **UNCHANGED**.
- Production binaries (`M032`, `M036`, `Secondary`), source files, Cargo files, firmware, original OVMF VARS: **UNCHANGED**.
- No Git operations performed; `C:\asl` untouched; `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.

## 4. Recommended Next Operation

Distribute the verified **BIOS/Limine + UEFI/Limine unified ISO** (`target/asl-core-kernel-v1.0.7-unified.iso`, `4,976,640 B`, `C5F4B135...265F`) alongside the separate **`M036` writable FAT32 ESP** package (`BOOTX64.efi` `M036` + `LIMINE.EFI` + `asl-kernel.elf` `M032` + `asl-secondary-kernel.elf`), which matches `M036`'s verified writable-ESP design **with zero code changes**.
