# V107-UEFI-RUNTIME-ADDRESSING-ARCHITECTURE-AUDIT-015

**Mission ID:** `V107-UEFI-RUNTIME-ADDRESSING-ARCHITECTURE-AUDIT-015`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **READ-ONLY** (0 source modifications; 0 rebuilds; 0 Runtime Services calls; 0 firmware writes)  
**Recommended Architecture:** **Option A — Scoped Physical Identity Mapping (`VA == PA`) for the 5 `EFI_MEMORY_RUNTIME` Descriptors**

---

## 1. Verified Facts from Missions 010, 011, and 014

1. **No `SetVirtualAddressMap` called by Limine:** Every `EFI_MEMORY_RUNTIME` descriptor reported by `LIMINE_EFI_MEMMAP_REQUEST` has `VirtualStart = 0x0`.
2. **Pointer Semantics:** Limine hands over `ST` as an HHDM address (`0xFFFF80000F5EC018`), while `ST.RuntimeServices` (`0x0F5ECB98`), `SetVariable` (`0x0F6C8F74`), and `ResetSystem` (`0x0F6D3522`) remain **physical addresses**.
3. **Mission 014 Failure Forensics:** Calling `GetVariable` through HHDM (`0xFFFF8000_0F6C8F74`) stopped inside firmware code before `[ASL-RT014] PRE_GET` was printed. Because `SetVirtualAddressMap` was never called, OVMF runtime drivers dereference internal **physical** addresses (`0x0FXXXXXX` and pflash MMIO `0xFFC00000`).

---

## 2. Architecture Comparison

| Criteria | Option A: Physical Identity Mapping (`VA == PA`) | Option B: `SetVirtualAddressMap` |
|---|---|---|
| **Limine compatibility** | **HIGH** — matches Limine's physical-mode handover directly | **LOW** — one-shot, irreversible transition post-`ExitBootServices` |
| **Firmware compatibility** | **HIGH** — works natively with physical-mode OVMF drivers | **MEDIUM** — requires exact descriptor list + `ConvertPointer` support |
| **Kernel mapping complexity** | **LOW** — 5 regions (`0x0EA41000`, `0x0F4ED000`, `0x0F5ED000`, `0x0FEF4000`, `0xFFC00000`) | **HIGH** — must convert every descriptor and assign non-overlapping `VirtualStart` |
| **Memory isolation** | **HIGH** (supervisor-only `US=0`; can be scoped to fatal/test CR3) | **HIGH** |
| **MMIO (`0xFFC00000`)** | **Simple** — identity map with `PCD`/`PWT` (uncached) | Complex — requires virtual MMIO relocation |
| **Runtime pointer semantics** | Call exact physical pointers as handed by firmware | Mutates firmware internal pointers irreversibly |
| **Failure recovery** | **Clean** — does not mutate firmware state | **Irreversible** — failed transition leaves firmware unusable |
| **Long-term maintainability** | **BEST** | Higher risk across firmware versions |

---

## 3. Recommended Minimal Implementation Scope (Future Authorized Mission)

1. Identity-map (`VA == PA`, `US=0`, `P=1`) only the 5 `EFI_MEMORY_RUNTIME` descriptors from `LIMINE_EFI_MEMMAP_REQUEST` (with `UC`/cache-disable on `EfiMemoryMappedIO` `0xFFC00000`).
2. Call `GetVariable` / `SetVariable` / `ResetSystem` at their **physical addresses** (`0x0F6C8F74`, `0x0F6D3522`) — do **not** add `HHDM_BASE` when executing firmware code.
3. Re-run isolated `T1–T4` (`ASL_RT_TEST`) on disposable `efi_val_014_vars.fd` to prove `EFI_SUCCESS` and reboot persistence before any `panic()` / Stage-1 activation.

## 4. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Rebuilds / ISO changes / firmware writes / Stage-1 hash sync:** **None**.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
