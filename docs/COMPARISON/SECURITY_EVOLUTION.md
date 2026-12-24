# SECURITY EVOLUTION
- **V1.0.2:** 334 `unsafe` occurrences; no ELF64 validator or syscall ABI.
- **V1.0.3:** `asl-kernel-core` `unsafe` count preserved at 160; `elf64.rs` (`checked_add`/`checked_mul`, `USER_SPACE_LIMIT`) & `syscall_abi.rs` (`validate_user_range`) added and unit-tested.
- **Pending:** Live QEMU Ring 3 isolation, VT-d IOMMU enforcement, `cargo audit` in CI.
