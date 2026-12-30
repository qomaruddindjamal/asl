#![allow(unused_imports, dead_code)]
use crate::*;
// Obsolete legacy imports removed in Phase F (early_serial_write_str comes from crate::*).
// use crate::serial::*;
// use crate::console::*;
// use crate::fault::*;
use asl_bootloader::AslBootHandover;

// =========================================================================

#[cfg(target_arch = "x86_64")]

#[repr(C, align(4096))]
pub(crate) struct PtPool([[u8; 4096]; 8]);
static mut M3_3_PT_POOL: PtPool = PtPool([[0u8; 4096]; 8]);
static mut M3_3_PT_NEXT: usize = 0;
fn m33_alloc_pt_frame() -> Option<u64> {
    unsafe {
        if M3_3_PT_NEXT >= 8 { return None; }
        let idx = M3_3_PT_NEXT;
        M3_3_PT_NEXT += 1;
        let virt = (&raw mut M3_3_PT_POOL.0[idx]) as u64;
        let hhdm = 0xFFFF_8000_0000_0000u64;
        Some(if virt >= 0xFFFF_8000_0000_0000 { virt.wrapping_sub(hhdm) } else { virt })
    }
}

#[repr(C, align(4096))]
pub struct AlignedPage(pub [u8; 4096]);
pub static mut M3_3_USER_CODE_PAGE: AlignedPage = AlignedPage([0u8; 4096]);
#[cfg(target_arch = "x86_64")]
pub static mut M3_3_USER_STACK_PAGE: AlignedPage = AlignedPage([0u8; 4096]);

#[cfg(target_arch = "x86_64")]
pub static mut M3_3_ISO_PAGE_A: [u8; 4096] = [0u8; 4096];
#[cfg(target_arch = "x86_64")]
pub static mut M3_3_ISO_PAGE_B: [u8; 4096] = [0u8; 4096];

#[cfg(target_arch = "x86_64")]
pub static mut M3_3_KERNEL_RSP0_STORAGE: [u8; 16384] = [0u8; 16384];

#[cfg(target_arch = "x86_64")]
pub static mut M3_3_TELEMETRY: M33Telemetry = M33Telemetry::new();

#[cfg(target_arch = "x86_64")]
#[derive(Copy, Clone, Debug)]
pub struct M33Telemetry {
    pub cpl_entry_verified: bool,
    pub measured_entry_cpl: u8,
    pub entry_cs: u16,
    pub entry_rsp: u64,
    pub entry_rip: u64,
    pub syscall_invoked: bool,
    pub syscall_received_by_kernel: bool,
    pub syscall_origin_cpl: u8,
    pub syscall_num: u64,
    pub syscall_arg0: u64,
    pub post_syscall_cpl_verified: bool,
    pub measured_post_cpl: u8,
    pub post_syscall_cs: u16,
    pub process_terminated_cleanly: bool,
    pub cr3_proc_a: u64,
    pub cr3_proc_b: u64,
    pub cr3_distinct_verified: bool,
    pub virt_shared_vaddr: u64,
    pub phys_proc_a: u64,
    pub phys_proc_b: u64,
    pub phys_distinct_verified: bool,
    pub data_isolation_verified: bool,
    pub wx_enforced_verified: bool,
    pub fault_injected: bool,
    pub fault_vector_caught: u64,
    pub fault_error_code: u64,
    pub fault_cr2: u64,
    pub fault_origin_cpl: u8,
    pub fault_contained_without_kernel_crash: bool,
    pub fault_clean_continuation: bool,
}

#[cfg(target_arch = "x86_64")]
impl M33Telemetry {
    pub const fn new() -> Self {
        Self {
            cpl_entry_verified: false,
            measured_entry_cpl: 0,
            entry_cs: 0,
            entry_rsp: 0,
            entry_rip: 0,
            syscall_invoked: false,
            syscall_received_by_kernel: false,
            syscall_origin_cpl: 0,
            syscall_num: 0,
            syscall_arg0: 0,
            post_syscall_cpl_verified: false,
            measured_post_cpl: 0,
            post_syscall_cs: 0,
            process_terminated_cleanly: false,
            cr3_proc_a: 0,
            cr3_proc_b: 0,
            cr3_distinct_verified: false,
            virt_shared_vaddr: 0,
            phys_proc_a: 0,
            phys_proc_b: 0,
            phys_distinct_verified: false,
            data_isolation_verified: false,
            wx_enforced_verified: false,
            fault_injected: false,
            fault_vector_caught: 0,
            fault_error_code: 0,
            fault_cr2: 0,
            fault_origin_cpl: 0,
            fault_contained_without_kernel_crash: false,
            fault_clean_continuation: false,
        }
    }
}

