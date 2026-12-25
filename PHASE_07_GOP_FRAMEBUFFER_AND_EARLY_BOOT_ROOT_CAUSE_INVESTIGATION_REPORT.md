# PHASE 07: GOP FRAMEBUFFER & EARLY BOOT ROOT-CAUSE INVESTIGATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-GOP-FRAMEBUFFER-AND-EARLY-BOOT-ROOT-CAUSE-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **COMPLETE** (GOP handover, CR3/mapping, early boot sequence, exception paths, QEMU UEFI matrix, and regressions documented; physical hardware **NOT TESTED**, physical COM1 **NOT READY**, Phase 07 **PARTIAL**, Phase 08 **HOLD**, v1.0.4 publication **HOLD**)

---

## 1. GOP Framebuffer Handover & CR3 Analysis

- **`asl-kernel-bin/src/main.rs`:** Populates `ASL_HANDOVER_STORAGE.framebuffer` (`base_physical_addr`, `size_bytes`, `width`, `height`, `pixels_per_scan_line`, `bytes_per_pixel`) from `FRAMEBUFFER_REQUEST.response` and emits `[ASL-GOP] FRAMEBUFFER_VALIDATED` when `base_physical_addr != 0`.
- **`asl-kernel-core/src/lib.rs`:** `validate_framebuffer_memmap` checks that the framebuffer range `[fb_base, fb_base + fb_size)` is covered by a `FrameBuffer` or `Reserved` region in the Limine memory map before `FB_CONSOLE` writes to it.
- **Physical Risk (Intel UHD 630):** On bare metal, if the UEFI GOP framebuffer resides at a 64-bit BAR or is not covered by the active `CR3` HHDM/MMIO mapping, `FB_CONSOLE` writes can trigger `#PF` -> `#DF` or a silent black screen while `M0` exception handlers log only to `COM1`.

---

## 2. Early Boot Sequence & Exception Paths

- **Sequence:** `STAGE 1 UEFI_LIMINE_HANDOFF` -> `STAGE 2 KERNEL_ENTRY` -> `STAGE 3 EARLY_CONSOLE` -> `[ASL-GOP]` -> `STAGE 9 SMP_AP_STARTUP` -> `M0` (IDT/TSS/IST1) -> `M4` (Memory/Paging) -> `M5` (Scheduler) -> `M6` (Cold Boot Complete / `FB_CONSOLE`).
- **Exception Paths:** `#PF`, `#GP`, `#UD`, `#DF`, and `NMI` are registered in `M0` with IST1 and emit to `COM1` (`0x3F8`) independently of `FB_CONSOLE`.

---

## 3. QEMU UEFI & Regression Evidence

- **QEMU UEFI:** `-smp 1` (`v104_phase07_chk_smp1.log`), `-smp 2` (`v104_phase07_chk_smp2.log`, `v104_phase07_gop_chk_smp2.log`), `-smp 4` (`v104_phase07_chk_smp4.log`) — all **PASS**.
- **Regressions:** `asl-hal` (36/36), `asl-memory` (18/18), `asl-net` (19/19), `asl-storage` (100/100), `asl-sched` (12/12), `asl-afdx-ipc` (4/4), `cargo check --target x86_64-unknown-none --workspace` (**PASS**), `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release` (**PASS**).

---

## 4. Preservation Lock Verification

- Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
