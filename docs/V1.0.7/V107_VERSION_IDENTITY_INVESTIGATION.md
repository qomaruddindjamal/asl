# V107 Version Identity Investigation (`V107-VERSION-IDENTITY-001`)

**Workspace:** `C:\asl-v1.0.7\asl-kernel`  
**Mode:** READ-ONLY Investigation  
**Date:** 2026-12-29

## 1. Root Cause
The stale `v1.0.6` version display in the boot banner and Cockpit Shell is caused by a **single stale `Cargo.toml` metadata field** — NOT a stale binary or stale ISO.

## 2. Responsible File & Line
- `asl-kernel/asl-cockpit-shell/Cargo.toml` **line 3**: `version = "1.0.6"`

No other `Cargo.toml` or `src/*.rs` file in `asl-kernel/` hardcodes `1.0.6` (`Select-String` returned exactly 1 match).

## 3. Binary Provenance
- The `v1.0.7` test ISO (`asl-core-kernel-v1.0.7-prompt-test.iso`, `SHA256: E13B1A6FFCE88F0C9FCB3F45D46C7BB6A5DA9D133E4BD7C10A3566816DB9C26D`) was freshly compiled from `C:\asl-v1.0.7\asl-kernel` (confirmed by the new `ASL-KERNEL>_` prompt appearing in the 4 MB serial log).
- Because `asl-cockpit-shell` uses single-source release identity (`CARGO_PKG_VERSION`), the compiled binary accurately printed `v1.0.6`.

## 4. Recommended Minimal Fix (After User Approval)
1. Update `asl-kernel/asl-cockpit-shell/Cargo.toml` line 3 from `version = "1.0.6"` to `version = "1.0.7"`.
2. Re-run regression tests:
   - `cargo test --package asl-cockpit-shell --lib` (verify `test_release_identity_single_source`)
   - `cargo test --package asl-kernel-core --lib`
   - `cargo check --package asl-kernel-core --target x86_64-unknown-none`
3. Rebuild the `v1.0.7` test ISO and verify `ASL Kernel v1.0.7` + `ASL-KERNEL>_` on QEMU `q35` `-m 4M`.

## 5. Compatibility Impact
- Low risk; single-source constant update. Keep Primary Kernel, Cockpit Shell, and Secondary Kernel synced during `v1.0.7` release readiness.

## 6. Preservation Confirmation
- No source code modified, no binary/ISO rebuilt, `C:\asl` untouched, `C:\mitranet` not accessed, no Git write operations.
