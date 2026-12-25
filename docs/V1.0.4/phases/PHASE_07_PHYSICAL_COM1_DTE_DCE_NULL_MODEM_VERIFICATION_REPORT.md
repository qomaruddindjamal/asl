# PHASE 07: PHYSICAL COM1 DTE/DCE & NULL-MODEM VERIFICATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-PHYSICAL-COM1-DTE-DCE-NULL-MODEM-VERIFICATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **PARTIAL** (Motherboard `Veriton N4660G` B360 `COM1` `0x3F8/IRQ4` and RS-232 standard are **VERIFIED**; exact DTE/DCE orientation and female DB9 pinout are **UNVERIFIED** in public Acer documentation)

---

## 1. Motherboard & DTE/DCE Determination

- **Motherboard:** Acer `Veriton N4660G` (v1.0, Intel B360 chipset), `ACPI\PNP0501\0` (`0x3F8-0x3FF`, `IRQ 4`) — **VERIFIED**.
- **DTE/DCE Orientation:** **UNVERIFIED** (Acer public specifications do not publish a board-level schematic or pinout for the optional female DB9 expansion cable; per mission rules, DTE/DCE is not inferred from connector gender alone).
- **Straight-Through vs. Null-Modem:** **UNVERIFIED** until TX/RX orientation is confirmed.

---

## 2. Adapter Connector Configuration

- **Adapter:** Genuine USB-to-RS232 adapter with **DB9 male** connector (mates physically with chassis **DB9 female** port), `115200` baud, `8N1`, Windows drivers, no flow control (**PARTIALLY VERIFIED**).

---

## 3. Preservation Lock Verification

- Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical connection, reboot, commit, or push occurred.
