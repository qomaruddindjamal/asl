# ASL Kernel v1.0.6

**ASL Kernel** adalah **Hybrid Modular Microkernel** bare-metal `#![no_std]` berbahasa Rust untuk arsitektur `x86_64-unknown-none` dengan bootloader Limine, mengadopsi prinsip **IMA / ARINC 653** dan **AFDX-style IPC (ARINC 664)** (DO-178C-aligned, ladder DAL-C → DAL-A; *bukan* klaim sertifikasi DAL-A).

> **Urutan Rilis Wajib (`v1.0.3 → v1.0.4 → v1.0.5 → v1.0.6`):**
> - **v1.0.3** — Rilis sebelumnya ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.3)).
> - **v1.0.4** — Rilis resmi sebelumnya ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4)).
> - **v1.0.5** — Resmi dirilis ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.5)).
> - **v1.0.6** — **Versi terbaru dan resmi dirilis** ([GitHub Release](https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.6), tag `v1.0.6` @ `7ac2e92`).

---

## What's New in v1.0.6 (Verified)
- **Multi-Bus Recursive PCIe Bridge & Device Classification (`asl-driver-pci/src/discovery.rs`):** Bounded traversal (`MAX_BUS_DEPTH = 8`), 256-bus cycle guard bitmap, dan klasifikasi deterministik read-only untuk NVMe, AHCI SATA, RAID, USB (`UHCI`/`OHCI`/`EHCI`/`xHCI`), Ethernet, Wi-Fi, Bluetooth, Audio (`AC'97`/`HDA`), Display/GPU, SMBus, dan PCI-to-PCI Bridge (`15/15 PASS`).
- **AHCI SATA Controller Probing (`asl-storage/src/ahci.rs`):** `AhciMmioReader`, `is_ahci_controller`, dan `probe_ports` dengan mock MMIO (`104/104 PASS`).
- **Network Stack Hardening (`asl-net`):** Penguatan TCP, UDP, ICMP, DHCP, DNS + 389 adversarial fuzz input (`0 panic`, `40/40 PASS`).
- **Technical Debt Remediation:** `TCAM-01` priority lookup (`asl-tcam` `2/2 PASS`), `STOR-01` bitmap `SplitVirtqueueState` (`asl-storage`), `STOR-02` NUL path check (`vfs.rs`), `UNDI-01` SPSC atomic ring (`asl-undi-npu` `2/2 PASS`), dan integrasi `IovaLease` (`asl-undi-npu`, `asl-cctv-dma` `5/5 PASS`).
- **MitraOS `ET_EXEC` Limine Module & Syscall Sync (`1..8`):** `LimineModuleRequest` + `validate_et_exec_module` + `inspect_et_exec_pt_load` (`[ASL-MOD]`, `[ASL-ELF64]` verified in QEMU); slot kanonik `SYS_GETPID = 8` (tidak bentrok dengan `SYS_READ = 3`).
- **Memory Optimization (`.bss`):** Deduplikasi `P6_RAMFS` → `RAMDISK_FS` (`-256.0 KiB`) dan feature flag `low-ram-3mb` (total `.bss` `1,018,376 B` / `994.5 KiB`, `-352.0 KiB` dari baseline `1,346.5 KiB`).
- **Three-Component Sync:** `asl-cockpit-shell` `v1.0.6` (`49/49 PASS`, `SubsystemDiagSnapshot`) dan `asl-kernel-core-secondary` (`14/14 PASS`, paritas `asl_fault_notifier` + `.asl_secondary`).

---

## Version-to-Version Comparison (`v1.0.5` vs `v1.0.6`)

