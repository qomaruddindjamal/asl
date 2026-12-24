# ALL CRATES TEST AND REGRESSION MATRIX
**Mission ID:** `ASL-V103-MA1-READINESS-005`

---

## 1. Baseline Commands (Read-Only Safe)
- `cargo test --workspace --lib` $\rightarrow$ **266 passed, 0 failed, 0 ignored**.
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release` $\rightarrow$ Verifies bare-metal `x86_64` ELF link.

## 2. Test Strategy for the 13 Zero-Test Crates
- **`asl-kernel-bin` (`test = false`):** Validated via `cargo build --target x86_64-unknown-none --release` + `scripts/ci_local.ps1` QEMU cold-boot regression.
- **V1.0.3 Active Library Crates (`asl-do178c-cert`, `asl-fleet-regression`):** >= 3 behavioral unit tests each in M-A1.
- **V1.0.4–V1.0.9 Crates (`asl-mpu`, `asl-nano`, `asl-tcam`, `asl-olt-carrier`, `asl-gpu-uvm`, `asl-undi-npu`, `asl-legacy-sandbox`, `asl-automotive-asil`, `asl-power10-loongson`, `asl-s390x-mainframe`):** >= 3 meaningful unit tests per crate scheduled in their respective V1.x release (or V1.0.3 if owner approves early).
