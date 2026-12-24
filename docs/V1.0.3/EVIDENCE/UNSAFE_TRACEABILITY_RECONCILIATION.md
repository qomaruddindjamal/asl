# UNSAFE TRACEABILITY RECONCILIATION
**Mission ID:** `ASL-V103-MA1-READINESS-005`

---

## 1. Reconciliation: 160 vs 334 `unsafe` Occurrences
- **`asl-kernel-core/src/lib.rs`:** **160 `unsafe` occurrences** (47.9% of workspace).
- **Remaining 10 crates with `unsafe`:** **174 `unsafe` occurrences** (`asl-hal`: 65, `asl-kernel-bin`: 36, `asl-memory`: 28, `asl-driver-pci`: 15, `asl-storage`: 11, `asl-sched`: 8, `asl-cockpit-shell`: 4, `asl-kernel-core-secondary`: 4, `asl-cctv-dma`: 2, `asl-driver-ps2-keyboard`: 1).
- **Total Workspace:** `160 + 174 = 334` exact match.

## 2. Traceability & Safety Invariants During A1
Every `unsafe` block in `asl-kernel-core` falls into one of 4 categories:
1. **Port/MMIO I/O (`serial.rs`, `arch_x86.rs`):** `in`/`out` instructions & PL011 MMIO — invariant: valid port/MMIO address under `#[cfg(target_arch)]`.
2. **Global `static mut` Access (`console.rs`, `shell_host.rs`, `gate3d_suite.rs`, `m33_suite.rs`):** invariant: single-core non-reentrant boot/test context.
3. **Inline Assembly / Context Switch (`gate3d_suite.rs`, `m33_suite.rs`):** invariant: valid stack/page alignment & `iretq` frame.
4. **Raw Pointer Dereference (`console.rs` framebuffer):** invariant: validated via `validate_framebuffer_memmap`.

All 160 `unsafe` blocks will be moved verbatim with `// SAFETY:` comments and verified by `unsafe` count == 160 post-split.
