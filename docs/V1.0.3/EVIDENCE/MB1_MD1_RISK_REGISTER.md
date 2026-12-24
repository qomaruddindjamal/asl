# M-B1 & M-D1 RISK REGISTER
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

| ID | Milestone | Risk | Mitigation |
|---|---|---|---|
| **R-B1-1** | M-B1 | Non-canonical `sysret` `#GP` or unvalidated user pointer | Use `iretq` for initial Ring 3 entry; enforce `validate_user_range` on all syscalls. |
| **R-B1-2** | M-B1 | Malformed ELF integer overflow on `p_offset + p_filesz` | Use `checked_add`/`checked_mul` and reject `p_vaddr >= USER_SPACE_LIMIT`. |
| **R-D1-1** | M-D1 | DMA memory corruption / missing fence before doorbell | Enforce 4 KiB alignment, `DmaAddressSpace`, and `fence(Ordering::SeqCst)`. |
| **R-D1-2** | M-D1 | Blindly requiring VT-d on QEMU without `intel-iommu` | Runtime DMAR detection with `IdentityDmaSpace`/`BounceAddressSpace` fallback. |
