# ASL Kernel v1.0.5 — Hardware Compatibility

**Version Status:** `v1.0.5` — **In Development / Not Released**  
**Physical Hardware Devices Tested:** **`0` devices**  
**Hardware Validation Status:** **NOT STARTED**

## Compatibility Statement
Physical hardware compatibility for ASL Kernel `v1.0.5` remains **unverified**.

- **No supported hardware list is claimed.**
- **QEMU emulation evidence does not establish physical hardware compatibility** (real DMA, MMIO timing, firmware/UEFI quirks, ACPI tables, PCIe devices, and physical IRQ delivery are untested).
- **COM1 serial diagnostics** remain **PAUSED** (carried from `v1.0.4`).

## Emulation Scope Only
| Environment | Status | Evidence |
|---|---|---|
| QEMU `x86_64` (`-m 256M`, VirtIO-Net legacy, SLIRP) | **PARTIAL** (boot, scheduler, ARP, SLIRP protocol logs) | [EVIDENCE_INDEX.md](../../../artifacts/release-evidence-v1.0.5/EVIDENCE_INDEX.md) |
| Physical bare-metal hardware | **NOT STARTED** (`0` devices tested) | None |
