//! IOAPIC, Interrupt Vector Allocation, Routing, Dispatch, and MSI/MSI-X Infrastructure
//!
//! Allocation-free, `no_std` implementation for DO-178C DAL-A compliance.

use core::ptr::{read_volatile, write_volatile};

/// Standard x86 IOAPIC physical base address
pub const DEFAULT_IOAPIC_BASE: u64 = 0xFEC0_0000;

/// IOAPIC MMIO register offsets
pub const IOREGSEL: u64 = 0x00;
pub const IOWIN: u64 = 0x10;

/// IOAPIC internal register indices
pub const IOAPIC_REG_ID: u32 = 0x00;
pub const IOAPIC_REG_VER: u32 = 0x01;
pub const IOAPIC_REG_ARB: u32 = 0x02;
pub const IOAPIC_REG_REDTBL_BASE: u32 = 0x10;

/// First allocatable external interrupt vector (0x00..=0x1F are CPU exceptions)
pub const FIRST_EXTERNAL_VECTOR: u8 = 0x20;
/// Reserved APIC Timer vector
pub const VECTOR_APIC_TIMER: u8 = 0x20;
/// Reserved Spurious Interrupt vector
pub const VECTOR_SPURIOUS: u8 = 0xFF;
/// First dynamically allocatable device vector
pub const FIRST_DYNAMIC_VECTOR: u8 = 0x21;
/// Last dynamically allocatable device vector (0xFE; 0xFF is spurious)
pub const LAST_DYNAMIC_VECTOR: u8 = 0xFE;

pub const MAX_VECTORS: usize = 256;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum InterruptError {
    InvalidBaseAddress,
    InvalidIrq,
    InvalidVector,
    NoFreeVectors,
    VectorAlreadyRegistered,
    VectorNotRegistered,
    UnsupportedMsiConfig,
}

/// Abstraction over IOAPIC MMIO for hardware and unit-test mocking.
pub trait IoApicMmio {
    unsafe fn read_reg(&self, reg: u32) -> u32;
    unsafe fn write_reg(&mut self, reg: u32, val: u32);
}

/// Real hardware MMIO backend for IOAPIC.
#[derive(Debug, Copy, Clone)]
pub struct HardwareIoApicMmio {
    base: u64,
}

impl HardwareIoApicMmio {
    /// Validate that `base` is non-zero and 16-byte aligned.
    pub fn new(base: u64) -> Result<Self, InterruptError> {
        if base == 0 || (base & 0xF) != 0 {
            return Err(InterruptError::InvalidBaseAddress);
        }
        Ok(Self { base })
    }
}

impl IoApicMmio for HardwareIoApicMmio {
    unsafe fn read_reg(&self, reg: u32) -> u32 {
        let sel = (self.base + IOREGSEL) as *mut u32;
        let win = (self.base + IOWIN) as *const u32;
        write_volatile(sel, reg);
        read_volatile(win)
    }

    unsafe fn write_reg(&mut self, reg: u32, val: u32) {
        let sel = (self.base + IOREGSEL) as *mut u32;
        let win = (self.base + IOWIN) as *mut u32;
        write_volatile(sel, reg);
        write_volatile(win, val);
    }
}

/// 64-bit IOAPIC Redirection Table Entry.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct RedirectionEntry {
    pub raw: u64,
}

impl RedirectionEntry {
    pub const fn masked(vector: u8) -> Self {
        Self {
            raw: (vector as u64) | (1 << 16),
        }
    }

    pub fn new(
        vector: u8,
        dest_apic_id: u8,
        level_triggered: bool,
        active_low: bool,
        masked: bool,
    ) -> Result<Self, InterruptError> {
        if vector < FIRST_EXTERNAL_VECTOR || vector == VECTOR_SPURIOUS {
            return Err(InterruptError::InvalidVector);
        }
        let mut val = vector as u64;
        if active_low {
            val |= 1 << 13;
        }
        if level_triggered {
            val |= 1 << 15;
        }
        if masked {
            val |= 1 << 16;
        }
        val |= (dest_apic_id as u64) << 56;
        Ok(Self { raw: val })
    }

