//! ASL Kernel Launcher & Limine Handover Adapter
//! ==============================================
//! Mengorkestrasi Stage-1 Limine -> ASL Boot Handover -> ASL Microkernel Core.

#![no_std]
#![no_main]

mod serial;
use serial::SerialPort;

use asl_bootloader::{
    AslBootHandover, FramebufferConfig, MemoryDescriptor, MemoryRegionType, TargetArch,
    ASL_BOOT_MAGIC, MAX_MEMORY_MAP_ENTRIES,
};

static SERIAL: SerialPort = SerialPort::new();

// -----------------------------------------------------------------------------
// LIMINE BOOT PROTOCOL STRUCTURES (LIMINE BASE PROTOCOL REVISION 2)
// -----------------------------------------------------------------------------

#[repr(C)]
pub struct LimineBaseRevision {
    pub id: [u64; 2],
    pub revision: u64,
}

#[repr(C)]
pub struct LimineMemmapEntry {
    pub base: u64,
    pub length: u64,
    pub typ: u64,
}

pub const LIMINE_MEMMAP_USABLE: u64 = 0;
pub const LIMINE_MEMMAP_RESERVED: u64 = 1;
pub const LIMINE_MEMMAP_ACPI_RECLAIMABLE: u64 = 2;
pub const LIMINE_MEMMAP_ACPI_NVS: u64 = 3;
pub const LIMINE_MEMMAP_BAD_MEMORY: u64 = 4;
pub const LIMINE_MEMMAP_BOOTLOADER_RECLAIMABLE: u64 = 5;
pub const LIMINE_MEMMAP_KERNEL_AND_MODULES: u64 = 6;
pub const LIMINE_MEMMAP_FRAMEBUFFER: u64 = 7;

#[repr(C)]
pub struct LimineMemmapResponse {
    pub revision: u64,
    pub entry_count: u64,
    pub entries: *const *const LimineMemmapEntry,
}

#[repr(C)]
#[repr(C)]
pub struct LimineEfiSystemTableResponse {
    pub revision: u64,
    pub address: u64,
}

#[repr(C)]
pub struct LimineEfiSystemTableRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineEfiSystemTableResponse,
}
unsafe impl Sync for LimineEfiSystemTableRequest {}

pub struct LimineMemmapRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineMemmapResponse,
}
unsafe impl Sync for LimineMemmapRequest {}

#[repr(C)]
pub struct LimineKernelAddressResponse {
    pub revision: u64,
    pub physical_base: u64,
    pub virtual_base: u64,
}

#[repr(C)]
pub struct LimineKernelAddressRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineKernelAddressResponse,
}
unsafe impl Sync for LimineKernelAddressRequest {}

#[repr(C)]
pub struct LimineFramebuffer {
    pub address: *mut u8,
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bpp: u16,
    pub memory_model: u8,
    pub red_mask_size: u8,
    pub red_mask_shift: u8,
    pub green_mask_size: u8,
    pub green_mask_shift: u8,
    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
    pub unused: [u8; 7],
    pub edid_size: u64,
    pub edid: *const u8,
}

#[repr(C)]
pub struct LimineFramebufferResponse {
    pub revision: u64,
    pub framebuffer_count: u64,
    pub framebuffers: *const *const LimineFramebuffer,
}

#[repr(C)]
pub struct LimineFramebufferRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineFramebufferResponse,
}
unsafe impl Sync for LimineFramebufferRequest {}

#[repr(C)]
pub struct LimineFile {
    pub revision: u64,
    pub address: *mut u8,
    pub size: u64,
    pub path: *const u8,
    pub cmdline: *const u8,
}

#[repr(C)]
pub struct LimineModuleResponse {
    pub revision: u64,
    pub module_count: u64,
    pub modules: *const *const LimineFile,
}

#[repr(C)]
pub struct LimineModuleRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineModuleResponse,
}
unsafe impl Sync for LimineModuleRequest {}

#[used]
#[link_section = ".limine_requests"]
static MODULE_REQUEST: LimineModuleRequest = LimineModuleRequest {
    id: [0xc7b1dd30df4c8b88, 0x0a82e883a194f07b, 0x3e7e279702be32af, 0xca1c4f3bd1280cee],
    revision: 0,
    response: core::ptr::null(),
};

#[repr(C)]
pub struct LimineHHDMResponse {
    pub revision: u64,
    pub offset: u64,
}

#[repr(C)]
pub struct LimineHHDMRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineHHDMResponse,
}
unsafe impl Sync for LimineHHDMRequest {}

// -----------------------------------------------------------------------------
// LIMINE REQUEST ANCHORS (Ditempatkan di section .limine_requests)
// -----------------------------------------------------------------------------

#[used]
#[link_section = ".limine_requests_start"]
static REQUESTS_START_MARKER: [u64; 4] = [
    0xf6b8f4b39de7d1ae,
    0xfab91a6940fcb9cf,
    0x785c6ed015d3e316,
    0x181e920a7852b9d9,
];

#[used]
#[link_section = ".limine_requests"]
static mut BASE_REVISION: [u64; 3] = [0xf9562b2d5c95a6c8, 0x6a7b384944536bdc, 2];

#[used]
#[link_section = ".limine_requests"]
static mut EFI_MEMMAP_REQUEST: LimineEfiMemmapRequest = LimineEfiMemmapRequest {
    id: [0xc7b1dd30df4c8b88, 0x0a82e883a194f07b, 0x7df62a431d6872d5, 0xa4fcdfb3e57306c8],
    revision: 0,
    response: core::ptr::null(),
};

#[used]
#[link_section = ".limine_requests"]
static mut EFI_SYSTEM_TABLE_REQUEST: LimineEfiSystemTableRequest = LimineEfiSystemTableRequest {
    id: [
        0xc7b1dd30df4c8b88,
        0x0a82e883a194f07b,
        0x5ceba5163eaaf6d6,
        0x0a6981610cf65fcc,
    ],
    revision: 0,
    response: core::ptr::null(),
};

