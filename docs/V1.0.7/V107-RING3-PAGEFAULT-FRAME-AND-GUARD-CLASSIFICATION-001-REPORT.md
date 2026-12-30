# V107-RING3-PAGEFAULT-FRAME-AND-GUARD-CLASSIFICATION-001 — Guard Page Classification Audit Report

**Target Version:** ASL Kernel v1.0.7  
**Mode:** READ-ONLY Audit (zero source changes, zero ISO rebuilds, zero Git operations)  
**Status:** **PARTIAL** (false-positive `STACK OVERFLOW (GUARD PAGE HIT)` classification **CONFIRMED**)  
**Workspace:** `C:\asl-v1.0.7\asl-kernel` (branch `feature/v1.0.7-dev`)  
**Canonical Workspace:** `C:\asl` (READ-ONLY, untouched)  
**Date:** 2026-12-29

---

## 1. Guard Page & Kernel Stack Bounds Table

| Item | Start | End | `CR2 = 0xFFFFFFFF801CFA80` Inside? |
|---|---|---|---|
| Guard page (`_asl_guard_page`) | `0xFFFFFFFF8016C000` | `0xFFFFFFFF8016D000` | **NO** |
| Kernel stack (`_asl_stack_bottom.._asl_stack_top`) | `0xFFFFFFFF8016D000` | `0xFFFFFFFF801ED000` | **YES (`+0x62A80`)** |

---

## 2. False-Positive Classification Root Cause (`asl-kernel-core/src/lib.rs:888-895`)

```rust
let s_bottom = core::ptr::addr_of!(_asl_stack_bottom) as *const u8 as u64;
let stack_overflow_hit = classify_stack_overflow(ctx.cr2, ctx.rsp, s_bottom);
if stack_overflow_hit {
    early_serial_write_str("STACK OVERFLOW (GUARD PAGE HIT)\n");
}
```

- **CONFIRMED:** On a CPL3 `#PF`, `ctx.rsp` is the **user stack** (`0x000000007FFF0FA0`), which is numerically `< _asl_stack_bottom` (`0xFFFFFFFF8016D000`).
- Therefore `classify_stack_overflow()` treated the CPL3 fault as a kernel stack overflow even though `CR2` was not inside `_asl_guard_page`.
- **Minimal fix for next step:** Guard the classification with `(ctx.cs & 3) == 0` so user-mode faults are never misclassified as kernel stack overflows.

---

## 3. Root Cause Assessment

| Finding | Status |
|---|---|
| `STACK OVERFLOW (GUARD PAGE HIT)` on CPL3 `#PF` is a false positive | **CONFIRMED** |
| `CR2 = 0xFFFFFFFF801CFA80` lies inside kernel stack, not guard page | **CONFIRMED** |
| Loaded `/apps/hello-userspace` bytes at `0x400078` match ELF 16/16 | **CONFIRMED** |
| Exact instruction issuing the supervisor read at `0x400078` | **UNKNOWN** (still requires checking `CR3` / user page-table walk vs. `asl_enter_ring3()` transition) |

---

## 4. Preservation Audit

- Zero source files modified.
- Zero ISO rebuilds or overwrites.
- Zero Git operations.
- `C:\asl`: untouched (READ-ONLY); `C:\mitranet`: never accessed.
