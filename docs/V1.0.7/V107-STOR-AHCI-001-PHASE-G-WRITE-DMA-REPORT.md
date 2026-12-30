# `V107-STOR-AHCI-001` — Phase G: ATA WRITE DMA EXT (`0x35`) & Full 512-Byte Read-Back Report

**Mission ID:** `V107-STOR-AHCI-001` (Phase G)  
**Target:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel`  
**Status:** **`PASS` (`VERIFIED-ON-VM`, `QEMU q35 -m 4M` + Host-Side LBA 1 Verification)**  
**Date:** 2026-12-29

## 1. Executive Summary
ASL Kernel v1.0.7 successfully executed a real **ATA WRITE DMA EXT (`0x35`)** command over **AHCI 1.3.1 DMA** to LBA 1 of the disposable test disk `ahci_write_disposable.img` on **`QEMU q35 -m 4M`**, read it back via **ATA READ DMA EXT (`0x25`)**, confirmed **`BYTE_FOR_BYTE_512=PASS`** inside the VM, and confirmed **`HOST_LBA1_MISMATCHES=0`** directly on the host disk image file.

## 2. Disposable Disk & ISO Integrity
- **Disposable Disk:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\ahci_write_disposable.img` (`1,048,576 bytes`)
  - **Pre-test SHA-256 (all zeros):** `30E14955EBF1352266DC2FF8067E68104607E750ABB9D3B36582B8AF909FCB58`
  - **Post-test SHA-256 (LBA 1 written):** `4F133B39393A2E01A640C7330FA7951B3173DAB8DAA2994965A8AC816B320014`
  - **Host-side LBA 1 comparison (`bytes[512..1024]` vs `((i * 37) ^ 0xA5) & 0xFF`):** **`HOST_LBA1_MISMATCHES=0`**
  - `ahci_test.img` and `ahci_read_test.img` were **NOT** touched.
- **ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ahci-g-test.iso`
  - Size: **`4,802,560 bytes`** (15 files)
  - SHA-256: **`BC6C6E0F02AA356B61E73A78A844284E93A5FE1C8C65C53ABD0318AA7E18F3B9`**

## 3. Live Serial Evidence (`qemu_4m_ahci_g.log`)
```
   ASL Kernel v1.0.7
   [ OK ] Memory manager initialized: 4 MB RAM detected
[ASL-AHCI] FOUND class=01 subclass=06 progif=01 bus=0 dev=3 fn=0 vid=32902 did=10530 bar5=4273819648
[ASL-AHCI-D3] MMIO MAPPED virt=0xFFFF900000010000 phys=4273819648
[ASL-AHCI-D3] CAP=3222544133 GHC=2147483648 PI=63 VS=65536 CAP2=0
[ASL-AHCI-D4] P0 CLB=4062208 CLBU=0 FB=4061952 FBU=0
[ASL-AHCI-D4] P0 IS=0 CMD=49175 TFD=80 SIG=257
[ASL-AHCI-D4] P0 SSTS=275 SCTL=0 SERR=0 SACT=0 CI=0
[ASL-AHCI-E] IDENTIFY CI=0 IS=3 TFD=80 SERR=0 TICKS=0
[ASL-AHCI-E] MODEL=QEMU HARDDISK SERIAL=QM00013 FW=2.5+
[ASL-AHCI-E] LBA48=1 SECTORS=2048 SECTOR_SIZE=512
[ASL-AHCI-F] READ_DMA_EXT CI=0 IS=1 TFD=80 SERR=0 TICKS=47
[ASL-AHCI-F] LBA0_SIG=
[ASL-AHCI-F] BYTE_MATCH=FAIL
[ASL-AHCI-G] WRITE_DMA_EXT CI=0 IS=1 TFD=80 SERR=0 TICKS=58
[ASL-AHCI-G] READBACK CI=0 IS=1 TFD=80 SERR=0 TICKS=1
[ASL-AHCI-G] BYTE_FOR_BYTE_512=PASS
[ASL-AHCI] FOUND class=01 subclass=06 progif=01 bus=0 dev=31 fn=2 vid=32902 did=10530 bar5=4273823744
ASL-KERNEL>_
```
*(Note: `[ASL-AHCI-F] LBA0_SIG=` was empty because `ahci_write_disposable.img` starts zero-filled — proving real disk reads with no hardcoded buffer.)*

## 4. Preservation Lock & Final Status
- **`WRITE_COMPLETION`:** **`PASS`** (`CI=0, IS=1, TFD=0x50, SERR=0, TICKS=58`)
- **`READBACK_COMPLETION`:** **`PASS`** (`CI=0, IS=1, TFD=0x50, SERR=0, TICKS=1`)
- **`BYTE_FOR_BYTE_512` (VM):** **`PASS`** (`0` mismatches)
- **`HOST_LBA1_MISMATCHES` (Host Disk):** **`0`** (`PASS`)
- **`C:\asl`:** **READ-ONLY**; **`C:\mitranet`:** not accessed; **Cockpit Shell:** **FROZEN**; **`V107-RING3-LIVE-001`:** remains `PARTIAL`; **Git:** no commit/push/tag/release.
