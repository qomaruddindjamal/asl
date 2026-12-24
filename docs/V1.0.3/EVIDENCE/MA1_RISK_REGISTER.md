# M-A1 RISK REGISTER
**Mission ID:** `ASL-V103-MA1-PREFLIGHT-004`

---

| ID | Risk | Impact | Mitigation |
|---|---|---|---|
| **R-A1-1** | Breaking `static mut` visibility or initialization order when splitting `asl-kernel-core/src/lib.rs` | High (QEMU boot failure) | Keep exact `static mut` declarations, `pub use` re-exports in `lib.rs`, and identical `boot_and_run` call order. |
| **R-A1-2** | Losing `// SAFETY:` comments or changing `unsafe` scope across 160 `unsafe` blocks in `asl-kernel-core` | High (Security/Audit) | Move `unsafe` blocks verbatim; diff-check `unsafe` count before and after split (must remain 160). |
| **R-A1-3** | Circular module dependencies between `fault.rs`, `console.rs`, and `serial.rs` | Medium (Compile error) | Enforce strict DAG (`serial.rs` and `arch_x86.rs` as leaf modules). |
| **R-A1-4** | Writing dummy tests for skeleton crates just to hit `>= 3` tests | Medium (False confidence) | Only write meaningful behavioral tests for active crates; archive/defer V2.0 skeletons with owner approval. |
