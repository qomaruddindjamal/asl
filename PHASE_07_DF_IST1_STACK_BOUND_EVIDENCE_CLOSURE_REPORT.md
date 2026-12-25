# ASL Kernel v1.0.4 — Phase 07 Double Fault IST1 Stack-Bound Evidence Closure Report

**Mission ID:** `ASL-V1.0.4-PHASE-07-DF-IST1-STACK-BOUND-EVIDENCE-CLOSURE`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`

---

## 1. Source Configuration Findings

Inspected `C:\asl_v1.0.4_phase02\asl-kernel\asl-hal\src\x86_fault.rs` and `C:\asl_v1.0.4_phase02\asl-kernel\asl-kernel-core\src\lib.rs`:

- **IDT Vector 8 Gate & IST Index:** `register_interrupt_handler(8, isr_wrapper_double_fault as *const () as usize, 1)` (`x86_fault.rs:502`) assigns **IST1** to vector 8 (`#DF`).
- **IST1 Stack Allocation:** `DOUBLE_FAULT_IST_STACK` is a 16 KiB static array (`DOUBLE_FAULT_IST_STACK_SIZE = 16384`, `x86_fault.rs:101-103`).
- **TSS IST1 Pointer (BSP):** `init_gdt_and_tss()` sets `(*tss_ptr).ist1 = core::ptr::addr_of_mut!(DOUBLE_FAULT_IST_STACK) as u64 + DOUBLE_FAULT_IST_STACK_SIZE as u64` (`x86_fault.rs:212-214`), loads `STATIC_GDTR` via `lgdt`, and loads `TR = 0x38` via `ltr` (`x86_fault.rs:247-258`).
- **AP TSS & LTR Sequence:** `asl-kernel-core/src/lib.rs:5520-5540` initializes per-AP GDT/TSS, executes `lgdt`, `ltr 0x18`, verifies `str == 0x18`, and increments `AP_TSS_ONLINE_COUNT`.
- **#DF Handler Entry:** `isr_wrapper_double_fault` (`x86_fault.rs:316-319`) pushes dummy error code `0`, pushes vector `8`, and jumps to `common_isr_stub` (`x86_fault.rs:333-360`), which saves GPRs, pushes `cr2`, and passes `rdi = rsp` (`*const ExceptionContext`) to `x86_64_fault_dispatcher`.

**Conclusion:** Source configuration establishes a valid dedicated 16 KiB IST1 stack for `#DF` on BSP and per-CPU TSS/IST1/LTR on APs.

---

## 2. Existing Log Findings

Inspected `experimental\uefi_diagnostic\v104_phase07_genuine_df_08.log`:

- **`#DF` Vector `0x08`:** Present (`VECTOR: 0x0008 (#DF - Double Fault)`).
- **Controlled Halt Confirmation:** Present (`[ASL-CORE] Secondary kernel notified. Controlled Halt Active.`).
- **Handler-Entry RSP:** **Not present.** The logged `RSP: 0x0000000000000046` is the interrupted context RSP from the exception frame, not the handler-entry RSP.
- **IST1 Stack Boundaries:** **Not present.**
- **Proof RSP Lies Within IST1 Boundaries:** **Not present** in the existing log.

---

## 3. IST1 Stack Boundary & Handler-Entry RSP Evidence

- **IST1 Stack Lower/Upper Boundaries:** Defined in source as `DOUBLE_FAULT_IST_STACK` (`16384` bytes), but runtime virtual addresses were not printed in `v104_phase07_genuine_df_08.log`.
- **Handler-Entry RSP:** Not printed in `v104_phase07_genuine_df_08.log`.

---

## 4. Runtime Verification Result

- **#DF Handler Execution:** **PASS** (verified in `v104_phase07_genuine_df_08.log`).
- **IST1 Configuration:** **PASS** (verified in `x86_fault.rs` and `lib.rs`).
- **Runtime IST1 Stack-Switch Proof:** **PARTIAL** — no source modification or fault-trigger reintroduction was performed to avoid altering production code, so runtime `IST1_LO <= handler_rsp < IST1_HI` bounds were not captured in QEMU.

---

## 5. Tests Executed

- Read-only source inspection (`x86_fault.rs`, `lib.rs`), log inspection (`v104_phase07_genuine_df_08.log`), and git baseline verification (`work/v1.0.4-phase-02-pci`, `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`).
- No new QEMU or cargo test runs were executed in this mission.

---

## 6. Modified Files

- None (only this report `PHASE_07_DF_IST1_STACK_BOUND_EVIDENCE_CLOSURE_REPORT.md` was created).

---

## 7. Remaining Limitations

1. **Runtime IST1 Stack-Switch Bounds:** `v104_phase07_genuine_df_08.log` does not log `DOUBLE_FAULT_IST_STACK` bounds or handler-entry `RSP`.
2. **Bare-Metal Validation:** **DEFERRED / NOT TESTED** per user decision.
3. **Physical COM1:** **PAUSED / NOT READY**.

---

## 8. Updated Phase 07 Assessment Recommendation

- **#DF Handler Execution:** **PASS**
- **IST1 Configuration:** **PASS**
- **Runtime IST1 Stack-Switch Proof:** **PARTIAL**
- **Bare-Metal Validation:** **DEFERRED / NOT TESTED**
- **COM1:** **PAUSED / NOT READY**
- **Phase 07 Overall Status:** Remains **PARTIAL**; Phase 08 and v1.0.4 publication remain on **HOLD**.
