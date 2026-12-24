# M-D1 QEMU DEVICE TEST MATRIX
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

| Device | QEMU Flags | Test Cases | Expected Serial Evidence |
|---|---|---|---|
| **NVMe** | `-drive file=nvme.img,if=none,id=nvm,format=raw -device nvme,serial=deadbeef,drive=nvm` | Detect, Reset, Identify NS, 4 KiB Write, 4 KiB Read-After-Write, Flush | `NVME_INIT_OK`, `NVME_NS1_BLOCKS=...`, `NVME_RW_VERIFY_OK` |
| **VirtIO-blk** | `-drive file=vblk.img,if=none,id=vblk,format=raw -device virtio-blk-pci,drive=vblk,disable-legacy=on` | Detect, Modern Queue Init, 4 KiB Write, Read-After-Write, Flush | `VBLK_INIT_OK`, `VBLK_RW_VERIFY_OK` |
| **VirtIO-net** | `-netdev user,id=net0 -device virtio-net-pci,netdev=net0,disable-legacy=on` | Detect, MAC Discovery, TX Frame Submit, RX Ring Poll | `VNET_INIT_OK`, `VNET_MAC=52:54:00:...`, `VNET_TX_OK` |