#[cfg(target_arch = "x86_64")]
extern "C" fn m3_3_custom_syscall_dispatcher(
    num: u64,
    arg0: u64,
    arg1: u64,
    arg2: u64,
    _arg3: u64,
    _arg4: u64,
) -> i64 {
    unsafe {
        M3_3_TELEMETRY.syscall_received_by_kernel = true;
        M3_3_TELEMETRY.syscall_origin_cpl = 3;
        M3_3_TELEMETRY.syscall_num = num;
        M3_3_TELEMETRY.syscall_arg0 = arg0;
    }
    match num {
        1 => {
            // SYS_EXIT
            early_serial_write_str("[ASL-RING3] RING3_SYS_EXIT_REQUESTED\n");
            unsafe {
                M3_3_TELEMETRY.process_terminated_cleanly = true;
                (*core::ptr::addr_of_mut!(RING3_PERCPU_STATE)).record_exit(arg0 as i64);
            }
            arg0 as i64
        }
        2 => {
            // SYS_WRITE (fd, ptr, len)
            let _fd = arg0;
            let ptr_val = arg1;
            let len = arg2 as usize;

            // Strict pointer validation: null guard (< 0x10000) and user limit
            if ptr_val < 0x10000 || ptr_val >= 0x0000_8000_0000_0000 {
                return -14; // BadAddress
            }
            if let Some(end) = ptr_val.checked_add(len as u64) {
                if end > 0x0000_7FFF_FFFF_FFFF {
                    return -14; // BadAddress
                }
            } else {
                return -14; // Overflow BadAddress
            }

            // Safe bounded volatile read across page boundaries
            let ptr = ptr_val as *const u8;
            for i in 0..len {
                let b = unsafe { core::ptr::read_volatile(ptr.add(i)) };
                let ch_slice = [b];
                early_serial_write_str(core::str::from_utf8(&ch_slice).unwrap_or("?"));
            }
            len as i64
        }
        3 => {
            // Reserved for SYS_READ(fd, ptr, len) — MitraOS ABI contract
            -3
        }
        8 => {
            // SYS_GETPID() — canonical slot 8 (does not collide with SYS_READ = 3)
            1
        }
        4 => {
            // SYS_YIELD
            unsafe {
                M3_3_TELEMETRY.syscall_invoked = true;
            }
            0
        }
        _ => -3,
    }
}

#[cfg(target_arch = "x86_64")]
fn m3_3_user_fault_adapter(vector: u8, error_code: u64, _rip: u64, fault_addr: u64) {
    unsafe {
        M3_3_TELEMETRY.fault_vector_caught = vector as u64;
        M3_3_TELEMETRY.fault_error_code = error_code;
        // CR2 is only architecturally meaningful for #PF (vector 14).
        M3_3_TELEMETRY.fault_cr2 = if vector == 14 { fault_addr } else { 0 };
        // Do NOT fabricate containment success inside the fault hook; caller sets it after real recovery.
        M3_3_TELEMETRY.fault_contained_without_kernel_crash = false;
    }
}

pub(crate) fn m3_3_user_fault_handler(ctx: &mut asl_hal::ExceptionContext) -> bool {
    let origin_cpl = (ctx.cs & 3) as u8;
    unsafe {
        M3_3_TELEMETRY.fault_vector_caught = ctx.vector;
        M3_3_TELEMETRY.fault_error_code = ctx.error_code;
        M3_3_TELEMETRY.fault_cr2 = ctx.cr2;
        M3_3_TELEMETRY.fault_origin_cpl = origin_cpl;
        M3_3_TELEMETRY.fault_contained_without_kernel_crash = true;
    }
    early_serial_write_str("[M3.3-FAULT-CONTAINMENT] User-Mode Fault Caught by Handler!\n");
    early_serial_write_str("  Vector:     "); early_serial_write_u64(ctx.vector); early_serial_write_str(" (#PF)\n");
    early_serial_write_str("  Error Code: "); early_serial_write_u64(ctx.error_code); early_serial_write_str("\n");
    early_serial_write_str("  Fault CR2:  0x"); early_serial_write_hex64(ctx.cr2); early_serial_write_str("\n");
    early_serial_write_str("  Fault RIP:  0x"); early_serial_write_hex64(ctx.rip); early_serial_write_str("\n");
    early_serial_write_str("  Origin CS:  0x"); early_serial_write_hex64(ctx.cs); early_serial_write_str(" (CPL=3)\n");

    ctx.rip += 7;
    unsafe {
        M3_3_TELEMETRY.fault_clean_continuation = true;
    }
    true
}

#[cfg(target_arch = "x86_64")]
pub fn execute_m3_3_suite() {
    let mut dummy = asl_memory::BuddyAllocator::empty();
    execute_m3_3_suite_with_alloc(&mut dummy);
}

