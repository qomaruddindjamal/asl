# R&D-12 — Multi-Architecture Readiness

## 1. Installed Toolchain (`rustc 1.99.0`)
`aarch64-unknown-none-softfloat`, `armv7a-none-eabi`, `i686-pc-windows-msvc`, `riscv64gc-unknown-none-elf`, `x86_64-pc-windows-msvc`, `x86_64-unknown-none`, `x86_64-unknown-uefi`.

## 2. Primary vs Separate Architecture Plans
- **`x86_64-unknown-none`:** `VERIFIED-ON-VM` (primary `v1.0.6` release architecture).
- **`aarch64-unknown-none-softfloat`:** `PARTIAL` (`aarch64_virt.ld` and stub handover exist). Separate QEMU `virt` plan deferred to `v1.0.7+` (must not block `x86_64` release gate).
- **`riscv64gc-unknown-none-elf`:** `NOT-IMPLEMENTED` (no linker script or SBI boot path). Separate engineering plan deferred to `v1.0.7+`.
- **150-Architecture Scope:** Treated strictly as architectural catalogue/ambition, **not** 150 working ports.

## 3. Specialized Crates (32-Member Workspace Reconciliation)
All 32 members in `asl-kernel/Cargo.toml` are accounted for; `asl-kernel-bin` is binary-only, leaving 31 library test suites (`381 passed, 0 failed, 0 ignored`). Specialized crates (`asl-nano`, `asl-mpu`, `asl-automotive-asil`, `asl-mips-fastpath`, `asl-tcam`, `asl-ont-gpon`, `asl-olt-carrier`, `asl-cctv-dma`, `asl-undi-npu`, `asl-dsp-rpc`, `asl-gpu-uvm`, `asl-space-tmr`, `asl-s390x-mainframe`, `asl-power10-loongson`, `asl-legacy-sandbox`, `asl-fleet-regression`, `asl-do178c-cert`) are `#![no_std]` domain/model crates verified on host only (`VERIFIED-ON-HARDWARE: 0 devices`).
