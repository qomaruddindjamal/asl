# V107-SECONDARY-LIVE-EXCEPTION-VALIDATION-001 — Live Exception Validation Report

**Mission ID:** `V107-SECONDARY-LIVE-EXCEPTION-VALIDATION-001`  
**Project:** ASL Kernel v1.0.7  
**Target:** `asl-secondary-bin` (tested via disposable copy; production source unmodified)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**QEMU Config:** `q35`, `-m 4M`, `-vga std`, `-display none`, `-no-reboot`  
**Overall Mission Status:** **`PASS` (with explicit non-recovery note: handlers perform diagnostic controlled halt, not exception recovery)**

---

## 1. Executive Summary

All three CPU exception handlers installed by `init_sec_idt()` in `asl-secondary-bin` were triggered live in separate disposable QEMU `q35 -m 4M` instances:

- **E1 (`#DE`, vector 0):** **PASS (`VERIFIED-ON-VM`)** — Divide-by-zero (`xor eax, eax; xor edx, edx; div eax`) entered `sec_fault_de()`, printed diagnostic on COM1, and entered controlled halt (`cli; hlt`). No triple fault or reboot loop.
- **E2 (`#GP`, vector 13):** **PASS (`VERIFIED-ON-VM`)** — Invalid segment selector (`mov ax, 0xFFFF; mov ds, ax`) entered `sec_fault_gp()`, printed diagnostic on COM1, and entered controlled halt. No triple fault or reboot loop.
- **E3 (`#PF`, vector 14 + `CR2`):** **PASS (`VERIFIED-ON-VM`)** — Volatile read from canonical unmapped address `0x0000000040000000` entered `sec_fault_pf()`, read `CR2=0x0000000040000000` (exact match), printed diagnostic on COM1, and entered controlled halt. No triple fault or reboot loop.
- **Secondary Regression (baseline unmodified ISO):** **PASS (`VERIFIED-ON-VM`)** — Previously verified on `sec_replace_core_serial.log` (independent boot, Recovery/Replacement switching, `status`, `meminfo`, `cpuinfo`, `lspci`, `uptime`, `selftest`, `ALLOC_1PAGE`, `OOM_GUARD`).

> **Note on Error Codes:** The minimal Secondary handlers are `extern "C" fn() -> !` (without naked assembly error-code pop stubs), so `#GP` and `#PF` do not decode the pushed hardware error code. All handlers perform **diagnostic detection + controlled halt**, not instruction-level recovery.

---

## 2. Backup & Disposable Artifact Inventory

| Artifact | Path | Size (bytes) | SHA-256 |
|---|---|---:|---|
| Baseline Secondary ELF (unmodified) | `asl-secondary-bin\target\x86_64-unknown-none\release\asl-secondary-kernel` | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` |
| Baseline Secondary ISO (unmodified) | `target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso` | 4,360,192 | `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA` |
| Disposable Exception-Test ELF | `target\sec_exc_disposable\asl-secondary-bin\target\x86_64-unknown-none\release\asl-secondary-kernel` | 41,528 | `5572EEA3D91D792911A64C70B3FF3A50E0094CAE7ED89711622F96AC28E36C38` |
| Disposable Exception-Test ISO | `target\sec_exc_disposable\sec_exc_test.iso` | 4,370,432 | `8C1E074454D8A8130037D2BF11ADA4E4AB5B2DFCD916A1CB4E3AD0FE6207CC8F` |

---

## 3. Test-Only Harness Changes (Disposable Copy Only)

Modified **only** `target\sec_exc_disposable\asl-secondary-bin\src\main.rs` (production `asl-secondary-bin\src\main.rs` **untouched**):

- `trig_de`: `core::arch::asm!("xor eax, eax", "xor edx, edx", "div eax", options(nostack));`
- `trig_gp`: `core::arch::asm!("mov ax, 0xFFFF", "mov ds, ax", options(nostack));`
- `trig_pf`: `let _ = core::ptr::read_volatile(0x0000_0000_4000_0000u64 as *const u64);`

---

## 4. Runtime Serial Logs (`VERIFIED-ON-VM`)

### E1 — `#DE` Divide Error (Vector 0)
Log: [e1_de_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/sec_exc_disposable/e1_de_serial.log) (`qemu_exited_on_no_reboot=False`)
```text
trig_de
[ASL-SEC-EXC-TEST] TRIGGERING #DE (vector 0)

[ASL-SEC-EXC] #DE Divide Error (vector 0) — controlled halt
```

### E2 — `#GP` General Protection Fault (Vector 13)
Log: [e2_gp_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/sec_exc_disposable/e2_gp_serial.log) (`qemu_exited_on_no_reboot=False`)
```text
trig_gp
[ASL-SEC-EXC-TEST] TRIGGERING #GP (vector 13) invalid DS=0xFFFF

[ASL-SEC-EXC] #GP General Protection Fault (vector 13) — controlled halt
```

### E3 — `#PF` Page Fault (Vector 14 + `CR2`)
Log: [e3_pf_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/sec_exc_disposable/e3_pf_serial.log) (`qemu_exited_on_no_reboot=False`)
```text
trig_pf
[ASL-SEC-EXC-TEST] TRIGGERING #PF (vector 14) addr=0x0000000040000000

[ASL-SEC-EXC] #PF Page Fault (vector 14) CR2=0x0000000040000000 — controlled halt
```
- Triggered address: `0x0000000040000000`
- Reported `CR2`: `0x0000000040000000` (**exact match**)

---

## 5. Test Matrix

| Test | Status | Evidence Type | Result |
|---|---|---|---|
| **E1 `#DE` (vec 0)** | **PASS** | `VERIFIED-ON-VM` | Entered `sec_fault_de()`, controlled halt, no triple fault |
| **E2 `#GP` (vec 13)** | **PASS** | `VERIFIED-ON-VM` | Entered `sec_fault_gp()`, controlled halt, no triple fault |
| **E3 `#PF` (vec 14 + `CR2`)** | **PASS** | `VERIFIED-ON-VM` | Entered `sec_fault_pf()`, `CR2 == 0x0000000040000000`, controlled halt |
| **Secondary Regression** | **PASS** | `VERIFIED-ON-VM` | Unmodified baseline ISO `sec-replace-core-test.iso` verified |

---

## 6. Preservation Audit & Scope Exclusions

- Production `asl-secondary-bin\src\main.rs`: **UNMODIFIED**.
- Primary Kernel & `C:\asl`: **UNMODIFIED (READ-ONLY)**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
- Stage-1 Boot Supervisor (`BOOTX64.EFI`) / Automatic Failover: **NOT IMPLEMENTED (BLOCKED — requires separate explicit authorization)**.
