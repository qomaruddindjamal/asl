# V1.X RELEASE DEPENDENCY CRITICAL PATH
**Mission ID:** `ASL-V103-MA1-READINESS-005`

---

## 1. Preserved Milestone Dependencies
- **M-A1:** A1 + A2 (No upstream blockers)
- **M-B1, M-B2, M-D1, M-G1, M-L1:** Depend on **A1** (can run in parallel once A1 completes)
- **M-C1:** Depends on **B1**
- **M-E1:** Depends on **D1**
- **M-F1:** Depends on **B1 + D1**
- **M-H1:** Depends on **D1 + E1**
- **M-M1 (V1.0.3 Release):** Depends on **A1, B1, E1, G1, L1**

## 2. V1.0.3–V1.0.9 Progression
- **V1.0.3:** M-A1, M-B1, M-D1 (NVMe/VirtIO), M-E1 (GPT/mkfs), M-G1, M-L1, M-M1 (`asl-kernel-bin`, `asl-do178c-cert`, `asl-fleet-regression`).
- **V1.0.4:** `asl-mpu`, `asl-nano`.
- **V1.0.5:** `asl-tcam`, `asl-olt-carrier` (with M-F1).
- **V1.0.6:** `asl-gpu-uvm`, `asl-undi-npu` (with M-I1).
- **V1.0.7:** `asl-legacy-sandbox`.
- **V1.0.8:** `asl-automotive-asil` (with M-B2 SMP).
- **V1.0.9:** `asl-power10-loongson`, `asl-s390x-mainframe` (with M-J1).
