# ASL Kernel — Changelog

**Current Development Version:** `v1.0.5` (**In Development / Not Released**)  
**Latest Official Release:** `v1.0.4` (**Released**)  
**Historical Release:** `v1.0.3` (**Historical Release**)

Only changes supported by repository history and verified phase reports are recorded here. Documentation-only corrections are **not** listed as kernel features.

## [v1.0.5] — In Development / Not Released
### Kernel & Subsystem Improvements (Uncommitted Working Tree on `feat/v1.0.5-priority1`)
- `MEM-01` hardening in `asl-kernel-bin` and `asl-kernel-core`.
- `PRIV-01` runtime `IST1` bounds checking in `asl-hal`.
- `KERNEL_VERSION` sourced from `CARGO_PKG_VERSION` (`1.0.5`).
- `SCHED_READY_HINT` and `idle_wait()` (`sti; hlt`) in scheduler path.
- `BuddyAllocator` observability additions.
- `IoBatchQueue` (`asl-storage`), `LockFreeScancodeQueue` (`asl-driver-ps2-keyboard`), integer RFC 6298 `RttEstimator` (`asl-net`), safe `IA32_THERM_STATUS` probe (`asl-hal`).
- `PollReentrancyGuard` and separated `BOOT_PROBE_POLL_COUNT` / `RUNTIME_TASK_POLL_COUNT` telemetry in `asl-kernel/asl-kernel-core/src/lib.rs`.
- VirtIO-Net `RingLifecycle` split-ring model and software TX staging queue overwrite protection in `asl-net`.
- Boot-probe and VirtIO RX/TX reliability updates in `asl-kernel/asl-kernel-core/src/virtio_net_boot.rs`.

### Tests Added (Host-Side Deterministic Suites)
- `asl-net` integration tests under `asl-kernel/asl-net/tests/` (`tcp_deterministic_reliability`, `protocol_peer_integration`, `virtio_ring_lifecycle`, `virtio_ring_invariants`, `virtio_tx_queue_safety`) contributing to the **105/105 PASS** host regression total.

## [v1.0.4] — Released
- Official GitHub Release: `https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.4`
- Phases 01–06 COMPLETE (QEMU/unit-test scope; `0` physical devices tested).
- Phase 07 PARTIAL (bare-metal waived for v1.0.4 only; `PRIV-01`/`IST1` partial; COM1 paused).
- Phase 08 PASS (security & regression `189/189 PASS`).

## [v1.0.3] — Historical Release
- Official GitHub Release: `https://github.com/qomaruddindjamal/asl/releases/tag/v1.0.3`
- Tag `v1.0.3` (`d8d34dcd80595469c28cf52a6a01630f6636f38e`): Q1 (ELF64 & Ring 3), Q2 (NVMe), Q3 (VirtIO) QEMU verified (`0` physical devices tested).