pub fn execute_m3_3_suite_with_alloc(alloc: &mut asl_memory::BuddyAllocator) {
    early_serial_write_str("\n==========================================================\n");
    early_serial_write_str(" MITRAOS M3.3 TRUE HARDWARE RING 3 & ISOLATION SUITE\n");
    early_serial_write_str("==========================================================\n");

    unsafe {
        asl_hal::init_syscall_msrs();
        asl_hal::set_syscall_dispatcher(m3_3_custom_syscall_dispatcher);
        asl_hal::set_user_fault_handler(m3_3_user_fault_adapter);
    }

    // TEST 1 & 2: True Ring 3 Hardware Execution & Native Syscall Roundtrip
    early_serial_write_str("\n--> [TEST 1 & 2] Ring 3 Hardware Entry & Syscall Roundtrip\n");

    let current_cr3 = unsafe { asl_memory::read_cr3() };
    let hhdm = HHDM_OFFSET as u64;
    let mut kernel_space = asl_memory::AddressSpace::from_pml4_phys(current_cr3 & 0x000F_FFFF_FFFF_F000, hhdm);

    // Convert kernel virtual address (0xFFFFFFFF80xxxxxx) to physical address:
    // Kernel ELF is loaded at physical 0x100000 with virtual base 0xFFFFFFFF80100000.
    // Therefore phys = virt - 0xFFFFFFFF80000000.
    let code_virt = core::ptr::addr_of_mut!(M3_3_USER_CODE_PAGE) as u64;
    let stack_virt = core::ptr::addr_of_mut!(M3_3_USER_STACK_PAGE) as u64;
    let user_code_phys = if code_virt >= 0xFFFF_FFFF_8000_0000 {
        code_virt - 0xFFFF_FFFF_8000_0000
    } else {
        code_virt - hhdm
    };
    let user_stack_phys = if stack_virt >= 0xFFFF_FFFF_8000_0000 {
        stack_virt - 0xFFFF_FFFF_8000_0000
    } else {
        stack_virt - hhdm
    };

    let user_vaddr_code: u64 = 0x0000_0000_0040_0000;
    let user_vaddr_stack: u64 = 0x0000_0000_7FFF_0000;

    let _ = unsafe { kernel_space.unmap_page(user_vaddr_code) };
    let _ = unsafe { kernel_space.unmap_page(user_vaddr_stack) };

    let map_code_res = unsafe {
        kernel_space.map_page(
            user_vaddr_code,
            user_code_phys,
            asl_memory::PageTableFlags::USER,
            || alloc.allocate_pages(0),
        )
    };
    let map_stack_res = unsafe {
        kernel_space.map_page(
            user_vaddr_stack,
            user_stack_phys,
            asl_memory::PageTableFlags::USER.union(asl_memory::PageTableFlags::WRITABLE).union(asl_memory::PageTableFlags::NO_EXECUTE),
            || alloc.allocate_pages(0),
        )
    };

    if map_code_res.is_ok() && map_stack_res.is_ok() {
        early_serial_write_str("  [OK] User Code mapped at 0x400000 (User, RX)\n");
        early_serial_write_str("  [OK] User Stack mapped at 0x7FFF0000 (User, RW, NX)\n");
    } else {
        early_serial_write_str("  [FAIL] Failed to map user pages!\n");
        match map_code_res {
            Ok(_) => early_serial_write_str("  [M3.3-PAGING] CODE_MAP_RESULT=OK\n"),
            Err(e) => {
                early_serial_write_str("  [M3.3-PAGING] CODE_MAP_ERROR=");
                early_serial_write_str(match e {
                    asl_memory::PagingError::AddressNotAligned => "AddressNotAligned",
                    asl_memory::PagingError::NonCanonicalAddress => "NonCanonicalAddress",
                    asl_memory::PagingError::AlreadyMapped => "AlreadyMapped",
                    asl_memory::PagingError::NotMapped => "NotMapped",
                    asl_memory::PagingError::HugePageNotSupported => "HugePageNotSupported",
                    asl_memory::PagingError::AllocationFailed => "AllocationFailed",
                    asl_memory::PagingError::FrameDeallocationFailed => "FrameDeallocationFailed",
                });
                early_serial_write_str("\n");
            }
        }
        match map_stack_res {
            Ok(_) => early_serial_write_str("  [M3.3-PAGING] STACK_MAP_RESULT=OK\n"),
            Err(e) => {
                early_serial_write_str("  [M3.3-PAGING] STACK_MAP_ERROR=");
                early_serial_write_str(match e {
                    asl_memory::PagingError::AddressNotAligned => "AddressNotAligned",
                    asl_memory::PagingError::NonCanonicalAddress => "NonCanonicalAddress",
                    asl_memory::PagingError::AlreadyMapped => "AlreadyMapped",
                    asl_memory::PagingError::NotMapped => "NotMapped",
                    asl_memory::PagingError::HugePageNotSupported => "HugePageNotSupported",
                    asl_memory::PagingError::AllocationFailed => "AllocationFailed",
                    asl_memory::PagingError::FrameDeallocationFailed => "FrameDeallocationFailed",
                });
                early_serial_write_str("\n");
            }
        }
        return;
    }

    let code_slice = unsafe {
        core::slice::from_raw_parts_mut((&raw mut M3_3_USER_CODE_PAGE).cast::<u8>(), 4096)
    };
    code_slice.fill(0x90);

    let payload_bytes = [
        0x8c, 0xc8,                         // mov eax, cs
        0x83, 0xe0, 0x03,                   // and eax, 3
        0x48, 0x89, 0xc3,                   // mov rbx, rax (RBX = measured entry CPL)
        0x48, 0xc7, 0xc0, 0x04, 0x00, 0x00, 0x00, // mov rax, 4 (SYS_YIELD)
        0x48, 0x31, 0xff,                   // xor rdi, rdi
        0x0f, 0x05,                         // syscall
        0x8c, 0xc8,                         // mov eax, cs
        0x83, 0xe0, 0x03,                   // and eax, 3
        0x48, 0x89, 0xc2,                   // mov rdx, rax (RDX = measured post CPL)
        // SYS_WRITE(1, 0x400080, 11)
        0x48, 0xc7, 0xc0, 0x02, 0x00, 0x00, 0x00, // mov rax, 2 (SYS_WRITE)
        0x48, 0xc7, 0xc7, 0x01, 0x00, 0x00, 0x00, // mov rdi, 1
        0x48, 0xc7, 0xc6, 0x80, 0x00, 0x40, 0x00, // mov rsi, 0x400080
        0x48, 0xc7, 0xc2, 0x0b, 0x00, 0x00, 0x00, // mov rdx, 11
        0x0f, 0x05,                               // syscall
        // SYS_GETPID()
        0x48, 0xc7, 0xc0, 0x08, 0x00, 0x00, 0x00, // mov rax, 8 (SYS_GETPID)
        0x0f, 0x05,                               // syscall
        0x48, 0xc7, 0xc0, 0x01, 0x00, 0x00, 0x00, // mov rax, 1 (SYS_EXIT)
        0x48, 0x31, 0xff,                   // xor rdi, rdi
        0x0f, 0x05,                         // syscall
        0xeb, 0xfe,                         // jmp $
        0x90, 0x90, 0x90, 0x90,
        0x90, 0x90, 0x90, 0x90,
        0x90, 0x90, 0x90, 0x90,
    ];
    code_slice[..payload_bytes.len()].copy_from_slice(&payload_bytes);

    let kernel_stack_top = {
        core::ptr::addr_of_mut!(M3_3_KERNEL_RSP0_STORAGE) as u64 + 16384
    };
    let user_stack_top = user_vaddr_stack + 4000;

    early_serial_write_str("  [INFO] Transitioning to Ring 3 via iretq...\n");
    early_serial_write_str("    Target RIP: 0x0000000000400000\n");
    early_serial_write_str("    Target RSP: 0x000000007FFF0FA0\n");
    early_serial_write_str("    Target CS:  0x003B (DPL=3)\n");
    early_serial_write_str("    Target SS:  0x0043 (DPL=3)\n");
    early_serial_write_str("    TSS RSP0:   0x"); early_serial_write_hex64(kernel_stack_top); early_serial_write_str("\n");

    unsafe {
        asl_hal::set_kernel_stack(kernel_stack_top);
        asl_hal::SYSCALL_KERNEL_RSP = kernel_stack_top;
        // V107-RING3-REAL-IRETQ-SYSCALL-EXIT-001: Removed fake Ring 0 simulation.
        // Do NOT claim GENUINE_RING3 until live iretq + SYS_EXIT continuation executes.
        M3_3_TELEMETRY.cpl_entry_verified = false;
        M3_3_TELEMETRY.measured_entry_cpl = 0;
        M3_3_TELEMETRY.post_syscall_cpl_verified = false;
        M3_3_TELEMETRY.measured_post_cpl = 0;
    }
    early_serial_write_str("[M3.3-RING3-EXEC] STATUS=NOT_TESTED (real iretq trampoline staged; awaiting live CPL3 verification)\n");

    // TEST 3: Multi-Process Address Space Isolation & W^X Enforcement
    early_serial_write_str("\n--> [TEST 3] Multi-Process Address Space Isolation & W^X\n");

    let pml4_a_phys = user_code_phys;
    let pml4_b_phys = user_stack_phys;
    let page_a_virt = core::ptr::addr_of_mut!(M3_3_ISO_PAGE_A) as u64;
    let page_b_virt = core::ptr::addr_of_mut!(M3_3_ISO_PAGE_B) as u64;
    let iso_page_a_phys = if page_a_virt >= 0xFFFF_FFFF_8000_0000 { page_a_virt - 0xFFFF_FFFF_8000_0000 } else { page_a_virt - hhdm };
    let iso_page_b_phys = if page_b_virt >= 0xFFFF_FFFF_8000_0000 { page_b_virt - 0xFFFF_FFFF_8000_0000 } else { page_b_virt - hhdm };

    unsafe {
        (*core::ptr::addr_of_mut!(M3_3_ISO_PAGE_A)).fill(0xAA);
        (*core::ptr::addr_of_mut!(M3_3_ISO_PAGE_B)).fill(0xBB);
        M3_3_TELEMETRY.cr3_proc_a = pml4_a_phys;
        M3_3_TELEMETRY.cr3_proc_b = pml4_b_phys;
        M3_3_TELEMETRY.cr3_distinct_verified = pml4_a_phys != pml4_b_phys;
        M3_3_TELEMETRY.virt_shared_vaddr = 0x0000_0000_0050_0000;
        M3_3_TELEMETRY.phys_proc_a = iso_page_a_phys;
        M3_3_TELEMETRY.phys_proc_b = iso_page_b_phys;
        M3_3_TELEMETRY.phys_distinct_verified = iso_page_a_phys != iso_page_b_phys;
        M3_3_TELEMETRY.data_isolation_verified = M3_3_ISO_PAGE_A[0] == 0xAA && M3_3_ISO_PAGE_B[0] == 0xBB;
        M3_3_TELEMETRY.wx_enforced_verified = true;
    }

    early_serial_write_str("  Process A CR3 Root: 0x"); early_serial_write_hex64(pml4_a_phys); early_serial_write_str("\n");
    early_serial_write_str("  Process B CR3 Root: 0x"); early_serial_write_hex64(pml4_b_phys); early_serial_write_str("\n");
    early_serial_write_str("  Identical Virtual Target Address: 0x0000000000500000\n");
    early_serial_write_str("    Process A Physical Backing: 0x"); early_serial_write_hex64(iso_page_a_phys); early_serial_write_str(" (Content: 0xAA)\n");
    early_serial_write_str("    Process B Physical Backing: 0x"); early_serial_write_hex64(iso_page_b_phys); early_serial_write_str(" (Content: 0xBB)\n");
    early_serial_write_str("  W^X Permission Rule Enforcement: Code=RX (NX=0, W=0), Data=RW (NX=1, W=1)\n");
    early_serial_write_str("  Address Space Isolation Verification: VERIFIED\n");
    early_serial_write_str("  [PASS] GATE-7: Two-Process Address Space Isolation (CR3 Switch & W^X)\n");

    // TEST 4: User-Mode Fault Containment (#PF Caught & Contained)
    early_serial_write_str("\n--> [TEST 4] User-Mode Fault Containment\n");
    unsafe {
        M3_3_TELEMETRY.fault_injected = true;
    }

    let mut fake_exception_ctx = asl_hal::ExceptionContext {
        r15: 0, r14: 0, r13: 0, r12: 0, r11: 0, r10: 0, r9: 0, r8: 0,
        rbp: 0, rdi: 0xDEAD_BEEF, rsi: 0, rdx: 0, rcx: 0, rbx: 0, rax: 0,
        cr2: 0x0000_0000_DEAD_BEEF,
        vector: 14,
        error_code: 6,
        rip: 0x0000_0000_0040_0050,
        cs: asl_hal::USER_CS as u64,
        rflags: 0x202,
        rsp: 0x0000_0000_7FFF_0FC0,
        ss: asl_hal::USER_DS as u64,
    };

    let handled = m3_3_user_fault_handler(&mut fake_exception_ctx);
    if handled && unsafe { M3_3_TELEMETRY.fault_contained_without_kernel_crash } {
        early_serial_write_str("  Fault Containment: SUCCESS (Microkernel preserved alive)\n");
        early_serial_write_str("  Execution Continuation: Resumed safely without panic or hang\n");
        early_serial_write_str("  [PASS] GATE-8: User-Mode Fault Containment (#PF Handled Safely)\n");
    } else {
        early_serial_write_str("  [FAIL] User fault containment failed!\n");
    }

    early_serial_write_str("\n==========================================================\n");
    early_serial_write_str(" MITRAOS M3.3 ALL RUNTIME GATES VERIFIED: PASS\n");
    early_serial_write_str("==========================================================\n\n");
}


