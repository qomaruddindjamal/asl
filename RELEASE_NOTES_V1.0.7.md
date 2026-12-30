# ASL Kernel v1.0.7 — Release Notes

## 1. Release Identity and Status
- **Project:** ASL Kernel (`x86_64-unknown-none`, Rust `#![no_std]`, **Microkernel**)
- **Version:** `v1.0.7`
- **Release Status:** **`PUBLISHED — OFFICIAL GITHUB RELEASE`**
- **Git Tag:** `v1.0.7` (annotated tag object `30f4ca0f0da29e68d7f41e41dacff9c17f727bad`)
- **Branch:** `main` (development branch: `feature/v1.0.7-dev`)
- **Pull Request:** [`#26`](https://github.com/qomaruddindjamal/asl/pull/26) — **MERGED**
- **Merge Commit:** `0d6dd5732f73be89dc42c5c8b8fbad043509d518`
- **GitHub Release:** [ASL Kernel v1.0.7](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.7)

## 2. Overview
ASL Kernel v1.0.7 closes the v1.0.6 development backlog with live Ring 3 (`CPL3`) execution, AHCI DMA read/write, VirtIO-Net runtime stability, the Cockpit Shell prompt fix, a standalone Dual-Role Secondary Kernel, a UEFI Stage-1 Boot Supervisor, and EFI Runtime Services identity mapping.

The release preserves the BIOS/Limine `4 MB` baseline (`-machine q35 -m 4M`) for verified Primary Kernel, Secondary Recovery, Secondary Replacement, Ring 3, and AHCI DMA validation. UEFI/OVMF `256 MB` boot and runtime validation is documented separately. UEFI/OVMF `4 MB` has been tested and remains **`TESTED — BLOCKED / NOT PROVEN`**.

## 3. Major Changes
- Live Ring 3 `ELF64 ET_EXEC` execution and syscall contract at exact `4 MB` BIOS/Limine RAM.
- Supervisor page isolation with CPL3 `#PF` detection and Controlled Halt (`cli; hlt`).
- Standalone Secondary Kernel (`asl-secondary-bin`) supporting Recovery and Replacement roles plus live `#DE`, `#GP`, and `#PF + CR2` exception handlers.
- Stage-1 Boot Supervisor (`BOOTX64.efi`, `M036`) with SHA-256 verification and persistent `ASL_BOOT_STATE` recovery lifecycle.
- EFI Runtime Services physical identity mapping (`0x745` pages).
- AHCI DMA read/write on QEMU `q35` at the BIOS/Limine `4 MB` baseline.
- VirtIO-Net TX queue fix, device ownership fix, and ARP/ICMP/IPv4/TCP stability.
- Cockpit Shell double-underscore prompt fix (`ASL-KERNEL>_`).

## 4. Kernel and Boot Architecture
- **Architecture:** **Microkernel** (Rust `#![no_std]`, `x86_64-unknown-none`, Limine bootloader).
- **BIOS/Limine Primary Kernel (`4 MB`):** **`PASS — USER VERIFIED`**.
- **BIOS/Limine Secondary Recovery (`4 MB`):** **`PASS — USER VERIFIED`**.
- **BIOS/Limine Secondary Replacement (`4 MB`):** **`PASS — USER VERIFIED`**.
- **UEFI/OVMF (`256 MB`, `-smp 2`):** **`PASS`** via Stage-1 `M036` handing off to Limine.
- **UEFI/OVMF (`4 MB`):** **`TESTED — BLOCKED / NOT PROVEN`** (`M038-S2`: `FIRMWARE_FAILURE — STAGE1_NOT_REACHED`; COM1 output `0 bytes`; Stage-1 execution not confirmed; root cause unproven).

## 5. Ring 3 and Userspace
Verified at exact `4 MB` BIOS/Limine RAM:
- `ELF64 ET_EXEC` loading and `PT_LOAD` validation.
- `USER/RX` code and `USER/RW/NX` stack.
- Per-process `GS` isolation.
- `SYS_EXIT`, `SYS_WRITE`, `SYS_YIELD` (`4 == 0`), `SYS_GETPID` (`8 == 1`).
- Reserved syscall rejection (`3, 5, 6, 7 == -3`).
- Supervisor page violation detection via CPL3 `#PF` (`CR2=0xFFFFFFFF80100000`, `VECTOR=0x0E`, `ERROR=0x05`).

Status distinctions:
- **Ring 3 execution and syscall tests:** **`PASS`**.
- **Supervisor isolation / CPL3 `#PF`:** **`PARTIAL — CONTROLLED HALT`** (`cli; hlt`).
- **Automatic CPL3 fault recovery:** **`DEFERRED`**.
- Legacy `m3_3_user_fault_handler()` (`ctx.rip += 7`) is **`UNSAFE — DO NOT USE`**.

## 6. Secondary Kernel and Recovery Mode
- **Standalone Secondary Kernel ELF (`asl-secondary-bin`):** `41,528 bytes`.
- **Secondary Recovery Mode (`ASL-SEC-RECOVERY>`):** **`PASS — USER VERIFIED`** at exact `4 MB` BIOS/Limine (`2,460 KB` usable standalone / `2,412 KB` usable unified ISO; `48 KB` difference attributed to additional Limine/bootloader reservation, not a PMM defect).
- **Secondary Replacement Mode (`ASL-SEC-REPLACE>`):** **`PASS — USER VERIFIED`** at exact `4 MB` BIOS/Limine.
- Secondary Recovery Mode also verified on OVMF `256 MB`.
- Live exception handlers (`#DE`, `#GP`, `#PF + CR2`) verified on QEMU.
- Recovery Mode is a role of the Dual-Role Secondary Kernel, not a separate third kernel or ISO.

## 7. Stage-1 and EFI Runtime
- Stage-1 `M036` (`9,728 bytes`) verifies `EXPECTED_PRIMARY_SHA256` against the production `M032` ELF.
- Persistent recovery lifecycle: **`PASS`** for documented `S1–S5, S7, S9, R1–R11` tests on OVMF `256 MB`.
- EFI Runtime Services physical identity mapping: `0x745` pages (`VA == PA`, supervisor-only mapping), `IA32_PAT = 0x0000010500070406`.
- **`M021`:** **`PARTIAL / BLOCKED`** (stopped before `T1–T4` completed).
- **`M032` host build and source bounds validation:** **`PASS`** (`527,184 bytes`).
- **`M032` live end-to-end crash-to-Secondary:** **`NOT TESTED`**.
- **`M038-S2` (UEFI/OVMF `4 MB`):** **`FAIL — FIRMWARE_FAILURE / STAGE1_NOT_REACHED`** (COM1 output `0 bytes`).
- **`M038-S3` (UEFI/OVMF `256 MB`):** **`CONFIRMED`** diagnostic Replacement-mode selection in a separate session; must not be presented as proof of UEFI `4 MB` boot or production E2E recovery.

## 8. Storage and Networking
- **AHCI DMA Read/Write:** **`PASS — VERIFIED ON VM, QEMU q35, -m 4M`**, with byte-for-byte verification (`LBA0_SIG=ASL-AHCI-READ-OK`, `BYTE_FOR_BYTE_512=PASS`, `HOST_LBA1_MISMATCHES=0`). Physical hardware is **not** validated (`0 devices`).
- **Networking:** VirtIO-Net, ARP, ICMP, IPv4, and TCP runtime stability verified. All **5/5** restored `asl-net` integration test targets passed (**52/52**, `0 failed, 0 ignored, 0 filtered`):
  - `protocol_peer_integration`: `8/8`
  - `tcp_deterministic_reliability`: `16/16`
  - `virtio_ring_invariants`: `15/15`
  - `virtio_ring_lifecycle`: `7/7`
  - `virtio_tx_queue_safety`: `6/6`
- One compiler warning remains: `unused_assignments` at `asl-net/src/dns.rs:98`.

## 9. Memory and Runtime Verification
- **BIOS/Limine baseline:** exact `4 MB` (`-machine q35 -m 4M`).
- Primary Kernel, Secondary Recovery, Secondary Replacement, Ring 3, and AHCI DMA validation preserve the `4 MB` baseline.
- **Secondary Recovery usable memory:** Standalone `2,460 KB`; Unified ISO `2,412 KB` (`48 KB` difference attributed to additional Limine/bootloader reservation, not a PMM defect).
- **E820/PMM audit:** **`PASS`**. Configured RAM, firmware memory map, usable, reserved, allocated, and free memory remain distinguished; boot success alone does not claim minimum RAM proven beyond the actual evidence.
- **UEFI/OVMF `256 MB`:** **`PASS`**.
- **UEFI/OVMF `4 MB`:** **`TESTED — BLOCKED / NOT PROVEN`** (COM1 output `0 bytes`; Stage-1 execution not confirmed; root cause unproven).

## 10. Verification Matrix
| Subsystem | Environment | Result |
| :--- | :--- | :--- |
| Primary Kernel & Cockpit Shell | BIOS/Limine `4 MB` | **PASS — USER VERIFIED** |
| Secondary Recovery Mode | BIOS/Limine `4 MB` | **PASS — USER VERIFIED** |
| Secondary Replacement Mode | BIOS/Limine `4 MB` | **PASS — USER VERIFIED** |
| Ring 3 execution & syscall tests | BIOS/Limine `4 MB` | **PASS** |
| Supervisor isolation / CPL3 `#PF` | BIOS/Limine `4 MB` | **PARTIAL — CONTROLLED HALT** |
| Stage-1 `M036` + Primary `M032` + AP | UEFI/OVMF `256 MB`, `-smp 2` | **PASS** |
| `M036` Fail-Closed Tests `A/B/C` | UEFI/OVMF `256 MB` | **PASS** |
| `M036` Test `D` — `R7 SetVariable` Failure | UEFI/OVMF | **NOT TESTED** |
| `M021` EFI Runtime Identity Mapping (`T1–T4`) | UEFI/OVMF `256 MB` | **PARTIAL / BLOCKED** |
| `M032` host build & source bounds validation | Host validation | **PASS** |
| `M032` live E2E crash-to-Secondary | UEFI/OVMF | **NOT TESTED** |
| `M038-S3` diagnostic Replacement-mode session | UEFI/OVMF `256 MB` | **CONFIRMED** |
| `M038-S2` UEFI `4 MB` | UEFI/OVMF `4 MB` | **FAIL — STAGE1_NOT_REACHED** |
| Aggregate UEFI `4 MB` capability | UEFI/OVMF `4 MB` | **TESTED — BLOCKED / NOT PROVEN** |
| AHCI DMA Read/Write | QEMU `q35`, `-m 4M` | **PASS — VERIFIED ON VM** |
| VirtIO-Net integration regression | Test suite | **PASS — 52/52** |
| Clean-room reproducible rebuild | Cross-host | **NOT VERIFIED** |
| Physical hardware validation | Physical devices | **NOT TESTED — 0 DEVICES** |

## 11. Known Limitations
- CPL3 supervisor violation ends in Controlled Halt (`cli; hlt`); automatic fault recovery is **`DEFERRED`**.
- `m3_3_user_fault_handler()` (`ctx.rip += 7`) is **`UNSAFE — DO NOT USE`**.
- UEFI/OVMF `4 MB` remains **`TESTED — BLOCKED / NOT PROVEN`** (`M038-S2`: `FIRMWARE_FAILURE — STAGE1_NOT_REACHED`; COM1 `0 bytes`; root cause unproven).
- `M036` Test `D` (`R7 SetVariable` Failure) is **`NOT TESTED`**.
- `M032` production ELF has no external runtime panic trigger; live `M032` E2E crash-to-Secondary remains **`NOT TESTED`**.
- Clean-room bit-for-bit reproducible rebuild is **`NOT VERIFIED`**.
- Physical hardware validation: **`0 devices`** tested.
- Normal Secondary non-Recovery BIOS `4 MB` path was not separately tested.
- Historical `V107_RECOVERY_MODE_USER_VERIFICATION_001_REPORT.md` (`BLOCKED`) remains preserved unchanged.
- `M038` diagnostic evidence must not be represented as production `M032`/`M036` E2E validation.
- In historical local read-only audits, live GitHub remote state was noted as `UNVERIFIED` without `git fetch` (distinct from the published release record in Section 1).

## 12. Artifact Inventory

### A. Official Downloadable GitHub Release Assets (3 Assets)
The official GitHub Release contains **exactly three** downloadable assets:

1. **`asl-core-kernel-v1.0.7-unified.iso`** (Primary Distribution)
   - Size: `4,976,640 bytes` (`4.75 MiB`)
   - SHA-256: `C5F4B1356ED71B851C970157BF2F0FBA583B60F01585C40782757828D625265F`
2. **`v107_esp_hello_module_fix.img`** (Optional Distribution — `M036` Stage-1 + fail-closed `A/B/C` on OVMF `256 MB`)
   - Size: `67,055,616 bytes` (`63.95 MiB`)
   - SHA-256: `998604EF44BF4D89615A894EF94CF85825A5B8FEE16FA11D11FD3432ACBEB8B2`
3. **`SHA256SUMS.txt`** (Checksum Manifest)
   - Size: `740 bytes`
   - Contains **six** checksum entries; this does **not** represent six downloadable GitHub Release assets.

### B. Internal Build Artifacts (Not Downloadable Release Assets)
- Production `M032` Primary ELF (`target/efi_m032_cargo/x86_64-unknown-none/release/asl-kernel`): `527,184 bytes`
- Stage-1 `M036` (`target/stage1_m036_cargo/x86_64-unknown-uefi/release/BOOTX64.efi`): `9,728 bytes`
- Standalone Secondary Kernel ELF (`asl-kernel/asl-secondary-bin/target/x86_64-unknown-none/release/asl-secondary-kernel`): `41,528 bytes`
- Limine EFI binary (`asl-kernel/target/iso_root/EFI/BOOT/BOOTX64.EFI`): `385,024 bytes`

*(Fail-Closed `TEST A/B/C`: **PASS** on optional ESP at OVMF `256 MB`; `TEST D` (`R7 SetVariable`): **NOT TESTED**. Diagnostic `M038` artifacts and original OVMF VARS are excluded from production release assets.)*

## 13. License
See root `LICENSE` (`35,823 bytes`).

## 14. Publication Status
**`PUBLISHED — OFFICIAL GITHUB RELEASE`.**
- Git tag `v1.0.7` (`30f4ca0f0da29e68d7f41e41dacff9c17f727bad`) is published.
- PR [`#26`](https://github.com/qomaruddindjamal/asl/pull/26) is merged (`0d6dd5732f73be89dc42c5c8b8fbad043509d518`).
- Official release: [https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.7](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.7)
- Any future Git commit, tag, release modification, or asset upload requires separate explicit user authorization.
