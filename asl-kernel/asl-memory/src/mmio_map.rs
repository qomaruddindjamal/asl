//! PCI MMIO Virtual Address Allocator & Page-Table Mapping Descriptor
//!
//! Provides a dedicated canonical kernel virtual range (`0xFFFF_9000_0000_0000`)
//! with `PRESENT | WRITABLE | PCD | NX` attributes for PCI BAR MMIO regions.

pub const MMIO_VIRTUAL_BASE: u64 = 0xFFFF_9000_0000_0000;
pub const MMIO_PAGE_SIZE: u64 = 4096;
pub const MAX_MMIO_REGIONS: usize = 32;

pub const MMIO_FLAG_PRESENT: u64 = 1 << 0;
pub const MMIO_FLAG_WRITABLE: u64 = 1 << 1;
pub const MMIO_FLAG_PCD: u64 = 1 << 4; // Cache Disable (UC)
pub const MMIO_FLAG_NX: u64 = 1 << 63;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MmioMapError {
    InvalidPhysicalAddress,
    InvalidSize,
    UnalignedAddress,
    OverlapConflict,
    TableFull,
    NotFound,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MmioRegion {
    pub virt_addr: u64,
    pub phys_addr: u64,
    pub size: u64,
    pub flags: u64,
}

/// Allocation-free PCI MMIO Region Mapper.
pub struct MmioMapper {
    regions: [Option<MmioRegion>; MAX_MMIO_REGIONS],
    next_virt: u64,
}

impl MmioMapper {
    pub const fn new() -> Self {
        Self {
            regions: [None; MAX_MMIO_REGIONS],
            next_virt: MMIO_VIRTUAL_BASE,
        }
    }

    pub fn map_mmio(&mut self, phys_addr: u64, size: u64) -> Result<MmioRegion, MmioMapError> {
        if phys_addr == 0 {
            return Err(MmioMapError::InvalidPhysicalAddress);
        }
        if size == 0 {
            return Err(MmioMapError::InvalidSize);
        }
        if (phys_addr & (MMIO_PAGE_SIZE - 1)) != 0 || (size & (MMIO_PAGE_SIZE - 1)) != 0 {
            return Err(MmioMapError::UnalignedAddress);
        }
        let phys_end = phys_addr
            .checked_add(size)
            .ok_or(MmioMapError::InvalidPhysicalAddress)?;

        for r in self.regions.iter().flatten() {
            let r_end = r.phys_addr + r.size;
            if phys_addr < r_end && phys_end > r.phys_addr {
                return Err(MmioMapError::OverlapConflict);
            }
        }

        let virt_addr = self.next_virt;
        let next_virt = virt_addr
            .checked_add(size)
            .ok_or(MmioMapError::TableFull)?;

        for slot in &mut self.regions {
            if slot.is_none() {
                let region = MmioRegion {
                    virt_addr,
                    phys_addr,
                    size,
                    flags: MMIO_FLAG_PRESENT | MMIO_FLAG_WRITABLE | MMIO_FLAG_PCD | MMIO_FLAG_NX,
                };
                *slot = Some(region);
                self.next_virt = next_virt;
                return Ok(region);
            }
        }
        Err(MmioMapError::TableFull)
    }

    pub fn unmap_mmio(&mut self, virt_addr: u64) -> Result<(), MmioMapError> {
        for slot in &mut self.regions {
            if let Some(r) = slot {
                if r.virt_addr == virt_addr {
                    *slot = None;
                    return Ok(());
                }
            }
        }
        Err(MmioMapError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mmio_map_unmap_and_conflict() {
        let mut mapper = MmioMapper::new();
        assert_eq!(mapper.map_mmio(0, 4096), Err(MmioMapError::InvalidPhysicalAddress));
        assert_eq!(mapper.map_mmio(0xFE00_0000, 0), Err(MmioMapError::InvalidSize));
        assert_eq!(mapper.map_mmio(0xFE00_0004, 4096), Err(MmioMapError::UnalignedAddress));

        let r1 = mapper.map_mmio(0xFE00_0000, 0x4000).unwrap();
        assert_eq!(r1.virt_addr, MMIO_VIRTUAL_BASE);
        assert_ne!(r1.flags & MMIO_FLAG_PCD, 0);
        assert_ne!(r1.flags & MMIO_FLAG_NX, 0);

        // Overlapping physical range rejected
        assert_eq!(
            mapper.map_mmio(0xFE00_2000, 0x1000),
            Err(MmioMapError::OverlapConflict)
        );

        mapper.unmap_mmio(r1.virt_addr).unwrap();
        assert!(mapper.map_mmio(0xFE00_0000, 0x4000).is_ok());
    }
}