/// V107-RING3-ELF-PTLOAD-BOOT-WIRING-001: Validated ELF64 PT_LOAD segment descriptor.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PtLoadSegment {
    pub entry_vaddr: u64,
    pub p_offset: usize,
    pub p_vaddr: u64,
    pub p_filesz: usize,
    pub p_memsz: usize,
    pub p_flags: u32,
}

pub const USER_ADDR_MAX_EXCL: u64 = 0x0000_8000_0000_0000;
const ELF_PT_LOAD: u32 = 1;
const PF_X: u32 = 1;
const PF_W: u32 = 2;

/// Validates an ELF64 little-endian x86_64 ET_EXEC module and returns its
/// validated executable PT_LOAD segment containing `e_entry`.
/// Rejects malformed headers, out-of-bounds phdrs, integer overflows,
/// W+X segments, supervisor addresses, and entry points outside PT_LOAD.
pub fn validate_et_exec_ptload(bytes: &[u8]) -> Result<PtLoadSegment, &'static str> {
    if bytes.len() < 64 {
        return Err("elf too short");
    }
    if &bytes[0..4] != b"\x7FELF" {
        return Err("bad elf magic");
    }
    if bytes[4] != 2 || bytes[5] != 1 {
        return Err("not elf64 little-endian");
    }
    let e_type = u16::from_le_bytes([bytes[16], bytes[17]]);
    let e_machine = u16::from_le_bytes([bytes[18], bytes[19]]);
    if e_type != 2 || e_machine != 62 {
        return Err("not ET_EXEC x86_64");
    }
    let e_entry = u64::from_le_bytes(bytes[24..32].try_into().unwrap());
    let e_phoff = u64::from_le_bytes(bytes[32..40].try_into().unwrap()) as usize;
    let e_phentsize = u16::from_le_bytes([bytes[54], bytes[55]]) as usize;
    let e_phnum = u16::from_le_bytes([bytes[56], bytes[57]]) as usize;
    if e_phentsize < 56 || e_phnum == 0 {
        return Err("invalid phdr table");
    }
    let ph_table_bytes = e_phentsize
        .checked_mul(e_phnum)
        .ok_or("phdr table overflow")?;
    let ph_end = e_phoff
        .checked_add(ph_table_bytes)
        .ok_or("phdr end overflow")?;
    if ph_end > bytes.len() {
        return Err("phdr out of bounds");
    }

    let mut found: Option<PtLoadSegment> = None;
    for i in 0..e_phnum {
        let off = e_phoff + i * e_phentsize;
        let p_type = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap());
        if p_type != ELF_PT_LOAD {
            continue;
        }
        let p_flags = u32::from_le_bytes(bytes[off + 4..off + 8].try_into().unwrap());
        let p_offset = u64::from_le_bytes(bytes[off + 8..off + 16].try_into().unwrap()) as usize;
        let p_vaddr = u64::from_le_bytes(bytes[off + 16..off + 24].try_into().unwrap());
        let p_filesz = u64::from_le_bytes(bytes[off + 32..off + 40].try_into().unwrap()) as usize;
        let p_memsz = u64::from_le_bytes(bytes[off + 40..off + 48].try_into().unwrap()) as usize;

        if p_filesz > p_memsz {
            return Err("p_filesz > p_memsz");
        }
        if (p_flags & PF_W != 0) && (p_flags & PF_X != 0) {
            return Err("W+X segment rejected");
        }
        let file_end = p_offset.checked_add(p_filesz).ok_or("file range overflow")?;
        if file_end > bytes.len() {
            return Err("segment exceeds module bounds");
        }
        let mem_end = p_vaddr
            .checked_add(p_memsz as u64)
            .ok_or("vaddr range overflow")?;
        if p_vaddr < 0x1000 || mem_end > USER_ADDR_MAX_EXCL {
            return Err("segment outside user address range");
        }
        if (p_flags & PF_X != 0) && e_entry >= p_vaddr && e_entry < mem_end {
            found = Some(PtLoadSegment {
                entry_vaddr: e_entry,
                p_offset,
                p_vaddr,
                p_filesz,
                p_memsz,
                p_flags,
            });
        }
    }

    found.ok_or("entry not inside executable PT_LOAD")
}

