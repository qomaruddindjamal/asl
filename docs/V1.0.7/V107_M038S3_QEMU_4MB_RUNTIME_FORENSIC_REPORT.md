# V107_M038S3_QEMU_4MB_RUNTIME_FORENSIC_REPORT

**Mission ID:** `V107-M038-S3`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mode:** **STRICT READ-ONLY FORENSIC AUDIT** (live QEMU session left running untouched)

---

## 1. Actual Live QEMU Process Identity (`CONFIRMED`)

- **QEMU PID:** `2508`
- **Parent PowerShell PID:** `4936`
- **Windows Session ID:** `1`
- **Start Time:** `12/30/2026 11:05:46 AM`
- **Actual Command Line:**
  ```powershell
  "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 256M -smp 2 -vga std
    -drive if=pflash,format=raw,readonly=on,file=C:\asl-v1.0.7\asl-kernel\asl-kernel\target\stage1_ovmf_tests\ovmf_code.fd
    -drive if=pflash,format=raw,file=C:\asl-v1.0.7\asl-kernel\asl-kernel\target\efi_val_038_manual_vars.fd
    -drive file=fat:rw:C:\asl-v1.0.7\asl-kernel\asl-kernel\target\stage1_m038_esp,format=raw
    -serial mon:stdio
  ```
- **Actual Configured RAM:** **`-m 256M`** (NOT `-m 4M`)

---

## 2. Reconciliation With Mission 038-S2 (`INCONSISTENT` Resolved)

- **M038-S2 (`-m 4M`, PID `12856`):** Failed inside OVMF (`0 bytes` on COM1; `edk2-x86_64-code.fd` cannot initialize DXE/BDS inside `4 MB`).
- **Live Session (`-m 256M`, PID `2508`):** User-launched command from our previous message using `-m 256M` and `efi_val_038_manual_vars.fd`. They are **two different sessions**.

---

## 3. PMM RAM Accounting Analysis (`CONFIRMED`)

- In [asl-secondary-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-secondary-bin/src/main.rs#L391-L408), `total_kb` sums `length / 1024` across **all** Limine memory map entries (including huge reserved/MMIO/PCIe ECAM regions).
- Therefore `Total` (`~13,114,908 KB`) represents **total address-space extent**, while `Usable` (`~208,380 KB` ≈ `203 MB`) accurately reflects the **`256 MB`** QEMU RAM allocation after firmware/bootloader reservations.

---

## 4. Replacement Mode (`replace`) Analysis (`CONFIRMED`)

- In [asl-secondary-bin/src/main.rs](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/asl-secondary-bin/src/main.rs#L587-L590), `replace` performs only:
  ```rust
  "replace" => {
      *mode = SecMode::Replacement;
      serial_write_str("[ASL-SEC] SWITCHED MODE=REPLACEMENT\n");
  }
  ```
- Purely an **in-memory enum state switch**. Zero disk, EFI variable, boot-config, or destructive operations.

---

## 5. Preservation Lock

- Live QEMU session PID `2508`: **left running untouched**.
- Zero source changes, zero rebuilds, zero Git operations, `C:\asl` untouched, `C:\mitranet` not accessed.
