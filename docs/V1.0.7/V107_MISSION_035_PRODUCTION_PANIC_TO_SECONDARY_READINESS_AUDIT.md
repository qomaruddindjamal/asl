# V107-MISSION-035-PRODUCTION-PANIC-TO-SECONDARY-READINESS-AUDIT

**Mission ID:** `V107-M035`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY PRODUCTION AUDIT** (0 source modifications; 0 builds; 0 QEMU boots; 0 Git operations)  
**Final Decision:** **`READY WITH CONDITIONS`**

---

## 1. Executive Summary

Every component of the end-to-end failover chain (`Primary panic → FLAG_PRIMARY_FAILED → ResetSystem → UEFI reboot → Stage-1 → Secondary Recovery Mode`) is implemented, verified individually on VM, and contract-compatible on `ASL_BOOT_STATE` (`v1`, 16 bytes, GUID `{A51C0001-2026-4107-B001-000000000107}`, `NV|BS|RT`, `FLAG_PRIMARY_FAILED = 0x0001`).

The **only remaining prerequisite** before a separately authorized live end-to-end test is synchronizing `EXPECTED_PRIMARY_SHA256` in a backed-up build of `BOOTX64.efi` from the old pre-M002 hash (`8EE49B00...56`) to the current M032 Primary ELF hash (`56312415...D8EC`).

---

## 2. Verified On-Disk Artifact Matrix

| Artifact | Size (bytes) | SHA-256 |
|---|---:|---|
| `asl-kernel-bin/src/main.rs` | 42,354 | `FC8CC8128DC19BEE092BA055D096614A2377DA171B35CAF5DC855ED883DA6F74` |
| `asl-kernel-core/src/lib.rs` | 346,817 | `FE8040A7CBFAD626B4C2F73C14E406924D9D7B778F84A53C47C84D5EF4DCAB76` |
| **M032 Production Primary ELF** | **527,184** | **`56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC`** |
| M034 Isolated Harness ELF | 531,280 | `F7E96F3C18AD1BBA08EA48858AB4C92A3923458AEE18BE65ED8BE9557E3B4F13` |
| Stage-1 `BOOTX64.efi` | 9,728 | `5DBE1FDB011C6C094B51FE1C86E8887DA6FF92CB618A74D698B43532EACA4A28` |
| Stage-1 `src/main.rs` | 18,796 | `5CA0966A34AF77D3B38B28B08FB97D60743B954629C560F38D3FDCCD3E247920` |
| Secondary ELF | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` |
| Secondary `src/main.rs` | 19,931 | `7F58C159267E87A46BD4499040E7245166DF32500E3F999A681C32E7ED593527` |
| Original OVMF VARS | 540,672 | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` |

- **Hash mismatch confirmed:** `EXPECTED_PRIMARY_SHA256` in `asl-stage1-supervisor/src/main.rs:12-13` still starts with `0x8E, 0xE4, 0x9B, 0x00...` (pre-M002 baseline), **not** M032 (`0x56, 0x31, 0x24, 0x15...`).

---

## 3. Actual Production Boot & Failover Flow

```mermaid
flowchart TD
    A["UEFI Firmware (OVMF)"] --> B["Stage-1 BOOTX64.efi"]
    B -->|"ASL_BOOT_STATE clean & hash matches"| C["Primary Kernel (M032 ELF)"]
    B -->|"FLAG_PRIMARY_FAILED / mismatch / missing / corrupt"| D["Secondary Kernel (Recovery/Replacement)"]
    B -->|"Secondary missing/corrupt"| E["Controlled Halt (no boot loop)"]
    C --> F["init_efi_runtime_identity_mapping() (0x745 pages)"]
    F --> G["set_efi_runtime_code_range() (AtomicU64)"]
    G --> H["SMP AP Startup (-smp 2)"]
    H --> I["Normal Operation"]
    I -.->|"NOT YET TESTED END-TO-END: panic()"| J["try_persist_primary_failed_and_reset()"]
    J --> K["SetVariable(FLAG_PRIMARY_FAILED=1)"]
    K -->|"EFI_SUCCESS"| L["ResetSystem(EfiResetCold)"]
    K -->|"Error / Invalid Ptr"| M["Fail-Closed Controlled Halt"]
    L --> A
```

---

## 4. Failure Matrix

| Condition | Expected Handling | Status |
|---|---|---|
| Primary panic before EFI mapping | Fail closed (`EFI_RS_UNAVAILABLE`) | **VERIFIED FROM SOURCE** |
| Runtime Code range missing/empty | Return without calling EFI Runtime | **VERIFIED FROM SOURCE** |
| `SetVariable` / `ResetSystem` ptr out of bounds | Return without transmute/call | **VERIFIED FROM SOURCE** |
| `SetVariable` fails | Log error; **do not** call `ResetSystem` | **VERIFIED FROM SOURCE** |
| `ASL_BOOT_STATE` corrupt / unsupported version | Stage-1 selects Secondary | **VERIFIED IN EXISTING RUNTIME TEST (R5b, R10)** |
| Primary hash mismatch | Stage-1 rejects Primary, selects Secondary | **VERIFIED IN EXISTING RUNTIME TEST (S3, S4, R6)** |
| Secondary missing/corrupt | Stage-1 controlled halt (no boot loop) | **VERIFIED IN EXISTING RUNTIME TEST (S7)** |
| End-to-end production `panic()` → Stage-1 → Secondary | Full live crash-to-Recovery chain | **NOT TESTED** |

---

## 5. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Builds / QEMU boots / firmware writes:** **None**.
- **Original OVMF VARS:** **UNMODIFIED** (`5D2AC383...5D1E`).
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden retired workspace (`C:\mitranet`):** **NOT ACCESSED**.
- **Git operations:** **NONE**.

**STOP — AWAITING EXPLICIT USER REVIEW AND AUTHORIZATION.**
