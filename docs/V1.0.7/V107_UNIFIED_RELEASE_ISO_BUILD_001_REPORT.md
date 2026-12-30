# V107-UNIFIED-RELEASE-ISO-BUILD-001
## Unified Release ISO Build & Static Verification Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Output ISO:** `C:\asl-v1.0.7\asl-kernel\target\asl-core-kernel-v1.0.7-unified.iso`  
**Output Size:** `4,976,640 bytes` (`2,430` sectors)  
**Output SHA-256:** `C5F4B1356ED71B851C970157BF2F0FBA583B60F01585C40782757828D625265F`  
**RAM Baseline:** EXACTLY 4 MB (`-m 4M` for BIOS/Limine; `256 MB` for UEFI/OVMF)  
**Final Verdict:** **`PASS — UNIFIED ISO BUILT AND STATICALLY VERIFIED`**

*(A PASS does NOT constitute release publication approval or runtime verification of the new ISO.)*

---

## 1. Mission Authorization & Preservation Confirmation

- **Authorized:** Packaging-only staging and generation of `target/asl-core-kernel-v1.0.7-unified.iso` using the exact existing production binaries (`M032`, `M036`, `Secondary`).
- **Not Authorized / Not Performed:** Rust source edits, test edits, Cargo manifest/lockfile edits, binary rebuilds, Git operations, publication, or overwriting `asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso`.

## 2. Input Production Binary Identity Verification (Pre-Build)

| Artifact | Path | Size (B) | SHA-256 | Match |
| :--- | :--- |---:| :--- | :--- |
| `M032` Primary ELF | `target/efi_m032_cargo/x86_64-unknown-none/release/asl-kernel` | 527,184 | `56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC` | **TRUE** |
| `M036` Stage-1 | `target/stage1_m036_cargo/x86_64-unknown-uefi/release/BOOTX64.efi` | 9,728 | `934BEF1C9CB395F2237E01747B2905E0BAABC8FE34CDD854989BDD35E2682587` | **TRUE** |
| `Secondary` Dual-Role | `asl-kernel/asl-secondary-bin/target/x86_64-unknown-none/release/asl-secondary-kernel` | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` | **TRUE** |

## 3. Toolchain, Staging & Exact Packaging Command

- **Tool:** `GNU xorriso 1.5.2` (`C:\Windows\system32\xorriso.exe`)
- **Staging Dir:** `C:\asl-v1.0.7\asl-kernel\target\unified_iso_m039_stage` (isolated, mission-specific)
- **Exit Code:** `0` (`2430 sectors`, `18 files added`)
- **Command:**
  ```powershell
  xorriso -as mkisofs -R -r -J -b boot/limine/limine-bios-cd.bin -no-emul-boot -boot-load-size 4 -boot-info-table -hfsplus -apm-block-size 2048 --efi-boot boot/limine/limine-uefi-cd.bin -efi-boot-part --efi-boot-image --protective-msdos-label "/cygdrive/c/asl-v1.0.7/asl-kernel/target/unified_iso_m039_stage" -o "/cygdrive/c/asl-v1.0.7/asl-kernel/target/asl-core-kernel-v1.0.7-unified.iso"
  ```

## 4. Post-Build Static Verification (`7z l`)

| Internal ISO Path | Size (B) | Role |
| :--- |---:| :--- |
| `EFI\BOOT\BOOTX64.EFI` | 9,728 | `M036` Stage-1 Supervisor |
| `EFI\BOOT\LIMINE.EFI` | 385,024 | Limine UEFI bootloader |
| `boot\asl-kernel.elf` | 527,184 | `M032` Production Primary ELF |
| `boot\asl-secondary-kernel.elf` | 41,528 | `Secondary` Dual-Role ELF |
| `apps\hello-userspace` | 256 | Ring 3 baseline ELF |
| `boot\limine\limine-bios-cd.bin` | 26,624 | Limine BIOS CD boot |
| `boot\limine\limine-bios.sys` | 339,788 | Limine BIOS stage |
| `boot\limine\limine-uefi-cd.bin` | 3,145,728 | Limine UEFI El Torito image |
| `boot\limine.conf` & `boot\limine\limine.conf` | 209 | BIOS/UEFI entries (Primary + Secondary Recovery) |
| `README.md`, `RELEASE_NOTES_V1.0.7.md`, `LICENSE` | 9,849 / 6,632 / 35,823 | Release docs & license |
| `[BOOT]\1-Boot-NoEmul.img` / `[BOOT]\2-Boot-NoEmul.img` | 2,048 / 3,145,728 | BIOS & UEFI El Torito boot entries |

- **M038 diagnostic contamination:** **NONE.**
- **Historical baseline ISO (`ring3-reloc-fix-test.iso`):** **UNTOUCHED.**
- **Runtime testing of new unified ISO:** **NOT YET RUN** (awaiting separate user authorization for BIOS `4 MB` and UEFI `256 MB` boot verification).

## 5. Preservation Attestation

- No Rust source, test source, Cargo manifest/lockfile, production binary, firmware, screenshot, serial log, or historical ISO modified.
- No Git operations performed; `C:\asl` untouched; `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.

## 6. Recommended Next Roadmap Operation

Separately authorize runtime validation of `target/asl-core-kernel-v1.0.7-unified.iso` (BIOS/Limine `4 MB` Primary + Secondary Recovery, and UEFI/OVMF `256 MB` `M036` → `M032` handoff).
