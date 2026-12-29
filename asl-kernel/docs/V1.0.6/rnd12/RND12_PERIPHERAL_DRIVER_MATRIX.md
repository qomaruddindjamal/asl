# R&D-12 — Peripheral Driver Matrix

| Peripheral | Status | Notes |
|---|---|---|
| PS/2 Keyboard | `IMPLEMENTED`, `TESTED`, `QEMU-VERIFIED` | `poll_hardware` is `unsafe fn` (`asl-driver-ps2-keyboard/src/lib.rs:234`) |
| Limine GOP Framebuffer | `IMPLEMENTED`, `QEMU-VERIFIED` | `1024x768x32` validated |
| PS/2 Mouse | `NOT-IMPLEMENTED` | — |
| USB UHCI / OHCI / EHCI / xHCI | `STUB` (class hint only) | Classified in `discovery.rs` |
| USB HID | `NOT-IMPLEMENTED` | Depends on USB host driver |
| GPU / DRM | `STUB` (class hint only) | Classified in `discovery.rs` |
| Intel HDA / AC'97 | `STUB` (class hint only) | Classified in `discovery.rs` |
| Wi-Fi / Bluetooth | `STUB` (class hint only) | Classified in `discovery.rs` |
| SMBus | `STUB` (class hint only) | Classified in `discovery.rs` |
| Printer | `NOT-IMPLEMENTED` | — |
