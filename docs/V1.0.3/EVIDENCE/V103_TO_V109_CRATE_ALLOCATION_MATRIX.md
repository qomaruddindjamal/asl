# V1.0.3 TO V1.0.9 CRATE ALLOCATION MATRIX
**Mission ID:** `ASL-V103-MA1-READINESS-005`  
**Policy:** All 13 crates preserved; no V2.0 dumping.

---

| Crate | Target Release | Technical Justification & Prerequisites | Acceptance Criteria |
|---|---|---|---|
| `asl-kernel-bin` | **V1.0.3** | Primary `x86_64` bootable kernel binary. | Release ELF builds with 0 warnings + QEMU cold-boot passes. |
| `asl-do178c-cert` | **V1.0.3** | Tracks requirement traceability for V1.0.3 M-L1 certification. | >= 3 unit tests for `Do178cCertificationHarness` + trace export. |
| `asl-fleet-regression` | **V1.0.3** | Tracks CI/QEMU regression matrix across active targets. | >= 3 unit tests for `FleetRegressionEngine` + CI integration. |
| `asl-mpu` | **V1.0.4** | Requires `asl-hal` no-MMU profile; prepares embedded/MPU targets. | >= 3 unit tests for region overlap/permission enforcement. |
| `asl-nano` | **V1.0.4** | Depends on `asl-mpu` (V1.0.4) for subkernel task isolation. | >= 3 unit tests for `AslNanoKernel` task scheduling & stack bounds. |
| `asl-tcam` | **V1.0.5** | Depends on `M-F1` network subsystem & `asl-pmd` packet pipeline. | >= 3 unit tests + packet classification integration test. |
| `asl-olt-carrier` | **V1.0.5** | Depends on `M-F1` network stack & `asl-ont-gpon` framing. | >= 3 unit tests for DBA bandwidth grant allocation. |
| `asl-gpu-uvm` | **V1.0.6** | Depends on `M-B1` (ELF/Ring 3) & `M-I1` (Graphics/Framebuffer). | >= 3 unit tests for `UnifiedVirtualMemoryManager` residency. |
| `asl-undi-npu` | **V1.0.6** | Depends on `M-D1` PCIe/DMA & `asl-gpu-uvm` memory descriptors. | >= 3 unit tests for `NpuInferenceCommand` queue bounds. |
| `asl-legacy-sandbox` | **V1.0.7** | Depends on `M-B1` Ring 3 isolation & `asl-security-vault`. | >= 3 unit tests for 64 KB flat address space containment. |
| `asl-automotive-asil` | **V1.0.8** | Depends on `M-B2` (SMP dual-core) for lockstep simulation. | >= 3 unit tests for `DualCoreLockstepMonitor` divergence fault. |
| `asl-power10-loongson` | **V1.0.9** | Depends on `M-J1` multi-arch HAL expansion. | >= 3 unit tests + cross-compile check for `loongarch64`/`powerpc64`. |
| `asl-s390x-mainframe` | **V1.0.9** | Depends on `M-J1` multi-arch HAL & QEMU `s390x` harness. | >= 3 unit tests for `MainframeChannelIoController` CCW bounds. |
