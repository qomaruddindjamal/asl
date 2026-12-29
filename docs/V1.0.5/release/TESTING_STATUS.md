# ASL Kernel v1.0.5 — Testing Status

**Version Status:** `v1.0.5` — **In Development / Not Released**  
**Related Docs:** [EVIDENCE_INDEX.md](../../../artifacts/release-evidence-v1.0.5/EVIDENCE_INDEX.md) | [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md)

## 1. Host-Side Deterministic Tests (`PASS` — Software Scope Only)
Total host regression suite: **105/105 PASS** (does **not** establish QEMU live-wire or physical hardware compliance):
- `tcp_deterministic_reliability`: `16/16 PASS`
- `protocol_peer_integration`: `8/8 PASS`
- `virtio_ring_lifecycle`: `7/7 PASS`
- `virtio_ring_invariants`: `15/15 PASS`
- `virtio_tx_queue_safety`: `6/6 PASS`
- `asl-net --lib`: `35/35 PASS`
- `asl-sched`: `18/18 PASS`

## 2. QEMU Boot & Runtime Evidence (`PASS` — Retained Phase 2.10.19 ISO)
- **ISO:** `artifacts/phase-2.10.19/asl-v1.0.5-phase-2.10.19.iso` (`9F9E3A4587EB686885F8EE7F24B85E696F0410CCE7E7E3F5B8748AC04182E542`)
- **Primary Evidence:** `artifacts/release-evidence-v1.0.5/serial.log` and `serial_screenshot_run.log`
  - Cold boot `M0..M6`, APIC timer, PCI discovery (6 devices), VirtIO-Net legacy init, VFS/RAMFS, ACPI/MADT, shell prompt `ASL-KERNEL />_`.
  - Scheduler telemetry (`serial.log`): `if=1`, `apic_irq=2215`, `eoi=2215`, `ticks=2038`, `switches=2038`, `spawn=1`, `entry=1`, `boot_polls=64`, `rt_polls=1016`, `polls=1079`.
  - Telemetry reconciliation (`64 + 1016 = 1080` attempts vs `1079` entered polls) is documented as a **source-based explanation** (`PollReentrancyGuard` in `lib.rs:5966–5973`); no dedicated guard-rejection counter exists.
- **Screenshots:** `asl-v1.0.5-boot.png` and `asl-v1.0.5-runtime.png` (`1024×768`, `6,064` bytes, identical SHA-256 `BE98EA674F85B3177872566427E9D612D109532BC66C98994F61E84066687CF2`).

## 3. Protocol-Level Status Matrix
| Subsystem | Host Tests | Live QEMU SLIRP (`serial_screenshot_run.log`) | Overall Status |
|---|---|---|---|
| **TCP** | PASS | `SYN SENT (10.0.2.2:18080)` logged (not a completed TCP connection in that run) | **PARTIAL** |
| **UDP** | PASS | Socket bound (`port=53000`) & closed logged | **PARTIAL** |
| **ICMP** | PASS | Echo Request/Reply with `10.0.2.2` logged | **PARTIAL** |
| **DHCP** | PASS | `DISCOVER` → `OFFER` → `REQUEST` → `ACK` / lease bound logged | **PARTIAL** |
| **DNS** | PASS | Query (`10.0.2.3:53`), RX, match, `104.20.23.154` logged | **PARTIAL** |
| **Driver Reliability (VirtIO-Net)** | PASS | Legacy init, ARP TX/RX (`10.0.2.2`) logged | **PARTIAL** |
| **Network Security** | PASS (local checks) | Live fuzzing not completed | **PARTIAL** |

## 4. Physical Hardware Validation
- **Status:** **NOT STARTED** (`0` physical devices tested).
- **COM1 Diagnostics:** **PAUSED** (carried from `v1.0.4`).
