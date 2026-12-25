# PHASE 07: LIVE EXCEPTION FAULT INJECTION & IST1 RUNTIME ACCEPTANCE REPORT

**Mission ID:** `PHASE_07_LIVE_EXCEPTION_FAULT_INJECTION_AND_IST1_RUNTIME_ACCEPTANCE`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Final Status:** **PARTIAL** (Live QEMU `[ASL EXCEPTION]` `#GP` handler verified with full register dump and controlled halt; per-AP `TSS`/`IST1`/`LTR` verified on `-smp 2` and `-smp 6 -m 8G`; individual `#PF`/`#DF` triggers **NOT TESTED**; physical hardware **NOT TESTED**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Live Exception Fault-Injection Evidence (`v104_phase07_fault_ud.log`)

Disposable QEMU UEFI `-M q35 -smp 2 -m 512M` fault-injection run (reverted immediately after capture):
```text
======================= [ASL EXCEPTION] =======================
VECTOR: 0x000D (#GP - General Protection Fault)
ERROR:  0x0000000000000032
RIP:    0xFFFFFFFF801064E1 | CS: 0x0028
RSP:    0xFFFFFFFF8018BFA0 | SS: 0x0030
RFLAGS: 0x0000000000010007 | RBP: 0xFFFF80001BB81348
===============================================================
[ASL-CORE] Secondary kernel notified. Controlled Halt Active.
```

---

## 2. Per-AP TSS/IST1, QEMU Matrix & Regressions

- **Per-AP `TSS`/`IST1`/`LTR`:** **PASS** (`v104_phase07_ap_tss_smp2.log`, `v104_phase07_ap_tss_smp6.log`).
- **Subsystem Regressions:** `asl-hal` (36/36), `asl-memory` (18/18), `asl-net` (19/19), `asl-storage` (100/100), `asl-sched` (12/12), `asl-afdx-ipc` (4/4), `cargo check` (**PASS**), `cargo build --release` (**PASS**).
- **Preservation Lock:** Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
