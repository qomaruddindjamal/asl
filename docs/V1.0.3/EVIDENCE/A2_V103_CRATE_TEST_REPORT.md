# A2 V1.0.3 CRATE TEST REPORT
**Mission ID:** `ASL-V103-MA1-IMPLEMENT-006`

| Crate | Action | Result |
|---|---|---|
| `asl-do178c-cert` | Added 4 unit tests (empty harness, valid proven+mcdc, unproven/missing-mcdc failure, capacity overflow) | **4 passed, 0 failed** |
| `asl-fleet-regression` | Added 4 unit tests (incomplete matrix, full 150-arch pass, fault detection, capacity overflow) | **4 passed, 0 failed** |
| `asl-kernel-bin` | Validated via `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release` (`test = false` preserved) | **PASS** (`Finished release profile`) |
| V1.0.4–V1.0.9 Crates | Untouched & preserved in workspace | **PRESERVED** |
