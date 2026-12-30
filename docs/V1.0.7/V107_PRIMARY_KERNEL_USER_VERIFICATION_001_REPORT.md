# V107-PRIMARY-KERNEL-USER-VERIFICATION-001
## Primary Kernel BIOS/Limine 4 MB Live User Verification Session

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Boot Mode:** BIOS / Limine (NOT UEFI/OVMF)  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M`)  
**Final Verdict:** **`PARTIAL — PRIMARY KERNEL BOOTED BUT RUNTIME EVIDENCE INCOMPLETE`**  
**`USER VISUAL INSPECTION: PENDING`**  
**`Screenshot status: NOT CAPTURED — AWAITING USER CONFIRMATION`**

---

## 1. Artifact Identity & Precheck

- **ISO Path:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso`
- **Size:** `4,823,040 bytes`
- **SHA-256:** `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` (**MATCH**)
- **Diagnostic M038 substituted:** **NO** (BIOS/Limine baseline ISO used).

## 2. Exact QEMU Command

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -vga std -m 4M -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso" -serial file:"C:\asl-v1.0.7\asl-kernel\asl-kernel\target\v107_primary_user_verify_4m.log" -no-reboot
```

- **QEMU PID:** `17684` (`HAS_EXITED=False` at launch check)
- **Serial Log Path:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\v107_primary_user_verify_4m.log` (`0 bytes` at initial read; display window launched for direct user inspection)

## 3. Memory Accounting

| Field | Value |
| :--- | :--- |
| Configured RAM | `4 MB` (`-m 4M`) |
| Firmware-reported total memory | `NOT EXPOSED` |
| Usable memory | `NOT EXPOSED` |
| Reserved memory | `NOT EXPOSED` |
| Allocated memory | `NOT EXPOSED` |
| Free memory | `NOT EXPOSED` |

## 4. User Inspection Gate & Preservation

- **`USER VISUAL INSPECTION: PENDING`**
- **`Screenshot status: NOT CAPTURED — AWAITING USER CONFIRMATION`**
- No source, test, Cargo, doc, checksum, binary, ISO, firmware, or Git mutations performed.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.
