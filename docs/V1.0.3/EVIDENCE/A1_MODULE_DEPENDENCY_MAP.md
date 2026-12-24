# A1 MODULE DEPENDENCY MAP (`asl-kernel-core`)
**Mission ID:** `ASL-V103-MA1-PREFLIGHT-004`

---

## 1. Acyclic Module Dependency Graph
```
lib.rs (AslAvionicsKernel, re-exports)
 ├── serial.rs        (depends on: core::arch)
 ├── arch_x86.rs      (depends on: core::arch)
 ├── console.rs       (depends on: serial)
 ├── fault.rs         (depends on: serial, asl_hal::x86_fault, asl_bootloader)
 ├── shell_host.rs    (depends on: console, serial, asl_storage, asl_cockpit_shell)
 ├── gate3d_suite.rs  (depends on: serial, asl_sched, asl_hal)
 ├── m33_suite.rs     (depends on: serial, asl_memory, asl_hal)
 └── tests.rs         (#[cfg(test)], depends on: all internal modules)
```

## 2. Circular Dependency Prevention
- `serial.rs` and `arch_x86.rs` are leaf modules with **zero** internal sibling dependencies.
- `fault.rs` only depends on `serial.rs` (never on `shell_host.rs`, `gate3d_suite.rs`, or `m33_suite.rs`).
- `lib.rs` orchestrates `boot_and_run` by calling into `console`, `fault`, `shell_host`, `gate3d_suite`, and `m33_suite`.
