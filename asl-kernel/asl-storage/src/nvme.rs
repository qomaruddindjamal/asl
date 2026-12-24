//! Polling-First NVMe Block Device Driver (M-D1)
#![allow(dead_code)]

use crate::block::{BlockDevice, StorageError, StorageResult, SECTOR_SIZE};

pub const NVME_CLASS_CODE: u8 = 0x01;
pub const NVME_SUBCLASS: u8 = 0x08;
pub const NVME_PROG_IF: u8 = 0x02;

pub const NVME_CMD_FLUSH: u8 = 0x00;
pub const NVME_CMD_WRITE: u8 = 0x01;
pub const NVME_CMD_READ: u8 = 0x02;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct NvmeSubmissionEntry {
    pub cdw0: u32,
    pub nsid: u32,
    pub reserved: u64,
    pub mptr: u64,
    pub prp1: u64,
    pub prp2: u64,
    pub cdw10: u32,
    pub cdw11: u32,
    pub cdw12: u32,
    pub cdw13: u32,
    pub cdw14: u32,
    pub cdw15: u32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct NvmeCompletionEntry {
    pub dw0: u32,
    pub dw1: u32,
    pub sq_head_id: u32,
    pub status_cid: u32,
}

pub struct NvmeBlockDevice {
    pub mmio_base: u64,
    pub nsid: u32,
    pub total_sectors: u64,
    pub initialized: bool,
}

impl NvmeBlockDevice {
    pub const fn new(mmio_base: u64, nsid: u32, total_sectors: u64) -> Self {
        Self {
            mmio_base,
            nsid,
            total_sectors,
            initialized: false,
        }
    }

    pub fn validate_prp_alignment(phys_addr: u64) -> bool {
        (phys_addr & 0xFFF) == 0 && phys_addr != 0
    }
}

impl BlockDevice for NvmeBlockDevice {
    fn total_sectors(&self) -> u64 {
        self.total_sectors
    }

    fn read_sectors(&mut self, start_lba: u64, sectors: u32, buf: &mut [u8]) -> StorageResult<()> {
        if !self.initialized {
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
        if !self.initialized {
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
        if !self.initialized {
            return Err(StorageError::DeviceNotFound);
        }
        Ok(())
    }
}

/// NVMe Admin Queue configuration and DMA preflight validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdminQueueConfig {
    pub asq_phys: u64,
    pub acq_phys: u64,
    pub asq_entries: u16,
    pub acq_entries: u16,
}

/// Encoded NVMe Admin Queue Attributes (AQA, offset 0x0024) register value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AqaEncoding(pub u32);

impl AqaEncoding {
    /// Encode 1-based entry counts into 0-based AQA fields (ASQS bits 11:0, ACQS bits 27:16).
    /// Returns `None` if either count is 0 or exceeds 4096 (12-bit 0-based max = 4095).
    pub fn from_counts(asq_entries: u16, acq_entries: u16) -> Option<Self> {
        if asq_entries == 0 || acq_entries == 0 || asq_entries > 4096 || acq_entries > 4096 {
            return None;
        }
        let asqs = (asq_entries - 1) as u32;
        let acqs = (acq_entries - 1) as u32;
        Some(Self((acqs << 16) | asqs))
    }

    pub fn raw(self) -> u32 {
        self.0
    }
}

/// Validate Admin SQ/CQ physical DMA addresses and queue sizes:
/// - Both addresses non-zero and 4 KiB-aligned
/// - Valid AQA entry counts (1..=4096)
/// - No u64 address overflow
/// - Non-overlapping physical memory ranges
pub fn validate_admin_queue_dma(cfg: &AdminQueueConfig) -> Result<AqaEncoding, &'static str> {
    if cfg.asq_phys == 0 || cfg.acq_phys == 0 {
        return Err("Admin queue physical address cannot be zero");
    }
    if (cfg.asq_phys & 0xFFF) != 0 || (cfg.acq_phys & 0xFFF) != 0 {
        return Err("Admin queue physical address must be 4 KiB aligned");
    }
    let aqa = AqaEncoding::from_counts(cfg.asq_entries, cfg.acq_entries)
        .ok_or("Invalid Admin queue entry count")?;

    let sq_bytes = (cfg.asq_entries as u64) * (core::mem::size_of::<NvmeSubmissionEntry>() as u64);
    let cq_bytes = (cfg.acq_entries as u64) * (core::mem::size_of::<NvmeCompletionEntry>() as u64);

    let sq_end = cfg.asq_phys.checked_add(sq_bytes).ok_or("ASQ address overflow")?;
    let cq_end = cfg.acq_phys.checked_add(cq_bytes).ok_or("ACQ address overflow")?;

    let overlap = cfg.asq_phys < cq_end && cfg.acq_phys < sq_end;
    if overlap {
        return Err("ASQ and ACQ physical ranges overlap");
    }

    Ok(aqa)
}

/// Decoded NVMe Controller Capabilities (CAP, offset 0x0000).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NvmeCapabilities {
    pub mqes: u16,
    pub cqr: bool,
    pub ams: u8,
    pub to: u8,
    pub dstrd: u8,
    pub mpsmin: u8,
    pub mpsmax: u8,
}

