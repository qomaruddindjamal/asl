# ASL Kernel v1.0.4 — Phase 3 Live VirtIO-Net DMA TX/RX Report

**Mission ID:** `ASL-104-PHASE-03-VIRTIO-DMA-TX-RX`  
**Date:** 2026-12-25  
**Workspace:** `C:\asl_v1.0.4_phase02`  
**Branch:** `work/v1.0.4-phase-02-pci`  
**Status:** **COMPLETE** (Live QEMU `virtio-net-pci` Legacy DMA Virtqueue TX/RX + SLIRP ARP Request/Reply Verified)

---

## 1. Transport Mode & DMA Architecture
- **Transport Mode:** Legacy VirtIO PCI (`0x1AF4:0x1000`, BDF `00:2.0`, BAR0 I/O Port).
- **PCI Command:** Enabled Bus Master (`bit 2`) + I/O Space (`bit 0`).
- **Feature Negotiation:** `VIRTIO_NET_F_MAC` (`0x20`), hardware MAC read from `BAR0 + 0x14..0x1A`.
- **DMA Physical Addressing:** Computed from Limine's `kernel_virtual_base` and `kernel_physical_base` (`virt - kernel_virt_base + kernel_phys_base`) on 4 KiB-aligned static `LegacyVring` and `DmaPacketBuf` buffers.
- **Virtqueues:** RX Queue `0` (`qsz=256`) and TX Queue `1` (`qsz=256`), 10-byte legacy `VirtioNetHdr`, `fence(Ordering::SeqCst)` memory barriers, and `Queue Notify` (`BAR0 + 0x10`).
- **Completion Mechanism:** Bounded volatile polling of `TX_RING.used_idx` and `RX_RING.used_idx` (explicit polling fallback; MSI-X interrupt-driven completion deferred).

## 2. Live QEMU `virtio-net-pci` + SLIRP Evidence
**QEMU Command:**
```powershell
"C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -m 256M -cdrom "C:\asl_v1.0.4_phase02\asl-kernel\target\asl-core-kernel-v1.0.4.iso" -netdev user,id=net0 -device virtio-net-pci,netdev=net0 -serial file:"C:\asl_v1.0.4_phase02\v104_virtio_dma_qemu.log" -display none -no-reboot
```

**Observed Serial Output:**
```text
[ASL-CORE] PCI Discovery: Found 6 devices on Bus 0.
[ASL-NET] VirtIO-Net PCI discovered at BDF 00:2.0 (VID=0x1AF4).
[ASL-NET] PCI capabilities parsed: count=6, MSI-X table_size=4
[ASL-NET] Legacy BAR0 IoPort validated; hardware MAC read.
[ASL-NET] Legacy Virtqueues initialized (RX qsz=256, TX qsz=256).
[ASL-NET] LIVE TX COMPLETE: ARP request sent (len=42).
[ASL-NET] LIVE RX COMPLETE: ARP reply received from 10.0.2.2 (len=64).
```

## 3. Regression & Verification Summary
- `cargo check --target x86_64-unknown-none --workspace`: **PASS**
- `cargo build --package asl-kernel-bin --target x86_64-unknown-none --release`: **PASS**
- `cargo test -p asl-net`: **16/16 PASS** (Unit-Test Verified)
- `cargo test -p asl-driver-pci`: **6/6 PASS** (Unit-Test Verified)
- `cargo test -p asl-hal`: **34/34 PASS** (Unit-Test Verified)
- `cargo test -p asl-storage`: **100/100 PASS** (Unit-Test Verified)
- QEMU `virtio-net-pci` + SLIRP ARP TX/RX: **QEMU Verified**
- **Physical Hardware:** **NOT TESTED**
