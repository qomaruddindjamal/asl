# PHASE 07: #UD IDT GATE INSTALLATION & RUNTIME ACCEPTANCE REPORT

**Mission ID:** `PHASE_07_UD_IDT_GATE_INSTALLATION_AND_RUNTIME_ACCEPTANCE`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (`#UD` `0x0006` IDT gate installed and verified in live QEMU UEFI; `#GP` `0x000D` and `#PF` `0x000E` remain **PASS**; `#DF` `0x0008` **NOT TESTED**; physical hardware **NOT TESTED**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Root Cause & Minimal Repair

- **Root Cause:** `asl-kernel/asl-hal/src/x86_fault.rs` registered IDT gates for `#DE (0)`, `#BP (3)`, `#DF (8)`, `#GP (13)`, `#PF (14)`, and `APIC Timer (32)`, but omitted `#UD (6)`.
- **Repair (`asl-kernel/asl-hal/src/x86_fault.rs`):** Added `isr_wrapper_invalid_opcode` (`push 0; push 6; jmp common_isr_stub`) and registered `register_interrupt_handler(6, isr_wrapper_invalid_opcode as *const () as usize, 0);` in `init_x86_64_fault_infrastructure()`.

---

## 2. Live QEMU `#UD` (`0x0006`) Runtime Evidence (`v104_phase07_fault_ud_06_pass.log`)

```text
[ASL-CORE] M0: x86_64 Minimal Fault Infrastructure (IDT/TSS/IST1) Initialized.

======================= [ASL EXCEPTION] =======================
VECTOR: 0x0006 (Hardware Trap / Unknown)
ERROR:  0x0000000000000000
RIP:    0xFFFFFFFF80106582 | CS: 0x0028
RSP:    0xFFFFFFFF8018BFA0 | SS: 0x0030
RFLAGS: 0x0000000000010046 | RBP: 0xFFFF80001BB81348
===============================================================
[ASL-CORE] Secondary kernel notified. Controlled Halt Active.
```

---

## 3. Regression & Preservation Lock

- `#UD (0x0006)`: **PASS** (`v104_phase07_fault_ud_06_pass.log`)
- `#GP (0x000D)`: **PASS** (`v104_phase07_fault_pf_0e.log`)
- `#PF (0x000E)`: **PASS** (`v104_phase07_fault_pf_canon.log`, `CR2=0x00000000DEADBEEF`)
- `asl-hal`: **36 passed; 0 failed** | `cargo check --workspace --target x86_64-unknown-none`: **PASS** | `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`: **PASS**
- Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
