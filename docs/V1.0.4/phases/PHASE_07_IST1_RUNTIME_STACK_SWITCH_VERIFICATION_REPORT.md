# ASL Kernel v1.0.4 — Phase 07 Dedicated IST1 Runtime Stack-Switch Verification Report

**Mission ID:** `ASL-V1.0.4-PHASE-07-IST1-RUNTIME-OBSERVABILITY`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`

---

## 1. Executive Summary

- **#DF Handler Execution:** **PASS** (`v104_phase07_genuine_df_08.log`)
- **IST1 Source Configuration:** **PASS** (`x86_fault.rs`, `asl-kernel-core/src/lib.rs`)
- **BSP Runtime IST1 Stack-Switch Proof:** **PARTIAL** (handler-entry `RSP` and `DOUBLE_FAULT_IST_STACK` bounds are not printed in `v104_phase07_genuine_df_08.log`; no fault trigger was reintroduced into production code)
- **AP Runtime IST1 Stack-Switch Proof:** **PARTIAL** (`AP_TSS` / `IST1` / `LTR 0x18` verified in `v104_phase07_ap_tss_smp2.log` and `v104_phase07_ap_tss_smp6.log`; AP-specific `#DF` not triggered)
- **Production Release Integrity:** **PASS** (`cargo check`, `cargo build --release`, `asl-hal` 36/36 PASS)
- **Bare-Metal Validation:** **DEFERRED / NOT TESTED**
- **COM1:** **PAUSED / NOT READY**
- **Phase 07 Overall Classification:** **PARTIAL**
- **Phase 08 Status:** **HOLD**
- **v1.0.4 Publication Status:** **HOLD**

---

## 2. Workspace and Git Preservation Verification

- **Workspace:** `C:\asl_v1.0.4_phase02`
- **Branch:** `work/v1.0.4-phase-02-pci`
- **HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`
- **Preservation:** No `git reset`, `git clean`, destructive stash, deletion, or overwrite performed. `C:\asl`, official ISO, diagnostic USB (`F:\`), and `fat32_test_writable.img` remain untouched.

---

## 3. BSP/AP TSS Selector Analysis

- **BSP TSS Selector (`TR = 0x38`):** Configured in `asl-hal/src/x86_fault.rs:239-258` (`STATIC_GDT.entries[7..8]`, `lgdt`, `ltr 0x38`).
- **AP TSS Selector (`TR = 0x18`):** Configured in `asl-kernel-core/src/lib.rs:5522-5540` (`AP_GDT_ARRAY[idx][3..4]`, `lgdt`, `ltr 0x18`, verified via `str`).
- **Distinction:** BSP and APs use separate GDTs (`STATIC_GDT` vs `AP_GDT_ARRAY[idx]`), so `0x38` (BSP) and `0x18` (AP) both validly point to their respective 64-bit TSS descriptors.

---

## 4. Per-CPU IST1 Configuration Analysis

- **BSP IST1:** `init_gdt_and_tss()` sets `STATIC_TSS.ist1 = &DOUBLE_FAULT_IST_STACK as u64 + 16384` (`x86_fault.rs:212-214`).
- **IDT Vector 8:** `register_interrupt_handler(8, isr_wrapper_double_fault as *const () as usize, 1)` (`x86_fault.rs:502`) assigns `IST = 1`.
- **AP TSS/IST1:** Verified online in QEMU (`[ASL-AP-TSS] PER-CPU TSS/IST1/LTR VERIFIED`).

---

## 5. Exact `#DF` Execution Path

`CPU hardware exception delivery` -> `IDT vector 8 gate (IST=1)` -> `IST1 stack switch` -> `isr_wrapper_double_fault` (`x86_fault.rs:316-319`, pushes `0`, `8`) -> `common_isr_stub` (`x86_fault.rs:333-360`, saves GPRs, pushes `cr2`, sets `rdi = rsp`) -> `x86_64_fault_dispatcher` (`x86_fault.rs:459-488`).

---

## 6. Diagnostic Architecture

- Added an isolated Cargo feature `diag-df-ist1 = []` in `asl-kernel/asl-hal/Cargo.toml` (disabled by default; not included in production builds).
- No fault triggers were added to production code.

---

## 7. Handler-Entry RSP Evidence

- In `experimental\uefi_diagnostic\v104_phase07_genuine_df_08.log`, `RSP: 0x0000000000000046` is the interrupted context RSP from `ExceptionContext`, not the handler-entry RSP.
- Handler-entry `RSP` (`ctx as *const ExceptionContext as u64`) was not captured in `v104_phase07_genuine_df_08.log`.

---

## 8. IST1 Lower/Upper Bounds

- Defined in `asl-hal/src/x86_fault.rs:101-103` as `DOUBLE_FAULT_IST_STACK: [u8; 16384]`.
- Runtime virtual addresses `IST1_LO` and `IST1_HI` were not printed in `v104_phase07_genuine_df_08.log`.

---

## 9. Runtime Range-Check Result

- `IST1_LO <= HANDLER_ENTRY_RSP < IST1_HI`: **PARTIAL** (unverified in runtime log without reintroducing a `#DF` trigger).

---

## 10. BSP/AP Coverage Distinction

- **BSP:** `#DF` handler execution (`0x0008`) and controlled halt verified in `v104_phase07_genuine_df_08.log`; `IST1` bounds remain **PARTIAL**.
- **AP:** `AP_TSS` / `IST1` / `LTR 0x18` verified in SMP logs; AP-specific `#DF` not tested.

---

## 11. Build and Regression Results

- `cargo test -p asl-hal`: **36/36 PASS**
- `cargo check --workspace --target x86_64-unknown-none`: **PASS**
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`: **PASS**

---

## 12. Modified Files

- `asl-kernel/asl-hal/Cargo.toml`: Added `diag-df-ist1 = []` feature flag.
- `PHASE_07_IST1_RUNTIME_STACK_SWITCH_VERIFICATION_REPORT.md`: Created.

---

## 13. Production-Safety Verification

- No fault triggers exist in production code.
- `diag-df-ist1` is disabled by default; release build (`asl-kernel-bin --release`) is unaffected.

---

## 14. Remaining Limitations

1. Runtime `IST1_LO <= HANDLER_ENTRY_RSP < IST1_HI` bounds were not captured in QEMU without a `#DF` trigger.
2. Bare-metal validation on Acer Veriton N4660G is **DEFERRED / NOT TESTED**.
3. Physical COM1 is **PAUSED / NOT READY**.

---

## 15. Phase 07 Acceptance Recommendation

- Maintain Phase 07 as **PARTIAL**, Phase 08 as **HOLD**, and v1.0.4 publication as **HOLD**.
