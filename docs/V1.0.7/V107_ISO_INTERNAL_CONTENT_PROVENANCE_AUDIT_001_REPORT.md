# V107-ISO-INTERNAL-CONTENT-PROVENANCE-AUDIT-001
## Read-Only ISO Internal Content & Production Provenance Audit

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M`)  
**Candidate ISO:** `asl-kernel/target/asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso`  
**Final Verdict:** **`PARTIAL — CONTENT VERIFIED, PROVENANCE OR DISTRIBUTION QUESTIONS REMAIN`**

---

## 1. Mission Scope & Preservation Status

Strictly read-only inspection via `Mount-DiskImage -Access ReadOnly` followed immediately by `Dismount-DiskImage`. No files extracted into the workspace, no artifacts modified, no Git operations performed.

## 2. ISO Identity & Hash Verification

- **Size:** `4,823,040 bytes`
- **SHA-256:** `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` (**MATCH**)

## 3. Complete ISO Internal Content Listing & 4. Hashes

| Internal Path | Size (B) | SHA-256 | Identified Role |
| :--- |---:| :--- | :--- |
| `\BOOT.CAT` | 2,048 | `3255FC510F4594CDEB3F661A7A7E285A600F7858E39E9FBFBE742FD8B52C375B` | El Torito boot catalog |
| `\APPS\HELLO_US` | 256 | `A3A1EF884B3E65B13B8F8275DD3A25465AE88840D9140984C39CC8F832276867` | Ring 3 userspace ELF |
| `\BOOT\ASL_KERN.ELF` | 505,776 | `8EE49B001096CC174562F57055AA43ACADAC199D1DCAE64C512974FE53F0A856` | **Earlier Ring 3 reloc-fix Primary ELF (NOT M032)** |
| `\BOOT\LIMINE.CON` | 243 | `3BEF5A4F6B8CB30B20A1AED6FEA184452687160BD77446F0FAE8667F6FB1E775` | Limine config |
| `\BOOT\LIMINE_C.BAK` | 243 | `3BEF5A4F6B8CB30B20A1AED6FEA184452687160BD77446F0FAE8667F6FB1E775` | Duplicate config backup |
| `\BOOT\LIMINE\LIMINE.CON` | 243 | `3BEF5A4F6B8CB30B20A1AED6FEA184452687160BD77446F0FAE8667F6FB1E775` | Limine config copy |
| `\BOOT\LIMINE\LIMINE_C.BAK` | 243 | `3BEF5A4F6B8CB30B20A1AED6FEA184452687160BD77446F0FAE8667F6FB1E775` | Duplicate config backup |
| `\BOOT\LIMINE\LIMINE_B.BIN` | 26,624 | `AF78FA1D6205ED49B593E92D78108E1A930A92F26B49560052A3E7621AC15B9E` | Limine BIOS CD boot |
| `\BOOT\LIMINE\LIMINE_B.SYS` | 339,788 | `80468D0C0485447DC790D8BE4C2834AF3F581D3829867F66A273256BA91B65F8` | Limine BIOS stage |
| `\BOOT\LIMINE\LIMINE_U.BIN` | 3,145,728 | `3496A6E858C2EA8FC90D1E208FFA883FE9B18D073D77AA18F146522A4D0E123C` | Limine UEFI El Torito image |
| `\EFI\BOOT\BOOTX64.EFI` | 385,024 | `8A7214BFD8B9A044B780F1E71B2752DC12ECC25C06B9CF39AC6A0A341C802282` | **Limine UEFI bootloader (NOT M036/M038)** |

## 5. Production Component Provenance

- **M032 Primary ELF (`527,184 B`, `56312415...D8EC`):** **NOT inside this ISO.** Internal `\BOOT\ASL_KERN.ELF` is `505,776 B` (`8EE49B00...A856`), built earlier for the Ring 3 relocation-fix test milestone (before M030/M032 EFI Runtime integration).
- **M036 Stage-1 (`9,728 B`, `934BEF1C...2587`):** **NOT inside this ISO.** Internal `\EFI\BOOT\BOOTX64.EFI` is `385,024 B` (Limine UEFI bootloader).
- **Secondary ELF (`41,528 B`, `D062B881...CF28`):** **NOT inside this ISO.** Distributed separately in `asl-core-kernel-v1.0.7-sec-replace-core-test.iso` and Stage-1 ESP layouts.
- **M038 Diagnostic Contamination:** **NONE** (`C3D60DC3...B886` is absent).

## 6. Conclusions (Verified Facts vs Inferences vs Unknowns)

- **VERIFIED FACT:** ISO hash matches `712201A8...9B0B`; internal `\BOOT\ASL_KERN.ELF` is `505,776 B` (`8EE49B00...A856`), **not** `M032` (`527,184 B`).
- **VERIFIED FACT:** `\EFI\BOOT\BOOTX64.EFI` is `385,024 B` (Limine), **not** `M036` or `M038` (`9,728 B`).
- **VERIFIED FACT:** No `M038` diagnostic contamination and no `Secondary` ELF inside this ISO.
- **INFERENCE:** This ISO is accurately classified as the **BIOS/Limine Ring 3 baseline test ISO** (consistent with its filename `-ring3-reloc-fix-test.iso`), **not** a combined M032 + M036 + Secondary unified production ISO.
- **UNKNOWN:** Whether the user prefers to ship the separate production binaries (`M032` ELF + `M036` `BOOTX64.efi` + Secondary ELF) alongside this baseline ISO, or authorize a separate new unified release ISO build.

## 7. Production Suitability & Preservation

- **Do not designate** `asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso` as containing `M032`/`M036`/`Secondary`.
- No files modified, rebuilt, extracted into workspace, copied, or committed.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.
