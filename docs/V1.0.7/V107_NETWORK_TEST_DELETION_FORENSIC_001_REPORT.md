# V107-NETWORK-TEST-DELETION-FORENSIC-001
## Forensic Audit of Deleted Network Tests, Release ISO Identity & Visual Evidence

**Project:** ASL Kernel v1.0.7 — Microkernel  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Mission Type:** STRICT READ-ONLY — FORENSIC INVESTIGATION  
**RAM Baseline:** EXACTLY 4 MB (`-m 4M`)  
**Final Verdict:** **`BLOCKED — REGRESSION COVERAGE AT RISK`**

| Area | Status |
| :--- | :--- |
| **Five deleted test files** | **RESTORE RECOMMENDED (5/5)** |
| **Network regression coverage** | **AT RISK (52 host tests deleted in working tree)** |
| **Release ISO identity** | **`RELEASE ISO IDENTITY NOT YET APPROVED`** (baseline test ISO verified, naming/release approval pending) |
| **Screenshot evidence readiness** | **PENDING** (no v1.0.7 PNG screenshots found in repo; only historical v1.0.5/v1.0.6) |
| **SHA-256 integrity** | **PASS (`ALL_VERIFIED=True` for all 4 entries in `SHA256SUMS.txt`)** |
| **Git integration readiness** | **BLOCKED** (`origin` points to `C:\asl`; 5 test deletions unresolved) |
| **v1.0.8 regression baseline readiness** | **PARTIAL** (restore 5 test files first) |

---

## 1. Executive Summary

Read-only forensic inspection of the 5 deleted tracked files under `asl-kernel/asl-net/tests/` (`673` lines total, last committed in `889378c` — `release(v1.0.5): finalize kernel release source and evidence`) confirms they contain **52 active, high-value regression tests** for protocol parsing, TCP reliability, VirtIO split-ring invariants, ring lifecycle, and TX/RX queue safety. **All 5 files receive the verdict `RESTORE RECOMMENDED`.**

No files were restored, edited, built, deleted, or committed.

---

## 2. Five-File Historical Investigation & 3. Per-File Verdicts

| # | Path | Lines | Last Commit | Tests at HEAD | Verdict | Technical Justification |
| :-: | :--- |---:| :--- |---:| :--- | :--- |
| 1 | `asl-kernel/asl-net/tests/protocol_peer_integration.rs` | 135 | `889378c` | 8 | **`RESTORE RECOMMENDED`** | Covers UDP/ICMP roundtrip, truncated/invalid-checksum rejection, DHCP framing/short-buffer rejection, DNS TXID mismatch & loop guard. |
| 2 | `asl-kernel/asl-net/tests/tcp_deterministic_reliability.rs` | 262 | `889378c` | 16 | **`RESTORE RECOMMENDED`** | Covers 3-way handshake, FIN close, seq wraparound, RTT/RTO, reentrancy guard, out-of-order segments, duplicate SYN-ACK/ACK, RX window exhaustion, stale handle safety. |
| 3 | `asl-kernel/asl-net/tests/virtio_ring_invariants.rs` | 20 | `889378c` | 15 (`t01–t15`) | **`RESTORE RECOMMENDED`** | Covers `next_ring_slot` wraparound (`0..u16::MAX`) and `validate_rx_completion` bounds/overflow rejection. |
| 4 | `asl-kernel/asl-net/tests/virtio_ring_lifecycle.rs` | 153 | `889378c` | 7 | **`RESTORE RECOMMENDED`** | Covers RX/TX lifecycle, invalid transitions, out-of-order completion, zero-len TX, full used ring, u16 wraparound, zero-mutation on rejected ops. |
| 5 | `asl-kernel/asl-net/tests/virtio_tx_queue_safety.rs` | 103 | `889378c` | 6 | **`RESTORE RECOMMENDED`** | Covers TX 17th-slot rejection/recovery, repeated fill/drain cycles, RX 16-frame preservation, FIFO ordering, small-buffer ownership safety. |