| Area | v1.0.5 | v1.0.6 | Improvement |
|---|---|---|---|
| **Kernel Architecture & Core** | Priority 1/2 baseline (`35` tests) | `37/37 PASS`, `inspect_et_exec_pt_load`, dedup `P6_RAMFS` (`-256 KiB` `.bss`) | Lebih ramping & mendukung inspeksi `ET_EXEC` |
| **Scheduler & Interrupts** | `asl-sched` `18/18`, APIC/MSI-X | `18/18 PASS`, `M0..M6` & vec `0x40`/`0x42` verified on QEMU `q35` | Stabil tanpa regresi |
| **Hardware Bus & PCI Inventory** | Single-bus `asl-driver-pci` (`12` tests) | Multi-bus recursive + 16 class hints (`15/15 PASS`, zero-heap) | Klasifikasi USB/Audio/Wi-Fi/BT/GPU/SMBus |
| **Storage & Filesystem** | `asl-storage` `102` tests | `104/104 PASS`, AHCI probing + `SplitVirtqueueState` bitmap + VFS NUL guard | Anti double-free & probing AHCI |
| **Network Stack & Drivers** | `asl-net` `35/35` | `40/40 PASS` + 389 fuzz inputs (`0 panic`) | Hardening parser L2–L7 |
| **ASL Shell (`asl-cockpit-shell`)** | `v1.0.5` (`48/48 PASS`) | **`v1.0.6`** (`49/49 PASS`, `SubsystemDiagSnapshot`) | Sinkronisasi versi & telemetri DMA/NPU/CCTV |
| **Secondary Kernel** | `14/14 PASS` | `14/14 PASS` (`SINKRON`, `.asl_secondary` + `asl_fault_notifier`) | Paritas terverifikasi |
| **Ring 3 / Userspace Readiness** | Inline payload only | `LimineModuleRequest` + `ET_EXEC` validation + syscall `1..8` sync | Siap untuk `iretq` live di `v1.0.7` |
| **Multi-Architecture Readiness** | `x86_64` primary | `x86_64` verified; `AArch64` & `RV64GC` dipisahkan ke `v1.0.7+` | Scope rilis jujur & terpisah |
| **Testing & Regression** | `105/105` recorded | **`381 passed, 0 failed, 0 ignored`** (31 lib suites / 32 Cargo members) | Full workspace terverifikasi |
| **Boot / Runtime Verification** | QEMU SLIRP | QEMU `q35` `-m 4M` PASS (`4,383 B` serial, `0` crash) | Lantai RAM terukur jujur (`3M` gagal) |

---

## Hardware & Architecture Support
- **Implemented & Tested on Host (`VERIFIED-ON-HOST`):** 32 Cargo members, `381/381 PASS`.
- **Tested on QEMU (`VERIFIED-ON-VM`):** `x86_64-unknown-none` on QEMU `q35` (`10.2.50`, `-vga std`, `-m 4M` & `-m 256M`): `M0..M6`, APIC/MSI-X, GOP `1024x768x32`, RAMFS, ACPI MADT/MCFG, Limine module `ET_EXEC`, `ASL-KERNEL />_`.
- **Verified on Physical Hardware (`VERIFIED-ON-HARDWARE`):** **`0 devices`**.
- **Planned / Not Yet Implemented:** Live `iretq` execution of external `/apps/hello-userspace` (`v1.0.7`), physical NICs (`e1000`/`igb`/`r8169`/Broadcom), AHCI DMA R/W, USB host/HID/MSC, GPU/DRM, Audio HDA/AC'97, Wi-Fi/BT, `AArch64` QEMU `virt`, `RV64GC`.

---

## Verification & Build Instructions

```powershell
# Host regression suite (31 lib suites / 32 Cargo members)
cargo test --workspace --lib

# Bare-metal x86_64 check & release build (ensure RUSTFLAGS is unset)
cargo check --workspace --target x86_64-unknown-none
cargo build --package asl-kernel-bin --target x86_64-unknown-none --release

# QEMU q35 visible boot test (minimum verified RAM: 4M)
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -vga std -m 4M -boot order=d -cdrom "C:\asl-v1.0.6\asl-kernel\target\asl-core-kernel.iso" -no-reboot
```

## Known Limitations
- **Physical Hardware:** `VERIFIED-ON-HARDWARE = 0 devices`.
- **Memory Floor:** `-m 3M` (`3072K`) fails with `0 B` serial; actual minimum verified RAM is **`4M` (`4096K`, `4,383 B` serial)**.
- **Ring 3 Live Jump:** `/apps/hello-userspace` is validated via `LimineModuleRequest`; live `iretq` transition at `0x400000` is deferred to `v1.0.7`.
- **Network:** No IPv4 fragmentation/reassembly or full RFC 9293 TCP congestion/window scaling.

## Release Assets (Planned — Pending Publication Approval)
Binary assets and verification screenshots (`asl-core-kernel.iso`, `asl-kernel` ELF, `SHA256SUMS.txt`, `RELEASE_NOTES_V1.0.6.md`, `ASL_V1.0.6_BOOT_SUCCESS.png`, `ASL_V1.0.6_SHELL_RUNTIME.png`, `ASL_V1.0.6_SERIAL_VERIFICATION.png`) will be published under the GitHub Release **Assets** section after explicit approval.

