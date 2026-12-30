# V107-STAGE1-BOOT-SUPERVISOR-PERSISTENCE-RECOVERY-VALIDATION-001

**Mission ID:** `V107-STAGE1-BOOT-SUPERVISOR-PERSISTENCE-RECOVERY-VALIDATION-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Firmware:** `edk2-x86_64-code.fd` + disposable writable `s5_vars.fd` (copied from `edk2-i386-vars.fd`)  
**QEMU Config:** `q35`, `-m 256M` (OVMF DXE/BDS firmware requirement; BIOS kernel-only tests remain `4M`), `-drive file=fat:rw:<esp>,format=raw`  
**Overall Status:** **`PARTIAL`** (**S5 = `PASS`**, **S9 = `PASS (core NV persistence)`**, **S8 = `BLOCKED / NOT IMPLEMENTED`** — clear-flag recovery policy not yet implemented in `BOOTX64.EFI`)

---

## 1. S5, S8, S9 Test Matrix

| Test | Description | Status | Evidence Type |
|---|---|---|---|
| **S5** | Persistent Primary Failure Flag (`FLAG_PRIMARY_FAILED`) across reboot | **PASS** | **`VERIFIED-ON-VM`** — Same `s5_vars.fd` preserved between Boot 1 (write) and Boot 2 (unmodified `BOOTX64.efi`); Secondary selected even with valid Primary on ESP |
| **S8** | Primary Recovery & Stale Flag Clear Policy | **BLOCKED / NOT IMPLEMENTED** | Production `BOOTX64.EFI` reads `ASL_BOOT_STATE` but does not call `SetVariable` to clear `FLAG_PRIMARY_FAILED` |
| **S9** | UEFI NV Variable Persistence (`ASL_BOOT_STATE`, `NV\|BS\|RT`, GUID `{A51C0001-...-0107}`) | **PASS (persistence + absent state)** | **`VERIFIED-ON-VM`** — `s5_vars.fd` hash changed after `SetVariable` and survived VM restart; absent state verified in S1 |

---

## 2. OVMF Variable Store Hash Proof (`s5_vars.fd`)

| Stage | SHA-256 |
|---|---|
| Before `SetVariable` (fresh copy of `edk2-i386-vars.fd`) | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` |
| After Boot 1 (`WRITER.efi` sets `FLAG_PRIMARY_FAILED=1`) | `9B0B4E158847483763E3520C97DCC3B978EA896565A6F932BFA78F4E7C23CCBA` (**`CHANGED=True`**) |
| Boot 2 (SAME `s5_vars.fd`, unmodified `BOOTX64.efi`) | Read `FLAG_PRIMARY_FAILED` active → selected Secondary |

---

## 3. Serial Log Excerpts (`VERIFIED-ON-VM`)

- **Boot 1 (`WRITER.efi`):** [s5_boot1_write.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_nv_tests/s5_boot1_write.log)
  ```text
  [NV-TEST-WRITER] SET_VARIABLE ASL_BOOT_STATE (FLAG_PRIMARY_FAILED=1) OK
  ```
- **Boot 2 (Unmodified `BOOTX64.efi`, same `s5_vars.fd`, valid Primary present):** [s5_boot2_persist.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_nv_tests/s5_boot2_persist.log)
  ```text
  [ASL-STAGE1] BOOT SUPERVISOR v1.0.7 START
  [ASL-STAGE1] STATE=PRIMARY_FAILED_FLAG_ACTIVE (selecting Secondary)
  [ASL-STAGE1] SELECTED=SECONDARY (Limine chainload)
  [ASL-STAGE1] HANDOFF -> LIMINE.EFI
  [ASL-SEC] SECONDARY KERNEL INDEPENDENT BOOT START
  [ASL-SEC] MODE=RECOVERY READY (interactive shell active; no controlled halt)
  ASL-SEC-RECOVERY>
  ```

---

## 4. Preservation Audit & Roadmap Status

- **Source changes:** **None** to Primary, Secondary, or production `asl-stage1-supervisor` (only disposable `target\stage1_nv_tests\nv_writer` test helper created).
- **Previously passing tests preserved:** S1, S2, S3, S4, S7 all remain intact.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
- **Remaining v1.0.7 blockers:**
  1. **S8:** Implement documented `ASL_BOOT_STATE` clear-flag / recovery policy in `BOOTX64.EFI`.
  2. **S6:** Primary panic-flag wiring to set `ASL_BOOT_STATE` and trigger reset (separate mission).
