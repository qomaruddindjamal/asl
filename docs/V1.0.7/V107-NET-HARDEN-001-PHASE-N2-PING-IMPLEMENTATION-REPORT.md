# V107-NET-HARDEN-001 — Phase N.2: Cockpit Shell ICMP Ping Implementation Report

**Mission:** `V107-NET-HARDEN-001` / Phase N.2  
**Target Version:** ASL Kernel v1.0.7  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Summary

Minimal ICMP `ping` command support has been implemented in the ASL Kernel v1.0.7 Cockpit Shell without modifying `asl-cockpit-shell` (UI, font, prompt, cursor, and keyboard navigation remain FROZEN and untouched):

- **`asl-net/src/icmp.rs`**: Added `PingMode`, `PingCommand`, `parse_ipv4_str`, `parse_ping_command`, `is_ping_stop_byte` (`CTRL+X = 0x18`, `CTRL+C = 0x03`), `PingStats` (O(1) bounded memory), and `v107_ping_tests`.
- **`asl-kernel-core/src/lib.rs`**: Intercepted `ping` / `ping ...` inside `LineOutcome::NotCanonical` and implemented `run_shell_ping(args, out, keyboard)` using real VirtIO-Net TX/RX (`virtio_net_boot`), ARP next-hop resolution (`10.0.2.15/24`, gateway `10.0.2.2`), stack-allocated Ethernet/IPv4/ICMP Echo Request frames (zero heap allocation), RFC 1071 checksums, cooperative `CTRL+X`/`CTRL+C` stop polling, and bounded O(1) statistics.

## 2. Verification Results

| Check | Status | Details |
|---|---|---|
| `cargo test --package asl-net` | **VERIFIED-ON-HOST** | `94/94 PASS` (`42` lib + `8` protocol_peer + `16` tcp_deterministic + `15` virtio_ring_invariants + `7` virtio_ring_lifecycle + `6` virtio_tx_queue_safety) |
| `cargo check --package asl-net --target x86_64-unknown-none` | **VERIFIED-ON-HOST** | PASS (0 errors) |
| `cargo check --package asl-kernel-core --target x86_64-unknown-none` | **VERIFIED-ON-HOST** | PASS (0 errors) |
| `cargo test --package asl-kernel-core --lib` | **VERIFIED-ON-HOST** | `37/37 PASS` |
| ISO Build (`build_kernel.ps1 -Action iso`) | **PASS** | `asl-core-kernel-v1.0.7-net-n2-test.iso` (`4,810,752 bytes`, SHA-256 `079B0CCBEDDC65AD90892B373726DC00C234B04ECEC258F06E87DD79214EFF4D`) |
| QEMU `q35 -m 4M` Boot Smoke Test | **VERIFIED-ON-VM** | VirtIO-Net `00:2.0`, ARP TX/RX (`10.0.2.2`), static IPv4 `10.0.2.15/24`, DNS A-record, ICMP echo request/reply, DHCP ACK |
| Cockpit Shell `ping` Visual Acceptance | **NOT TESTED** | Awaiting user interactive run in QEMU |

## 3. Protected Artifacts

- `target\asl-core-kernel-v1.0.7-ahci-g-test.iso`: preserved (not overwritten)
- `asl-cockpit-shell`: untouched (49/49 PASS, FROZEN)
- `C:\asl`: untouched (READ-ONLY)
- `C:\mitranet`: never accessed

## 4. User Visual Acceptance Command

Run in PowerShell to inspect and test interactively:

```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 4M -vga std -boot order=d -cdrom "C:\asl-v1.0.7\asl-kernel\asl-kernel\target\asl-core-kernel-v1.0.7-net-n2-test.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Suggested Cockpit Shell commands:
- `ping 10.0.2.2` (QEMU virtual user-mode gateway — **not** a physical LAN gateway)
- `ping 8.8.8.8` (external internet target via QEMU SLIRP NAT)
- `ping -c 20 8.8.8.8`
- `ping -t 8.8.8.8` (stop with `CTRL+X` or `CTRL+C`)
