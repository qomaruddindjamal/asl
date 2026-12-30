# V107-SMP-AP-PAT-CONSISTENCY-AND-IDENTITY-MAPPING-PREFLIGHT-019

**Mission ID:** `V107-SMP-AP-PAT-CONSISTENCY-AND-IDENTITY-MAPPING-PREFLIGHT-019`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY** (0 source modifications; 0 rebuilds; 0 Runtime Services calls; 0 firmware writes)  
**Final Decision:** **`B. READY WITH CONDITIONS`**

---

## 1. Executive Decision

| Area | Status | Evidence |
|---|---|---|
| **BSP `IA32_PAT` (`0x277`)** | **VERIFIED-ON-VM** | `0x0000010500070406` (`PA0=WB`, `PA3=UC`) in [pat_diag_018_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/pat_diag_018_serial.log) |
| **AP `IA32_PAT` comparison** | **NOT TESTED** | Default QEMU run has 1 vCPU (BSP only; no `AP START REQUESTED` emitted). |
| **Source-level PAT consistency** | **PARTIAL** | No code in `asl-kernel-bin`, `asl-hal`, or `asl-memory` writes MSR `0x277` (`IA32_PAT`). |
| **SMP TLB shootdown** | **BLOCKED (NOT IMPLEMENTED)** | Only local `invlpg` exists in `asl-memory\src\paging.rs` (`invalidate_page_tlb`). No IPI/ACK TLB shootdown exists. |
| **5 EFI runtime descriptors reserved** | **VERIFIED** | All 5 physical ranges appear as non-usable (`typ: 1` Reserved) in Limine's memmap in `pat_diag_018_serial.log`. |

---

## 2. AP Startup & PAT Architecture

- Inspected [asl-kernel-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-kernel-bin/src/main.rs#L669-L724):
  - `asl_ap_entry(info: *const LimineSmpInfo)` calls `init_ap_tss_ist1(lapic_id)`, increments `AP_ONLINE_COUNT`, runs a 1000-iteration atomic counter test, then halts in `loop { hlt }`.
  - Neither BSP nor AP writes `IA32_PAT` (MSR `0x277`).
  - In `pat_diag_018_serial.log`, `[ASL-SMP] AP ENUMERATION COMPLETE` appears with **0** `AP START REQUESTED` lines (QEMU single-vCPU default).

---

## 3. SMP & TLB Synchronization Findings

1. **`CLI` scope:** Disables interrupts **only** on the executing CPU.
2. **Local TLB flush only:** `asl-memory/src/paging.rs` provides `invalidate_page_tlb(virt)` (`invlpg [virt]`, lines 184–188).
3. **No IPI / TLB shootdown:** No cross-CPU IPI invalidation or acknowledgment barrier exists in `asl-kernel-bin`, `asl-hal`, or `asl-memory`.
4. **Implication:** For the current **uniprocessor (BSP-only)** QEMU configuration (or if APs remain halted in `hlt`), a BSP-only identity map + local `CR3` reload / `invlpg` is safe. For multi-CPU operation with active APs, an IPI TLB shootdown with ACK barrier is **required** before modifying shared page tables.

---

## 4. Five Physical `EFI_MEMORY_RUNTIME` Ranges (Verified Reserved in Limine Memmap)

| Region | Start | End (excl.) | Limine Memmap Entry (`pat_diag_018_serial.log`) | Cache Policy | Permissions |
|---|---|---|---|---|---|
| Runtime Data #1 | `0x0EA41000` | `0x0EB02000` | `base: 245633024 len: 790528 typ: 1` | `WB` (`PA0=0x06`, `0/0/0`) | `P=1, RW=1, US=0, NX=1` |
| Runtime Data #2 | `0x0F4ED000` | `0x0F5ED000` | `base: 256823296 len: 1048576 typ: 1` | `WB` (`PA0=0x06`, `0/0/0`) | `P=1, RW=1, US=0, NX=1` |
| Runtime Code | `0x0F5ED000` | `0x0F6ED000` | `base: 257871872 len: 1048576 typ: 1` | `WB` (`PA0=0x06`, `0/0/0`) | `P=1, RW=0, US=0, NX=0` |
| Runtime Data #3 | `0x0FEF4000` | `0x0FF78000` | `base: 267337728 len: 540672 typ: 1` | `WB` (`PA0=0x06`, `0/0/0`) | `P=1, RW=1, US=0, NX=1` |
| Runtime MMIO | `0xFFC00000` | `0x100000000` | `base: 4290772992 len: 4194304 typ: 1` | `UC` (`PA3=0x00`, `0/1/1`) | `P=1, RW=1, US=0, NX=1` |

---

## 5. Mandatory Conditions for Implementation (`B. READY WITH CONDITIONS`)

1. Map **only** the 5 physical ranges above (`VA == PA`, `US=0`) using the exact permissions and cache policies in Section 4.
2. Perform the mapping on the **BSP** while APs are either absent (`expected_aps == 0`) or parked in `hlt`, and flush the local TLB (`invlpg` / `CR3` reload).
3. Invoke `GetVariable` / `SetVariable` / `ResetSystem` at their **physical addresses** under `cli`.
4. Add an isolated `T1–T4` re-test on disposable `efi_val_014_vars.fd` to prove `EFI_SUCCESS` and reboot persistence **before** enabling `panic()` reset or Stage-1 hash sync.

## 6. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Rebuilds / ISO changes / firmware writes:** **None**.
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
