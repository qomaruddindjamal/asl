# V107-RELEASE-ASSET-PREPARATION-001
## Release Asset Inventory, Checksum Verification & Package Proposal

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Mission Type:** STRICT READ-ONLY — RELEASE ASSET PREPARATION  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M`)  
**Release ISO Approval:** **NOT APPROVED (PENDING USER DECISION)**  
**Final Verdict:** **`PASS — RELEASE ASSETS INVENTORIED AND VERIFIED`**

---

## 1. Scope & Preservation Confirmation

Read-only inventory and SHA-256 verification of all candidate v1.0.7 release assets. No files were copied, moved, renamed, compressed, rebuilt, or modified. No Git mutations or uploads were performed.

## 2. Candidate Asset Inventory & 10. `SHA256SUMS.txt` Verification

| Asset / Path | Role | Class | Size (B) | SHA-256 | Manifest Status |
| :--- | :--- | :--- |---:| :--- | :--- |
| `target/efi_m032_cargo/x86_64-unknown-none/release/asl-kernel` | Production Primary ELF (`M032`) | Production | 527,184 | `56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC` | **PASS** |
| `target/stage1_m036_cargo/x86_64-unknown-uefi/release/BOOTX64.efi` | Production Stage-1 Supervisor (`M036`) | Production | 9,728 | `934BEF1C9CB395F2237E01747B2905E0BAABC8FE34CDD854989BDD35E2682587` | **PASS** |
| `asl-kernel/asl-secondary-bin/target/x86_64-unknown-none/release/asl-secondary-kernel` | Production Secondary ELF (Dual-Role) | Production | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` | **PASS** |
| `asl-kernel/target/asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso` | Primary BIOS/Limine `4 MB` Baseline ISO | Test / Baseline (Pending Approval) | 4,823,040 | `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` | **PASS** |
| `asl-kernel/target/asl-core-kernel-v1.0.7-sec-replace-core-test.iso` | Secondary Recovery BIOS/Limine `4 MB` ISO | Test / Reference | 4,360,192 | `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA` | Not in prod manifest |
| `README.md`, `RELEASE_NOTES_V1.0.7.md`, `SHA256SUMS.txt`, `LICENSE` | Release docs & license | Supporting | — | Current workspace versions | Supporting |
| `docs/v1.0.7/evidence/ASL_V107_PRIMARY_4M_QEMU_SCREENDUMP.png` | User-verified Primary `4 MB` screendump | Evidence | 10,225 | `250A0DFC2C118F14FC3363BCBCF29CD212F47D920279C9ED3950A4B490F618D5` | Supporting |
| `asl-kernel/target/v107_sec_recovery_user_verify_4m.log` | User-verified Secondary Recovery `4 MB` COM1 log | Evidence | 612 | `FA5F9E703CE067D40F8D0D53D147D47E536E2C07D93144115050A9FAB6325B9E` | Supporting |
| `docs/v1.0.7/evidence/ASL_V107_SEC_RECOVERY_4M_QEMU_SCREENDUMP.png` | Secondary Recovery black VGA screendump | Evidence (VGA state only) | 60,732 | `BBE6D9636AC55EAA01E389B7213F38EE4B59A2D03A457A09D76C39CA213CA2B1` | Supporting |

## 3. Production vs Diagnostic Separation (Proposed Exclusions)

- **Excluded — Diagnostic only:** `target/stage1_m038_cargo/x86_64-unknown-uefi/release/BOOTX64.efi` (`C3D60DC3C955EEE402B77B239230ECD37CFD193FABC5E952F179418B6A72B886`) and M038 diagnostic Primary ELF.
- **Excluded — Firmware / disposable:** Original OVMF VARS (`5D2AC383...5D1E`), disposable `efi_val_*_vars.fd`, and temporary ESP directories.
- **Excluded — Non-matching capture:** `docs/v1.0.7/evidence/ASL_V107_PRIMARY_4M_USER_VERIFIED.png` (captured PowerShell over Antigravity instead of QEMU).
- **Excluded — Backups & build junk:** `*.bak.*` files and intermediate `target/` artifacts.

## 4. Evidence Reconciliation

- **Primary Kernel:** BIOS/Limine `4 MB`, `ASL-KERNEL>_` verified visually (`ASL_V107_PRIMARY_4M_QEMU_SCREENDUMP.png`).
- **Secondary Recovery Kernel:** BIOS/Limine `4 MB`, `ASL-SEC-RECOVERY>` verified via COM1 serial (`v107_sec_recovery_user_verify_4m.log`); black VGA expected.
- **Recovery Mode:** Role inside Dual-Role Secondary Kernel (`asl-secondary-bin`); historical `V107_RECOVERY_MODE_USER_VERIFICATION_001_REPORT.md` (`BLOCKED`) preserved unchanged.
- **Network Regression:** **52/52 PASS** across the 5 restored `asl-net` targets (`0 failed, 0 ignored, 0 filtered`; 1 pre-existing warning at `asl-net/src/dns.rs:98`).

## 5. Accepted Technical Limitations (All 10 Preserved)

1. CPL3 `#PF` Controlled Halt (`cli; hlt`).
2. Automatic CPL3 fault recovery deferred outside v1.0.7.
3. `m3_3_user_fault_handler()` (`ctx.rip += 7`) remains **UNSAFE — DO NOT USE**.
4. UEFI/OVMF exact `4 MB` unproven (0 B COM1).
5. Normal non-Recovery Secondary BIOS exact `4 MB` not separately tested.
6. Production `M032` has no external runtime panic trigger (`M038` is diagnostic-only).
7. Clean-room bit-for-bit reproducible rebuild not demonstrated.
8. Physical hardware verified devices: `0`.
9. Release ISO identity pending explicit user approval.
10. GitHub remote state unverified; `origin` points to canonical READ-ONLY `C:\asl`.

## 6. Preservation & Recommended Next Action

- No source, test, Cargo, doc, ISO, binary, firmware, screenshot, serial log, `SHA256SUMS.txt`, or Git state modified.
- `C:\asl` untouched; `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.
- **Recommended next action:** Explicit user approval of (1) final release ISO identity, (2) proposed package asset list, and (3) true GitHub remote setup before any commit/push/tag/release.
