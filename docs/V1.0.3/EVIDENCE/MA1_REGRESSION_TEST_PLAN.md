# M-A1 REGRESSION TEST PLAN
**Mission ID:** `ASL-V103-MA1-PREFLIGHT-004`

---

## 1. Safe Read-Only Baseline Commands
- `cargo test --workspace --lib` (Baseline: **266 passed, 0 failed, 0 ignored**)
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release` (Verifies bare-metal `x86_64` ELF link)

## 2. Artifact-Producing Commands (Require Owner Approval Before Running)
- `scripts/ci_local.ps1` (Builds ISO via `xorriso` + Limine and runs QEMU cold-boot)
- `cargo llvm-cov -p asl-storage -p asl-bootloader -p asl-kernel-core-secondary --lib --summary-only --fail-under-lines 80`

## 3. Acceptance Gates for M-A1
1. `asl-kernel-core/src/lib.rs` < 500 LoC.
2. `cargo test --workspace --lib` passes with **0 failed, 0 ignored**, and total passed >= 266 + new A2 tests.
3. `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release` succeeds with **0 compiler warnings**.
