# R&D-12 — Implementation Changelog (Wave 1)

- **`asl-driver-pci/src/discovery.rs`:** Added deterministic read-only PCI classification (`DeviceClassHint`: `Nvme`, `AhciSata`, `RaidController`, `UsbUhci`, `UsbOhci`, `UsbEhci`, `UsbXhci`, `Ethernet`, `Wifi`, `Bluetooth`, `AudioAc97`, `AudioHda`, `DisplayGpu`, `Smbus`, `PciToPciBridge`, `Other`), bounded recursive traversal (`MAX_BUS_DEPTH = 8`), and 256-bus cycle guard (`BusBitmap`).
- **`asl-driver-pci/src/lib.rs`:** Exported `pub mod discovery;`.
- **Zero-heap & `#![no_std]`:** Verified; no destructive BAR probing; no `.cargo/config.toml` changes.
- **No modifications** to `C:\asl`, `C:\asl-v1.0.5`, `C:\mitraOS`, or `C:\mitranet`.
