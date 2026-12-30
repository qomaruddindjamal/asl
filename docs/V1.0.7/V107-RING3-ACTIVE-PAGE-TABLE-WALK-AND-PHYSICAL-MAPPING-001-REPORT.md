# V107-RING3-ACTIVE-PAGE-TABLE-WALK-AND-PHYSICAL-MAPPING-001 — Live CR3 & `gva2gpa` Report

**Target Version:** ASL Kernel v1.0.7  
**Mode:** READ-ONLY Investigation (zero source changes, zero ISO rebuilds, zero Git operations)  
**Status:** **COMPLETE** (live `CR3`, `CR0`, `EFER`, `GDT`, `TR`, `IDT`, and `gva2gpa` translations verified directly in QEMU 10.2.50)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**ISO Used:** `asl-core-kernel-v1.0.7-ring3-cpl-class-fix-test.iso`  
**Verified SHA-256:** `379C1A066205BA73752085AB8B789A406E67CE4AA67A8FA507A23F6CF141358A`  
**Date:** 2026-12-29

---

## 1. Live QEMU Control Registers & Tables (`q35 -m 4M`)

| Register / Table | Value | Notes |
|---|---|---|
| `CR3` | `0x0000000000383000` | Active PML4 physical root |
| `CR0` | `0x80010011` | `PG=1`, `WP=1`, `PE=1` |
| `CR2` | `0xFFFFFFFF801CFA80` | Faulting linear address |
| `CR4` | `0x00000020` | `PAE=1` |
| `EFER` | `0x0000000000000D01` | `SCE=1`, `LME=1`, `LMA=1`, `NXE=1` |
| `GDT` | `0xFFFFFFFF8016A2B0` | Limit `0x005F` (96 bytes; Ring 3 descriptors present) |
| `TR` | `0x0038` | Base `0xFFFFFFFF8016A310`, limit `0x0067` (`TSS64-avl`) |
| `IDT` | `0xFFFFFFFF80282698` | Limit `0x0FFF` |

---

## 2. Live Virtual → Physical Translations (`gva2gpa`)

| Virtual Address | Physical Address (`gpa`) | Region |
|---|---|---|
| `0x0000000000400000` | `0x000000000024A000` | User code page (`M3_3_USER_CODE_PAGE`) |
| `0x0000000000400078` | `0x000000000024A078` | `/apps/hello-userspace` entry |
| `0x000000007FFF0000` | `0x000000000024B000` | User stack page (`M3_3_USER_STACK_PAGE`) |
| `0xFFFFFFFF801CFA80` | `0x000000000021FA80` | Inside 512 KB kernel boot stack (`CR2`) |
| `0xFFFFFFFF8016D000` | `0x00000000001BD000` | `_asl_stack_bottom` |
| `0xFFFFFFFF801ED000` | `0x000000000023D000` | `_asl_stack_top` |

- **Verified:** All user code (`0x400000`, `0x400078`) and user stack (`0x7FFF0000`) virtual addresses are genuinely mapped in the active `CR3 = 0x383000` to distinct, non-overlapping physical frames (`0x24A000` and `0x24B000`), completely separate from the kernel stack (`0x1BD000..0x23D000`).

---

## 3. Preservation Audit

- Zero source files modified.
- Zero ISO rebuilds or overwrites.
- Zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
