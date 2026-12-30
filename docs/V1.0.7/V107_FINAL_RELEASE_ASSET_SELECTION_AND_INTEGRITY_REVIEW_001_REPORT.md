# V107-FINAL-RELEASE-ASSET-SELECTION-AND-INTEGRITY-REVIEW-001
## Final Release Asset Selection & SHA-256 Integrity Review Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`, HEAD `7b661e805c282ee465f80f90a3b352d07d7d4767`)  
**Mission Type:** STRICT READ-ONLY RELEASE ASSET REVIEW  
**Final Verdict:** **`READY WITH CONDITIONS`**

---

## 1. Executive Summary

All **7/7** candidate artifacts match their verified SHA-256 digests and sizes byte-for-byte. Zero production artifacts are contaminated by `M038` diagnostics. Final release selection is ready as a **two-package distribution** (`BIOS Package` + `UEFI Package`), pending separate user authorization to update `SHA256SUMS.txt`, configure the true GitHub remote (not `C:\asl`), and execute commit/tag/push/release.

## 2. Verified Candidate Asset Inventory (7/7 `MATCH=True`)

| Asset | Path | Size (B) | Actual SHA-256 | Match | Role / Recommendation |
| :--- | :--- |---:| :--- | :--- | :--- |
| **`M032` Primary ELF** | `target\efi_m032_cargo\x86_64-unknown-none\release\asl-kernel` | 527,184 | `56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC` | **TRUE** | **INCLUDE** (Production) |
| **`M036` Stage-1 `BOOTX64.EFI`** | `target\stage1_m036_cargo\x86_64-unknown-uefi\release\BOOTX64.efi` | 9,728 | `934BEF1C9CB395F2237E01747B2905E0BAABC8FE34CDD854989BDD35E2682587` | **TRUE** | **INCLUDE** (Production) |
| **`Secondary` Dual-Role ELF** | `asl-kernel\asl-secondary-bin\target\x86_64-unknown-none\release\asl-secondary-kernel` | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` | **TRUE** | **INCLUDE** (Production) |
| **`LIMINE.EFI`** | `asl-kernel\target\iso_root\EFI\BOOT\BOOTX64.EFI` | 385,024 | `8A7214BFD8B9A044B780F1E71B2752DC12ECC25C06B9CF39AC6A0A341C802282` | **TRUE** | **INCLUDE** (Production bootloader) |
| **BIOS Unified ISO** | `target\asl-core-kernel-v1.0.7-unified.iso` | 4,976,640 | `C5F4B1356ED71B851C970157BF2F0FBA583B60F01585C40782757828D625265F` | **TRUE** | **INCLUDE — Primary BIOS Release ISO** (`4 MB` verified) |
| **UEFI GPT/FAT32 ESP** | `target\v107_esp_hello_module_fix.img` | 67,055,616 | `998604EF44BF4D89615A894EF94CF85825A5B8FEE16FA11D11FD3432ACBEB8B2` | **TRUE** | **INCLUDE — Primary UEFI Release ESP** (`256 MB` OVMF + Fail-Closed A/B/C verified) |
| **Historical Baseline ISO** | `asl-kernel\target\asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso` | 4,823,040 | `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` | **TRUE** | **EXCLUDE from primary release** (keep as historical Ring 3 test baseline) |

## 3. Recommended Distribution Structure (NOT Created)

- **BIOS Package:** `target\asl-core-kernel-v1.0.7-unified.iso` + `README.md` + `RELEASE_NOTES_V1.0.7.md` + `SHA256SUMS.txt` + `LICENSE` (`-machine q35 -m 4M`).
- **UEFI Package:** `target\v107_esp_hello_module_fix.img` (writable GPT/FAT32 ESP with `M036`, `LIMINE.EFI`, `M032`, `Secondary`, and `apps\hello-userspace`) + `README.md` + `RELEASE_NOTES_V1.0.7.md` + `SHA256SUMS.txt` + `LICENSE` (`-machine q35 -m 256M -smp 2`, disposable OVMF VARS).
- **Exclusions:** `M038` diagnostic artifacts (`C3D60DC3...B886`), original/disposable OVMF VARS, `*.bak.*` files, intermediate `target/` outputs, temporary QEMU logs, non-matching PowerShell capture `ASL_V107_PRIMARY_4M_USER_VERIFIED.png`, and `target\asl-core-kernel-v1.0.7-uefi-esp.img` (missing `hello-userspace`).

## 4. `SHA256SUMS.txt` Review (NOT Modified)

Current `SHA256SUMS.txt` matches the 4 older entries (`M032`, `M036`, `Secondary`, `ring3-reloc-fix-test.iso`). When separately authorized, update `SHA256SUMS.txt` to include `unified.iso` (`C5F4B135...265F`), `v107_esp_hello_module_fix.img` (`998604EF...B8B2`), and `LIMINE.EFI` (`8A7214BF...02282`).

## 5. Preservation Attestation & Authorization Gates

- Strictly read-only — no source, doc, `SHA256SUMS.txt`, binary, ISO, ESP, OVMF VARS, or Git mutations.
- Canonical `C:\asl` untouched (`origin` still points to `C:\asl` — **never push to `origin`**); forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.
- All accepted conditions from `V107_FINAL_EVIDENCE_RECONCILIATION_001_REPORT.md` remain unchanged (`TEST D` `NOT TESTED`, UEFI `4 MB` `UNPROVEN`, auto CPL3 `#PF` recovery `DEFERRED`, clean-room rebuild `NOT VERIFIED`, physical hardware `0 devices`).
