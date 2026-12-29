# ASL Kernel v1.0.5 — Release Evidence Index

**Capture Date:** 2026-12-26  
**Workspace:** `C:\asl-v1.0.5` | **Branch:** `feat/v1.0.5-priority1` | **HEAD:** `fed74593ea86affd4dc54ada16890cc5640f7bb8`  
**Retained ISO:** `artifacts/phase-2.10.19/asl-v1.0.5-phase-2.10.19.iso` (`5,632,000` bytes)  
**ISO SHA-256:** `9F9E3A4587EB686885F8EE7F24B85E696F0410CCE7E7E3F5B8748AC04182E542` (**VERIFIED**)  
**QEMU:** `QEMU emulator version 10.2.50 (v10.2.0-14086-g840320663e)`  
**QEMU Args:** `-cdrom <iso> -m 256M -display none -serial file:...\serial.log -netdev user,id=n1 -device virtio-net-pci,netdev=n1,disable-modern=on`

## Evidence Inventory
| File | Category | What It Demonstrates | Verification Status | Limitations |
|---|---|---|---|---|
| `artifacts/release-evidence-v1.0.5/serial.log` | Boot / Runtime / Telemetry | Full cold boot (`M0..M6`), APIC timer, PCI (6 devices), VirtIO-Net legacy init, ARP TX/RX (`10.0.2.2`), static IPv4 (`10.0.2.15/24`), TCP `SYN SENT`, `PRE_WAIT`/`POST_WAIT` telemetry (`if=1`, `apic_irq=2215`, `eoi=2215`, `ticks=2038`, `switches=2038`, `entry=1`, `boot_polls=64`, `rt_polls=1016`, `polls=1079`), VFS/RAMFS, ACPI/MADT, and shell prompt `ASL-KERNEL />_` | **PASS** | Headless (`-display none`); PNG screenshots not captured in headless mode |
| `artifacts/release-evidence-v1.0.5/serial_screenshot_run.log` | Boot / Runtime (QEMU SLIRP) | Supplementary run logging: DNS (`QUERY BUILT`, `UDP TX 10.0.2.3:53`, `UDP RX`, `RESPONSE MATCHED`, `A RECORD RESOLVED: 104.20.23.154`), UDP (`SOCKET BOUND port=53000`, `SOCKET CLOSED`), ICMP (`ECHO REQUEST SENT 10.0.2.2`, `ECHO REPLY RECEIVED`), DHCP (`DISCOVER SENT`, `OFFER RECEIVED 10.0.2.15`, `REQUEST SENT`, `ACK RECEIVED & LEASE BOUND`), TCP (`SYN SENT 10.0.2.2:18080` — **not** a completed TCP connection), and `PRE_WAIT` (`if=1`, `apic_irq=185`, `eoi=185`, `ticks=2`, `switches=2`, `spawn=1`, `entry=1`) | **PASS** | Primary runtime evidence alongside `serial.log`. QEMU SLIRP only (`0` physical hardware devices). Terminated after 13s. |
| `artifacts/release-evidence-v1.0.5/screenshots/boot/asl-v1.0.5-boot.png` | Boot Screenshot (QEMU) | Authentic QEMU monitor `screendump` (1024×768, 6,064 bytes, SHA-256 `BE98EA674F85B3177872566427E9D612D109532BC66C98994F61E84066687CF2`) | **PASS** | Captured at `t=3s` from retained ISO. **Identical framebuffer content/hash** to `asl-v1.0.5-runtime.png`. |
| `artifacts/release-evidence-v1.0.5/screenshots/runtime/asl-v1.0.5-runtime.png` | Runtime Screenshot (QEMU) | Authentic QEMU monitor `screendump` (1024×768, 6,064 bytes, SHA-256 `BE98EA674F85B3177872566427E9D612D109532BC66C98994F61E84066687CF2`) | **PASS** | Captured at `t=13s`. **Identical framebuffer content/hash** to `asl-v1.0.5-boot.png`; does not show a different visual state. |

## Telemetry Reconciliation (`64 + 1016 = 1080` vs `polls=1079`)
- `asl-kernel/asl-kernel-core/src/lib.rs:2970–2972`: boot-probe loop calls `net_runtime::poll_once(8)` and then **unconditionally** increments `BOOT_PROBE_POLL_COUNT`.
- `asl-kernel/asl-kernel-core/src/lib.rs:6196–6197`: `net_runtime_task_entry()` calls `poll_once(8)` and then **unconditionally** increments `RUNTIME_TASK_POLL_COUNT`.
- `asl-kernel/asl-kernel-core/src/lib.rs:5966–5973`: `poll_once()` checks `POLL_IN_PROGRESS.compare_exchange(false, true, ...)` (`PollReentrancyGuard`); if a reentrant call occurs, it returns `0` **before** incrementing `POLL_ONCE_COUNT` at line 5973.
- **Source-based explanation:** `BOOT_PROBE_POLL_COUNT + RUNTIME_TASK_POLL_COUNT` (`64 + 1016 = 1080`) counts **caller-side `poll_once()` attempts**, whereas `POLL_ONCE_COUNT` (`1079`) counts calls that pass `PollReentrancyGuard`. This explains the arithmetic difference.
- **Evidence boundary:** No dedicated guard-rejection counter or trace exists in this build, so this is a **source-based explanation** rather than direct measurement of a specific guard-rejection event.

## Historical vs New Telemetry Comparison
| Field | Historical (P2-10.19) | Fresh Capture (This Run) |
|---|---|---|
| `if` | `1` | `1` |
| `apic_irq` | `178 → 2110` | `179 → 2215` |
| `eoi` | `178 → 2110` | `179 → 2215` |
| `ticks` | `2 → 1934` | `2 → 2038` |
| `switches` | `2 → 1934` | `2 → 2038` |
| `spawn` / `entry` | `1 / 1` | `1 / 1` |
| `boot_polls` | `64` | `64` |
| `rt_polls` | `965` | `1016` |
| `polls` (`SNAPSHOT_EMITTED`) | `1029` | `1079` |
