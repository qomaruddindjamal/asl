# V107_M038S2_QEMU_4MB_REPORT

**Mission ID:** `V107-M038-S2`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**QEMU Version:** `QEMU emulator version 10.2.50 (v10.2.0-14086-g840320663e)`  
**Configured RAM:** **Exact `4 MB` (`-m 4M`)** (not increased)

---

## 1. Command Line & Process Info

```powershell
qemu-system-x86_64.exe -machine q35 -m 4M -smp 2 -vga std `
  -drive "if=pflash,format=raw,readonly=on,file=...\ovmf_code.fd" `
  -drive "if=pflash,format=raw,file=...\efi_val_038s2_4m_vars.fd" `
  -drive "file=fat:rw:...\stage1_m038_esp,format=raw" `
  -chardev "stdio,id=char0,logfile=...\m038s2_4m_serial.log,signal=off,mux=on" `
  -serial chardev:char0 -mon chardev=char0
```

- **PowerShell PID:** `2508` (Session `1`, interactive `-NoExit`)
- **QEMU PID:** `12856` (Session `1`, **`RUNNING`**)
- **Serial Log File:** [m038s2_4m_serial.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/m038s2_4m_serial.log) (**`0 bytes`**)

---

## 2. Stage Results (`-m 4M` with OVMF)

| Stage | Status | Notes |
|---|---|---|
| **Firmware initialization (OVMF)** | **FAIL (`FIRMWARE_FAILURE — STAGE1_NOT_REACHED`)** | `0 bytes` on COM1 after 5s; `edk2-x86_64-code.fd` cannot initialize DXE/BDS inside 4 MB RAM |
| **Stage-1** | **NOT REACHED** | Firmware did not hand off |
| **Primary** | **NOT REACHED** | — |
| **Panic-to-reset** | **NOT REACHED** | — |
| **Secondary Recovery** | **NOT REACHED** | — |
| **PMM total / usable / reserved** | **NOT REACHED** | — |

---

## 3. Hashes & Preservation Lock

- **Original `edk2-i386-vars.fd`:** **`5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E`** (before & after — **UNCHANGED**).
- **Disposable `efi_val_038s2_4m_vars.fd` (before):** `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` (currently locked open by live QEMU PID `12856`).
- **Source / Stage-1 / Primary / Secondary / ISO / `C:\asl`:** **UNMODIFIED**.
- **Forbidden `C:\mitranet`:** **NOT ACCESSED**.
- **Git operations:** **NONE**.
