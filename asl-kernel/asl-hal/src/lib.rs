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

// -----------------------------------------------------------------------------
// V107-RING3-LIVE-001 (Phase E): Native Ring 3 Syscall & User-Fault Primitives
// -----------------------------------------------------------------------------

pub type SyscallDispatcher =
    extern "C" fn(num: u64, arg0: u64, arg1: u64, arg2: u64, arg3: u64, arg4: u64) -> i64;
pub type UserFaultHandler = fn(vector: u8, error_code: u64, rip: u64, fault_addr: u64);

static SYSCALL_DISPATCHER: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(0);
static USER_FAULT_HANDLER: core::sync::atomic::AtomicUsize =
    core::sync::atomic::AtomicUsize::new(0);

/// Register the kernel syscall dispatcher function (race-free atomic store).
pub fn set_syscall_dispatcher(dispatcher: SyscallDispatcher) {
    SYSCALL_DISPATCHER.store(dispatcher as usize, core::sync::atomic::Ordering::Release);
}

/// Register the kernel user-mode fault handler (race-free atomic store).
pub fn set_user_fault_handler(handler: UserFaultHandler) {
    USER_FAULT_HANDLER.store(handler as usize, core::sync::atomic::Ordering::Release);
}

/// Dispatch a syscall through the registered dispatcher, or return `-3` if none is registered.
pub extern "C" fn dispatch_syscall(
    num: u64,
    arg0: u64,
    arg1: u64,
    arg2: u64,
    arg3: u64,
    arg4: u64,
) -> i64 {
    let addr = SYSCALL_DISPATCHER.load(core::sync::atomic::Ordering::Acquire);
    if addr == 0 {
        return -3;
    }
    let f: SyscallDispatcher = unsafe { core::mem::transmute(addr) };
    f(num, arg0, arg1, arg2, arg3, arg4)
}

