//! Recursive Multi-Bus PCI/PCIe Bridge Discovery & Modern Device Classification
//! `#![no_std]`, allocation-free, bounded depth (`MAX_BUS_DEPTH = 8`), 256-bus cycle guard.

/// Maximum recursion depth for PCI-to-PCI bridge traversal.
pub const MAX_BUS_DEPTH: usize = 8;

/// Modern hardware class hint derived from PCI `(class_code, subclass, prog_if)`.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DeviceClassHint {
    Nvme,
    AhciSata,
    RaidController,
    UsbUhci,
    UsbOhci,
    UsbEhci,
    UsbXhci,
    Ethernet,
    Wifi,
    Bluetooth,
    AudioAc97,
    AudioHda,
    DisplayGpu,
    Smbus,
    PciToPciBridge,
    Other,
}

/// Classify a PCI/PCIe function from its class triplet.
pub const fn classify_device(class_code: u8, subclass: u8, prog_if: u8) -> DeviceClassHint {
    match (class_code, subclass, prog_if) {
        (0x01, 0x08, 0x02) => DeviceClassHint::Nvme,
        (0x01, 0x06, 0x01) => DeviceClassHint::AhciSata,
        (0x01, 0x04, _) => DeviceClassHint::RaidController,
        (0x0C, 0x03, 0x00) => DeviceClassHint::UsbUhci,
        (0x0C, 0x03, 0x10) => DeviceClassHint::UsbOhci,
        (0x0C, 0x03, 0x20) => DeviceClassHint::UsbEhci,
        (0x0C, 0x03, 0x30) => DeviceClassHint::UsbXhci,
        (0x02, 0x00, _) => DeviceClassHint::Ethernet,
        (0x02, 0x80, _) => DeviceClassHint::Wifi,
        (0x0D, 0x11, _) => DeviceClassHint::Bluetooth,
        (0x04, 0x01, _) => DeviceClassHint::AudioAc97,
        (0x04, 0x03, _) => DeviceClassHint::AudioHda,
        (0x03, 0x00, _) | (0x03, 0x02, _) => DeviceClassHint::DisplayGpu,
        (0x0C, 0x05, _) => DeviceClassHint::Smbus,
        (0x06, 0x04, _) => DeviceClassHint::PciToPciBridge,
        _ => DeviceClassHint::Other,
    }
}

/// Trait abstracting 32-bit PCI configuration space reads (Port I/O, ECAM MMIO, or mock).
pub trait ConfigSpaceReader {
    fn read_u32(&self, bus: u8, device: u8, function: u8, offset: u8) -> u32;
}

/// Summary returned by [`scan_multibus_recursive`].
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MultiBusReport {
    pub buses_scanned: usize,
    pub device_count: usize,
    pub bridge_count: usize,
    pub modern_count: usize,
    pub cycle_detected: bool,
    pub max_depth_reached: usize,
}

impl MultiBusReport {
    pub const fn new() -> Self {
        Self {
            buses_scanned: 0,
            device_count: 0,
            bridge_count: 0,
            modern_count: 0,
            cycle_detected: false,
            max_depth_reached: 0,
        }
    }
}

/// Fixed-size 256-bus visited bitmap preventing bridge cycles.
struct BusBitmap([u64; 4]);

impl BusBitmap {
    const fn new() -> Self {
        Self([0u64; 4])
    }

    fn is_visited(&self, bus: u8) -> bool {
        let word = (bus / 64) as usize;
        let bit = bus % 64;
        (self.0[word] & (1u64 << bit)) != 0
    }

    fn mark_visited(&mut self, bus: u8) -> bool {
        if self.is_visited(bus) {
            return false;
        }
        let word = (bus / 64) as usize;
        let bit = bus % 64;
        self.0[word] |= 1u64 << bit;
        true
    }
}

/// Recursively scan PCI/PCIe buses starting at `root_bus` using a bounded stack depth
/// and a 256-bus cycle guard bitmap.
pub fn scan_multibus_recursive<R: ConfigSpaceReader>(reader: &R, root_bus: u8) -> MultiBusReport {
    let mut visited = BusBitmap::new();
    let mut report = MultiBusReport::new();
    scan_bus_inner(reader, root_bus, 0, &mut visited, &mut report);
    report
}

