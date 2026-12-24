# M-D1 VIRTIO-NET IMPLEMENTATION
**Mission ID:** `ASL-V103-B1-D1-IMPLEMENT-008`

- **File:** `asl-kernel/asl-pmd/src/virtio_net.rs`
- **Implemented:** `VirtioNetHdr`, `VirtioNetDevice` (Modern PCI `0x1AF4:0x1041`, MAC address, L2 `send_packet` / `recv_packet` with Ethernet frame length validation `14..=1514`).
- **Tests:** 1 unit test — **1 passed, 0 failed**.
