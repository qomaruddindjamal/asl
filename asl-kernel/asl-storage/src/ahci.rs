//! AHCI (Advanced Host Controller Interface) SATA HBA Discovery & Memory Layout
//! Standard Serial ATA AHCI 1.3.1 Specification

use crate::block::{StorageError, StorageResult};
use asl_driver_pci::{BarType, PciDeviceDescriptor};

pub const AHCI_PCI_CLASS_MASS_STORAGE: u8 = 0x01;
pub const AHCI_PCI_SUBCLASS_SATA: u8 = 0x06;
pub const AHCI_PCI_PROG_IF_AHCI: u8 = 0x01;

pub const HBA_GHC_AE: u32 = 1 << 31; // AHCI Enable
pub const HBA_GHC_IE: u32 = 1 << 1; // Interrupt Enable
pub const HBA_GHC_HR: u32 = 1 << 0; // HBA Reset

pub const HBA_PX_CMD_ST: u32 = 1 << 0; // Start
pub const HBA_PX_CMD_FRE: u32 = 1 << 4; // FIS Receive Enable
pub const HBA_PX_CMD_FR: u32 = 1 << 14; // FIS Receive Running
pub const HBA_PX_CMD_CR: u32 = 1 << 15; // Command List Running

pub const SATA_SIG_ATA: u32 = 0x00000101; // SATA Drive
pub const SATA_SIG_ATAPI: u32 = 0xEB140101; // SATAPI Drive
pub const SATA_SIG_SEMB: u32 = 0xC33C0101; // Enclosure Management
pub const SATA_SIG_PM: u32 = 0x96690101; // Port Multiplier

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AhciPortType {
    None,
    Sata,
    Satapi,
    Enclosure,
    PortMultiplier,
}

/// Generic Host Control (GHC) Memory Registers
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct HbaGenericHostControl {
    pub cap: u32,     // 0x00, Host Capability
    pub ghc: u32,     // 0x04, Global Host Control
    pub is: u32,      // 0x08, Interrupt Status
    pub pi: u32,      // 0x0C, Ports Implemented
    pub vs: u32,      // 0x10, Version
    pub ccc_ctl: u32, // 0x14, Command Coalescing Control
    pub ccc_pts: u32, // 0x18, Command Coalescing Ports
    pub em_loc: u32,  // 0x1C, Enclosure Management Location
    pub em_ctl: u32,  // 0x20, Enclosure Management Control
    pub cap2: u32,    // 0x24, Host Capabilities Extended
    pub bohc: u32,    // 0x28, BIOS/OS Handoff Control and Status
}

