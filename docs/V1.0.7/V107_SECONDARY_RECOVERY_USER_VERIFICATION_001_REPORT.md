# V107-SECONDARY-RECOVERY-USER-VERIFICATION-001
## Secondary Recovery Kernel BIOS/Limine 4 MB Live Verification Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Boot Mode:** BIOS / Limine (NOT UEFI/OVMF)  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M`)  
**Final Verdict:** **`PARTIAL — SECONDARY RECOVERY BOOTED BUT RUNTIME EVIDENCE INCOMPLETE`**  
**`USER VISUAL INSPECTION: PENDING`**  
**`SCREENSHOT: NOT CAPTURED — AWAITING USER CONFIRMATION`**

---

## 1. Artifact Precheck

- **Secondary Recovery ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso`
- **Size:** `4,360,192 bytes`
- **SHA-256:** `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA`
- **Secondary ELF Baseline:** `41,528 bytes` (`D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28`)
- **Diagnostic M038 substituted:** **NO**

## 2. Exact QEMU Command

- **Serial verification command:**
  ```powershell
  & "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -vga std -m 4M -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso" -display none -serial file:"C:\asl-v1.0.7\asl-kernel\asl-kernel\target\v107_sec_recovery_user_verify_4m.log" -no-reboot
  ```
- **Interactive live user-inspection command:**
  ```powershell
  & "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -vga std -m 4M -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso" -serial mon:stdio -no-reboot
  ```

## 3. Serial Log Output (`612 bytes`)

Log path: `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\v107_sec_recovery_user_verify_4m.log`

```text
[ASL-SEC] SECONDARY KERNEL INDEPENDENT BOOT START
[ASL-SEC] VERSION=1.0.7 DUAL_ROLE=TRUE CORE_SERVICES=TRUE
[ASL-SEC] STACK INITIALIZED (64 KB independent stack)
[ASL-SEC] IDT INITIALIZED (#DE, #GP, #PF handlers active)
[ASL-SEC] PMM INITIALIZED (entries=16, usable_kb=2460, regions=3)
[ASL-SEC] MODE=RECOVERY READY (interactive shell active; no controlled halt)
CPU (Secondary)
  Model: QEMU Virtual CPU version 2.5+
  CS:    0x0028
RAM (Secondary)
  Entries:   16
  Total:     12853097 KB
  Usable:    2460 KB
  Reserved:  12850637 KB
  Allocated: 0 KB
  Free:      2460 KB
ASL-SEC-RECOVERY> 
```

## 4. Memory Accounting

| Field | Value |
| :--- | :--- |
| Configured RAM | `4 MB` (`-m 4M`) |
| Firmware-reported Total (incl. MMIO/high holes) | `12,853,097 KB` |
| Usable | `2,460 KB` (`3` regions) |
| Reserved | `12,850,637 KB` |
| Allocated | `0 KB` |
| Free | `2,460 KB` |

## 5. User Inspection Gate & Preservation

- **`USER VISUAL INSPECTION: PENDING`**
- **`SCREENSHOT: NOT CAPTURED — AWAITING USER CONFIRMATION`**
- No source, test, Cargo, doc, ISO, binary, firmware, or Git mutations performed.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.
