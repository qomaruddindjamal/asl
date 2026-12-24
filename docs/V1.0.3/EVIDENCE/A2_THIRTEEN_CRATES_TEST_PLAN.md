# A2 THIRTEEN CRATES TEST PLAN
**Mission ID:** `ASL-V103-MA1-PREFLIGHT-004`  
**Workspace:** `C:\asl\asl-kernel`

---

## 1. Classification & Action Plan

| Crate | LoC | Status | Recommendation | Meaningful Test Cases (>=3) |
|---|---|---|---|---|
| `asl-kernel-bin` | 494 | Active Binary (`test = false`) | **Keep Active** (enable lib/unit tests for Limine handover parsing) | 1. Limine memmap tag parsing; 2. HHDM offset validation; 3. Framebuffer descriptor bounds. |
| `asl-nano` | 120 | Skeleton | **Keep Active** (future Cortex-M/MPU) | 1. `AslNanoKernel` task registration; 2. `MAX_NANO_TASKS` overflow rejection; 3. `TaskState` transitions. |
| `asl-mpu` | 97 | Skeleton | **Keep Active** (future no-MMU) | 1. `HardwareMpuController` region add; 2. `MAX_HARDWARE_MPU_REGIONS` limit; 3. Overlap/permission validation. |
| `asl-do178c-cert` | 89 | Skeleton | **Integrate / Keep** | 1. `Do178cCertificationHarness` requirement trace; 2. `MAX_SAFETY_REQUIREMENTS` bound; 3. DAL-A level check. |
| `asl-tcam` | 103 | Skeleton | **Defer / Archive (V2.0)** | Do not write dummy tests; if kept, test `HardwareTcamEngine` rule insert, capacity limit, lookup. |
| `asl-undi-npu` | 100 | Skeleton | **Defer / Archive (V2.0)** | If kept: `UnifiedNeuralDriverInterface` queue push, `MAX_NPU_QUEUED_COMMANDS` bound, tensor descriptor validation. |
| `asl-s390x-mainframe` | 100 | Skeleton | **Archive (V2.0)** | Not realistic for V1.0.3; recommend archiving from active workspace. |
| `asl-power10-loongson` | 65 | Skeleton | **Archive (V2.0)** | Not realistic for V1.0.3; recommend archiving. |
| `asl-legacy-sandbox` | 97 | Skeleton | **Archive (V2.0)** | 16-bit vintage CPU sandbox; defer to V2.0. |
| `asl-gpu-uvm` | 85 | Skeleton | **Archive (V2.0)** | No GPU driver exists; defer to V2.0. |
| `asl-fleet-regression` | 78 | Skeleton | **Archive (V2.0)** | 150-arch tracker; defer to V2.0. |
| `asl-automotive-asil` | 75 | Skeleton | **Archive (V2.0)** | No lockstep hardware; defer to V2.0. |
| `asl-olt-carrier` | 68 | Skeleton | **Archive (V2.0)** | No GPON/OLT hardware; defer to V2.0. |

*Note: Per governance rules, no crate will be archived or deleted without explicit owner approval.*