/// Port Memory Registers
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct HbaPortRegisters {
    pub clb: u32,         // 0x00, Command List Base Address (1KB aligned)
    pub clbu: u32,        // 0x04, Command List Base Address Upper 32-bits
    pub fb: u32,          // 0x08, FIS Base Address (256B aligned)
    pub fbu: u32,         // 0x0C, FIS Base Address Upper 32-bits
    pub is: u32,          // 0x10, Interrupt Status
    pub ie: u32,          // 0x14, Interrupt Enable
    pub cmd: u32,         // 0x18, Command and Status
    pub rsv0: u32,        // 0x1C, Reserved
    pub tfd: u32,         // 0x20, Task File Data
    pub sig: u32,         // 0x24, Signature
    pub ssts: u32,        // 0x28, SATA Status (SCR0: SStatus)
    pub sctl: u32,        // 0x2C, SATA Control (SCR2: SControl)
    pub serr: u32,        // 0x30, SATA Error (SCR1: SError)
    pub sact: u32,        // 0x34, SATA Active (SCR3: SActive)
    pub ci: u32,          // 0x38, Command Issue
    pub sntf: u32,        // 0x3C, SATA Notification (SCR4: SNotification)
    pub fbs: u32,         // 0x40, FIS-based Switching Control
    pub devslp: u32,      // 0x44, Device Sleep
    pub rsv1: [u32; 10],  // 0x48-0x6F, Reserved
    pub vendor: [u32; 4], // 0x70-0x7F, Vendor specific
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct HbaPort {
    pub port_num: u8,
    pub port_type: AhciPortType,
    pub base_addr: usize,
    pub implemented: bool,
}

impl HbaPort {
    pub const fn empty() -> Self {
        Self {
            port_num: 0,
            port_type: AhciPortType::None,
            base_addr: 0,
            implemented: false,
        }
    }
}

pub struct AhciController {
    pub abar_mmio: usize,
    pub ports: [HbaPort; 32],
    pub port_count: usize,
    pub ports_implemented_mask: u32,
    pub version: u32,
}

impl AhciController {
    pub const fn new() -> Self {
        Self {
            abar_mmio: 0,
            ports: [HbaPort::empty(); 32],
            port_count: 0,
            ports_implemented_mask: 0,
            version: 0,
        }
    }

    /// Check if a PCI device matches an AHCI SATA Controller
    pub fn is_ahci_pci(dev: &PciDeviceDescriptor) -> bool {
        dev.class_code == AHCI_PCI_CLASS_MASS_STORAGE
            && dev.subclass == AHCI_PCI_SUBCLASS_SATA
            && dev.prog_if == AHCI_PCI_PROG_IF_AHCI
    }

    /// Discover AHCI controller from PCI device descriptor and validate BAR5 (ABAR)
    pub fn probe_pci(dev: &PciDeviceDescriptor) -> StorageResult<Self> {
        if !Self::is_ahci_pci(dev) {
            return Err(StorageError::DeviceNotFound);
        }

        // AHCI specifies BAR5 is the AHCI Base Address (ABAR) in Memory MMIO space
        let mmio_addr = match dev.bars[5].bar_type {
            BarType::Memory32 { address, .. } => address as usize,
            BarType::Memory64 { address, .. } => address as usize,
            _ => return Err(StorageError::CorruptedMetadata),
        };

        if mmio_addr == 0 {
            return Err(StorageError::InvalidParameter);
        }

        let mut controller = Self::new();
        controller.abar_mmio = mmio_addr;
        Ok(controller)
    }

    /// Read HBA Generic Host Control Registers from MMIO
    pub unsafe fn inspect_hba(&mut self) -> StorageResult<()> {
        if self.abar_mmio == 0 {
            return Err(StorageError::NotMounted);
        }

        let ghc_ptr = self.abar_mmio as *const HbaGenericHostControl;
        self.ports_implemented_mask = core::ptr::read_volatile(core::ptr::addr_of!((*ghc_ptr).pi));
        self.version = core::ptr::read_volatile(core::ptr::addr_of!((*ghc_ptr).vs));

        let mut count = 0;
        for i in 0..32 {
            if (self.ports_implemented_mask & (1 << i)) != 0 {
                let port_addr = self.abar_mmio + 0x100 + (i * 0x80);
                let port_ptr = port_addr as *const HbaPortRegisters;

                let ssts = core::ptr::read_volatile(core::ptr::addr_of!((*port_ptr).ssts));
                let sig = core::ptr::read_volatile(core::ptr::addr_of!((*port_ptr).sig));

                // Device detection flags (SStatus bits 0..3: DET 3 = Device present & Comm established)
                let det = ssts & 0x0F;
                let ipm = (ssts >> 8) & 0x0F;

                let port_type = if det == 3 && ipm == 1 {
                    match sig {
                        SATA_SIG_ATA => AhciPortType::Sata,
                        SATA_SIG_ATAPI => AhciPortType::Satapi,
                        SATA_SIG_SEMB => AhciPortType::Enclosure,
                        SATA_SIG_PM => AhciPortType::PortMultiplier,
                        _ => AhciPortType::None,
                    }
                } else {
                    AhciPortType::None
                };

                self.ports[count] = HbaPort {
                    port_num: i as u8,
                    port_type,
                    base_addr: port_addr,
                    implemented: true,
                };
                count += 1;
            }
        }
        self.port_count = count;
        Ok(())
    }
}


/// Trait abstraksi pembacaan register MMIO AHCI (volatile read atau mock untuk host test).
pub trait AhciMmioReader {
    fn read_u32(&self, offset: usize) -> u32;
}

/// Selaras dengan `DeviceClassHint::AhciSata` (`0x01 / 0x06 / 0x01`) di `asl-driver-pci::discovery`.
pub const fn is_ahci_controller(class_code: u8, subclass: u8, prog_if: u8) -> bool {
    class_code == AHCI_PCI_CLASS_MASS_STORAGE
        && subclass == AHCI_PCI_SUBCLASS_SATA
        && prog_if == AHCI_PCI_PROG_IF_AHCI
}

impl AhciController {
    /// Probing port AHCI secara aman melalui trait `AhciMmioReader` tanpa pointer mentah.
    pub fn probe_ports(&mut self, mmio: &impl AhciMmioReader) -> StorageResult<usize> {
        let pi = mmio.read_u32(0x0C);
        let vs = mmio.read_u32(0x10);
        self.ports_implemented_mask = pi;
        self.version = vs;

        let mut active_count = 0usize;
        for i in 0..32usize {
            if (pi & (1u32 << i)) == 0 {
                self.ports[i] = HbaPort::empty();
                continue;
            }
            let port_offset = 0x100 + (i * 0x80);
            let ssts = mmio.read_u32(port_offset + 0x28);
            let sig = mmio.read_u32(port_offset + 0x24);
            let det = ssts & 0x0F;
            let ipm = (ssts >> 8) & 0x0F;
            let port_type = if det == 3 && ipm == 1 {
                match sig {
                    SATA_SIG_ATA => AhciPortType::Sata,
                    SATA_SIG_ATAPI => AhciPortType::Satapi,
                    SATA_SIG_SEMB => AhciPortType::Enclosure,
                    SATA_SIG_PM => AhciPortType::PortMultiplier,
                    _ => AhciPortType::None,
                }
            } else {
                AhciPortType::None
            };
            self.ports[i] = HbaPort {
                port_num: i as u8,
                port_type,
                base_addr: self.abar_mmio.wrapping_add(port_offset),
                implemented: true,
            };
            if port_type != AhciPortType::None {
                active_count += 1;
            }
        }
        self.port_count = active_count;
        Ok(active_count)
    }
}

#[cfg(test)]
mod rnd2_ahci_tests {
    use super::*;

    struct MockAhciMmio {
        regs: [(usize, u32); 16],
        len: usize,
    }

    impl MockAhciMmio {
        fn new() -> Self {
            Self {
                regs: [(0, 0); 16],
                len: 0,
            }
        }
        fn set(&mut self, offset: usize, val: u32) {
            self.regs[self.len] = (offset, val);
            self.len += 1;
        }
    }

    impl AhciMmioReader for MockAhciMmio {
        fn read_u32(&self, offset: usize) -> u32 {
            for i in 0..self.len {
                if self.regs[i].0 == offset {
                    return self.regs[i].1;
                }
            }
            0
        }
    }

    #[test]
    fn test_is_ahci_controller_classification() {
        assert!(is_ahci_controller(0x01, 0x06, 0x01));
        assert!(!is_ahci_controller(0x01, 0x08, 0x02)); // NVMe
        assert!(!is_ahci_controller(0x01, 0x04, 0x00)); // RAID
    }

    #[test]
    fn test_probe_ports_with_mock_mmio() {
        let mut mmio = MockAhciMmio::new();
        // Ports 0, 1, 2 implemented (0b111), AHCI v1.3.1 (0x0001_0301)
        mmio.set(0x0C, 0b111);
        mmio.set(0x10, 0x0001_0301);

        // Port 0: SATA drive active (DET=3, IPM=1)
        mmio.set(0x100 + 0x28, 0x103);
        mmio.set(0x100 + 0x24, SATA_SIG_ATA);

        // Port 1: SATAPI drive active (DET=3, IPM=1)
        mmio.set(0x180 + 0x28, 0x103);
        mmio.set(0x180 + 0x24, SATA_SIG_ATAPI);

        // Port 2: Implemented but no device present (DET=0)
        mmio.set(0x200 + 0x28, 0x000);

        let mut ctrl = AhciController::new();
        ctrl.abar_mmio = 0xFEBF_0000;
        let active = ctrl.probe_ports(&mmio).unwrap();

        assert_eq!(ctrl.version, 0x0001_0301);
        assert_eq!(ctrl.ports_implemented_mask, 0b111);
        assert_eq!(active, 2);
        assert_eq!(ctrl.port_count, 2);
        assert_eq!(ctrl.ports[0].port_type, AhciPortType::Sata);
        assert_eq!(ctrl.ports[1].port_type, AhciPortType::Satapi);
        assert_eq!(ctrl.ports[2].port_type, AhciPortType::None);
        assert!(ctrl.ports[2].implemented);
    }
}

// -----------------------------------------------------------------------------
// V107-STOR-AHCI-001 (Phase A): AHCI 1.3.1 DMA Structures & ATA Command Builders
// -----------------------------------------------------------------------------

pub const ATA_CMD_IDENTIFY: u8 = 0xEC;
pub const ATA_CMD_READ_DMA_EXT: u8 = 0x25;
pub const ATA_CMD_WRITE_DMA_EXT: u8 = 0x35;
pub const FIS_TYPE_REG_H2D: u8 = 0x27;

pub const AHCI_CLB_ALIGN: u64 = 1024;
pub const AHCI_FB_ALIGN: u64 = 256;
pub const AHCI_CTBA_ALIGN: u64 = 128;

/// Host-to-Device Register FIS (20 bytes, AHCI 1.3.1 / SATA Rev 3.x).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct FisRegH2D {
    pub fis_type: u8,
    pub flags: u8, // bit 7 = C (1 = command, 0 = control)
    pub command: u8,
    pub featurel: u8,
    pub lba0: u8,
    pub lba1: u8,
    pub lba2: u8,
    pub device: u8,
    pub lba3: u8,
    pub lba4: u8,
    pub lba5: u8,
    pub featureh: u8,
    pub countl: u8,
    pub counth: u8,
    pub icc: u8,
    pub control: u8,
    pub rsv1: [u8; 4],
}

