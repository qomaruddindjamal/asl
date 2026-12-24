# V1.0.3 ARCHITECTURE
- `asl-kernel-core/src/lib.rs` reduced from **5,126 LoC to 86 LoC** (plus `serial.rs`, `arch_x86.rs`, `console.rs`, `fault.rs`, `shell_host.rs`, `gate3d_suite.rs`, `m33_suite.rs`, `tests.rs`, `elf64.rs`, `syscall_abi.rs`).
- `asl-storage` adds `nvme.rs` and `virtio_blk.rs` (`BlockDevice` trait).
- `asl-pmd` adds `virtio_net.rs` (Layer 2 TX/RX).
