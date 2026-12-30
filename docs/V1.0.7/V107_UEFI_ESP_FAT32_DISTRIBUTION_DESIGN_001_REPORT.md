# V107-UEFI-ESP-FAT32-DISTRIBUTION-DESIGN-001
## Two-Artifact Distribution Design: BIOS/Limine Unified ISO + Writable UEFI FAT32 ESP

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Mission Type:** STRICT READ-ONLY DESIGN & ANALYSIS  
**RAM Baseline:** EXACTLY 4 MB (`-m 4M` for BIOS/Limine; `256 MB` for UEFI/OVMF)  
**Final Verdict:** **`PARTIAL — DESIGN READY WITH TOOLING OR ENVIRONMENT DEPENDENCIES`**

---

## 1. Executive Summary

Because `M036` (`asl-stage1-supervisor/src/main.rs`) requires a **writable FAT volume** to update `\boot\limine.conf` on failover, the safest zero-code-change v1.0.7 distribution consists of **two separate artifacts**:
1. **Artifact A — Existing Unified BIOS/Limine ISO:** `target/asl-core-kernel-v1.0.7-unified.iso` (`4,976,640 B`, `C5F4B1356ED71B851C970157BF2F0FBA583B60F01585C40782757828D625265F`).
2. **Artifact B — Proposed Writable UEFI FAT32 ESP (not yet created):** `asl-core-kernel-v1.0.7-uefi-esp.img` (raw FAT32 image or partitioned GPT disk image with ESP partition).

Design is complete and verified against `M036` source, with one tooling dependency: native Windows PATH lacks `mkfs.fat` / `mtools` and WSL has no installed Linux distro.

## 2. Verified `M036` Boot Contract (`asl-stage1-supervisor/src/main.rs`)

| Requirement | Line Range | Classification |
| :--- | :--- | :--- |
| `EXPECTED_PRIMARY_SHA256` compiled into `M036` (`56312415...D8EC`) | `12` | **VERIFIED** |
| Writes `\boot\limine.conf` (`PRIMARY_LIMINE_CONF` / `SECONDARY_LIMINE_CONF`) on boot volume | `335–375` | **VERIFIED** |
| Reads & hashes `\boot\asl-kernel.elf` on boot volume | `471–480` | **VERIFIED** |
| Validates `\boot\asl-secondary-kernel.elf` when Secondary selected | `518–523` | **VERIFIED** |
| Opens & chainloads `\EFI\BOOT\LIMINE.EFI` from same boot volume | `526–557` | **VERIFIED** |

## 3. Proposed Writable UEFI ESP Layout (`asl-core-kernel-v1.0.7-uefi-esp.img`)

```text
/ (FAT32 writable volume)
├── EFI/
│   └── BOOT/
│       ├── BOOTX64.EFI                 # M036 Stage-1 Supervisor (9,728 B, 934BEF1C...2587)
│       └── LIMINE.EFI                  # Limine UEFI bootloader (385,024 B, 8A7214BF...02282)
└── boot/
    ├── asl-kernel.elf                  # M032 Production Primary ELF (527,184 B, 56312415...D8EC)
    ├── asl-secondary-kernel.elf        # Secondary Dual-Role ELF (41,528 B, D062B881...CF28)
    └── limine.conf                     # Writable config managed by M036
```

- **Recommended capacity:** `16 MB`–`32 MB` writable FAT32 (ample headroom for ~`964 KB` payload + `limine.conf` writes).
- **Multi-volume safety:** Expose the ESP as the **only** writable FAT filesystem handle in QEMU/OVMF (`-drive format=raw,file=asl-core-kernel-v1.0.7-uefi-esp.img`) so `M036` unambiguously selects it (do **not** simultaneously attach competing FAT images).

## 4. Tooling Availability Inventory (Read-Only)

- **Available:** PowerShell, `xorriso 1.5.2`, `7z 21.04`, `Mount-DiskImage`/`Dismount-DiskImage`, QEMU `10.2.50` + OVMF (`edk2-x86_64-code.fd` / `edk2-i386-vars.fd`).
- **Missing:** `mkfs.fat`, `mkfs.vfat`, `mmd`, `mcopy`, `mdir`; WSL has no installed distro.
- **Note:** No software was installed, and no formatting/partitioning was executed.

## 5. Future Validation Matrix (`256 MB` OVMF; BIOS stays `4 MB`)

- **Already User-Verified:** Unified ISO BIOS Primary `4 MB` (`ASL-KERNEL>_` PASS), Unified ISO BIOS Secondary Recovery `4 MB` (`ASL-SEC-RECOVERY>` PASS).
- **Future ESP Tests:** OVMF → `M036` → `PRIMARY_HASH=MATCH` → writable `limine.conf` → `LIMINE.EFI` → `M032` (`ASL-KERNEL>_`); fail-closed missing/corrupt Primary → `Secondary Recovery` (`ASL-SEC-RECOVERY>`).

## 6. Preservation Attestation

- No source, Cargo, binary, ISO, firmware, OVMF VARS, or Git mutations.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.

## 7. Recommended Next Mission

User decision to either (a) authorize installing/using a FAT32 creation tool (e.g., `mtools`/`dosfstools` or WSL distro) to build `asl-core-kernel-v1.0.7-uefi-esp.img`, **or** (b) distribute the existing `M036` ESP directory files (`BOOTX64.EFI`, `LIMINE.EFI`, `asl-kernel.elf`, `asl-secondary-kernel.elf`) alongside `target/asl-core-kernel-v1.0.7-unified.iso` and `SHA256SUMS.txt`.
