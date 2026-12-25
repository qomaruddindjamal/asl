# PHASE 07: PHYSICAL BOOT BLACKSCREEN ROOT-CAUSE INVESTIGATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-PHYSICAL-BOOT-BLACKSCREEN-ROOT-CAUSE-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Final Status:** **PARTIAL** (Chronological boot timeline and QEMU UEFI isolation complete; exact physical root cause **UNRESOLVED** without physical COM1 serial capture or GOP checkpointing)

---

## 1. Confirmed Physical Incident Observations

- **Hardware:** Acer Veriton N4660G, Intel Core i5-8500 (6C/6T), ~8 GiB RAM, UEFI.
- **Observed:** Diagnostic USB booted via UEFI, first ASL kernel message appeared, then display turned completely black and machine became unresponsive (Ctrl+Alt+Del ineffective; forced power-off required). Windows booted normally afterward with Secure Boot restored to `Enabled`.

---

## 2. Chronological Kernel Boot Timeline

| Stage | Initialization | QEMU UEFI Evidence (`v104_phase07_uefi_pflash_qemu.log`) | Physical Hardware Evidence | Status |
|---|---|---|---|---|
| 1 | UEFI/Limine handoff | `BdsDxe: starting Boot0001` | USB booted via UEFI | **PASS** |
| 2 | Kernel entry (`main.rs`) | `[ASL-LAUNCHER] M1` | First visible message appeared | **PASS** |
| 3 | Early console / SMP | `[ASL-SMP] MULTICORE TEST COMPLETE` | Black screen observed | **UNKNOWN** |
| 4 | Memory/paging (`M4`) | `[ASL-CORE] M4` | Not observed | **UNKNOWN** |
| 5 | GDT/IDT (`M0`) | `[ASL-CORE] M0` | Not observed | **UNKNOWN** |
| 6 | ACPI / VT-d | `[ASL-ACPI] MADT/MCFG` | Not observed | **UNKNOWN** |
| 7 | LAPIC/APIC | `[ASL-APIC] EOI SENT` | Not observed | **UNKNOWN** |
| 8 | Timer | `Local APIC Timer Initialized` | Not observed | **UNKNOWN** |
| 9 | SMP/AP startup | `[ASL-SMP] ALL EXPECTED APS ONLINE` | Not observed | **NOT TESTED** |
| 10 | Final kernel init | `M6: Kernel Cold Boot Complete` | Not observed | **NOT TESTED** |

---

## 3. Root-Cause Hypotheses (Unverified on Bare Metal)

1. **GOP Framebuffer / `FB_CONSOLE`:** Physical Intel UHD 630 GOP framebuffer may reside at a 64-bit BAR or unmapped address after paging/CR3 changes, or `FB_CONSOLE` clears/writes fail silently.
2. **Early Exception (`#PF`/`#GP`) Without GOP Output:** `M0` exception handlers log to `COM1` (`0x3F8`), not to the GOP framebuffer, resulting in a black screen if a fault occurs.
3. **Physical VT-d DMAR / APIC / PCI Differences:** QEMU `-M q35` had `DMAR table ABSENT`, whereas physical Intel i5-8500 exposes hardware VT-d DMAR and 6-core LAPIC/IOAPIC topology.

---

## 4. Minimal Recommended Remediation & Next Mission

1. **Next Mission:** Add minimal boot-stage checkpoint logging to both `COM1` and `FB_CONSOLE` (when valid), plus early exception/panic output to `FB_CONSOLE`, and connect a physical `COM1` serial capture cable before any physical retest.
2. **Preservation Lock:** Official ISO, experimental ISO, `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical retest occurred.
