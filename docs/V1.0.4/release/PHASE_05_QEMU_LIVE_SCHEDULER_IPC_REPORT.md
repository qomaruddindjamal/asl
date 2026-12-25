# ASL Kernel v1.0.4 — Phase 5 Live Scheduler, Two-Thread Preemption & IPC Report

**Mission ID:** `ASL-V1.0.4-PHASE-05-QEMU-LIVE-SCHEDULER-IPC`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci` (HEAD `b5dd511c29dc3de8dd3fb7078ae3857f895c8241`)  
**Status:** **COMPLETE** (QEMU two-thread execution, stack/context switch, interrupt-driven preemption, and IPC payload verification **PASS**; Physical Hardware **NOT TESTED**)

---

## 1. Files Modified & Created
- **Modified:** `asl-kernel/asl-kernel-core/src/lib.rs` (added `THREAD_A_STACK`, `THREAD_B_STACK`, `sched_timer_trampoline` `iretq` stub, `sched_timer_tick_inner`, and IPC payload verification).
- **Created:** `PHASE_05_QEMU_LIVE_SCHEDULER_IPC_REPORT.md`

## 2. QEMU Runtime Evidence (`C:\asl_v1.0.4_phase02\v104_phase05_live_scheduler_ipc_qemu.log`)
```text
[ASL-SCHED] THREAD A START
[ASL-IPC] MESSAGE SENT
[ASL-SCHED] APIC TIMER TICK
[ASL-SCHED] PREEMPTION A -> B
[ASL-SCHED] THREAD B START
[ASL-IPC] MESSAGE RECEIVED
[ASL-IPC] PAYLOAD VERIFIED
[ASL-SCHED] CONTEXT SWITCH B -> A
[ASL-SCHED] TWO-THREAD TEST COMPLETE
ASL-KERNEL />_
```

## 3. Preservation Lock Verification
- `asl-core-kernel-v1.0.4.iso` and `release-preparation/v1.0.4/` remain untouched.
- `C:\asl` and all protected worktrees remain untouched.
- No commits, pushes, merges, tags, or releases were performed.
