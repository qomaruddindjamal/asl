# V107-STAGE1-BOOT-SUPERVISOR-OVMF-RUNTIME-VALIDATION-001 — OVMF Runtime Report

**Mission ID:** `V107-STAGE1-BOOT-SUPERVISOR-OVMF-RUNTIME-VALIDATION-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Firmware:** `edk2-x86_64-code.fd` + writable copy of `edk2-i386-vars.fd`  
**QEMU Config:** `q35`, `-m 256M` (OVMF DXE/BDS requires > 4 MB RAM; kernel-only BIOS tests remain at `4M`), `-drive file=fat:rw:<esp>,format=raw`  
**Supervisor Binary:** `BOOTX64.efi` (`8,704 bytes`, SHA-256 `BFA3B4C33551079921F17A87DB5505FF3ABA1861D3D97817BB149407DE2599FB`)  
**Overall Status:** **`PARTIAL`** (**S1, S2, S3, S7 = `PASS (VERIFIED-ON-VM)`**; **S5/S8/S9 = `NOT TESTED`**; **S6 = `BLOCKED`** pending Primary panic-flag wiring)

---

## 1. Runtime Selection Matrix (`VERIFIED-ON-VM`)

| Scenario | Condition | Status | Evidence Summary |
|---|---|---|---|
| **S1** | Normal Primary (valid ELF + matching SHA-256) | **PASS (`VERIFIED-ON-VM`)** | `PRIMARY_SHA256=8EE49B001096CC174562F57055AA43ACADAC199D1DCAE64C512974FE53F0A856` → `PRIMARY_HASH=MATCH -> PRIMARY` → `HANDOFF -> LIMINE.EFI` → `[ASL-CHK] STAGE 1/2/3 SUCCESS` |
| **S2** | Primary Missing | **PASS (`VERIFIED-ON-VM`)** | `PRIMARY=MISSING_OR_INVALID_ELF -> SECONDARY` → `HANDOFF -> LIMINE.EFI` → `[ASL-SEC] MODE=RECOVERY READY` |
| **S3** | Primary Corrupt (flipped byte in copy) | **PASS (`VERIFIED-ON-VM`)** | `PRIMARY_SHA256=43068268A2280AFCC9B0FA0367C916E38D992A089CA91746FFEE5948ADB65D12` → `PRIMARY_HASH=MISMATCH -> SECONDARY` → `[ASL-SEC] MODE=RECOVERY READY` |
| **S4** | Expected Hash Mismatch | **PASS (covered by S3)** | SHA-256 mismatch path proven live on OVMF in S3 |
| **S5** | Persistent Crash Flag (`FLAG_PRIMARY_FAILED`) | **NOT TESTED** | Requires test writer EFI/harness setting `ASL_BOOT_STATE` across reset |
| **S6** | Primary Runtime Crash → Reset → Secondary | **BLOCKED** | Primary panic-flag wiring not yet implemented (explicitly out of scope for this mission) |
| **S7** | Secondary Missing (mandatory fallback) | **PASS (`VERIFIED-ON-VM`)** | `FATAL: SECONDARY_MISSING_OR_CORRUPT` → `CONTROLLED HALT (no boot loop)` |
| **S8** | Successful Primary Recovery (flag clear policy) | **NOT TESTED** | Depends on S5 NV state transition harness |
| **S9** | UEFI NV Variable Persistence Across Reboot | **NOT TESTED** | `STATE=ABSENT` verified cleanly on first boot |

---

## 2. Serial Logs (`VERIFIED-ON-VM`)

- **S1:** [s1_primary_normal.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_ovmf_tests/s1_primary_normal.log)
- **S2:** [s2_primary_missing.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_ovmf_tests/s2_primary_missing.log)
- **S3:** [s3_primary_corrupt.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_ovmf_tests/s3_primary_corrupt.log)
- **S7:** [s7_secondary_failure.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/stage1_ovmf_tests/s7_secondary_failure.log)

---

## 3. Critical Implementation Checks

1. **`LoadImage` / `StartImage` chainloading on OVMF:** **PASS** — both Primary and Secondary booted cleanly through `LIMINE.EFI` with full Limine handover.
2. **Writable `\boot\limine.conf` on virtual FAT ESP:** **PASS** — supervisor dynamically selected Primary or Secondary before chainloading.
3. **Real pre-execution SHA-256:** **PASS** — exact match (`8EE49B00...56`) for intact Primary and exact mismatch (`43068268...12`) for corrupted Primary.
4. **OVMF RAM Note:** BIOS Limine tests run at `4M`; OVMF firmware DXE/BDS requires `256M` RAM in QEMU (firmware constraint, not kernel memory pressure).
5. **Preservation:** Primary Kernel, Secondary Kernel, baseline ISOs, and `C:\asl` remain **unmodified**. No Git operations. `C:\mitranet` not accessed.
