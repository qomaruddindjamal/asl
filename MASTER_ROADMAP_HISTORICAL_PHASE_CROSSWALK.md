# ASL Kernel — Historical Mission to Canonical 8-Phase Crosswalk

| Historical Mission / Work Package | Actual Capability | Canonical Roadmap Phase | Evidence | Status |
| :--- | :--- | :--- | :--- | :--- |
| `v1.0.3` Baseline & Regression | ELF64/Ring 3, NVMe, VirtIO-blk, `asl-storage` | **Phase 1** (Baseline) & **Phase 6** (Filesystem) | `asl-storage` (`100/100`), `README.md` | **QEMU-VERIFIED** |
| `ASL-104-PHASE-02` | PCI/PCIe capabilities, BAR probing, APIC/IOAPIC, MSI/MSI-X validation | **Phase 2** (PCI/PCIe & Interrupts) | `PHASE_02_PCI_INTERRUPT_IMPLEMENTATION_REPORT.md`, `asl-hal` (`34/34`) | **QEMU-VERIFIED** (MSI-X deferred) |
| `ASL-104-PHASE-03` + `VIRTIO-DMA-TX-RX` | `asl-net` (Eth, ARP, IPv4, ICMP, UDP, TCP, DHCP, Socket, VirtIO-net) + Live ARP TX/RX | **Phase 3** (Network Stack) | `PHASE_03_VIRTIO_DMA_TX_RX_REPORT.md`, `asl-net` (`16/16`) | **PARTIAL** (DNS **NOT IMPLEMENTED**) |
| Historical `Mission 4.1–4.4` (Driver Framework & Discovery) | `HardwareInventory` (64), `DriverRegistry` (16), `DriverManager`, `ResourceTable`, HCL | Supplemental Platform Capability (**Phase 2** & **Phase 7**; NOT Canonical Phase 4 Memory) | `PHASE_04_MISSION_4.3_FRAMEWORK_VALIDATION_REPORT.md`, `asl-driver-pci` (`12/12`) | **QEMU-VERIFIED** (Physical **NOT TESTED**) |
| Old `Phase 5` Proposal (`v1.0.5`) | MSI-X IRQ, `IovaLease`, ACPI MADT/MCFG, Native Drivers, Physical HW | Reclassified to **Phase 2** & **Phase 7** | `PHASE_05_SCOPE_AND_MISSION_SPECIFICATION.md` | **SUPERSEDED** (Not Implemented) |
