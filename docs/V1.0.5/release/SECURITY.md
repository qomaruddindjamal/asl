# ASL Kernel v1.0.5 — Security Notes

**Version Status:** `v1.0.5` — **In Development / Not Released**  
**Disclaimer:** This document does **not** claim an external security audit or security certification.

## Implemented & Tested Defensive Checks
- **Memory & Privilege (`MEM-01`, `PRIV-01`):** Hardening in `asl-kernel-bin`/`asl-kernel-core` and runtime `IST1` bounds checking in `asl-hal`.
- **Reentrancy Protection:** `PollReentrancyGuard` (`POLL_IN_PROGRESS` atomic compare-exchange) in `asl-kernel/asl-kernel-core/src/lib.rs:5953–5973` guards `net_runtime::poll_once()` against overlapping reentrant entry.
- **VirtIO Ring & Queue Safety:** Pure `no_std` split-ring `RingLifecycle` invariants and software TX staging queue overwrite protection tested via host suites (`virtio_ring_lifecycle` 7/7, `virtio_ring_invariants` 15/15, `virtio_tx_queue_safety` 6/6).
- **Host-Level Network Checks:** Deterministic host tests (`tcp_deterministic_reliability` 16/16, `protocol_peer_integration` 8/8, `asl-net --lib` 35/35) validate parser/state-machine boundaries in software.

## Scope Distinction
- **Host-level checks:** **PASS** (105/105 host regression tests).
- **QEMU runtime checks:** **PARTIAL** (boot, scheduler, ARP, SLIRP protocol logs verified; no live fuzzing).
- **Physical hardware / DMA / MMIO / IRQ security validation:** **NOT STARTED** (`0` devices tested).
- **Live security fuzzing:** **NOT STARTED**.

See [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) and [TESTING_STATUS.md](TESTING_STATUS.md) for full boundaries.
