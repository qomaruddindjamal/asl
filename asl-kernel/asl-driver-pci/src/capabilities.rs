//! PCI / PCIe Capability Parsing, BAR Resource Validation, and MSI/MSI-X Descriptors
//!
//! Allocation-free, `no_std` implementation for DO-178C DAL-A compliance.

use crate::{BarType, PciAddress, PciConfigTransport};

/// Standard PCI Capability IDs
pub const PCI_CAP_ID_PM: u8 = 0x01;
pub const PCI_CAP_ID_MSI: u8 = 0x05;
pub const PCI_CAP_ID_VENDOR: u8 = 0x09;
pub const PCI_CAP_ID_PCIE: u8 = 0x10;
pub const PCI_CAP_ID_MSIX: u8 = 0x11;

/// PCI Status register bit 4: Capabilities List present
pub const PCI_STATUS_CAP_LIST: u16 = 0x0010;

/// Maximum capability chain walk iterations to prevent infinite loops on malformed config space
pub const MAX_PCI_CAP_WALK: usize = 48;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PciError {
    InvalidAddress,
    DeviceNotPresent,
    CapabilitiesNotSupported,
    MalformedCapabilityPointer,
    InvalidBarIndex,
    InvalidBarType,
    BarSizeZero,
    MsixTableOutOfBounds,
    MsixPbaOutOfBounds,
    MsiUnsupportedVectors,
}

/// Validated BAR resource including decoded base address and probed size.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PciBarResource {
    pub index: u8,
    pub bar_type: BarType,
    pub base_address: u64,
    pub size: u64,
    pub is_64bit: bool,
    pub prefetchable: bool,
}

impl PciBarResource {
    pub const fn empty(index: u8) -> Self {
        Self {
            index,
            bar_type: BarType::None,
            base_address: 0,
            size: 0,
            is_64bit: false,
            prefetchable: false,
        }
    }

    pub fn is_memory(&self) -> bool {
        matches!(
            self.bar_type,
            BarType::Memory32 { .. } | BarType::Memory64 { .. }
        )
    }

    pub fn validate(&self) -> Result<(), PciError> {
        if self.index >= 6 {
            return Err(PciError::InvalidBarIndex);
        }
        if matches!(self.bar_type, BarType::None) {
            return Err(PciError::InvalidBarType);
        }
        if self.size == 0 {
            return Err(PciError::BarSizeZero);
        }
        Ok(())
    }
}

/// Probe a BAR's size safely by writing all-1s, reading the mask, and restoring the original value.
///
/// # Safety
/// Caller must ensure `addr` points to a valid PCI device and memory/IO decoding is disabled
/// if probing live hardware.
pub unsafe fn probe_bar_resource<T: PciConfigTransport>(
    transport: &T,
    addr: PciAddress,
    bar_index: u8,
) -> Result<PciBarResource, PciError> {
    if bar_index >= 6 {
        return Err(PciError::InvalidBarIndex);
    }
    let offset = 0x10 + bar_index * 4;
    let orig_low = transport.read_u32(addr, offset);
    if orig_low == 0 || orig_low == 0xFFFF_FFFF {
        return Ok(PciBarResource::empty(bar_index));
    }

    // I/O Space BAR
    if (orig_low & 0x01) != 0 {
        transport.write_u32(addr, offset, 0xFFFF_FFFF);
        let mask_low = transport.read_u32(addr, offset);
        transport.write_u32(addr, offset, orig_low);

        let masked = mask_low & 0xFFFF_FFFC;
        if masked == 0 {
            return Ok(PciBarResource::empty(bar_index));
        }
        let size = (!(masked) + 1) as u64 & 0xFFFF_FFFF;
        let port = (orig_low & 0xFFFC) as u16;
        return Ok(PciBarResource {
            index: bar_index,
            bar_type: BarType::IoPort { port },
            base_address: port as u64,
            size,
            is_64bit: false,
            prefetchable: false,
        });
    }

    // Memory Space BAR
    let mem_type = (orig_low >> 1) & 0x03;
    let prefetchable = (orig_low & 0x08) != 0;

    if mem_type == 0x02 {
        // 64-bit Memory BAR
        if bar_index >= 5 {
            return Err(PciError::InvalidBarIndex);
        }
        let orig_high = transport.read_u32(addr, offset + 4);
        transport.write_u32(addr, offset, 0xFFFF_FFFF);
        transport.write_u32(addr, offset + 4, 0xFFFF_FFFF);
        let mask_low = transport.read_u32(addr, offset);
        let mask_high = transport.read_u32(addr, offset + 4);
        transport.write_u32(addr, offset, orig_low);
        transport.write_u32(addr, offset + 4, orig_high);

        let full_mask = ((mask_high as u64) << 32) | ((mask_low & 0xFFFF_FFF0) as u64);
        if full_mask == 0 {
            return Ok(PciBarResource::empty(bar_index));
        }
        let size = (!full_mask).wrapping_add(1);
        let base_address = ((orig_high as u64) << 32) | ((orig_low & 0xFFFF_FFF0) as u64);
        Ok(PciBarResource {
            index: bar_index,
            bar_type: BarType::Memory64 {
                address: base_address,
                prefetchable,
            },
            base_address,
            size,
            is_64bit: true,
            prefetchable,
        })
    } else {
        // 32-bit Memory BAR
        transport.write_u32(addr, offset, 0xFFFF_FFFF);
        let mask_low = transport.read_u32(addr, offset);
        transport.write_u32(addr, offset, orig_low);

        let masked = mask_low & 0xFFFF_FFF0;
        if masked == 0 {
            return Ok(PciBarResource::empty(bar_index));
        }
        let size = ((!masked).wrapping_add(1)) as u64;
        let base_address = (orig_low & 0xFFFF_FFF0) as u64;
        Ok(PciBarResource {
            index: bar_index,
            bar_type: BarType::Memory32 {
                address: base_address as u32,
                prefetchable,
            },
            base_address,
            size,
            is_64bit: false,
            prefetchable,
        })
    }
}

