# VERSION CHANGE MATRIX
| Category | V1.0.2 | V1.0.3 |
|---|---|---|
| Added | Baseline | `elf64.rs`, `syscall_abi.rs`, `nvme.rs`, `virtio_blk.rs`, `virtio_net.rs`, 23 new unit tests |
| Changed | — | `asl-kernel-core/src/lib.rs` (5,126 $\rightarrow$ 86 LoC) |
| Deferred | Ring 3, NVMe, VirtIO | V1.0.4–V1.0.9 crates |
| Not Verified | — | Live QEMU Ring 3 `iretq`, live NVMe/VirtIO I/O |
