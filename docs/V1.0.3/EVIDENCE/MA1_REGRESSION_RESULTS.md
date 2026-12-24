# M-A1 REGRESSION RESULTS
**Mission ID:** `ASL-V103-MA1-IMPLEMENT-006`

1. **`cargo test --workspace --lib`:** **274 passed, 0 failed, 0 ignored** (266 baseline + 4 `asl-do178c-cert` + 4 `asl-fleet-regression`).
2. **`cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`:** **PASS** (`Finished release profile [optimized] target(s) in 3.02s`).
3. **`asl-kernel-core/src/lib.rs`:** **86 LoC** (< 500 LoC).
4. **`unsafe` count in `asl-kernel-core/src`:** **160** (unchanged).
