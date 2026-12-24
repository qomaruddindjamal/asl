# VERSION ARCHITECTURE COMPARISON
- **V1.0.2:** Monolithic `asl-kernel-core/src/lib.rs` (5,126 LoC).
- **V1.0.3:** Modular `asl-kernel-core` (86 LoC `lib.rs` + 10 submodules), `asl-storage` (`nvme`, `virtio_blk`), `asl-pmd` (`virtio_net`).
- **V1.0.4–V1.0.9:** Incremental MPU/Nano, Carrier/TCAM, GPU/NPU, Sandbox, SMP/ASIL, Multi-Arch HAL.
