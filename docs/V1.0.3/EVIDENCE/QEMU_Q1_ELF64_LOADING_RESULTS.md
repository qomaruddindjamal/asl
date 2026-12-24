# QEMU Q1 ELF64 LOADING RESULTS
**Mission ID:** `ASL-V103-QEMU-RUNTIME-Q1-010`

- **Status:** **NOT VERIFIED** (in live QEMU ISO)
- **Reason:** `elf64.rs` (5 unit tests PASS) is compiled into `asl-kernel-core`, but the pre-built `asl-core-kernel.iso` (10/24/2026) does not yet embed an ELF64 userspace fixture or call `validate_elf64` during `boot_and_run`.
