# ASL Kernel v1.0.5 — Known Limitations

**Version Status:** `v1.0.5` — **In Development / Not Released**

## Protocol & Network Limitations
- **TCP:** Live packet-drop retransmission, out-of-order segment recovery under real wire loss, and full RFC 9293 conformance are not proven on physical networks. In `serial_screenshot_run.log`, only `SYN SENT (10.0.2.2:18080)` was logged (not a completed connection).
- **UDP:** External application reply validation beyond local QEMU SLIRP/host harnesses is incomplete.
- **ICMP:** External Echo Reply validation beyond QEMU SLIRP gateway (`10.0.2.2`) is not completed.
- **DHCP:** Live lease exchange validation is limited to QEMU SLIRP; physical router/DHCP-server interoperability is unverified.
- **DNS:** Live resolution validation is limited to QEMU SLIRP (`10.0.2.3:53`); general public resolver/network interoperability is unverified.

## Driver, Hardware & Security Limitations
- **Physical DMA/MMIO/IRQ validation:** Not completed.
- **Live security fuzzing:** Not completed.
- **Physical hardware testing:** **NOT STARTED** (`0` physical devices tested).
- **COM1 serial diagnostics:** **PAUSED** (carried over from `v1.0.4`).
- **Telemetry guard-rejection counter:** No dedicated counter records `PollReentrancyGuard` rejections; the `1080` vs `1079` difference in `serial.log` has a source-based explanation only.
- **Screenshots:** `asl-v1.0.5-boot.png` and `asl-v1.0.5-runtime.png` capture identical framebuffer content (`BE98EA674F85B3177872566427E9D612D109532BC66C98994F61E84066687CF2`).

## Release Artifact & Provenance Note
- The retained ISO (`artifacts/phase-2.10.19/asl-v1.0.5-phase-2.10.19.iso`, copied to `asl-core-kernel-v1.0.5.iso`) was built during Phase 2.10.19 from `fed7459` + uncommitted working-tree changes — **not** from a clean tagged commit.

## Deferred to v1.0.6 Backlog
The following unfinished/non-critical items are frozen out of `v1.0.5` and deferred to `v1.0.6`:
- TCP functionality improvements (live packet-drop retransmission, out-of-order recovery under real wire loss, full RFC 9293 conformance).
- Live network security fuzzing.
- Physical hardware boot/runtime/DMA/MMIO/IRQ testing (`0` devices tested in `v1.0.5`).
- COM1 serial diagnostics (currently **PAUSED**).
- Dedicated `PollReentrancyGuard` rejection counter instrumentation.
- Remaining non-critical `PARTIAL` and `NOT STARTED` validation tests.
