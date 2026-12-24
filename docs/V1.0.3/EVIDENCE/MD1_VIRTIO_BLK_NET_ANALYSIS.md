# M-D1 VIRTIO-BLK & VIRTIO-NET ANALYSIS
**Mission ID:** `ASL-V103-B1-D1-PREFLIGHT-007`

## 1. Recommended V1.0.3 Transport
- **Modern VirtIO PCI (`1.0+`):** Vendor `0x1AF4`, Device `0x1042` (`virtio-blk`) and `0x1041` (`virtio-net`), using PCI capability list (`VNDR` `0x09`) for Common, Notify, ISR, and Device-specific MMIO regions. Avoid legacy I/O-port VirtIO `0.9.5`.

## 2. VirtIO-blk (`asl-driver-virtio-blk`)
- Status sequence: `RESET` -> `ACKNOWLEDGE` -> `DRIVER` -> `FEATURES_OK` -> `DRIVER_OK`.
- Single `VirtQueue` (Descriptor Table, Available Ring, Used Ring) with 3-descriptor chain: `VirtioBlkReqHeader` (OUT) + Data Buffer (IN/OUT) + `u8` Status (IN).
- Implement `asl_storage::block::BlockDevice` (`read_sector`, `write_sector`, `flush`).

## 3. VirtIO-net (`asl-driver-virtio-net`)
- Two `VirtQueue`s: Queue 0 (RX) and Queue 1 (TX), with `VirtioNetHdr` (12 bytes).
- Read 6-byte MAC from Device Config MMIO.
- Provide `send_packet(&mut self, frame: &[u8])` and `recv_packet(&mut self, buf: &mut [u8]) -> Option<usize>`.
- **Scope Boundary:** ARP/IPv4/UDP/TCP remain in **M-F1**; M-D1 delivers the verified L2 NIC driver interface only.
