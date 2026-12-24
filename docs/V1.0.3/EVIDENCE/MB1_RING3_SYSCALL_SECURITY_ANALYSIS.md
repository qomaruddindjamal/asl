# M-B1 RING 3 & SYSCALL SECURITY ANALYSIS
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

## 1. `iretq` vs `sysret` Recommendation
- **Recommended Initial Path:** **`iretq`** for initial Ring 3 entry, paired with `syscall`/`sysretq` (via `IA32_LSTAR_MSR` already in `asl-hal/src/user_mode.rs`) once canonical-address & `RCX`/`R11` checks are enforced.
- **Justification:** `iretq` validates CS/SS/RFLAGS atomically and avoids `sysret` non-canonical `RCX` GP-fault pitfalls on x86_64.

## 2. Minimum Stable Syscall ABI (V1.0.3)
- **Convention:** `RAX` = syscall number, `RDI, RSI, RDX, R10, R8, R9` = args, `RAX` = return (`>= 0` success, `-errno` error).
- **Minimum Syscalls:** `SYS_EXIT (0)`, `SYS_WRITE (1)` (validated via `validate_user_range`), `SYS_YIELD (2)`, `SYS_GETPID (3)`.

## 3. Security Risk-to-Mitigation Mapping
| Risk | Mitigation | Test |
|---|---|---|
| Malformed ELF / Integer Overflow | `checked_add`/`checked_mul` on `p_offset`, `p_filesz`, `p_memsz` | Fuzz/unit test truncated & overflowing ELF headers |
| User Pointer Attack | `validate_user_range(ptr, len)` before every kernel read/write | Syscall with `ptr = 0xFFFF_8000_0000_0000` returns `-EFAULT` |
| W^X / Privilege Escalation | Enforce `USER_ACCESSIBLE` only below `USER_SPACE_LIMIT`; `NX` on data/stack | Ring 3 jump to stack page triggers `#PF` and kills task |
