# V107–V109 Version Ownership Matrix

**Mission ID:** `ASL-V107-INIT-01`

| Feature ID | Feature Name | Current Status | Current Implementation | Owner Version | Dependencies | Acceptance Criteria | Host Evidence | VM Evidence | Hardware Evidence | Handoff Status |
|---|---|---|---|---|---|---|---|---|---|---|
| `V107-SHELL-PROMPT-001` | Fix double underscore prompt (`ASL-KERNEL>_ _`) | `NOT STARTED` (root cause found) | `asl-cockpit-shell/src/lib.rs` | **v1.0.7** | None | Single cursor indicator; typing/backspace/enter/history intact | Pending | Pending | `0` | Ready for P1 |
| `V107-RING3-LIVE-001` | Live Ring 3 `iretq` (`/apps/hello-userspace`) | `PARTIAL` | Limine module validated in `v1.0.6` | **v1.0.7** | `v1.0.6` `ET_EXEC` check | Live Ring 3 jump & syscall `1..8` exit | `PASS` (validation) | Pending | `0` | Open |
| `V107-STOR-AHCI-001` | AHCI DMA R/W | `PARTIAL` | `asl-storage/src/ahci.rs` (mock probe) | **v1.0.7** | `asl-hal` DMA | Live sector R/W on QEMU `q35` | `104/104 PASS` (mock) | Pending | `0` | Open |
| `V107-NET-HARDEN-001` | IPv4 fragmentation & TCP RFC 9293 | `PARTIAL` | `asl-net/src/tcp.rs`, `ipv4.rs` | **v1.0.7** | `v1.0.6` fuzzing | Reassembly & window scaling tests pass | `40/40 PASS` | Pending | `0` | Open |
| `V108-USB-XHCI-001` | USB `xHCI` & enumeration | `NOT IMPLEMENTED` | PCI class hint only | **v1.0.8** | `v1.0.7` HAL/DMA | Enumerate USB devices in QEMU `q35` | None | None | `0` | Deferred |
| `V108-USB-HID-001` | USB HID keyboard/mouse | `NOT IMPLEMENTED` | None | **v1.0.8** | `V108-USB-XHCI-001` | Input routed to Kernel & Shell | None | None | `0` | Deferred |
| `V109-GFX-DISP-001` | Graphics/display & framebuffer | `PARTIAL` | GOP `1024x768x32` only | **v1.0.9** | `v1.0.8` | Extended modesetting / VirtIO-GPU | None | GOP only | `0` | Deferred |
| `V109-AUDIO-001` | Audio (`HDA` / `VirtIO-snd`) | `NOT IMPLEMENTED` | PCI class hint only | **v1.0.9** | `v1.0.8` | Basic audio device probe & stream | None | None | `0` | Deferred |
| `V110-UHAL-001` | Universal HAL & Multi-ISA (`AArch64`, `RV64GC`) | `NOT IMPLEMENTED` | `x86_64` `asl-hal` only | **v1.1.0** | `v1.0.7`–`v1.0.9` | Boot QEMU `virt` on `AArch64`/`RV64GC` | None | None | `0` | Roadmap |
| `V106-PCI-001` | Multi-bus PCIe discovery | `PASS` | `asl-driver-pci/src/discovery.rs` | `v1.0.6` | — | Preserved | `15/15 PASS` | `VERIFIED` | `0` | Retained |
| `V106-SEC-001` | Secondary Kernel sync | `PASS` | `asl-kernel-core-secondary` | `v1.0.6` | — | Preserved | `14/14 PASS` | — | `0` | Retained |