impl NvmeCapabilities {
    pub fn from_cap(cap: u64) -> Self {
        Self {
            mqes: (cap & 0xFFFF) as u16,
            cqr: ((cap >> 16) & 1) != 0,
            ams: ((cap >> 17) & 0x3) as u8,
            to: ((cap >> 24) & 0xFF) as u8,
            dstrd: ((cap >> 32) & 0xF) as u8,
            mpsmin: ((cap >> 48) & 0xF) as u8,
            mpsmax: ((cap >> 52) & 0xF) as u8,
        }
    }

    pub fn timeout_ms(&self) -> u32 {
        let units = if self.to == 0 { 1 } else { self.to as u32 };
        units * 500
    }

    pub fn supports_4k_pages(&self) -> bool {
        self.mpsmin == 0
    }

    pub fn max_queue_entries(&self) -> u16 {
        self.mqes.saturating_add(1)
    }
}

/// NVMe Controller Configuration (CC, offset 0x0014).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NvmeCcConfig {
    pub en: bool,
    pub css: u8,
    pub mps: u8,
    pub ams: u8,
    pub shn: u8,
    pub iosqes: u8,
    pub iocqes: u8,
}

impl NvmeCcConfig {
    pub const fn standard_nvm_enable() -> Self {
        Self {
            en: true,
            css: 0,
            mps: 0,
            ams: 0,
            shn: 0,
            iosqes: 6, // 2^6 = 64 bytes
            iocqes: 4, // 2^4 = 16 bytes
        }
    }

    pub fn encode(&self) -> Result<u32, &'static str> {
        if self.css > 7 || self.mps > 15 || self.ams > 7 || self.shn > 3 || self.iosqes > 15 || self.iocqes > 15 {
            return Err("CC field out of range");
        }
        let val = (self.en as u32)
            | ((self.css as u32) << 4)
            | ((self.mps as u32) << 7)
            | ((self.ams as u32) << 11)
            | ((self.shn as u32) << 14)
            | ((self.iosqes as u32) << 16)
            | ((self.iocqes as u32) << 20);
        Ok(val)
    }

    pub fn validate_against_cap(&self, cap: &NvmeCapabilities) -> Result<u32, &'static str> {
        if self.mps < cap.mpsmin || self.mps > cap.mpsmax {
            return Err("CC.MPS outside CAP.MPSMIN..=CAP.MPSMAX");
        }
        self.encode()
    }
}

/// Decoded NVMe Controller Status (CSTS, offset 0x001C).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NvmeCsts {
    pub rdy: bool,
    pub cfs: bool,
    pub shst: u8,
}

impl NvmeCsts {
    pub fn from_raw(raw: u32) -> Self {
        Self {
            rdy: (raw & 1) != 0,
            cfs: ((raw >> 1) & 1) != 0,
            shst: ((raw >> 2) & 0x3) as u8,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.rdy && !self.cfs
    }
}

const _: () = assert!(core::mem::size_of::<NvmeSubmissionEntry>() == 64);
const _: () = assert!(core::mem::size_of::<NvmeCompletionEntry>() == 16);

impl NvmeSubmissionEntry {
    pub const fn zeroed() -> Self {
        Self {
            cdw0: 0,
            nsid: 0,
            reserved: 0,
            mptr: 0,
            prp1: 0,
            prp2: 0,
            cdw10: 0,
            cdw11: 0,
            cdw12: 0,
            cdw13: 0,
            cdw14: 0,
            cdw15: 0,
        }
    }