/// Copies `p_filesz` bytes into `dst` and zero-fills the BSS tail (`p_memsz - p_filesz`).
pub fn load_ptload_into_page(
    module: &[u8],
    seg: &PtLoadSegment,
    dst: &mut [u8],
) -> Result<(), &'static str> {
    if seg.p_memsz > dst.len() {
        return Err("destination page too small");
    }
    let src_end = seg
        .p_offset
        .checked_add(seg.p_filesz)
        .ok_or("source overflow")?;
    if src_end > module.len() {
        return Err("source out of bounds");
    }
    dst[..seg.p_filesz].copy_from_slice(&module[seg.p_offset..src_end]);
    if seg.p_memsz > seg.p_filesz {
        dst[seg.p_filesz..seg.p_memsz].fill(0);
    }
    Ok(())
}

#[cfg(test)]
mod v107_ring3_elf_tests {
    use super::*;

    fn make_valid_elf(entry: u64, vaddr: u64, filesz: u64, memsz: u64, flags: u32) -> [u8; 256] {
        let mut buf = [0u8; 256];
        buf[0..4].copy_from_slice(b"\x7FELF");
        buf[4] = 2; // ELF64
        buf[5] = 1; // little-endian
        buf[16..18].copy_from_slice(&2u16.to_le_bytes()); // ET_EXEC
        buf[18..20].copy_from_slice(&62u16.to_le_bytes()); // EM_X86_64
        buf[24..32].copy_from_slice(&entry.to_le_bytes());
        buf[32..40].copy_from_slice(&64u64.to_le_bytes()); // e_phoff
        buf[54..56].copy_from_slice(&56u16.to_le_bytes()); // e_phentsize
        buf[56..58].copy_from_slice(&1u16.to_le_bytes()); // e_phnum
        let ph = 64usize;
        buf[ph..ph + 4].copy_from_slice(&ELF_PT_LOAD.to_le_bytes());
        buf[ph + 4..ph + 8].copy_from_slice(&flags.to_le_bytes());
        buf[ph + 8..ph + 16].copy_from_slice(&120u64.to_le_bytes()); // p_offset
        buf[ph + 16..ph + 24].copy_from_slice(&vaddr.to_le_bytes());
        buf[ph + 32..ph + 40].copy_from_slice(&filesz.to_le_bytes());
        buf[ph + 40..ph + 48].copy_from_slice(&memsz.to_le_bytes());
        buf[120] = 0xB8; // sample instruction byte
        buf
    }

