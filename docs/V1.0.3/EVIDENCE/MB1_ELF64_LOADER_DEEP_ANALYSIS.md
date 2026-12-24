# M-B1 ELF64 LOADER DEEP ANALYSIS
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

## 1. Current State
No ELF64 parser or loader exists in `C:\asl`. `asl-kernel-core/src/m33_suite.rs` executes Ring 3 tests using raw `M3_3_USER_CODE_PAGE` buffers.

## 2. Minimum V1.0.3 ELF64 Subset (`#![no_std]`)
- **Validation:** `e_ident[0..4] == [0x7F, b'E', b'L', b'F']`, `EI_CLASS == 2` (ELF64), `EI_DATA == 1` (Little-Endian), `e_type == ET_EXEC` (2), `e_machine == EM_X86_64` (62).
- **Program Headers:** `e_phoff`, `e_phentsize == 56`, `e_phnum` bounds-checked against slice length using `checked_mul`/`checked_add`.
- **PT_LOAD Segments:**
  - Validate `p_vaddr < USER_SPACE_LIMIT`, `p_filesz <= p_memsz`, `p_offset + p_filesz <= elf_bytes.len()`.
  - Allocate physical pages via `BuddyAllocator`, map with `PageTableFlags::USER_ACCESSIBLE` (and W^X: `WRITABLE` iff `PF_W`, `NO_EXECUTE` iff `!PF_X`).
  - Copy `p_filesz` bytes, zero-fill `p_memsz - p_filesz` (BSS).
- **Deferred:** Dynamic linking (`PT_DYNAMIC`, `PT_INTERP`), relocations (`RELA`), and PIE (`ET_DYN`) are deferred post-V1.0.3.
