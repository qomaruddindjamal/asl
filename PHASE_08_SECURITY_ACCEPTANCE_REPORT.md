# ASL Kernel v1.0.4 — Phase 08 Security Acceptance Report

**Mission ID:** `ASL-V1.0.4-PHASE-08-SECURITY-AND-REGRESSION-ACCEPTANCE`  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**HEAD:** `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`

---

## 1. Security Scope

Phase 08 security acceptance covers: `MEM-01` (`static_mut_refs`), `PRIV-01` (runtime `IST1` bounds), memory management, interrupt/exception handling, network (`asl-net`), storage (`asl-storage`), privilege/process isolation, and build/dependency security.

---

## 2. MEM-01 Conclusion (`static_mut_refs`)

- **`asl-kernel-core/src/lib.rs:3045,3056`:** `BLK_DMA.data` is accessed sequentially in `read_sectors` (`&BLK_DMA.data`) and `write_sectors` (`BLK_DMA.data.copy_from_slice(...)`) during single-threaded block I/O. No concurrent BSP/AP aliasing occurs.
- **`asl-kernel-bin/src/main.rs:585`:** `&ASL_HANDOVER_STORAGE.framebuffer` is read during early single-CPU BSP boot before AP startup.
- **Classification:** **LOW / Constrained Hardware Access (Accepted without source modification)**.

---

## 3. PRIV-01 Conclusion (Runtime `IST1` Stack-Switch Bounds)

- BSP `TR=0x38` (`x86_fault.rs:239-258`), AP `TR=0x18` (`lib.rs:5522-5540`), IDT vector 8 `IST=1` (`x86_fault.rs:502`), and `#DF` handler execution (`v104_phase07_genuine_df_08.log`) are **PASS**.
- Runtime `IST1_LO <= HANDLER_ENTRY_RSP < IST1_HI` bounds remain **PARTIAL** (not printed in `v104_phase07_genuine_df_08.log`).

---

## 4. Other Security Boundaries

- **Memory Management (`asl-memory`, `asl-hal`):** 18/18 and 36/36 unit tests PASS (including VT-d/IOMMU cross-window and RO-lease isolation).
- **Network (`asl-net`):** 0 `unsafe` blocks; 19/19 unit tests PASS; QEMU DHCP/Static/TCP verified.
- **Storage (`asl-storage`):** 100/100 unit tests PASS; QEMU VirtIO-Blk/FAT32 verified.
- **Build & Dependencies:** `diag-df-ist1` disabled by default; release build (`asl-kernel-bin --release`) **PASS**.

---

## 5. Security Acceptance Result

- **Security Acceptance:** **PASS (with documented residual `PRIV-01` PARTIAL and `MEM-01` LOW)**.
