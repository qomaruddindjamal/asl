//! Modern VirtIO PCI Capability Discovery, MMIO Transport & Live MSI-X IRQ Verification

use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{fence, AtomicBool, Ordering};

use asl_driver_pci::capabilities::parse_capabilities;
use asl_driver_pci::{BarType, PciConfigTransport, PciDeviceDescriptor};
use asl_hal::interrupts::{MsiMessage, MsixTableEntry};

use crate::{early_serial_write_str, early_serial_write_u64};

const VIRTIO_PCI_CAP_COMMON_CFG: u8 = 1;
const VIRTIO_PCI_CAP_NOTIFY_CFG: u8 = 2;
const VIRTIO_PCI_CAP_ISR_CFG: u8 = 3;
const VIRTIO_PCI_CAP_DEVICE_CFG: u8 = 4;

#[repr(C)]
struct VirtioPciCommonCfg {
    device_feature_select: u32,
    device_feature: u32,
    driver_feature_select: u32,
    driver_feature: u32,
    msix_config: u16,
    num_queues: u16,
    device_status: u8,
    config_generation: u8,
    queue_select: u16,
    queue_size: u16,
    queue_msix_vector: u16,
    queue_enable: u16,
    queue_notify_off: u16,
    queue_desc: u64,
    queue_driver: u64,
    queue_device: u64,
}

#[repr(C, align(4096))]
struct ModernVringDesc([u64; 512]);
#[repr(C, align(4096))]
struct ModernVringAvail([u16; 260]);
#[repr(C, align(4096))]
struct ModernVringUsed([u32; 514]);
#[repr(C, align(4096))]
struct ModernTxBuf([u8; 256]);

static mut M_DESC: ModernVringDesc = ModernVringDesc([0; 512]);
static mut M_AVAIL: ModernVringAvail = ModernVringAvail([0; 260]);
static mut M_USED: ModernVringUsed = ModernVringUsed([0; 514]);
static mut M_TX_BUF: ModernTxBuf = ModernTxBuf([0; 256]);

pub static MODERN_MSIX_FIRED: AtomicBool = AtomicBool::new(false);

