#![no_std]
#![no_main]

mod sha256;

use core::ffi::c_void;
use core::panic::PanicInfo;
use sha256::Sha256;

// Build-time trusted SHA-256 of original Primary Kernel ELF:
// 8EE49B001096CC174562F57055AA43ACADAC199D1DCAE64C512974FE53F0A856
const EXPECTED_PRIMARY_SHA256: [u8; 32] = [
    0x56, 0x31, 0x24, 0x15, 0xA5, 0xFE, 0x13, 0xFD,
    0xDD, 0xB5, 0xCE, 0xF4, 0xDA, 0x47, 0xC9, 0x77,
    0x42, 0x35, 0x7A, 0x9C, 0x02, 0x61, 0xC5, 0x5C,
    0x9A, 0x0F, 0x49, 0x7F, 0xAD, 0x8D, 0xD8, 0xEC,
];

const COM1_PORT: u16 = 0x3F8;
const EFI_SUCCESS: usize = 0;
const EFI_NOT_FOUND: usize = 0x8000_0000_0000_000E;
const EFI_FILE_MODE_READ: u64 = 0x0000_0000_0000_0001;
const EFI_FILE_MODE_WRITE: u64 = 0x0000_0000_0000_0002;
const EFI_FILE_MODE_CREATE: u64 = 0x8000_0000_0000_0000;
const EFI_VAR_NV_BS_RT: u32 = 0x0000_0007;

const ASL_STATE_MAGIC: u32 = 0x4153_4C31; // "ASL1"
const ASL_STATE_VERSION: u16 = 1;
const FLAG_PRIMARY_FAILED: u16 = 0x0001;
const FLAG_RECOVERY_AUTHORIZED: u16 = 0x0002;

#[repr(C)]
#[derive(Copy, Clone)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const ASL_BOOT_VENDOR_GUID: Guid = Guid {
    data1: 0xA51C_0001,
    data2: 0x2026,
    data3: 0x4107,
    data4: [0xB0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x01, 0x07],
};