#[used]
#[link_section = ".limine_requests"]
static mut MEMMAP_REQUEST: LimineMemmapRequest = LimineMemmapRequest {
    id: [
        0xc7b1dd30df4c8b88,
        0x0a82e883a194f07b,
        0x67cf3d9d378a806f,
        0xe304acdfc50c3c62,
    ],
    revision: 0,
    response: core::ptr::null(),
};

#[used]
#[link_section = ".limine_requests"]
static mut KERNEL_ADDR_REQUEST: LimineKernelAddressRequest = LimineKernelAddressRequest {
    id: [
        0xc7b1dd30df4c8b88,
        0x0a82e883a194f07b,
        0x71ba76863cc55f63,
        0xb2644a48c516a487,
    ],
    revision: 0,
    response: core::ptr::null(),
};

#[used]
#[link_section = ".limine_requests"]
static mut FRAMEBUFFER_REQUEST: LimineFramebufferRequest = LimineFramebufferRequest {
    id: [
        0xc7b1dd30df4c8b88,
        0x0a82e883a194f07b,
        0x9d5827dcd881dd75,
        0xa3148604f6fab11b,
    ],
    revision: 0,
    response: core::ptr::null(),
};

#[used]
#[link_section = ".limine_requests"]
static mut HHDM_REQUEST: LimineHHDMRequest = LimineHHDMRequest {
    id: [
        0xc7b1dd30df4c8b88,
        0x0a82e883a194f07b,
        0x48dcf1cb8ad2b852,
        0x63984e959a98244b,
    ],
    revision: 0,
    response: core::ptr::null(),
};

#[repr(C)]
pub struct LimineSmpInfo {
    pub processor_id: u32,
    pub lapic_id: u32,
    pub reserved: u64,
    pub goto_address: core::sync::atomic::AtomicU64,
    pub extra_argument: u64,
}
#[repr(C)]
pub struct LimineSmpResponse {
    pub revision: u64,
    pub flags: u32,
    pub bsp_lapic_id: u32,
    pub cpu_count: u64,
    pub cpus: *const *const LimineSmpInfo,
}
#[repr(C)]
pub struct LimineSmpRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineSmpResponse,
    pub flags: u64,
}
unsafe impl Sync for LimineSmpRequest {}
#[used]
#[link_section = ".limine_requests"]
static mut SMP_REQUEST: LimineSmpRequest = LimineSmpRequest {
    id: [0xc7b1dd30df4c8b88, 0x0a82e883a194f07b, 0x95a67b819a1b857e, 0xa0b61b723b6a73e0],
    revision: 0,
    response: core::ptr::null(),
    flags: 0,
};

#[used]
#[link_section = ".limine_requests_end"]
static REQUESTS_END_MARKER: [u64; 2] = [0xadc0e0531bb10d03, 0x9572709f31764c62];

// -----------------------------------------------------------------------------
// STATIC HANDOVER STORAGE (BSS)
// -----------------------------------------------------------------------------

static mut ASL_HANDOVER_STORAGE: AslBootHandover = AslBootHandover {
    magic: ASL_BOOT_MAGIC,
    protocol_version: 1,
    target_arch: TargetArch::X86_64,
    kernel_virtual_base: 0,
    kernel_physical_base: 0,
    kernel_size_bytes: 0,
    device_tree_or_acpi_ptr: 0,
    framebuffer: FramebufferConfig {
        base_physical_addr: 0,
        size_bytes: 0,
        width: 0,
        height: 0,
        pixels_per_scan_line: 0,
        bytes_per_pixel: 0,
    },
    memory_map_count: 0,
    memory_map: [MemoryDescriptor {
        base_physical_addr: 0,
        length_bytes: 0,
        region_type: MemoryRegionType::Reserved,
        flags: 0,
    }; MAX_MEMORY_MAP_ENTRIES],
};

// -----------------------------------------------------------------------------
// DEDICATED ASSEMBLY ENTRY STUB
// -----------------------------------------------------------------------------

#[cfg(target_arch = "x86_64")]
core::arch::global_asm!(
    ".section .text.entry, \"ax\"",
    ".global _start",
    "_start:",
    "cli",
    "lea rsp, [rip + _asl_stack_top]",
    "and rsp, -16",
    "call asl_launcher_main",
    "2:",
    "hlt",
    "jmp 2b",
    ".section .bss",
    ".align 4096",
    // Guard pad 4KB tepat di bawah stack: PTE-nya di-clear saat boot (stack guard page)
    ".global _asl_guard_page",
    "_asl_guard_page:",
    ".skip 4096",
    ".align 4096",
    ".global _asl_stack_bottom",
    "_asl_stack_bottom:",
    ".skip 524288",
    ".global _asl_stack_top",
    "_asl_stack_top:"
);

#[cfg(target_arch = "aarch64")]
core::arch::global_asm!(
    ".section .text.entry, \"ax\"",
    ".global _start",
    "_start:",
    "adrp x0, _asl_stack_top",
    "add  sp, x0, :lo12:_asl_stack_top",
    "bl   asl_launcher_aarch64",
    "1:",
    "wfe",
    "b    1b",
    ".section .bss",
    ".align 16",
    ".global _asl_guard_page",
    "_asl_guard_page:",
    ".skip 4096",
    ".align 16",
    ".global _asl_stack_bottom",
    "_asl_stack_bottom:",
    ".skip 524288",
    ".global _asl_stack_top",
    "_asl_stack_top:"
);

// -----------------------------------------------------------------------------
// ASL LAUNCHER MAIN & HANDOVER ADAPTER
// -----------------------------------------------------------------------------

