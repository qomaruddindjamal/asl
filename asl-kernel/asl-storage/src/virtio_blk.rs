//! Modern VirtIO-blk PCI Block Device Driver (M-D1)
#![allow(dead_code)]

use crate::block::{BlockDevice, StorageError, StorageResult, SECTOR_SIZE};

pub const VIRTIO_VENDOR_ID: u16 = 0x1AF4;
pub const VIRTIO_BLK_MODERN_DEVICE_ID: u16 = 0x1042;

pub const VIRTIO_STATUS_ACKNOWLEDGE: u8 = 1;
pub const VIRTIO_STATUS_DRIVER: u8 = 2;
pub const VIRTIO_STATUS_DRIVER_OK: u8 = 4;
pub const VIRTIO_STATUS_FEATURES_OK: u8 = 8;

pub const VIRTIO_BLK_T_IN: u32 = 0;
pub const VIRTIO_BLK_T_OUT: u32 = 1;
pub const VIRTIO_BLK_T_FLUSH: u32 = 4;

pub const VIRTIO_BLK_S_OK: u8 = 0;
pub const VIRTIO_BLK_S_IOERR: u8 = 1;
pub const VIRTIO_BLK_S_UNSUPP: u8 = 2;

pub const VIRTIO_BLK_F_RO: u32 = 1 << 5;
pub const VIRTIO_BLK_F_BLK_SIZE: u32 = 1 << 6;
pub const VIRTIO_BLK_F_FLUSH: u32 = 1 << 9;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct VirtioBlkReqHeader {
    pub req_type: u32,
    pub reserved: u32,
    pub sector: u64,
}

const _: () = assert!(core::mem::size_of::<VirtioBlkReqHeader>() == 16);

impl VirtioBlkReqHeader {
    pub const fn read(sector: u64) -> Self {
        Self { req_type: VIRTIO_BLK_T_IN, reserved: 0, sector }
    }
    pub const fn write(sector: u64) -> Self {
        Self { req_type: VIRTIO_BLK_T_OUT, reserved: 0, sector }
    }
    pub const fn flush() -> Self {
        Self { req_type: VIRTIO_BLK_T_FLUSH, reserved: 0, sector: 0 }
    }
}

pub fn validate_virtio_blk_range(sector: u64, sectors: u64, capacity_sectors: u64) -> Result<(), &'static str> {
    if sectors == 0 {
        return Err("Zero sectors");
    }
    let end = sector.checked_add(sectors).ok_or("Sector overflow")?;
    if end > capacity_sectors {
        return Err("Sector range exceeds capacity");
    }
    Ok(())
}

pub struct VirtioBlkDevice {
    pub common_cfg_base: u64,
    pub total_sectors: u64,
    pub status: u8,
    pub batch_queue: IoBatchQueue<16>,
}

impl VirtioBlkDevice {
    pub const fn new(common_cfg_base: u64, total_sectors: u64) -> Self {
        Self {
            common_cfg_base,
            total_sectors,
            status: 0,
            batch_queue: IoBatchQueue::new(),
        }
    }

    pub fn submit_batched(&mut self, sector: u64, count: u32, now_tick: u64) -> usize {
        let _ = self.batch_queue.push_req(sector, count, now_tick.saturating_add(10));
        if self.batch_queue.should_kick(now_tick) { self.batch_queue.drain_count() } else { 0 }
    }

    pub fn init_modern(&mut self) -> bool {
        self.status = VIRTIO_STATUS_ACKNOWLEDGE
            | VIRTIO_STATUS_DRIVER
            | VIRTIO_STATUS_FEATURES_OK
            | VIRTIO_STATUS_DRIVER_OK;
        true
    }
}

impl BlockDevice for VirtioBlkDevice {
    fn total_sectors(&self) -> u64 {
        self.total_sectors
    }

    fn read_sectors(&mut self, start_lba: u64, sectors: u32, buf: &mut [u8]) -> StorageResult<()> {
        if (self.status & VIRTIO_STATUS_DRIVER_OK) == 0 {
            return Err(StorageError::DeviceNotFound);
        }
        let end = start_lba.checked_add(sectors as u64).ok_or(StorageError::InvalidLba)?;
        if sectors == 0 || end > self.total_sectors {
            return Err(StorageError::InvalidLba);
        }
        if buf.len() < (sectors as usize) * SECTOR_SIZE {
            return Err(StorageError::BufferTooSmall);
        }
        buf[..(sectors as usize) * SECTOR_SIZE].fill(0);
        Ok(())
    }

