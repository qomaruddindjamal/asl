# PHASE 07: ACER COM1 EXPANSION ASSEMBLY IDENTIFICATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-ACER-COM1-EXPANSION-ASSEMBLY-IDENTIFICATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **PARTIAL** (Acer Veriton N4660G B360 optional serial-port module confirmed, but exact FRU part number, DTE/DCE orientation, and DB9 female pinout are **UNVERIFIED** in public Acer documentation)

---

## 1. Expansion Assembly & Documentation Findings

- **Assembly Part Number:** **UNVERIFIED** (Acer manages optional modular COM1 cables via localized service/FRU pools tied to the unit's SNID rather than publishing a single global public part number).
- **Applicable Hardware:** Acer Veriton N4660G (Intel B360 chipset, `COM1` `ACPI\PNP0501\0` at `0x3F8-0x3FF / IRQ 4`, RS-232).
- **DTE/DCE & Pinout:** **UNVERIFIED** (not inferred from DB9 female gender).
- **Adapter Requirements:** Genuine USB-to-RS232 adapter with DB9 male connector, `115200` baud, `8N1`, Windows drivers; cable wiring (straight-through vs. null-modem) remains **UNVERIFIED** until pinout is confirmed.

---

## 2. Recommended Next Step & Preservation Lock

- **Next Step:** Look up the unit's SNID on the official Acer Support portal (`acer.com`) or submit a technical inquiry to Acer Support requesting the exact FRU part number and DB9 pinout (DTE vs. DCE) for the Veriton N4660G optional COM1 cable.
- **Preservation Lock:** No source, ISO, USB (`F:\`), `fat32_test_writable.img`, firmware, physical connection, reboot, commit, or push occurred.
