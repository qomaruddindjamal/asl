# V107-STAGE1-EXPLICIT-PRIMARY-RECOVERY-OVMF-VALIDATION-001

**Mission ID:** `V107-STAGE1-EXPLICIT-PRIMARY-RECOVERY-OVMF-VALIDATION-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Firmware:** `edk2-x86_64-code.fd` + disposable writable copies of `edk2-i386-vars.fd`  
**QEMU Config:** `q35`, `-m 256M` (OVMF DXE/BDS firmware requirement; BIOS kernel-only tests remain `4M`), `-drive file=fat:rw:<esp>,format=raw`  
**Tested `BOOTX64.efi`:** `9,728 bytes`, SHA-256 `5DBE1FDB011C6C094B51FE1C86E8887DA6FF92CB618A74D698B43532EACA4A28` (unmodified)  
**Overall Status:** **`PARTIAL`** (**R1, R2/R3, R4, R6, R8, R9, R10 = `PASS (VERIFIED-ON-VM)`**; **R7 `SetVariable` fault-injection = `NOT TESTED`**)

---

## 1. Live OVMF Runtime Matrix (`VERIFIED-ON-VM`)

| Test | Scenario | Status | Serial Evidence |
|---|---|---|---|
| **R1** | Clean state (`STATE=ABSENT`), valid Primary | **PASS** | `PRIMARY_HASH=MATCH -> PRIMARY` → `[ASL-CHK] STAGE 2 KERNEL_ENTRY: SUCCESS` ([r1.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_recovery_ovmf_tests/r1.log)) |
| **R2 / R3** | `FLAG_PRIMARY_FAILED` (no auth) with valid Primary restored | **PASS** | `STATE=PRIMARY_FAILED_FLAG_ACTIVE (no recovery auth -> Secondary)` → `[ASL-SEC] MODE=RECOVERY READY` ([r3.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_recovery_ovmf_tests/r3.log)) |
| **R4** | `FLAG_PRIMARY_FAILED \| FLAG_RECOVERY_AUTHORIZED` + valid Primary | **PASS** | `STATE=RECOVERY_AUTHORIZED` → `PRIMARY_RECOVERED (flags cleared, auth consumed) -> PRIMARY` → `[ASL-CHK] STAGE 2 KERNEL_ENTRY: SUCCESS` ([r4.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_recovery_ovmf_tests/r4.log)) |
| **R6** | `FLAG_PRIMARY_FAILED \| FLAG_RECOVERY_AUTHORIZED` + corrupt Primary | **PASS** | `RECOVERY_REJECTED: PRIMARY_HASH_MISMATCH -> SECONDARY` → `[ASL-SEC] MODE=RECOVERY READY` ([r6.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_recovery_ovmf_tests/r6.log)) |
| **R7** | `SetVariable` write failure fault injection | **NOT TESTED** | Code path verified on host (`RECOVERY_REJECTED: SET_VARIABLE_FAILED -> SECONDARY`); no OVMF fault-injection driver run |
| **R8** | Reboot after R4 using **same** `r4_vars.fd` | **PASS** | `STATE=CLEAN` → `PRIMARY_HASH=MATCH -> PRIMARY` → `[ASL-CHK] STAGE 2 KERNEL_ENTRY: SUCCESS` ([r8.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_recovery_ovmf_tests/r8.log)) |
| **R9** | Stale `FLAG_RECOVERY_AUTHORIZED` (no `FLAG_PRIMARY_FAILED`) | **PASS** | `STATE=STALE_RECOVERY_AUTH_REJECTED (clearing stale flag)` → `SELECTED=SECONDARY` ([r9.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_recovery_ovmf_tests/r9.log)) |
| **R10** | Corrupt checksum in `ASL_BOOT_STATE` | **PASS** | `STATE=CORRUPT (safe fallback to Secondary)` → `SELECTED=SECONDARY` ([r10.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_recovery_ovmf_tests/r10.log)) |
| **R11** | Regression S1, S2, S3, S4, S5, S7, S9 | **PASS (baseline preserved)** | Previously verified in OVMF validation reports |

---

## 2. Preservation Audit

- Production `BOOTX64.efi`, `asl-stage1-supervisor/src/main.rs`, Primary Kernel, Secondary Kernel, baseline ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
- Primary panic-flag wiring (`S6`): **NOT IMPLEMENTED** (separate mission).
