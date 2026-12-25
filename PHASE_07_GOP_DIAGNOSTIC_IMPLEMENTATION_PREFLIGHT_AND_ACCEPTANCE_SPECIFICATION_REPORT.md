# PHASE 07: GOP DIAGNOSTIC IMPLEMENTATION PREFLIGHT & ACCEPTANCE SPECIFICATION REPORT

**Mission ID:** `PHASE_07_GOP_DIAGNOSTIC_IMPLEMENTATION_PREFLIGHT_AND_ACCEPTANCE_SPECIFICATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (Preflight & acceptance specification complete; GOP implementation **AWAITING APPROVAL**, Diagnostic ISO/USB update **AWAITING SEPARATE APPROVAL**, Physical Acer boot **NOT AUTHORIZED**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. Framebuffer Safety Invariants

- **Address Derivation:** `HHDM_REQUEST.response.offset` + `FRAMEBUFFER_REQUEST.response.base_physical_addr` (`u64`, `checked_add`, no `u32` truncation).
- **Geometry:** `width > 0`, `height > 0`, `bytes_per_pixel == 4`, `pixels_per_scan_line >= width`, `pixels_per_scan_line * bytes_per_pixel * height <= size_bytes`.
- **Mapping:** `validate_framebuffer_memmap` confirms `FrameBuffer` or `Reserved` coverage in Limine memmap; renderer must not write if validation fails.

---

## 2. Early Renderer, Exception Isolation & IST Specification

- **Early Renderer:** Allocator-free, lock-free, fixed-row (`0..16`) `u32` pixel bar at `STAGE 1`, `STAGE 2`, `STAGE 4`, `STAGE 5`, `STAGE 9`, `M6`.
- **Exception Isolation (`M0` IDT/TSS/IST1):**
  - First exception (`#PF`, `#GP`, `#UD`, `#DF`): capture vector, error code, RIP, CR2 (`#PF`), last checkpoint; render to GOP only if `FB_VALIDATED && !IN_EXCEPTION_SCREEN.swap(true, AcqRel)`.
  - Recursive exception / `#DF`: skip GOP, emit to `COM1` (`0x3F8`) only, `cli; hlt`.
- **Fallback:** `COM1` (`0x3F8`) software output (no physical COM1 capture assumed); if neither GOP nor COM1 is usable, `cli; hlt`.

---

## 3. Staged Implementation Plan (Awaiting Approval)

- **Stage A:** Framebuffer invariant enforcement (`asl-kernel-core/src/lib.rs`).
- **Stage B:** Early GOP progress renderer (`asl-kernel-core/src/lib.rs`, `asl-kernel-bin/src/main.rs`).
- **Stage C–D:** Exception-screen isolation + IST1 guard (`asl-kernel-core/src/lib.rs`).
- **Stage E:** QEMU UEFI `-smp 1/2/4/6` + fault-injection + subsystem regressions (`asl-hal`, `asl-memory`, `asl-net`, `asl-storage`, `asl-sched`, `asl-afdx-ipc`).

---

## 4. Preservation Lock Verification

- Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
