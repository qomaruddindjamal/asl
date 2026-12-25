# PHASE 07: LIMINE SMP PROTOCOL ROOT-CAUSE REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-07-LIMINE-SMP-PROTOCOL-ROOT-CAUSE-INVESTIGATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Final Status:** **PARTIAL** (`REQUESTS_END_MARKER` missing `#[used]` fixed and verified in ELF between `START` and `END` markers, but `SMP_REQUEST.response` remains `null` in QEMU `-M q35 -smp 2 -m 512M`)

---

## 1. ELF & Linker Marker Evidence

1. Initial ELF inspection revealed `REQUESTS_END_MARKER` was stripped (`END: None`) because it lacked `#[used]`.
2. Added `#[used]` to `REQUESTS_END_MARKER` in `asl-kernel/asl-kernel-bin/src/main.rs`.
3. Re-verified `asl-kernel/target/x86_64-unknown-none/release/asl-kernel`:
   - `REQUESTS_START_MARKER`: `0x1000`
   - `SMP_REQUEST`: `0x1020`
   - `REQUESTS_END_MARKER`: `0x1130`

---

## 2. Root-Cause Classification

- **Primary Finding:** Even with `REQUESTS_START_MARKER`, `SMP_REQUEST`, and `REQUESTS_END_MARKER` contiguous and ordered (`0x1000..0x1130`), `SMP_REQUEST.response` remains `null` under QEMU `-M q35 -smp 2 -m 512M` (`v104_phase07_smp2_qemu.log`).
- **Classification:** **G** (The Limine binary/protocol revision in `asl-kernel/target/iso_root/boot/limine` with `BASE_REVISION = 2` did not populate `SMP_REQUEST.response`).

---

## 3. Regression & Preservation Lock

- `cargo check --target x86_64-unknown-none --workspace`: **PASS**
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`: **PASS**
- ACPI MADT & MCFG discovery and checksums: **PASS**
- `C:\asl`, protected worktrees, `asl-core-kernel-v1.0.4.iso`, `release-preparation\v1.0.4\`, and `fat32_test_writable.img` remain untouched; no commits, pushes, tags, or releases occurred.