/// Parsed PCIe Capability (ID 0x10)
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PcieCapability {
    pub cap_offset: u8,
    pub version: u8,
    pub device_port_type: u8,
    pub slot_implemented: bool,
    pub device_capabilities: u32,
    pub link_capabilities: u32,
    pub link_status: u16,
    pub max_link_speed: u8,
    pub max_link_width: u8,
    pub current_link_speed: u8,
    pub current_link_width: u8,
}

/// Parsed MSI Capability (ID 0x05)
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MsiCapability {
    pub cap_offset: u8,
    pub message_control: u16,
    pub is_64bit: bool,
    pub per_vector_masking: bool,
    pub max_vectors: u8,
    pub enabled: bool,
}

impl MsiCapability {
    pub fn validate(&self) -> Result<(), PciError> {
        if self.max_vectors == 0 || self.max_vectors > 32 || !self.max_vectors.is_power_of_two() {
            return Err(PciError::MsiUnsupportedVectors);
        }
        Ok(())
    }
}

/// Parsed MSI-X Capability (ID 0x11)
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MsixCapability {
    pub cap_offset: u8,
    pub message_control: u16,
    pub table_size: u16,
    pub table_bir: u8,
    pub table_offset: u32,
    pub pba_bir: u8,
    pub pba_offset: u32,
    pub enabled: bool,
    pub function_mask: bool,
}

impl MsixCapability {
    /// Validate that MSI-X Table and PBA reside within valid Memory BARs.
    pub fn validate_against_bars(&self, bars: &[PciBarResource; 6]) -> Result<(), PciError> {
        if self.table_bir >= 6 {
            return Err(PciError::InvalidBarIndex);
        }
        if self.pba_bir >= 6 {
            return Err(PciError::InvalidBarIndex);
        }
        let table_bar = &bars[self.table_bir as usize];
        if !table_bar.is_memory() || table_bar.size == 0 {
            return Err(PciError::MsixTableOutOfBounds);
        }
        let table_bytes = (self.table_size as u64) * 16;
        let table_end = (self.table_offset as u64)
            .checked_add(table_bytes)
            .ok_or(PciError::MsixTableOutOfBounds)?;
        if table_end > table_bar.size {
            return Err(PciError::MsixTableOutOfBounds);
        }

        let pba_bar = &bars[self.pba_bir as usize];
        if !pba_bar.is_memory() || pba_bar.size == 0 {
            return Err(PciError::MsixPbaOutOfBounds);
        }
        let pba_qwords = (self.table_size as u64 + 63) / 64;
        let pba_bytes = pba_qwords * 8;
        let pba_end = (self.pba_offset as u64)
            .checked_add(pba_bytes)
            .ok_or(PciError::MsixPbaOutOfBounds)?;
        if pba_end > pba_bar.size {
            return Err(PciError::MsixPbaOutOfBounds);
        }

        Ok(())
    }
}