impl FisRegH2D {
    pub const fn new_command(command: u8, lba: u64, sector_count: u16, lba_mode: bool) -> Self {
        Self {
            fis_type: FIS_TYPE_REG_H2D,
            flags: 0x80, // C = 1
            command,
            featurel: 0,
            lba0: (lba & 0xFF) as u8,
            lba1: ((lba >> 8) & 0xFF) as u8,
            lba2: ((lba >> 16) & 0xFF) as u8,
            device: if lba_mode { 1 << 6 } else { 0 },
            lba3: ((lba >> 24) & 0xFF) as u8,
            lba4: ((lba >> 32) & 0xFF) as u8,
            lba5: ((lba >> 40) & 0xFF) as u8,
            featureh: 0,
            countl: (sector_count & 0xFF) as u8,
            counth: ((sector_count >> 8) & 0xFF) as u8,
            icc: 0,
            control: 0,
            rsv1: [0; 4],
        }
    }

    pub const fn identify() -> Self {
        Self::new_command(ATA_CMD_IDENTIFY, 0, 0, false)
    }

    pub const fn read_dma_ext(lba: u64, sector_count: u16) -> Self {
        Self::new_command(ATA_CMD_READ_DMA_EXT, lba, sector_count, true)
    }

    pub const fn write_dma_ext(lba: u64, sector_count: u16) -> Self {
        Self::new_command(ATA_CMD_WRITE_DMA_EXT, lba, sector_count, true)
    }
}

