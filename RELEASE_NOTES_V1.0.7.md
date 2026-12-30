# ASL Kernel v1.0.7 — Release Notes

## 1. Release Identity and Status
- **Project:** ASL Kernel (`x86_64-unknown-none`, Rust `#![no_std]`, **Microkernel**)
- **Version:** `v1.0.7`
- **Branch:** `feature/v1.0.7-dev`
- **Status:** Release Candidate — **Pending separate publication authorization** (no Git tag, commit, or GitHub Release created).

## 2. Overview
ASL Kernel v1.0.7 closes the v1.0.6 backlog by delivering live Ring 3 (`CPL3`) execution, AHCI DMA read/write, VirtIO-Net runtime stability, the Cockpit Shell prompt fix, a standalone Dual-Role Secondary Kernel with live exception handlers, a UEFI Stage-1 Boot Supervisor, and EFI Runtime Services identity mapping.

## 3. Major Changes
- Live Ring 3 `ELF64 ET_EXEC` execution and syscall contract at exact `4 MB` BIOS/Limine RAM.
- Supervisor page isolation with CPL3 `#PF` Controlled Halt (`cli; hlt`).
- Standalone Secondary Kernel (`asl-secondary-bin`) supporting Recovery and Replacement roles plus live `#DE`, `#GP`, and `#PF + CR2` exception handlers.
- Stage-1 Boot Supervisor (`BOOTX64.efi`, `M036`) with SHA-256 verification and persistent `ASL_BOOT_STATE` recovery lifecycle.
- EFI Runtime Services physical identity mapping (`0x745` pages) before AP startup.
- AHCI DMA read/write on QEMU `q35`.
- VirtIO-Net TX queue fix, device ownership fix, and ARP/ICMP/IPv4/TCP stability.
- Cockpit Shell double-underscore prompt fix (`ASL-KERNEL>_`).

## 4. Kernel and Boot Architecture
- Architecture: **Microkernel** (Rust `#![no_std]`, `x86_64-unknown-none`, Limine bootloader).
- BIOS/Limine boot verified at exact `4 MB` RAM for Primary Kernel and Secondary Recovery Mode.
- UEFI/OVMF boot verified at `256 MB` RAM (`-smp 2`) via Stage-1 `M036` handing off to Limine.

## 5. Ring 3 and Userspace
- Verified at exact `4 MB` BIOS/Limine RAM: `ELF64 ET_EXEC` loading, `PT_LOAD` validation, `USER/RX` code, `USER/RW/NX` stack, GS isolation, `SYS_EXIT`, `SYS_WRITE`, `SYS_YIELD` (`4 == 0`), `SYS_GETPID` (`8 == 1`), reserved syscall rejection (`3, 5, 6, 7 == -3`), and supervisor `#PF` capture (`0xFFFFFFFF80100000`, `VECTOR=0x0E`, `ERROR=0x05`).
- Automatic CPL3 fault recovery is **deferred**; Controlled Halt (`cli; hlt`) is the accepted v1.0.7 behavior.
- Legacy `m3_3_user_fault_handler()` (`ctx.rip += 7`) is **UNSAFE — DO NOT USE**.

## 6. Secondary Kernel and Recovery Mode
- Standalone ELF (`41,528 bytes`).
- Recovery Mode (`ASL-SEC-RECOVERY>`) verified at exact `4 MB` BIOS/Limine (`2,460 KB` usable) and `256 MB` OVMF.
- Live exception handlers (`#DE`, `#GP`, `#PF + CR2`) verified on QEMU.

## 7. Stage-1 and EFI Runtime
- Stage-1 `M036` (`9,728 bytes`) verifies `EXPECTED_PRIMARY_SHA256` against production `M032` ELF.
- Persistent recovery lifecycle verified across `S1–S5, S7, S9, R1–R11` on OVMF `256 MB`.
- EFI Runtime Services `0x745`-page identity map, `IA32_PAT = 0x0000010500070406`, `T1–T4`, `ResetSystem(EfiResetCold)`, and bounds checks verified in isolated harness (`M023–M034`).
- Full panic-to-Secondary E2E verified using **diagnostic-only** `M038` artifacts at `256 MB` OVMF (distinct from production `M032`/`M036`).

## 8. Storage and Networking
- **AHCI:** DMA read/write verified on QEMU `q35` (`V107-STOR-AHCI-001-PHASE-F/G`).
- **Networking:** VirtIO-Net, ARP, ICMP, IPv4, TCP runtime stability verified (`V107-NET-RUNTIME-STABILITY-VALIDATION-001-REPORT.md`). All **5/5** restored `asl-net` integration test targets passed (**52/52**, `0 failed, 0 ignored, 0 filtered`; 1 pre-existing warning `unused_assignments` at `asl-net/src/dns.rs:98`): `protocol_peer_integration` (`8/8`), `tcp_deterministic_reliability` (`16/16`), `virtio_ring_invariants` (`15/15`), `virtio_ring_lifecycle` (`7/7`), `virtio_tx_queue_safety` (`6/6`).

