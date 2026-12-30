# V107-UEFI-COMPACT-ISO-FEASIBILITY-AND-COMPARATIVE-BOOT-TEST-001
## Compact ISO Feasibility & Comparative UEFI/OVMF Direct-ISO Boot Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**RAM Configurations:** BIOS/Limine `-m 4M`; UEFI/OVMF `-m 256M -smp 2` (UEFI `4 MB` remains unproven)  
**Final Verdict:** **`PASS — COMPACT 4.75 MiB UNIFIED ISO BOOTS BOTH BIOS (4 MB) AND UEFI (256 MB)`** *(without executing `M036` Stage-1 first on read-only El Torito; `M036` fail-closed requires the writable `64 MiB` ESP)*

---

## 1. Comparative Matrix (No Artificial Expansion)

| Aspect | Historical ISO (`ring3-reloc-fix-test.iso`) | Unified ISO (`unified.iso`) | Standalone ESP (`v107_esp_hello_module_fix.img`) |
| :--- | :--- | :--- | :--- |
| **Actual Size** | `4,823,040 B` (`4.60 MiB`) | **`4,976,640 B` (`4.75 MiB`)** | `67,055,616 B` (`63.95 MiB`) |
| **SHA-256 (unchanged)** | `712201A8...9B0B` | `C5F4B135...265F` | `998604EF...B8B2` |
| **BIOS/Limine `4 MB`** | **PASS** (older ELF) | **PASS (User-Verified: Primary + Secondary Recovery)** | N/A |
| **UEFI/OVMF `256 MB` Direct** | **PASS** (`6,824 B` log → `ASL-KERNEL>_`) | **PASS** (`7,704 B` log → `ASL-KERNEL>_`) | **PASS** (`8,586 B` log → `ASL-KERNEL>_`) |
| **Executes `M036` Stage-1 First?** | NO | NO (read-only El Torito boots Limine UEFI directly) | **YES** (writable FAT32 ESP) |
| **Contains `M032`?** | NO (`505,776 B` older ELF) | **YES** (`527,184 B`) | **YES** (`527,184 B`) |
| **Contains `Secondary`?** | NO | **YES** (`41,528 B`) | **YES** (`41,528 B`) |
| **Contains `hello-userspace`?** | YES (`256 B`) | **YES** (`256 B`) | **YES** (`256 B`) |
| **Fail-Closed `A/B/C`** | N/A | N/A (direct Limine menu) | **3/3 PASS** (`ASL-SEC-RECOVERY>`) |

## 2. Exact Serial Logs Created

- `target\v107_cmp_HIST_ISO.log` (`6,824 bytes` → `ASL-KERNEL>_`)
- `target\v107_cmp_UNIFIED_ISO.log` (`7,704 bytes` → `ASL-KERNEL>_`)

## 3. Compact Distribution Recommendation

- **Natural, zero-padding single-file boot media:** **`target\asl-core-kernel-v1.0.7-unified.iso` (`4.75 MiB`)** boots both **BIOS/Limine (`4 MB`)** and **UEFI/OVMF (`256 MB`)** directly with **no artificial expansion**.
- **Optional `M036` Fail-Closed UEFI ESP:** Include **`target\v107_esp_hello_module_fix.img` (`63.95 MiB`)** specifically for users who need writable `M036` Stage-1 supervision and automatic fail-closed fallback (`TEST A/B/C`).

## 4. Preservation Attestation

- No ISO, ESP, binary, source, Cargo, `README.md`, `RELEASE_NOTES_V1.0.7.md`, `SHA256SUMS.txt`, original OVMF VARS, or Git state modified.
- Zero padding added; canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.