/// Summary of all parsed capabilities for a PCI device.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PciCapabilities {
    pub pcie: Option<PcieCapability>,
    pub msi: Option<MsiCapability>,
    pub msix: Option<MsixCapability>,
    pub capability_count: usize,
}

impl PciCapabilities {
    pub const fn empty() -> Self {
        Self {
            pcie: None,
            msi: None,
            msix: None,
            capability_count: 0,
        }
    }
}

/// Safely walk and parse the PCI capability list for a device.
///
/// # Safety
/// Caller must ensure `addr` is a valid PCI BDF.
pub unsafe fn parse_capabilities<T: PciConfigTransport>(
    transport: &T,
    addr: PciAddress,
) -> Result<PciCapabilities, PciError> {
    let vendor_id = transport.read_u16(addr, 0x00);
    if vendor_id == 0xFFFF || vendor_id == 0x0000 {
        return Err(PciError::DeviceNotPresent);
    }

    let status = transport.read_u16(addr, 0x06);
    if (status & PCI_STATUS_CAP_LIST) == 0 {
        return Err(PciError::CapabilitiesNotSupported);
    }

    let mut ptr = transport.read_u8(addr, 0x34) & 0xFC;
    let mut caps = PciCapabilities::empty();
    let mut visited = 0usize;

    while ptr != 0 && visited < MAX_PCI_CAP_WALK {
        if ptr < 0x40 {
            return Err(PciError::MalformedCapabilityPointer);
        }
        let header = transport.read_u16(addr, ptr);
        let cap_id = (header & 0xFF) as u8;
        let next_ptr = ((header >> 8) as u8) & 0xFC;

        caps.capability_count += 1;

        match cap_id {
            PCI_CAP_ID_MSI => {
                let ctrl = transport.read_u16(addr, ptr + 2);
                let mmc = ((ctrl >> 1) & 0x07) as u8;
                let max_vectors = if mmc <= 5 { 1u8 << mmc } else { 32 };
                caps.msi = Some(MsiCapability {
                    cap_offset: ptr,
                    message_control: ctrl,
                    is_64bit: (ctrl & (1 << 7)) != 0,
                    per_vector_masking: (ctrl & (1 << 8)) != 0,
                    max_vectors,
                    enabled: (ctrl & 0x01) != 0,
                });
            }
            PCI_CAP_ID_PCIE => {
                let pcie_caps = transport.read_u16(addr, ptr + 2);
                let dev_caps = transport.read_u32(addr, ptr + 4);
                let link_caps = transport.read_u32(addr, ptr + 0x0C);
                let link_status = transport.read_u16(addr, ptr + 0x12);
                caps.pcie = Some(PcieCapability {
                    cap_offset: ptr,
                    version: (pcie_caps & 0x0F) as u8,
                    device_port_type: ((pcie_caps >> 4) & 0x0F) as u8,
                    slot_implemented: (pcie_caps & (1 << 8)) != 0,
                    device_capabilities: dev_caps,
                    link_capabilities: link_caps,
                    link_status,
                    max_link_speed: (link_caps & 0x0F) as u8,
                    max_link_width: ((link_caps >> 4) & 0x3F) as u8,
                    current_link_speed: (link_status & 0x0F) as u8,
                    current_link_width: ((link_status >> 4) & 0x3F) as u8,
                });
            }
            PCI_CAP_ID_MSIX => {
                let ctrl = transport.read_u16(addr, ptr + 2);
                let table_reg = transport.read_u32(addr, ptr + 4);
                let pba_reg = transport.read_u32(addr, ptr + 8);
                let table_size = (ctrl & 0x07FF) + 1;
                caps.msix = Some(MsixCapability {
                    cap_offset: ptr,
                    message_control: ctrl,
                    table_size,
                    table_bir: (table_reg & 0x07) as u8,
                    table_offset: table_reg & !0x07,
                    pba_bir: (pba_reg & 0x07) as u8,
                    pba_offset: pba_reg & !0x07,
                    enabled: (ctrl & (1 << 15)) != 0,
                    function_mask: (ctrl & (1 << 14)) != 0,
                });
            }
            _ => {}
        }

        ptr = next_ptr;
        visited += 1;
    }

    Ok(caps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::cell::RefCell;

    struct MockConfigSpace {
        regs: RefCell<[u32; 64]>,
    }

    impl MockConfigSpace {
        fn new() -> Self {
            Self {
                regs: RefCell::new([0xFFFF_FFFF; 64]),
            }
        }

        fn set_u32(&self, offset: u8, val: u32) {
            self.regs.borrow_mut()[(offset as usize) / 4] = val;
        }
    }

    impl PciConfigTransport for MockConfigSpace {
        unsafe fn read_u32(&self, _addr: PciAddress, offset: u8) -> u32 {
            self.regs.borrow()[(offset as usize) / 4]
        }

        unsafe fn write_u32(&self, _addr: PciAddress, offset: u8, value: u32) {
            let idx = (offset as usize) / 4;
            if value == 0xFFFF_FFFF && idx == 4 {
                // Simulate 4KB Memory32 BAR0
                self.regs.borrow_mut()[idx] = 0xFFFF_F000;
            } else {
                self.regs.borrow_mut()[idx] = value;
            }
        }
    }

    #[test]
    fn test_parse_pcie_msi_msix_capabilities() {
        let mock = MockConfigSpace::new();
        let addr = PciAddress::new(0, 1, 0);

        // Vendor = 0x8086, Device = 0x1234
        mock.set_u32(0x00, 0x1234_8086);
        // Status = Capabilities List (bit 4 = 0x10)
        mock.set_u32(0x04, 0x0010_0000);
        // Cap ptr = 0x40
        mock.set_u32(0x34, 0x0000_0040);

        // 0x40: MSI Cap (ID=0x05, Next=0x50, Ctrl=0x0082 -> 64-bit, 2 vectors)
        mock.set_u32(0x40, 0x0082_5005);
        // 0x50: PCIe Cap (ID=0x10, Next=0x70, Ver=2, Type=0 Endpoint)
        mock.set_u32(0x50, 0x0002_7010);
        mock.set_u32(0x54, 0x0000_0001); // DevCap
        mock.set_u32(0x5C, 0x0000_0043); // LinkCap: Gen3 (3), x4 (4)
        mock.set_u32(0x60, 0x0043_0000); // LinkStatus at +0x12: Gen3 (3), x4 (4)

        // 0x70: MSI-X Cap (ID=0x11, Next=0x00, TableSize=4 (encoded 3))
        mock.set_u32(0x70, 0x0003_0011);
        mock.set_u32(0x74, 0x0000_1000); // Table BIR=0, Offset=0x1000
        mock.set_u32(0x78, 0x0000_2000); // PBA BIR=0, Offset=0x2000

        let caps = unsafe { parse_capabilities(&mock, addr) }.unwrap();
        assert_eq!(caps.capability_count, 3);

        let msi = caps.msi.unwrap();
        assert!(msi.is_64bit);
        assert_eq!(msi.max_vectors, 2);
        assert!(msi.validate().is_ok());

        let pcie = caps.pcie.unwrap();
        assert_eq!(pcie.version, 2);
        assert_eq!(pcie.max_link_speed, 3);
        assert_eq!(pcie.max_link_width, 4);

        let msix = caps.msix.unwrap();
        assert_eq!(msix.table_size, 4);
        assert_eq!(msix.table_bir, 0);
        assert_eq!(msix.table_offset, 0x1000);
        assert_eq!(msix.pba_offset, 0x2000);

        let mut bars = [PciBarResource::empty(0); 6];
        bars[0] = PciBarResource {
            index: 0,
            bar_type: BarType::Memory32 {
                address: 0xFE00_0000,
                prefetchable: false,
            },
            base_address: 0xFE00_0000,
            size: 0x4000,
            is_64bit: false,
            prefetchable: false,
        };
        assert!(msix.validate_against_bars(&bars).is_ok());

        // Out-of-bounds MSI-X table check
        bars[0].size = 0x1010;
        assert_eq!(
            msix.validate_against_bars(&bars),
            Err(PciError::MsixTableOutOfBounds)
        );
    }

    #[test]
    fn test_probe_bar_resource_and_absent_device() {
        let mock = MockConfigSpace::new();
        let addr = PciAddress::new(0, 2, 0);
        // Absent device
        assert_eq!(
            unsafe { parse_capabilities(&mock, addr) },
            Err(PciError::DeviceNotPresent)
        );

        // Set BAR0 to 0xFE00_0000 (32-bit non-prefetchable)
        mock.set_u32(0x10, 0xFE00_0000);
        let bar0 = unsafe { probe_bar_resource(&mock, addr, 0) }.unwrap();
        assert_eq!(bar0.base_address, 0xFE00_0000);
        assert_eq!(bar0.size, 0x1000);
        assert!(bar0.validate().is_ok());
        assert_eq!(
            unsafe { probe_bar_resource(&mock, addr, 6) },
            Err(PciError::InvalidBarIndex)
        );
    }
}