/// Invoke the registered user-mode fault handler, if present.
pub fn dispatch_user_fault(vector: u8, error_code: u64, rip: u64, fault_addr: u64) -> bool {
    let addr = USER_FAULT_HANDLER.load(core::sync::atomic::Ordering::Acquire);
    if addr == 0 {
        return false;
    }
    let f: UserFaultHandler = unsafe { core::mem::transmute(addr) };
    f(vector, error_code, rip, fault_addr);
    true
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
unsafe fn rdmsr(msr: u32) -> u64 {
    let lo: u32;
    let hi: u32;
    core::arch::asm!(
        "rdmsr",
        in("ecx") msr,
        out("eax") lo,
        out("edx") hi,
        options(nomem, nostack, preserves_flags)
    );
    ((hi as u64) << 32) | (lo as u64)
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
unsafe fn wrmsr(msr: u32, val: u64) {
    let lo = val as u32;
    let hi = (val >> 32) as u32;
    core::arch::asm!(
        "wrmsr",
        in("ecx") msr,
        in("eax") lo,
        in("edx") hi,
        options(nomem, nostack, preserves_flags)
    );
}

/// Configure x86_64 SYSCALL/SYSRET MSRs (`EFER.SCE`, `IA32_STAR`, `IA32_LSTAR`, `IA32_FMASK`).
///
/// # Safety
/// Must be called only on `x86_64` in Ring 0 with GDT selectors matching:
/// kernel CS = `0x08`, kernel SS = `0x10`, user base = `0x10` (user SS = `0x18|3`, user CS = `0x20|3`).
#[cfg(target_arch = "x86_64")]
pub unsafe fn init_syscall_msrs() {
    const IA32_EFER: u32 = 0xC000_0080;
    const IA32_STAR: u32 = 0xC000_0081;
    const IA32_LSTAR: u32 = 0xC000_0082;
    const IA32_FMASK: u32 = 0xC000_0084;

    // Enable SCE (bit 0) while preserving existing EFER bits (e.g. LME, LMA, NXE).
    let efer = rdmsr(IA32_EFER);
    wrmsr(IA32_EFER, efer | 1);

    // STAR[47:32] = kernel CS (0x08), STAR[63:48] = SYSRET base (0x10 -> SS=0x1B, CS=0x23).
    let star: u64 = (0x0028u64 << 32) | (0x0040u64 << 48);
    wrmsr(IA32_STAR, star);

    // LSTAR = syscall entry trampoline.
    wrmsr(IA32_LSTAR, asl_syscall_entry as *const () as usize as u64);

    // FMASK: clear IF (bit 9), DF (bit 10), TF (bit 8) on syscall entry.
    wrmsr(IA32_FMASK, 0x0700);
}

#[cfg(not(target_arch = "x86_64"))]
pub unsafe fn init_syscall_msrs() {}

/// Bare-metal x86_64 SYSCALL entry trampoline with per-CPU `swapgs` kernel stack switch
/// and non-returning `SYS_EXIT` continuation.
///
/// Field offsets in `#[repr(C)] PerCpuSyscallState`:
/// - `gs:[0x00]` = `kernel_rsp`
/// - `gs:[0x08]` = `user_rsp`
/// - `gs:[0x10]` = `exit_rsp`
/// - `gs:[0x18]` = `exit_rip`
/// - `gs:[0x20]` = `exit_code`
/// - `gs:[0x28]` = `exited`
#[cfg(target_arch = "x86_64")]
#[unsafe(naked)]
pub extern "C" fn asl_syscall_entry() {
    core::arch::naked_asm!(
        "swapgs",
        "mov gs:[0x08], rsp", // save user RSP
        "mov rsp, gs:[0x00]", // switch to per-CPU kernel stack
        "push rcx",           // saved user RIP
        "push r11",           // saved user RFLAGS
        "push rbx",
        "push rbp",
        "push r12",
        "push r13",
        "push r14",
        "push r15",
        "mov r9, r8",         // arg4
        "mov r8, r10",        // arg3 (x86_64 syscall ABI uses r10)
        "mov rcx, rdx",       // arg2
        "mov rdx, rsi",       // arg1
        "mov rsi, rdi",       // arg0
        "mov rdi, rax",       // syscall number
        "call {dispatch}",
        "cmp qword ptr gs:[0x28], 1", // did SYS_EXIT set exited == 1?
        "jne 2f",
        "mov rax, gs:[0x20]", // return exit_code in RAX
        "mov rsp, gs:[0x10]", // restore kernel continuation RSP
        "jmp qword ptr gs:[0x18]", // jump to kernel continuation RIP (do NOT sysretq!)
        "2:",
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbp",
        "pop rbx",
        "pop r11",
        "pop rcx",
        "mov rsp, gs:[0x08]", // restore user RSP
        "swapgs",
        "sysretq",
        dispatch = sym dispatch_syscall,
    );
}

#[cfg(test)]
mod ring3_hal_tests {
    use super::*;

    extern "C" fn dummy_dispatch(num: u64, _a0: u64, _a1: u64, _a2: u64, _a3: u64, _a4: u64) -> i64 {
        match num {
            1 => 0,
            8 => 1,
            _ => -3,
        }
    }

    #[test]
    fn test_syscall_dispatcher_registration_and_undefined() {
        SYSCALL_DISPATCHER.store(0, core::sync::atomic::Ordering::Release);
        assert_eq!(dispatch_syscall(8, 0, 0, 0, 0, 0), -3);
        set_syscall_dispatcher(dummy_dispatch);
        assert_eq!(dispatch_syscall(8, 0, 0, 0, 0, 0), 1);
        assert_eq!(dispatch_syscall(5, 0, 0, 0, 0, 0), -3);
        assert_eq!(dispatch_syscall(1, 0, 0, 0, 0, 0), 0);
    }
}

// -----------------------------------------------------------------------------
// V107-RING3-LIVE-001 (Phase G): Per-CPU Syscall Stack & Exit Continuation State
// -----------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PerCpuSyscallState {
    pub kernel_rsp: u64,
    pub user_rsp: u64,
    pub exit_rsp: u64,
    pub exit_rip: u64,
    pub exit_code: i64,
    pub exited: u64,
}

impl PerCpuSyscallState {
    pub const fn new(kernel_rsp: u64) -> Self {
        Self {
            kernel_rsp,
            user_rsp: 0,
            exit_rsp: 0,
            exit_rip: 0,
            exit_code: 0,
            exited: 0,
        }
    }

    pub fn set_exit_context(&mut self, exit_rsp: u64, exit_rip: u64) {
        self.exit_rsp = exit_rsp;
        self.exit_rip = exit_rip;
        self.exit_code = 0;
        self.exited = 0;
    }

    pub fn record_exit(&mut self, code: i64) {
        self.exit_code = code;
        self.exited = 1;
    }
}

/// Program `IA32_GS_BASE` / `IA32_KERNEL_GS_BASE` to point at this CPU's `PerCpuSyscallState`.
///
/// # Safety
/// `state` must remain valid and pinned in memory for the lifetime of Ring 3 execution on this CPU.
#[cfg(target_arch = "x86_64")]
pub unsafe fn init_per_cpu_syscall_state(state: *const PerCpuSyscallState) {
    const IA32_GS_BASE: u32 = 0xC000_0101;
    const IA32_KERNEL_GS_BASE: u32 = 0xC000_0102;
    let addr = state as usize as u64;
    wrmsr(IA32_GS_BASE, addr);
    wrmsr(IA32_KERNEL_GS_BASE, 0);
}

#[cfg(not(target_arch = "x86_64"))]
pub unsafe fn init_per_cpu_syscall_state(_state: *const PerCpuSyscallState) {}

#[cfg(test)]
mod phase_g_per_cpu_tests {
    use super::*;

    #[test]
    fn test_per_cpu_syscall_state_layout_and_exit() {
        let mut s = PerCpuSyscallState::new(0xFFFF_8000_0020_0000);
        assert_eq!(s.kernel_rsp, 0xFFFF_8000_0020_0000);
        assert_eq!(s.exited, 0);
        s.set_exit_context(0xFFFF_8000_001F_F000, 0xFFFF_FFFF_8010_5000);
        assert_eq!(s.exit_rsp, 0xFFFF_8000_001F_F000);
        assert_eq!(s.exit_rip, 0xFFFF_FFFF_8010_5000);
        s.record_exit(0);
        assert_eq!(s.exited, 1);
        assert_eq!(s.exit_code, 0);
        // Compile-time / runtime proof that #[repr(C)] field offsets match asl_syscall_entry gs:[...] offsets.
        assert_eq!(core::mem::offset_of!(PerCpuSyscallState, kernel_rsp), 0x00);
        assert_eq!(core::mem::offset_of!(PerCpuSyscallState, user_rsp), 0x08);
        assert_eq!(core::mem::offset_of!(PerCpuSyscallState, exit_rsp), 0x10);
        assert_eq!(core::mem::offset_of!(PerCpuSyscallState, exit_rip), 0x18);
        assert_eq!(core::mem::offset_of!(PerCpuSyscallState, exit_code), 0x20);
        assert_eq!(core::mem::offset_of!(PerCpuSyscallState, exited), 0x28);
    }
}

// Selector constants & legacy compatibility accessors required by m33_suite.rs
pub const USER_CS: u16 = 0x53;
pub const USER_DS: u16 = 0x4B;
pub static mut SYSCALL_KERNEL_RSP: u64 = 0;

/// Set the kernel RSP0 stack pointer used during Ring 3 -> Ring 0 transitions.
///
/// # Safety
/// `rsp` must point to the top of a valid, 16-byte-aligned kernel stack.
pub unsafe fn set_kernel_stack(rsp: u64) {
    unsafe {
        SYSCALL_KERNEL_RSP = rsp;
    }
}