    pub fn vector(&self) -> u8 {
        (self.raw & 0xFF) as u8
    }

    pub fn is_masked(&self) -> bool {
        (self.raw & (1 << 16)) != 0
    }

    pub fn dest_apic_id(&self) -> u8 {
        ((self.raw >> 56) & 0xFF) as u8
    }
}

/// IOAPIC controller managing GSI-to-vector redirection.
pub struct IoApic<M: IoApicMmio> {
    mmio: M,
    max_entries: u8,
}

impl<M: IoApicMmio> IoApic<M> {
    /// Initialize IOAPIC and read its version/max redirection entries.
    ///
    /// # Safety
    /// Caller must ensure `mmio` points to a valid mapped IOAPIC or mock.
    pub unsafe fn new(mmio: M) -> Self {
        let ver = mmio.read_reg(IOAPIC_REG_VER);
        let max_entries = (((ver >> 16) & 0xFF) as u8).saturating_add(1);
        Self { mmio, max_entries }
    }

    pub fn max_redirection_entries(&self) -> u8 {
        self.max_entries
    }

    pub unsafe fn id(&self) -> u8 {
        ((self.mmio.read_reg(IOAPIC_REG_ID) >> 24) & 0x0F) as u8
    }

    pub unsafe fn read_entry(&self, irq: u8) -> Result<RedirectionEntry, InterruptError> {
        if irq >= self.max_entries {
            return Err(InterruptError::InvalidIrq);
        }
        let reg_low = IOAPIC_REG_REDTBL_BASE + (irq as u32) * 2;
        let low = self.mmio.read_reg(reg_low) as u64;
        let high = self.mmio.read_reg(reg_low + 1) as u64;
        Ok(RedirectionEntry {
            raw: low | (high << 32),
        })
    }

    pub unsafe fn write_entry(
        &mut self,
        irq: u8,
        entry: RedirectionEntry,
    ) -> Result<(), InterruptError> {
        if irq >= self.max_entries {
            return Err(InterruptError::InvalidIrq);
        }
        let reg_low = IOAPIC_REG_REDTBL_BASE + (irq as u32) * 2;
        self.mmio.write_reg(reg_low, (entry.raw & 0xFFFF_FFFF) as u32);
        self.mmio
            .write_reg(reg_low + 1, ((entry.raw >> 32) & 0xFFFF_FFFF) as u32);
        Ok(())
    }

    pub unsafe fn route_irq(
        &mut self,
        irq: u8,
        vector: u8,
        dest_apic_id: u8,
        level_triggered: bool,
        active_low: bool,
    ) -> Result<(), InterruptError> {
        let entry =
            RedirectionEntry::new(vector, dest_apic_id, level_triggered, active_low, false)?;
        self.write_entry(irq, entry)
    }

    pub unsafe fn mask_irq(&mut self, irq: u8) -> Result<(), InterruptError> {
        let mut entry = self.read_entry(irq)?;
        entry.raw |= 1 << 16;
        self.write_entry(irq, entry)
    }
}

pub type InterruptHandlerFn = fn(u8);

#[derive(Copy, Clone)]
struct VectorSlot {
    allocated: bool,
    handler: Option<InterruptHandlerFn>,
    dispatch_count: u64,
}

impl VectorSlot {
    const fn empty() -> Self {
        Self {
            allocated: false,
            handler: None,
            dispatch_count: 0,
        }
    }
}

/// Allocation-free Interrupt Vector Allocator and Dispatch Table.
pub struct InterruptController {
    slots: [VectorSlot; MAX_VECTORS],
}

impl InterruptController {
    pub const fn new() -> Self {
        Self {
            slots: [VectorSlot::empty(); MAX_VECTORS],
        }
    }

    /// Allocate the next free dynamic interrupt vector (`0x21..=0xFE`).
    pub fn allocate_vector(&mut self) -> Result<u8, InterruptError> {
        for vec in FIRST_DYNAMIC_VECTOR..=LAST_DYNAMIC_VECTOR {
            if !self.slots[vec as usize].allocated {
                self.slots[vec as usize].allocated = true;
                return Ok(vec);
            }
        }
        Err(InterruptError::NoFreeVectors)
    }

