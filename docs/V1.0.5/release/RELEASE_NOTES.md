# ASL Kernel v1.0.5 — Release Notes

**Status:** **In Development / Not Released**  
**Branch:** `feat/v1.0.5-priority1` | **Baseline HEAD:** `fed74593ea86affd4dc54ada16890cc5640f7bb8`  
**Related Docs:** [README.md](../../../README.md) | [CHANGELOG.md](CHANGELOG.md) | [TESTING_STATUS.md](TESTING_STATUS.md) | [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) | [EVIDENCE_INDEX.md](../../../artifacts/release-evidence-v1.0.5/EVIDENCE_INDEX.md)

> **Important:** ASL Kernel `v1.0.5` is **not yet officially released**. Publication requires separate maintainer authorization.

## Retained Artifact Provenance & Official Distribution Name
- **Official Distribution Filename (not yet published):** `asl-core-kernel-v1.0.5.iso`
- **Intended GitHub Release Asset URL:** `https://github.com/qomaruddindjamal/asl/releases/download/v1.0.5/asl-core-kernel-v1.0.5.iso` (**NOT YET PUBLISHED**)
- **Retained Internal Source Artifact:** `artifacts/phase-2.10.19/asl-v1.0.5-phase-2.10.19.iso` (`5,632,000` bytes)
- **SHA-256:** `9F9E3A4587EB686885F8EE7F24B85E696F0410CCE7E7E3F5B8748AC04182E542`
- **Provenance:** Retained **Phase 2.10.19** validation ISO (not a newly built final release ISO; renaming/copying during a future authorized packaging step does **not** produce a new build).
- **Verification:** See [SHA256SUMS.distribution](../../../artifacts/release-evidence-v1.0.5/SHA256SUMS.distribution) (Windows: `Get-FileHash -Algorithm SHA256 <path>`).

## Verified v1.0.5 Improvements (Development Scope)
- **Priority 1:** `MEM-01` (`asl-kernel-bin`, `asl-kernel-core`), `PRIV-01` runtime `IST1` bounds (`asl-hal`), `KERNEL_VERSION` via `CARGO_PKG_VERSION` (`1.0.5`), `SCHED_READY_HINT` + `idle_wait()` (`sti; hlt`), `BuddyAllocator` observability.
- **Priority 2:** `IoBatchQueue` (`asl-storage`), `LockFreeScancodeQueue` (`asl-driver-ps2-keyboard`), integer RFC 6298 `RttEstimator` (`asl-net`), safe `IA32_THERM_STATUS` probe (`asl-hal`).
- **Network & Scheduler Engineering:** Separate `BOOT_PROBE_POLL_COUNT` and `RUNTIME_TASK_POLL_COUNT` telemetry, `PollReentrancyGuard`, VirtIO-Net split-ring lifecycle abstraction and software TX queue safety, and deterministic host test suites (**105/105 PASS** host-side).

## Version Order
1. **v1.0.5** — In Development / Not Released
2. **v1.0.4** — Released
3. **v1.0.3** — Historical Release

## Deferred to v1.0.6 Backlog
Remaining `PARTIAL`, `PAUSED`, and `NOT STARTED` non-critical items (TCP live packet-drop/out-of-order improvements, live security fuzzing, physical hardware testing, COM1 diagnostics, dedicated `PollReentrancyGuard` rejection counter) are frozen out of `v1.0.5` and moved to the **v1.0.6 backlog**. See [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md).

## Key Known Limitations
- **Physical hardware testing:** **NOT STARTED** (`0` physical devices tested).
- **COM1 diagnostics:** **PAUSED** (carried from `v1.0.4`).
- **TCP/UDP/ICMP/DHCP/DNS:** See [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) for live QEMU SLIRP vs host-side boundaries.
- **Screenshots:** `asl-v1.0.5-boot.png` and `asl-v1.0.5-runtime.png` have identical framebuffer content/SHA-256 (`BE98EA67...`); `serial.log` and `serial_screenshot_run.log` are the primary runtime evidence.
