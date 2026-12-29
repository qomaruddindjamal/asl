# R&D-12 — Three-Component Regression Matrix

| Component | Crate | Host Test Baseline | Status |
|---|---|---|---|
| **Primary Kernel** | `asl-kernel-core` | **37/37 PASS** (+ `asl-driver-pci` 15/15, `asl-storage` 104/104, `asl-net` 40/40, `asl-sched` 18/18, `asl-hal` 37/37) | **PASS** |
| **ASL Shell** | `asl-cockpit-shell` (`v1.0.6`) | **49/49 PASS** (`test_release_identity_single_source`, `test_docs_command_reference_matches_registry`, `SubsystemDiagSnapshot`) | **PASS** |
| **Secondary Kernel** | `asl-kernel-core-secondary` | **14/14 PASS** (`.asl_secondary` carve-out + `asl_fault_notifier` parity) | **PASS** |
