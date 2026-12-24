# ALL 13 CRATES SOURCE INVENTORY
**Mission ID:** `ASL-V103-MA1-READINESS-005`  
**Workspace:** `C:\asl\asl-kernel`

---

| # | Crate | Type | LoC | Tests | Public APIs | Integration Status |
|---|---|---|---|---|---|---|
| 1 | `asl-kernel-bin` | Binary (`test=false`) | 606 (494 `main.rs`) | 0 (by config) | `LimineBaseRevision`, `LimineMemmapRequest`, `LimineFramebufferRequest`, `LimineHHDMRequest` | **Integrated** (Entrypoint) |
| 2 | `asl-nano` | Library | 120 | 0 | `AslNanoKernel`, `NanoTaskControlBlock`, `TaskState`, `MAX_NANO_TASKS` | Unlinked in `asl-kernel-core` |
| 3 | `asl-tcam` | Library | 103 | 0 | `HardwareTcamEngine`, `TcamRuleEntry`, `TcamAction` | Unlinked |
| 4 | `asl-s390x-mainframe` | Library | 100 | 0 | `MainframeChannelIoController`, `ChannelCommandWord`, `StorageKey` | Unlinked |
| 5 | `asl-undi-npu` | Library | 100 | 0 | `UnifiedNeuralDriverInterface`, `NpuInferenceCommand`, `NeuralTensorDescriptor` | Unlinked |
| 6 | `asl-legacy-sandbox` | Library | 97 | 0 | `SandboxedLegacyContainer`, `VintageCpuState`, `VintageCpuFamily` | Unlinked |
| 7 | `asl-mpu` | Library | 97 | 0 | `HardwareMpuController`, `MpuRegionConfig`, `MpuAccessPermission` | Unlinked |
| 8 | `asl-do178c-cert` | Library | 89 | 0 | `Do178cCertificationHarness`, `SafetyRequirementTrace`, `DesignAssuranceLevel` | Unlinked |
| 9 | `asl-gpu-uvm` | Library | 85 | 0 | `UnifiedVirtualMemoryManager`, `UvmPageDescriptor`, `MemoryResidency` | Unlinked |
| 10 | `asl-fleet-regression` | Library | 78 | 0 | `FleetRegressionEngine`, `ArchitectureTestRecord`, `RegressionResult` | Unlinked |
| 11 | `asl-automotive-asil` | Library | 75 | 0 | `DualCoreLockstepMonitor`, `CanFdFrame`, `LockstepStatus` | Unlinked |
| 12 | `asl-olt-carrier` | Library | 68 | 0 | `DynamicBandwidthAllocationEngine`, `OntBandwidthGrant` | Unlinked |
| 13 | `asl-power10-loongson` | Library | 65 | 0 | `LoongArchLbtEngine`, `Power10MmaAccumulator`, `LbtTargetArchitecture` | Unlinked |
