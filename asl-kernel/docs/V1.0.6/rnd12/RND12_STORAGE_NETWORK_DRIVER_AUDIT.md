# R&D-12 — Storage & Network Driver Audit

## Storage (`asl-storage`, 104/104 `VERIFIED-ON-HOST`)
- **NVMe / VirtIO-blk:** `IMPLEMENTED`, `TESTED` (fixed `SplitVirtqueueState` bitmap `alloc_bitmap: [u64; 4]` anti double-free).
- **AHCI (`ahci.rs`):** `PARTIAL` — `AhciMmioReader`, `is_ahci_controller`, and `probe_ports` implemented and host-tested with mock MMIO. DMA read/write not implemented.
- **RAMFS / VFS:** `VERIFIED-ON-VM` (`[ASL-RAMFS] READBACK VERIFIED`; `P6_RAMFS` deduplicated to `RAMDISK_FS`, `-256.0 KiB`).
- **FAT32 / Ext4:** `PARTIAL` (Ext4 write fails closed).
- **USB Mass Storage:** `NOT-IMPLEMENTED`.

## Network (`asl-net`, 40/40 `VERIFIED-ON-HOST`)
- **Protocols:** Ethernet, ARP, IPv4, UDP, ICMP, DHCP, DNS, TCP (`test_rnd3_*` + 389 adversarial fuzz inputs, 0 panic).
- **Known Limitations:** No IPv4 fragmentation/reassembly, no TCP window scaling/full RFC 9293 congestion control, single polling loop model.
- **Physical NICs (`e1000`, `igb`, `r8169`, Broadcom, Wi-Fi):** `NOT-IMPLEMENTED`.