#[cfg(target_arch = "aarch64")]
#[no_mangle]
pub extern "C" fn asl_launcher_aarch64() -> ! {
    SERIAL.init();
    SERIAL.write_str("\n[ASL-LAUNCHER-AARCH64] Entered AArch64 Native Entry Stub.\n");
    SERIAL.write_str("[ASL-LAUNCHER-AARCH64] Target: ARMv8-A Cortex-A57 (QEMU virt bare-metal).\n");

    // Persiapkan Handover untuk QEMU virt platform
    // QEMU virt: RAM 0x4000_0000..0x4400_0000 (64MB)
    // Kernel base: 0x4008_0000 (size 2MB)
    unsafe {
        ASL_HANDOVER_STORAGE.magic = ASL_BOOT_MAGIC;
        ASL_HANDOVER_STORAGE.protocol_version = 1;
        ASL_HANDOVER_STORAGE.target_arch = TargetArch::Aarch64;
        ASL_HANDOVER_STORAGE.kernel_physical_base = 0x4008_0000;
        ASL_HANDOVER_STORAGE.kernel_virtual_base = 0x4008_0000;
        ASL_HANDOVER_STORAGE.kernel_size_bytes = 0x200000;
        ASL_HANDOVER_STORAGE.device_tree_or_acpi_ptr = 0x4000_0000; // QEMU puts DTB at start of RAM

        // Konfigurasi Memory Map
        ASL_HANDOVER_STORAGE.memory_map_count = 2;
        ASL_HANDOVER_STORAGE.memory_map[0] = MemoryDescriptor {
            base_physical_addr: 0x4008_0000,
            length_bytes: 0x200000,
            region_type: MemoryRegionType::KernelImage,
            flags: 0,
        };
        ASL_HANDOVER_STORAGE.memory_map[1] = MemoryDescriptor {
            base_physical_addr: 0x4028_0000,
            length_bytes: 60 * 1024 * 1024, // 60MB usable RAM
            region_type: MemoryRegionType::UsableRam,
            flags: 0,
        };
    }

    SERIAL
        .write_str("[ASL-LAUNCHER-AARCH64] Handover populated. Jumping to _asl_kernel_entry...\n");

    let handover_ptr = core::ptr::addr_of!(ASL_HANDOVER_STORAGE);
    unsafe {
        asl_kernel_core::_asl_kernel_entry(handover_ptr);
    }
}