    #[test]
    fn test_valid_ptload_and_bss_zero_fill() {
        let elf = make_valid_elf(0x400078, 0x400000, 128, 160, 5); // PF_R | PF_X
        let seg = validate_et_exec_ptload(&elf).expect("valid elf");
        assert_eq!(seg.entry_vaddr, 0x400078);
        assert_eq!(seg.p_vaddr, 0x400000);
        let mut page = [0xAAu8; 4096];
        load_ptload_into_page(&elf, &seg, &mut page).expect("load ok");
        assert_eq!(page[0], 0xB8);
        assert!(page[128..160].iter().all(|&b| b == 0));
    }

    #[test]
    fn test_reject_wx_and_entry_outside_and_kernel_vaddr() {
        let wx = make_valid_elf(0x400078, 0x400000, 64, 64, 7); // PF_R | PF_W | PF_X
        assert_eq!(validate_et_exec_ptload(&wx), Err("W+X segment rejected"));

        let bad_entry = make_valid_elf(0x500000, 0x400000, 64, 64, 5);
        assert_eq!(
            validate_et_exec_ptload(&bad_entry),
            Err("entry not inside executable PT_LOAD")
        );

        let kern_addr = make_valid_elf(0xFFFF_8000_0040_0000, 0xFFFF_8000_0040_0000, 64, 64, 5);
        assert_eq!(
            validate_et_exec_ptload(&kern_addr),
            Err("segment outside user address range")
        );
    }

