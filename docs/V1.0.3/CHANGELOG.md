# Changelog — V1.0.3
## Added
- `asl-kernel-core/src/elf64.rs` & `syscall_abi.rs` (IMPLEMENTED, TESTED; live QEMU **NOT VERIFIED**).
- `asl-storage/src/nvme.rs` & `virtio_blk.rs` (IMPLEMENTED, TESTED; live QEMU **NOT VERIFIED**).
- `asl-pmd/src/virtio_net.rs` (IMPLEMENTED, TESTED; live QEMU **NOT VERIFIED**).
- Unit tests for `asl-do178c-cert` (4) and `asl-fleet-regression` (4) (VERIFIED).
## Changed
- Modularized `asl-kernel-core/src/lib.rs` from 5,126 LoC to 86 LoC across 8 extracted modules (VERIFIED).
## Fixed
- `test_f7_tidak_ada_kalimat_inggris_asing` path updated to `gate3d_suite.rs` (VERIFIED).
## Removed
- None.
## Security
- `unsafe` count in `asl-kernel-core/src/` preserved at 160; `validate_user_range` enforced in `SYS_WRITE`.
## Performance
- UNKNOWN (benchmarks `M-K1` not started).
## Tests
- `cargo test --workspace --lib`: **289 passed, 0 failed** (up from 266).
- Q0: COMPLETE; Q1: PARTIAL (cold boot PASS, Ring 3 NOT VERIFIED); Q2: PARTIAL (PCI discovery 7 devices PASS, NVMe I/O NOT VERIFIED).
## Known Issues
- Pre-existing `static_mut_refs` warnings; live QEMU Ring 3 & NVMe/VirtIO I/O require ISO rebuild.
## Deferred
- V1.0.4–V1.0.9 crates remain in their assigned releases.
