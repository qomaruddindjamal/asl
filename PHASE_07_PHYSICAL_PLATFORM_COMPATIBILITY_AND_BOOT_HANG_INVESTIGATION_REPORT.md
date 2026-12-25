# PHASE 07: PHYSICAL PLATFORM COMPATIBILITY & BOOT HANG INVESTIGATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-PHYSICAL-PLATFORM-COMPATIBILITY-AND-BOOT-HANG-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **PARTIAL** (Actual Acer hardware inventory, Physical-vs-QEMU compatibility matrix, and ranked root-cause hypotheses completed; exact physical hang stage remains **UNKNOWN** without bare-metal COM1/GOP capture)

---

## 1. Verified Acer Hardware Inventory

- **System:** Acer `Veriton N4660G` (v1.0), UEFI BIOS `R01-A2` (2019-01-04), Secure Boot `Enabled`
- **CPU:** `Intel(R) Core(TM) i5-8500 CPU @ 3.00GHz` (6 physical cores / 6 logical processors)
- **Memory:** `8,459,407,360` bytes (~8 GiB)
- **Graphics:** `Intel(R) UHD Graphics 630` (`1920x1080`, 32-bit)
- **Network:** `Realtek PCIe GbE Family Controller`, `Intel(R) Wireless-AC 9560 160MHz`
- **Storage:** `V-GEN08SM23AR256HY 256GB` (`RAID` / internal), `SanDisk Cruzer Blade` (`USB`)
- **Serial:** `COM1` (`ACPI\PNP0501\0`, `0x3F8-0x3FF`, `IRQ 4`, RS-232)

---

## 2. Physical-vs-QEMU Compatibility Matrix

| Subsystem | Acer Physical Evidence | QEMU Evidence | Gap |
|---|---|---|---|
| UEFI/Limine | Booted USB, first message shown (**VERIFIED**) | `v104_phase07_chk_smp2.log` (**VERIFIED**) | Physical hang after first message |
| CPU Topology | 6C/6T Core i5-8500 (**VERIFIED**) | 1/2/4 vCPU (**VERIFIED**) | 6-core bare-metal not tested |
| LAPIC / I/O APIC | Hardware present (**INFERRED**) | `EOI SENT` (**VERIFIED**) | Bare-metal MADT/IOAPIC **UNVERIFIED** |
| ACPI/MADT | Not exposed in Windows (**UNVERIFIED**) | `MADT`/`MCFG` (**VERIFIED**) | Bare-metal ACPI **UNVERIFIED** |
| GOP Framebuffer | Intel UHD 630 `1920x1080` (**VERIFIED**) | `[ASL-GOP] FRAMEBUFFER_VALIDATED` (**VERIFIED**) | 64-bit BAR / CR3 mapping on bare metal **UNVERIFIED** |
| VT-d / DMAR | Hardware VT-d capable (**INFERRED**) | `DMAR table ABSENT` in QEMU (**VERIFIED**) | Physical `DMAR` path untested |

---

## 3. Ranked Root-Cause Hypotheses

1. **Rank 1 — GOP Framebuffer / `FB_CONSOLE` Mapping:** Physical Intel UHD 630 GOP framebuffer may reside at a 64-bit BAR or unmapped address after `CR3` paging changes, causing `#PF` -> `#DF` or silent black screen.
2. **Rank 2 — Early Exception (`#PF`/`#GP`) Without GOP Output:** `M0` exception handlers log to `COM1` (`0x3F8`) only, leaving the screen black if a fault occurs.
3. **Rank 3 — Physical VT-d `DMAR` / 6-Core LAPIC:** QEMU had `DMAR table ABSENT`, whereas physical i5-8500 exposes hardware `DMAR` and 6-core LAPIC topology.

---

## 4. Recommended Next Diagnostic Action & Preservation Lock

- **Next Action:** No software-only remediation is justified without bare-metal evidence. Next step is to capture bare-metal `COM1` serial output (or GOP-safe checkpoint output) using the already-instrumented `[ASL-CHK]` build.
- **Preservation Lock:** Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical boot, commit, or push occurred.
