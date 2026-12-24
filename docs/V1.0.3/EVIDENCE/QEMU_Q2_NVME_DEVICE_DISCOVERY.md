# QEMU Q2 NVMe DEVICE DISCOVERY
**Mission ID:** `ASL-V103-QEMU-RUNTIME-Q2-011`

- **QEMU Command:**
```powershell
qemu-system-x86_64.exe -machine q35 -accel tcg -m 128M -serial file:C:\ASL_V103_RND_REPORTS\q2_serial.log -display none -cdrom C:\asl\asl-kernel\target\asl-core-kernel.iso -drive file=C:\ASL_V103_RND_REPORTS\q2_nvme_16m.img,if=none,id=nvm,format=raw -device nvme,serial=deadbeef,drive=nvm
```
- **Observed Serial Output:** `[ASL-CORE] PCI Discovery: Found 7 devices on Bus 0.` — **VERIFIED**
- **NVMe Controller Init / Admin Queue / Identify NS:** **NOT VERIFIED** (pre-built ISO 10/24/2026 does not yet invoke `NvmeBlockDevice` at boot).