fn scan_bus_inner<R: ConfigSpaceReader>(
    reader: &R,
    bus: u8,
    depth: usize,
    visited: &mut BusBitmap,
    report: &mut MultiBusReport,
) {
    if depth >= MAX_BUS_DEPTH {
        return;
    }
    if !visited.mark_visited(bus) {
        report.cycle_detected = true;
        return;
    }
    report.buses_scanned += 1;
    if depth > report.max_depth_reached {
        report.max_depth_reached = depth;
    }

    for dev in 0..32u8 {
        let id0 = reader.read_u32(bus, dev, 0, 0x00);
        let vendor0 = (id0 & 0xFFFF) as u16;
        if vendor0 == 0xFFFF {
            continue;
        }
        let header0 = ((reader.read_u32(bus, dev, 0, 0x0C) >> 16) & 0xFF) as u8;
        let func_limit: u8 = if (header0 & 0x80) != 0 { 8 } else { 1 };

        for func in 0..func_limit {
            let id = if func == 0 {
                id0
            } else {
                reader.read_u32(bus, dev, func, 0x00)
            };
            if (id & 0xFFFF) as u16 == 0xFFFF {
                continue;
            }
            let class_reg = reader.read_u32(bus, dev, func, 0x08);
            let prog_if = ((class_reg >> 8) & 0xFF) as u8;
            let subclass = ((class_reg >> 16) & 0xFF) as u8;
            let class_code = ((class_reg >> 24) & 0xFF) as u8;
            let hint = classify_device(class_code, subclass, prog_if);
            report.device_count += 1;
            if !matches!(hint, DeviceClassHint::Other | DeviceClassHint::PciToPciBridge) {
                report.modern_count += 1;
            }

            let hdr = if func == 0 {
                header0
            } else {
                ((reader.read_u32(bus, dev, func, 0x0C) >> 16) & 0xFF) as u8
            };
            if (hdr & 0x7F) == 0x01 {
                report.bridge_count += 1;
                let bus_reg = reader.read_u32(bus, dev, func, 0x18);
                let secondary_bus = ((bus_reg >> 8) & 0xFF) as u8;
                let _subordinate_bus = ((bus_reg >> 16) & 0xFF) as u8;
                scan_bus_inner(reader, secondary_bus, depth + 1, visited, report);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockCfg {
        entries: [((u8, u8, u8, u8), u32); 32],
        len: usize,
    }

    impl MockCfg {
        fn new() -> Self {
            Self {
                entries: [((0, 0, 0, 0), 0); 32],
                len: 0,
            }
        }
        fn set(&mut self, b: u8, d: u8, f: u8, off: u8, val: u32) {
            self.entries[self.len] = ((b, d, f, off), val);
            self.len += 1;
        }
    }

    impl ConfigSpaceReader for MockCfg {
        fn read_u32(&self, bus: u8, device: u8, function: u8, offset: u8) -> u32 {
            for i in 0..self.len {
                if self.entries[i].0 == (bus, device, function, offset) {
                    return self.entries[i].1;
                }
            }
            if offset == 0x00 {
                0xFFFF_FFFF
            } else {
                0
            }
        }
    }

    #[test]
    fn test_classify_modern_devices() {
        assert_eq!(classify_device(0x01, 0x08, 0x02), DeviceClassHint::Nvme);
        assert_eq!(classify_device(0x01, 0x06, 0x01), DeviceClassHint::AhciSata);
        assert_eq!(classify_device(0x01, 0x04, 0x00), DeviceClassHint::RaidController);
        assert_eq!(classify_device(0x0C, 0x03, 0x00), DeviceClassHint::UsbUhci);
        assert_eq!(classify_device(0x0C, 0x03, 0x10), DeviceClassHint::UsbOhci);
        assert_eq!(classify_device(0x0C, 0x03, 0x20), DeviceClassHint::UsbEhci);
        assert_eq!(classify_device(0x0C, 0x03, 0x30), DeviceClassHint::UsbXhci);
        assert_eq!(classify_device(0x02, 0x00, 0x00), DeviceClassHint::Ethernet);
        assert_eq!(classify_device(0x02, 0x80, 0x00), DeviceClassHint::Wifi);
        assert_eq!(classify_device(0x0D, 0x11, 0x00), DeviceClassHint::Bluetooth);
        assert_eq!(classify_device(0x04, 0x01, 0x00), DeviceClassHint::AudioAc97);
        assert_eq!(classify_device(0x04, 0x03, 0x00), DeviceClassHint::AudioHda);
        assert_eq!(classify_device(0x03, 0x00, 0x00), DeviceClassHint::DisplayGpu);
        assert_eq!(classify_device(0x03, 0x02, 0x00), DeviceClassHint::DisplayGpu);
        assert_eq!(classify_device(0x0C, 0x05, 0x00), DeviceClassHint::Smbus);
        assert_eq!(classify_device(0x06, 0x04, 0x00), DeviceClassHint::PciToPciBridge);
    }

    #[test]
    fn test_bridge_traversal_and_cycle_guard() {
        let mut cfg = MockCfg::new();
        cfg.set(0, 1, 0, 0x00, 0x1234_8086);
        cfg.set(0, 1, 0, 0x08, 0x0604_0000);
        cfg.set(0, 1, 0, 0x0C, 0x0001_0000);
        cfg.set(0, 1, 0, 0x18, 0x0001_0100);

        cfg.set(1, 0, 0, 0x00, 0xA808_144D);
        cfg.set(1, 0, 0, 0x08, 0x0108_0200);
        cfg.set(1, 0, 0, 0x0C, 0x0000_0000);

        cfg.set(1, 2, 0, 0x00, 0x5678_8086);
        cfg.set(1, 2, 0, 0x08, 0x0604_0000);
        cfg.set(1, 2, 0, 0x0C, 0x0001_0000);
        cfg.set(1, 2, 0, 0x18, 0x0000_0001);

        let report = scan_multibus_recursive(&cfg, 0);
        assert_eq!(report.buses_scanned, 2);
        assert_eq!(report.device_count, 3);
        assert_eq!(report.bridge_count, 2);
        assert_eq!(report.modern_count, 1);
        assert!(report.cycle_detected);
        assert_eq!(report.max_depth_reached, 1);
    }

    #[test]
    fn test_multifunction_device_scan() {
        let mut cfg = MockCfg::new();
        cfg.set(0, 4, 0, 0x00, 0x0014_1B36);
        cfg.set(0, 4, 0, 0x08, 0x0C03_3000);
        cfg.set(0, 4, 0, 0x0C, 0x0080_0000);
        cfg.set(0, 4, 3, 0x00, 0x100E_8086);
        cfg.set(0, 4, 3, 0x08, 0x0200_0000);
        cfg.set(0, 4, 3, 0x0C, 0x0000_0000);

        let report = scan_multibus_recursive(&cfg, 0);
        assert_eq!(report.buses_scanned, 1);
        assert_eq!(report.device_count, 2);
        assert_eq!(report.modern_count, 2);
    }
}
