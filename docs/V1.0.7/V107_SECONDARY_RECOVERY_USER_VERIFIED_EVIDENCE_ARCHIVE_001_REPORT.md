# V107-SECONDARY-RECOVERY-USER-VERIFIED-EVIDENCE-ARCHIVE-001
## Secondary Recovery Kernel User-Verified Evidence Archive Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Boot Mode:** BIOS / Limine (NOT UEFI/OVMF)  
**RAM Baseline:** EXACTLY 4 MB (`-machine q35 -m 4M`)  
**`USER VISUAL/RUNTIME INSPECTION: CONFIRMED — OK`**  
**Final Verdict:** **`PASS — SECONDARY RECOVERY USER-VERIFIED EVIDENCE ARCHIVED`**

---

## 1. User Confirmation

The user explicitly confirmed:
- Secondary Recovery Kernel BIOS/Limine at exact `-m 4M` was inspected directly in the terminal.
- `ASL-SEC-RECOVERY>` was visible.
- Secondary Recovery runtime is acceptable (`USER VISUAL/RUNTIME INSPECTION: CONFIRMED — OK`).

## 2. Configuration & ISO Identity

- **ISO Path:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso`
- **Size:** `4,360,192 bytes`
- **SHA-256:** `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA`
- **RAM:** Exact `-m 4M`

## 3. Verified Archived Evidence Files

| File | Size (bytes) | SHA-256 | Role / Notes |
| :--- |---:| :--- | :--- |
| `asl-kernel\target\v107_sec_recovery_user_verify_4m.log` | 612 | `FA5F9E703CE067D40F8D0D53D147D47E536E2C07D93144115050A9FAB6325B9E` | **Authentic COM1 serial log** |
| `docs\v1.0.7\V107_SECONDARY_RECOVERY_USER_VERIFICATION_001_REPORT.md` | 3,024 | `C780458000FCF282AAA6ACD5DE6AABECE38A8DED327E6D60C29CA433E22F3829` | Verification report (agrees with log) |
| `docs\v1.0.7\evidence\ASL_V107_SEC_RECOVERY_4M_QEMU_SCREENDUMP.png` | 60,732 | `BBE6D9636AC55EAA01E389B7213F38EE4B59A2D03A457A09D76C39CA213CA2B1` | VGA framebuffer screendump (black screen expected; serial-only design) |

## 4. Serial Log Validation

- `ASL-SEC-RECOVERY>` present: **TRUE**
- `MODE=RECOVERY READY` present: **TRUE**
- `usable_kb=2460` present: **TRUE**
- Memory accounting: `Usable: 2460 KB`, `Allocated: 0 KB`, `Free: 2460 KB` (`entries=16, regions=3`).
- VGA black-screen explanation: Expected **serial-only design behavior** (`asl-secondary-bin` writes to COM1, not VGA framebuffer). The VGA screendump is not presented as proof of the serial prompt.

## 5. Preservation Attestation

- No source, test, Cargo, README, Release Notes, ISO, binary, firmware, or existing evidence file modified or overwritten.
- No rebuild, test run, QEMU session, Git mutation, remote change, or publication performed.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.
