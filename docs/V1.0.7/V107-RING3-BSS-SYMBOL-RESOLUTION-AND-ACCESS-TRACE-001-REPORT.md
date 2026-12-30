# V107-RING3-BSS-SYMBOL-RESOLUTION-AND-ACCESS-TRACE-001 — `.bss` Symbol Resolution & Access Trace Report

**Target Version:** ASL Kernel v1.0.7  
**Mode:** READ-ONLY Investigation (zero source changes, zero ISO rebuilds, zero Git operations)  
**Status:** **PARTIAL** (`CR2` exact region resolved to the 512 KB kernel stack `[_asl_stack_bottom .. _asl_stack_top)`)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Kernel ELF Identity

- **Path:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\x86_64-unknown-none\release\asl-kernel`
- **SHA-256:** `0DC58BD440D2CE93D2AD4F51B2E90E37BD8C3736C70122CA1B4E9FD247705DD0`
- **Total symbols (`llvm-nm -n -S`):** `529`

---

## 2. Exact Symbol Resolution (`CR2 = 0xFFFFFFFF801CFA80`)

Surrounding symbols from `llvm-nm -n -S`:

```text
ffffffff8016b000 0000000000000158 D _RNvNtCs2JzPh4c5tMs_25asl_kernel_core_secondary4safe22GLOBAL_SECONDARY_LATCH
ffffffff8016b000 0000000000000000 D __asl_secondary_start
ffffffff8016c000 0000000000000000 D __asl_secondary_end
ffffffff8016c000 0000000000000000 B _asl_guard_page
ffffffff8016d000 0000000000000000 B _asl_stack_bottom
   ---> CR2 = 0xFFFFFFFF801CFA80 (+0x62A80 above _asl_stack_bottom, -0x1D580 below _asl_stack_top)
ffffffff801ed000 0000000000000004 b _RNvNvCs9jZ72ilpBr3_10asl_kernel17asl_launcher_main10AP_COUNTER
ffffffff801ed000 0000000000000000 B _asl_stack_top
```

- **Confirmed region:** `CR2 = 0xFFFFFFFF801CFA80` lies squarely inside the **512 KB kernel boot stack** (`0xFFFFFFFF8016D000 .. 0xFFFFFFFF801ED000`), not in a separate static variable.
- **Note:** No individual `.symtab` symbol exists inside the stack because stack frames are dynamically allocated.

---

## 3. Root Cause Assessment

- **CONFIRMED:**
  - `CR2 = 0xFFFFFFFF801CFA80` is a **supervisor-only kernel stack address** (`_asl_stack_bottom + 0x62A80`).
  - The `#PF` exception occurred with `ERROR = 0x0000000000000005` (`P=1, W=0, U=1`), `CS = 0x0053` (CPL3), `SS = 0x004B` (CPL3), `RIP = 0x0000000000400078`, `RSP = 0x000000007FFF0FA0`.
  - Hardware paging properly blocked CPL3 from reading the supervisor kernel stack without triple faulting.
- **LIKELY:**
  - The `asl_enter_ring3()` / `invoke_ring3_and_wait_exit()` transition left a caller-saved register or return pointer pointing to the kernel stack, or the `#PF` occurred on the very first instruction/syscall transition using a kernel stack pointer.

---

## 4. Recommended Next Minimal Step

Add a 1-line `M3_3_USER_CODE_PAGE` dump (first 16 bytes mapped at `0x400000`) and print `rdi`/`rsi`/`rdx`/`rcx` in the `#PF` context before making any further code changes, so the exact instruction at `0x400078` and its operands are verified live in QEMU.

---

## 5. Preservation Audit

- Zero source files modified.
- Zero ISO rebuilds or overwrites.
- Zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
