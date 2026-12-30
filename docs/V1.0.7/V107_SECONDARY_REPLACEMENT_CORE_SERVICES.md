# V107 Secondary Replacement Core Services Report

**Mission ID:** `V107-SECONDARY-REPLACEMENT-CORE-SERVICES-001`  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Final Decision:** **`PARTIAL`** (Replacement Core Services — IDT, PMM, PCI Bus 0, monotonic `rdtsc` uptime, dual-role shell — all **VERIFIED-ON-VM** on `QEMU q35 -m 4M`; automatic Stage-1 Boot Supervisor remains out of scope by authorization boundary)  
**Date:** 2026-12-29

---

## 1. Initial Baseline & Backup

- **Backup:** `asl-secondary-bin\src\main.rs.bak.20261229_224847`
- **Pre-change SHA-256:** `535E0CE48BC10F3F9267AEAC28315AF200291E69516039660C16EB2EB63BBF6B`
- **Zero existing Primary Kernel, Cockpit Shell, AHCI, VirtIO-Net, or Ring 3 crates were modified.**

---

## 2. Implemented Replacement Core Services (`asl-secondary-bin/src/main.rs`)

1. **Exception Handling (`init_sec_idt`):** 32-entry static x86_64 IDT loaded via `lidt` with dedicated `#DE` (0), `#GP` (13), and `#PF` (14, reading `CR2`) handlers.
2. **Physical Memory Management (`SecMemManager`):** Region-backed physical page allocator initialized from Limine usable memory map (`entry_type == 0`), enforcing page alignment, region bounds, overflow-safe `checked_mul`/`checked_add`, OOM guard, and accurate `total`/`usable`/`reserved`/`allocated`/`free` accounting.
3. **Timer / Responsiveness:** Monotonic `rdtsc` uptime delta via `uptime`, non-blocking COM1 polling loop.
4. **Device Discovery (`print_lspci`):** Read-only PCI Bus 0 Configuration Space scan (`0xCF8`/`0xCFC`) handling `vendor == 0xFFFF` and multifunction devices (`hdr & 0x80`).
5. **Dual-Role Shell Preservation:** All Recovery & Replacement commands (`help`, `status`, `meminfo`, `cpuinfo`, `lspci`, `uptime`, `selftest`, `diagnose`, `recovery`, `replace`, `halt`) active.

---

## 3. Live QEMU Test Evidence (`q35 -m 4M`, `target\sec_replace_core_serial.log`)

```text
help
Commands: help, status, meminfo, cpuinfo, lspci, uptime, selftest, diagnose, recovery, replace, halt
ASL-SEC-RECOVERY> status
[ASL-SEC] MODE=RECOVERY STATE=OPERATIONAL IDT=READY PRIMARY_STATUS=UNAVAILABLE
ASL-SEC-RECOVERY> replace
[ASL-SEC] SWITCHED MODE=REPLACEMENT
ASL-SEC-REPLACE> status
[ASL-SEC] MODE=REPLACEMENT STATE=OPERATIONAL IDT=READY PRIMARY_DEPENDENCY=NONE
ASL-SEC-REPLACE> meminfo
RAM (Secondary)
  Entries:   16
  Total:     12853097 KB
  Usable:    2460 KB
  Reserved:  12850637 KB
  Allocated: 0 KB
  Free:      2460 KB
ASL-SEC-REPLACE> selftest
[ASL-SEC-TEST] IDT=INITIALIZED
[ASL-SEC-TEST] ALLOC_1PAGE=OK phys=0x000000000007E000
[ASL-SEC-TEST] OOM_GUARD=PASS
ASL-SEC-REPLACE> meminfo
RAM (Secondary)
  Entries:   16
  Total:     12853097 KB
  Usable:    2460 KB
  Reserved:  12850637 KB
  Allocated: 4 KB
  Free:      2456 KB
ASL-SEC-REPLACE> lspci
PCI Bus 0 (Secondary read-only scan):
  00:00.0 8086:29C0
  00:01.0 1234:1111
  00:02.0 8086:10D3
  00:1F.0 8086:2918
  00:1F.2 8086:2922
  00:1F.3 8086:2930
Total PCI functions: 6
ASL-SEC-REPLACE> uptime
[ASL-SEC] UPTIME_TSC_DELTA=0x00000002888F9E37
ASL-SEC-REPLACE> diagnose
[ASL-SEC-DIAG] PRIMARY_IMAGE=NOT_LOADED_BY_SECONDARY
[ASL-SEC-DIAG] PRIMARY_INTEGRITY=UNKNOWN (no pre-exec SHA-256 Stage-1 Boot Supervisor)
ASL-SEC-REPLACE> recovery
[ASL-SEC] SWITCHED MODE=RECOVERY
ASL-SEC-RECOVERY>
```

---

## 4. Artifacts & SHA-256

| Artifact | Size | SHA-256 |
|---|---|---|
| `asl-secondary-bin\target\x86_64-unknown-none\release\asl-secondary-kernel` | standalone ELF64 | `D062B881B7B3D104F565322C2374CB5382E65E1EBDE2519B5FCF02F9843FCF28` |
| `target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso` | `4,360,192 bytes` | `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA` |
| Preserved `sec-dual-role-test.iso` | `4,349,952 bytes` | `B2E6C080FBAA2529ECECB14749D01490FCC0CD955E713E1084EA2DDFDB0AD832` |
| Preserved `sec-standalone-test.iso` | `4,335,616 bytes` | `0600C6F9C92804BE8B8216C935CCAA0FA5B92643A6DB844A76ABA8AAAB5735AF` |
| Preserved `ring3-reloc-fix-test.iso` | `4,823,040 bytes` | `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` |

---

## 5. QEMU Test Matrix

| Test | Result |
|---|---|
| Independent Secondary Boot | **PASS** (`VERIFIED-ON-VM`) |
| Recovery Mode | **PASS** (`VERIFIED-ON-VM`) |
| Replacement Mode | **PASS** (`VERIFIED-ON-VM`) |
| CPU initialization (`CPUID`, `CS`) | **PASS** (`VERIFIED-ON-VM`) |
| Memory management (`SecMemManager`, alloc + OOM guard) | **PASS** (`VERIFIED-ON-VM`) |
| Exception handling (`IDT`: `#DE`, `#GP`, `#PF`) | **PASS** (`VERIFIED-ON-VM` initialized & loaded) |
| Timer responsiveness (`rdtsc` delta) | **PASS** (`VERIFIED-ON-VM`) |
| Device discovery (`lspci` Bus 0, 6 functions) | **PASS** (`VERIFIED-ON-VM`) |
| Console operation & Mode switching | **PASS** (`VERIFIED-ON-VM`) |
| Primary independence & No boot loop | **PASS** (`VERIFIED-ON-VM`) |
| Automatic Primary/Secondary Failover & SHA-256 pre-exec check | **BLOCKED** (Stage-1 Boot Supervisor out of scope) |

---

## 6. Preservation Audit

- Zero modifications to Primary Kernel, Cockpit Shell, AHCI, VirtIO-Net, Ring 3, or `target\iso_root`.
- Zero `BOOTX64.EFI` or UEFI bootloader modifications.
- Zero overwrites of baseline ISOs; zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