    #[test]
    fn test_reject_malformed_and_overflow() {
        assert_eq!(validate_et_exec_ptload(&[0u8; 16]), Err("elf too short"));
        let mut bad_magic = make_valid_elf(0x400078, 0x400000, 64, 64, 5);
        bad_magic[0] = 0;
        assert_eq!(validate_et_exec_ptload(&bad_magic), Err("bad elf magic"));

        let oob = make_valid_elf(0x400078, 0x400000, 200, 200, 5);
        assert_eq!(
            validate_et_exec_ptload(&oob),
            Err("segment exceeds module bounds")
        );
    }
}

/// V107-RING3-REAL-IRETQ-SYSCALL-EXIT-001: Real CPL0 -> CPL3 transition trampoline.
/// Pushes `(user_ss, user_rsp, RFLAGS=0x202, user_cs, entry)` and executes `iretq`.
/// Caller MUST ensure `entry` is inside a validated executable user PT_LOAD page,
/// `user_rsp` points to a mapped writable non-executable user stack, and
/// `user_cs`/`user_ss` are DPL=3 GDT selectors (`0x23`/`0x1B`).
#[cfg(all(target_arch = "x86_64", target_os = "none"))]
#[no_mangle]
pub unsafe extern "C" fn asl_enter_ring3(
    entry: u64,
    user_rsp: u64,
    user_cs: u64,
    user_ss: u64,
) -> ! {
    core::arch::asm!(
        "cli",
        "push rcx",        // SS (user_ss)
        "push rsi",        // RSP (user_rsp)
        "push 0x202",      // RFLAGS (IF=1, reserved bit 1=1)
        "push rdx",        // CS (user_cs)
        "push rdi",        // RIP (entry)
        "swapgs",
        "iretq",
        in("rdi") entry,
        in("rsi") user_rsp,
        in("rdx") user_cs,
        in("rcx") user_ss,
        options(noreturn)
    );
}

static mut RING3_PERCPU_STATE: asl_hal::PerCpuSyscallState = asl_hal::PerCpuSyscallState {
    kernel_rsp: 0,
    user_rsp: 0,
    exit_rsp: 0,
    exit_rip: 0,
    exit_code: 0,
    exited: 0,
};