    pub fn identify_controller(cid: u16, prp1: u64) -> Self {
        let mut e = Self::zeroed();
        e.cdw0 = 0x06 | ((cid as u32) << 16);
        e.nsid = 0;
        e.prp1 = prp1;
        e.cdw10 = 0x01; // CNS = 0x01 (Identify Controller)
        e
    }

    pub fn identify_active_ns_list(cid: u16, prp1: u64) -> Self {
        let mut e = Self::zeroed();
        e.cdw0 = 0x06 | ((cid as u32) << 16);
        e.nsid = 0;
        e.prp1 = prp1;
        e.cdw10 = 0x02; // CNS = 0x02 (Active Namespace ID List)
        e
    }

    pub fn identify_namespace(cid: u16, nsid: u32, prp1: u64) -> Self {
        let mut e = Self::zeroed();
        e.cdw0 = 0x06 | ((cid as u32) << 16);
        e.nsid = nsid;
        e.prp1 = prp1;
        e.cdw10 = 0x00; // CNS = 0x00 (Identify Namespace)
        e
    }

    pub fn create_io_cq(
        cid: u16,
        qid: u16,
        qsize_entries: u16,
        prp1: u64,
        physically_contiguous: bool,
        irq_enabled: bool,
        iv: u16,
    ) -> Result<Self, &'static str> {
        if qid == 0 || qsize_entries == 0 {
            return Err("Invalid I/O CQ ID or size");
        }
        let mut e = Self::zeroed();
        e.cdw0 = 0x05 | ((cid as u32) << 16); // Opcode 0x05 = Create I/O Completion Queue
        e.prp1 = prp1;
        e.cdw10 = (((qsize_entries - 1) as u32) << 16) | (qid as u32);
        e.cdw11 = ((iv as u32) << 16)
            | (if irq_enabled { 2 } else { 0 })
            | (if physically_contiguous { 1 } else { 0 });
        Ok(e)
    }

    pub fn create_io_sq(
        cid: u16,
        qid: u16,
        qsize_entries: u16,
        cqid: u16,
        prp1: u64,
        physically_contiguous: bool,
        qprio: u8,
    ) -> Result<Self, &'static str> {
        if qid == 0 || cqid == 0 || qsize_entries == 0 {
            return Err("Invalid I/O SQ ID, CQID, or size");
        }
        let mut e = Self::zeroed();
        e.cdw0 = 0x01 | ((cid as u32) << 16); // Opcode 0x01 = Create I/O Submission Queue
        e.prp1 = prp1;
        e.cdw10 = (((qsize_entries - 1) as u32) << 16) | (qid as u32);
        e.cdw11 = ((cqid as u32) << 16)
            | (((qprio as u32) & 0x3) << 1)
            | (if physically_contiguous { 1 } else { 0 });
        Ok(e)
    }

    pub fn nvm_write(cid: u16, nsid: u32, slba: u64, nlb_zero_based: u16, prp1: u64) -> Self {
        let mut e = Self::zeroed();
        e.cdw0 = 0x01 | ((cid as u32) << 16); // Opcode 0x01 = NVM Write
        e.nsid = nsid;
        e.prp1 = prp1;
        e.cdw10 = slba as u32;
        e.cdw11 = (slba >> 32) as u32;
        e.cdw12 = nlb_zero_based as u32;
        e
    }

    pub fn nvm_read(cid: u16, nsid: u32, slba: u64, nlb_zero_based: u16, prp1: u64) -> Self {
        let mut e = Self::zeroed();
        e.cdw0 = 0x02 | ((cid as u32) << 16); // Opcode 0x02 = NVM Read
        e.nsid = nsid;
        e.prp1 = prp1;
        e.cdw10 = slba as u32;
        e.cdw11 = (slba >> 32) as u32;
        e.cdw12 = nlb_zero_based as u32;
        e
    }

    pub fn nvm_flush(cid: u16, nsid: u32) -> Self {
        let mut e = Self::zeroed();
        e.cdw0 = 0x00 | ((cid as u32) << 16); // Opcode 0x00 = NVM Flush
        e.nsid = nsid;
        e
    }
}

impl NvmeCompletionEntry {
    pub fn command_id(&self) -> u16 {
        (self.status_cid & 0xFFFF) as u16
    }

