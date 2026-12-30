# V107-PRIMARY-FAILURE-SECONDARY-SURVIVAL-001 — Test & Verification Report

**Mission ID:** `V107-PRIMARY-FAILURE-SECONDARY-SURVIVAL-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Machine / RAM:** `QEMU q35 -m 4M`  
**Overall Mission Status:** **`PARTIAL`** (Independent Secondary survival in P1–P7 **PASS**; automatic failover via Stage-1 Boot Supervisor is **BLOCKED** / out-of-scope; intentional live `#DE`/`#GP`/`#PF` triggers are **NOT TESTED**)

---

## 1. Executive Summary

Using an isolated disposable test environment (`target\pfs_tests\`) and a verified SHA-256 backup (`target\pfs_backup_20261229\`), we proved that the standalone Secondary Kernel (`asl-secondary-bin`) boots cleanly and operates in both **Recovery Mode** and **Replacement Mode** when the Primary Kernel copy is:
- **P2 — Corrupted** (header + payload flipped in disposable copy; original untouched)
- **P3 — Missing** (excluded from disposable ISO)
- **P4 — Accidentally Deleted** (copied then deleted from disposable ISO root)

All original Primary and Secondary artifacts remained **100% unmodified** (`P7 ALL_ORIGINAL_INTACT=True`). No source code was modified. No Git operations were performed.

---

## 2. Original Artifact Inventory & Backup Verification (`P7`)

Backup directory: `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\pfs_backup_20261229\`

| Artifact | Original Path | Size (bytes) | SHA-256 | Pre-Test Backup Match | Post-Test Integrity (`P7`) |
|---|---|---:|---|---|---|
| `asl-kernel` | `target\x86_64-unknown-none\release\asl-kernel` | 505,776 | `8EE49B001096CC174562F57055AA43ACADAC199D1DCAE64C512974FE53F0A856` | MATCH | **MATCH** |
| `asl-core-kernel.iso` | `target\asl-core-kernel.iso` | 4,823,040 | `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` | MATCH | **MATCH** |
| `limine.conf` | `config\limine.conf` | 243 | `3BEF5A4F6B8CB30B20A1AED6FEA184452687160BD77446F0FAE8667F6FB1E775` | MATCH | **MATCH** |
| `asl-secondary-kernel` | `asl-secondary-bin\target\x86_64-unknown-none\release\asl-secondary-kernel` | 41,528 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` | MATCH | **MATCH** |
| `asl-core-kernel-v1.0.7-sec-replace-core-test.iso` | `target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso` | 4,360,192 | `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA` | MATCH | **MATCH** |
| `limine-sec.conf` | `target\iso_root_sec_core\boot\limine.conf` | 210 | `DA3193192CCF01F845F7B68E8A548345BFF8C709255E3EBCE8683739776F28C2` | MATCH | **MATCH** |

---

## 3. Isolated Disposable Test Environment & ISOs

All disposable roots, ISOs, and serial logs reside under: `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\pfs_tests\`

| Scenario | Disposable ISO | Size (bytes) | SHA-256 | Serial Log |
|---|---|---:|---|---|
| **P2 (Corrupt)** | `p2_corrupt_primary_sec_test.iso` | 4,876,288 | `B57EB4176C7F4F671260CAE00E42F070815FAC0016F8378279A9F48915C1BE50` | [p2_corrupt_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/pfs_tests/p2_corrupt_serial.log) |
| **P3 (Missing)** | `p3_missing_primary_sec_test.iso` | 4,370,432 | `E1BD6BC021B8357095697A947D4146A915B23EE88F720DAF5DCD7346C0898A9C` | [p3_missing_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/pfs_tests/p3_missing_serial.log) |
| **P4 (Deleted)** | `p4_deleted_primary_sec_test.iso` | 4,370,432 | `67D92753BFF0E4613BFDE320C81DE0A142C1E6716DE95F99DFDC55518B4DAC86` | [p4_deleted_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/pfs_tests/p4_deleted_serial.log) |

P2 corrupted Primary copy hash change verified:
- Before: `8EE49B001096CC174562F57055AA43ACADAC199D1DCAE64C512974FE53F0A856`
- After: `E3F77C598534FE78ABBA550B396912CE781AD399895C60D70D6FF5BCA9C38899` (`CHANGED=True`)

---

## 4. Scenario Results Matrix

| Scenario | Description | Result | Key Evidence |
|---|---|---|---|
| **P1** | Normal Primary boot | **PASS** | [p1_primary_normal_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/pfs_tests/p1_primary_normal_serial.log) — booted `q35 -m 4M` to `ASL-KERNEL>_` |
| **P2** | Corrupted Primary copy → Secondary boot | **PASS** | Independent Secondary boot succeeded; `diagnose` honestly reported `PRIMARY_INTEGRITY=UNKNOWN (no pre-exec SHA-256 Stage-1 Boot Supervisor)` |
| **P3** | Missing Primary → Secondary boot | **PASS** | `Test-Path boot\asl-kernel == False`; Secondary booted & ran Recovery + Replacement |
| **P4** | Accidental Primary deletion → Secondary boot | **PASS** | Copied `boot\asl-kernel` deleted (`True -> False`); Secondary booted & ran Recovery + Replacement |
| **P5** | Recovery Mode independence | **PASS** | `MODE=RECOVERY STATE=OPERATIONAL IDT=READY PRIMARY_STATUS=UNAVAILABLE`; `diagnose`, `status`, and switching to/from `replace` verified |
| **P6** | Replacement Mode core services | **PASS** | `MODE=REPLACEMENT PRIMARY_DEPENDENCY=NONE`; `IDT=INITIALIZED`, `ALLOC_1PAGE=OK phys=0x000000000007E000`, `OOM_GUARD=PASS`, `Allocated: 0 KB -> 4 KB`, `Free: 2460 KB -> 2456 KB`, 6 PCI Bus 0 functions, `UPTIME_TSC_DELTA=0x000000041ADDC05B`, `cpuinfo` (`QEMU Virtual CPU version 2.5+`, `CS: 0x0028`) |
| **P7** | Restoration & original integrity | **PASS** | All 6 original artifacts match backup SHA-256 (`ALL_ORIGINAL_INTACT=True`) |
| **Exception Live Tests** | Intentional `#DE`, `#GP`, `#PF`+`CR2` triggers | **NOT TESTED** | Only IDT initialization verified (`IDT=INITIALIZED`); no intentional crash trigger injected |
| **Automatic Failover** | Automatic selection after Primary corruption/deletion | **BLOCKED** | Requires authorized Stage-1 Boot Supervisor (`BOOTX64.EFI`) with pre-exec SHA-256 / persistent crash flag (out of scope) |

---

## 5. Preservation Audit & Source Changes

- **Source changes:** **None** (0 files modified).
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **None**.
- **Stage-1 Boot Supervisor (`BOOTX64.EFI`):** **Not created / not modified**.
- **Primary baseline tests preserved:** `asl-hal` 39/39, `asl-memory` 18/18, `asl-kernel-core` 43/43, `asl-cockpit-shell` 51/51, `asl-net` 94/94, `asl-driver-pci` 15/15, `asl-storage` 108/108 (368/368).
