# MASTER ROADMAP — ASL KERNEL V1.0.3 (FINAL)
**Mission ID:** `ASL-V103-ANALYSIS-002`  
**Workspace:** `C:\asl`

---

## Track A: Critical Foundation
- **Task A1:** Split `asl-kernel-core/src/lib.rs` (5,126 LoC) into cohesive modules (`serial`, `trap`, `syscall`, `init`, `drivers`).  
  - *Priority:* P0 | *Milestone:* M-A1 | *Status:* IN PROGRESS | *Root Cause:* Monolithic single-file growth | *Complexity:* Medium | *Dependency:* None  
  - *Testing & DoD:* `cargo test --workspace --lib` passes; `lib.rs` < 500 LoC.
- **Task A2:** Add unit tests to all 13 crates currently at 0 tests (`asl-nano`, `asl-mpu`, `asl-tcam`, `asl-undi-npu`, etc.) or archive unintegrated stubs.  
  - *Priority:* P0 | *Milestone:* M-A1 | *Status:* NOT STARTED | *Root Cause:* Skeleton crates added without tests | *Complexity:* Medium | *Dependency:* None  
  - *Testing & DoD:* Every active crate has >= 3 passing unit tests.

## Track B: Kernel Core Completion
- **Task B1:** Implement ELF64 userspace binary loader & Ring 3 (`iretq`/`sysret`) execution loop.  
  - *Priority:* P0 | *Milestone:* M-B1 | *Status:* NOT STARTED | *Root Cause:* Kernel runs all logic in Ring 0 | *Complexity:* High | *Dependency:* A1  
  - *Testing & DoD:* Load and execute a minimal `#![no_std]` Ring 3 ELF binary in QEMU.
- **Task B2:** Implement SMP multi-core startup (APIC SIPI) and per-CPU runqueues in `asl-sched`.  
  - *Priority:* P1 | *Milestone:* M-B2 | *Status:* NOT STARTED | *Root Cause:* Single-core scheduler only | *Complexity:* High | *Dependency:* A1  
  - *Testing & DoD:* QEMU `-smp 2` boots both cores and schedules tasks without deadlock.

## Track C: Shell & System Services
- **Task C1:** Decouple `asl-cockpit-shell` (3,827 LoC) into a userspace service communicating via syscall/IPC.  
  - *Priority:* P1 | *Milestone:* M-C1 | *Status:* IN PROGRESS | *Root Cause:* Shell compiled into kernel binary | *Complexity:* Medium | *Dependency:* B1  
  - *Testing & DoD:* Shell executes `help`, `lspci`, `lsblk`, `meminfo` from Ring 3.

## Track D: Driver Ecosystem
- **Task D1:** Implement NVMe PCIe block driver and VirtIO-blk/net drivers.  
  - *Priority:* P0 | *Milestone:* M-D1 | *Status:* NOT STARTED | *Root Cause:* Only ATA/AHCI/PS2/PCI exist | *Complexity:* High | *Dependency:* A1  
  - *Testing & DoD:* QEMU `-device nvme` and `-device virtio-blk-pci` read/write 4KB sectors.

## Track E: Storage & Filesystem
- **Task E1:** Implement GPT/MBR partition writer and `mkfs.fat32` / `mkfs.ext4` formatters in `asl-storage`.  
  - *Priority:* P0 | *Milestone:* M-E1 | *Status:* IN PROGRESS | *Root Cause:* Partitioning/FS tested on `RamDisk` only | *Complexity:* High | *Dependency:* D1  
  - *Testing & DoD:* Format a QEMU disk image, write `/boot/asl-kernel.elf`, and remount cleanly.

## Track F: Network Subsystem
- **Task F1:** Implement VirtIO-net / e1000 NIC driver and minimal ARP/IPv4/UDP/TCP stack.  
  - *Priority:* P2 | *Milestone:* M-F1 | *Status:* NOT STARTED | *Root Cause:* Network crates are 68–269 LoC skeletons | *Complexity:* High | *Dependency:* B1, D1  
  - *Testing & DoD:* QEMU user-net ICMP ping / UDP echo passes.

## Track G: Security & Reliability
- **Task G1:** Audit all 334 `unsafe` blocks, enforce VT-d IOMMU on DMA, and add `cargo audit` to CI.  
  - *Priority:* P0 | *Milestone:* M-G1 | *Status:* IN PROGRESS | *Root Cause:* Unaudited `unsafe` and missing CI security gate | *Complexity:* Medium | *Dependency:* A1  
  - *Testing & DoD:* 100% `unsafe` blocks have `// SAFETY:` comments; `cargo audit` passes.

## Track H: Installer & Disk Deployment
- **Task H1:** Build bootable disk installer (discover disk -> GPT partition -> `mkfs.fat32` ESP -> copy `BOOTX64.EFI` & `asl-kernel.elf`).  
  - *Priority:* P1 | *Milestone:* M-H1 | *Status:* BLOCKED | *Root Cause:* Blocked by D1 and E1 | *Complexity:* High | *Dependency:* E1  
  - *Testing & DoD:* Install to blank QEMU qcow2 image and cold-boot from disk without ISO.

## Track I: Graphics & Desktop *(Deferred Post-V1.0.3)*
- **Task I1:** Userspace framebuffer compositor & window manager.  
  - *Priority:* P3 | *Milestone:* M-I1 | *Status:* BLOCKED | *Dependency:* B1, C1

## Track J: Architecture Expansion *(Deferred Post-V1.0.3)*
- **Task J1:** `aarch64` QEMU `virt` MMU + GICv2/v3 HAL. (All other 148 ISAs deferred to V2.0+).  
  - *Priority:* P2 | *Milestone:* M-J1 | *Status:* IN PROGRESS | *Dependency:* A1

## Track K: Performance Optimization
- **Task K1:** Kernel benchmark suite (context switch, IPC latency, block IOPS).  
  - *Priority:* P2 | *Milestone:* M-K1 | *Status:* NOT STARTED | *Dependency:* B2, E1

## Track L: Testing & Certification
- **Task L1:** Integrate QEMU cold-boot regression into CI and achieve >= 80% line coverage on core crates.  
  - *Priority:* P0 | *Milestone:* M-L1 | *Status:* IN PROGRESS | *Dependency:* A1

## Track M: Release Preparation
- **Task M1:** Reconcile `CHECKLIST_STATE.json` and `README.md` with actual verified code, then tag V1.0.3.  
  - *Priority:* P0 | *Milestone:* M-M1 | *Status:* BLOCKED | *Dependency:* A1, B1, E1, G1, L1