    /// Register a handler for an allocated or system external vector.
    pub fn register_handler(
        &mut self,
        vector: u8,
        handler: InterruptHandlerFn,
    ) -> Result<(), InterruptError> {
        if vector < FIRST_EXTERNAL_VECTOR || vector == VECTOR_SPURIOUS {
            return Err(InterruptError::InvalidVector);
        }
        let slot = &mut self.slots[vector as usize];
        if slot.handler.is_some() {
            return Err(InterruptError::VectorAlreadyRegistered);
        }
        slot.allocated = true;
        slot.handler = Some(handler);
        Ok(())
    }

    /// Unregister handler and free a dynamic vector.
    pub fn unregister_and_free(&mut self, vector: u8) -> Result<(), InterruptError> {
        if vector < FIRST_DYNAMIC_VECTOR || vector > LAST_DYNAMIC_VECTOR {
            return Err(InterruptError::InvalidVector);
        }
        let slot = &mut self.slots[vector as usize];
        if !slot.allocated && slot.handler.is_none() {
            return Err(InterruptError::VectorNotRegistered);
        }
        slot.handler = None;
        slot.allocated = false;
        Ok(())
    }

    /// Dispatch an interrupt vector to its registered handler.
    pub fn dispatch(&mut self, vector: u8) -> bool {
        let slot = &mut self.slots[vector as usize];
        slot.dispatch_count = slot.dispatch_count.saturating_add(1);
        if let Some(handler) = slot.handler {
            handler(vector);
            true
        } else {
            false
        }
    }

    pub fn dispatch_count(&self, vector: u8) -> u64 {
        self.slots[vector as usize].dispatch_count
    }
}

/// x86 MSI / MSI-X Message Address & Data encoding.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MsiMessage {
    pub address: u64,
    pub data: u16,
}

impl MsiMessage {
    /// Construct a standard x86 fixed-delivery, edge-triggered MSI message.
    pub fn new(vector: u8, dest_apic_id: u8) -> Result<Self, InterruptError> {
        if vector < FIRST_DYNAMIC_VECTOR || vector > LAST_DYNAMIC_VECTOR {
            return Err(InterruptError::InvalidVector);
        }
        let address = 0xFEE0_0000u64 | ((dest_apic_id as u64) << 12);
        let data = vector as u16;
        Ok(Self { address, data })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicU8, Ordering};

    struct MockIoApicMmio {
        regs: [u32; 64],
    }

    impl MockIoApicMmio {
        fn new(max_redirs: u8) -> Self {
            let mut regs = [0u32; 64];
            // IOAPICVER: bits 23:16 = max_redirs - 1
            regs[IOAPIC_REG_VER as usize] = ((max_redirs.saturating_sub(1) as u32) << 16) | 0x11;
            Self { regs }
        }
    }

    impl IoApicMmio for MockIoApicMmio {
        unsafe fn read_reg(&self, reg: u32) -> u32 {
            self.regs.get(reg as usize).copied().unwrap_or(0)
        }

        unsafe fn write_reg(&mut self, reg: u32, val: u32) {
            if let Some(slot) = self.regs.get_mut(reg as usize) {
                *slot = val;
            }
        }
    }

    static LAST_DISPATCHED_VEC: AtomicU8 = AtomicU8::new(0);

    fn test_handler(vec: u8) {
        LAST_DISPATCHED_VEC.store(vec, Ordering::SeqCst);
    }

    #[test]
    fn test_ioapic_init_route_and_mask() {
        let mock = MockIoApicMmio::new(24);
        let mut ioapic = unsafe { IoApic::new(mock) };
        assert_eq!(ioapic.max_redirection_entries(), 24);

        unsafe {
            ioapic.route_irq(1, 0x21, 0, false, false).unwrap();
            let entry = ioapic.read_entry(1).unwrap();
            assert_eq!(entry.vector(), 0x21);
            assert!(!entry.is_masked());
            assert_eq!(entry.dest_apic_id(), 0);

            ioapic.mask_irq(1).unwrap();
            let masked = ioapic.read_entry(1).unwrap();
            assert!(masked.is_masked());

            assert_eq!(ioapic.read_entry(24), Err(InterruptError::InvalidIrq));
        }
    }

