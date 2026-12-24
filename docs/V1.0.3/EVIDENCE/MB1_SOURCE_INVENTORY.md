# M-B1 SOURCE INVENTORY
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`  
**Workspace:** `C:\asl` (Read-Only)

| Component | File Path | Existing APIs / Functionality | Missing for M-B1 |
|---|---|---|---|
| **User Mode & Syscall** | `asl-kernel/asl-hal/src/user_mode.rs` | `IA32_EFER_MSR`, `IA32_STAR_MSR`, `IA32_LSTAR_MSR`, `IA32_FMASK_MSR`, `set_syscall_dispatcher`, `asl_syscall_entry`, `validate_user_range`, `UserTransitionRecord` | Full syscall number table, `sys_exit` / `sys_write` / `sys_yield` handlers |
| **Paging & Virtual Mem** | `asl-kernel/asl-memory/src/paging.rs` | `PageTable`, `AddressSpace`, `PageTableFlags`, `HHDM_VIRTUAL_BASE`, `USER_SPACE_LIMIT` | Per-process user page-table cloning, `PT_LOAD` segment mapper |
| **Scheduler & Context** | `asl-kernel/asl-sched/src/lib.rs` | `TaskControlBlock`, `KernelStack` (8 KB + canary), `PrivilegeTransitionHardwareFrame` | User-mode `iretq` frame builder, process termination cleanup |
| **M3.3 Ring 3 Suite** | `asl-kernel/asl-kernel-core/src/m33_suite.rs` | `M33Telemetry`, `execute_m3_3_suite`, `M3_3_USER_CODE_PAGE`, `M3_3_USER_STACK_PAGE` | Real ELF64 binary execution (currently uses raw page buffer) |
| **ELF64 Loader** | *(None — Missing)* | None | New `elf64.rs` (or `asl-exec`) for `Elf64Ehdr`, `Elf64Phdr`, `PT_LOAD` |
