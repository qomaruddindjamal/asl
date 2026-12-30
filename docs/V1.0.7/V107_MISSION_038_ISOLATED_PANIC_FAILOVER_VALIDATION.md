# V107-MISSION-038-ISOLATED-PANIC-FAILOVER-VALIDATION

**Mission ID:** `V107-M038`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Serial Log:** [stage1_m038_e2e.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_m038_e2e.log)  
**Final Decision:** **`END-TO-END DIAGNOSTIC PANIC-TO-SECONDARY PASS`** *(User Inspection Checkpoints 1 & 2 pending)*

---

## 1. Executive Summary

The **entire end-to-end failover chain** executed cleanly on real QEMU/OVMF (`-machine q35 -m 256M -smp 2`, **no** `-no-reboot`) using the **unmodified production `panic()` and `try_persist_primary_failed_and_reset()`** implementation in `asl-kernel-core/src/lib.rs`, a disposable panic-trigger build (`Diagnostic Primary M038`), a matching disposable Stage-1 copy (`Diagnostic Stage-1 M038`), the **unmodified** Secondary ELF, and disposable `efi_val_038_vars.fd`.

---

## 2. Live End-to-End Serial Evidence (`VERIFIED ON VM`)

```text
[ASL-STAGE1] BOOT SUPERVISOR v1.0.7 START
[ASL-STAGE1] STATE=ABSENT (clean initial boot)
[ASL-STAGE1] CHECKING PRIMARY: \boot\asl-kernel.elf
[ASL-STAGE1] PRIMARY_SHA256=D391EEAF569A207F97FBBA2E035F21A4CBA8AACA532279B3C6784BFD53E4B100
[ASL-STAGE1] PRIMARY_HASH=MATCH -> PRIMARY
[ASL-STAGE1] SELECTED=PRIMARY
[ASL-STAGE1] HANDOFF -> LIMINE.EFI
[ASL-EFI-IDMAP] OK pages=0x0000000000000745
[ASL-SMP] AP START REQUESTED
[ASL-SMP] AP ONLINE
[ASL-CORE-PANIC] Fail-Safe Trap Invoked. Spinning in safe loop.
[ASL-CORE-PANIC] KONTEKS: panicked at asl-kernel-bin\src\main.rs:861:9:
M038_DIAGNOSTIC_PANIC_TRIGGER
[ASL-CORE-PANIC] ALAMAT frame penanganan: 0xFFFFFFFF80190F20
[ASL-CORE-PANIC] JEBAKAN TERAKHIR vektor=0x000000000000FFFF RIP=0x0000000000000000 CR2=0x0000000000000000 kode_galat=0x0000000000000000
[ASL-CORE-PANIC] PRIMARY_FAILED_PERSISTED -> RESET
[ASL-STAGE1] BOOT SUPERVISOR v1.0.7 START
[ASL-STAGE1] STATE=PRIMARY_FAILED_FLAG_ACTIVE (no recovery auth -> Secondary)
[ASL-STAGE1] SELECTED=SECONDARY (Limine chainload)
[ASL-STAGE1] HANDOFF -> LIMINE.EFI
[ASL-SEC] SECONDARY KERNEL INDEPENDENT BOOT START
[ASL-SEC] VERSION=1.0.7 DUAL_ROLE=TRUE CORE_SERVICES=TRUE
[ASL-SEC] STACK INITIALIZED (64 KB independent stack)
[ASL-SEC] IDT INITIALIZED (#DE, #GP, #PF handlers active)
[ASL-SEC] PMM INITIALIZED (entries=35, usable_kb=208380, regions=8)
[ASL-SEC] MODE=RECOVERY READY (interactive shell active; no controlled halt)
ASL-SEC-RECOVERY> 
```

---

## 3. Artifact Integrity & SHA-256 Manifest

| Artifact | Size (bytes) | SHA-256 | State |
|---|---:|---|---|
| **Production `asl-kernel-bin/src/main.rs`** | 42,354 | `FC8CC8128DC19BEE092BA055D096614A2377DA171B35CAF5DC855ED883DA6F74` | **RESTORED (`MATCH=True`)** |
| **M032 Production Primary ELF** | 527,184 | `56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC` | **UNCHANGED (`True`)** |
| **Stage-1 M036 `BOOTX64.efi`** | 9,728 | `934BEF1C9CB395F2237E01747B2905E0BAABC8FE34CDD854989BDD35E2682587` | **UNCHANGED (`True`)** |
| **Original `edk2-i386-vars.fd`** | 540,672 | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` | **UNCHANGED (`True`)** |
| Diagnostic Primary M038 (`target\efi_m038_cargo`) | 79,776 | `D391EEAF569A207F97FBBA2E035F21A4CBA8AACA532279B3C6784BFD53E4B100` | Isolated diagnostic artifact |
| Diagnostic Stage-1 M038 (`target\stage1_m038_cargo`) | 9,728 | `C3D60DC3C955EEE402B77B239230ECD37CFD193FABC5E952F179418B6A72B886` | Isolated diagnostic artifact |
| Disposable `efi_val_038_vars.fd` (before) | 540,672 | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` | Fresh copy |
| Disposable `efi_val_038_vars.fd` (after) | 540,672 | `6B6E7D39427421A4DCDBCD4932208F10912842E5BD809FBA2AF031C53F4CEE9B` | Persisted `FLAG_PRIMARY_FAILED` |

- **Note:** Diagnostic Primary M038 is labeled *NOT A PRODUCTION RELEASE*. It uses the exact unmodified production `panic()` and `try_persist_primary_failed_and_reset()` code paths, with only a single temporary `panic!("M038_DIAGNOSTIC_PANIC_TRIGGER")` call before `_asl_kernel_entry()` (subsequently restored).
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.

**STOP — USER INSPECTION CHECKPOINTS 1 & 2 PENDING.**
