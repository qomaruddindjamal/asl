# V107-SECONDARY-CORE-SERVICES-VALIDATION-001 — Validation & Hardening Report

**Mission ID:** `V107-SECONDARY-CORE-SERVICES-VALIDATION-001`  
**Target:** `asl-secondary-bin` (ASL Kernel v1.0.7 Secondary Kernel)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Source:** [main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-secondary-bin/src/main.rs)  
**ISO Artifact:** `target\asl-core-kernel-v1.0.7-sec-replace-core-test.iso` (`4,360,192 bytes`, SHA-256 `865CB4433151D9A41185C2DAC44631AD7288C126B980FD599E9AE7CC467100DA`)  
**Runtime Log:** [sec_replace_core_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/sec_replace_core_serial.log)  
**Overall Status:** **PARTIAL** (all implemented non-destructive core services verified; intentional live `#DE`/`#GP`/`#PF` fault triggers and Stage-1 Boot Supervisor remain untested / out-of-scope)

---

## 1. Validation Summary

| Service | Component | Evidence | Status |
|---|---|---|---|
| **A. Static IDT & Exceptions** | `init_sec_idt()`, `SEC_IDT[32]`, `SEC_IDTR`, `sec_fault_de` (#DE vec 0), `sec_fault_gp` (#GP vec 13), `sec_fault_pf` (#PF vec 14 + `CR2`) | `lidt` executes cleanly; `[ASL-SEC] ... IDT=READY` and `[ASL-SEC-TEST] IDT=INITIALIZED` in serial log | **VERIFIED (INIT)** — live fault triggers **NOT TESTED** |
| **B. Physical Memory Allocator** | `SecMemManager::from_limine()`, `alloc_pages()`, `allocated_kb()`, `free_kb()` | `ALLOC_1PAGE=OK phys=0x000000000007E000`; `OOM_GUARD=PASS`; `Allocated: 0 KB -> 4 KB`; `Free: 2460 KB -> 2456 KB` | **PASS (`VERIFIED-ON-VM`)** |
| **C. Memory Accounting Clarity** | `Total` vs `Usable` vs `Reserved` in `meminfo` | See Section 2 below | **PASS WITH FINDING** |
| **D. Read-Only PCI Bus 0 Scan** | `pci_read_u32()` + `print_lspci()` | Detected 6 QEMU `q35` Bus 0 functions: `00:00.0 8086:29C0`, `00:01.0 1234:1111`, `00:02.0 8086:10D3`, `00:1F.0 8086:2918`, `00:1F.2 8086:2922`, `00:1F.3 8086:2930` | **PASS (`VERIFIED-ON-VM`)** |
| **E. RDTSC Uptime** | `read_tsc()` delta | `UPTIME_TSC_DELTA=0x00000002888F9E37` (monotonic raw cycle delta) | **PASS (RAW TSC)** — not calibrated wall-clock |
| **F. Dual-Role Shell** | `recovery`, `replace`, `help`, `status`, `meminfo`, `cpuinfo`, `lspci`, `uptime`, `selftest`, `diagnose`, `halt` | Clean transition `RECOVERY -> REPLACEMENT -> RECOVERY` with no crash or regression | **PASS (`VERIFIED-ON-VM`)** |
| **G. Stage-1 Boot Supervisor** | `BOOTX64.EFI` / pre-exec SHA-256 / persistent crash flag | Out of scope for this mission (`diagnose` honestly reports `PRIMARY_INTEGRITY=UNKNOWN`) | **NOT IMPLEMENTED (OUT OF SCOPE)** |

---

## 2. Key Technical Findings

### 2.1 `Total: 12853097 KB` in Secondary `meminfo`
In `SecMemManager::from_limine()` ([main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-secondary-bin/src/main.rs#L383-L409)), `total_kb` sums `length / 1024` across **all 16 Limine memory map entries**, including non-usable / reserved / MMIO regions (e.g., PCIe ECAM, APIC, high reserved holes).
- **Actual usable physical RAM** (`entry_type == 0`): **`2460 KB`** (`~2.4 MB`, matching QEMU `q35 -m 4M` after bootloader/kernel reservations).
- **`Total: 12853097 KB`** represents **total reported address-space extent**, not installed RAM.
- **`Reserved: 12850637 KB`** = `Total - Usable`.
- Recommendation (optional cosmetic hardening): label `Total` as `Span (all entries)` in a future patch if desired; no memory corruption or allocator bug exists.

### 2.2 Bump Allocator Limits (`SecMemManager`)
- Tracks up to 8 page-aligned usable regions (`regions: [MemRegion; 8]`).
- `alloc_pages()` uses `checked_mul(4096)` and `checked_add(bytes)` and rejects `0`-page allocations.
- No `free()`/deallocation path exists (intentional minimal bump allocator for Replacement Mode).

### 2.3 IDT Coverage
- `SEC_IDT` has 32 entries (`0..31`), populated for vectors `0` (`#DE`), `13` (`#GP`), and `14` (`#PF`, reading `CR2`).
- Gate type is `0x8E` (Present, DPL=0, 64-bit Interrupt Gate) with current `CS`.
- All three handlers log to COM1 and execute `cli; hlt` via `halt_forever()`.
- Vectors `1..12` and `15..31` remain `missing()` (not populated).

### 2.4 RDTSC Uptime
- `uptime` reports raw `read_tsc()` delta (`UPTIME_TSC_DELTA=0x00000002888F9E37`) since Secondary boot.
- It is **not** calibrated to seconds/milliseconds, and there is no PIT/APIC/HPET timer IRQ or scheduler tick in `asl-secondary-bin`.

---

## 3. Preservation & Scope Compliance

- `C:\asl` (canonical workspace): **UNTOUCHED (READ-ONLY)**.
- Forbidden workspace `C:\mitranet`: **NOT ACCESSED**.
- Primary Kernel crates (`asl-hal`, `asl-memory`, `asl-kernel-core`, `asl-cockpit-shell`, `asl-net`, `asl-driver-pci`, `asl-storage`): **UNTOUCHED** by this validation mission.
- No Git operations (`commit`, `push`, `merge`, `rebase`, `tag`, `release`).
- No `BOOTX64.EFI` created or UEFI boot architecture modified.
