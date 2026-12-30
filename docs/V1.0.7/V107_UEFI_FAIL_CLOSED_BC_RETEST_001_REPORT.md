# V107-UEFI-FAIL-CLOSED-BC-RETEST-001
## Deterministic Retest Report: `TEST B` (Primary Missing) & `TEST C` (Invalid ELF)

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (`feature/v1.0.7-dev`)  
**RAM Configuration:** `-m 256M -smp 2` (OVMF UEFI; exact `4 MB` BIOS baseline unchanged)  
**Source ESP (Unchanged):** `target\v107_esp_hello_module_fix.img` (`998604EF...B8B2`)  
**Final Verdict:** **`PASS — PRIMARY MISSING AND INVALID ELF FALLBACK VERIFIED`**

---

## 1. Results Matrix

| Test | Scenario | Disposable Image / SHA-256 | Drive | Result | Stage-1 Decision | Recovery Prompt |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **TEST B** | Primary Missing (`\boot\asl-kernel.elf` deleted) | `v107_fc_b_missing_retest.img` (`1F861A914141DDBFCAD9B705C860A8DF8CCF35F6BC756D3B4B89EAF6A70C24F6`) | `V:` (`READY=True`, `EXISTS_AFTER=False`) | **PASS** | `PRIMARY=MISSING_OR_INVALID_ELF -> SECONDARY` | **`ASL-SEC-RECOVERY>`** |
| **TEST C** | Primary Corrupt / Invalid ELF (`0xDEADBEEF` magic) | `v107_fc_c_corrupt_retest.img` (`8B80B136129951A07F53648A76475D11427A7A365C111BCDF67F5E8B3C6D4B34`) | `X:` (`READY=True`, `EXISTS_AFTER=True`) | **PASS** | `PRIMARY=MISSING_OR_INVALID_ELF -> SECONDARY` | **`ASL-SEC-RECOVERY>`** |

*(Note: Combined with `TEST A — Primary Hash Mismatch` from `V107_UEFI_FAIL_CLOSED_SECONDARY_RECOVERY_001_REPORT.md`, all three `M036` fail-closed scenarios A, B, and C are verified **PASS** on OVMF `256 MB -smp 2`. `TEST D — R7 SetVariable Failure` remains `NOT TESTED`.)*

## 2. Secondary Recovery Runtime Verification (Both `TEST B` and `TEST C`)

- `[ASL-SEC] SECONDARY KERNEL INDEPENDENT BOOT START`
- `[ASL-SEC] VERSION=1.0.7 DUAL_ROLE=TRUE CORE_SERVICES=TRUE`
- `[ASL-SEC] STACK INITIALIZED (64 KB independent stack)`
- `[ASL-SEC] IDT INITIALIZED (#DE, #GP, #PF handlers active)`
- `[ASL-SEC] PMM INITIALIZED (entries=35, usable_kb=208376, regions=8)`
- `[ASL-SEC] MODE=RECOVERY READY (interactive shell active; no controlled halt)`
- Memory: `Total: 13114908 KB`, `Usable: 208376 KB`, `Reserved: 12906532 KB`, `Allocated: 0 KB`, `Free: 208376 KB`
- Prompt: **`ASL-SEC-RECOVERY>`**

## 3. Preservation Attestation

- Original ESP, `v107_esp_hello_module_fix.img`, `TEST A` image/report, `unified.iso`, original OVMF VARS, all 4 production binaries (`M032`, `M036`, `Secondary`, `LIMINE.EFI`), source, Cargo, and Git state: **UNCHANGED**.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` BIOS baseline preserved.
