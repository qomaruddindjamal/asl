# PHASE 06: FAT32 READ-SECTOR ERROR FORENSIC REMEDIATION REPORT

**Mission ID:** `ASL-V1.0.4-PHASE-06-FAT32-READ-SECTOR-ERROR-FORENSIC-REMEDIATION`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Baseline HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`  
**Decision:** **COMPLETE** (Root cause of `read_fat_entry(3)` failure identified and fixed; live QEMU FAT32 mount, `read_dir`, `create_file`, `write`, remount, `read`, metadata, and byte-for-byte content verification all **PASS**)

---

## 1. Exact Root Cause

In `asl-kernel/asl-storage/src/fat32.rs`, `Fat32FileSystem::read_fat_entry(cluster)` intentionally rejects `next == 0` with `Err(StorageError::CorruptedMetadata)` because it is designed for active cluster-chain traversal. When `create_file()` called `read_fat_entry(c)` to scan for a free cluster (`0`), every free cluster returned `Err(StorageError::CorruptedMetadata)`, and `if let Ok(val) = self.read_fat_entry(c)` skipped them all, causing `create_file()` to fail with `free_cluster < 2`.

---

## 2. Minimal Source Changes

1. **`asl-kernel/asl-storage/src/fat32.rs`:**
   - Added `Fat32FileSystem::read_raw_fat_entry(&mut self, cluster: u32) -> StorageResult<u32>` which returns the masked 28-bit FAT entry without rejecting `0`.
   - Updated `create_file()` to call `self.read_raw_fat_entry(c).map_err(VfsError::Storage)?`, propagating any I/O error instead of suppressing it.
   - Preserved `read_fat_entry()` unchanged for active cluster-chain traversal.
2. **`asl-kernel/asl-kernel-core/src/lib.rs`:**
   - Added raw LBA 32 and LBA 96 isolation checks (`do_blk_io(0, 32, 3)` and `do_blk_io(0, 96, 4)`), BPB/region diagnostic logs, and `read_raw_fat_entry(3)` verification.
   - Verified `create_file(&root, "ASLTEST.TXT")`, `write(&fnode, 0, b"ASL-V1.0.4-FAT32-LIVE-WRITE-READBACK-TEST")`, remount via `Fat32FileSystem::mount(&mut blk_adapter, 0)`, `lookup("/ASLTEST.TXT")`, metadata (`size_bytes`, `inode`), `read()`, and byte-for-byte comparison.

---

## 3. QEMU Runtime Evidence (`v104_phase06_fat32_create_rw_qemu.log`)

**Command:** `qemu-system-x86_64.exe -M q35 -m 512M -cdrom asl-core-kernel-v1.0.4-idt-test.iso -boot order=d -drive file=fat32_diag_rw2.img,if=none,id=blk0,format=raw -device virtio-blk-pci,drive=blk0 -serial file:v104_phase06_fat32_create_rw_qemu.log -display none -no-reboot`

```text
[ASL-VIRTIO-BLK] DEVICE DISCOVERED
[ASL-VIRTIO-BLK] BLOCK READ VERIFIED
[ASL-FAT32] BPB VERIFIED
[ASL-VIRTIO-BLK] BLOCK WRITE VERIFIED
[ASL-VIRTIO-BLK] WRITE READBACK VERIFIED
[ASL-FAT32-DEBUG] RAW LBA 32 OK
[ASL-FAT32-DEBUG] RAW LBA 96 OK
[ASL-FAT32] BLOCK DEVICE ADAPTER READY
[ASL-FAT32] MOUNT SUCCESS
[ASL-FAT32-DEBUG] BPB GEOMETRY: bps=512 spc=1 rsv=32 nf=2
[ASL-FAT32-DEBUG] VOLUME START LBA: 0
[ASL-FAT32-DEBUG] FAT REGION: start=32 size=64
[ASL-FAT32-DEBUG] DATA REGION: start=160
[ASL-FAT32-DEBUG] CLUSTER COUNT: valid
[ASL-FAT32] ROOT DIRECTORY ENUMERATION VERIFIED
[ASL-FAT32] FREE CLUSTER FOUND
[ASL-FAT32] FILE CREATE SUCCESS
[ASL-FAT32] DIRECTORY ENTRY VERIFIED
[ASL-FAT32] FILE WRITE VERIFIED
[ASL-FAT32] FILE METADATA VERIFIED
[ASL-FAT32] FILE READBACK VERIFIED
[ASL-FAT32] FILE CONTENT BYTE-FOR-BYTE MATCH
```

---

## 4. Regression & Preservation Lock

- `cargo test -p asl-storage`: **100 passed; 0 failed**
- `cargo check --target x86_64-unknown-none --workspace`: **PASS**
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`: **PASS**
- `C:\asl`, protected worktrees, `asl-core-kernel-v1.0.4.iso`, `release-preparation\v1.0.4\`, and `fat32_test_writable.img` (SHA-256 `4e7cc14e5f083153a881ad89580648dc787b10f82f7c021248418507551e39bd`) remain untouched.
- No commits, pushes, merges, tags, or releases were performed.
