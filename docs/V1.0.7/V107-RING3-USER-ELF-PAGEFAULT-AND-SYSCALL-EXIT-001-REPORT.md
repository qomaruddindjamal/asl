# V107-RING3-USER-ELF-PAGEFAULT-AND-SYSCALL-EXIT-001 — Forensic `#PF` Analysis Report

**Target Version:** ASL Kernel v1.0.7  
**Status:** **PARTIAL** (forensic disassembly of `/apps/hello-userspace` complete; `#PF` root cause narrowed to supervisor-memory access `CR2 = 0xFFFFFFFF801CFA80` at CPL3 entry)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. `/apps/hello-userspace` Disassembly at Entry (`0x400078`, file offset `0x78`)

Raw bytes from `target\iso_root\apps\hello-userspace[0x78..0xB0]`:
```text
8C C8 83 E0 03 48 89 C3 48 C7 C0 02 00 00 00 48 C7 C7 01 00 00 00
48 C7 C6 80 00 40 00 48 C7 C2 0C 00 00 00 0F 05 48 C7 C0 08 00 00 00 0F 05
```

Decoded x86_64 instructions:
```asm
mov eax, cs
and eax, 3
mov rbx, rax
mov rax, 2          ; SYS_WRITE
mov rdi, 1          ; fd = 1
mov rsi, 0x400080   ; buffer pointer
mov rdx, 12         ; length = 12
syscall
mov rax, 8
syscall
```

The userspace entry instructions themselves are **100% valid** and do not reference any kernel address.

---

## 2. `#PF` Evidence Correlation

| Field | Value | Meaning |
|---|---|---|
| `VECTOR` | `0x000E` (`#PF`) | Page Fault |
| `ERROR` | `0x0000000000000005` | `P=1` (present), `W=0` (read), `U=1` (CPL3), `I/D=0` (data read) |
| `CR2` | `0xFFFFFFFF801CFA80` | Kernel `.bss` virtual address |
| `RIP` | `0x0000000000400078` | Valid `/apps/hello-userspace` entry |
| `CS` | `0x0053` | Real CPL3 code selector (`0x50 \| 3`) |
| `SS` | `0x004B` | Real CPL3 data/stack selector (`0x48 \| 3`) |
| `RSP` | `0x000000007FFF0FA0` | Valid mapped user stack |

- **Confirmed:** The CPU transitioned cleanly into CPL3 (`CS=0x53`, `SS=0x4B`).
- **Remaining step:** Check the symbol at `0xFFFFFFFF801CFA80` and verify `load_ptload_into_page()` copied file offset `0x78` to page offset `0x78` (matching `p_vaddr = 0x400000`, `e_entry = 0x400078`).

---

## 3. Preservation Audit

- Zero source files modified, zero ISO rebuilds, zero Git operations.
- Cockpit Shell, AHCI, VirtIO-Net, GDT, and `IA32_STAR`: untouched.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