/// AHCI Command Header (32 bytes, AHCI 1.3.1 §4.2.2).
#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct AhciCommandHeader {
    pub flags: u16, // CFL[4:0], A[5], W[6], P[7], R[8], B[9], C[10], PMP[15:12]
    pub prdtl: u16, // Physical Region Descriptor Table Length (entries)
    pub prdbc: u32, // Physical Region Descriptor Byte Count transferred
    pub ctba: u32,  // Command Table Descriptor Base Address (128B aligned)
    pub ctbau: u32, // Command Table Descriptor Base Address Upper 32-bits
    pub rsv1: [u32; 4],
}

/// AHCI Physical Region Descriptor Table (PRDT) Entry (16 bytes, AHCI 1.3.1 §4.2.3.3).
#[repr(C)]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq)]
pub struct AhciPrdtEntry {
    pub dba: u32,  // Data Base Address (word-aligned, bit 0 must be 0)
    pub dbau: u32, // Data Base Address Upper 32-bits
    pub rsv0: u32,
    pub dbc: u32,  // Byte count minus 1 (bits 21:0); bit 31 = Interrupt on Completion
}

impl AhciPrdtEntry {
    pub fn new(phys_addr: u64, byte_len: u32, interrupt_on_completion: bool) -> StorageResult<Self> {
        if phys_addr == 0 || (phys_addr & 1) != 0 || byte_len == 0 || byte_len > (4 * 1024 * 1024) {
            return Err(StorageError::InvalidParameter);
        }
        let dbc = (byte_len - 1) | if interrupt_on_completion { 1 << 31 } else { 0 };
        Ok(Self {
            dba: (phys_addr & 0xFFFF_FFFF) as u32,
            dbau: (phys_addr >> 32) as u32,
            rsv0: 0,
            dbc,
        })
    }
}

