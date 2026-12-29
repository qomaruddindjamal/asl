//! Modern VirtIO PCI Transport & Split Virtqueue Foundation (Q3 / Mission 059)
#![allow(dead_code)]

pub const VIRTIO_VENDOR_ID: u16 = 0x1AF4;

pub const VIRTIO_PCI_CAP_COMMON_CFG: u8 = 1;
pub const VIRTIO_PCI_CAP_NOTIFY_CFG: u8 = 2;
pub const VIRTIO_PCI_CAP_ISR_CFG: u8 = 3;
pub const VIRTIO_PCI_CAP_DEVICE_CFG: u8 = 4;

pub const VIRTIO_STATUS_RESET: u8 = 0;
pub const VIRTIO_STATUS_ACKNOWLEDGE: u8 = 1;
pub const VIRTIO_STATUS_DRIVER: u8 = 2;
pub const VIRTIO_STATUS_DRIVER_OK: u8 = 4;
pub const VIRTIO_STATUS_FEATURES_OK: u8 = 8;
pub const VIRTIO_STATUS_FAILED: u8 = 128;

pub const VIRTIO_F_VERSION_1: u64 = 1u64 << 32;

pub const VIRTQ_DESC_F_NEXT: u16 = 1;
pub const VIRTQ_DESC_F_WRITE: u16 = 2;

/// VirtIO PCI Common Configuration register offsets (VirtIO 1.2 spec §4.1.4.3).
pub mod common_cfg {
    pub const DEVICE_FEATURE_SELECT: u64 = 0x00;
    pub const DEVICE_FEATURE: u64 = 0x04;
    pub const DRIVER_FEATURE_SELECT: u64 = 0x08;
    pub const DRIVER_FEATURE: u64 = 0x0C;
    pub const MSIX_CONFIG: u64 = 0x10;
    pub const NUM_QUEUES: u64 = 0x12;
    pub const DEVICE_STATUS: u64 = 0x14;
    pub const CONFIG_GENERATION: u64 = 0x15;
    pub const QUEUE_SELECT: u64 = 0x16;
    pub const QUEUE_SIZE: u64 = 0x18;
    pub const QUEUE_MSIX_VECTOR: u64 = 0x1A;
    pub const QUEUE_ENABLE: u64 = 0x1C;
    pub const QUEUE_NOTIFY_OFF: u64 = 0x1E;
    pub const QUEUE_DESC: u64 = 0x20;
    pub const QUEUE_DRIVER: u64 = 0x28;
    pub const QUEUE_DEVICE: u64 = 0x30;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VirtioPciCapRegion {
    pub bar: u8,
    pub offset: u32,
    pub length: u32,
    pub notify_off_multiplier: u32,
}

impl VirtioPciCapRegion {
    pub fn validate(&self, bar_size: u64) -> Result<u64, &'static str> {
        if self.bar >= 6 {
            return Err("VirtIO PCI BAR index >= 6");
        }
        if self.length == 0 {
            return Err("VirtIO PCI capability length == 0");
        }
        let end = (self.offset as u64)
            .checked_add(self.length as u64)
            .ok_or("VirtIO PCI capability offset overflow")?;
        if bar_size > 0 && end > bar_size {
            return Err("VirtIO PCI capability exceeds BAR bounds");
        }
        Ok(self.offset as u64)
    }

    pub fn notify_offset(&self, queue_notify_off: u16) -> Result<u64, &'static str> {
        let delta = (queue_notify_off as u64)
            .checked_mul(self.notify_off_multiplier as u64)
            .ok_or("Notify offset multiply overflow")?;
        (self.offset as u64)
            .checked_add(delta)
            .ok_or("Notify offset add overflow")
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct VirtioPciLayout {
    pub common: Option<VirtioPciCapRegion>,
    pub notify: Option<VirtioPciCapRegion>,
    pub isr: Option<VirtioPciCapRegion>,
    pub device: Option<VirtioPciCapRegion>,
}

impl VirtioPciLayout {
    pub fn is_complete(&self) -> bool {
        self.common.is_some() && self.notify.is_some() && self.isr.is_some()
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VirtqDesc {
    pub addr: u64,
    pub len: u32,
    pub flags: u16,
    pub next: u16,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VirtqUsedElem {
    pub id: u32,
    pub len: u32,
}

const _: () = assert!(core::mem::size_of::<VirtqDesc>() == 16);
const _: () = assert!(core::mem::size_of::<VirtqUsedElem>() == 8);

#[derive(Debug, Clone, Copy)]
pub struct SplitVirtqueueState {
    pub queue_size: u16,
    pub avail_idx: u16,
    pub last_used_idx: u16,
    pub next_desc: u16,
    pub num_free: u16,
    /// Fixed-size ownership bitmap (1 = allocated, 0 = free) for up to 256 descriptors.
    pub alloc_bitmap: [u64; 4],
}

impl SplitVirtqueueState {
    pub const MAX_TRACKED_DESCS: u16 = 256;

    pub fn new(queue_size: u16) -> Result<Self, &'static str> {
        if queue_size == 0 || !queue_size.is_power_of_two() || queue_size > Self::MAX_TRACKED_DESCS
        {
            return Err("Virtqueue size must be a non-zero power of two <= 256");
        }
        Ok(Self {
            queue_size,
            avail_idx: 0,
            last_used_idx: 0,
            next_desc: 0,
            num_free: queue_size,
            alloc_bitmap: [0u64; 4],
        })
    }

    pub fn alloc_desc(&mut self) -> Result<u16, &'static str> {
        if self.num_free == 0 {
            return Err("Virtqueue descriptor table full");
        }
        for offset in 0..self.queue_size {
            let idx = (self.next_desc + offset) % self.queue_size;
            let word = (idx / 64) as usize;
            let bit = idx % 64;
            if (self.alloc_bitmap[word] & (1u64 << bit)) == 0 {
                self.alloc_bitmap[word] |= 1u64 << bit;
                self.next_desc = (idx + 1) % self.queue_size;
                self.num_free -= 1;
                return Ok(idx);
            }
        }
        Err("Virtqueue descriptor table full")
    }

    /// Membebaskan satu descriptor berdasarkan ID dengan validasi batas & anti double-free.
    pub fn free_desc_id(&mut self, id: u16) -> Result<(), &'static str> {
        if id >= self.queue_size {
            return Err("Virtqueue descriptor ID out of bounds");
        }
        let word = (id / 64) as usize;
        let bit = id % 64;
        let mask = 1u64 << bit;
        if (self.alloc_bitmap[word] & mask) == 0 {
            return Err("Virtqueue descriptor double-free detected");
        }
        self.alloc_bitmap[word] &= !mask;
        self.num_free += 1;
        Ok(())
    }