    pub fn status_raw(&self) -> u16 {
        (self.status_cid >> 16) as u16
    }

    pub fn sq_id(&self) -> u16 {
        (self.sq_head_id >> 16) as u16
    }

    pub fn phase(&self) -> bool {
        (self.status_raw() & 1) != 0
    }

    pub fn status_code(&self) -> u8 {
        ((self.status_raw() >> 1) & 0xFF) as u8
    }

    pub fn status_code_type(&self) -> u8 {
        ((self.status_raw() >> 9) & 0x7) as u8
    }

    pub fn is_success(&self) -> bool {
        self.status_code_type() == 0 && self.status_code() == 0
    }
}

pub const fn doorbell_stride_bytes(dstrd: u8) -> u64 {
    4u64 << dstrd
}

pub const fn admin_sq_tail_doorbell_offset() -> u64 {
    0x1000
}

pub const fn admin_cq_head_doorbell_offset(dstrd: u8) -> u64 {
    0x1000 + doorbell_stride_bytes(dstrd)
}

pub const fn io_sq_tail_doorbell_offset(qid: u16, dstrd: u8) -> u64 {
    0x1000 + (2 * (qid as u64)) * doorbell_stride_bytes(dstrd)
}

pub const fn io_cq_head_doorbell_offset(qid: u16, dstrd: u8) -> u64 {
    0x1000 + (2 * (qid as u64) + 1) * doorbell_stride_bytes(dstrd)
}

pub fn validate_io_queue_depth(depth: u16, caps: &NvmeCapabilities) -> Result<(), &'static str> {
    if depth < 2 || depth > caps.max_queue_entries() {
        return Err("I/O queue depth out of CAP.MQES bounds");
    }
    Ok(())
}

pub fn validate_lba_range(slba: u64, lba_count: u64, nsze: u64) -> Result<u16, &'static str> {
    if lba_count == 0 || lba_count > 65536 {
        return Err("Invalid LBA count");
    }
    let end = slba.checked_add(lba_count).ok_or("LBA range overflow")?;
    if end > nsze {
        return Err("LBA range exceeds NSZE");
    }
    Ok((lba_count - 1) as u16)
}

pub fn fill_deterministic_pattern(buf: &mut [u8], seed: u8) {
    for (i, b) in buf.iter_mut().enumerate() {
        *b = ((i as u8).wrapping_mul(31)).wrapping_add(seed) ^ ((i >> 8) as u8);
    }
}

