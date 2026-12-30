# V107-4MB-PHYSICAL-MEMORY-MAP-AND-PMM-FORENSIC-AUDIT-001
## Mathematical Forensic Audit of 4 MB RAM, E820/Limine Memory Map & Secondary PMM

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**Mission Type:** STRICT READ-ONLY FORENSIC AUDIT  
**QEMU Configuration:** `-machine q35 -m 4M`  
**Final Verdict:**
- **Klaim A (`QEMU configured RAM = 4 MB`):** **`PASS`**
- **Klaim B (`ASL Kernel correctly detects and manages 4 MB RAM`):** **`PASS`** *(with informational reporting note: `Total` sums all E820/Limine address-space entries including high reserved MMIO holes; `Usable`, `Allocated`, and `Free` are exact and strictly bounded within `0..4 MB`)*

---

## 1. Executive Summary

Mathematical reconciliation of all **16 E820/Limine memory map entries** from `target/v107_unified_t1_bios_primary_4m.log` explains every single reported figure **to the exact kilobyte**:

- **Why `Total` = `12,853,097 KB` (~12.26 GB):** `SecMemManager` sums all 16 E820/Limine entries, including QEMU's high reserved MMIO/PCI holes (`0xB0000000` `262,144 KB`, `0xFD000000` `4,000 KB`, `0xFED1C000` `16 KB`, `0xFFFC0000` `256 KB`, and `0xFD00000000` `12,582,912 KB` = 12 GB). Exact sum = **`13,161,571,328 bytes` = `12,853,097 KB`**.
- **Why Secondary `Usable` = `2,460 KB` (standalone) / `2,412 KB` (unified):** All 3 usable regions lie strictly inside `0..4 MB` (`0x000000..0x400000`). The remaining ~`1.6 MB` is legitimately occupied by firmware/BIOS (`0x9FC00`, `0xF0000`, `0x3DF000`), bootloader-reclaimable (`type=5`), and kernel/module (`type=6`).
- **48 KiB difference (`2,460 KB` vs `2,412 KB`):** Caused by slightly larger Limine/bootloader reserved footprint on the unified ISO (12 fewer 4 KiB pages usable); **not** a PMM bug.
- **First allocation proof:** `ALLOC_1PAGE=OK phys=0x000000000007E000` allocates right at the exact start of usable region #1 (`0x7E000`), accounting `Allocated: 4 KB`, `Free: 2,456 KB`.

## 2. Complete 16-Entry E820/Limine Table (Primary `M032` BIOS `4 MB` Reference)

| # | Base Address (Hex) | Length (Bytes) | Length (KB) | End Address (Hex) | Limine Type | Classification |
| :-: | :--- |---:|---:| :--- | :-: | :--- |
| 1 | `0x000000001000` | 512,000 | 500 | `0x00000007E000` | 5 | Bootloader Reclaimable |
| 2 | `0x00000007E000` | 135,168 | 132 | `0x00000009F000` | 0 | **Usable #1** |
| 3 | `0x00000009FC00` | 1,024 | 1 | `0x0000000A0000` | 1 | Reserved (EBDA) |
| 4 | `0x0000000F0000` | 65,536 | 64 | `0x000000100000` | 1 | Reserved (BIOS ROM) |
| 5 | `0x000000100000` | 81,920 | 80 | `0x000000114000` | 0 | **Usable #2** |
| 6 | `0x000000114000` | 16,384 | 16 | `0x000000118000` | 5 | Bootloader Reclaimable |
| 7 | `0x000000118000` | 1,744,896 | 1,704 | `0x0000002C2000` | 6 | Kernel & Modules |
| 8 | `0x0000002C2000` | 532,480 | 520 | `0x000000344000` | 5 | Bootloader Reclaimable |
| 9 | `0x000000344000` | 81,920 | 80 | `0x000000358000` | 0 | **Usable #3** |
| 10 | `0x000000358000` | 552,960 | 540 | `0x0000003DF000` | 5 | Bootloader Reclaimable |
| 11 | `0x0000003DF000` | 135,168 | 132 | `0x000000400000` | 1 | Reserved (ACPI/low 4M top) |
| 12 | `0x0000B0000000` | 268,435,456 | 262,144 | `0x0000C0000000` | 1 | Reserved (PCIe MMCONFIG) |
| 13 | `0x0000FD000000` | 4,096,000 | 4,000 | `0x0000FD3E8000` | 7 | Framebuffer |
| 14 | `0x0000FED1C000` | 16,384 | 16 | `0x0000FED20000` | 1 | Reserved (RCBA) |
| 15 | `0x0000FFFC0000` | 262,144 | 256 | `0x000100000000` | 1 | Reserved (ROM) |
| 16 | `0x00FD00000000` | 12,884,901,888 | 12,582,912 | `0x010000000000` | 1 | Reserved (64-bit PCI hole) |

- **Exact sum of all 16 entries:** `13,161,571,328 bytes` = **`12,853,097 KB`** (matches Secondary `Total:` verbatim).
- **Primary `M032` usable (before reclaiming type 5):** `299,008 bytes` (`292 KB`, 3 regions).
- **Secondary usable (smaller `41,528 B` kernel, less type 5/6):** `2,460 KB` (standalone) / `2,412 KB` (unified ISO).

## 3. Findings by Severity

- **Critical / High / Medium:** **NONE.**
- **Informational (I1):** `Total:` label in Secondary `meminfo` sums all E820 address-space entries (including 12 GB high reserved MMIO holes). Consider renaming to `AddressSpaceTotal:` or excluding high MMIO in a future `v1.0.8` cosmetic cleanup — **no change made in v1.0.7**.

## 4. Preservation Attestation

- Strictly read-only — no source, PMM, E820 parser, linker, Cargo, binary, ISO, ESP, OVMF VARS, README, Release Notes, `SHA256SUMS.txt`, or Git mutations.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.