---

## 4. Network Regression Coverage Matrix & 5. Coverage Gaps

- **Runtime evidence preserved:** `V107-NET-RUNTIME-STABILITY-VALIDATION-001-REPORT.md` confirms live VirtIO-Net, ARP, ICMP, and queue ownership on QEMU.
- **Gap created by deletion:** Removing the 5 files drops **52 deterministic host-side unit/integration tests** (boundary conditions, wraparound, fuzz/malformed rejection, exhaustion recovery) that runtime smoke tests alone do not replace.

---

## 6. ISO Identity & 7. Production vs Diagnostic Classification

- **Path:** `asl-kernel/target/asl-core-kernel-v1.0.7-ring3-reloc-fix-test.iso`
- **Size / SHA-256:** `4,823,040 B` / `712201A8B7436095E00775B59F7E70A50388EFF7A705EA4C7497969476169B0B` (**MATCHES `SHA256SUMS.txt`**)
- **Status:** **`RELEASE ISO IDENTITY NOT YET APPROVED`** — filename carries `-ring3-reloc-fix-test.iso`; user decision is required on whether this ISO is approved as the official v1.0.7 release ISO.
- **Distinct from:** M032 Production Primary ELF, M036 Production `BOOTX64.efi`, Secondary ELF (`41,528 B`), M038 diagnostic `BOOTX64.efi` (`C3D60DC3...B886`), and original OVMF VARS (`5D2AC383...5D1E`).

---

## 8. Existing Screenshot Inventory & 9. User-Verification Status

- **v1.0.7 PNG screenshots in repo:** **NONE found.**
- **Historical PNGs found (do NOT reuse for v1.0.7):** `artifacts/release-evidence-v1.0.5/screenshots/...`, `asl-kernel/docs/V1.0.6/RELEASE/assets/ASL_V1.0.6_*.png`, and `Analysis/reports/*.png`.
- **v1.0.7 User-Verification Gate:** Primary (**PENDING**), Secondary (**PENDING**), Recovery (**PENDING screenshot archive**).

---

## 10. Future Release Asset Integrity Policy & 11. Checksum Results

All 4 entries in `SHA256SUMS.txt` match disk bytes (`ALL_VERIFIED=True` in `V107_RELEASE_DOCS_AND_MANIFEST_001_REPORT.md`). Future packaging must recalculate hashes from final packaged files, exclude M038 diagnostic artifacts and original OVMF VARS, and never substitute old screenshots for new v1.0.7 captures.

---

## 12. Outstanding Git Integration Risks

- **`origin` remote points to `C:\asl`** (canonical READ-ONLY — **never push to `origin`**).
- `feature/v1.0.7-dev` has no upstream; GitHub remote state unverified.
- Untracked `*.bak.*` files must be excluded from any future commit.
- LF → CRLF warnings on 11 modified files.

---

## 13. Recommended Next Operation

With explicit user approval:
1. Restore the 5 deleted `asl-kernel/asl-net/tests/*.rs` files from `HEAD` (`889378c`).
2. Confirm the intended release ISO policy (`-ring3-reloc-fix-test.iso` vs dedicated packaged ISO).
3. Configure the true GitHub remote (never push to `C:\asl`) before any commit/push/merge.

---

## 14. Preservation Attestation

- Source, tests, Cargo, README, Release Notes, `SHA256SUMS.txt`, binaries, ISOs, screenshots, and test evidence: **UNCHANGED**.
- Git index, refs, remotes, commits, pushes, fetches, merges, builds, tests, QEMU sessions: **NONE PERFORMED**.
- Canonical `C:\asl`: **UNTOUCHED (READ-ONLY)**.
- Forbidden `C:\mitranet`: **NOT ACCESSED**.
- OCHD work: **PAUSED**.
- Exact `4 MB` RAM baseline: **PRESERVED**.
