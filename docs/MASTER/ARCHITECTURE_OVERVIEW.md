# ARCHITECTURE OVERVIEW
- **Verified Target:** `x86_64-unknown-none` (BIOS/UEFI via Limine).
- **Workspace:** 31 crates in `asl-kernel/Cargo.toml` (including `asl-kernel-core` modularized into 10 files, `asl-storage`, `asl-pmd`, `asl-hal`, `asl-memory`, `asl-sched`, `asl-cockpit-shell`).
- **Planned / Deferred:** `aarch64` (`QEMU virt` partial), no-MMU/MPU (`asl-mpu`, `asl-nano` in V1.0.4), networking (`V1.0.5`), GPU/NPU (`V1.0.6`), SMP/ASIL (`V1.0.8`), Power10/Loongson/s390x (`V1.0.9`).
