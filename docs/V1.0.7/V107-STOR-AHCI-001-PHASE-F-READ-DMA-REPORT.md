# `V107-STOR-AHCI-001` — Phase F: ATA READ DMA EXT (`0x25`) Report

**Mission ID:** `V107-STOR-AHCI-001` (Phase F)  
**Target:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel`  
**Status:** **`PASS` (`VERIFIED-ON-VM`, `QEMU q35 -m 4M`)**  
**Date:** 2026-12-29

## 1. Executive Summary
ASL Kernel v1.0.7 successfully issued a real **ATA READ DMA EXT (`0x25`)** command over **AHCI 1.3.1 DMA** to controller `00:03.0` (`8086:2922`, BAR5 `0xFEBD_1000`) on **`QEMU q35 -m 4M`**, transferred 512 bytes from LBA 0 of `ahci_read_test.img` into RAM, and verified the exact 16-byte signature **`ASL-AHCI-READ-OK`** byte-for-byte (`BYTE_MATCH=PASS`). **No ATA WRITE command was issued.**

## 2. Test Disk & ISO Integrity
- **Test Disk:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\ahci_read_test.img`
  - Size: **`1,048,576 bytes`** (`2048 × 512`)
  - SHA-256: **`3BBEA5513F5636963FA910A255A0A41C3D56314324FE2FC4AEA7A174F71B9A3C`**
  - Known LBA 0 signature (bytes `0..16`): `ASL-AHCI-READ-OK`
- **ISO:** `C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-ahci-f-test.iso`
  - Size: **`4,802,560 bytes`** (15 files)
  - SHA-256: **`6A42ADB4CF0D2A11BEE6C553C2791DED310B1DD36529CE71DF5F7206FD4FD1C9`**

## 3. Source Changed
- `asl-kernel/asl-kernel-core/src/lib.rs`: Added LBA 0 `FisRegH2D::read_dma_ext(0, 1)` execution right after `[ASL-AHCI-E]` `IDENTIFY`, clearing the 512-byte DMA buffer first, clearing `PxIS`/`PxSERR`, issuing slot 0 (`PxCI = 1`), polling with bounded timeout (`5_000_000`), and verifying the 16-byte DMA buffer against `b"ASL-AHCI-READ-OK"`.

## 4. DMA Layout (1 × 4 KiB Page, `BuddyAllocator`)
- `+0x000`: Command List (`1024 B` aligned) — `CFL=5`, `PRDTL=1`, `W=0` (D2H)
- `+0x400`: Received FIS (`256 B` aligned)
- `+0x500`: Command Table (`128 B` aligned) — `FisRegH2D::read_dma_ext(0, 1)` + `PRDT[0]` (`DBC=511 | IOC`)
- `+0x600`: DMA Data Buffer (`512 B`, word-aligned)
- MMIO BAR5: `0xFFFF_9000_0001_0000 -> 0xFEBD_1000` (`PRESENT | WRITABLE | CACHE_DISABLE | WRITE_THROUGH | NO_EXECUTE`)

## 5. Live Serial Log Evidence (`qemu_4m_ahci_f.log`)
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
[ASL-AHCI-F] READ_DMA_EXT CI=0 IS=1 TFD=80 SERR=0 TICKS=1
[ASL-AHCI-F] LBA0_SIG=ASL-AHCI-READ-OK
[ASL-AHCI-F] BYTE_MATCH=PASS
[ASL-AHCI] FOUND class=01 subclass=06 progif=01 bus=0 dev=31 fn=2 vid=32902 did=10530 bar5=4273823744
ASL-KERNEL>_
```

## 6. Register Interpretation (After `READ DMA EXT`)
- **`PxCI = 0`:** Command slot 0 completed.
- **`PxIS = 1` (`DHRS`):** Device-to-Host Register FIS received; 0 error bits.
- **`PxTFD = 0x50` (`80`):** `DRDY=1, DSC=1, BSY=0, ERR=0, DRQ=0`.
- **`PxSERR = 0`:** Zero SATA errors.
- **`TICKS = 1`:** Polled completion verified.

## 7. Regression & Preservation Lock
- **`asl-storage --lib`:** `108/108 PASS` (Phase B baseline, unchanged)
- **`asl-hal --lib`:** `39/39 PASS` (unchanged)
- **`asl-driver-ps2-keyboard --lib`:** `4/4 PASS` (unchanged)
- **`asl-cockpit-shell --lib`:** `49/49 PASS` (**FROZEN — USER ACCEPTED**)
- **`asl-kernel-core --lib`:** `37/37 PASS` (unchanged)
- **`C:\asl`:** **READ-ONLY**; **`C:\mitranet`:** not accessed; **Git:** no commit/push/tag/release.
- **`V107-RING3-LIVE-001`:** remains `PARTIAL`.

## 8. Final Status & Next Step
- **Phase F (`ATA READ DMA EXT`):** **`PASS` (`VERIFIED-ON-VM`, `QEMU q35 -m 4M`)**
- **Next Recommended Step (awaiting user approval):** `ATA WRITE DMA EXT (0x35)` round-trip test or **`V107-NET-HARDEN-001`**.