## 9. Memory and Runtime Verification
- Exact `4 MB` (`-machine q35 -m 4M`) BIOS/Limine baseline preserved for Primary, Secondary Recovery, and Ring 3 tests.
- UEFI/OVMF evidence is strictly separated at `256 MB`; UEFI `4 MB` did not reach confirmed Stage-1 execution (COM1 0 bytes; cause unproven).

## 10. Verification Matrix
| Subsystem | Environment | Result |
| :--- | :--- | :--- |
| Primary & Cockpit Shell | BIOS/Limine `4 MB` | **PASS** |
| Secondary Recovery Mode | BIOS/Limine `4 MB` | **PASS** |
| Ring 3 / Syscalls / Supervisor `#PF` | BIOS/Limine `4 MB` | **PASS** |
| Stage-1 `M036` + Primary `M032` + AP | UEFI/OVMF `256 MB` `-smp 2` | **PASS** |
| Diagnostic Panic → Secondary (`M038`) | UEFI/OVMF `256 MB` `-smp 2` | **PASS (Diagnostic only)** |
| AHCI DMA R/W & VirtIO-Net | QEMU `q35` | **PASS** |
| Normal Secondary (non-Recovery) | BIOS/Limine `4 MB` | **NOT TESTED** |
| UEFI/OVMF full boot | UEFI/OVMF `4 MB` | **PARTIAL (0 B COM1)** |

## 11. Known Limitations
- CPL3 `#PF` Controlled Halt (`cli; hlt`); automatic fault recovery deferred.
- `m3_3_user_fault_handler()` (`ctx.rip += 7`) is UNSAFE — DO NOT USE.
- UEFI/OVMF `4 MB` root cause unproven.
- Normal Secondary non-Recovery BIOS `4 MB` not separately tested.
- Production `M032` ELF has no external runtime panic trigger.
- Clean-room bit-for-bit reproducible rebuild not demonstrated.
- Physical hardware verified devices: `0`.
- Release ISO identity (`asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso`) not yet approved as the final production release ISO.
- GitHub remote state unverified; existing `origin` points to canonical READ-ONLY `C:\asl` (never push to `origin`).
- Recovery Mode is a role of the Dual-Role Secondary Kernel (`asl-secondary-bin`), not a separate third kernel/ISO; historical `V107_RECOVERY_MODE_USER_VERIFICATION_001_REPORT.md` (`BLOCKED`) is preserved unchanged.
- User-verified BIOS/Limine `4 MB` evidence: Primary screenshot `docs/v1.0.7/evidence/ASL_V107_PRIMARY_4M_QEMU_SCREENDUMP.png` (`250A0DFC...18D5`); Secondary Recovery COM1 serial log `asl-kernel/target/v107_sec_recovery_user_verify_4m.log` (`FA5F9E70...5B9E`, VGA black screen expected).

## 12. Artifact Inventory
Final distribution artifacts listed in `SHA256SUMS.txt`:
- **Primary Distribution (BIOS `4 MB` & direct UEFI `256 MB`):** `target/asl-core-kernel-v1.0.7-unified.iso` (`4,976,640 B` / `4.75 MiB`, `C5F4B135...265F`)
- **Optional Distribution (`M036` Stage-1 + fail-closed A/B/C):** `target/v107_esp_hello_module_fix.img` (`67,055,616 B` / `63.95 MiB`, `998604EF...B8B2`)
- **Production Binaries:** `target/efi_m032_cargo/x86_64-unknown-none/release/asl-kernel` (`527,184 B`), `target/stage1_m036_cargo/x86_64-unknown-uefi/release/BOOTX64.efi` (`9,728 B`), `asl-kernel/asl-secondary-bin/target/x86_64-unknown-none/release/asl-secondary-kernel` (`41,528 B`), `asl-kernel/target/iso_root/EFI/BOOT/BOOTX64.EFI` (`LIMINE.EFI`, `385,024 B`).

*(Fail-Closed `TEST A/B/C`: **PASS** on optional ESP at `256 MB` OVMF; `TEST D` (`R7 SetVariable`): **NOT TESTED**. `M038` diagnostic `BOOTX64.efi` and original OVMF VARS are excluded from production release assets.)*

## 13. License
See root `LICENSE` (`35,823 bytes`).

## 14. Publication Status
**NOT PUBLISHED.** Pending separate explicit user authorization for any Git commit, tag, release, or upload.
