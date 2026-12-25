# PHASE 07: AP TSS, LTR & LIVE EXCEPTION RUNTIME VALIDATION REPORT

**Mission ID:** `PHASE_07_AP_TSS_LTR_AND_LIVE_EXCEPTION_RUNTIME_VALIDATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Final Status:** **PARTIAL** (Per-AP `TSS`/`IST1`/`lgdt`/`ltr`/`str` and CR3 GOP validation **PASS** in QEMU UEFI `-smp 2` and `-smp 6 -m 8G`; live `#PF`/`#GP`/`#UD`/`#DF` fault-injection tests remain **NOT TESTED**; physical hardware **NOT TESTED**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Per-AP TSS, IST1 & LTR Implementation

- **`asl-kernel/asl-kernel-core/src/lib.rs` (`gop_diag::init_ap_tss_ist1`):**
  - Allocates per-CPU `AP_TSS_ARRAY[idx]` (`ApTss`), `AP_GDT_ARRAY[idx]` (`[u64; 5]`), and `AP_IST1_STACKS[idx]` (`4096` bytes, 16-byte aligned).
  - Sets `AP_TSS_ARRAY[idx].ist[0]` to the top of `AP_IST1_STACKS[idx]`, encodes the 16-byte 64-bit TSS descriptor at selector `0x18`, executes `lgdt`, `ltr 0x18`, and verifies `str == 0x18`, incrementing `AP_TSS_ONLINE_COUNT`.
- **`asl-kernel/asl-kernel-bin/src/main.rs` (`asl_ap_entry`):**
  - Calls `init_ap_tss_ist1(lapic_id as usize)` on every AP before entering the concurrent workload, and BSP logs `[ASL-AP-TSS] PER-CPU TSS/IST1/LTR VERIFIED` when `AP_TSS_ONLINE_COUNT >= expected_aps`.

---

## 2. QEMU UEFI Runtime Evidence

- **`-M q35 -smp 2 -m 512M` (`v104_phase07_ap_tss_smp2.log`):**
  - `[ASL-GOP-CR3] FULL RANGE PAGE TABLE VERIFIED`
  - `[ASL-AP-TSS] PER-CPU TSS/IST1/LTR VERIFIED`
  - `[ASL-CHK] STAGE 9 SMP_AP_STARTUP: SUCCESS` — **PASS**
- **`-M q35 -smp 6 -m 8G` (`v104_phase07_ap_tss_smp6.log`):**
  - `[ASL-GOP-CR3] FULL RANGE PAGE TABLE VERIFIED`
  - `[ASL-AP-TSS] PER-CPU TSS/IST1/LTR VERIFIED` (all 5 APs loaded `TR=0x18` with dedicated `IST1` stacks)
  - `[ASL-CHK] STAGE 9 SMP_AP_STARTUP: SUCCESS` — **PASS**
- **Live Fault Injection (`#PF`, `#GP`, `#UD`, `#DF`):** **NOT TESTED** in this run.

---

## 3. Preservation Lock Verification

- Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
