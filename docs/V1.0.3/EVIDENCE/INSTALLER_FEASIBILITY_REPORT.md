# INSTALLER FEASIBILITY REPORT — ASL KERNEL V1.0.3
**Mission ID:** `ASL-V103-ANALYSIS-002`  
**Workspace:** `C:\asl`

---

## 1. Verdict: **NOT FEASIBLE YET**
An "Install to Disk" workflow **cannot** be built with the current V1.0.3 codebase. While `asl-storage` provides strong in-memory/ramdisk abstractions (57 passing tests), critical hardware and disk-mutation prerequisites are missing.

---

## 2. Prerequisite Readiness Matrix

| Prerequisite | Status | Evidence / Gap |
|---|---|---|
| **Bootable Installer ISO** | **PARTIAL** | `asl-kernel.elf` boots via Limine ISO (`scripts/ci_local.ps1`), but no installer mode/ramdisk payload exists. |
| **Device Discovery** | **PARTIAL** | `asl-driver-pci` enumerates PCI `0xCF8`/`0xCFC`; no unified storage device registry or hotplug. |
| **Block Device Abstraction** | **EXISTING** | `asl-storage/src/block.rs` defines block device trait, tested with `RamDisk`. |
| **Partition Manager (Read)** | **EXISTING** | `asl-storage/src/partition.rs` parses MBR & GPT headers/entries. |
| **Partition Manager (Write/Create)** | **MISSING** | No GPT/MBR partition table creation, protective MBR generation, or CRC32 table write-back to disk. |
| **Filesystem Formatter (`mkfs`)** | **MISSING** | `fat32.rs` and `ext4.rs` lack `mkfs.fat32` (for EFI System Partition) and `mkfs.ext4` (for rootfs). |
| **VFS** | **EXISTING (RamDisk)** | `asl-storage/src/vfs.rs` works on `RamDisk` and `RAID1`; not validated on real AHCI/NVMe block devices. |
| **Disk Write Support** | **PARTIAL / UNVERIFIED** | `ata.rs` and `ahci.rs` exist; **NVMe driver is MISSING**. Real-disk write/flush durability under QEMU/hardware is unverified. |
| **Bootloader Installation** | **MISSING** | No tool to install Limine/UEFI `BOOTX64.EFI` + `limine.conf` onto an EFI System Partition (ESP). |
| **Kernel & Driver Deployment** | **MISSING** | No file copy pipeline from ISO/initramfs to target `/boot/asl-kernel.elf`. |
| **Initramfs** | **MISSING** | No initramfs/cpio archive parser or early userspace mount. |
| **Configuration / First Boot / Rescue / Recovery** | **MISSING** | No `/etc/fstab` or boot config generator, no first-boot wizard, no rescue shell on disk. |

---

## 3. Explicit Blockers Before Installer Can Be Built
1. Implement & QEMU-test **AHCI write/flush** and **NVMe** block drivers.
2. Implement **GPT/MBR partition writer** (with backup GPT header & CRC32).
3. Implement **`mkfs.fat32`** (for UEFI ESP) and **`mkfs.ext4`** (or writable rootfs).
4. Implement **UEFI/Limine ESP installer** (`BOOTX64.EFI` + kernel ELF copy).
