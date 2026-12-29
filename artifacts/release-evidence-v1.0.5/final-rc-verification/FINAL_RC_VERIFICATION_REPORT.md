# ASL Kernel v1.0.5 — Final Release Candidate Verification Report

**Date:** 2026-12-26  
**Workspace:** `C:\asl-v1.0.5` | **Branch:** `feat/v1.0.5-priority1` | **HEAD:** `fed74593ea86affd4dc54ada16890cc5640f7bb8`  
**Status:** **PASS** (QEMU Distribution ISO Boot & Structural Integrity) — **NOT RELEASED**

## 1. ISO Integrity
| Artifact | Path | Size | SHA-256 | Result |
|---|---|---|---|---|
| Internal Source ISO | `artifacts/phase-2.10.19/asl-v1.0.5-phase-2.10.19.iso` | `5,632,000` B | `9F9E3A4587EB686885F8EE7F24B85E696F0410CCE7E7E3F5B8748AC04182E542` | **PASS** |
| Official Distribution ISO | `asl-core-kernel-v1.0.5.iso` | `5,632,000` B | `9F9E3A4587EB686885F8EE7F24B85E696F0410CCE7E7E3F5B8748AC04182E542` | **PASS** |

## 2. Read-Only ISO Structural Inspection (`Mount-DiskImage -Access ReadOnly`)
- **Filesystem:** `CDFS`, Label: `ISOIMAGE`
- **Boot Catalog:** `BOOT.CAT` (`2,048` B)
- **EFI Boot Entry:** `EFI\BOOT\BOOTX64.EFI` (`385,024` B)
- **Limine Files:** `BOOT\LIMINE\BOOTX64.EFI` (`385,024` B), `LIMINE.CON` (`197` B), `LIMINE_B.BIN` (`26,624` B), `LIMINE_B.SYS` (`339,788` B), `LIMINE_U.BIN` (`3,145,728` B)
- **Kernel ELF:** `BOOT\ASL_KERN.ELF` (`470,048` B), `BOOT\ASL_KERN` (`465,456` B)
- **Dismounted cleanly:** Yes

## 3. QEMU Distribution ISO Boot Test
- **QEMU Version:** `QEMU emulator version 10.2.50 (v10.2.0-14086-g840320663e)`
- **ISO Tested:** `C:\asl-v1.0.5\asl-core-kernel-v1.0.5.iso`
- **Command Line:** `-cdrom C:\asl-v1.0.5\asl-core-kernel-v1.0.5.iso -m 256M -display none -serial file:...\final-rc-verification\serial.log -netdev user,id=n1 -device virtio-net-pci,netdev=n1,disable-modern=on -no-reboot`
- **Run Duration:** 20s (`WAS_RUNNING_AT_20S: True`; cleanly stopped after prompt reached)
- **Serial Log:** `artifacts/release-evidence-v1.0.5/final-rc-verification/serial.log` (`5,664` B, SHA-256 `2C31E1244293DC629BA56A1E00A55BDB8B876FEF685236603752D22B955EFAF1`)

## 4. Runtime Evidence Highlights
- `STAGE 1 UEFI_LIMINE_HANDOFF: SUCCESS` → `STAGE 2 KERNEL_ENTRY: ENTER` → `STAGE 3 EARLY_CONSOLE: SUCCESS`
- `[ASL-DHCP] ACK RECEIVED & LEASE BOUND`
- `[ASL-TCP] SYN SENT (10.0.2.2:18080)` (**not** a completed TCP connection)
- `[SCHED-OBS] PRE_WAIT if=1 apic_irq=179 eoi=179 ticks=2 switches=2 spawn=1 entry=0 boot_polls=0 rt_polls=0`
- `[SCHED-OBS] POST_WAIT if=1 apic_irq=2063 eoi=2063 ticks=1886 switches=1886 spawn=1 entry=1 boot_polls=64 rt_polls=940`
- `[SCHED-OBS] SNAPSHOT_EMITTED ticks=1888 switches=1888 spawn=1 entry=1 polls=1004` (`64 + 940 = 1004`)
- `[ASL-VFS] INITIALIZED`, `[ASL-RAMFS] MOUNT SUCCESS`, `WRITE VERIFIED`, `READBACK VERIFIED`
- `[ASL-ACPI] MADT DISCOVERED & CHECKSUM VERIFIED`
- Shell prompt reached: `ASL-KERNEL />_` (no kernel panic or exception)

## 5. Known Limitations & Remaining Release Gates
- **Physical hardware testing:** **NOT STARTED** (`0` devices tested).
- **Live security fuzzing:** **NOT STARTED**.
- **COM1 diagnostics:** **PAUSED**.
- **GitHub Release publication (`https://github.com/qomaruddindjamal/asl/releases/download/v1.0.5/asl-core-kernel-v1.0.5.iso`):** **NOT STARTED**.
