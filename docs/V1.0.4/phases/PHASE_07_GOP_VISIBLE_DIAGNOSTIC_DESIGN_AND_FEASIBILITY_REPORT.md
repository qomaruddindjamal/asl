# PHASE 07: GOP-VISIBLE DIAGNOSTIC DESIGN & FEASIBILITY REPORT

**Mission ID:** `PHASE_07_GOP_VISIBLE_DIAGNOSTIC_DESIGN_AND_FEASIBILITY_ASSESSMENT`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (Design & feasibility assessment complete; Phase 01–06 **COMPLETE**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Source Inspection & Existing Architecture

- **`asl-kernel-bin/src/main.rs`:** `FRAMEBUFFER_REQUEST` populates `ASL_HANDOVER_STORAGE.framebuffer` (`base_physical_addr`, `size_bytes`, `width`, `height`, `pixels_per_scan_line`, `bytes_per_pixel`) and logs `[ASL-GOP] FRAMEBUFFER_VALIDATED` before `SMP_REQUEST` and `_asl_kernel_entry`.
- **`asl-kernel-core/src/lib.rs`:** `validate_framebuffer_memmap` validates framebuffer coverage against the Limine memory map, `M0` installs IDT/TSS/IST1 (`#PF`, `#GP`, `#UD`, `#DF`), and `FB_CONSOLE` initializes at `M6`.

---

## 2. Proposed GOP-Visible Diagnostic Design (Not Yet Implemented)

1. **Early Color-Bar / Progress-Bar Checkpoints:** Before `FB_CONSOLE` init, draw a small, fixed-height horizontal progress bar at row `0..16` of the Limine HHDM-mapped GOP framebuffer (`HHDM_OFFSET + base_physical_addr`) at each stage:
   - `STAGE 1` (UEFI/Limine), `STAGE 2` (Kernel Entry), `STAGE 4` (Memory/CR3), `STAGE 5` (GDT/IDT), `STAGE 9` (SMP), `M6` (Boot Ready).
   - **Proves:** Exact last stage reached visually on bare metal without COM1.
   - **Cannot Prove:** Exact register dump if `#PF` occurs on the framebuffer itself.
2. **Exception-Screen Guard:** In `M0` `#PF`/`#GP`/`#UD`/`#DF` handlers, use an `AtomicBool` recursion guard (`IN_EXCEPTION_SCREEN`). Only render vector/error-code/RIP/CR2 to GOP if `FRAMEBUFFER_VALIDATED` is true and `IN_EXCEPTION_SCREEN` was false; otherwise fall back to `COM1` only and `hlt`.
3. **Fallback:** `COM1` (`0x3F8`) remains active and independent of GOP.

---

## 3. Required Approvals & Preservation Lock

- **Required Approvals:** Separate authorization is required for (1) implementing the GOP-visible diagnostic module, (2) updating the disposable diagnostic ISO/USB, and (3) performing any bare-metal boot test.
- **Preservation Lock:** Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
