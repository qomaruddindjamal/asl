# QEMU Q0 M-D1 DEVICE READINESS
**Mission ID:** `ASL-V103-QEMU-RUNTIME-Q0-009`

- **NVMe (`nvme.rs`), VirtIO-blk (`virtio_blk.rs`), VirtIO-net (`virtio_net.rs`):** Unit-tested (6/6 PASS) — **PARTIALLY VERIFIED** (live QEMU MMIO/DMA pending Q2–Q4).
- **Proposed Q2 (NVMe):**
```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -accel tcg -m 128M -serial stdio -display none -drive file=C:\ASL_V103_RND_REPORTS\scratch_nvme.img,if=none,id=nvm,format=raw -device nvme,serial=deadbeef,drive=nvm
```
- **Proposed Q3 (VirtIO-blk):**
```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -accel tcg -m 128M -serial stdio -display none -drive file=C:\ASL_V103_RND_REPORTS\scratch_vblk.img,if=none,id=vblk,format=raw -device virtio-blk-pci,drive=vblk,disable-legacy=on
```
- **Proposed Q4 (VirtIO-net):**
```powershell
& "C:\Program Files\qemu\qemu-system-x86_64.exe" -machine q35 -accel tcg -m 128M -serial stdio -display none -netdev user,id=net0 -device virtio-net-pci,netdev=net0,disable-legacy=on
```
