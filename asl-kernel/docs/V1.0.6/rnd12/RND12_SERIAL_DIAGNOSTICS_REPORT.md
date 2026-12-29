# R&D-12 — Serial Diagnostics Report

- **COM1 (`0x3F8`):** `IMPLEMENTED`, `QEMU-VERIFIED` (`VERIFIED-ON-VM`). Defined in `asl-kernel-core/src/lib.rs:27` (`const COM1_PORT: u16 = 0x3F8;`). Polling uses LSR Data Ready (`early_inb(COM1_PORT + 5) & 0x01 != 0`). Existing M0–M6 boot behavior preserved.
- **COM2 (`0x2F8`), COM3 (`0x3E8`), COM4 (`0x2E8`):** Classified **`UNKNOWN/NOT_TESTED`** (no invasive writes or unsolicited bytes transmitted in Wave 1).
- **Physical Hardware:** `VERIFIED-ON-HARDWARE: 0 devices`.
