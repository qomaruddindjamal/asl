//! ASL Kernel v1.0.4 — Mission 4.2: Standardized Driver Framework
//!
//! Allocation-free, `#![no_std]` driver registration, deterministic matching,
//! lifecycle management, and exclusive BAR/resource ownership.

use crate::inventory::{HardwareInventory, InventoryDeviceRecord};
use crate::{BarType, PciAddress, MAX_PCI_DEVICES};
use asl_hal::interrupts::{InterruptController, InterruptHandlerFn};

pub const MAX_DRIVERS: usize = 16;
pub const MAX_RESOURCE_CLAIMS: usize = 64;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DriverId(pub u32);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DriverMatch {
    ExactVidDid {
        vendor_id: u16,
        device_id: u16,
    },
    ClassMatch {
        class_code: u8,
        subclass: u8,
        prog_if: Option<u8>,
    },
}

impl DriverMatch {
    /// Returns match priority (higher = more specific), or `None` if no match.
    pub fn match_priority(&self, rec: &InventoryDeviceRecord) -> Option<u8> {
        match *self {
            Self::ExactVidDid {
                vendor_id,
                device_id,
            } => {
                if rec.vendor_id == vendor_id && rec.device_id == device_id {
                    Some(3)
                } else {
                    None
                }
            }
            Self::ClassMatch {
                class_code,
                subclass,
                prog_if,
            } => {
                if rec.class_code != class_code || rec.subclass != subclass {
                    return None;
                }
                match prog_if {
                    Some(p) if rec.prog_if == p => Some(2),
                    Some(_) => None,
                    None => Some(1),
                }
            }
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum DriverError {
    DriverNotRegistered,
    DuplicateDriverId,
    InvalidDriverDescriptor,
    RegistryFull,
    NoMatchingDriver,
    AmbiguousMatch,
    DeviceAlreadyBound,
    ResourceUnavailable,
    BarConflict,
    IrqAllocationFailed,
    DmaValidationFailed,
    InitializationFailed,
    InvalidLifecycleTransition,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum BindingState {
    Discovered,
    Matched,
    Bound,
    Initializing,
    Initialized,
    Failed,
    Unbound,
}

#[derive(Copy, Clone)]
pub struct DriverDescriptor {
    pub id: DriverId,
    pub name: &'static str,
    pub match_rule: DriverMatch,
    pub init_fn: fn(&InventoryDeviceRecord) -> Result<(), DriverError>,
}

/// Bounded Driver Registry (`MAX_DRIVERS = 16`).
pub struct DriverRegistry {
    drivers: [Option<DriverDescriptor>; MAX_DRIVERS],
    count: usize,
}

impl DriverRegistry {
    pub const fn new() -> Self {
        Self {
            drivers: [None; MAX_DRIVERS],
            count: 0,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn register(&mut self, desc: DriverDescriptor) -> Result<(), DriverError> {
        if desc.name.is_empty() {
            return Err(DriverError::InvalidDriverDescriptor);
        }
        for existing in self.drivers[..self.count].iter().flatten() {
            if existing.id == desc.id {
                return Err(DriverError::DuplicateDriverId);
            }
        }
        if self.count >= MAX_DRIVERS {
            return Err(DriverError::RegistryFull);
        }
        self.drivers[self.count] = Some(desc);
        self.count += 1;
        Ok(())
    }

    pub fn get(&self, id: DriverId) -> Option<&DriverDescriptor> {
        self.drivers[..self.count]
            .iter()
            .flatten()
            .find(|d| d.id == id)
    }

    /// Deterministic matching with ambiguity detection.
    pub fn match_device(&self, rec: &InventoryDeviceRecord) -> Result<&DriverDescriptor, DriverError> {
        let mut best: Option<&DriverDescriptor> = None;
        let mut best_prio: u8 = 0;
        let mut tie = false;

        for drv in self.drivers[..self.count].iter().flatten() {
            if let Some(prio) = drv.match_rule.match_priority(rec) {
                if best.is_none() || prio > best_prio {
                    best = Some(drv);
                    best_prio = prio;
                    tie = false;
                } else if prio == best_prio {
                    tie = true;
                }
            }
        }

        if tie {
            return Err(DriverError::AmbiguousMatch);
        }
        best.ok_or(DriverError::NoMatchingDriver)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct ResourceClaim {
    pub address: PciAddress,
    pub bar_index: u8,
    pub driver_id: DriverId,
    pub is_io: bool,
    pub base: u64,
}

/// Exclusive BAR/Resource Ownership Table.
pub struct ResourceTable {
    claims: [Option<ResourceClaim>; MAX_RESOURCE_CLAIMS],
    count: usize,
}

impl ResourceTable {
    pub const fn new() -> Self {
        Self {
            claims: [None; MAX_RESOURCE_CLAIMS],
            count: 0,
        }
    }

    pub fn claim_bar(
        &mut self,
        rec: &InventoryDeviceRecord,
        bar_index: u8,
        driver_id: DriverId,
    ) -> Result<(), DriverError> {
        if bar_index >= 6 {
            return Err(DriverError::ResourceUnavailable);
        }
        let (is_io, base) = match rec.bars[bar_index as usize].bar_type {
            BarType::None => return Err(DriverError::ResourceUnavailable),
            BarType::IoPort { port } if port == 0 => return Err(DriverError::ResourceUnavailable),
            BarType::IoPort { port } => (true, port as u64),
            BarType::Memory32 { address, .. } if address == 0 => {
                return Err(DriverError::ResourceUnavailable)
            }
            BarType::Memory32 { address, .. } => (false, address as u64),
            BarType::Memory64 { address, .. } if address == 0 => {
                return Err(DriverError::ResourceUnavailable)
            }
            BarType::Memory64 { address, .. } => (false, address),
        };

        for c in self.claims.iter().flatten() {
            if (c.address == rec.address && c.bar_index == bar_index)
                || (c.is_io == is_io && c.base == base)
            {
                return Err(DriverError::BarConflict);
            }
        }

        for slot in &mut self.claims {
            if slot.is_none() {
                *slot = Some(ResourceClaim {
                    address: rec.address,
                    bar_index,
                    driver_id,
                    is_io,
                    base,
                });
                self.count += 1;
                return Ok(());
            }
        }
        Err(DriverError::RegistryFull)
    }

    pub fn release_device_claims(&mut self, address: PciAddress) {
        for slot in &mut self.claims {
            if let Some(c) = slot {
                if c.address == address {
                    *slot = None;
                    self.count = self.count.saturating_sub(1);
                }
            }
        }
    }

    pub fn active_claims(&self) -> usize {
        self.count
    }
}

/// Validate DMA buffer alignment (power-of-two).
pub fn validate_dma_alignment(phys_addr: u64, align: u64) -> Result<(), DriverError> {
    if align == 0 || !align.is_power_of_two() || (phys_addr & (align - 1)) != 0 {
        return Err(DriverError::DmaValidationFailed);
    }
    Ok(())
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DeviceBinding {
    pub address: PciAddress,
    pub driver_id: Option<DriverId>,
    pub state: BindingState,
}

/// Coordinates binding, lifecycle transitions, and resource rollback.
pub struct DriverManager {
    bindings: [Option<DeviceBinding>; MAX_PCI_DEVICES],
    binding_count: usize,
    pub resources: ResourceTable,
}

impl DriverManager {
    pub const fn new() -> Self {
        Self {
            bindings: [None; MAX_PCI_DEVICES],
            binding_count: 0,
            resources: ResourceTable::new(),
        }
    }

    pub fn bind_and_init(
        &mut self,
        registry: &DriverRegistry,
        inventory: &HardwareInventory,
        addr: PciAddress,
        bar_to_claim: Option<u8>,
    ) -> Result<DriverId, DriverError> {
        let rec = inventory
            .find_by_bdf(addr)
            .ok_or(DriverError::NoMatchingDriver)?;

        for b in self.bindings[..self.binding_count].iter().flatten() {
            if b.address == addr && b.state == BindingState::Initialized {
                return Err(DriverError::DeviceAlreadyBound);
            }
        }

        let drv = registry.match_device(rec)?;
        if let Some(bar_idx) = bar_to_claim {
            self.resources.claim_bar(rec, bar_idx, drv.id)?;
        }

        if let Err(e) = (drv.init_fn)(rec) {
            self.resources.release_device_claims(addr);
            if self.binding_count < MAX_PCI_DEVICES {
                self.bindings[self.binding_count] = Some(DeviceBinding {
                    address: addr,
                    driver_id: Some(drv.id),
                    state: BindingState::Failed,
                });
                self.binding_count += 1;
            }
            return Err(e);
        }

        if self.binding_count < MAX_PCI_DEVICES {
            self.bindings[self.binding_count] = Some(DeviceBinding {
                address: addr,
                driver_id: Some(drv.id),
                state: BindingState::Initialized,
            });
            self.binding_count += 1;
        }
        Ok(drv.id)
    }

    pub fn binding_state(&self, addr: PciAddress) -> Option<BindingState> {
        self.bindings[..self.binding_count]
            .iter()
            .flatten()
            .rfind(|b| b.address == addr)
            .map(|b| b.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PciBar, PciDeviceDescriptor};

    fn ok_init(_rec: &InventoryDeviceRecord) -> Result<(), DriverError> {
        Ok(())
    }

    fn fail_init(_rec: &InventoryDeviceRecord) -> Result<(), DriverError> {
        Err(DriverError::InitializationFailed)
    }

    fn make_rec(bus: u8, dev: u8, vid: u16, did: u16, port: u16) -> PciDeviceDescriptor {
        let mut d = PciDeviceDescriptor::empty();
        d.address = PciAddress::new(bus, dev, 0);
        d.vendor_id = vid;
        d.device_id = did;
        d.class_code = 0x02;
        d.subclass = 0x00;
        d.bars[0] = PciBar {
            bar_type: BarType::IoPort { port },
            raw_value: (port as u32) | 1,
        };
        d
    }

    #[test]
    fn test_registration_matching_and_ambiguity() {
        let mut reg = DriverRegistry::new();
        assert_eq!(reg.count(), 0);
        assert_eq!(
            reg.register(DriverDescriptor {
                id: DriverId(1),
                name: "",
                match_rule: DriverMatch::ExactVidDid {
                    vendor_id: 0x1AF4,
                    device_id: 0x1000
                },
                init_fn: ok_init,
            }),
            Err(DriverError::InvalidDriverDescriptor)
        );

        reg.register(DriverDescriptor {
            id: DriverId(1),
            name: "virtio-net",
            match_rule: DriverMatch::ExactVidDid {
                vendor_id: 0x1AF4,
                device_id: 0x1000,
            },
            init_fn: ok_init,
        })
        .unwrap();

        assert_eq!(
            reg.register(DriverDescriptor {
                id: DriverId(1),
                name: "dup",
                match_rule: DriverMatch::ExactVidDid {
                    vendor_id: 0x8086,
                    device_id: 0x100E
                },
                init_fn: ok_init,
            }),
            Err(DriverError::DuplicateDriverId)
        );

        // Class match lower priority than ExactVidDid
        reg.register(DriverDescriptor {
            id: DriverId(2),
            name: "generic-net",
            match_rule: DriverMatch::ClassMatch {
                class_code: 0x02,
                subclass: 0x00,
                prog_if: None,
            },
            init_fn: ok_init,
        })
        .unwrap();

        let mut inv = HardwareInventory::new();
        inv.insert_from_descriptor(&make_rec(0, 2, 0x1AF4, 0x1000, 0xC000))
            .unwrap();
        let matched = reg.match_device(inv.get(0).unwrap()).unwrap();
        assert_eq!(matched.id, DriverId(1));

        // Ambiguous class match
        reg.register(DriverDescriptor {
            id: DriverId(3),
            name: "generic-net-2",
            match_rule: DriverMatch::ClassMatch {
                class_code: 0x02,
                subclass: 0x00,
                prog_if: None,
            },
            init_fn: ok_init,
        })
        .unwrap();
        inv.insert_from_descriptor(&make_rec(0, 3, 0x8086, 0x100E, 0xC100))
            .unwrap();
        assert!(matches!(
            reg.match_device(inv.get(1).unwrap()),
            Err(DriverError::AmbiguousMatch)
        ));
    }

    #[test]
    fn test_binding_resource_conflict_and_rollback() {
        let mut reg = DriverRegistry::new();
        reg.register(DriverDescriptor {
            id: DriverId(10),
            name: "ok-drv",
            match_rule: DriverMatch::ExactVidDid {
                vendor_id: 0x1AF4,
                device_id: 0x1000,
            },
            init_fn: ok_init,
        })
        .unwrap();
        reg.register(DriverDescriptor {
            id: DriverId(11),
            name: "fail-drv",
            match_rule: DriverMatch::ExactVidDid {
                vendor_id: 0x8086,
                device_id: 0x1234,
            },
            init_fn: fail_init,
        })
        .unwrap();

        let mut inv = HardwareInventory::new();
        inv.insert_from_descriptor(&make_rec(0, 2, 0x1AF4, 0x1000, 0xC000))
            .unwrap();
        inv.insert_from_descriptor(&make_rec(0, 3, 0x8086, 0x1234, 0xC200))
            .unwrap();

        let mut mgr = DriverManager::new();
        assert_eq!(
            mgr.bind_and_init(&reg, &inv, PciAddress::new(0, 2, 0), Some(0)),
            Ok(DriverId(10))
        );
        assert_eq!(
            mgr.binding_state(PciAddress::new(0, 2, 0)),
            Some(BindingState::Initialized)
        );
        assert_eq!(mgr.resources.active_claims(), 1);

        // Duplicate binding rejected
        assert_eq!(
            mgr.bind_and_init(&reg, &inv, PciAddress::new(0, 2, 0), Some(0)),
            Err(DriverError::DeviceAlreadyBound)
        );

        // Init failure rolls back BAR claim
        assert_eq!(
            mgr.bind_and_init(&reg, &inv, PciAddress::new(0, 3, 0), Some(0)),
            Err(DriverError::InitializationFailed)
        );
        assert_eq!(
            mgr.binding_state(PciAddress::new(0, 3, 0)),
            Some(BindingState::Failed)
        );
        assert_eq!(mgr.resources.active_claims(), 1);
    }

    #[test]
    fn test_dma_alignment_validation() {
        assert!(validate_dma_alignment(0x1000, 4096).is_ok());
        assert_eq!(
            validate_dma_alignment(0x1004, 4096),
            Err(DriverError::DmaValidationFailed)
        );
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct IrqClaim {
    pub address: PciAddress,
    pub driver_id: DriverId,
    pub vector: u8,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct DmaClaim {
    pub address: PciAddress,
    pub driver_id: DriverId,
    pub phys_addr: u64,
    pub size: usize,
}

impl DriverManager {
    /// Bind, claim BAR + IRQ (via `InterruptController`) + DMA, initialize, and roll back all on failure.
    #[allow(clippy::too_many_arguments)]
    pub fn bind_and_init_with_resources(
        &mut self,
        registry: &DriverRegistry,
        inventory: &HardwareInventory,
        addr: PciAddress,
        bar_to_claim: Option<u8>,
        irq_handler: Option<InterruptHandlerFn>,
        dma_req: Option<(u64, usize, u64)>,
        irq_ctrl: &mut InterruptController,
    ) -> Result<(DriverId, Option<IrqClaim>, Option<DmaClaim>), DriverError> {
        let rec = inventory
            .find_by_bdf(addr)
            .ok_or(DriverError::NoMatchingDriver)?;

        for b in self.bindings[..self.binding_count].iter().flatten() {
            if b.address == addr && b.state == BindingState::Initialized {
                return Err(DriverError::DeviceAlreadyBound);
            }
        }

        let drv = registry.match_device(rec)?;
        if let Some(bar_idx) = bar_to_claim {
            self.resources.claim_bar(rec, bar_idx, drv.id)?;
        }

        let irq_claim = if let Some(handler) = irq_handler {
            let vec = irq_ctrl
                .allocate_vector()
                .map_err(|_| {
                    self.resources.release_device_claims(addr);
                    DriverError::IrqAllocationFailed
                })?;
            if irq_ctrl.register_handler(vec, handler).is_err() {
                let _ = irq_ctrl.unregister_and_free(vec);
                self.resources.release_device_claims(addr);
                return Err(DriverError::IrqAllocationFailed);
            }
            Some(IrqClaim {
                address: addr,
                driver_id: drv.id,
                vector: vec,
            })
        } else {
            None
        };

        let dma_claim = if let Some((phys, size, align)) = dma_req {
            if size == 0 || validate_dma_alignment(phys, align).is_err() {
                if let Some(ic) = irq_claim {
                    let _ = irq_ctrl.unregister_and_free(ic.vector);
                }
                self.resources.release_device_claims(addr);
                return Err(DriverError::DmaValidationFailed);
            }
            Some(DmaClaim {
                address: addr,
                driver_id: drv.id,
                phys_addr: phys,
                size,
            })
        } else {
            None
        };

        if let Err(e) = (drv.init_fn)(rec) {
            if let Some(ic) = irq_claim {
                let _ = irq_ctrl.unregister_and_free(ic.vector);
            }
            self.resources.release_device_claims(addr);
            if self.binding_count < MAX_PCI_DEVICES {
                self.bindings[self.binding_count] = Some(DeviceBinding {
                    address: addr,
                    driver_id: Some(drv.id),
                    state: BindingState::Failed,
                });
                self.binding_count += 1;
            }
            return Err(e);
        }

        if self.binding_count < MAX_PCI_DEVICES {
            self.bindings[self.binding_count] = Some(DeviceBinding {
                address: addr,
                driver_id: Some(drv.id),
                state: BindingState::Initialized,
            });
            self.binding_count += 1;
        }
        Ok((drv.id, irq_claim, dma_claim))
    }

    /// Safely unbind a device and release its BAR and IRQ resources.
    pub fn unbind_device(
        &mut self,
        addr: PciAddress,
        irq_claim: Option<IrqClaim>,
        irq_ctrl: &mut InterruptController,
    ) {
        if let Some(ic) = irq_claim {
            let _ = irq_ctrl.unregister_and_free(ic.vector);
        }
        self.resources.release_device_claims(addr);
        for slot in &mut self.bindings[..self.binding_count] {
            if let Some(b) = slot {
                if b.address == addr {
                    b.state = BindingState::Unbound;
                }
            }
        }
    }
}

#[cfg(test)]
mod remediation_tests {
    use super::*;
    use crate::{PciBar, PciDeviceDescriptor};

    fn dummy_irq(_vec: u8) {}
    fn ok_init(_rec: &InventoryDeviceRecord) -> Result<(), DriverError> {
        Ok(())
    }
    fn fail_init(_rec: &InventoryDeviceRecord) -> Result<(), DriverError> {
        Err(DriverError::InitializationFailed)
    }

    fn make_desc(dev: u8, vid: u16, did: u16, port: u16) -> PciDeviceDescriptor {
        let mut d = PciDeviceDescriptor::empty();
        d.address = PciAddress::new(0, dev, 0);
        d.vendor_id = vid;
        d.device_id = did;
        d.bars[0] = PciBar {
            bar_type: BarType::IoPort { port },
            raw_value: (port as u32) | 1,
        };
        d
    }

    #[test]
    fn test_irq_dma_integration_and_rollback() {
        let mut reg = DriverRegistry::new();
        reg.register(DriverDescriptor {
            id: DriverId(1),
            name: "ok-drv",
            match_rule: DriverMatch::ExactVidDid {
                vendor_id: 0x1AF4,
                device_id: 0x1000,
            },
            init_fn: ok_init,
        })
        .unwrap();
        reg.register(DriverDescriptor {
            id: DriverId(2),
            name: "fail-drv",
            match_rule: DriverMatch::ExactVidDid {
                vendor_id: 0x8086,
                device_id: 0x1234,
            },
            init_fn: fail_init,
        })
        .unwrap();

        let mut inv = HardwareInventory::new();
        inv.insert_from_descriptor(&make_desc(2, 0x1AF4, 0x1000, 0xC000))
            .unwrap();
        inv.insert_from_descriptor(&make_desc(3, 0x8086, 0x1234, 0xC100))
            .unwrap();

        let mut mgr = DriverManager::new();
        let mut irq_ctrl = InterruptController::new();

        // Invalid DMA alignment rejected before init
        assert_eq!(
            mgr.bind_and_init_with_resources(
                &reg,
                &inv,
                PciAddress::new(0, 2, 0),
                Some(0),
                Some(dummy_irq),
                Some((0x1004, 4096, 4096)),
                &mut irq_ctrl,
            ),
            Err(DriverError::DmaValidationFailed)
        );
        assert_eq!(mgr.resources.active_claims(), 0);

        // Valid IRQ + DMA + Init -> succeeds
        let (id, irq_c, dma_c) = mgr
            .bind_and_init_with_resources(
                &reg,
                &inv,
                PciAddress::new(0, 2, 0),
                Some(0),
                Some(dummy_irq),
                Some((0x2000, 4096, 4096)),
                &mut irq_ctrl,
            )
            .unwrap();
        assert_eq!(id, DriverId(1));
        assert!(irq_c.is_some());
        assert!(dma_c.is_some());
        assert_eq!(mgr.resources.active_claims(), 1);

        // Init failure rolls back BAR + IRQ
        assert_eq!(
            mgr.bind_and_init_with_resources(
                &reg,
                &inv,
                PciAddress::new(0, 3, 0),
                Some(0),
                Some(dummy_irq),
                Some((0x4000, 4096, 4096)),
                &mut irq_ctrl,
            ),
            Err(DriverError::InitializationFailed)
        );
        assert_eq!(mgr.resources.active_claims(), 1);

        // Unbind releases BAR + IRQ cleanly
        mgr.unbind_device(PciAddress::new(0, 2, 0), irq_c, &mut irq_ctrl);
        assert_eq!(mgr.resources.active_claims(), 0);
        assert_eq!(
            mgr.binding_state(PciAddress::new(0, 2, 0)),
            Some(BindingState::Unbound)
        );
    }
}
