# PHASE 07: INDEPENDENT COM1 HARDWARE INVESTIGATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-INDEPENDENT-COM1-HARDWARE-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **PARTIAL** (Windows `COM1` `ACPI\PNP0501\0` at `0x3F8-0x3FF / IRQ 4` with `Serial` driver and RS-232 standard are **VERIFIED**; motherboard-to-DB9-female pinout, DTE/DCE orientation, and straight-through vs. null-modem cable requirement remain **UNVERIFIED** without Acer schematic/FRU documentation or physical probing)

---

## 1. Windows Hardware Inventory

- **Device:** `Communications Port (COM1)` (`ACPI\PNP0501\0`, `Status: OK`, `Service: Serial`) — **VERIFIED**
- **HardwareID:** `{ACPI\VEN_PNP&DEV_0501, ACPI\PNP0501, *PNP0501}` — **VERIFIED**
- **I/O & IRQ:** `0x000003F8 - 0x000003FF`, `IRQ 4` — **VERIFIED**

---

## 2. Generic RS-232 Standards vs. Acer-Specific Verified Facts

| Item | Generic RS-232 Standard | Acer Veriton N4660G Fact | Classification |
|---|---|---|---|
| UART Controller | 16550A-compatible (`*PNP0501`) | `0x3F8-0x3FF`, `IRQ 4`, `Serial` | **VERIFIED** |
| Signaling Standard | RS-232 (`±3V` to `±15V`) | RS-232 per Acer specs | **VERIFIED** |
| Chassis Connector | Typically DB9 male (DTE) | DB9 female (observed) | **VERIFIED** |
| DB9 Pinout (2=RXD, 3=TXD, 5=GND, 7=RTS, 8=CTS) | Standard TIA/EIA-574 DTE | Not published for N4660G female DB9 | **UNVERIFIED** |
| DTE vs. DCE Orientation | PCs are typically DTE | Female DB9 on chassis; unverified | **UNVERIFIED** |
| Straight-Through vs. Null-Modem | Depends on DTE/DCE | Depends on verified pinout | **UNVERIFIED** |

---

## 3. Adapter & Preservation Lock

- **Adapter:** Genuine USB-to-RS232 adapter with DB9 male connector (`115200` baud, `8N1`, Windows drivers) — **PARTIALLY VERIFIED** (cable wiring remains **UNVERIFIED**).
- **Preservation Lock:** No external support inquiry, source modification, ISO/USB modification, firmware change, physical connection, reboot, commit, or push occurred.
