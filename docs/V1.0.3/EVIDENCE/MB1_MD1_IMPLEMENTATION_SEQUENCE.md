# M-B1 & M-D1 IMPLEMENTATION SEQUENCE
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

## M-B1 Sequence
1. Implement `elf64.rs` (`Elf64Ehdr`, `Elf64Phdr`, `PT_LOAD` validator + unit tests).
2. Wire `AddressSpace` user-page mapper + W^X permissions in `asl-memory`.
3. Implement `iretq` Ring 3 entry + `SYS_EXIT`/`SYS_WRITE`/`SYS_YIELD`/`SYS_GETPID` in `asl-hal::user_mode` / `asl-kernel-core`.
4. Run QEMU Ring 3 ELF64 acceptance test.

## M-D1 Sequence (Parallel with M-B1)
1. Implement shared `VirtQueue` + `DmaAddressSpace` helper.
2. Implement `VirtioBlkDevice` (modern PCI) + `BlockDevice` impl + QEMU `virtio-blk-pci` R/W test.
3. Implement `NvmeBlockDevice` (Admin/IO queues, Identify, Read/Write/Flush) + `BlockDevice` impl + QEMU `nvme` R/W test.
4. Implement `VirtioNetDevice` (MAC, RX/TX queues) + QEMU `virtio-net-pci` TX/RX test.
