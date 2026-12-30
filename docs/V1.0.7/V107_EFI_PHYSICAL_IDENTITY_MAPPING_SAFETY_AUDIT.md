# V107-EFI-PHYSICAL-IDENTITY-MAPPING-SAFETY-AUDIT-016

**Mission ID:** `V107-EFI-PHYSICAL-IDENTITY-MAPPING-SAFETY-AUDIT-016`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **READ-ONLY** (0 source modifications; 0 rebuilds; 0 Runtime Services calls; 0 firmware writes)  
**Final Decision:** **`B. SAFE WITH CONDITIONS`**

---

## 1. Exact Physical Ranges of the 5 `EFI_MEMORY_RUNTIME` Descriptors

| # | Type | Physical Start | Physical End (excl.) | Pages | Bytes | Attr |
|---|---|---|---|---:|---:|---|
| 1 | `0x06` (`EfiRuntimeServicesData`) | `0x0EA41000` | `0x0EB02000` | `0x00C1` (193) | `790,528` | `0x800000000000000F` |
| 2 | `0x06` (`EfiRuntimeServicesData`) | `0x0F4ED000` | `0x0F5ED000` | `0x0100` (256) | `1,048,576` | `0x800000000000000F` |
| 3 | `0x05` (`EfiRuntimeServicesCode`) | `0x0F5ED000` | `0x0F6ED000` | `0x0100` (256) | `1,048,576` | `0x800000000000000F` |
| 4 | `0x06` (`EfiRuntimeServicesData`) | `0x0FEF4000` | `0x0FF78000` | `0x0084` (132) | `540,672` | `0x800000000000000F` |
| 5 | `0x0B` (`EfiMemoryMappedIO`) | `0xFFC00000` | `0x100000000` | `0x0400` (1024) | `4,194,304` | `0x8000000000000001` |

---

## 2. Cache Aliasing & Isolation Analysis

- **RAM regions (#1–#4):** Limine's existing HHDM `2M` entries (`0x0F400083`, `0x0F600083`) have `PWT=0, PCD=0` (**WB**). Mapping the identity aliases as **WB** (`PWT=0, PCD=0`) produces **zero cache-type conflict**.
- **MMIO region (#5, `0xFFC00000..0x100000000`):** Must be mapped **`PCD=1, PWT=1` (Uncached `UC`)** to match `EFI_MEMORY_UC` (`0x01`).
- **Permissions:** All identity mappings must be **supervisor-only (`US=0`)**. Use `NX=0` for `EfiRuntimeServicesCode` (#3) and `NX=1` for data (#1, #2, #4) and MMIO (#5).
- **Mandatory Conditions for Safe Implementation:**
  1. Map strictly the 5 descriptor ranges above (no blind `0..4 GiB` identity map).
  2. Set `US=0` on every entry (never accessible from CPL3 userspace).
  3. Set `PCD=1, PWT=1` (`UC`) on `0xFFC00000..0x100000000`.
  4. Flush TLB (`invlpg` or reload `CR3`) after mapping.
  5. Invoke `GetVariable` / `SetVariable` / `ResetSystem` at their **physical** addresses (`0x0F6C8F74`, `0x0F6D3522`), never HHDM.

## 3. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Rebuilds / ISO changes / firmware writes:** **None**.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