const LOADED_IMAGE_PROTOCOL_GUID: Guid = Guid {
    data1: 0x5B1B_31A1,
    data2: 0x9562,
    data3: 0x11D2,
    data4: [0x8E, 0x3F, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

const SIMPLE_FS_PROTOCOL_GUID: Guid = Guid {
    data1: 0x964E_5B22,
    data2: 0x6459,
    data3: 0x11D2,
    data4: [0x8E, 0x39, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

const DEVICE_PATH_PROTOCOL_GUID: Guid = Guid {
    data1: 0x0957_6E91,
    data2: 0x6D3F,
    data3: 0x11D2,
    data4: [0x8E, 0x39, 0x00, 0xA0, 0xC9, 0x69, 0x72, 0x3B],
};

#[repr(C)]
#[derive(Copy, Clone)]
struct AslBootState {
    magic: u32,
    version: u16,
    flags: u16,
    fail_count: u32,
    checksum: u32,
}

impl AslBootState {
    fn compute_checksum(&self) -> u32 {
        self.magic
            .wrapping_add(self.version as u32)
            .wrapping_add((self.flags as u32) << 16)
            .wrapping_add(self.fail_count)
            ^ 0x5A5A_A5A5
    }

    fn is_valid(&self) -> bool {
        self.magic == ASL_STATE_MAGIC
            && self.version == ASL_STATE_VERSION
            && self.checksum == self.compute_checksum()
    }
}

#[repr(C)]
struct TableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

#[repr(C)]
struct SystemTable {
    hdr: TableHeader,
    firmware_vendor: *const u16,
    firmware_revision: u32,
    console_in_handle: *mut c_void,
    con_in: *mut c_void,
    console_out_handle: *mut c_void,
    con_out: *mut c_void,
    standard_error_handle: *mut c_void,
    std_err: *mut c_void,
    runtime_services: *mut RuntimeServices,
    boot_services: *mut BootServices,
}

#[repr(C)]
struct RuntimeServices {
    hdr: TableHeader,
    get_time: *const c_void,
    set_time: *const c_void,
    get_wakeup_time: *const c_void,
    set_wakeup_time: *const c_void,
    set_virtual_address_map: *const c_void,
    convert_pointer: *const c_void,
    get_variable: extern "efiapi" fn(
        *const u16,
        *const Guid,
        *mut u32,
        *mut usize,
        *mut c_void,
    ) -> usize,
    get_next_variable_name: *const c_void,
    set_variable: extern "efiapi" fn(
        *const u16,
        *const Guid,
        u32,
        usize,
        *const c_void,
    ) -> usize,
}

#[repr(C)]
struct BootServices {
    hdr: TableHeader,
    raise_tpl: *const c_void,
    restore_tpl: *const c_void,
    allocate_pages: *const c_void,
    free_pages: *const c_void,
    get_memory_map: *const c_void,
    allocate_pool: extern "efiapi" fn(u32, usize, *mut *mut c_void) -> usize,
    free_pool: extern "efiapi" fn(*mut c_void) -> usize,
    create_event: *const c_void,
    set_timer: *const c_void,
    wait_for_event: *const c_void,
    signal_event: *const c_void,
    close_event: *const c_void,
    check_event: *const c_void,
    install_protocol_interface: *const c_void,
    reinstall_protocol_interface: *const c_void,
    uninstall_protocol_interface: *const c_void,
    handle_protocol: extern "efiapi" fn(*mut c_void, *const Guid, *mut *mut c_void) -> usize,
    reserved: *const c_void,
    register_protocol_notify: *const c_void,
    locate_handle: *const c_void,
    locate_device_path: *const c_void,
    install_configuration_table: *const c_void,
    load_image: extern "efiapi" fn(
        u8,
        *mut c_void,
        *mut c_void,
        *mut c_void,
        usize,
        *mut *mut c_void,
    ) -> usize,
    start_image: extern "efiapi" fn(*mut c_void, *mut usize, *mut *mut u16) -> usize,
}

#[repr(C)]
struct LoadedImageProtocol {
    revision: u32,
    parent_handle: *mut c_void,
    system_table: *mut SystemTable,
    device_handle: *mut c_void,
    file_path: *mut c_void,
}

#[repr(C)]
struct SimpleFileSystemProtocol {
    revision: u64,
    open_volume: extern "efiapi" fn(*mut SimpleFileSystemProtocol, *mut *mut FileProtocol) -> usize,
}

#[repr(C)]
struct FileProtocol {
    revision: u64,
    open: extern "efiapi" fn(
        *mut FileProtocol,
        *mut *mut FileProtocol,
        *const u16,
        u64,
        u64,
    ) -> usize,
    close: extern "efiapi" fn(*mut FileProtocol) -> usize,
    delete: extern "efiapi" fn(*mut FileProtocol) -> usize,
    read: extern "efiapi" fn(*mut FileProtocol, *mut usize, *mut c_void) -> usize,
    write: extern "efiapi" fn(*mut FileProtocol, *mut usize, *const c_void) -> usize,
    get_position: *const c_void,
    set_position: extern "efiapi" fn(*mut FileProtocol, u64) -> usize,
}

// ---------------------------------------------------------------------------
// COM1 Serial Logging
// ---------------------------------------------------------------------------

#[inline(always)]
unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

#[inline(always)]
unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    core::arch::asm!("in al, dx", out("al") val, in("dx") port, options(nomem, nostack, preserves_flags));
    val
}

fn serial_byte(b: u8) {
    unsafe {
        let mut t = 100_000u32;
        while (inb(COM1_PORT + 5) & 0x20) == 0 && t > 0 {
            core::hint::spin_loop();
            t -= 1;
        }
        outb(COM1_PORT, b);
    }
}

fn serial_str(s: &str) {
    for b in s.bytes() {
        if b == b'\n' {
            serial_byte(b'\r');
        }
        serial_byte(b);
    }
}

fn serial_hex_bytes(bytes: &[u8]) {
    let hex = b"0123456789ABCDEF";
    for &b in bytes {
        serial_byte(hex[(b >> 4) as usize]);
        serial_byte(hex[(b & 0xF) as usize]);
    }
}

fn halt_forever() -> ! {
    serial_str("[ASL-STAGE1] CONTROLLED HALT (no boot loop)\n");
    loop {
        unsafe {
            core::arch::asm!("cli; hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

// ---------------------------------------------------------------------------
// UTF-16 String Helpers
// ---------------------------------------------------------------------------

macro_rules! ucs2 {
    ($s:expr) => {{
        const S: &str = $s;
        const LEN: usize = S.len() + 1;
        const BUF: [u16; LEN] = {
            let mut b = [0u16; LEN];
            let bytes = S.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                b[i] = bytes[i] as u16;
                i += 1;
            }
            b
        };
        BUF.as_ptr()
    }};
}

fn is_valid_elf64(header: &[u8]) -> bool {
    header.len() >= 64
        && header[0] == 0x7F
        && header[1] == b'E'
        && header[2] == b'L'
        && header[3] == b'F'
        && header[4] == 2 // ELFCLASS64
        && header[18] == 0x3E // EM_X86_64
        && header[19] == 0x00
}

unsafe fn read_file_hash_and_check(root: *mut FileProtocol, path: *const u16) -> Option<[u8; 32]> {
    let mut file: *mut FileProtocol = core::ptr::null_mut();
    let st = ((*root).open)(root, &mut file, path, EFI_FILE_MODE_READ, 0);
    if st != EFI_SUCCESS || file.is_null() {
        return None;
    }

    let mut hasher = Sha256::new();
    let mut buf = [0u8; 4096];
    let mut first = true;
    let mut elf_ok = false;

    loop {
        let mut read_sz = buf.len();
        let rst = ((*file).read)(file, &mut read_sz, buf.as_mut_ptr() as *mut c_void);
        if rst != EFI_SUCCESS || read_sz == 0 {
            break;
        }
        if first {
            first = false;
            elf_ok = is_valid_elf64(&buf[..read_sz]);
        }
        hasher.update(&buf[..read_sz]);
    }
    ((*file).close)(file);
    if !elf_ok {
        return None;
    }
    Some(hasher.finalize())
}

unsafe fn file_exists_and_valid_elf(root: *mut FileProtocol, path: *const u16) -> bool {
    read_file_hash_and_check(root, path).is_some()
}

unsafe fn write_limine_conf(root: *mut FileProtocol, content: &str) -> bool {
    let mut file: *mut FileProtocol = core::ptr::null_mut();
    let path = ucs2!("\\boot\\limine.conf");
    let st = ((*root).open)(
        root,
        &mut file,
        path,
        EFI_FILE_MODE_READ | EFI_FILE_MODE_WRITE | EFI_FILE_MODE_CREATE,
        0,
    );
    if st != EFI_SUCCESS || file.is_null() {
        return false;
    }
    let _ = ((*file).set_position)(file, 0);
    let mut len = content.len();
    let wst = ((*file).write)(file, &mut len, content.as_ptr() as *const c_void);
    ((*file).close)(file);
    wst == EFI_SUCCESS
}

const PRIMARY_LIMINE_CONF: &str = "\
timeout: 0
verbose: yes

/ASL Core Avionics Kernel
    protocol: limine
    path: boot():/boot/asl-kernel.elf
    kernel_path: boot():/boot/asl-kernel.elf
    resolution: 1024x768x32
    kaslr: no
    module_path: boot():/apps/hello-userspace
";

const SECONDARY_LIMINE_CONF: &str = "\
timeout: 0
verbose: yes

/ASL Secondary Dual-Role Kernel (Stage-1 Selected)
    protocol: limine
    path: boot():/boot/asl-secondary-kernel.elf
    kernel_path: boot():/boot/asl-secondary-kernel.elf
    kaslr: no
";

#[no_mangle]
pub extern "efiapi" fn efi_main(image_handle: *mut c_void, st: *mut SystemTable) -> usize {
    serial_str("\n[ASL-STAGE1] BOOT SUPERVISOR v1.0.7 START\n");
    if st.is_null() {
        halt_forever();
    }
    unsafe {
        let bs = (*st).boot_services;
        let rs = (*st).runtime_services;

        // 1. Read persistent failure state variable
        let mut state = AslBootState {
            magic: ASL_STATE_MAGIC,
            version: ASL_STATE_VERSION,
            flags: 0,
            fail_count: 0,
            checksum: 0,
        };
        let mut state_size = core::mem::size_of::<AslBootState>();
        let mut attrs: u32 = 0;
        let var_name = ucs2!("ASL_BOOT_STATE");
        let vst = ((*rs).get_variable)(
            var_name,
            &ASL_BOOT_VENDOR_GUID,
            &mut attrs,
            &mut state_size,
            (&mut state as *mut AslBootState) as *mut c_void,
        );

        let mut force_secondary = false;
        let mut recovery_authorized = false;
        if vst == EFI_NOT_FOUND {
            serial_str("[ASL-STAGE1] STATE=ABSENT (clean initial boot)\n");
        } else if vst != EFI_SUCCESS {
            serial_str("[ASL-STAGE1] STATE=READ_ERROR (safe fallback to Secondary)\n");
            force_secondary = true;
        } else if state_size != core::mem::size_of::<AslBootState>() || !state.is_valid() {
            serial_str("[ASL-STAGE1] STATE=CORRUPT (safe fallback to Secondary)\n");
            force_secondary = true;
        } else if (state.flags & FLAG_PRIMARY_FAILED) != 0 {
            if (state.flags & FLAG_RECOVERY_AUTHORIZED) != 0 {
                serial_str("[ASL-STAGE1] STATE=RECOVERY_AUTHORIZED (validating Primary before clear)\n");
                recovery_authorized = true;
            } else {
                serial_str("[ASL-STAGE1] STATE=PRIMARY_FAILED_FLAG_ACTIVE (no recovery auth -> Secondary)\n");
                force_secondary = true;
            }
        } else if (state.flags & FLAG_RECOVERY_AUTHORIZED) != 0 {
            serial_str("[ASL-STAGE1] STATE=STALE_RECOVERY_AUTH_REJECTED (clearing stale flag)\n");
            let mut cleared = state;
            cleared.flags = 0;
            cleared.checksum = cleared.compute_checksum();
            let _ = ((*rs).set_variable)(
                var_name,
                &ASL_BOOT_VENDOR_GUID,
                EFI_VAR_NV_BS_RT,
                core::mem::size_of::<AslBootState>(),
                (&cleared as *const AslBootState) as *const c_void,
            );
            force_secondary = true;
        } else {
            serial_str("[ASL-STAGE1] STATE=CLEAN\n");
        }

        // 2. Open ESP root volume via LoadedImage -> SimpleFileSystem
        let mut li_ptr: *mut c_void = core::ptr::null_mut();
        if ((*bs).handle_protocol)(image_handle, &LOADED_IMAGE_PROTOCOL_GUID, &mut li_ptr) != EFI_SUCCESS
            || li_ptr.is_null()
        {
            serial_str("[ASL-STAGE1] FATAL: LoadedImageProtocol unavailable\n");
            halt_forever();
        }
        let li = li_ptr as *mut LoadedImageProtocol;
        let dev_handle = (*li).device_handle;

        let mut fs_ptr: *mut c_void = core::ptr::null_mut();
        if ((*bs).handle_protocol)(dev_handle, &SIMPLE_FS_PROTOCOL_GUID, &mut fs_ptr) != EFI_SUCCESS
            || fs_ptr.is_null()
        {
            serial_str("[ASL-STAGE1] FATAL: SimpleFileSystem unavailable\n");
            halt_forever();
        }
        let fs = fs_ptr as *mut SimpleFileSystemProtocol;
        let mut root: *mut FileProtocol = core::ptr::null_mut();
        if ((*fs).open_volume)(fs, &mut root) != EFI_SUCCESS || root.is_null() {
            serial_str("[ASL-STAGE1] FATAL: open_volume failed\n");
            halt_forever();
        }

        // 3. Validate Primary unless forced to Secondary by failure flag/state
        let mut select_primary = false;
        if !force_secondary {
            serial_str("[ASL-STAGE1] CHECKING PRIMARY: \\boot\\asl-kernel.elf\n");
            match read_file_hash_and_check(root, ucs2!("\\boot\\asl-kernel.elf")) {
                None => {
                    serial_str("[ASL-STAGE1] PRIMARY=MISSING_OR_INVALID_ELF -> SECONDARY\n");
                }
                Some(digest) => {
                    serial_str("[ASL-STAGE1] PRIMARY_SHA256=");
                    serial_hex_bytes(&digest);
                    serial_str("\n");
                    if digest == EXPECTED_PRIMARY_SHA256 {
                        if recovery_authorized {
                            let mut recovered = state;
                            recovered.flags = 0;
                            recovered.checksum = recovered.compute_checksum();
                            let cst = ((*rs).set_variable)(
                                var_name,
                                &ASL_BOOT_VENDOR_GUID,
                                EFI_VAR_NV_BS_RT,
                                core::mem::size_of::<AslBootState>(),
                                (&recovered as *const AslBootState) as *const c_void,
                            );
                            if cst == EFI_SUCCESS {
                                serial_str("[ASL-STAGE1] PRIMARY_RECOVERED (flags cleared, auth consumed) -> PRIMARY\n");
                                select_primary = true;
                            } else {
                                serial_str("[ASL-STAGE1] RECOVERY_REJECTED: SET_VARIABLE_FAILED -> SECONDARY\n");
                            }
                        } else {
                            serial_str("[ASL-STAGE1] PRIMARY_HASH=MATCH -> PRIMARY\n");
                            select_primary = true;
                        }
                    } else {
                        if recovery_authorized {
                            serial_str("[ASL-STAGE1] RECOVERY_REJECTED: PRIMARY_HASH_MISMATCH -> SECONDARY\n");
                        } else {
                            serial_str("[ASL-STAGE1] PRIMARY_HASH=MISMATCH -> SECONDARY\n");
                        }
                    }
                }
            }
        }

        // 4. Write matching Limine config & validate Secondary if selected
        if select_primary {
            serial_str("[ASL-STAGE1] SELECTED=PRIMARY\n");
            let _ = write_limine_conf(root, PRIMARY_LIMINE_CONF);
        } else {
            if !file_exists_and_valid_elf(root, ucs2!("\\boot\\asl-secondary-kernel.elf")) {
                serial_str("[ASL-STAGE1] FATAL: SECONDARY_MISSING_OR_CORRUPT\n");
                halt_forever();
            }
            serial_str("[ASL-STAGE1] SELECTED=SECONDARY (Limine chainload)\n");
            let _ = write_limine_conf(root, SECONDARY_LIMINE_CONF);
        }

        // 5. Chainload \EFI\BOOT\LIMINE.EFI via buffer
        let mut lim_file: *mut FileProtocol = core::ptr::null_mut();
        if ((*root).open)(root, &mut lim_file, ucs2!("\\EFI\\BOOT\\LIMINE.EFI"), EFI_FILE_MODE_READ, 0)
            != EFI_SUCCESS
            || lim_file.is_null()
        {
            serial_str("[ASL-STAGE1] FATAL: \\EFI\\BOOT\\LIMINE.EFI missing\n");
            halt_forever();
        }
        let mut pool_ptr: *mut c_void = core::ptr::null_mut();
        let max_limine_size: usize = 512 * 1024;
        if ((*bs).allocate_pool)(2, max_limine_size, &mut pool_ptr) != EFI_SUCCESS || pool_ptr.is_null() {
            serial_str("[ASL-STAGE1] FATAL: allocate_pool failed for LIMINE.EFI\n");
            halt_forever();
        }
        let mut lim_size = max_limine_size;
        let _ = ((*lim_file).read)(lim_file, &mut lim_size, pool_ptr);
        ((*lim_file).close)(lim_file);

        let mut dp_ptr: *mut c_void = core::ptr::null_mut();
        let _ = ((*bs).handle_protocol)(dev_handle, &DEVICE_PATH_PROTOCOL_GUID, &mut dp_ptr);

        let mut lim_handle: *mut c_void = core::ptr::null_mut();
        let lst = ((*bs).load_image)(0, image_handle, dp_ptr, pool_ptr, lim_size, &mut lim_handle);
        if lst != EFI_SUCCESS || lim_handle.is_null() {
            serial_str("[ASL-STAGE1] FATAL: LoadImage(LIMINE.EFI) failed\n");
            halt_forever();
        }
        serial_str("[ASL-STAGE1] HANDOFF -> LIMINE.EFI\n");
        let sst = ((*bs).start_image)(lim_handle, core::ptr::null_mut(), core::ptr::null_mut());
        if sst != EFI_SUCCESS {
            serial_str("[ASL-STAGE1] FATAL: StartImage(LIMINE.EFI) returned error\n");
        }
        let _ = EFI_VAR_NV_BS_RT;
        halt_forever();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_str("[ASL-STAGE1] PANIC\n");
    halt_forever();
}
