# V107 Backlog and Dependency Register

**Mission ID:** `ASL-V107-INIT-01`

1. **`V107-SHELL-PROMPT-001`** (No dependencies) — Fix double underscore prompt in `asl-cockpit-shell/src/lib.rs`.
2. **`V107-RING3-LIVE-001`** (Depends on `v1.0.6` Limine `ET_EXEC` validation) — Live `iretq` transition to `/apps/hello-userspace`.
3. **`V107-STOR-AHCI-001`** (Depends on `asl-hal` DMA) — Move `ahci.rs` from mock probing to live QEMU `q35` DMA R/W.
4. **`V107-NET-HARDEN-001`** (Depends on `asl-net` `v1.0.6`) — IPv4 fragmentation/reassembly & TCP congestion/window scaling.
5. **Cross-cutting Sync:** Keep Primary Kernel, `asl-cockpit-shell`, and `asl-kernel-core-secondary` versioned and tested together.
