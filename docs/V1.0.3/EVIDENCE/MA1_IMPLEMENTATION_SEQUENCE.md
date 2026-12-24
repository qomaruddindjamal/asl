# M-A1 IMPLEMENTATION SEQUENCE
**Mission ID:** `ASL-V103-MA1-PREFLIGHT-004`

---

## Step-by-Step Execution Plan (Awaiting Owner Approval)

1. **Step 1 (Leaf Modules):** Extract `serial.rs` (L22–109, L471–514) and `arch_x86.rs` (L420–566) from `asl-kernel-core/src/lib.rs`. Run `cargo test -p asl-kernel-core --lib`.
2. **Step 2 (Console & Fault):** Extract `console.rs` (L110–419) and `fault.rs` (L611–983). Run `cargo test -p asl-kernel-core --lib`.
3. **Step 3 (Suites & Shell Host):** Extract `shell_host.rs` (L984–1532), `gate3d_suite.rs` (L1533–3999), and `m33_suite.rs` (L4000–4370). Run `cargo test -p asl-kernel-core --lib`.
4. **Step 4 (Tests & Re-exports):** Extract `tests.rs` (L4371–5126), verify `lib.rs` < 500 LoC, and verify `unsafe` count == 160.
5. **Step 5 (Task A2 Tests):** Add >= 3 meaningful unit tests to active zero-test crates (`asl-kernel-bin`, `asl-nano`, `asl-mpu`, `asl-do178c-cert`), and execute owner decision on archiving V2.0 skeleton crates.
6. **Step 6 (Full Regression):** Run `cargo test --workspace --lib` and `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release` (0 warnings).
