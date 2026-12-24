# M-B1 RING 3 & SYSCALL IMPLEMENTATION
**Mission ID:** `ASL-V103-B1-D1-IMPLEMENT-008`

- **File:** `asl-kernel/asl-kernel-core/src/syscall_abi.rs`
- **Implemented:** `SYSCALL_ABI_VERSION = 1`, `SYS_EXIT (0)`, `SYS_WRITE (1)`, `SYS_YIELD (2)`, `SYS_GETPID (3)`, `dispatch_syscall` with `asl_hal::user_mode::validate_user_range` pointer validation (`-EFAULT` on kernel pointers, `-ENOSYS` on unknown syscalls).
- **Tests:** 4 unit tests — **4 passed, 0 failed**.