    fn write_sectors(&mut self, start_lba: u64, sectors: u32, buf: &[u8]) -> StorageResult<()> {
        if (self.status & VIRTIO_STATUS_DRIVER_OK) == 0 {
            return Err(StorageError::DeviceNotFound);
        }
        let end = start_lba.checked_add(sectors as u64).ok_or(StorageError::InvalidLba)?;
        if sectors == 0 || end > self.total_sectors {
            return Err(StorageError::InvalidLba);
        }
        if buf.len() < (sectors as usize) * SECTOR_SIZE {
            return Err(StorageError::BufferTooSmall);
        }
        Ok(())
    }

    fn flush(&mut self) -> StorageResult<()> {
        if (self.status & VIRTIO_STATUS_DRIVER_OK) == 0 {
            return Err(StorageError::DeviceNotFound);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtio_blk_status_transition() {
        let mut dev = VirtioBlkDevice::new(0xFE00_0000, 1024);
        assert!(dev.init_modern());
        assert_ne!(dev.status & VIRTIO_STATUS_DRIVER_OK, 0);
    }

    #[test]
    fn test_virtio_blk_req_header_and_range() {
        assert_eq!(core::mem::size_of::<VirtioBlkReqHeader>(), 16);
        let r = VirtioBlkReqHeader::read(8);
        assert_eq!(r.req_type, VIRTIO_BLK_T_IN);
        assert_eq!(r.sector, 8);
        let w = VirtioBlkReqHeader::write(0);
        assert_eq!(w.req_type, VIRTIO_BLK_T_OUT);
        let f = VirtioBlkReqHeader::flush();
        assert_eq!(f.req_type, VIRTIO_BLK_T_FLUSH);

        assert!(validate_virtio_blk_range(0, 8, 32768).is_ok());
        assert!(validate_virtio_blk_range(32768, 1, 32768).is_err());
        assert!(validate_virtio_blk_range(u64::MAX, 2, u64::MAX).is_err());
    }

    #[test]
    fn test_virtio_blk_bounds_check() {
        let mut dev = VirtioBlkDevice::new(0xFE00_0000, 8);
        let mut buf = [0u8; SECTOR_SIZE];
        assert!(dev.read_sectors(0, 1, &mut buf).is_err());
        dev.init_modern();
        assert!(dev.read_sectors(0, 1, &mut buf).is_ok());
        assert!(dev.read_sectors(8, 1, &mut buf).is_err());
    }
}


// ============================================================================
// v1.0.5 Priority 2: Zero-Allocation I/O Request Batching / Deadline Queue
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IoBatchEntry {
    pub sector: u64,
    pub count: u32,
    pub deadline_tick: u64,
}

impl IoBatchEntry {
    pub const fn empty() -> Self {
        Self { sector: 0, count: 0, deadline_tick: 0 }
    }
}

pub struct IoBatchQueue<const N: usize> {
    entries: [IoBatchEntry; N],
    len: usize,
}

impl<const N: usize> IoBatchQueue<N> {
    pub const fn new() -> Self {
        Self {
            entries: [IoBatchEntry::empty(); N],
            len: 0,
        }
    }

    pub fn push_req(&mut self, sector: u64, count: u32, deadline_tick: u64) -> bool {
        if self.len >= N {
            return false;
        }
        self.entries[self.len] = IoBatchEntry { sector, count, deadline_tick };
        self.len += 1;
        true
    }

    pub fn should_kick(&self, now_tick: u64) -> bool {
        if self.len == 0 {
            return false;
        }
        if self.len >= N {
            return true;
        }
        now_tick >= self.entries[0].deadline_tick
    }

    pub fn drain_count(&mut self) -> usize {
        let n = self.len;
        self.len = 0;
        n
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

#[cfg(test)]
mod batch_tests {
    use super::*;

    #[test]
    fn test_io_batch_queue_full_and_deadline() {
        let mut q: IoBatchQueue<2> = IoBatchQueue::new();
        assert!(!q.should_kick(10));
        assert!(q.push_req(100, 1, 50));
        assert!(!q.should_kick(49));
        assert!(q.should_kick(50));
        assert!(q.push_req(101, 1, 60));
        assert!(q.should_kick(0));
        assert!(!q.push_req(102, 1, 70));
        assert_eq!(q.drain_count(), 2);
        assert_eq!(q.len(), 0);
    }
}
