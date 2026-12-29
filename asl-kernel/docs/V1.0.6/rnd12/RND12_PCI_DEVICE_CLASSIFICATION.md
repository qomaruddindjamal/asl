# R&D-12 — PCI Device Classification Report

- **Module:** `C:\asl-v1.0.6\asl-kernel\asl-driver-pci\src\discovery.rs`
- **Properties:** `#![no_std]`, zero-heap, read-only config space access via `ConfigSpaceReader` trait, bounded recursion `MAX_BUS_DEPTH = 8`, 256-bus cycle guard `BusBitmap([u64; 4])`.
- **Supported Classifications (`DeviceClassHint`):**
  - Storage: `Nvme` (`0x01/0x08/0x02`), `AhciSata` (`0x01/0x06/0x01`), `RaidController` (`0x01/0x04/*`)
  - USB: `UsbUhci` (`0x0C/0x03/0x00`), `UsbOhci` (`0x0C/0x03/0x10`), `UsbEhci` (`0x0C/0x03/0x20`), `UsbXhci` (`0x0C/0x03/0x30`)
  - Network/Wireless: `Ethernet` (`0x02/0x00/*`), `Wifi` (`0x02/0x80/*`), `Bluetooth` (`0x0D/0x11/*`)
  - Audio: `AudioAc97` (`0x04/0x01/*`), `AudioHda` (`0x04/0x03/*`)
  - Display & Platform: `DisplayGpu` (`0x03/0x00/*`, `0x03/0x02/*`), `Smbus` (`0x0C/0x05/*`), `PciToPciBridge` (`0x06/0x04/*`), `Other` (unknown preserved safely).
- **Evidence:** `VERIFIED-ON-HOST` (`asl-driver-pci` **15/15 PASS**, 0 warnings).
