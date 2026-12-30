# V107-MISSION-024-EFI-RUNTIME-VARIABLE-PERSISTENCE-T3-REPORT

**Mission ID:** `V107-MISSION-024-EFI-RUNTIME-VARIABLE-PERSISTENCE-T3-REPORT`  
**Project:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Isolated Test ELF:** `target\efi_idmap_024_cargo\x86_64-unknown-none\release\asl-kernel` (**`526,936 bytes`**, SHA-256 `8F080BCF88565BD1486EB86CC0794ECE86786578E8A8137DD2AC18ECBBB3B1CA`)  
**Final Decision:** **`PASS (VERIFIED-ON-VM)`** — `T3` persistence across controlled VM reboot verified with exact payload, size, and attributes!

---

## 1. Live OVMF Serial Evidence (`VERIFIED-ON-VM`)

### Boot 1 — Write (`no T4`) ([efi_idmap_024_boot1.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_024_boot1.log))
```text
[ASL-M024] IDMAP_OK pages=0x0000000000000745
[ASL-M024] BOOT1_WRITE rc=0x0000000000000000 GET rc=0x0000000000000000 val=0xAAAABBBBCCCCDDDD
```

### Boot 2 — Read-Only Persistence Check ([efi_idmap_024_boot2.log](file:///C:/asl-v1.0.7/asl-kernel/asl-kernel/target/efi_idmap_024_boot2.log))
```text
[ASL-M024] IDMAP_OK pages=0x0000000000000745
[ASL-M024] T3_PERSIST rc=0x0000000000000000 val=0xAAAABBBBCCCCDDDD sz=0x0000000000000008 attr=0x0000000000000007
```

---

## 2. Disposable VARS Hash Evidence (`efi_val_024_vars.fd`)

| Stage | SHA-256 |
|---|---|
| Before Boot 1 (fresh copy of `edk2-i386-vars.fd`) | `5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` |
| After Boot 1 (`SetVariable` `0xAAAABBBBCCCCDDDD`) | `E7A755BAE4F7A0F0EF260529063186D5BB6FC03DB4E0EAAB56640F3EE91DFF67` |
| After Boot 2 (read-only `GetVariable`, same file) | `34A63F27CFF20A5EB0C88E722A0269CB89295D1061EEB38EB17D5DB81284C3BE` |
| **Original `edk2-i386-vars.fd` (Before & After)** | **`5D2AC383371B408398ACCEE7EC27C8C09EA5B74A0DE0CEEA6513388B15BE5D1E` (`UNCHANGED`)** |

---

## 3. T1–T4 Combined Closure Summary

| Test | Status | Evidence |
|---|---|---|
| **T1 — Initial Write & Readback** | **PASS (`VERIFIED-ON-VM`)** | Mission 023 (`0x1111222233334444`, `EFI_SUCCESS`) |
| **T2 — Update & Readback** | **PASS (`VERIFIED-ON-VM`)** | Mission 023 (`0xAAAABBBBCCCCDDDD`, `EFI_SUCCESS`) |
| **T3 — Persistence Across Reboot** | **PASS (`VERIFIED-ON-VM`)** | Mission 024 (`val=0xAAAABBBBCCCCDDDD`, `sz=8`, `attr=7`, `EFI_SUCCESS`) |
| **T4 — `attr=0` Deletion Semantics** | **PASS (`VERIFIED-ON-VM`)** | Mission 023 (`EFI_SUCCESS`, deleted `ASL_RT_TEST`) |

---

## 4. Preservation Audit

- Production `asl-kernel-bin\src\main.rs` was **immediately restored** from backup `asl-kernel-bin\src\main.rs.bak.20261230_094545`.
- Original OVMF VARS: **UNMODIFIED** (`5D2AC383...5D1E`).
- Primary baseline ELF, Secondary Kernel, Stage-1 `BOOTX64.efi`, baseline ISOs, and `C:\asl`: **UNMODIFIED**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- Git operations: **NONE**.
