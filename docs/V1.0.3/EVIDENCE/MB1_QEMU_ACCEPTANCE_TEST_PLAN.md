# M-B1 QEMU ACCEPTANCE TEST PLAN
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

## 1. Minimal `#![no_std]` Ring 3 ELF64 Test Program
1. Kernel validates embedded/initramfs ELF64 header & `PT_LOAD` segments.
2. Kernel maps code + user stack (`USER_SPACE_LIMIT` below `0x0000_8000_0000_0000`).
3. Kernel enters Ring 3 via `iretq`.
4. Userspace invokes `SYS_WRITE(1, msg_ptr, msg_len)` $\rightarrow$ kernel prints `"RING3_HELLO"` to serial.
5. Kernel returns to Ring 3; userspace invokes `SYS_EXIT(0)` $\rightarrow$ kernel reclaims task cleanly.

## 2. QEMU Command Template
```powershell
qemu-system-x86_64 -machine q35 -m 128M -serial stdio -display none -cdrom asl-core-kernel-v1.0.3.iso
```
**Success Criteria:** Serial log contains `ELF64_LOAD_OK`, `RING3_HELLO`, and `SYS_EXIT_0_OK` without `#GP` or `#PF` kernel panic.