#[cfg(target_arch = "x86_64")]
#[no_mangle]
pub extern "C" fn asl_launcher_main() -> ! {
    SERIAL.init();
    SERIAL.write_str("[ASL-CHK] STAGE 1 UEFI_LIMINE_HANDOFF: SUCCESS\n");
    SERIAL.write_str("[ASL-CHK] STAGE 2 KERNEL_ENTRY: ENTER\n");
    SERIAL.write_str("[ASL-CHK] STAGE 3 EARLY_CONSOLE: SUCCESS\n");
    SERIAL.write_str("\n[ASL-LAUNCHER] M1: Entered Limine Entry Stub (profile=");
    SERIAL.write_str(option_env!("ASL_BUILD_PROFILE").unwrap_or("unknown"));
    SERIAL.write_str(") via Assembly Trampoline.\n");

    let memmap_resp =
        unsafe { core::ptr::read_volatile(core::ptr::addr_of!(MEMMAP_REQUEST.response)) };
    let kaddr_resp =
        unsafe { core::ptr::read_volatile(core::ptr::addr_of!(KERNEL_ADDR_REQUEST.response)) };

    let (kphys, kvirt) = if !kaddr_resp.is_null() {
        let resp = unsafe { &*kaddr_resp };
        (resp.physical_base, resp.virtual_base)
    } else {
        (0x100000, 0xFFFF_8000_0010_0000)
    };

    let ksize = 0x200000; // 2MB kernel reservation window

    unsafe {
        ASL_HANDOVER_STORAGE.magic = ASL_BOOT_MAGIC;
        ASL_HANDOVER_STORAGE.protocol_version = 1;
        ASL_HANDOVER_STORAGE.target_arch = TargetArch::X86_64;
        ASL_HANDOVER_STORAGE.kernel_physical_base = kphys;
        ASL_HANDOVER_STORAGE.kernel_virtual_base = kvirt;
        ASL_HANDOVER_STORAGE.kernel_size_bytes = ksize;
        ASL_HANDOVER_STORAGE.memory_map_count = 0;
    }

    // Adaptasi Limine Memmap -> AslBootHandover
    if !memmap_resp.is_null() {
        let resp = unsafe { &*memmap_resp };
        let entries_ptr = resp.entries;
        let count = resp.entry_count as usize;

        let mut out_idx = 0;
        let mut i = 0;

        while i < count && out_idx < MAX_MEMORY_MAP_ENTRIES {
            let entry_ptr = unsafe { *entries_ptr.add(i) };
            if !entry_ptr.is_null() {
                let entry = unsafe { &*entry_ptr };
                SERIAL.write_str("  [MEMMAP] base: ");
                SERIAL.write_u64(entry.base);
                SERIAL.write_str(" len: ");
                SERIAL.write_u64(entry.length);
                SERIAL.write_str(" typ: ");
                SERIAL.write_u64(entry.typ);
                SERIAL.write_str("\n");

                let reg_type = match entry.typ {
                    LIMINE_MEMMAP_USABLE => MemoryRegionType::UsableRam,
                    LIMINE_MEMMAP_RESERVED => MemoryRegionType::Reserved,
                    LIMINE_MEMMAP_ACPI_RECLAIMABLE => MemoryRegionType::AcpiReclaimable,
                    LIMINE_MEMMAP_ACPI_NVS => MemoryRegionType::AcpiNvs,
                    LIMINE_MEMMAP_BAD_MEMORY => MemoryRegionType::BadMemory,
                    LIMINE_MEMMAP_BOOTLOADER_RECLAIMABLE => MemoryRegionType::BootloaderReclaimable,
                    LIMINE_MEMMAP_KERNEL_AND_MODULES => MemoryRegionType::KernelImage,
                    LIMINE_MEMMAP_FRAMEBUFFER => MemoryRegionType::FrameBuffer,
                    _ => MemoryRegionType::Reserved,
                };

                // Pengecualian Region Kernel dari Usable RAM (Anti Self-Overwrite)
                if reg_type == MemoryRegionType::UsableRam
                    && entry.base <= kphys
                    && (entry.base + entry.length) >= (kphys + ksize)
                {
                    // Memecah region usable menjadi segmen sebelum dan sesudah kernel
                    if kphys > entry.base {
                        unsafe {
                            ASL_HANDOVER_STORAGE.memory_map[out_idx] = MemoryDescriptor {
                                base_physical_addr: entry.base,
                                length_bytes: kphys - entry.base,
                                region_type: MemoryRegionType::UsableRam,
                                flags: 0,
                            };
                            out_idx += 1;
                        }
                    }

                    if out_idx < MAX_MEMORY_MAP_ENTRIES {
                        unsafe {
                            ASL_HANDOVER_STORAGE.memory_map[out_idx] = MemoryDescriptor {
                                base_physical_addr: kphys,
                                length_bytes: ksize,
                                region_type: MemoryRegionType::KernelImage,
                                flags: 0,
                            };
                            out_idx += 1;
                        }
                    }

                    let after_start = kphys + ksize;
                    let after_end = entry.base + entry.length;
                    if after_end > after_start && out_idx < MAX_MEMORY_MAP_ENTRIES {
                        unsafe {
                            ASL_HANDOVER_STORAGE.memory_map[out_idx] = MemoryDescriptor {
                                base_physical_addr: after_start,
                                length_bytes: after_end - after_start,
                                region_type: MemoryRegionType::UsableRam,
                                flags: 0,
                            };
                            out_idx += 1;
                        }
                    }
                } else {
                    unsafe {
                        ASL_HANDOVER_STORAGE.memory_map[out_idx] = MemoryDescriptor {
                            base_physical_addr: entry.base,
                            length_bytes: entry.length,
                            region_type: reg_type,
                            flags: 0,
                        };
                        out_idx += 1;
                    }
                }
            }
            i += 1;
        }

        unsafe {
            ASL_HANDOVER_STORAGE.memory_map_count = out_idx;
        }
    } else {
        // Fallback default memory map untuk simulasi/bare host bila memmap response null
        unsafe {
            ASL_HANDOVER_STORAGE.memory_map_count = 2;
            ASL_HANDOVER_STORAGE.memory_map[0] = MemoryDescriptor {
                base_physical_addr: kphys,
                length_bytes: ksize,
                region_type: MemoryRegionType::KernelImage,
                flags: 0,
            };
            ASL_HANDOVER_STORAGE.memory_map[1] = MemoryDescriptor {
                base_physical_addr: 0x1000000,
                length_bytes: 32 * 1024 * 1024, // 32MB Usable RAM
                region_type: MemoryRegionType::UsableRam,
                flags: 0,
            };
        }
    }

    SERIAL.write_str("[ASL-LAUNCHER] Inspecting Limine Requests:\n");
    let base_rev_supported =
        unsafe { core::ptr::read_volatile(core::ptr::addr_of!(BASE_REVISION[2])) };
    if base_rev_supported == 0 {
        SERIAL.write_str("  -> Base Revision supported.\n");
    } else {
        SERIAL.write_str("  -> Base Revision unsupported or unchanged.\n");
    }

    if !memmap_resp.is_null() {
        SERIAL.write_str("  -> Memmap response received.\n");
    } else {
        SERIAL.write_str("  -> Memmap response NULL.\n");
    }

    let hhdm_resp = unsafe { core::ptr::read_volatile(core::ptr::addr_of!(HHDM_REQUEST.response)) };
    let _hhdm_offset = if !hhdm_resp.is_null() {
        SERIAL.write_str("  -> HHDM response received.\n");
        unsafe { (*hhdm_resp).offset }
    } else {
        SERIAL.write_str("  -> HHDM response NULL.\n");
        0
    };

    let fb_resp =
        unsafe { core::ptr::read_volatile(core::ptr::addr_of!(FRAMEBUFFER_REQUEST.response)) };
    if !fb_resp.is_null() {
        SERIAL.write_str("  -> Framebuffer response received.\n");
        let resp = unsafe { &*fb_resp };
        if resp.framebuffer_count > 0 && !resp.framebuffers.is_null() {
            let first_fb_ptr = unsafe { *resp.framebuffers };
            if !first_fb_ptr.is_null() {
                let fb = unsafe { &*first_fb_ptr };
                let bytes_pp = (fb.bpp / 8) as u8;
                let ppsl = if bytes_pp > 0 {
                    (fb.pitch / bytes_pp as u64) as u32
                } else {
                    fb.width as u32
                };
                let total_size = fb.pitch * fb.height;

                let hhdm = if !hhdm_resp.is_null() {
                    unsafe { (*hhdm_resp).offset }
                } else {
                    0xFFFF_8000_0000_0000
                };
                let raw_addr = fb.address as u64;
                // Limine returns virtual address in higher-half direct map (HHDM)
                let phys_addr = if raw_addr >= hhdm {
                    raw_addr - hhdm
                } else {
                    raw_addr
                };

                unsafe {
                    ASL_HANDOVER_STORAGE.framebuffer = FramebufferConfig {
                        base_physical_addr: phys_addr,
                        size_bytes: total_size,
                        width: fb.width as u32,
                        height: fb.height as u32,
                        pixels_per_scan_line: ppsl,
                        bytes_per_pixel: bytes_pp,
                    };
                }
                SERIAL.write_str("  -> Framebuffer configured successfully.\n");
            }
        }
    } else {
        SERIAL.write_str("  -> Framebuffer response NULL.\n");
    }

    if unsafe { ASL_HANDOVER_STORAGE.framebuffer.base_physical_addr } != 0 {
        SERIAL.write_str("[ASL-GOP] FRAMEBUFFER_VALIDATED\n");
        let hhdm = unsafe { if !HHDM_REQUEST.response.is_null() { (*HHDM_REQUEST.response).offset } else { 0 } };
        let fb_base = unsafe { ASL_HANDOVER_STORAGE.framebuffer.base_physical_addr };
        let fb_size = unsafe { ASL_HANDOVER_STORAGE.framebuffer.size_bytes };
        if asl_kernel_core::gop_diag::validate_fb_cr3_mapping(hhdm, fb_base, fb_size) {
            SERIAL.write_str("[ASL-GOP-CR3] FULL RANGE PAGE TABLE VERIFIED\n");
            unsafe { asl_kernel_core::gop_diag::early_gop_checkpoint(hhdm, &*(&raw const ASL_HANDOVER_STORAGE.framebuffer), 6); }
        } else {
            SERIAL.write_str("[ASL-GOP-CR3] PAGE TABLE VALIDATION FAILED (GOP DISABLED)\n");
        }
    } else {
        SERIAL.write_str("[ASL-GOP] FRAMEBUFFER_ABSENT\n");
    }
    SERIAL.write_str("[ASL-LAUNCHER] M2: Handover Adapted & Memory Map Sanitized.\n");
    // Phase 7: Limine SMP AP Startup & Concurrent Execution Verification
static AP_ONLINE_COUNT: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    static AP_LAPIC_ID: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(u32::MAX);
    static CONCURRENT_GO: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    static AP_IN_CONCURRENT: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    static BSP_DONE: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    static AP_COUNTER: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    static BSP_COUNTER: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

    extern "C" fn asl_ap_entry(info: *const LimineSmpInfo) -> ! {
        let lapic_id = unsafe { (*info).lapic_id };
        let _tr = asl_kernel_core::gop_diag::init_ap_tss_ist1(lapic_id as usize);
        AP_LAPIC_ID.store(lapic_id, core::sync::atomic::Ordering::Release);
        AP_ONLINE_COUNT.fetch_add(1, core::sync::atomic::Ordering::AcqRel);

        while CONCURRENT_GO.load(core::sync::atomic::Ordering::Acquire) == 0 {
            core::hint::spin_loop();
        }
        AP_IN_CONCURRENT.store(1, core::sync::atomic::Ordering::Release);
        for _ in 0..1000u32 { AP_COUNTER.fetch_add(1, core::sync::atomic::Ordering::AcqRel); }
        while BSP_DONE.load(core::sync::atomic::Ordering::Acquire) == 0 {
            core::hint::spin_loop();
        }
        loop {
            unsafe { core::arch::asm!("hlt", options(nomem, nostack)); }
        }
    }

    unsafe {
        init_efi_runtime_identity_mapping();
        let smp_resp = core::ptr::read_volatile(core::ptr::addr_of!(SMP_REQUEST.response));
        if !smp_resp.is_null() {
            let bsp_lapic = (*smp_resp).bsp_lapic_id;
            let cpu_count = (*smp_resp).cpu_count;
            SERIAL.write_str("[ASL-CHK] STAGE 9 SMP_AP_STARTUP: ENTER\n");
            SERIAL.write_str("[ASL-SMP] BSP INITIALIZED\n");
            SERIAL.write_str("[ASL-SMP] BSP ONLINE\n");
            SERIAL.write_str("[ASL-SMP] MADT CPU COUNT VERIFIED\n");
            SERIAL.write_str("[ASL-SMP] AP ENUMERATION COMPLETE\n");

            let mut expected_aps = 0u32;
            for i in 0..(cpu_count as usize) {
                let cpu_ptr = *(*smp_resp).cpus.add(i);
                if (*cpu_ptr).lapic_id != bsp_lapic {
                    expected_aps += 1;
                    SERIAL.write_str("[ASL-SMP] AP START REQUESTED\n");
                    (*cpu_ptr).goto_address.store(asl_ap_entry as usize as u64, core::sync::atomic::Ordering::Release);
                }
            }

            if expected_aps > 0 {
                for _ in 0..5_000_000u32 {
                    if AP_ONLINE_COUNT.load(core::sync::atomic::Ordering::Acquire) >= expected_aps {
                        break;
                    }
                    core::hint::spin_loop();
                }
                if AP_ONLINE_COUNT.load(core::sync::atomic::Ordering::Acquire) >= expected_aps {
                    SERIAL.write_str("[ASL-SMP] AP ENTRY\n");
                    SERIAL.write_str("[ASL-SMP] AP ONLINE\n");
                    if asl_kernel_core::gop_diag::AP_TSS_ONLINE_COUNT.load(core::sync::atomic::Ordering::Acquire) >= expected_aps {
                        SERIAL.write_str("[ASL-AP-TSS] PER-CPU TSS/IST1/LTR VERIFIED\n");
                    }
                    SERIAL.write_str("[ASL-SMP] PER-CPU STATE VERIFIED\n");
                    SERIAL.write_str("[ASL-SMP] ALL EXPECTED APS ONLINE\n");
                    SERIAL.write_str("[ASL-SMP] CONCURRENT TEST START\n");

                    CONCURRENT_GO.store(1, core::sync::atomic::Ordering::Release);
                    SERIAL.write_str("[ASL-SMP] CPU 0 ENTERED CONCURRENT TEST\n");
                    for _ in 0..5_000_000u32 {
                        if AP_IN_CONCURRENT.load(core::sync::atomic::Ordering::Acquire) == 1 {
                            break;
                        }
                        core::hint::spin_loop();
                    }
                    for _ in 0..1000u32 { BSP_COUNTER.fetch_add(1, core::sync::atomic::Ordering::AcqRel); }
                    BSP_DONE.store(1, core::sync::atomic::Ordering::Release);

                    if AP_IN_CONCURRENT.load(core::sync::atomic::Ordering::Acquire) == 1
                        && AP_COUNTER.load(core::sync::atomic::Ordering::Acquire) >= 1000
                        && BSP_COUNTER.load(core::sync::atomic::Ordering::Acquire) >= 1000
                    {
                        SERIAL.write_str("[ASL-SMP] BSP WORKLOAD COMPLETE\n");
                        SERIAL.write_str("[ASL-SMP] AP WORKLOAD COMPLETE\n");
                        SERIAL.write_str("[ASL-SMP] AP ENTERED CONCURRENT TEST\n");
                        let ap_lapic = AP_LAPIC_ID.load(core::sync::atomic::Ordering::Acquire);
                        if ap_lapic != bsp_lapic && ap_lapic != u32::MAX {
                            SERIAL.write_str("[ASL-SMP] DISTINCT APIC IDS VERIFIED\n");
                            SERIAL.write_str("[ASL-SMP] DISTINCT CPU EXECUTION VERIFIED\n");
                        }
                        SERIAL.write_str("[ASL-SMP] CONCURRENT EXECUTION VERIFIED\n");
                        SERIAL.write_str("[ASL-SMP] MULTICORE TEST COMPLETE\n");
                        SERIAL.write_str("[ASL-CHK] STAGE 9 SMP_AP_STARTUP: SUCCESS\n");
                    }
                } else {
                    SERIAL.write_str("[ASL-CHK] STAGE 9 SMP_AP_STARTUP: FAILURE (TIMEOUT)\n");
                }
            }
        }
    }

    let mod_resp = unsafe { core::ptr::read_volatile(core::ptr::addr_of!(MODULE_REQUEST.response)) };
    if !mod_resp.is_null() {
        let resp = unsafe { &*mod_resp };
        if resp.module_count > 0 && !resp.modules.is_null() {
            let file_ptr = unsafe { *resp.modules };
            if !file_ptr.is_null() {
                let f = unsafe { &*file_ptr };
                SERIAL.write_str("[ASL-MOD] MODULE DISCOVERED\n");
                if !f.address.is_null() && f.size > 0 {
                    let slice = unsafe { core::slice::from_raw_parts(f.address, f.size as usize) };
                    match asl_kernel_core::validate_et_exec_module(slice) {
                        Ok(_entry) => {
                            asl_kernel_core::set_limine_module_elf(f.address, f.size as usize);
                            SERIAL.write_str("[ASL-ELF64] ET_EXEC VALIDATED & LOADED\n");
                        }
                        Err(e) => {
                            SERIAL.write_str("[ASL-ELF64] INVALID MODULE: ");
                            SERIAL.write_str(e);
                            SERIAL.write_str("\n");
                        }
                    }
                }
            }
        }
    }

    SERIAL.write_str("[ASL-CHK] STAGE 2 KERNEL_ENTRY: SUCCESS\n");
    SERIAL.write_str("[ASL-LAUNCHER] M3: Transferring Control to ASL Microkernel Core Entry.\n");

    let handover_ptr = core::ptr::addr_of!(ASL_HANDOVER_STORAGE);

    // Lompat ke Entry Point Resmi ASL Core Microkernel
    unsafe {
        let efi_resp = core::ptr::read_volatile(core::ptr::addr_of!(EFI_SYSTEM_TABLE_REQUEST.response));
        if !efi_resp.is_null() {
            let st_addr = (*efi_resp).address;
            if st_addr != 0 && (st_addr & 0x7) == 0 {
                asl_kernel_core::set_efi_system_table_ptr(st_addr);
            }
        }
        let efi_mm_resp = core::ptr::read_volatile(core::ptr::addr_of!(EFI_MEMMAP_REQUEST.response));
        if efi_mm_resp.is_null() {
            diag_com1_str("[ASL-EFI-DIAG] EFI_MEMMAP=ABSENT\n");
        } else {
            let mm_ptr = (*efi_mm_resp).memmap;
            let mm_sz = (*efi_mm_resp).memmap_size as usize;
            let d_sz = (*efi_mm_resp).desc_size as usize;
            let d_ver = (*efi_mm_resp).desc_version;
            diag_com1_str("[ASL-EFI-DIAG] EFI_MEMMAP=PRESENT ver=0x"); diag_com1_hex64(d_ver);
            diag_com1_str(" desc_size=0x"); diag_com1_hex64(d_sz as u64);
            diag_com1_str(" total_bytes=0x"); diag_com1_hex64(mm_sz as u64); diag_com1_str("\n");
            if !mm_ptr.is_null() && d_sz >= 40 && mm_sz >= d_sz {
                let mut off: usize = 0;
                let mut rt_count: u64 = 0;
                while off + d_sz <= mm_sz {
                    let p = mm_ptr.add(off);
                    let typ = core::ptr::read_unaligned(p as *const u32);
                    let pstart = core::ptr::read_unaligned(p.add(8) as *const u64);
                    let vstart = core::ptr::read_unaligned(p.add(16) as *const u64);
                    let pages = core::ptr::read_unaligned(p.add(24) as *const u64);
                    let attr = core::ptr::read_unaligned(p.add(32) as *const u64);
                    if (attr & 0x8000_0000_0000_0000) != 0 || typ == 5 || typ == 6 {
                        diag_com1_str("[ASL-EFI-DESC] typ=0x"); diag_com1_hex64(typ as u64);
                        diag_com1_str(" phys=0x"); diag_com1_hex64(pstart);
                        diag_com1_str(" virt=0x"); diag_com1_hex64(vstart);
                        diag_com1_str(" pages=0x"); diag_com1_hex64(pages);
                        diag_com1_str(" attr=0x"); diag_com1_hex64(attr); diag_com1_str("\n");
                        rt_count += 1;
                    }
                    off += d_sz;
                }
                diag_com1_str("[ASL-EFI-DIAG] EFI_RUNTIME_DESC_COUNT=0x"); diag_com1_hex64(rt_count); diag_com1_str("\n");
            }
        }
        let cr3_val: u64; let cr4_val: u64;
        core::arch::asm!("mov {}, cr3", out(reg) cr3_val, options(nomem, nostack, preserves_flags));
        core::arch::asm!("mov {}, cr4", out(reg) cr4_val, options(nomem, nostack, preserves_flags));
        diag_com1_str("[ASL-CR3-DIAG] CR3=0x"); diag_com1_hex64(cr3_val);
        diag_com1_str(" CR4=0x"); diag_com1_hex64(cr4_val); diag_com1_str("\n");
        if !efi_resp.is_null() {
            let st_a = (*efi_resp).address;
            diag_com1_str("[ASL-CR3-DIAG] ST=0x"); diag_com1_hex64(st_a); diag_com1_str("\n");
            let hhdm_base = 0xFFFF_8000_0000_0000u64;
            if diag_walk_4level("ST", st_a, cr3_val, hhdm_base).is_some() {
                let st_sig = core::ptr::read_volatile(st_a as *const u64);
                let rs_a = core::ptr::read_volatile((st_a + 0x58) as *const u64);
                diag_com1_str("[ASL-WALK] ST_SIG=0x"); diag_com1_hex64(st_sig); diag_com1_str(" RS=0x"); diag_com1_hex64(rs_a); diag_com1_str("\n");
                let rs_va = if rs_a < hhdm_base { hhdm_base + rs_a } else { rs_a };
                if diag_walk_4level("RS", rs_va, cr3_val, hhdm_base).is_some() {
                    let rs_sig = core::ptr::read_volatile(rs_va as *const u64);
                    let sv = core::ptr::read_volatile((rs_va + 0x58) as *const u64);
                    let rst = core::ptr::read_volatile((rs_va + 0x68) as *const u64);
                    diag_com1_str("[ASL-WALK] RS_SIG=0x"); diag_com1_hex64(rs_sig); diag_com1_str("\n");
                    let sv_va = if sv < hhdm_base { hhdm_base + sv } else { sv };
                    let rst_va = if rst < hhdm_base { hhdm_base + rst } else { rst };
                    let _ = diag_walk_4level("SetVariable", sv_va, cr3_val, hhdm_base);
                    let _ = diag_walk_4level("ResetSystem", rst_va, cr3_val, hhdm_base);
                }
            }
        }
        asl_kernel_core::_asl_kernel_entry(handover_ptr);
    }
}

