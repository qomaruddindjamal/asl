# A1 UNSAFE & STATIC STATE TRACEABILITY
**Mission ID:** `ASL-V103-MA1-IMPLEMENT-006`

- **Baseline `unsafe` count in `asl-kernel-core/src`:** **160**
- **Post-extraction `unsafe` count in `asl-kernel-core/src`:** **160** (exact match, 0 removed, 0 added)
- **`static mut` state:** `FB_CONSOLE`, `VGA`, `RAMDISK_FS`, `PEMANDU`, `KURSOR_SEL`, `KURSOR_ADA`, `PREEMPT_COUNTER_*`, `TASK_*_CAPTURED_REGS`, and `M3_3_*` preserved verbatim with identical initialization order and `pub(crate)`/`pub` visibility.
