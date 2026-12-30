# V107_M038S4_BIOS_4MB_MINIMUM_RAM_REPORT

**Mission ID:** `V107-M038-S4`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Boot Path:** **BIOS / Limine** (`-machine q35 -m 4M -vga std -boot order=d`)

---

## 1. Existing BIOS/Limine Artifacts Verified

| Artifact | Size (bytes) | SHA-256 |
|---|---:|---|
| `target\asl-core-kernel.iso` (Primary) | 4,823,040 | `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` |
| `target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso` (Secondary/Recovery) | 4,360,192 | `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA` |

---

## 2. Live BIOS/Limine **`-m 4M`** Validation Results

| Kernel | Configured RAM | Status | Key Serial Evidence |
|---|---|---|---|
| **Primary Kernel** | **`4 MB` (`-m 4M`)** | **PASS (`VERIFIED-ON-VM`)** | [m038s4_prim_bios_4m.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/m038s4_prim_bios_4m.log) — `[ASL-CHK] STAGE 1/2/3/9 SUCCESS` → `ASL-KERNEL>_` |
| **Secondary / Recovery Kernel** | **`4 MB` (`-m 4M`)** | **PASS (`VERIFIED-ON-VM`)** | [m038s4_sec_bios_4m.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/m038s4_sec_bios_4m.log) — `STACK/IDT/PMM INITIALIZED`, `Usable: 2460 KB`, `Allocated: 0 KB`, `Free: 2460 KB`, `MODE=RECOVERY READY` → `ASL-SEC-RECOVERY>` |

---

## 3. Boot Path RAM Comparison Matrix

| Boot Path | Configured RAM | Result | Notes |
|---|---|---|---|
| **BIOS / Limine** | **`4 MB`** | **PASS** | Both Primary (`ASL-KERNEL>_`) and Secondary/Recovery (`ASL-SEC-RECOVERY>`, `2,460 KB` usable) run cleanly |
| **UEFI / OVMF** | **`4 MB`** | **FAIL (firmware)** | `edk2-x86_64-code.fd` emits `0 bytes` on COM1; DXE/BDS cannot fit in `4 MB` (M038-S2) |
| **UEFI / OVMF** | **`256 MB`** | **PASS** | Full Stage-1 → Primary → Panic → Cold Reset → Secondary Recovery (`~208 MB` usable) (M038 / M038-S3) |

**Conclusion:** Both **Primary** and **Secondary/Recovery** kernels genuinely run inside **`4 MB` RAM** on BIOS/Limine. The `256 MB` requirement belongs strictly to **OVMF UEFI firmware**, not the ASL kernels.

---

## 4. Preservation Lock

- Zero source changes, zero rebuilds, zero ISO changes, zero Git operations.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed.
