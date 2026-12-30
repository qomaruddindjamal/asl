# V107-STAGE1-BOOT-SUPERVISOR-IMPLEMENTATION-001 — Architecture Design

**Mission ID:** `V107-STAGE1-BOOT-SUPERVISOR-IMPLEMENTATION-001`  
**Project:** ASL Kernel v1.0.7  
**Target:** `x86_64-unknown-uefi` (`EFI\BOOT\BOOTX64.EFI`)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Status:** Architecture approved for isolated QEMU/OVMF implementation and testing

---

## 1. Boot Flow Architecture (Limine-Compatible Chainload)

Both Primary (`asl-kernel.elf`) and Secondary (`asl-secondary-kernel.elf`) require the **Limine boot protocol handover** (base revision, memmap, framebuffer/modules for Primary; base revision + memmap for Secondary). Rather than bypassing Limine, `BOOTX64.EFI` acts as a **Stage-1 UEFI Boot Supervisor** that validates and selects the target kernel, then chainloads the original Limine UEFI binary preserved at `EFI\BOOT\LIMINE.EFI`.

```text
UEFI Firmware (OVMF / edk2-x86_64-code.fd)
  └─> EFI\BOOT\BOOTX64.EFI  (ASL Stage-1 Boot Supervisor)
        ├─ 1. Read UEFI NV variable "ASL_BOOT_STATE" (v1, magic, CRC/checksum)
        ├─ 2. Open \boot\asl-kernel.elf via SimpleFileSystem
        ├─ 3. Validate ELF64 header (0x7F 'E' 'L' 'F', class=64-bit, EM_X86_64)
        ├─ 4. Compute SHA-256 (FIPS 180-4) & compare to build-time EXPECTED_PRIMARY_SHA256
        ├─ 5. Apply selection policy:
        │       ├─ Primary valid & no failure flag → write Primary \boot\limine.conf
        │       └─ Missing / corrupt / hash mismatch / flag active / corrupt state
        │            → validate \boot\asl-secondary-kernel.elf
        │            → write Secondary \boot\limine.conf (or explicit halt if missing/corrupt)
        └─ 6. Chainload EFI\BOOT\LIMINE.EFI via BS->LoadImage + BS->StartImage
                └─> Limine loads selected kernel with full Limine handover
```

## 2. UEFI Persistent Variable Format (`ASL_BOOT_STATE`)

- **Name:** `ASL_BOOT_STATE` (UTF-16)
- **Vendor GUID:** `{A51C0001-2026-4107-B001-000000000107}`
- **Attributes:** `EFI_VARIABLE_NON_VOLATILE | EFI_VARIABLE_BOOTSERVICE_ACCESS | EFI_VARIABLE_RUNTIME_ACCESS` (`0x00000007`)
- **Size:** 16 bytes (`#[repr(C)]`)
  - `magic: u32` = `0x4153_4C31` (`"ASL1"`)
  - `version: u16` = `1`
  - `flags: u16` (`0x0001` = `FLAG_PRIMARY_FAILED`, `0x0002` = `FLAG_RECOVERY_ARMED`)
  - `fail_count: u32` (incremented on Primary fatal failure)
  - `checksum: u32` (XOR/sum integrity check over first 12 bytes)

### State Transitions
- Absent on first boot → treated as clean state (`flags=0`, `fail_count=0`).
- Corrupt (`magic`, `version`, or `checksum` mismatch) → **safe recovery policy**: select Secondary, do not run Primary blindly.
- `FLAG_PRIMARY_FAILED` set → select Secondary without executing Primary; clear flag only on explicit recovery/reset policy so stale flags cannot lock Secondary forever.
- Read/write failure on `GetVariable`/`SetVariable` → explicitly logged to COM1; falls back safely.

## 3. Primary Integrity & Trust Model

- `EXPECTED_PRIMARY_SHA256: [u8; 32]` is compiled directly into `BOOTX64.EFI` at build time (never read from `\boot\asl-kernel.elf` or an unauthenticated sidecar file).
- Updating Primary Kernel requires rebuilding `BOOTX64.EFI` with the new SHA-256 digest.
- **Limitation:** Without UEFI Secure Boot signing keys (`PK`/`KEK`/`db`), an attacker with write access to the ESP could replace `BOOTX64.EFI` itself. This implementation provides **pre-execution integrity verification and crash-resilient failover**, not cryptographic Secure Boot root-of-trust.

## 4. Automatic Selection Policy Matrix

| Condition | Selection | Action |
|---|---|---|
| Primary exists, ELF64 valid, SHA-256 matches, no failure flag | **Primary** | Write Primary `limine.conf`, chainload `LIMINE.EFI` |
| Primary missing | **Secondary** | Log `PRIMARY_MISSING`, validate & boot Secondary |
| Primary corrupt (bad ELF64) | **Secondary** | Log `PRIMARY_CORRUPT`, validate & boot Secondary |
| Primary SHA-256 mismatch | **Secondary** | Log `PRIMARY_HASH_MISMATCH`, validate & boot Secondary |
| `FLAG_PRIMARY_FAILED` active | **Secondary** | Log `PRIMARY_FAILURE_FLAG`, validate & boot Secondary |
| `ASL_BOOT_STATE` corrupt | **Secondary** | Log `STATE_CORRUPT`, safe recovery to Secondary |
| Secondary missing or corrupt | **HALT** | Log `SECONDARY_FATAL_ERROR`, `cli; hlt` (no boot loop) |

## 5. Preservation Boundary

- Baseline ISOs, `asl-kernel`, `asl-secondary-kernel`, and canonical `C:\asl` remain **untouched**.
- All Stage-1 Supervisor source, build output, and QEMU/OVMF test images are isolated under:
  `C:\asl-v1.0.7\asl-kernel\asl-kernel\asl-stage1-supervisor\` and `target\stage1_tests\`.
- No Git operations.
