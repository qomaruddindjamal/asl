# R&D-12 — Host, Build & QEMU Evidence

- **Toolchain:** `rustc 1.99.0 (b940084d7 2026-09-28)`
- **QEMU:** `QEMU emulator version 10.2.50 (v10.2.0-14086-g840320663e)`
- **Host Regression (`cargo test --workspace --lib`):** `VERIFIED-ON-HOST` — **`381 passed, 0 failed, 0 ignored`** (31 lib test suites; 32 total Cargo members).
- **Bare-Metal Check (`cargo check --workspace --target x86_64-unknown-none`):** `VERIFIED-ON-HOST` — **PASS** (exit code `0`).
- **Release Kernel Build (`cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`, `RUSTFLAGS` empty):** `VERIFIED-ON-HOST` — **PASS** (`470,120` B, SHA-256 `5635DC735A623380EBFFD15AD228E0F1B208AB9A17E0AB4003A64482658496A1`).
- **ISO Default (`asl-core-kernel.iso`):** `4,810,752` B, SHA-256 `27EDE13D7A1AB2C8B2F3B53083E1AC62FB74A4ED06504CCB4BC31577B750F19A`.
- **QEMU `q35` (`-vga std`):** `VERIFIED-ON-VM` — `-m 4M` (`4,383` B serial, `M6:`, `ASL Kernel v1.0.6`, `ASL-KERNEL />_`, `0` crash); `-m 3M` fails (`0` B serial).
- **Physical Hardware:** `VERIFIED-ON-HARDWARE: 0 devices`.
