# V107 Initial Implementation Recommendation

**Mission ID:** `ASL-V107-INIT-01`  
**Recommended First Implementation Item:** **`V107-SHELL-PROMPT-001`**

## Rationale
1. **Zero dependencies** on incomplete subsystems (Ring 3, DMA, USB).
2. **Verified root cause** located in `asl-cockpit-shell/src/lib.rs` lines 41, 50, and 151.
3. **Low risk, high visibility** — establishes clean `v1.0.7` branch workflow (`feature/v1.0.7-dev`), host test suite (`asl-cockpit-shell`), and QEMU visual verification before tackling `V107-RING3-LIVE-001`.

## Testing Strategy for First Implementation
1. Baseline `cargo test --package asl-cockpit-shell --lib`
2. Apply minimal fix for `V107-SHELL-PROMPT-001`
3. Re-run `asl-cockpit-shell` tests (prompt + typing + backspace + enter + history + cursor position)
4. Verify in QEMU `q35` (`VERIFIED-ON-VM`)

**STOP:** No source code changes have been made. Awaiting user evaluation and approval.