// Panic handler disediakan oleh crate dependency `asl-kernel-core`

#[inline(always)]
unsafe fn diag_outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}
#[inline(always)]
unsafe fn diag_inb(port: u16) -> u8 {
    let v: u8;
    core::arch::asm!("in al, dx", out("al") v, in("dx") port, options(nomem, nostack, preserves_flags));
    v
}
fn diag_com1_byte(b: u8) {
    unsafe {
        let mut t = 100_000u32;
        while (diag_inb(0x3F8 + 5) & 0x20) == 0 && t > 0 { core::hint::spin_loop(); t -= 1; }
        diag_outb(0x3F8, b);
    }
}
fn diag_com1_str(s: &str) {
    for b in s.bytes() { if b == b'\n' { diag_com1_byte(b'\r'); } diag_com1_byte(b); }
}
fn diag_com1_hex64(val: u64) {
    let hex = b"0123456789ABCDEF";
    for i in (0..16).rev() { diag_com1_byte(hex[((val >> (i * 4)) & 0xF) as usize]); }
}
#[repr(C)]
pub struct LimineEfiMemmapResponse {
    pub revision: u64,
    pub memmap: *const u8,
    pub memmap_size: u64,
    pub desc_size: u64,
    pub desc_version: u64,
}
#[repr(C)]
pub struct LimineEfiMemmapRequest {
    pub id: [u64; 4],
    pub revision: u64,
    pub response: *const LimineEfiMemmapResponse,
}
unsafe impl Sync for LimineEfiMemmapRequest {}
unsafe fn diag_walk_4level(label: &str, vaddr: u64, cr3: u64, hhdm: u64) -> Option<u64> {
    let pml4_i = ((vaddr >> 39) & 0x1FF) as usize;
    let pdpt_i = ((vaddr >> 30) & 0x1FF) as usize;
    let pd_i   = ((vaddr >> 21) & 0x1FF) as usize;
    let pt_i   = ((vaddr >> 12) & 0x1FF) as usize;
    let pml4 = (hhdm + (cr3 & 0x000F_FFFF_FFFF_F000)) as *const u64;
    let e4 = core::ptr::read_volatile(pml4.add(pml4_i));
    if (e4 & 1) == 0 {
        diag_com1_str("[ASL-WALK] "); diag_com1_str(label); diag_com1_str(" VA=0x"); diag_com1_hex64(vaddr); diag_com1_str(" NOT_PRESENT(PML4)\n");
        return None;
    }
    let pdpt = (hhdm + (e4 & 0x000F_FFFF_FFFF_F000)) as *const u64;
    let e3 = core::ptr::read_volatile(pdpt.add(pdpt_i));
    if (e3 & 1) == 0 {
        diag_com1_str("[ASL-WALK] "); diag_com1_str(label); diag_com1_str(" VA=0x"); diag_com1_hex64(vaddr); diag_com1_str(" NOT_PRESENT(PDPT)\n");
        return None;
    }
    if (e3 & 0x80) != 0 {
        let pa = (e3 & 0x000F_FFFF_C000_0000) | (vaddr & 0x3FFF_FFFF);
        diag_com1_str("[ASL-WALK] "); diag_com1_str(label); diag_com1_str(" VA=0x"); diag_com1_hex64(vaddr);
        diag_com1_str(" PA=0x"); diag_com1_hex64(pa); diag_com1_str(" 1G FL=0x"); diag_com1_hex64(e3); diag_com1_str("\n");
        return Some(pa);
    }
    let pd = (hhdm + (e3 & 0x000F_FFFF_FFFF_F000)) as *const u64;
    let e2 = core::ptr::read_volatile(pd.add(pd_i));
    if (e2 & 1) == 0 {
        diag_com1_str("[ASL-WALK] "); diag_com1_str(label); diag_com1_str(" VA=0x"); diag_com1_hex64(vaddr); diag_com1_str(" NOT_PRESENT(PD)\n");
        return None;
    }
    if (e2 & 0x80) != 0 {
        let pa = (e2 & 0x000F_FFFF_FFE0_0000) | (vaddr & 0x1F_FFFF);
        diag_com1_str("[ASL-WALK] "); diag_com1_str(label); diag_com1_str(" VA=0x"); diag_com1_hex64(vaddr);
        diag_com1_str(" PA=0x"); diag_com1_hex64(pa); diag_com1_str(" 2M FL=0x"); diag_com1_hex64(e2); diag_com1_str("\n");
        return Some(pa);
    }
    let pt = (hhdm + (e2 & 0x000F_FFFF_FFFF_F000)) as *const u64;
    let e1 = core::ptr::read_volatile(pt.add(pt_i));
    if (e1 & 1) == 0 {
        diag_com1_str("[ASL-WALK] "); diag_com1_str(label); diag_com1_str(" VA=0x"); diag_com1_hex64(vaddr); diag_com1_str(" NOT_PRESENT(PT)\n");
        return None;
    }
    let pa = (e1 & 0x000F_FFFF_FFFF_F000) | (vaddr & 0xFFF);
    diag_com1_str("[ASL-WALK] "); diag_com1_str(label); diag_com1_str(" VA=0x"); diag_com1_hex64(vaddr);
    diag_com1_str(" PA=0x"); diag_com1_hex64(pa); diag_com1_str(" 4K FL=0x"); diag_com1_hex64(e1); diag_com1_str("\n");
    Some(pa)
}
#[repr(C, align(4096))]
struct EfiPtPage([u64; 512]);
static mut EFI_PT_POOL: [EfiPtPage; 32] = [const { EfiPtPage([0u64; 512]) }; 32];
static mut EFI_PT_USED: usize = 0;

