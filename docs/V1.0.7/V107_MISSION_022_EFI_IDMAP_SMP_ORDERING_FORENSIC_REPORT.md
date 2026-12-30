# V107-MISSION-022-EFI-IDMAP-SMP-ORDERING-FORENSIC-REPORT

**Mission ID:** `V107-MISSION-022-EFI-IDMAP-SMP-ORDERING-FORENSIC-REPORT`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY** (0 source modifications; 0 builds; 0 QEMU boots; 0 Git operations)  
**Final Decision:** **`READY WITH CONDITIONS` (for Mission 023)**

---

## 1. Executive Summary

Both Mission 021 questions are **conclusively resolved** by static forensic analysis:

1. **Exact Root Cause of Mission 021 Hang After `IDMAP_OK` (`PROVEN FACT`):**  
   In `diag_alloc_pt_page(hhdm)` (Mission 021 test build), `DIAG_PT_POOL` resides in kernel `.bss` at `0xFFFFFFFF80XXXXXX`. Because `0xFFFFFFFF80XXXXXX > HHDM (0xFFFF800000000000)`, `va.checked_sub(hhdm)` **did not return `None`** — it succeeded and returned a bogus physical address `0x00007FFF80XXXXXX` instead of falling through to `.or_else(|| va - kernel_virtual_base + kernel_physical_base)`. Every newly installed `PML4[0]` / `PDPT` / `PD` entry therefore pointed to an invalid physical page, causing an immediate fault on the first identity-mapped dereference (`rs_pa = 0x0F5ECB98`).
2. **SMP Startup Ordering (`VERIFIED`):**  
   In [asl-kernel-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-bin/src/main.rs#L689-L707), `(*cpu_ptr).goto_address.store(asl_ap_entry...)` runs **before** `_asl_kernel_entry(handover_ptr)`. In the single-vCPU QEMU run, `expected_aps == 0` so no AP started. For multi-vCPU safety, identity mapping must be performed **before** the SMP startup loop.

---

## 2. Investigation B — `diag_alloc_pt_page()` VA-to-PA Proof

| Expression | Value for `DIAG_PT_POOL` (`.bss`) | Result |
|---|---|---|
| `va` | `0xFFFFFFFF80XXXXXX` | Higher-half kernel image |
| `hhdm` | `0xFFFF800000000000` | Limine HHDM base |
| `va.checked_sub(hhdm)` | `Some(0x00007FFF80XXXXXX)` | **BUG:** short-circuits `.or_else()`, bogus PA |
| `va - kernel_virtual_base + kernel_physical_base` | `Some(0x0000000000XXXXXX)` | **CORRECT** physical address |

---

## 3. Minimal Corrective Recommendation (Not Implemented in Mission 022)

1. In `diag_alloc_pt_page()`: **remove** `va.checked_sub(hhdm)` and compute `pa = va.checked_sub(h.kernel_virtual_base)?.checked_add(h.kernel_physical_base)?` directly (since `DIAG_PT_POOL` is always in kernel `.bss`, never in HHDM).
2. Run `diag_identity_map_efi_and_test_t1_t4()` **before** the AP startup loop in `asl-kernel-bin/src/main.rs` (when no AP can possibly be running).
3. In Mission 023, re-run isolated T1–T4 on disposable `efi_val_014_vars.fd`.

---

## 4. Preservation Audit

- Source modifications: **None** (0 files modified).
- Builds / tests / QEMU boots / Runtime Services calls: **None**.
- Original OVMF VARS: **UNTOUCHED**.
- Primary / Secondary / Recovery / Stage-1 / baseline ISOs: **UNMODIFIED**.
- Canonical `C:\asl`: **UNTOUCHED (READ-ONLY)**.
- Forbidden retired workspace (`C:\mitranet`): **NOT ACCESSED**.
- Git operations: **NONE**.
