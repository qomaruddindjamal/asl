# R&D-12 — Hardware & Driver Gap Matrix

**Mission ID:** `ASL-V1.0.6-RND12-GROUNDED-HW-AND-ARCH`  
**Workspace:** `C:\asl-v1.0.6\asl-kernel\` (32 Cargo workspace members; `asl-kernel-bin` is a binary-only crate so `cargo test --workspace --lib` executes 31 lib test suites)  
**Physical Hardware Evidence:** `VERIFIED-ON-HARDWARE: 0 devices`

| Subsystem | Implementation Class | Host Evidence | VM (QEMU) Evidence | Hardware Evidence |
|---|---|---|---|---|
| **PCI/PCIe Enumeration (`asl-driver-pci`)** | `IMPLEMENTED`, `TESTED`, `QEMU-VERIFIED` | `VERIFIED-ON-HOST` (15/15 PASS) | `VERIFIED-ON-VM` (6 devices on Bus 0) | `0 devices` |
| **Multi-Bus Bridge & Class Hint (`discovery.rs`)** | `IMPLEMENTED`, `TESTED` | `VERIFIED-ON-HOST` (16 classes incl. USB/Audio/Wi-Fi/BT/GPU/SMBus) | `NOT-ASSESSED` (flat Bus 0 in q35) | `0 devices` |
| **IDT/TSS/IST1 (`#UD` 0x06, `#DF` 0x08, `#PF` 0x0E)** | `IMPLEMENTED`, `QEMU-VERIFIED` | `VERIFIED-ON-HOST` (`asl-hal` 37/37) | `VERIFIED-ON-VM` (`M0` init, vec `0x40` IRQ) | `0 devices` |
| **APIC / MSI-X** | `IMPLEMENTED`, `QEMU-VERIFIED` | `VERIFIED-ON-HOST` | `VERIFIED-ON-VM` (APIC timer + vec `0x42`) | `0 devices` |
| **ACPI (MADT / MCFG / DMAR)** | `IMPLEMENTED`, `PARTIAL` | `VERIFIED-ON-HOST` | `VERIFIED-ON-VM` (MADT/MCFG OK; DMAR absent in q35) | `0 devices` |
| **SMP Startup (Limine `SMP_REQUEST`)** | `IMPLEMENTED`, `QEMU-VERIFIED` | `VERIFIED-ON-HOST` | `VERIFIED-ON-VM` (BSP/MADT/AP enum) | `0 devices` |
| **COM1 (`0x3F8`) Serial** | `IMPLEMENTED`, `QEMU-VERIFIED` | `VERIFIED-ON-HOST` | `VERIFIED-ON-VM` (`4,383 B` log) | `0 devices` |
| **COM2–COM4 (`0x2F8`/`0x3E8`/`0x2E8`)** | `NOT-IMPLEMENTED` | — | — | `UNKNOWN/NOT_TESTED` |
| **NVMe / VirtIO-blk (`asl-storage`)** | `IMPLEMENTED`, `TESTED` | `VERIFIED-ON-HOST` (104/104) | Historical QEMU | `0 devices` |
| **AHCI (`asl-storage/src/ahci.rs`)** | `PARTIAL` (probing only) | `VERIFIED-ON-HOST` (mock MMIO) | `NOT-ASSESSED` | `0 devices` |
| **RAMFS / VFS (`asl-storage`)** | `IMPLEMENTED`, `QEMU-VERIFIED` | `VERIFIED-ON-HOST` | `VERIFIED-ON-VM` (`READBACK VERIFIED`) | `0 devices` |
| **FAT32 / Ext4 (`asl-storage`)** | `PARTIAL` | `VERIFIED-ON-HOST` (Ext4 read-only) | `NOT-ASSESSED` | `0 devices` |
| **USB Mass Storage** | `NOT-IMPLEMENTED` | — | — | `0 devices` |
| **VirtIO-net / `asl-net`** | `IMPLEMENTED`, `TESTED` | `VERIFIED-ON-HOST` (40/40 + 389 fuzz) | `PARTIAL` (SLIRP) | `0 devices` |
| **Physical NICs (`e1000`/`igb`/`r8169`/Broadcom)** | `NOT-IMPLEMENTED` | — | — | `0 devices` |
| **PS/2 Keyboard** | `IMPLEMENTED`, `TESTED` | `VERIFIED-ON-HOST` | `VERIFIED-ON-VM` | `0 devices` |
| **GOP Framebuffer** | `IMPLEMENTED`, `QEMU-VERIFIED` | `VERIFIED-ON-HOST` | `VERIFIED-ON-VM` (`1024x768x32`) | `0 devices` |
| **PS/2 Mouse / USB HID / GPU / Audio / Wi-Fi / BT / Printer** | `STUB` / `NOT-IMPLEMENTED` (class hint only) | `VERIFIED-ON-HOST` (classification) | — | `0 devices` |
