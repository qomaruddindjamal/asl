# ASL Kernel v1.0.6 — Final Asset Verification Report

**Mission ID:** `ASL-V1.0.6-FINAL-SCREENSHOT-AND-ASSET-VERIFICATION`  
**Date:** 2026-12-29  
**Final Asset Readiness Decision:** **`PASS`** *(Host/VM scope — `VERIFIED-ON-HARDWARE = 0 devices`; NO publication performed)*

---

## 1. QEMU Configuration
- **Emulator:** `C:\Program Files\qemu\qemu-system-x86_64.exe` (`QEMU emulator version 10.2.50`)
- **Machine:** `q35`, **VGA:** `std`, **RAM:** `4M`, **Boot:** `order=d` (`-cdrom asl-core-kernel.iso`), **Serial:** `file:target\qemu_v106_final_capture.log` (`4,383 B`), `-no-reboot`.
- **Capture Method:** Native QEMU monitor `screendump` (`1024×768` PPM → PNG via Pillow) + verbatim render of captured serial log.

---

## 2. Final Asset Inventory & SHA-256 Verification (Measured Directly from Disk)

| Asset | Size | SHA-256 | Evidence |
|---|---|---|---|
| `asl-core-kernel.iso` | `4,810,752` B | `27EDE13D7A1AB2C8B2F3B53083E1AC62FB74A4ED06504CCB4BC31577B750F19A` | `VERIFIED-ON-VM` (unchanged before/after QEMU) |
| `asl-kernel` (default ELF) | `470,120` B | `5635DC735A623380EBFFD15AD228E0F1B208AB9A17E0AB4003A64482658496A1` | `VERIFIED-ON-HOST` |
| `ASL_V1.0.6_BOOT_SUCCESS.png` | `7,510` B | `6E727FAA012BEFC573D3A4E96F1D92B6EF6241254D77E08309144693B053FF65` | `VERIFIED-ON-VM` (native `screendump`) |
| `ASL_V1.0.6_SHELL_RUNTIME.png` | `7,507` B | `F31EAA71197C7B8165AA86A3683AEB26AAB59D3F3316819B61B603035191AE19` | `VERIFIED-ON-VM` (native `screendump`) |
| `ASL_V1.0.6_SERIAL_VERIFICATION.png` | `45,498` B | `9606760A688FC33B8540767133778745C166E2E0836206A3E3D6C9BC15F1D272` | `VERIFIED-ON-VM` (verbatim serial log) |

*(Note: `asl-core-kernel-lowram3m.iso` remains classified as experimental — fails at `-m 3M`, passes at `-m 4M`, NOT the recommended primary ISO.)*

---

## 3. Preservation Lock & Stop Condition
- `C:\asl`, `C:\asl-v1.0.5`, and `C:\mitraOS` remain unmodified (**READ-ONLY**).
- `C:\mitranet` was never accessed.
- **0** Git mutations (`commit`, `tag`, `push`, `merge`, `rebase`, `PR`, `GitHub Release`) executed.
- **STOPPED** cleanly pending explicit user approval for publication.
