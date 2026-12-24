# ROADMAP DEPENDENCY VALIDATION — ASL KERNEL V1.0.3
**Mission ID:** `ASL-V103-ANALYSIS-002`  
**Workspace:** `C:\asl`

---

## 1. Findings on Existing Roadmap (`docs/ROADMAP/`)
Auditing `CHECKLIST_STATE.json`, `ROADMAP_MASTER.md`, and `ROADMAP_REMEDIATION_AND_FEATURE_GAP.md` reveals several structural planning defects:

1. **Prematurely Locked Gates:** `CHECKLIST_STATE.json` marks Phases 01–06 as `PASSED` and `locked: true`, yet core OS primitives (syscall ABI, ELF loader, SMP, NVMe, TCP/IP, Installer) are missing.
2. **Wrong Task Ordering:** Graphics/Desktop, Space TMR, and Mainframe (`s390x`) were placed ahead of fundamental OS prerequisites (writable filesystem, block device drivers, userspace process model).
3. **Missing Prerequisites:**
   - *Installer* is listed in R&D goals without **NVMe/AHCI write**, **GPT/MBR writer**, **mkfs**, or **UEFI/BIOS boot installer**.
   - *Desktop/GUI* is planned without **userspace ELF loader**, **IPC shared memory**, or **GPU/input drivers**.
4. **Kernel Core Bloat (Wrong Layering):** Features that belong in **userspace services** (e.g., `asl-cockpit-shell`, `mkfs`/partitioning tools, network daemons, GUI compositor) are currently compiled into kernel space (`asl-kernel-core` / `asl-kernel-bin`).
5. **Unmeasurable Acceptance Criteria:** Many roadmap items lack quantitative exit criteria (e.g., "150 architectures supported" without per-ISA CI/QEMU boot gates).
6. **Hardware Requirements Unavailable:** Space TMR, ASIL-D lockstep, and GPON/OLT optical hardware are not present in the CI or local test environment.

---

## 2. Corrected Dependency Chain (DAG)
```
[A. Critical Foundation: Modularize asl-kernel-core, 0-test crates]
   └──> [B. Kernel Core: Syscall ABI + ELF64 Loader + Ring 3 + SMP]
           ├──> [C. Shell & Userspace Services]
           ├──> [E. Storage & FS: AHCI/NVMe Write + GPT/MBR Write + ext4/FAT32 Write]
           │       └──> [H. Installer & Disk Deployment]
           ├──> [F. Network Stack: VirtIO-net/e1000 + IP/TCP/UDP]
           └──> [G. Security Hardening: IOMMU/VT-d + Unsafe Audit + Fuzzing]
```
*(Graphics/Desktop `[I]` and Architecture Expansion `[J]` depend on `[B]` and `[E]` and must not block V1.0.3 core OS stability.)*
