# V107_RING3_LIVE_NEGATIVE_001_REPORT

**Mission ID:** `V107-RING3-LIVE-NEGATIVE-001`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**RAM Baseline:** **Exact `4 MB` (`-machine q35 -m 4M`)**  
**Final Decision:** **`PARTIAL`** (**`SYS_YIELD` (4), `SYS_GETPID` (8), and ALL FOUR reserved syscalls (`3, 5, 6, 7 → -3`) = `PASS — VERIFIED-ON-VM at 4 MB RAM`!** Supervisor-access `#PF` containment probe from CPL3 remains **`NOT TESTED`**.)

---

## 1. Live CPL3 Serial Evidence (`QEMU q35 -m 4M`)

Serial log: [ring3_live_neg_m001_4m.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/ring3_live_negative_m001/ring3_live_neg_m001_4m.log)

```text
Y4=OK G8=OK R3=OK R5=OK R6=OK R7=OK [ASL-RING3] RING3_SYS_EXIT_REQUESTED
[ASL-RING3] RING3_KERNEL_CONTINUATION_RESUMED exit_code=0x0000000000000000
ASL-KERNEL>_
```

---

## 2. Test Matrix

| Test | Syscall / Check | Expected | Actual | Status |
|---|---|---|---|---|
| **A1** | `SYS_YIELD` (ID `4`) from CPL3 | Return `0` | `Y4=OK` (`rax == 0`) | **PASS (`VERIFIED-ON-VM`, `4M`)** |
| **A2** | `SYS_GETPID` (ID `8`) from CPL3 | Return `1` | `G8=OK` (`rax == 1`) | **PASS (`VERIFIED-ON-VM`, `4M`)** |
| **B1** | Reserved ID `3` (`SYS_READ`) from CPL3 | Return `-3` | `R3=OK` (`rax == -3`) | **PASS (`VERIFIED-ON-VM`, `4M`)** |
| **B2** | Reserved ID `5` from CPL3 | Return `-3` | `R5=OK` (`rax == -3`) | **PASS (`VERIFIED-ON-VM`, `4M`)** |
| **B3** | Reserved ID `6` from CPL3 | Return `-3` | `R6=OK` (`rax == -3`) | **PASS (`VERIFIED-ON-VM`, `4M`)** |
| **B4** | Reserved ID `7` from CPL3 | Return `-3` | `R7=OK` (`rax == -3`) | **PASS (`VERIFIED-ON-VM`, `4M`)** |
| **Exit** | `SYS_EXIT(0)` (ID `1`) → Kernel continuation → Shell | `exit_code=0`, `ASL-KERNEL>_` | Exact match | **PASS (`VERIFIED-ON-VM`, `4M`)** |
| **C** | Supervisor-page access `#PF` containment from CPL3 | Controlled `#PF` + recovery | Not executed | **NOT TESTED** |

---

## 3. Isolated Diagnostic Artifacts

- Fixture ELF: `target\ring3_live_negative_m001\hello-neg-test.elf` (`768 bytes`, SHA-256 `CA4E73D592FC7B1AA846A38913D85B22EF3CD604B21452019FEC70979F1B86CA`)
- Disposable ISO: `target\ring3_live_negative_m001\ring3_live_neg_m001.iso`
- **Production source changes:** **None** (0 files modified).
- **Baseline ISO:** `target\asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso` (`4,823,040 bytes`, SHA-256 `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` — **UNCHANGED**).
- **RAM:** strictly **`4 MB`** (`-m 4M`).
- **Canonical `C:\asl`:** **UNTOUCHED (READ-ONLY)**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.

**STOP — AWAITING USER EVALUATION.**