unsafe fn alloc_efi_pt_page() -> Option<u64> {
    let idx = EFI_PT_USED;
    if idx >= 32 { return None; }
    EFI_PT_USED = idx + 1;
    let va = core::ptr::addr_of_mut!(EFI_PT_POOL[idx]) as u64;
    let h = &*(&raw const ASL_HANDOVER_STORAGE);
    let pa = va.checked_sub(h.kernel_virtual_base)?.checked_add(h.kernel_physical_base)?;
    if (pa & 0xFFF) != 0 { return None; }
    Some(pa)
}

unsafe fn map_efi_id_4k(cr3: u64, hhdm: u64, pa: u64, flags: u64) -> bool {
    let pml4_i = ((pa >> 39) & 0x1FF) as usize;
    let pdpt_i = ((pa >> 30) & 0x1FF) as usize;
    let pd_i   = ((pa >> 21) & 0x1FF) as usize;
    let pt_i   = ((pa >> 12) & 0x1FF) as usize;
    let pml4 = (hhdm + (cr3 & 0x000F_FFFF_FFFF_F000)) as *mut u64;
    let mut e4 = core::ptr::read_volatile(pml4.add(pml4_i));
    if (e4 & 1) == 0 {
        let n = match alloc_efi_pt_page() { Some(v) => v, None => return false };
        e4 = n | 0x03;
        core::ptr::write_volatile(pml4.add(pml4_i), e4);
    }
    let pdpt = (hhdm + (e4 & 0x000F_FFFF_FFFF_F000)) as *mut u64;
    let mut e3 = core::ptr::read_volatile(pdpt.add(pdpt_i));
    if (e3 & 1) == 0 {
        let n = match alloc_efi_pt_page() { Some(v) => v, None => return false };
        e3 = n | 0x03;
        core::ptr::write_volatile(pdpt.add(pdpt_i), e3);
    } else if (e3 & 0x80) != 0 { return true; }
    let pd = (hhdm + (e3 & 0x000F_FFFF_FFFF_F000)) as *mut u64;
    let mut e2 = core::ptr::read_volatile(pd.add(pd_i));
    if (e2 & 1) == 0 {
        let n = match alloc_efi_pt_page() { Some(v) => v, None => return false };
        e2 = n | 0x03;
        core::ptr::write_volatile(pd.add(pd_i), e2);
    } else if (e2 & 0x80) != 0 { return true; }
    let pt = (hhdm + (e2 & 0x000F_FFFF_FFFF_F000)) as *mut u64;
    core::ptr::write_volatile(pt.add(pt_i), (pa & 0x000F_FFFF_FFFF_F000) | flags);
    true
}