/// Validate AHCI 1.3.1 physical DMA addresses and alignment before programming HBA registers.
pub fn validate_ahci_dma_layout(
    clb_phys: u64,
    fb_phys: u64,
    ctba_phys: u64,
    buf_phys: u64,
    buf_len: usize,
) -> StorageResult<()> {
    if clb_phys == 0 || fb_phys == 0 || ctba_phys == 0 || buf_phys == 0 || buf_len == 0 {
        return Err(StorageError::InvalidParameter);
    }
    if (clb_phys & (AHCI_CLB_ALIGN - 1)) != 0
        || (fb_phys & (AHCI_FB_ALIGN - 1)) != 0
        || (ctba_phys & (AHCI_CTBA_ALIGN - 1)) != 0
        || (buf_phys & 1) != 0
    {
        return Err(StorageError::InvalidParameter);
    }
    if buf_phys.checked_add(buf_len as u64).is_none() {
        return Err(StorageError::InvalidParameter);
    }
    Ok(())
}

#[cfg(test)]
mod v107_ahci_dma_tests {
    use super::*;

    #[test]
    fn test_ahci_struct_sizes_match_spec() {
        assert_eq!(core::mem::size_of::<FisRegH2D>(), 20);
        assert_eq!(core::mem::size_of::<AhciCommandHeader>(), 32);
        assert_eq!(core::mem::size_of::<AhciPrdtEntry>(), 16);
    }

    #[test]
    fn test_fis_command_builders() {
        let id = FisRegH2D::identify();
        assert_eq!(id.fis_type, FIS_TYPE_REG_H2D);
        assert_eq!(id.command, ATA_CMD_IDENTIFY);
        assert_eq!(id.flags, 0x80);

        let rd = FisRegH2D::read_dma_ext(0x0012_3456_789A, 8);
        assert_eq!(rd.command, ATA_CMD_READ_DMA_EXT);
        assert_eq!(rd.lba0, 0x9A);
        assert_eq!(rd.lba1, 0x78);
        assert_eq!(rd.lba2, 0x56);
        assert_eq!(rd.lba3, 0x34);
        assert_eq!(rd.lba4, 0x12);
        assert_eq!(rd.countl, 8);
        assert_eq!(rd.device, 1 << 6);

        let wr = FisRegH2D::write_dma_ext(1, 2);
        assert_eq!(wr.command, ATA_CMD_WRITE_DMA_EXT);
        assert_eq!(wr.lba0, 1);
        assert_eq!(wr.countl, 2);
    }

