# V107-MISSION-037-PANIC-TRIGGER-ARCHITECTURE-AUDIT

**Mission ID:** `V107-M037`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY INVESTIGATION + ISOLATED TEST DESIGN** (0 source modifications; 0 builds; 0 QEMU boots; 0 Git operations)  
**Final Decision:** **`ISOLATED DIAGNOSTIC BUILD REQUIRED`**

---

## 1. Executive Summary

- All Mission 036 baseline artifacts match their recorded SHA-256 hashes identically.
- No safe external panic trigger exists in the unmodified M032 Production Primary ELF (`asl-cockpit-shell` has no `"panic"` command).
- **Recommended Method:** An **isolated diagnostic build** (separate `CARGO_TARGET_DIR` and disposable `BOOTX64.efi` hash) that calls `panic!("M038 controlled panic test")` directly after `init_efi_runtime_identity_mapping()` and AP startup, exercising the **exact unmodified production** `panic()` and `try_persist_primary_failed_and_reset()` code paths in `asl-kernel-core/src/lib.rs`.

---

## 2. Mission 036 Baseline Verification (Verified On-Disk)

| Artifact | Size (bytes) | SHA-256 | Match |
|---|---:|---|---|
| M032 Production Primary ELF | 527,184 | `56312415A5FE13FDDDB5CEF4DA47C97742357A9C0261C55C9A0F497FAD8DD8EC` | **MATCH** |
| Stage-1 M036 `BOOTX64.efi` | 9,728 | `934BEF1C9CB395F2237E01747B2905E0BAABC8FE34CDD854989BDD35E2682587` | **MATCH** |
| Stage-1 `src/main.rs` | 18,796 | `D11DD682D2FF51BA61DF5C90AA0F50D77C523C270283A959A473BB5B211795F9` | **MATCH** |
| Secondary ELF | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` | **MATCH** |
| Original OVMF VARS | 540,672 | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` | **MATCH** |

---

## 3. Test Method Decision Matrix

| Method | Modifies Production ELF | Calls Production `panic()` | Deterministic | Safety |
|---|---|---|---|---|
| Existing serial/shell command | No | **Not present** (`VERIFIED FROM SOURCE`) | N/A | N/A |
| QEMU monitor (`system_reset`) | No | **No** (bypasses `panic()` & `SetVariable`) | Yes | Low (does not test failover chain) |
| GDB breakpoint/call | No binary change | Risky (manual RIP/stack manipulation) | Medium | Medium |
| CPU exception injection | No | Not guaranteed | Low | Low |
| **Isolated diagnostic build** | **No** (separate target dir & disposable Stage-1 copy) | **Yes — exact production `panic()` & `try_persist_primary_failed_and_reset()`** | **Yes** | **High** |

---

## 4. Recommended Failover Test Procedure (Future Authorized Mission 038)

1. Temporarily inject a single `panic!("M038 controlled panic")` trigger in a disposable build targeting `target\efi_m038_cargo` (immediately restoring `asl-kernel-bin/src/main.rs` afterward).
2. Build a matching **disposable** Stage-1 copy in `target\stage1_m038_cargo` with that test ELF's SHA-256 (leaving M036 `BOOTX64.efi` untouched).
3. Boot under QEMU/OVMF (`-machine q35 -m 256M -smp 2`, **no** `-no-reboot`) using a fresh disposable `efi_val_038_vars.fd`.
4. Verify complete end-to-end chain in serial log:
   `Stage-1 PRIMARY_HASH=MATCH → Primary Boot → init_efi_runtime_identity_mapping() → AP ONLINE → panic() → [ASL-CORE-PANIC] PRIMARY_FAILED_PERSISTED -> RESET → UEFI Cold Reset → Stage-1 STATE=PRIMARY_FAILED_FLAG_ACTIVE → Secondary Entry → [ASL-SEC] MODE=RECOVERY READY`.

---

## 5. Preservation Audit

- **Source changes:** **None** (0 files modified).
- **Builds / QEMU boots / firmware writes:** **None**.
- **Original OVMF VARS:** **UNMODIFIED** (`5D2AC383...5D1E`).
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden retired workspace (`C:\mitranet`):** **NOT ACCESSED**.
- **Git operations:** **NONE**.

**STOP — AWAITING EXPLICIT USER REVIEW AND AUTHORIZATION.**
