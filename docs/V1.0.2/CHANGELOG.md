# Changelog — V1.0.2
## Added
- Baseline `v1.0.2` kernel, storage, and shell subsystems (VERIFIED via `git tag v1.0.2`).
## Changed
- UNKNOWN (no pre-V1.0.3 granular diff audited).
## Fixed
- UNKNOWN
## Removed
- None
## Security
- 334 `unsafe` occurrences across workspace (160 in `asl-kernel-core`).
## Performance
- UNKNOWN
## Tests
- 266 unit tests PASS (`cargo test --workspace --lib`).
## Known Issues
- 13 crates had 0 unit tests; `asl-kernel-core/src/lib.rs` was 5,126 LoC.
## Deferred
- Ring 3 ELF64, NVMe, VirtIO, SMP, Installer deferred to V1.0.3+.
