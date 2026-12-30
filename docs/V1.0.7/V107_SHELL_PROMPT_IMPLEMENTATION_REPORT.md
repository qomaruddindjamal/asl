# V107 Shell Prompt Implementation Report (`V107-SHELL-PROMPT-001B` + `V107-QEMU-BOOT-FIX-003`)

**Mission ID:** `V107-SHELL-PROMPT-001B` / `V107-QEMU-BOOT-FIX-003`  
**Workspace:** `C:\asl-v1.0.7\asl-kernel`  
**Branch:** `feature/v1.0.7-dev`  
**Date:** 2026-12-29

## 1. Root Cause Confirmation
- Prompt duplication: `SHELL_PROMPT_PREFIX` + `"/"` + `SHELL_PROMPT_SUFFIX` produced `"ASL-KERNEL />_ "`, and `catat_sel_kursor()` placed the blinking cursor after the trailing space, producing `"ASL-KERNEL />_ _"`.
- Boot failure `[config file not found]`: `iso_root/boot/limine.conf` and `iso_root/boot/limine/limine.conf` were missing in the initial `v1.0.7` ISO build.
- Missing module: `config/limine.conf` referenced `module_path: boot():/apps/hello-userspace`, which is not yet built in `v1.0.7`.

## 2. Source Preservation & Temporary ISO Config
- Source `asl-kernel\config\limine.conf`: **UNCHANGED** (`SHA256: 3BEF5A4F6B8CB30B20A1AED6FEA184452687160BD77446F0FAE8667F6FB1E775`).
- Temporary ISO copies (`iso_root\boot\limine.conf` and `iso_root\boot\limine\limine.conf`): backups saved as `.bak`; **only** `module_path: boot():/apps/hello-userspace` removed (`SHA256: E6F3E45EA5A00010242A3B723456FDFDF8EC861390581FA3BD8B5D3D5D86CDAA`).

## 3. Source Code Modified
- `asl-kernel/asl-kernel-core/src/lib.rs` (`cetak_prompt()` renders exact `"ASL-KERNEL>_"` at root and blinks the single `'_'` cell in place).

## 4. Test ISO Artifact
- Path: `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-prompt-test.iso`
- Size: **`4,786,176 bytes`** (13 files)
- SHA-256: **`E13B1A6FFCE88F0C9FCB3F45D46C7BB6A5DA9D133E4BD7C10A3566816DB9C26D`**

## 5. Verification Results
- **`VERIFIED-ON-HOST`:** **PASS** (`asl-cockpit-shell` `49/49`, `asl-kernel-core` `37/37`, `x86_64-unknown-none` check & release build PASS).
- **`VERIFIED-ON-VM` (Serial, `-machine q35 -vga std -m 4M`):** **PASS** (`4,223 bytes` serial; `4 MB RAM detected`; `M0..M6`, APIC/MSI-X, PCI, RAMFS, ACPI; final prompt **`ASL-KERNEL>_`**).
- **`USER VISUAL ACCEPTANCE`:** **`PENDING`** — user to launch QEMU visibly on desktop and verify blinking cursor & input.

## 6. Visible QEMU Launch Command (`-m 4M`)
```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -display sdl -vga std -m 4M -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-prompt-test.iso" -no-reboot
```
