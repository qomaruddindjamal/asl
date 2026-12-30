# V107-NETWORK-REGRESSION-VERIFICATION-001
## Compilation and Execution Verification of Five Restored Network Test Targets

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (crate workspace `C:\asl-v1.0.7\asl-kernel\asl-kernel`)  
**Branch:** `feature/v1.0.7-dev`  
**Toolchain:** `rustc 1.99.0 (b940084d7 2026-09-28)` / `cargo 1.99.0 (5f94df478 2026-08-27)`  
**Final Verdict:** **`PASS — ALL FIVE NETWORK TEST TARGETS PASSED`**

| Category | Status |
| :--- | :--- |
| Source identity | **PASS** (5/5 SHA-256 match restoration report) |
| Compilation | **PASS** (0 errors; 1 pre-existing `unused_assignments` warning in `asl-net\src\dns.rs:98`) |
| Runtime test execution | **PASS** (`52/52` passed, `0` failed, `0` ignored, `0` filtered) |
| Regression coverage | **VERIFIED** |
| Production source preservation | **PASS** |
| Cargo configuration preservation | **PASS** |
| Git integrity | **PASS** (no staging, commits, or mutations) |

---

## 1. Executive Summary

All five restored network integration test targets in `asl-net` compiled and executed cleanly with `EXIT_CODE=0`, passing **52 out of 52 tests** (`0 failed, 0 ignored, 0 filtered`). No source files, test files, Cargo manifests, lockfiles, documentation, or protected artifacts were modified.

## 2. File Identity Verification (Pre-Test)

All five restored files matched their exact SHA-256 hashes from `V107_NETWORK_TEST_RESTORATION_001_REPORT.md`:

| File | SHA-256 | Match |
| :--- | :--- | :--- |
| `asl-net\tests\protocol_peer_integration.rs` | `5B5689B41887AE8852339EB53B4BE9980A7E9165FD7595D839D39B6F00BD1EB1` | **TRUE** |
| `asl-net\tests\tcp_deterministic_reliability.rs` | `27402F592169A60A57AFFA4E1841C7DFA12855458B06CEEB87BB1C4F0C4669B2` | **TRUE** |
| `asl-net\tests\virtio_ring_invariants.rs` | `3A5C46870C68AD5637EC4F748AE72D244D94BC1EA9D87A054FDA36BF551653A7` | **TRUE** |
| `asl-net\tests\virtio_ring_lifecycle.rs` | `5F56EDD8DE3B89CD75C0B16F7E37B30722EDD327949B797A30D9D371F1550A73` | **TRUE** |
| `asl-net\tests\virtio_tx_queue_safety.rs` | `EBE0FF6EA9EA0F645E746C46F9655805F66F681601BE715710CE5AD9FF6C9ACF` | **TRUE** |

## 3. Targeted Test Execution Results

Executed from `C:\asl-v1.0.7\asl-kernel\asl-kernel` via `cargo test -p asl-net --test <target>`:

| Target | Expected | Discovered | Passed | Failed | Ignored | Filtered | Exit Code | Status |
| :--- |---:|---:|---:|---:|---:|---:|---:| :--- |
| `protocol_peer_integration` | 8 | 8 | 8 | 0 | 0 | 0 | 0 | **PASS** |
| `tcp_deterministic_reliability` | 16 | 16 | 16 | 0 | 0 | 0 | 0 | **PASS** |
| `virtio_ring_invariants` | 15 | 15 | 15 | 0 | 0 | 0 | 0 | **PASS** |
| `virtio_ring_lifecycle` | 7 | 7 | 7 | 0 | 0 | 0 | 0 | **PASS** |
| `virtio_tx_queue_safety` | 6 | 6 | 6 | 0 | 0 | 0 | 0 | **PASS** |
| **Total** | **52** | **52** | **52** | **0** | **0** | **0** | **0** | **PASS** |

*Note:* Cargo output showed `Running validation\<target>.rs` for the `asl-net` integration test targets; all 52 tests ran and passed without error. One pre-existing warning was emitted (`unused_assignments` for `jumps` at `asl-net\src\dns.rs:98`).

## 4. Preservation Attestation

- No test source, production source, Cargo manifest, lockfile, README, Release Notes, `SHA256SUMS.txt`, binary, ISO, or screenshot was modified.
- No `cargo clean`, QEMU session, or external network access occurred.
- No Git staging, commit, push, merge, rebase, fetch, tag, or remote configuration change occurred.
- Canonical `C:\asl` untouched; forbidden `C:\mitranet` not accessed; OCHD paused; exact `4 MB` RAM baseline preserved.

## 5. Recommended Next Operation

Wait for explicit user review and authorization before any release ISO confirmation, screenshot capture, GitHub remote setup, commit, push, merge, tag, or publication.