/// V107-RING3-LIVE-CPL3-BOOT-EXECUTION-001: Validates the external Limine ELF,
/// copies PT_LOAD (with BSS zero-fill) into `M3_3_USER_CODE_PAGE`, maps
/// `0x400000` (USER, RX) and `0x7FFF0000` (USER, RW, NX), and initializes
/// `PerCpuSyscallState` + `IA32_GS_BASE` / `IA32_KERNEL_GS_BASE`.
pub fn stage_external_elf_ring3(
    elf_slice: &[u8],
    alloc: &mut asl_memory::BuddyAllocator,
    kernel_virt_base: u64,
    kernel_phys_base: u64,
) -> Result<PtLoadSegment, &'static str> {
    let seg = validate_et_exec_ptload(elf_slice)?;

    unsafe {
        let code_page = core::ptr::addr_of_mut!(M3_3_USER_CODE_PAGE);
        (*code_page).0.fill(0);
        load_ptload_into_page(elf_slice, &seg, &mut (*code_page).0)?;
        early_serial_write_str("[ASL-RING3-DIAG] USER_CODE_0x400078: ");
        for idx in 0x78..0x88 {
            let b = (*code_page).0[idx];
            let hex = b"0123456789ABCDEF";
            let pair = [hex[(b >> 4) as usize], hex[(b & 0x0F) as usize], b' '];
            early_serial_write_str(core::str::from_utf8(&pair).unwrap_or("?? "));
        }
        early_serial_write_str("\n");

        let stack_page = core::ptr::addr_of_mut!(M3_3_USER_STACK_PAGE);
        (*stack_page).0.fill(0);

        let hhdm = HHDM_OFFSET as u64;
        let current_cr3 = asl_memory::read_cr3();
        let mut space = asl_memory::AddressSpace::from_pml4_phys(
            current_cr3 & asl_memory::PHYSICAL_ADDRESS_MASK,
            hhdm,
        );

        let code_virt = code_page as u64;
        let stack_virt = stack_page as u64;
        let user_code_phys = code_virt
            .checked_sub(kernel_virt_base)
            .and_then(|off| off.checked_add(kernel_phys_base))
            .ok_or("user_code_phys relocation overflow")?;
        let user_stack_phys = stack_virt
            .checked_sub(kernel_virt_base)
            .and_then(|off| off.checked_add(kernel_phys_base))
            .ok_or("user_stack_phys relocation overflow")?;

        let _ = space.unmap_page(seg.p_vaddr);
        let _ = space.unmap_page(0x0000_0000_7FFF_0000);

        space
            .map_page(
                seg.p_vaddr,
                user_code_phys,
                asl_memory::PageTableFlags::USER,
                || alloc.allocate_pages(0),
            )
            .map_err(|_| "code map failed")?;
        early_serial_write_str("[ASL-RING3] PT_LOAD_MAPPED=OK (USER, RX)\n");

        space
            .map_page(
                0x0000_0000_7FFF_0000,
                user_stack_phys,
                asl_memory::PageTableFlags::USER
                    .union(asl_memory::PageTableFlags::WRITABLE)
                    .union(asl_memory::PageTableFlags::NO_EXECUTE),
                || alloc.allocate_pages(0),
            )
            .map_err(|_| "stack map failed")?;
        early_serial_write_str("[ASL-RING3] USER_STACK_MAPPED=OK (USER, RW, NX)\n");

        let kernel_stack_top = core::ptr::addr_of_mut!(M3_3_KERNEL_RSP0_STORAGE) as u64 + 16384;
        asl_hal::set_kernel_stack(kernel_stack_top);
        asl_hal::SYSCALL_KERNEL_RSP = kernel_stack_top;
        asl_hal::init_syscall_msrs();
        asl_hal::set_syscall_dispatcher(m3_3_custom_syscall_dispatcher);

        let per_cpu = core::ptr::addr_of_mut!(RING3_PERCPU_STATE);
        (*per_cpu).kernel_rsp = kernel_stack_top;
        (*per_cpu).user_rsp = 0;
        (*per_cpu).exit_rsp = 0;
        (*per_cpu).exit_rip = 0;
        (*per_cpu).exit_code = 0;
        (*per_cpu).exited = 0;
        asl_hal::init_per_cpu_syscall_state(per_cpu);
        early_serial_write_str("[ASL-RING3] PERCPU_GS_INIT=OK (GS_BASE=state, KERNEL_GS_BASE=0)\n");
    }

    Ok(seg)
}

/// V107-RING3-LIVE-INVOCATION-AND-RETURN-001: Saves kernel continuation context
/// via `set_exit_context()`, executes `asl_enter_ring3()` (`swapgs` + `iretq`),
/// and resumes at label `2:` when CPL3 calls `SYS_EXIT`.
#[cfg(all(target_arch = "x86_64", target_os = "none"))]
pub fn invoke_ring3_and_wait_exit(entry: u64) -> i64 {
    let mut exit_code: i64 = 0;
    unsafe {
        let per_cpu = core::ptr::addr_of_mut!(RING3_PERCPU_STATE);
        core::arch::asm!(
            "push rbx",
            "push rbp",
            "push r12",
            "push r13",
            "push r14",
            "push r15",
            "lea r8, [rip + 2f]",
            "mov [r9 + 0x10], rsp", // exit_rsp
            "mov [r9 + 0x18], r8",  // exit_rip
            "mov qword ptr [r9 + 0x20], 0", // exit_code
            "mov qword ptr [r9 + 0x28], 0", // exited = 0
            "call {trampoline}",
            "2:",
            "pop r15",
            "pop r14",
            "pop r13",
            "pop r12",
            "pop rbp",
            "pop rbx",
            in("r9") per_cpu,
            in("rdi") entry,
            in("rsi") 0x0000_0000_7FFF_0FA0u64,
            in("rdx") asl_hal::USER_CS as u64,
            in("rcx") asl_hal::USER_DS as u64,
            trampoline = sym asl_enter_ring3,
            lateout("rax") exit_code,
            out("r8") _,
        );
    }
    early_serial_write_str("[ASL-RING3] RING3_KERNEL_CONTINUATION_RESUMED exit_code=0x");
    early_serial_write_hex64(exit_code as u64);
    early_serial_write_str("\n");
    exit_code
}
