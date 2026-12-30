# V107-RING3-PAGEFAULT-ORIGINAL-REGISTER-AND-EFFECTIVE-ADDRESS-TRACE-001 — Exception-Frame Forensic Report

**Target Version:** ASL Kernel v1.0.7  
**Mode:** READ-ONLY Forensic Audit (zero source changes, zero ISO rebuilds, zero Git operations)  
**Status:** **COMPLETE** (exception-frame layout verified 100%; overall Ring 3 remains **PARTIAL**)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Exception-Frame Verification (`asl-hal/src/x86_fault.rs:152-188, 329-362`)

| Stack Offset | Assembly Push (`isr_wrapper_page_fault` / `common_isr_stub`) | `ExceptionContext` Field | Match? |
|---|---|---|---|
| `[RSP+0]` | `mov rax, cr2; push rax` | `cr2: u64` | **EXACT** |
| `[RSP+8..128]` | `push rax .. push r15` | `r15..rax: u64` | **EXACT** |
| `[RSP+128]` | `push 14` | `vector: u64` | **EXACT** |
| `[RSP+136]` | CPU `#PF` error code | `error_code: u64` | **EXACT** |
| `[RSP+144]` | CPU `RIP` | `rip: u64` | **EXACT** |
| `[RSP+152]` | CPU `CS` | `cs: u64` | **EXACT** |
| `[RSP+160]` | CPU `RFLAGS` | `rflags: u64` | **EXACT** |
| `[RSP+168]` | CPU `RSP` (CPL3→CPL0) | `rsp: u64` | **EXACT** |
| `[RSP+176]` | CPU `SS` (CPL3→CPL0) | `ss: u64` | **EXACT** |

- **Confirmed:** Every field printed by the `#PF` handler (`RIP=0x400078`, `CS=0x53`, `RSP=0x7FFF0FA0`, `SS=0x4B`, `RFLAGS=0x10202`, `ERROR=0x05`, `CR2=0xFFFFFFFF801CFA80`) is the authentic CPU state pushed prior to the Rust handler running.

---

## 2. Fault Correlation

- **User instructions at `0x400078`:** `mov eax, cs; and eax, 3; mov rbx, rax; mov rax, 2; ...` (16/16 byte match with `/apps/hello-userspace`).
- **Syscall boundary:** `swapgs` + `iretq` transitioned cleanly into CPL3; the `#PF` occurs with `ERROR=0x05` (`P=1, W=0, U=1, I/D=0`) reading `CR2 = 0xFFFFFFFF801CFA80` inside the supervisor kernel boot stack (`[_asl_stack_bottom, _asl_stack_top)`).
- **Recommended next step:** Inspect the exact `PML4/PDPT/PD/PT` entries for `0x400000` and `0x7FFF0000` and verify whether `0x400078` maps to the intended physical page inside `QEMU`.

---

## 3. Preservation Audit

- Zero source files modified.
- Zero ISO rebuilds or overwrites.
- Zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
