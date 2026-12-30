# V107-NETWORK-TEST-RESTORATION-001
## Exact Five-File Network Regression Test Restoration Report

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel`  
**Branch:** `feature/v1.0.7-dev`  
**Source Commit:** `889378c`  
**Final Verdict:** **`PASS — ALL FIVE TEST FILES RESTORED EXACTLY`**  
**Runtime Test Status:** **`NOT RUN — OUTSIDE THIS MISSION`**

---

## 1. Executive Summary

All five previously deleted tracked network test files under `asl-kernel/asl-net/tests/` have been restored **byte-for-byte** from commit `889378c` using per-file `git restore --source=889378c --worktree -- <path>`. No other files, index entries, refs, or backups were modified.

## 2. Authorization and Scope

- Explicitly authorized: restore exactly the 5 deleted test files from `889378c` and verify byte equality, SHA-256, line counts, and test counts.
- Not authorized / not performed: source edits, test logic edits, builds, test runs, QEMU runs, staging, commits, pushes, merges, tags, remote changes, or publication.

## 3. Pre-Restoration Repository State

- Root: `C:/asl-v1.0.7/asl-kernel`
- Branch: `feature/v1.0.7-dev`
- HEAD: `7b661e805c282ee465f80f90a3b352d07d7d4767`
- Staged changes: `0`
- All 5 target paths confirmed absent prior to restoration (`ALL_5_CURRENTLY_ABSENT=True`).

## 4. Exact Restoration Record & 5. Per-File Verification & 6. Test Counts

| Path | Exists | Source Commit | Exact Diff Empty | SHA-256 | Lines | Tests | Verdict |
| :--- | :--- | :--- | :--- | :--- |---:|---:| :--- |
| `asl-kernel/asl-net/tests/protocol_peer_integration.rs` | YES | `889378c` | **TRUE** | `5B5689B41887AE8852339EB53B4BE9980A7E9165FD7595D839D39B6F00BD1EB1` | 135 | 8 | **PASS** |
| `asl-kernel/asl-net/tests/tcp_deterministic_reliability.rs` | YES | `889378c` | **TRUE** | `27402F592169A60A57AFFA4E1841C7DFA12855458B06CEEB87BB1C4F0C4669B2` | 262 | 16 | **PASS** |
| `asl-kernel/asl-net/tests/virtio_ring_invariants.rs` | YES | `889378c` | **TRUE** | `3A5C46870C68AD5637EC4F748AE72D244D94BC1EA9D87A054FDA36BF551653A7` | 20 | 15 | **PASS** |
| `asl-kernel/asl-net/tests/virtio_ring_lifecycle.rs` | YES | `889378c` | **TRUE** | `5F56EDD8DE3B89CD75C0B16F7E37B30722EDD327949B797A30D9D371F1550A73` | 153 | 7 | **PASS** |
| `asl-kernel/asl-net/tests/virtio_tx_queue_safety.rs` | YES | `889378c` | **TRUE** | `EBE0FF6EA9EA0F645E746C46F9655805F66F681601BE715710CE5AD9FF6C9ACF` | 103 | 6 | **PASS** |
| **Total** | **5/5** | **`889378c`** | **5/5** | — | **673** | **52** | **PASS** |

## 7. Regression Coverage Assessment & 8. Static Compatibility

Restoring the 5 files re-establishes the complete 52-test host regression inventory for UDP/ICMP/DHCP/DNS protocol framing, TCP reliability/wraparound/reentrancy, VirtIO ring invariants (`t01–t15`), split-ring lifecycle, and TX/RX queue safety. Execution and runtime compatibility are **`NOT RUN — OUTSIDE THIS MISSION`**.

## 9. Final Git Working-Tree Status & 10. Unexpected Changes

- `STAGED_AFTER=0`
- `DELETED_NET_TESTS_AFTER=0`
- No unexpected changes, no blockers.

## 11. Preservation Attestation

- Exactly five approved test files restored from `889378c`.
- Production source, Cargo manifests/lockfiles, `README.md`, `RELEASE_NOTES_V1.0.7.md`, `SHA256SUMS.txt`, binaries, ISOs, screenshots, and `*.bak.*` files: **UNMODIFIED**.
- Builds, tests, QEMU sessions, staging, commits, pushes, merges, tags, remote changes, publication: **NONE**.
- Canonical `C:\asl`: **UNTOUCHED (READ-ONLY)**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- OCHD work: **PAUSED**.
- Exact `4 MB` RAM baseline: **PRESERVED**.