    #[test]
    fn test_interrupt_controller_alloc_register_dispatch_free() {
        let mut ctrl = InterruptController::new();
        let vec = ctrl.allocate_vector().unwrap();
        assert_eq!(vec, FIRST_DYNAMIC_VECTOR);

        ctrl.register_handler(vec, test_handler).unwrap();
        assert!(ctrl.dispatch(vec));
        assert_eq!(LAST_DISPATCHED_VEC.load(Ordering::SeqCst), vec);
        assert_eq!(ctrl.dispatch_count(vec), 1);

        ctrl.unregister_and_free(vec).unwrap();
        assert!(!ctrl.dispatch(vec));
    }

    #[test]
    fn test_msi_message_encoding_and_validation() {
        let msg = MsiMessage::new(0x30, 2).unwrap();
        assert_eq!(msg.address, 0xFEE0_2000);
        assert_eq!(msg.data, 0x0030);

        assert_eq!(MsiMessage::new(0x10, 0), Err(InterruptError::InvalidVector));
        assert_eq!(MsiMessage::new(0xFF, 0), Err(InterruptError::InvalidVector));
    }
}

/// 16-byte PCIe MSI-X Table Entry (PCI Local Bus Spec 3.0 / PCIe).
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MsixTableEntry {
    pub msg_addr_lo: u32,
    pub msg_addr_hi: u32,
    pub msg_data: u32,
    pub vector_ctrl: u32,
}

impl MsixTableEntry {
    pub fn from_msi_message(msg: MsiMessage, masked: bool) -> Self {
        Self {
            msg_addr_lo: (msg.address & 0xFFFF_FFFF) as u32,
            msg_addr_hi: ((msg.address >> 32) & 0xFFFF_FFFF) as u32,
            msg_data: msg.data as u32,
            vector_ctrl: if masked { 1 } else { 0 },
        }
    }

    pub fn mask(&mut self) {
        self.vector_ctrl |= 1;
    }

    pub fn unmask(&mut self) {
        self.vector_ctrl &= !1;
    }

    pub fn is_masked(&self) -> bool {
        (self.vector_ctrl & 1) != 0
    }
}

#[cfg(test)]
mod msix_tests {
    use super::*;
    use core::sync::atomic::{AtomicUsize, Ordering};

    static MSIX_HITS: AtomicUsize = AtomicUsize::new(0);
    fn msix_handler(_vec: u8) {
        MSIX_HITS.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn test_msix_table_entry_and_dispatch() {
        let mut ctrl = InterruptController::new();
        let vec = ctrl.allocate_vector().unwrap();
        ctrl.register_handler(vec, msix_handler).unwrap();

        let msg = MsiMessage::new(vec, 0).unwrap();
        let mut entry = MsixTableEntry::from_msi_message(msg, true);
        assert!(entry.is_masked());
        assert_eq!(entry.msg_addr_lo, 0xFEE0_0000);
        assert_eq!(entry.msg_data, vec as u32);

        entry.unmask();
        assert!(!entry.is_masked());
        assert!(ctrl.dispatch(vec));
        assert_eq!(MSIX_HITS.load(Ordering::SeqCst), 1);

        entry.mask();
        assert!(entry.is_masked());
        ctrl.unregister_and_free(vec).unwrap();
    }
}

/// Local APIC EOI register offset
pub const LAPIC_EOI_OFFSET: u64 = 0xB0;

/// Issue Local APIC End-Of-Interrupt (EOI) to `lapic_base + 0xB0`.
///
/// # Safety
/// Caller must ensure `lapic_base` is a valid mapped Local APIC MMIO base.
#[inline]
pub unsafe fn lapic_send_eoi(lapic_base: u64) {
    if lapic_base != 0 {
        let eoi_ptr = (lapic_base + LAPIC_EOI_OFFSET) as *mut u32;
        write_volatile(eoi_ptr, 0);
    }
}

/// Dynamic IDT Gate & IRQ Dispatch Registry for vectors `0x21..=0xFE`.
pub struct DynamicIdtRegistry {
    ctrl: InterruptController,
    eoi_count: u64,
}

impl DynamicIdtRegistry {
    pub const fn new() -> Self {
        Self {
            ctrl: InterruptController::new(),
            eoi_count: 0,
        }
    }

