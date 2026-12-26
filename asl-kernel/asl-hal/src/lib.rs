//! ASL Hardware Abstraction Layer (HAL) Core Traits
//! ================================================
//! Kontrak Abstraksi Hardware Universal untuk 150 Arsitektur Dunia.
//! Mengisolasi manipulasi register silikon, interrupt controller, timer deterministik,
//! dan Serial Debugger tanpa tergantung pada jenis CPU fisik.

#![no_std]

pub mod cache;
pub mod interrupts;
pub use cache::{
    BounceBufferPolicy, BounceDecision, CacheMaintenanceOps, CoherentNoopOps, IsolatedBounceBuffer,
    CACHE_LINE,
};

pub mod mmio;
pub use mmio::MmioRegister;

pub mod dma_space;
pub use dma_space::{
    BOUNCE_SLOT_COUNT, BOUNCE_SLOT_SIZE, BounceAddressSpace, DmaAddressFault, DmaAddressSpace,
    DmaDeviceAddress, DmaError, DmaFaultRecord, IdentityDmaSpace, IommuTranslationSpace,
    IovaLease, MpuFirewallDmaSpace,
};

pub mod vtd;
pub use vtd::{
    DmarInfo, QiDesc, VtdAddressSpace, VtdFaultRecord, VTD_DOMAIN_COUNT, VTD_FAULT_RING,
    VTD_GCMD_TE, VTD_GSTS_TE, VTD_IOVA_BASE, VTD_QI_RING, VTD_REG_CAP, VTD_REG_ECAP,
    VTD_REG_GCMD, VTD_REG_GSTS, VTD_REG_IQA, VTD_REG_IQH, VTD_REG_IQT, VTD_REG_RTADDR,
    VTD_REG_VER, VTD_SLOT_COUNT,
};

pub mod x86_fault;
pub use x86_fault::*;

pub mod apic;
pub use apic::*;

use asl_bootloader::TargetArch;

/// Trait pengontrol interupsi CPU (APIC/PIC di x86, GIC di ARM, PLIC di RISC-V, dsb.)
pub trait InterruptController {
    /// Inisialisasi interrupt controller
    fn init(&mut self) -> Result<(), &'static str>;
    /// Aktifkan interupsi hardware tertentu
    fn enable_irq(&mut self, irq: u32);
    /// Nonaktifkan interupsi hardware tertentu
    fn disable_irq(&mut self, irq: u32);
    /// Sinyal End of Interrupt (EOI)
    fn end_of_interrupt(&mut self, irq: u32);
}

/// Trait pewaktu deterministik avionik (Timer dengan resolusi sub-mikrodetik)
pub trait DeterministicTimer {
    /// Inisialisasi timer dengan frekuensi target (Hz)
    fn init(&mut self, frequency_hz: u64) -> Result<(), &'static str>;
    /// Membaca tick timer presisi tinggi saat ini (Hardware Clock Tick)
    fn current_ticks(&self) -> u64;
    /// Membaca nanodetik yang telah berlalu
    fn elapsed_nanos(&self) -> u64;
}

/// Trait output diagnostik serial awal (UART / Mini UART / Early Console)
pub trait EarlyDiagnosticConsole {
    /// Inisialisasi baudrate serial (default 115200)
    fn init(&mut self, base_addr: u64, baud_rate: u32) -> Result<(), &'static str>;
    /// Mengirimkan 1 byte data
    fn write_byte(&mut self, byte: u8);
    /// Mengirimkan string ASCII
    fn write_str(&mut self, s: &str) {
        for b in s.bytes() {
            self.write_byte(b);
        }
    }
}

/// Trait Manajemen Partisi Memori Hardware (MMU / MPU)
pub trait MemoryManagementUnit {
    /// Mengaktifkan proteksi halaman (Paging / MPU regions)
    fn enable_paging(&mut self) -> Result<(), &'static str>;
    /// Map halaman virtual ke alamat fisik
    fn map_page(&mut self, virt_addr: u64, phys_addr: u64, flags: u32) -> Result<(), &'static str>;
    /// Flush TLB (Translation Lookaside Buffer)
    fn flush_tlb(&mut self, virt_addr: u64);
}

/// State mesin arsitektur aktif
pub struct ArchitectureRuntime {
    pub arch: TargetArch,
    pub cpu_cores_count: u32,
    pub page_size: usize,
}

impl ArchitectureRuntime {
    pub const fn new(arch: TargetArch) -> Self {
        Self {
            arch,
            cpu_cores_count: 1,
            page_size: 4096, // Standar 4KB paging
        }
    }
}


// ============================================================================
// v1.0.5 Priority 2: Safe Thermal MSR Probe (CPUID Leaf 0x06 + MSR 0x19C)
// ============================================================================

#[cfg(target_arch = "x86_64")]
pub fn has_digital_thermal_sensor() -> bool {
    let eax: u32;
    unsafe {
        core::arch::asm!(
            "push rbx",
            "mov eax, 6",
            "cpuid",
            "pop rbx",
            out("eax") eax,
            out("ecx") _,
            out("edx") _,
            options(nomem, preserves_flags)
        );
    }
    (eax & 1) != 0
}

#[cfg(not(target_arch = "x86_64"))]
pub fn has_digital_thermal_sensor() -> bool {
    false
}

#[cfg(target_arch = "x86_64")]
pub fn read_ia32_therm_status() -> Option<u64> {
    if !has_digital_thermal_sensor() {
        return None;
    }
    let lo: u32;
    let hi: u32;
    unsafe {
        core::arch::asm!(
            "rdmsr",
            in("ecx") 0x19Cu32,
            out("eax") lo,
            out("edx") hi,
            options(nomem, nostack, preserves_flags)
        );
    }
    Some(((hi as u64) << 32) | (lo as u64))
}

#[cfg(not(target_arch = "x86_64"))]
pub fn read_ia32_therm_status() -> Option<u64> {
    None
}


pub fn parse_ia32_therm_status_c(msr_val: u64, tj_max_c: u32) -> Option<u32> {
    let reading_valid = ((msr_val >> 31) & 1) != 0;
    if !reading_valid {
        return None;
    }
    let digital_readout = ((msr_val >> 16) & 0x7F) as u32;
    Some(tj_max_c.saturating_sub(digital_readout))
}

#[cfg(test)]
mod therm_parse_tests {
    use super::*;

    #[test]
    fn test_parse_ia32_therm_status_c() {
        assert_eq!(parse_ia32_therm_status_c(0, 100), None);
        let valid_msr = (1u64 << 31) | (35u64 << 16);
        assert_eq!(parse_ia32_therm_status_c(valid_msr, 100), Some(65));
    }
}
