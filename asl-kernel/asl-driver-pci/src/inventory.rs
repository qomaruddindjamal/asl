//! ASL Kernel v1.0.4 — Mission 4.1: Hardware Discovery & Inventory
//!
//! Fixed-capacity (`MAX_PCI_DEVICES = 64`), allocation-free PCI device inventory.

use crate::{PciAddress, PciBar, PciDeviceDescriptor, MAX_PCI_DEVICES};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum InventoryError {
    InventoryFull,
    DuplicateBdf,
    InvalidBdf,
    InvalidVendorId,
    InvalidHeaderType,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct InventoryDeviceRecord {
    pub address: PciAddress,
    pub vendor_id: u16,
    pub device_id: u16,
    pub revision_id: u8,
    pub class_code: u8,
    pub subclass: u8,
    pub prog_if: u8,
    pub header_type: u8,
    pub multifunction: bool,
    pub bars: [PciBar; 6],
    pub class_name: &'static str,
}

impl InventoryDeviceRecord {
    pub fn from_descriptor(desc: &PciDeviceDescriptor) -> Result<Self, InventoryError> {
        if desc.address.device >= 32 || desc.address.function >= 8 {
            return Err(InventoryError::InvalidBdf);
        }
        if desc.vendor_id == 0xFFFF || desc.vendor_id == 0x0000 {
            return Err(InventoryError::InvalidVendorId);
        }
        let base_hdr = desc.header_type & 0x7F;
        if base_hdr > 2 {
            return Err(InventoryError::InvalidHeaderType);
        }
        Ok(Self {
            address: desc.address,
            vendor_id: desc.vendor_id,
            device_id: desc.device_id,
            revision_id: desc.revision_id,
            class_code: desc.class_code,
            subclass: desc.subclass,
            prog_if: desc.prog_if,
            header_type: base_hdr,
            multifunction: (desc.header_type & 0x80) != 0,
            bars: desc.bars,
            class_name: desc.class_name(),
        })
    }
}

/// Fixed-capacity, allocation-free PCI Hardware Inventory.
pub struct HardwareInventory {
    records: [Option<InventoryDeviceRecord>; MAX_PCI_DEVICES],
    count: usize,
}

impl HardwareInventory {
    pub const fn new() -> Self {
        Self {
            records: [None; MAX_PCI_DEVICES],
            count: 0,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn is_full(&self) -> bool {
        self.count >= MAX_PCI_DEVICES
    }

    pub fn insert(&mut self, record: InventoryDeviceRecord) -> Result<usize, InventoryError> {
        if record.address.device >= 32 || record.address.function >= 8 {
            return Err(InventoryError::InvalidBdf);
        }
        if record.vendor_id == 0xFFFF || record.vendor_id == 0x0000 {
            return Err(InventoryError::InvalidVendorId);
        }
        if (record.header_type & 0x7F) > 2 {
            return Err(InventoryError::InvalidHeaderType);
        }
        for existing in self.records[..self.count].iter().flatten() {
            if existing.address == record.address {
                return Err(InventoryError::DuplicateBdf);
            }
        }
        if self.count >= MAX_PCI_DEVICES {
            return Err(InventoryError::InventoryFull);
        }
        let idx = self.count;
        self.records[idx] = Some(record);
        self.count += 1;
        Ok(idx)
    }

    pub fn insert_from_descriptor(
        &mut self,
        desc: &PciDeviceDescriptor,
    ) -> Result<usize, InventoryError> {
        let rec = InventoryDeviceRecord::from_descriptor(desc)?;
        self.insert(rec)
    }

    pub fn get(&self, index: usize) -> Option<&InventoryDeviceRecord> {
        if index < self.count {
            self.records[index].as_ref()
        } else {
            None
        }
    }

    pub fn find_by_bdf(&self, addr: PciAddress) -> Option<&InventoryDeviceRecord> {
        self.records[..self.count]
            .iter()
            .flatten()
            .find(|r| r.address == addr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BarType;

    fn make_desc(bus: u8, dev: u8, func: u8, vid: u16, did: u16) -> PciDeviceDescriptor {
        let mut d = PciDeviceDescriptor::empty();
        d.address = PciAddress::new(bus, dev, func);
        d.vendor_id = vid;
        d.device_id = did;
        d.header_type = 0x00;
        d.bars[0] = PciBar {
            bar_type: BarType::IoPort { port: 0xC000 },
            raw_value: 0xC001,
        };
        d.bars[1] = PciBar {
            bar_type: BarType::Memory32 {
                address: 0xFE00_0000,
                prefetchable: false,
            },
            raw_value: 0xFE00_0000,
        };
        d.bars[2] = PciBar {
            bar_type: BarType::Memory64 {
                address: 0x0000_0010_0000_0000,
                prefetchable: true,
            },
            raw_value: 0x0000_000C,
        };
        d
    }

    #[test]
    fn test_inventory_capacity_64_and_65th_rejected() {
        let mut inv = HardwareInventory::new();
        assert_eq!(inv.count(), 0);
        assert!(!inv.is_full());

        for i in 0..MAX_PCI_DEVICES {
            let d = make_desc(0, (i / 8) as u8, (i % 8) as u8, 0x8086, 0x1000 + i as u16);
            assert_eq!(inv.insert_from_descriptor(&d), Ok(i));
        }
        assert_eq!(inv.count(), 64);
        assert!(inv.is_full());

        let extra = make_desc(1, 0, 0, 0x8086, 0x9999);
        assert_eq!(
            inv.insert_from_descriptor(&extra),
            Err(InventoryError::InventoryFull)
        );
        assert_eq!(inv.count(), 64);
    }

    #[test]
    fn test_inventory_validation_and_lookup() {
        let mut inv = HardwareInventory::new();
        let valid = make_desc(0, 2, 0, 0x1AF4, 0x1000);
        inv.insert_from_descriptor(&valid).unwrap();

        // Duplicate BDF
        assert_eq!(
            inv.insert_from_descriptor(&valid),
            Err(InventoryError::DuplicateBdf)
        );
        // Invalid VID
        let bad_vid = make_desc(0, 3, 0, 0xFFFF, 0x1000);
        assert_eq!(
            inv.insert_from_descriptor(&bad_vid),
            Err(InventoryError::InvalidVendorId)
        );
        // Invalid BDF
        let bad_bdf = make_desc(0, 32, 0, 0x8086, 0x1234);
        assert_eq!(
            inv.insert_from_descriptor(&bad_bdf),
            Err(InventoryError::InvalidBdf)
        );
        // Invalid header type
        let mut bad_hdr = make_desc(0, 4, 0, 0x8086, 0x1234);
        bad_hdr.header_type = 0x05;
        assert_eq!(
            inv.insert_from_descriptor(&bad_hdr),
            Err(InventoryError::InvalidHeaderType)
        );

        // Existing record preserved
        assert_eq!(inv.count(), 1);
        let found = inv.find_by_bdf(PciAddress::new(0, 2, 0)).unwrap();
        assert_eq!(found.vendor_id, 0x1AF4);
        assert_eq!(found.bars[0].bar_type, BarType::IoPort { port: 0xC000 });
        assert_eq!(inv.get(0).unwrap().device_id, 0x1000);
        assert!(inv.get(1).is_none());
    }
}