    #[test]
    fn test_prdt_and_dma_alignment_validation() {
        let entry = AhciPrdtEntry::new(0x0020_0000, 512, true).unwrap();
        assert_eq!(entry.dba, 0x0020_0000);
        assert_eq!(entry.dbau, 0);
        assert_eq!(entry.dbc, 511 | (1 << 31));
        assert!(AhciPrdtEntry::new(0x0020_0001, 512, false).is_err()); // odd addr
        assert!(AhciPrdtEntry::new(0, 512, false).is_err());

        assert!(validate_ahci_dma_layout(0x100000, 0x101000, 0x102000, 0x103000, 512).is_ok());
        assert!(validate_ahci_dma_layout(0x100080, 0x101000, 0x102000, 0x103000, 512).is_err()); // CLB < 1K align
        assert!(validate_ahci_dma_layout(0x100000, 0x101010, 0x102000, 0x103000, 512).is_err()); // FB < 256B align
        assert!(validate_ahci_dma_layout(0x100000, 0x101000, 0x102008, 0x103000, 512).is_err()); // CTBA < 128B align
        assert!(validate_ahci_dma_layout(0x100000, 0x101000, 0x102000, u64::MAX - 4, 16).is_err()); // overflow
    }
}

// -----------------------------------------------------------------------------
// V107-STOR-AHCI-001 (Phase B): ATA IDENTIFY DEVICE (0xEC) Parser
// -----------------------------------------------------------------------------

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct IdentifyDeviceInfo {
    pub model: [u8; 40],
    pub serial: [u8; 20],
    pub firmware: [u8; 8],
    pub lba48_supported: bool,
    pub total_sectors: u64,
    pub logical_sector_size: u32,
}

fn copy_ata_string(dst: &mut [u8], src_words: &[u8]) {
    let mut i = 0;
    while i + 1 < dst.len() && i + 1 < src_words.len() {
        // ATA strings are byte-swapped per 16-bit word.
        dst[i] = src_words[i + 1];
        dst[i + 1] = src_words[i];
        i += 2;
    }
}

/// Parse a 512-byte ATA IDENTIFY DEVICE (0xEC) DMA response buffer.
pub fn parse_identify_device(buf: &[u8; 512]) -> IdentifyDeviceInfo {
    let mut model = [b' '; 40];
    let mut serial = [b' '; 20];
    let mut firmware = [b' '; 8];
    copy_ata_string(&mut serial, &buf[20..40]);     // Words 10..19
    copy_ata_string(&mut firmware, &buf[46..54]);   // Words 23..26
    copy_ata_string(&mut model, &buf[54..94]);      // Words 27..46

    let word83 = u16::from_le_bytes([buf[166], buf[167]]);
    let lba48_supported = (word83 & (1 << 10)) != 0;

    let total_sectors = if lba48_supported {
        u64::from_le_bytes([
            buf[200], buf[201], buf[202], buf[203], buf[204], buf[205], buf[206], buf[207],
        ])
    } else {
        u32::from_le_bytes([buf[120], buf[121], buf[122], buf[123]]) as u64
    };

    let word106 = u16::from_le_bytes([buf[212], buf[213]]);
    let logical_sector_size = if (word106 & (1 << 14)) != 0
        && (word106 & (1 << 15)) == 0
        && (word106 & (1 << 12)) != 0
    {
        u32::from_le_bytes([buf[234], buf[235], buf[236], buf[237]]) * 2
    } else {
        512
    };

    IdentifyDeviceInfo {
        model,
        serial,
        firmware,
        lba48_supported,
        total_sectors,
        logical_sector_size,
    }
}

#[cfg(test)]
mod v107_ahci_identify_tests {
    use super::*;

    #[test]
    fn test_parse_identify_device_lba48_and_strings() {
        let mut buf = [0u8; 512];
        // Model "QEMU" byte-swapped into words 27..28
        buf[54] = b'E'; buf[55] = b'Q';
        buf[56] = b'U'; buf[57] = b'M';
        // Word 83 bit 10 = LBA48 supported
        let w83: u16 = 1 << 10;
        buf[166..168].copy_from_slice(&w83.to_le_bytes());
        // Words 100..103 = total LBA48 sectors
        let sectors: u64 = 131_072; // 64 MiB
        buf[200..208].copy_from_slice(&sectors.to_le_bytes());

        let info = parse_identify_device(&buf);
        assert!(info.lba48_supported);
        assert_eq!(info.total_sectors, 131_072);
        assert_eq!(info.logical_sector_size, 512);
        assert_eq!(&info.model[..4], b"QEMU");
    }
}
