# PHASE 07: PHYSICAL SERIAL CAPTURE READINESS AUDIT REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-PHYSICAL-SERIAL-CAPTURE-READINESS-AUDIT`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Mission Status:** **PARTIAL** (`COM1` `ACPI\PNP0501\0` is detected and `OK` in Windows, and ASL `0x3F8` 115200 8N1 is verified in QEMU; physical connector type, pinout, and RS-232 vs TTL electrical levels on the Acer Veriton N4660G chassis are **UNKNOWN** without physical/manual inspection)

---

## 1. Hardware & Windows COM1 Evidence

- **System:** Acer Veriton N4660G, Intel Core i5-8500, UEFI BIOS `R01-A2`.
- **Windows PnP:** `COM1` (`ACPI\PNP0501\0`, `Status: OK`) — confirms motherboard 16550A-compatible UART is enabled in firmware.
- **Physical Connector / Pinout / Signaling:** **UNKNOWN** from Windows WMI/PnP alone (do NOT assume DB9 RS-232 vs internal motherboard header without visual/manual verification).

---

## 2. ASL COM1 Configuration

- **I/O Base:** `0x3F8` (COM1)
- **Baud / Format:** `115200` baud, `8N1` (8 data bits, no parity, 1 stop bit), FIFO enabled, no flow control.
- **Capture Software (Windows):** PuTTY / Tera Term (`Serial`, `115200`, `8N1`, Flow Control: `None`, session logging to file).

---

## 3. Recommendation & Preservation Lock

- **Recommendation:** Visually inspect the Acer Veriton N4660G rear I/O / motherboard manual to confirm DB9 RS-232 vs internal header before connecting any USB-to-RS232 or USB-to-TTL adapter.
- **Preservation Lock:** Official ISO, diagnostic USB (`F:\`), `fat32_test_writable.img`, firmware, and Git history remain untouched; no physical boot occurred; no commits or pushes occurred.