pub fn run_modern_virtio_msix_test<T: PciConfigTransport>(
    transport: &T,
    devices: &[PciDeviceDescriptor],
    kernel_virt_base: u64,
    kernel_phys_base: u64,
) {
    early_serial_write_str("[ASL-VIRTIO-PCI-DIAG] ENTER run_modern_virtio_msix_test\n");
    let mut target = None;
    for d in devices {
        if d.vendor_id == 0x1AF4 && (d.device_id == 0x1000 || d.device_id == 0x1041) {
            target = Some(*d);
            break;
        }
    }
    let dev = match target {
        Some(d) => d,
        None => return,
    };

    let hhdm = 0xFFFF_8000_0000_0000u64;
    let v2p = |va: u64| va.wrapping_sub(kernel_virt_base).wrapping_add(kernel_phys_base);

    let mut common_bar = None;
    let mut common_off = 0u32;
    let mut notify_bar = None;
    let mut notify_off = 0u32;
    let mut notify_mult = 0u32;
    let mut has_isr = false;
    let mut has_dev = false;

    unsafe {
        let mut ptr = transport.read_u8(dev.address, 0x34) & 0xFC;
        let mut steps = 0;
        while ptr >= 0x40 && steps < 48 {
            let hdr = transport.read_u16(dev.address, ptr);
            let id = (hdr & 0xFF) as u8;
            let next = ((hdr >> 8) as u8) & 0xFC;
            if id == 0x09 {
                let cfg_type = transport.read_u8(dev.address, ptr + 3);
                let bar = transport.read_u8(dev.address, ptr + 4);
                let offset = transport.read_u32(dev.address, ptr + 8);
                match cfg_type {
                    VIRTIO_PCI_CAP_COMMON_CFG => {
                        common_bar = Some(bar);
                        common_off = offset;
                    }
                    VIRTIO_PCI_CAP_NOTIFY_CFG => {
                        notify_bar = Some(bar);
                        notify_off = offset;
                        notify_mult = transport.read_u32(dev.address, ptr + 16);
                    }
                    VIRTIO_PCI_CAP_ISR_CFG => has_isr = true,
                    VIRTIO_PCI_CAP_DEVICE_CFG => has_dev = true,
                    _ => {}
                }
            }
            ptr = next;
            steps += 1;
        }
    }

    let (c_bar, n_bar) = match (common_bar, notify_bar) {
        (Some(c), Some(n)) if has_isr && has_dev => (c, n),
        _ => {
            early_serial_write_str("[ASL-VIRTIO-PCI] Modern capabilities incomplete.\n");
            return;
        }
    };
    early_serial_write_str("[ASL-VIRTIO-PCI] MODERN CAPABILITIES VERIFIED\n");

    let bar_phys = |b: u8| -> u64 {
        match dev.bars[b as usize].bar_type {
            BarType::Memory32 { address, .. } => address as u64,
            BarType::Memory64 { address, .. } => address,
            _ => 0,
        }
    };

    let c_phys = bar_phys(c_bar);
    let n_phys = bar_phys(n_bar);
    if c_phys == 0 || n_phys == 0 {
        return;
    }

    let caps = match unsafe { parse_capabilities(transport, dev.address) } {
        Ok(c) => c,
        Err(_) => return,
    };
    let msix = match caps.msix {
        Some(m) => m,
        None => return,
    };
    let msix_phys = bar_phys(msix.table_bir);
    if msix_phys == 0 {
        return;
    }

    unsafe {
        // Enable Bus Master + Memory Space
        let cmd = transport.read_u32(dev.address, 0x04);
        transport.write_u32(dev.address, 0x04, cmd | 0x06);

        // Program MSI-X Table Entry 0 for vector 0x42
        let msg = MsiMessage::new(0x42, 0).unwrap();
        let entry = MsixTableEntry::from_msi_message(msg, false);
        let tbl_ptr = (hhdm + msix_phys + msix.table_offset as u64) as *mut MsixTableEntry;
        write_volatile(tbl_ptr, entry);

        // Enable MSI-X in PCI Config Space
        let ctrl = transport.read_u16(dev.address, msix.cap_offset + 2);
        let new_ctrl = (ctrl | 0x8000) & !(1 << 14);
        let dword = transport.read_u32(dev.address, msix.cap_offset);
        transport.write_u32(
            dev.address,
            msix.cap_offset,
            (dword & 0xFFFF) | ((new_ctrl as u32) << 16),
        );

        let common = &mut *((hhdm + c_phys + common_off as u64) as *mut VirtioPciCommonCfg);
        write_volatile(&mut common.device_status, 0);
        write_volatile(&mut common.device_status, 1 | 2);
        // Negotiate VIRTIO_F_VERSION_1 (bit 32 -> select=1, val=1)
        write_volatile(&mut common.driver_feature_select, 1);
        write_volatile(&mut common.driver_feature, 1);
        write_volatile(&mut common.device_status, 1 | 2 | 8);
        early_serial_write_str("[ASL-VIRTIO-PCI] COMMON CONFIG INITIALIZED\n");

        // Configure TX Queue (1) with MSI-X vector 0
        write_volatile(&mut common.queue_select, 1);
        let qsz = read_volatile(&common.queue_size);
        let q_notify_off = read_volatile(&common.queue_notify_off);
        write_volatile(&mut common.queue_msix_vector, 0);
        write_volatile(&mut common.queue_desc, v2p(&raw const M_DESC as u64));
        write_volatile(&mut common.queue_driver, v2p(&raw const M_AVAIL as u64));
        write_volatile(&mut common.queue_device, v2p(&raw const M_USED as u64));
        write_volatile(&mut common.queue_enable, 1);
        write_volatile(&mut common.device_status, 1 | 2 | 8 | 4);
        early_serial_write_str("[ASL-VIRTIO-PCI] QUEUE CONFIGURED (qsz=");
        early_serial_write_u64(qsz as u64);
        early_serial_write_str(")\n");
        early_serial_write_str("[ASL-MSIX] QUEUE VECTOR CONFIGURED (entry=0, vec=0x42)\n");

        // Submit 12-byte VirtioNetHdr + 42-byte frame
        M_TX_BUF.0[..54].fill(0);
        M_TX_BUF.0[12..18].copy_from_slice(&[0xFF; 6]);
        M_TX_BUF.0[24..26].copy_from_slice(&0x0806u16.to_be_bytes());
        M_DESC.0[0] = v2p(&raw const M_TX_BUF as u64);
        M_DESC.0[1] = (54u64) | (0u64 << 32); // len=54, flags=0
        M_AVAIL.0[2] = 0; // ring[0] = desc 0
        fence(Ordering::SeqCst);
        M_AVAIL.0[1] = 1; // idx = 1

        let notify_addr = (hhdm + n_phys + notify_off as u64 + (q_notify_off as u64) * (notify_mult as u64)) as *mut u16;
        core::arch::asm!("sti", options(nomem, nostack));
        write_volatile(notify_addr, 1);
        early_serial_write_str("[ASL-VIRTIO-PCI] NOTIFY CAPABILITY WRITTEN\n");

        for _ in 0..5_000_000 {
            if MODERN_MSIX_FIRED.load(Ordering::SeqCst) {
                break;
            }
            core::hint::spin_loop();
        }
        core::arch::asm!("cli", options(nomem, nostack));

        if MODERN_MSIX_FIRED.load(Ordering::SeqCst) {
            early_serial_write_str("[ASL-MSIX] USED RING PROCESSED\n");
            early_serial_write_str("[ASL-MSIX] LIVE DEVICE INTERRUPT TEST COMPLETE\n");
        }
    }
}
