# V107 Master Roadmap Reconciliation

**Mission ID:** `ASL-V107-INIT-01`  
**Date:** 2026-12-29

| Target Version | Primary Scope | Rationale |
|---|---|---|
| **v1.0.7** | Cockpit Shell prompt fix (`V107-SHELL-PROMPT-001`), Live Ring 3 `iretq` (`/apps/hello-userspace`), `v1.0.6` backlog closure (AHCI DMA R/W, IPv4/TCP hardening), stability & regression sync across Primary Kernel + Shell + Secondary Kernel | Immediate closure of `v1.0.6` deferred items and user-visible prompt defect |
| **v1.0.8** | USB subsystem (`xHCI`, device enumeration, HID keyboard/mouse, Kernel & Shell input integration) | Next essential PC peripheral milestone |
| **v1.0.9** | Graphics/display expansion, framebuffer improvements, audio (`HDA`/`VirtIO-snd`), extended compatibility & regression testing | Builds on working USB/input & storage stack |
| **v1.1.0** | Global Hardware & Architecture R&D: Universal HAL trait split, Multi-ISA (`AArch64`, `RISC-V`, etc.), chipset/motherboard compatibility, IOMMU/DMA isolation, firmware ecosystem, physical hardware certification | Major architectural evolution kept separate from `v1.0.x` stabilization |

**Status:** **PASS** — Clear, non-overlapping ownership across `v1.0.7`–`v1.1.0`.
