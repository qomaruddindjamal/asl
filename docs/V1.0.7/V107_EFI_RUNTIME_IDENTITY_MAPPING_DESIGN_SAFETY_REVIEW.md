# V107-EFI-RUNTIME-IDENTITY-MAPPING-DESIGN-SAFETY-REVIEW (Mission 020)

**Mission ID:** `V107-EFI-RUNTIME-IDENTITY-MAPPING-DESIGN-SAFETY-REVIEW-020`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY** (0 source modifications; 0 builds; 0 Runtime Services calls; 0 firmware writes; 0 Git operations)  
**Final Decision:** **`READY` (for separately authorized, isolated implementation & T1–T4 test)**

---

## 1. Executive Summary

Using the verified evidence from Missions 010–019, this design specifies the minimal, fail-safe **Option A — Scoped Physical Identity Mapping (`VA == PA`)** for the five `EFI_MEMORY_RUNTIME` descriptors reported by Limine v12.9.4 under OVMF. The design avoids `SetVirtualAddressMap`, preserves existing HHDM `2M` mappings, avoids cache aliasing, enforces `US=0` (supervisor-only), and restricts mapping creation to early BSP boot before any AP execution.

---

## 2. Verified Baseline

| Item | Status | Evidence |
|---|---|---|
| `LIMINE_EFI_MEMMAP_REQUEST` (`id[3]=0xA4FCDFB3E57306C8`) | **VERIFIED** | [efi_diag_010_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_diag_010_serial.log) (`5` descriptors, `desc_size=0x30`) |
| Live 4-level `CR3` walk (`CR3=0x0DD0A000`, `CR4=0x20`) | **VERIFIED** | [efi_diag_011_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_diag_011_serial.log) |
| BSP `IA32_PAT` (`0x277`) | **VERIFIED** | `0x0000010500070406` (`PA0=WB`, `PA3=UC`) in [pat_diag_018_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/pat_diag_018_serial.log) |
| AP `IA32_PAT` comparison | **NOT VERIFIED** | Default QEMU run is 1 vCPU (BSP only; no `AP START REQUESTED`) |
| SMP TLB shootdown | **BLOCKED (NOT IMPLEMENTED)** | Only local `invlpg` in [paging.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-memory/src/paging.rs#L184-L188) |
| Mission 014 HHDM call failure | **VERIFIED** | Calling `GetVariable` via HHDM hung inside firmware before `PRE_GET` |

---

## 3. Exact Five `EFI_MEMORY_RUNTIME` Descriptors & PAT/Cache Matrix

| # | Region | Physical Start | Physical End (excl.) | Pages | Type | PAT / PCD / PWT | Effective Type | `P / RW / US / NX` |
|---|---|---|---|---:|---|---|---|---|
| 1 | Runtime Data #1 | `0x0EA41000` | `0x0EB02000` | `0x00C1` | `EfiRuntimeServicesData` (`0x06`) | `0 / 0 / 0` (`PA0`) | **`WB`** | `1 / 1 / 0 / 1` |
| 2 | Runtime Data #2 | `0x0F4ED000` | `0x0F5ED000` | `0x0100` | `EfiRuntimeServicesData` (`0x06`) | `0 / 0 / 0` (`PA0`) | **`WB`** | `1 / 1 / 0 / 1` |
| 3 | Runtime Code | `0x0F5ED000` | `0x0F6ED000` | `0x0100` | `EfiRuntimeServicesCode` (`0x05`) | `0 / 0 / 0` (`PA0`) | **`WB`** | `1 / 0 / 0 / 0` |
| 4 | Runtime Data #3 | `0x0FEF4000` | `0x0FF78000` | `0x0084` | `EfiRuntimeServicesData` (`0x06`) | `0 / 0 / 0` (`PA0`) | **`WB`** | `1 / 1 / 0 / 1` |
| 5 | Runtime MMIO | `0xFFC00000` | `0x100000000` | `0x0400` | `EfiMemoryMappedIO` (`0x0B`) | `0 / 1 / 1` (`PA3`) | **`UC`** | `1 / 1 / 0 / 1` |

- **Descriptor validation rules:** Check `desc_size >= 40`, `pages > 0`, `phys_start & 0xFFF == 0`, `checked_mul(pages, 4096)`, `checked_add(phys_start, size)`, and reject any descriptor overlapping kernel/module/heap/stack usable regions.
- **No cache aliasing:** RAM descriptors #1–#4 use `PA0 = WB`, matching Limine's existing HHDM `2M` entries (`0x0F400083`, `0x0F600083`). MMIO #5 uses `PA3 = UC`.

---

## 4. Page-Table Ownership, Lifecycle & AP/SMP Safety

- **Owner:** Active Limine-provided 4-level PML4 (`CR3`) during early BSP boot in `asl-kernel-bin/src/main.rs`.
- **When to map:** **Before** AP startup (or only when `expected_aps == 0` in the current uniprocessor configuration). Because no IPI/ACK TLB shootdown exists, **do not** mutate shared page tables while any AP is active or able to wake up.
- **TLB flush:** Execute `invlpg` per mapped 4 KiB page (or reload `CR3`) on the BSP immediately after installing the entries.
- **Failure handling:** If any allocation or validation fails, abort identity mapping, mark EFI Runtime Services unavailable, and continue normal Primary boot (panic path falls back to safe controlled halt).

---

## 5. EFI Runtime Services Calling Sequence (Not Executed in Mission 020)

1. Confirm all 5 identity mappings are active and flushed on BSP.
2. Disable interrupts on BSP (`cli`).
3. Validate `ST` signature (`"IBI SYST"`), `RS` physical address in Runtime Data #2 (`0x0F5ECB98`), `RS` signature (`"RUNTSERV"`), and `GetVariable` / `SetVariable` / `ResetSystem` physical addresses in Runtime Code (`[0x0F5ED000, 0x0F6ED000)`).
4. Invoke via `extern "efiapi"` at their **physical addresses** (`VA == PA`), **not** HHDM.
5. For `ASL_BOOT_STATE` writes (future authorized mission): set only `FLAG_PRIMARY_FAILED = 0x0001`, never `FLAG_RECOVERY_AUTHORIZED`, and call `ResetSystem(EfiResetCold)` **only** if `SetVariable == EFI_SUCCESS`.

---

## 6. Isolated T1–T4 Validation Plan (`efi_val_014_vars.fd`, Not Executed in Mission 020)

| Test | Purpose | Precondition | Expected Result |
|---|---|---|---|
| **T1** | Initial `SetVariable` + `GetVariable` (`ASL_RT_TEST`, GUID `{A51C0002-...-0140}`) | Disposable `efi_val_014_vars.fd` | `EFI_SUCCESS` (`0x0`), exact readback |
| **T2** | Update `ASL_RT_TEST` payload | T1 passed | `EFI_SUCCESS` (`0x0`), updated readback |
| **T3** | Reboot persistence on same disposable VARS | T2 passed | `PRE_GET` returns T2 payload; normal Primary boot |
| **T4** | Invalid attributes (`0x0`, non-zero size) | T3 passed | Non-zero EFI error status; unrelated vars untouched |

---

## 7. Primary / Secondary / Recovery Impact & Preservation Audit

- **Primary / Secondary / Stage-1 / `ASL_BOOT_STATE`:** Zero changes required for T1–T4; if Runtime Services fail, Primary safely halts without corrupting `ASL_BOOT_STATE` or blocking Recovery.
- **Preservation Audit:**
  - Source modifications: **None** (0 files modified).
  - Builds / boots / firmware writes / Git operations: **None**.
  - Canonical `C:\asl`: **UNTOUCHED (READ-ONLY)**.
  - Forbidden `C:\mitranet`: **NOT ACCESSED**.
