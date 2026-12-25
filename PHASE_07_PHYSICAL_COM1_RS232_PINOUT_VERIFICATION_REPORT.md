# PHASE 07: PHYSICAL COM1 RS-232 ELECTRICAL STANDARD & PINOUT VERIFICATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-PHYSICAL-COM1-RS232-PINOUT-VERIFICATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **PARTIAL** (`COM1` `ACPI\PNP0501\0` at `0x3F8-0x3FF / IRQ 4` and RS-232 standard are **VERIFIED**; exact DTE/DCE pinout of the observed female DB9 connector on this specific chassis is **PARTIALLY VERIFIED** pending gender/null-modem verification)

---

## 1. Exact Hardware & Windows COM1 Evidence

- **System:** Acer `Veriton N4660G` (v1.0), Intel Core i5-8500, UEFI BIOS `R01-A2`.
- **Windows PnP & Resources:**
  - `DeviceID`: `ACPI\PNP0501\0` (`COM1`, `Status: OK`)
  - **I/O Port:** `0x000003F8 - 0x000003FF` (`1016..1023`) — **VERIFIED**
  - **IRQ:** `IRQ 4` — **VERIFIED**

---

## 2. Electrical Signaling & DB9 Pinout Assessment

- **Electrical Standard:** **RS-232** (`±3V` to `±15V` bipolar signaling, NOT 3.3V/5V TTL) — **VERIFIED** per Acer Veriton N4660G B360 serial port specifications.
- **Connector Observation:** Photograph shows a **DB9 female** connector on the rear chassis. Standard PC DTE RS-232 is DB9 male (Pin 2 = RXD, Pin 3 = TXD, Pin 5 = GND); a DB9 female port may be wired as DCE or require a DB9 male-to-male gender changer / null-modem cable.
- **Adapter Requirement:** **Genuine USB-to-RS232 adapter** (e.g., FTDI/PL2303/CP210x with RS-232 level-shifter transceiver, supporting `115200` baud, `8N1`, Windows drivers). **Do NOT use a USB-to-TTL adapter.**

---

## 3. Preservation Lock Verification

- Official ISO, experimental ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, source files, firmware, and Git history remain untouched; no physical connection, reboot, commit, or push occurred.
