# V107-UNIFIED-RELEASE-ISO-INTEGRATION-DESIGN-001
## Unified Release ISO Architecture Design, Integration Analysis & Validation Plan

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Mission Type:** READ-ONLY ARCHITECTURE DESIGN & VALIDATION PLANNING  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M` for BIOS/Limine; `256 MB` for UEFI/OVMF)  
**Final Verdict:** **`PASS — UNIFIED ISO DESIGN VERIFIED AND READY FOR IMPLEMENTATION REVIEW`**

*(This verdict does NOT authorize implementation, rebuild, or ISO generation.)*

---

## 1. Mission Scope & Preservation Status

Strictly read-only design mission. No source, Cargo, config, binary, ISO, firmware, screenshot, serial log, or Git mutations occurred. Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused.

## 2. Production Artifact Identity (Reference Baselines)

| Artifact | Path | Size (B) | SHA-256 | Role |
| :--- | :--- |---:| :--- | :--- |
| `M032` Primary ELF | `target/efi_m032_cargo/x86_64-unknown-none/release/asl-kernel` | 527,184 | `56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC` | Production Primary Kernel |
| `M036` Stage-1 Supervisor | `target/stage1_m036_cargo/x86_64-unknown-uefi/release/BOOTX64.efi` | 9,728 | `934BEF1C9CB395F2237E01747B2905E0BAABC8FE34CDD854989BDD35E2682587` | Production UEFI Stage-1 |
| Secondary Dual-Role ELF | `asl-kernel/asl-secondary-bin/target/x86_64-unknown-none/release/asl-secondary-kernel` | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` | Secondary + Recovery Mode |

Historical baseline ISO (`asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso`, `4,823,040 B`, `712201A8...9B0B`) remains untouched and is **not** reused as the unified release ISO filename.

## 3. Boot Architecture Summary

- **BIOS/Limine Path:** El Torito BIOS (`limine-bios-cd.bin` + `limine-bios.sys`) reads `/boot/limine.conf` and loads `/boot/asl-kernel.elf` (`M032`) directly at exact `-m 4M` RAM (with optional secondary menu entry for `/boot/asl-secondary-kernel.elf`). No Stage-1 `M036` is executed on BIOS.
- **UEFI/M036 Path:** UEFI firmware launches `\EFI\BOOT\BOOTX64.EFI` (`M036`), which checks `ASL_BOOT_STATE` NV variable and verifies SHA-256 of `\boot\asl-kernel.elf` against `EXPECTED_PRIMARY_SHA256` (`56312415...D8EC`). On match (and no `FLAG_PRIMARY_FAILED`), `M036` chainloads Limine UEFI (`\EFI\BOOT\LIMINE.EFI`), which boots `M032`. On missing/corrupt/hash-mismatch or `FLAG_PRIMARY_FAILED`, `M036` selects `\boot\asl-secondary-kernel.elf` (Recovery Mode).
- **Dual-Role Secondary:** Single ELF (`41,528 B`) provides both `Recovery Mode` (`ASL-SEC-RECOVERY>`) and `Replacement Mode` (`ASL-SEC-REPLACE>`).

## 4. Proposed Unified Hybrid ISO Layout (`PROPOSED — NOT CREATED`)

```text
/
├── boot/
│   ├── asl-kernel.elf                  # M032 Production Primary ELF (527,184 B, 56312415...D8EC) [REQUIRED]
│   ├── asl-secondary-kernel.elf        # Secondary Dual-Role ELF (41,528 B, D062B881...CF28)     [REQUIRED]
│   ├── limine.conf                     # BIOS/UEFI entries: Primary (default) + Secondary Recovery [REQUIRED]
│   └── limine/
│       ├── limine-bios-cd.bin          # Limine BIOS CD boot sector                               [REQUIRED]
│       ├── limine-bios.sys             # Limine BIOS stage                                        [REQUIRED]
│       └── limine-uefi-cd.bin          # Limine UEFI El Torito FAT image                          [REQUIRED]
├── EFI/
│   └── BOOT/
│       ├── BOOTX64.EFI                 # M036 Stage-1 Supervisor (9,728 B, 934BEF1C...2587)       [REQUIRED for UEFI]
│       └── LIMINE.EFI                  # Limine UEFI bootloader (385,024 B, 8A7214BF...02282)     [REQUIRED for UEFI]
├── apps/
│   └── hello-userspace                 # Ring 3 baseline ELF (256 B, A3A1EF88...6867)             [OPTIONAL]
├── README.md                           # v1.0.7 README                                            [SUPPORTING]
├── RELEASE_NOTES_V1.0.7.md             # v1.0.7 Release Notes                                     [SUPPORTING]
└── LICENSE                             # Root license                                             [SUPPORTING]
```

## 5. Key Answers to Critical Technical Questions

1. **M032 BIOS + UEFI compatibility:** **VERIFIED** — M032 uses Limine protocol requests for both BIOS/Limine and UEFI/Limine handoff.
2. **M036 loads exact M032:** **VERIFIED** — `EXPECTED_PRIMARY_SHA256` in `M036` matches `56312415...D8EC`.
3. **Expected paths:** **VERIFIED** — `\boot\asl-kernel.elf`, `\boot\asl-secondary-kernel.elf`, `\EFI\BOOT\LIMINE.EFI`.
4. **Coexistence in single hybrid ISO:** **VERIFIED** — BIOS El Torito boots `limine-bios-cd.bin`; UEFI El Torito FAT image holds `BOOTX64.EFI` (`M036`) + `LIMINE.EFI`. Zero binary rebuilds required for `M032`, `M036`, or `Secondary`.
5. **Diagnostic M038 exclusion:** **VERIFIED** — No `M038` files included.
6. **Smallest safe change set:** Packaging-only (new `target/asl-core-kernel-v1.0.7-unified.iso` script/staging dir; zero Rust/Cargo edits).

## 6. Future Validation Matrix (Design Only — Not Executed)

| Target | Boot Path | RAM | Success Criteria |
| :--- | :--- |---:| :--- |
| Primary (`M032`) | BIOS/Limine | `4 MB` | Boots to `ASL-KERNEL>_`; user visual confirmation |
| Secondary Recovery | BIOS/Limine | `4 MB` | Boots to `ASL-SEC-RECOVERY>`, `usable_kb=2460`; user confirmation |
| Stage-1 (`M036`) → Primary (`M032`) | UEFI/OVMF | `256 MB` | `PRIMARY_HASH=MATCH`, `0x745` ID map, AP online |
| Missing/Corrupt Primary | UEFI/OVMF | `256 MB` | Fail-closed to Secondary Recovery (`ASL-SEC-RECOVERY>`) |
| Ring 3 (`hello-userspace`) | BIOS/Limine | `4 MB` | `SYS_EXIT`, `SYS_WRITE`, `SYS_YIELD=4`, `SYS_GETPID=8`, `-3`, `#PF` halt |

## 7. Preservation & Next Step

- **Preservation:** Strictly read-only — no files created/modified except this report; no Git operations; `C:\asl` untouched; `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.
- **Recommended next action:** Separate explicit user authorization for `V107-UNIFIED-RELEASE-ISO-BUILD-001` (packaging-only, zero Rust source changes, new filename `asl-core-kernel-v1.0.7-unified.iso`).
