# M-A1 REMAINING ISSUES
**Mission ID:** `ASL-V103-MA1-IMPLEMENT-006`

1. **Pre-existing `static_mut_refs` warnings:** `asl-kernel-core` emits `static_mut_refs` warnings on `M3_3_ISO_PAGE_B` and `static mut` references (pre-existing from baseline, not introduced by A1).
2. **QEMU Cold-Boot Regression:** Local QEMU ISO cold-boot (`scripts/ci_local.ps1`) was not executed in this step; release ELF build succeeded.
3. **V1.0.4–V1.0.9 Crates:** Remaining 10 zero-test crates remain assigned to their respective V1.x milestones.