pub fn compare_buffers_exact(expected: &[u8], actual: &[u8]) -> Result<(), (usize, u8, u8)> {
    if expected.len() != actual.len() {
        return Err((0, 0, 0));
    }
    for i in 0..expected.len() {
        if expected[i] != actual[i] {
            return Err((i, expected[i], actual[i]));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub struct AdminQueueState {
    pub sq_tail: u16,
    pub cq_head: u16,
    pub cq_phase: bool,
    pub depth: u16,
    pub next_cid: u16,
}

impl AdminQueueState {
    pub const fn new(depth: u16) -> Self {
        Self {
            sq_tail: 0,
            cq_head: 0,
            cq_phase: true,
            depth,
            next_cid: 1,
        }
    }

    pub fn alloc_cid(&mut self) -> u16 {
        let cid = self.next_cid;
        self.next_cid = self.next_cid.wrapping_add(1);
        if self.next_cid == 0 {
            self.next_cid = 1;
        }
        cid
    }

    pub fn advance_sq_tail(&mut self) -> u16 {
        self.sq_tail = (self.sq_tail + 1) % self.depth;
        self.sq_tail
    }

    pub fn advance_cq_head(&mut self) -> u16 {
        self.cq_head = (self.cq_head + 1) % self.depth;
        if self.cq_head == 0 {
            self.cq_phase = !self.cq_phase;
        }
        self.cq_head
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentifyControllerInfo {
    pub vid: u16,
    pub ssvid: u16,
    pub rab: u8,
    pub mdts: u8,
    pub oacs: u16,
    pub nn: u32,
    pub oncs: u16,
}

impl IdentifyControllerInfo {
    pub fn parse(buf: &[u8; 4096]) -> Self {
        Self {
            vid: u16::from_le_bytes([buf[0], buf[1]]),
            ssvid: u16::from_le_bytes([buf[2], buf[3]]),
            rab: buf[72],
            mdts: buf[77],
            oacs: u16::from_le_bytes([buf[256], buf[257]]),
            nn: u32::from_le_bytes([buf[516], buf[517], buf[518], buf[519]]),
            oncs: u16::from_le_bytes([buf[520], buf[521]]),
        }
    }
}

pub fn parse_active_ns_list(buf: &[u8; 4096]) -> ([u32; 16], usize) {
    let mut out = [0u32; 16];
    let mut count = 0usize;
    for i in 0..1024 {
        let off = i * 4;
        let nsid = u32::from_le_bytes([buf[off], buf[off + 1], buf[off + 2], buf[off + 3]]);
        if nsid == 0 {
            break;
        }
        if count < out.len() {
            out[count] = nsid;
            count += 1;
        }
    }
    (out, count)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentifyNamespaceInfo {
    pub nsze: u64,
    pub ncap: u64,
    pub nuse: u64,
    pub nlbaf: u8,
    pub flbas: u8,
    pub lbads: u8,
    pub logical_block_size: u64,
    pub capacity_bytes: Option<u64>,
}

impl IdentifyNamespaceInfo {
    pub fn parse(buf: &[u8; 4096]) -> Self {
        let nsze = u64::from_le_bytes([buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7]]);
        let ncap = u64::from_le_bytes([buf[8], buf[9], buf[10], buf[11], buf[12], buf[13], buf[14], buf[15]]);
        let nuse = u64::from_le_bytes([buf[16], buf[17], buf[18], buf[19], buf[20], buf[21], buf[22], buf[23]]);
        let nlbaf = buf[25];
        let flbas = buf[26];
        let fmt_idx = (flbas & 0x0F) as usize;
        let lbaf_off = 128 + fmt_idx * 4;
        let lbads = buf[lbaf_off + 2];
        let logical_block_size = if lbads >= 9 && lbads <= 20 { 1u64 << lbads } else { 0 };
        let capacity_bytes = if logical_block_size > 0 {
            nsze.checked_mul(logical_block_size)
        } else {
            None
        };
        Self {
            nsze,
            ncap,
            nuse,
            nlbaf,
            flbas,
            lbads,
            logical_block_size,
            capacity_bytes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nvme_prp_alignment_validation() {
        assert!(NvmeBlockDevice::validate_prp_alignment(0x1000_0000));
        assert!(!NvmeBlockDevice::validate_prp_alignment(0x1000_0004));
        assert!(!NvmeBlockDevice::validate_prp_alignment(0));
    }

    #[test]
    fn test_nvme_uninitialized_rejects_io() {
        let mut dev = NvmeBlockDevice::new(0xFEBF_0000, 1, 2048);
        let mut buf = [0u8; SECTOR_SIZE];
        assert!(dev.read_sectors(0, 1, &mut buf).is_err());
        assert!(dev.flush().is_err());
    }

    #[test]
    fn test_nvme_initialized_bounds_check() {
        let mut dev = NvmeBlockDevice::new(0xFEBF_0000, 1, 16);
        dev.initialized = true;
        let mut buf = [0xAAu8; SECTOR_SIZE];
        assert!(dev.read_sectors(0, 1, &mut buf).is_ok());
        assert!(dev.read_sectors(16, 1, &mut buf).is_err());
    }

    #[test]
    fn test_aqa_encoding_valid_64_entries() {
        let aqa = AqaEncoding::from_counts(64, 64).unwrap();
        assert_eq!(aqa.raw(), 0x003F_003F);
    }

    #[test]
    fn test_aqa_encoding_rejects_zero() {
        assert!(AqaEncoding::from_counts(0, 64).is_none());
        assert!(AqaEncoding::from_counts(64, 0).is_none());
    }

    #[test]
    fn test_aqa_encoding_rejects_over_4096() {
        assert!(AqaEncoding::from_counts(4097, 64).is_none());
        assert!(AqaEncoding::from_counts(64, 4097).is_none());
    }

    #[test]
    fn test_aqa_encoding_max_4096() {
        let aqa = AqaEncoding::from_counts(4096, 4096).unwrap();
        assert_eq!(aqa.raw(), 0x0FFF_0FFF);
    }

    #[test]
    fn test_validate_admin_queue_dma_valid() {
        let cfg = AdminQueueConfig {
            asq_phys: 0x0020_0000,
            acq_phys: 0x0020_1000,
            asq_entries: 64,
            acq_entries: 64,
        };
        let aqa = validate_admin_queue_dma(&cfg).unwrap();
        assert_eq!(aqa.raw(), 0x003F_003F);
    }

    #[test]
    fn test_validate_admin_queue_dma_rejects_zero_addr() {
        let cfg = AdminQueueConfig {
            asq_phys: 0,
            acq_phys: 0x0020_1000,
            asq_entries: 64,
            acq_entries: 64,
        };
        assert!(validate_admin_queue_dma(&cfg).is_err());
    }

    #[test]
    fn test_validate_admin_queue_dma_rejects_unaligned() {
        let cfg = AdminQueueConfig {
            asq_phys: 0x0020_0000,
            acq_phys: 0x0020_1004,
            asq_entries: 64,
            acq_entries: 64,
        };
        assert!(validate_admin_queue_dma(&cfg).is_err());
    }

    #[test]
    fn test_validate_admin_queue_dma_rejects_overlap_same_page() {
        let cfg = AdminQueueConfig {
            asq_phys: 0x0020_0000,
            acq_phys: 0x0020_0000,
            asq_entries: 64,
            acq_entries: 64,
        };
        assert!(validate_admin_queue_dma(&cfg).is_err());
    }

    #[test]
    fn test_validate_admin_queue_dma_rejects_overlap_multi_page() {
        let cfg = AdminQueueConfig {
            asq_phys: 0x0020_0000,
            acq_phys: 0x0020_1000,
            asq_entries: 128, // 128 * 64B = 8192B (2 pages: 0x200000..0x202000)
            acq_entries: 64,
        };
        assert!(validate_admin_queue_dma(&cfg).is_err());
    }

    #[test]
    fn test_validate_admin_queue_dma_rejects_overflow() {
        let cfg = AdminQueueConfig {
            asq_phys: u64::MAX - 0xFFF,
            acq_phys: 0x0020_1000,
            asq_entries: 64,
            acq_entries: 64,
        };
        assert!(validate_admin_queue_dma(&cfg).is_err());
    }

    #[test]
    fn test_cap_decoding_qemu_reference() {
        let cap = NvmeCapabilities::from_cap(0x0040_0820_0F01_07FF);
        assert_eq!(cap.mqes, 0x07FF);
        assert_eq!(cap.max_queue_entries(), 2048);
        assert!(cap.cqr);
        assert_eq!(cap.to, 0x0F);
        assert_eq!(cap.timeout_ms(), 7500);
        assert_eq!(cap.dstrd, 0);
        assert_eq!(cap.mpsmin, 0);
        assert!(cap.supports_4k_pages());
    }

    #[test]
    fn test_cap_timeout_zero_defaults_to_500ms() {
        let cap = NvmeCapabilities::from_cap(0);
        assert_eq!(cap.timeout_ms(), 500);
    }

    #[test]
    fn test_cc_standard_nvm_enable_encoding() {
        let cc = NvmeCcConfig::standard_nvm_enable();
        assert_eq!(cc.encode().unwrap(), 0x0046_0001);
    }

    #[test]
    fn test_cc_validate_against_cap_mps_ok() {
        let cap = NvmeCapabilities::from_cap(0x0040_0820_0F01_07FF);
        let cc = NvmeCcConfig::standard_nvm_enable();
        assert_eq!(cc.validate_against_cap(&cap).unwrap(), 0x0046_0001);
    }

    #[test]
    fn test_cc_validate_against_cap_rejects_unsupported_mps() {
        let mut cap = NvmeCapabilities::from_cap(0x0040_0820_0F01_07FF);
        cap.mpsmin = 1;
        let cc = NvmeCcConfig::standard_nvm_enable();
        assert!(cc.validate_against_cap(&cap).is_err());
    }

    #[test]
    fn test_cc_rejects_out_of_range_field() {
        let mut cc = NvmeCcConfig::standard_nvm_enable();
        cc.css = 8;
        assert!(cc.encode().is_err());
    }

    #[test]
    fn test_csts_ready_and_cfs() {
        let ready = NvmeCsts::from_raw(0x1);
        assert!(ready.rdy);
        assert!(!ready.cfs);
        assert!(ready.is_ready());

        let fatal = NvmeCsts::from_raw(0x3);
        assert!(fatal.rdy);
        assert!(fatal.cfs);
        assert!(!fatal.is_ready());
    }

    #[test]
    fn test_csts_not_ready() {
        let not_ready = NvmeCsts::from_raw(0x0);
        assert!(!not_ready.rdy);
        assert!(!not_ready.is_ready());
    }

    #[test]
    fn test_admin_sqe_and_cqe_sizes() {
        assert_eq!(core::mem::size_of::<NvmeSubmissionEntry>(), 64);
        assert_eq!(core::mem::size_of::<NvmeCompletionEntry>(), 16);
    }

    #[test]
    fn test_identify_command_builders() {
        let ctrl = NvmeSubmissionEntry::identify_controller(1, 0x0090_7000);
        assert_eq!(ctrl.cdw0 & 0xFF, 0x06);
        assert_eq!((ctrl.cdw0 >> 16) as u16, 1);
        assert_eq!(ctrl.nsid, 0);
        assert_eq!(ctrl.prp1, 0x0090_7000);
        assert_eq!(ctrl.cdw10, 0x01);

        let list = NvmeSubmissionEntry::identify_active_ns_list(2, 0x0090_7000);
        assert_eq!(list.cdw10, 0x02);

        let ns = NvmeSubmissionEntry::identify_namespace(3, 1, 0x0090_7000);
        assert_eq!(ns.nsid, 1);
        assert_eq!(ns.cdw10, 0x00);
    }

    #[test]
    fn test_cqe_phase_and_status_decoding() {
        let cqe = NvmeCompletionEntry {
            dw0: 0,
            dw1: 0,
            sq_head_id: 1,
            status_cid: (0x0001u32 << 16) | 7,
        };
        assert!(cqe.phase());
        assert_eq!(cqe.command_id(), 7);
        assert_eq!(cqe.sq_id(), 0);
        assert_eq!(cqe.status_code(), 0);
        assert_eq!(cqe.status_code_type(), 0);
        assert!(cqe.is_success());

        let err_cqe = NvmeCompletionEntry {
            dw0: 0,
            dw1: 0,
            sq_head_id: 1,
            status_cid: (((0x02u32 << 1) | 1) << 16) | 7,
        };
        assert!(!err_cqe.is_success());
    }

    #[test]
    fn test_doorbell_stride_and_offsets() {
        assert_eq!(doorbell_stride_bytes(0), 4);
        assert_eq!(admin_sq_tail_doorbell_offset(), 0x1000);
        assert_eq!(admin_cq_head_doorbell_offset(0), 0x1004);
        assert_eq!(admin_cq_head_doorbell_offset(1), 0x1008);
    }

    #[test]
    fn test_admin_queue_state_wraparound_and_phase_flip() {
        let mut q = AdminQueueState::new(2);
        assert!(q.cq_phase);
        assert_eq!(q.advance_sq_tail(), 1);
        assert_eq!(q.advance_sq_tail(), 0);

        assert_eq!(q.advance_cq_head(), 1);
        assert!(q.cq_phase);
        assert_eq!(q.advance_cq_head(), 0);
        assert!(!q.cq_phase);
    }

    #[test]
    fn test_identify_controller_and_ns_list_parsing() {
        let mut buf = [0u8; 4096];
        buf[0..2].copy_from_slice(&0x1B36u16.to_le_bytes());
        buf[516..520].copy_from_slice(&1u32.to_le_bytes());
        let info = IdentifyControllerInfo::parse(&buf);
        assert_eq!(info.vid, 0x1B36);
        assert_eq!(info.nn, 1);

        let mut ns_buf = [0u8; 4096];
        ns_buf[0..4].copy_from_slice(&1u32.to_le_bytes());
        let (list, count) = parse_active_ns_list(&ns_buf);
        assert_eq!(count, 1);
        assert_eq!(list[0], 1);
    }

    #[test]
    fn test_identify_namespace_parsing_and_overflow() {
        let mut buf = [0u8; 4096];
        buf[0..8].copy_from_slice(&32768u64.to_le_bytes());
        buf[8..16].copy_from_slice(&32768u64.to_le_bytes());
        buf[26] = 0; // flbas = 0
        buf[128 + 2] = 9; // lbads = 9 -> 512 bytes
        let ns = IdentifyNamespaceInfo::parse(&buf);
        assert_eq!(ns.logical_block_size, 512);
        assert_eq!(ns.capacity_bytes, Some(32768 * 512));

        buf[0..8].copy_from_slice(&u64::MAX.to_le_bytes());
        let overflow_ns = IdentifyNamespaceInfo::parse(&buf);
        assert_eq!(overflow_ns.capacity_bytes, None);
    }

    #[test]
    fn test_create_io_cq_and_sq_builders() {
        let cq = NvmeSubmissionEntry::create_io_cq(4, 1, 64, 0x0090_8000, true, false, 0).unwrap();
        assert_eq!(cq.cdw0 & 0xFF, 0x05);
        assert_eq!(cq.cdw10, (63u32 << 16) | 1);
        assert_eq!(cq.cdw11, 1);

        let sq = NvmeSubmissionEntry::create_io_sq(5, 1, 64, 1, 0x0090_9000, true, 0).unwrap();
        assert_eq!(sq.cdw0 & 0xFF, 0x01);
        assert_eq!(sq.cdw10, (63u32 << 16) | 1);
        assert_eq!(sq.cdw11, (1u32 << 16) | 1);
    }

    #[test]
    fn test_create_io_queues_reject_qid_zero() {
        assert!(NvmeSubmissionEntry::create_io_cq(1, 0, 64, 0x1000, true, false, 0).is_err());
        assert!(NvmeSubmissionEntry::create_io_sq(1, 0, 64, 1, 0x1000, true, 0).is_err());
        assert!(NvmeSubmissionEntry::create_io_sq(1, 1, 64, 0, 0x1000, true, 0).is_err());
    }

    #[test]
    fn test_io_doorbell_offsets() {
        assert_eq!(io_sq_tail_doorbell_offset(1, 0), 0x1008);
        assert_eq!(io_cq_head_doorbell_offset(1, 0), 0x100C);
        assert_eq!(io_sq_tail_doorbell_offset(1, 1), 0x1010);
        assert_eq!(io_cq_head_doorbell_offset(1, 1), 0x1018);
    }

    #[test]
    fn test_validate_io_queue_depth_against_mqes() {
        let cap = NvmeCapabilities::from_cap(0x0040_0820_0F01_07FF);
        assert!(validate_io_queue_depth(64, &cap).is_ok());
        assert!(validate_io_queue_depth(1, &cap).is_err());
        assert!(validate_io_queue_depth(4096, &cap).is_err());
    }

    #[test]
    fn test_nvm_write_read_flush_builders() {
        let wr = NvmeSubmissionEntry::nvm_write(1, 1, 0, 7, 0x0090_A000);
        assert_eq!(wr.cdw0 & 0xFF, 0x01);
        assert_eq!(wr.nsid, 1);
        assert_eq!(wr.cdw12, 7);

        let rd = NvmeSubmissionEntry::nvm_read(2, 1, 0, 7, 0x0090_B000);
        assert_eq!(rd.cdw0 & 0xFF, 0x02);
        assert_eq!(rd.cdw12, 7);

        let fl = NvmeSubmissionEntry::nvm_flush(3, 1);
        assert_eq!(fl.cdw0 & 0xFF, 0x00);
        assert_eq!(fl.nsid, 1);
    }

    #[test]
    fn test_validate_lba_range_bounds_and_overflow() {
        assert_eq!(validate_lba_range(0, 8, 32768).unwrap(), 7);
        assert!(validate_lba_range(32768, 1, 32768).is_err());
        assert!(validate_lba_range(u64::MAX, 2, u64::MAX).is_err());
        assert!(validate_lba_range(0, 0, 32768).is_err());
    }

    #[test]
    fn test_deterministic_pattern_and_exact_compare() {
        let mut a = [0u8; 4096];
        let mut b = [0u8; 4096];
        fill_deterministic_pattern(&mut a, 0xA5);
        fill_deterministic_pattern(&mut b, 0xA5);
        assert!(compare_buffers_exact(&a, &b).is_ok());

        b[1234] ^= 0xFF;
        let err = compare_buffers_exact(&a, &b).unwrap_err();
        assert_eq!(err.0, 1234);
    }
}
