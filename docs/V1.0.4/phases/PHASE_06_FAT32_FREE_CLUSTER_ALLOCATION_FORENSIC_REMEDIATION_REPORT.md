# PHASE 06: FAT32 FREE CLUSTER ALLOCATION FORENSIC REMEDIATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-06-FAT32-FREE-CLUSTER-ALLOCATION-FORENSIC-REMEDIATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Decision:** **PARTIAL** (BPB geometry, superfloppy LBA 0 layout, and host-side `FAT[3] == 0x0` verified; live QEMU `read_fat_entry(3)` returned `Err` (`[ASL-FAT32-DEBUG] FAT[3] READ ERR`), blocking `create_file`)

---

## 1. Preflight & Preservation Lock

- **Workspace:** `C:\asl_v1.0.4_phase02`
- **Branch:** `work/v1.0.4-phase-02-pci`
- **HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`
- **Protected Assets:** `C:\asl`, protected worktrees, `asl-core-kernel-v1.0.4.iso`, `release-preparation\v1.0.4\`, and `fat32_test_writable.img` (SHA-256 `4e7cc14e5f083153a881ad89580648dc787b10f82f7c021248418507551e39bd`) remain untouched.
- **Disposable Image:** `fat32_diag_rw2.img`

---

## 2. Stage A & C — BPB Geometry & Host-Side Image Validation

Host-side inspection of `fat32_test_writable.img` confirmed a **superfloppy FAT32 volume** (starts at LBA 0, no MBR partition table):
- `bytes_per_sector`: `512`
- `sectors_per_cluster`: `1`
- `reserved_sectors`: `32`
- `num_fats`: `2`
- `total_sectors_32`: `8192`
- `fat_size_32`: `64`
- `root_cluster`: `2`
- `fat_start_lba`: `32`
- `data_start_lba`: `160` (`32 + 2 * 64`)
- `total_data_clusters`: `8032`
- `FAT[0..8]`: `['0xffffff8', '0xfffffff', '0xfffffff', '0x0', '0x0', '0x0', '0x0', '0x0']` (`FAT[3]` is free).

---

## 3. Stage B & D — Free-Cluster Scan & VirtIO Ring Audit

- `VirtioBlkAdapter` was updated to pass monotonic `self.next_slot` (instead of `self.next_slot & 0xF`) to `do_blk_io`, while `do_blk_io` indexes `BLK_RING.avail_ring[(slot_base as usize) % 16]`.
- In live QEMU, `Fat32FileSystem::mount` and `read_dir` succeeded, but `fat32.read_fat_entry(3)` returned `Err` (`[ASL-FAT32-DEBUG] FAT[3] READ ERR`), causing `create_file` to exit with `free_cluster < 2`.

---

## 4. QEMU Runtime Evidence (`v104_phase06_fat32_create_rw_qemu.log`)

```text
[ASL-FAT32] BPB VERIFIED
[ASL-FAT32] BLOCK DEVICE ADAPTER READY
[ASL-FAT32] MOUNT SUCCESS
[ASL-FAT32-DEBUG] BPB GEOMETRY: bps=512 spc=1 rsv=32 nf=2
[ASL-FAT32-DEBUG] VOLUME START LBA: 0
[ASL-FAT32-DEBUG] FAT REGION: start=32 size=64
[ASL-FAT32-DEBUG] DATA REGION: start=160
[ASL-FAT32-DEBUG] CLUSTER COUNT: valid
[ASL-FAT32] ROOT DIRECTORY ENUMERATION VERIFIED
[ASL-FAT32-DEBUG] FAT[3] READ ERR
[ASL-FAT32] CREATE ERR: Other
```

---

## 5. Regression Results

- `cargo test -p asl-storage`: **100 passed; 0 failed**
- `cargo check --target x86_64-unknown-none --workspace`: **PASS**
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`: **PASS**
- FAT32 `mount` & `read_dir` in QEMU: **PASS**
- FAT32 `create_file`, `write`, `readback`: **PARTIAL / NOT TESTED** (blocked by `FAT[3] READ ERR`)
