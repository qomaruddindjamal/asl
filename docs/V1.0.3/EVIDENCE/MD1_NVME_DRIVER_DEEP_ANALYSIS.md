# M-D1 NVMe DRIVER DEEP ANALYSIS
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

## 1. Current State
No NVMe driver exists in `C:\asl`.

## 2. Minimum V1.0.3 NVMe Scope
- **Discovery:** PCI Class `0x01`, Subclass `0x08`, ProgIF `0x02` via `asl-driver-pci`.
- **Init:** Map BAR0 MMIO, read `CAP` (`MQES`, `DSTRD`), disable controller (`CC.EN = 0`), wait `CSTS.RDY == 0`, allocate 4 KiB-aligned Admin SQ/CQ (`AQA`, `ASQ`, `ACQ`), enable (`CC.EN = 1`), wait `CSTS.RDY == 1`.
- **Identify & I/O:** `Identify Controller (CNS=1)`, `Identify Namespace (CNS=0, NSID=1)` for LBA size & `NSZE`, `Create I/O CQ/SQ`, then `Read (0x02)`, `Write (0x01)`, `Flush (0x00)` using PRP1/PRP2.
- **Completion:** Start with bounded polling on CQ Phase Tag (`P` bit) with timeout; add MSI-X as an incremental enhancement.
- **Integration:** Implement `asl_storage::block::BlockDevice` for `NvmeBlockDevice`.