    pub fn allocate_and_register(
        &mut self,
        handler: InterruptHandlerFn,
    ) -> Result<u8, InterruptError> {
        let vec = self.ctrl.allocate_vector()?;
        if let Err(e) = self.ctrl.register_handler(vec, handler) {
            let _ = self.ctrl.unregister_and_free(vec);
            return Err(e);
        }
        Ok(vec)
    }

    pub fn register_specific(
        &mut self,
        vector: u8,
        handler: InterruptHandlerFn,
    ) -> Result<(), InterruptError> {
        if vector < FIRST_DYNAMIC_VECTOR || vector > LAST_DYNAMIC_VECTOR {
            return Err(InterruptError::InvalidVector);
        }
        self.ctrl.register_handler(vector, handler)
    }

    pub fn unregister(&mut self, vector: u8) -> Result<(), InterruptError> {
        self.ctrl.unregister_and_free(vector)
    }

    /// Dispatch interrupt vector and invoke EOI callback.
    pub fn dispatch_with_eoi<F: FnOnce()>(&mut self, vector: u8, eoi_fn: F) -> bool {
        let handled = self.ctrl.dispatch(vector);
        if vector >= FIRST_EXTERNAL_VECTOR && vector != VECTOR_SPURIOUS {
            eoi_fn();
            self.eoi_count = self.eoi_count.saturating_add(1);
        }
        handled
    }

    pub fn eoi_count(&self) -> u64 {
        self.eoi_count
    }
}

#[cfg(test)]
mod dynamic_idt_tests {
    use super::*;
    use core::sync::atomic::{AtomicUsize, Ordering};

    static DYN_HITS: AtomicUsize = AtomicUsize::new(0);
    fn dyn_handler(_vec: u8) {
        DYN_HITS.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn test_dynamic_idt_reserved_vectors_duplicate_and_eoi() {
        let mut reg = DynamicIdtRegistry::new();

        // Reserved vectors rejected
        assert_eq!(reg.register_specific(0x00, dyn_handler), Err(InterruptError::InvalidVector));
        assert_eq!(reg.register_specific(0x1F, dyn_handler), Err(InterruptError::InvalidVector));
        assert_eq!(reg.register_specific(0x20, dyn_handler), Err(InterruptError::InvalidVector));
        assert_eq!(reg.register_specific(0xFF, dyn_handler), Err(InterruptError::InvalidVector));

        // Allocate & register
        let v = reg.allocate_and_register(dyn_handler).unwrap();
        assert!(v >= FIRST_DYNAMIC_VECTOR && v <= LAST_DYNAMIC_VECTOR);

        // Duplicate rejected
        assert_eq!(
            reg.register_specific(v, dyn_handler),
            Err(InterruptError::VectorAlreadyRegistered)
        );

        // Dispatch + EOI
        let mut eoi_called = false;
        assert!(reg.dispatch_with_eoi(v, || eoi_called = true));
        assert!(eoi_called);
        assert_eq!(reg.eoi_count(), 1);
        assert_eq!(DYN_HITS.load(Ordering::SeqCst), 1);

        // Unregistered vector still issues EOI safely without panic
        let mut unreg_eoi = false;
        assert!(!reg.dispatch_with_eoi(0x55, || unreg_eoi = true));
        assert!(unreg_eoi);
        assert_eq!(reg.eoi_count(), 2);

        // Unregister & re-allocate
        reg.unregister(v).unwrap();
        assert_eq!(reg.allocate_and_register(dyn_handler), Ok(v));
    }
}