    /// Kompatibilitas mundur: membebaskan hingga `count` descriptor yang sedang teralokasi.
    pub fn free_desc(&mut self, count: u16) {
        let mut freed = 0u16;
        for id in 0..self.queue_size {
            if freed >= count {
                break;
            }
            let word = (id / 64) as usize;
            let bit = id % 64;
            let mask = 1u64 << bit;
            if (self.alloc_bitmap[word] & mask) != 0 {
                self.alloc_bitmap[word] &= !mask;
                self.num_free += 1;
                freed += 1;
            }
        }
    }

    pub fn next_avail_slot(&mut self) -> u16 {
        let slot = self.avail_idx % self.queue_size;
        self.avail_idx = self.avail_idx.wrapping_add(1);
        slot
    }

    pub fn has_used(&self, device_used_idx: u16) -> bool {
        self.last_used_idx != device_used_idx
    }

    pub fn advance_used(&mut self) -> u16 {
        let slot = self.last_used_idx % self.queue_size;
        self.last_used_idx = self.last_used_idx.wrapping_add(1);
        slot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtq_struct_sizes() {
        assert_eq!(core::mem::size_of::<VirtqDesc>(), 16);
        assert_eq!(core::mem::size_of::<VirtqUsedElem>(), 8);
    }

    #[test]
    fn test_virtio_pci_cap_validation_and_notify_offset() {
        let cap = VirtioPciCapRegion {
            bar: 4,
            offset: 0x1000,
            length: 0x100,
            notify_off_multiplier: 4,
        };
        assert_eq!(cap.validate(0x4000).unwrap(), 0x1000);
        assert_eq!(cap.notify_offset(2).unwrap(), 0x1008);

        let bad_bar = VirtioPciCapRegion { bar: 6, ..cap };
        assert!(bad_bar.validate(0x4000).is_err());

        let oob = VirtioPciCapRegion { offset: 0x3F80, ..cap };
        assert!(oob.validate(0x4000).is_err());
    }

    #[test]
    fn test_virtio_pci_layout_completeness() {
        let mut layout = VirtioPciLayout::default();
        assert!(!layout.is_complete());
        let r = VirtioPciCapRegion { bar: 4, offset: 0, length: 64, notify_off_multiplier: 0 };
        layout.common = Some(r);
        layout.notify = Some(r);
        layout.isr = Some(r);
        assert!(layout.is_complete());
    }

    #[test]
    fn test_split_virtqueue_state_lifecycle() {
        let mut q = SplitVirtqueueState::new(4).unwrap();
        assert_eq!(q.alloc_desc().unwrap(), 0);
        assert_eq!(q.alloc_desc().unwrap(), 1);
        assert_eq!(q.alloc_desc().unwrap(), 2);
        assert_eq!(q.alloc_desc().unwrap(), 3);
        assert!(q.alloc_desc().is_err());
        q.free_desc(2);
        assert_eq!(q.num_free, 2);
        assert_eq!(q.next_avail_slot(), 0);
        assert!(!q.has_used(0));
        assert!(q.has_used(1));
        assert_eq!(q.advance_used(), 0);
    }

    #[test]
    fn test_split_virtqueue_rejects_non_power_of_two() {
        assert!(SplitVirtqueueState::new(0).is_err());
        assert!(SplitVirtqueueState::new(3).is_err());
    }

    #[test]
    fn test_virtq_free_desc_id_bounds_and_double_free() {
        let mut q = SplitVirtqueueState::new(4).unwrap();
        let d0 = q.alloc_desc().unwrap();
        let d1 = q.alloc_desc().unwrap();
        assert_eq!(d0, 0);
        assert_eq!(d1, 1);
        assert!(q.free_desc_id(4).is_err());
        assert!(q.free_desc_id(d0).is_ok());
        assert!(q.free_desc_id(d0).is_err());
        assert_eq!(q.num_free, 3);
    }
}
