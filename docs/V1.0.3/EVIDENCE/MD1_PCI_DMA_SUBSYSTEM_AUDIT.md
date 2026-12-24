# M-D1 PCI & DMA SUBSYSTEM AUDIT
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

## 1. Reusable Existing Components
- **`asl-driver-pci/src/lib.rs` (485 LoC, 4 tests):** `PciScanner`, `PciDeviceDescriptor`, `PciBar`, `X86PortIoTransport` (`0xCF8`/`0xCFC`), `EcamTransport`.
- **`asl-hal/src/dma_space.rs` & `vtd.rs`:** `DmaAddressSpace`, `BounceAddressSpace`, `IommuTranslationSpace`, `VtdAddressSpace`.
- **`asl-storage/src/block.rs`:** `BlockDevice` trait (`read_sector`, `write_sector`, `flush`).

## 2. Shared DMA & IOMMU Strategy
- Use `DmaAddressSpace` abstraction so NVMe and VirtIO work on both VT-d-enabled platforms (`IommuTranslationSpace`) and non-IOMMU QEMU/hardware (`IdentityDmaSpace` / `BounceAddressSpace`) via runtime DMAR capability detection—never blindly requiring VT-d.
- Enforce 4 KiB page alignment for NVMe PRP/queues and VirtQueue rings, with explicit `core::sync::atomic::fence(Ordering::SeqCst)` memory barriers before doorbell writes.
