# A1 KERNEL MODULARIZATION PLAN (`asl-kernel-core`)
**Mission ID:** `ASL-V103-MA1-PREFLIGHT-004`  
**Target File:** `C:\asl\asl-kernel\asl-kernel-core\src\lib.rs` (5,126 LoC -> `< 500 LoC`)

---

## 1. Line-Range to Module Mapping

| Existing Lines | Proposed Module | Public API | Global State | Regression Risk |
|---|---|---|---|---|
| L22–109 | `src/serial.rs` | `early_serial_write_str`, `early_serial_write_u64`, `early_serial_write_hex16`, `early_serial_write_hex64` (L471–514) | None (port/MMIO I/O) | Low (preserve `#[cfg(target_arch)]` & spin timeout) |
| L110–419 | `src/console.rs` | `FbConsole`, `VgaConsole` | `FB_CONSOLE`, `VGA` | Medium (framebuffer pointer & stride invariants) |
| L420–566 | `src/arch_x86.rs` | `read_cmos_reg`, `read_cmos_memory_mb`, `get_x86_cpu_brand` | None | Low (`#[cfg(target_arch = "x86_64")]`) |
| L567–610 | `src/lib.rs` (keep) | `AslAvionicsKernel`, `boot_and_run` | Re-exports submodules | Low (orchestration entry) |
| L611–983 | `src/fault.rs` | `validate_secondary_carveout`, `classify_stack_overflow`, `validate_framebuffer_memmap`, `asl_fault_notifier` | None | High (fault handler ABI & stack-overflow detection) |
| L984–1532 | `src/shell_host.rs` | Ramdisk & Cockpit Shell host integration | `RAMDISK_FS`, `PEMANDU`, `KURSOR_SEL`, `KURSOR_ADA` | Medium (keyboard/serial input loop) |
| L1533–3999 | `src/gate3d_suite.rs` | `TaskRegisterPattern`, `execute_gate3d_suite` | `PREEMPT_COUNTER_*`, `TASK_*_CAPTURED_REGS` | High (APIC timer preemption & register capture) |
| L4000–4370 | `src/m33_suite.rs` | `M33Telemetry`, `execute_m3_3_suite` | `M3_3_*` statics | High (Ring 3 transition & page isolation) |
| L4371–5126 | `src/tests.rs` (or `#[cfg(test)] mod tests`) | 35 unit tests | Test-only | Low (must all pass unchanged) |

---

## 2. Unsafe Block & Security Preservation Rules
- Every `unsafe` block moved from `lib.rs` to a submodule **must** retain its exact `unsafe` scope, `// SAFETY:` comments, and `#[cfg(...)]` attributes.
- **Zero** changes to memory ownership, interrupt behavior, `static mut` lifetimes, or initialization order.
- `lib.rs` will contain only `#![no_std]`, module declarations (`mod ...;`), `pub use` re-exports to preserve 100% public API compatibility, and `AslAvionicsKernel` (< 250 LoC).
