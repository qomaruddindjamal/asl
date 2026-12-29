# ASL Kernel v1.0.5 — Build Guide

**Version Status:** `v1.0.5` — **In Development / Not Released**  
**Workspace:** `C:\asl-v1.0.5` | **Target:** `x86_64-unknown-none` (Limine bootloader)

> **Note:** Build validation is separate from runtime validation and physical hardware validation. Do **not** assume a clean build proves QEMU or bare-metal correctness.

## Prerequisites (Verified Environment)
- Rust toolchain with `x86_64-unknown-none` target (`cargo`)
- PowerShell (`scripts/build_kernel.ps1`)
- QEMU (`qemu-system-x86_64.exe`, observed version `10.2.50 (v10.2.0-14086-g840320663e)`) for optional local emulation

## Host-Side Regression Commands
Run from `C:\asl-v1.0.5\asl-kernel`:
```powershell
cargo test -p asl-sched
cargo test -p asl-net --lib
cargo test -p asl-net --test tcp_deterministic_reliability
cargo test -p asl-net --test protocol_peer_integration
cargo test -p asl-net --test virtio_ring_lifecycle
cargo test -p asl-net --test virtio_ring_invariants
cargo test -p asl-net --test virtio_tx_queue_safety
```

## Checksum Verification (Windows PowerShell)
Verify the retained Phase 2.10.19 ISO:
```powershell
Get-FileHash -Algorithm SHA256 C:\asl-v1.0.5\artifacts\phase-2.10.19\asl-v1.0.5-phase-2.10.19.iso
# Expected: 9F9E3A4587EB686885F8EE7F24B85E696F0410CCE7E7E3F5B8748AC04182E542
```

## Retained ISO & Official Distribution Packaging Note
No new ISO build, rename, or copy is executed during documentation finalization. The retained source artifact `artifacts/phase-2.10.19/asl-v1.0.5-phase-2.10.19.iso` was staged during Phase 2.10.19 and is tracked in [SHA256SUMS.distribution](../../../artifacts/release-evidence-v1.0.5/SHA256SUMS.distribution).

When a **separately authorized** packaging operation is performed:
- Name the distribution file exactly: `asl-core-kernel-v1.0.5.iso`
- Intended GitHub Release asset URL: `https://github.com/qomaruddindjamal/asl/releases/download/v1.0.5/asl-core-kernel-v1.0.5.iso` (**NOT YET PUBLISHED**)
- Verify SHA-256 after copying against `9F9E3A4587EB686885F8EE7F24B85E696F0410CCE7E7E3F5B8748AC04182E542` (renaming/copying does not produce a new build).