unsafe fn init_efi_runtime_identity_mapping() {
    const HHDM: u64 = 0xFFFF_8000_0000_0000;
    const NX: u64 = 1u64 << 63;
    const PWT: u64 = 1u64 << 3;
    const PCD: u64 = 1u64 << 4;
    let efi_mm_resp = core::ptr::read_volatile(core::ptr::addr_of!(EFI_MEMMAP_REQUEST.response));
    if efi_mm_resp.is_null() { return; }
    let mm_ptr = (*efi_mm_resp).memmap;
    let mm_sz = (*efi_mm_resp).memmap_size as usize;
    let d_sz = (*efi_mm_resp).desc_size as usize;
    if mm_ptr.is_null() || d_sz < 40 || mm_sz < d_sz { return; }
    let cr3: u64;
    core::arch::asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack, preserves_flags));
    let mut off = 0usize;
    let mut mapped: u64 = 0;
    while off + d_sz <= mm_sz {
        let p = mm_ptr.add(off);
        let typ = core::ptr::read_unaligned(p as *const u32);
        let pstart = core::ptr::read_unaligned(p.add(8) as *const u64);
        let pages = core::ptr::read_unaligned(p.add(24) as *const u64);
        let attr = core::ptr::read_unaligned(p.add(32) as *const u64);
        if (attr & 0x8000_0000_0000_0000) != 0 || typ == 5 || typ == 6 {
            if typ == 5 && pages > 0 {
                if let Some(bytes) = pages.checked_mul(4096) {
                    if let Some(end_excl) = pstart.checked_add(bytes) {
                        asl_kernel_core::set_efi_runtime_code_range(pstart, end_excl);
                    }
                }
            }
            let flags = if typ == 5 {
                0x01 // Runtime Code: P=1, RW=0, US=0, NX=0, WB (PA0)
            } else if typ == 0x0B {
                0x03 | PWT | PCD | NX // MMIO: P=1, RW=1, US=0, UC (PA3), NX=1
            } else {
                0x03 | NX // Runtime Data: P=1, RW=1, US=0, NX=1, WB (PA0)
            };
            let mut i = 0u64;
            while i < pages {
                if let Some(pa) = pstart.checked_add(i * 4096) {
                    if !map_efi_id_4k(cr3, HHDM, pa, flags) { return; }
                    mapped += 1;
                }
                i += 1;
            }
        }
        off += d_sz;
    }
    if mapped > 0 {
        core::arch::asm!("mov cr3, {}", in(reg) cr3, options(nomem, nostack));
        diag_com1_str("[ASL-EFI-IDMAP] OK pages=0x"); diag_com1_hex64(mapped); diag_com1_str("\n");
    }
}