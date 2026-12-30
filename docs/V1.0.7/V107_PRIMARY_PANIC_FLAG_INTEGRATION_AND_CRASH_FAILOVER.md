# V107-PRIMARY-PANIC-FLAG-INTEGRATION-AND-CRASH-FAILOVER-001

**Mission ID:** `V107-PRIMARY-PANIC-FLAG-INTEGRATION-AND-CRASH-FAILOVER-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Overall Status:** **`BLOCKED`** (stopped safely per architecture-audit stop condition; **0 production source files modified**)

---

## 1. Pre-Implementation Architecture Audit Findings

Inspection of `asl-kernel-core/src/lib.rs` (panic handler at [lib.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-core/src/lib.rs#L944-L970)) and `asl-hal/src/` established:

1. **No UEFI System Table / Runtime Services request exists** in the Primary Kernel (`LimineEfiSystemTableRequest`, `efi_system_table`, `RuntimeServices`, `set_variable`, `ResetSystem` are all **absent**).
2. **No Runtime Services memory mapping** is maintained after Limine handover (`ExitBootServices` has already occurred before kernel entry).
3. Calling `SetVariable` or `ResetSystem` from `panic()` without a validated, mapped `EFI_RUNTIME_SERVICES` pointer would be **undefined behavior / guaranteed fault**.
4. In compliance with the mission's explicit stop rule (*"Do not invent pointers, hardcode firmware addresses, or perform unsafe calls"*), implementation was **stopped before modifying any Primary source**.

---

## 2. P1–P8 Test Matrix

| Test | Scenario | Status | Reason |
|---|---|---|---|
| **P1** | Normal Primary boot | **PASS (baseline)** | Verified in `S1` / `R1` on OVMF (`PRIMARY_HASH=MATCH -> PRIMARY`) |
| **P2** | Primary panic → `FLAG_PRIMARY_FAILED` → reset → Secondary | **BLOCKED** | No `EFI_RUNTIME_SERVICES` pointer or mapping in Primary |
| **P3** | Fatal exception → `FLAG_PRIMARY_FAILED` → reset → Secondary | **BLOCKED** | Same blocker as P2 |
| **P4** | Secondary Recovery after Primary failure | **PASS (simulated via NV flag)** | Verified in `S5` / `R2` / `R3` |
| **P5** | Persistent failure flag across reboot | **PASS (baseline)** | Verified in `S5` / `S9` |
| **P6** | Failed `SetVariable` handling | **BLOCKED (Primary)** | Primary has no `SetVariable` path; Stage-1 `R7` verified via FI |
| **P7** | Recovery authorization compatibility | **PASS (baseline)** | Verified in `R3`, `R4`, `R5a/b`, `R6`, `R8`, `R9`, `R10` |
| **P8** | Regression | **PASS (baseline)** | 0 source modifications made |

---

## 3. Minimal Compatible Technical Proposal

To enable safe Primary panic-to-Secondary failover in a future authorized mission:

1. **Launcher / Boot Request:** Add a `LimineEfiSystemTableRequest` (`id = [0xc7b1dd30df4c8b88, ...]`, Limine EFI System Table request) and pass `efi_system_table` (physical/virtual pointer) in the handover struct to `asl-kernel-core`.
2. **Runtime Services Mapping:** Validate the `EFI_SYSTEM_TABLE` signature and map the `EFI_RUNTIME_SERVICES` memory regions reported in the Limine memory map (`LIMINE_MEMMAP_EFI_RUNTIME_SERVICES` / type `5` or ACPI/runtime regions) with executable/read-write permissions as required.
3. **Panic Handler Wiring:** In `asl-kernel-core`'s `panic()` (guarded by the existing `SINK_SEDANG_PAKAI` reentrancy flag), call `rs->set_variable("ASL_BOOT_STATE", &ASL_BOOT_VENDOR_GUID, 0x7, 16, &failed_state)` with `FLAG_PRIMARY_FAILED = 0x0001` (never setting `FLAG_RECOVERY_AUTHORIZED`), and only on `EFI_SUCCESS` call `rs->reset_system(EfiResetCold, ...)`.

---

## 4. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Primary Kernel, Secondary Kernel, Stage-1 `BOOTX64.efi`, baseline ISOs, and `C:\asl`:** **UNMODIFIED**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
