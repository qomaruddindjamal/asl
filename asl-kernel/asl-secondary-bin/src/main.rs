#![no_std]
#![no_main]

use core::panic::PanicInfo;

const COM1_PORT: u16 = 0x3F8;
const PCI_CONFIG_ADDR: u16 = 0xCF8;
const PCI_CONFIG_DATA: u16 = 0xCFC;

#[inline(always)]
unsafe fn outb(port: u16, val: u8) {
    core::arch::asm!(
        "out dx, al",
        in("dx") port,
        in("al") val,
        options(nomem, nostack, preserves_flags)
    );
}

#[inline(always)]
unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    core::arch::asm!(
        "in al, dx",
        out("al") val,
        in("dx") port,
        options(nomem, nostack, preserves_flags)
    );
    val
}

#[inline(always)]
unsafe fn outl(port: u16, val: u32) {
    core::arch::asm!(
        "out dx, eax",
        in("dx") port,
        in("eax") val,
        options(nomem, nostack, preserves_flags)
    );
}

#[inline(always)]
unsafe fn inl(port: u16) -> u32 {
    let val: u32;
    core::arch::asm!(
        "in eax, dx",
        out("eax") val,
        in("dx") port,
        options(nomem, nostack, preserves_flags)
    );
    val
}

#[inline(always)]
fn read_tsc() -> u64 {
    let lo: u32;
    let hi: u32;
    unsafe {
        core::arch::asm!(
            "rdtsc",
            out("eax") lo,
            out("edx") hi,
            options(nomem, nostack, preserves_flags)
        );
    }
    ((hi as u64) << 32) | (lo as u64)
}

#[inline(always)]
fn read_cs() -> u16 {
    let cs: u16;
    unsafe {
        core::arch::asm!("mov {0:x}, cs", out(reg) cs, options(nomem, nostack, preserves_flags));
    }
    cs
}

fn serial_write_byte(b: u8) {
    unsafe {
        let mut timeout = 100_000u32;
        while (inb(COM1_PORT + 5) & 0x20) == 0 && timeout > 0 {
            core::hint::spin_loop();
            timeout -= 1;
        }
        outb(COM1_PORT, b);
    }
}

fn serial_try_read_byte() -> Option<u8> {
    unsafe {
        if (inb(COM1_PORT + 5) & 0x01) != 0 {
            Some(inb(COM1_PORT))
        } else {
            None
        }
    }
}

fn serial_write_str(s: &str) {
    for b in s.bytes() {
        if b == b'\n' {
            serial_write_byte(b'\r');
        }
        serial_write_byte(b);
    }
}

fn serial_write_u64(mut n: u64) {
    if n == 0 {
        serial_write_byte(b'0');
        return;
    }
    let mut buf = [0u8; 20];
    let mut i = 0;
    while n > 0 {
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        i += 1;
    }
    while i > 0 {
        i -= 1;
        serial_write_byte(buf[i]);
    }
}

fn serial_write_hex(val: u64, digits: usize) {
    let hex = b"0123456789ABCDEF";
    let mut i = digits;
    while i > 0 {
        i -= 1;
        let nibble = ((val >> (i * 4)) & 0xF) as usize;
        serial_write_byte(hex[nibble]);
    }
}

// ---------------------------------------------------------------------------
// Minimal x86_64 IDT & Exception Handling (Replacement Core Service A)
// ---------------------------------------------------------------------------

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    type_attr: u8,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}

impl IdtEntry {
    const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attr: 0,
            offset_mid: 0,
            offset_high: 0,
            reserved: 0,
        }
    }

    fn new(handler: usize, cs: u16) -> Self {
        Self {
            offset_low: (handler & 0xFFFF) as u16,
            selector: cs,
            ist: 0,
            type_attr: 0x8E, // Present, DPL=0, 64-bit Interrupt Gate
            offset_mid: ((handler >> 16) & 0xFFFF) as u16,
            offset_high: ((handler >> 32) & 0xFFFF_FFFF) as u32,
            reserved: 0,
        }
    }
}

#[repr(C, packed)]
struct IdtPointer {
    limit: u16,
    base: u64,
}

static mut SEC_IDT: [IdtEntry; 32] = [IdtEntry::missing(); 32];
static mut SEC_IDTR: IdtPointer = IdtPointer { limit: 0, base: 0 };

extern "C" fn sec_fault_de() -> ! {
    serial_write_str("\n[ASL-SEC-EXC] #DE Divide Error (vector 0) — controlled halt\n");
    halt_forever();
}

extern "C" fn sec_fault_gp() -> ! {
    serial_write_str("\n[ASL-SEC-EXC] #GP General Protection Fault (vector 13) — controlled halt\n");
    halt_forever();
}

extern "C" fn sec_fault_pf() -> ! {
    let cr2: u64;
    unsafe {
        core::arch::asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack, preserves_flags));
    }
    serial_write_str("\n[ASL-SEC-EXC] #PF Page Fault (vector 14) CR2=0x");
    serial_write_hex(cr2, 16);
    serial_write_str(" — controlled halt\n");
    halt_forever();
}

fn init_sec_idt() {
    let cs = read_cs();
    unsafe {
        let idt = core::ptr::addr_of_mut!(SEC_IDT);
        (*idt)[0] = IdtEntry::new(sec_fault_de as *const () as usize, cs);
        (*idt)[13] = IdtEntry::new(sec_fault_gp as *const () as usize, cs);
        (*idt)[14] = IdtEntry::new(sec_fault_pf as *const () as usize, cs);
        SEC_IDTR = IdtPointer {
            limit: (core::mem::size_of::<[IdtEntry; 32]>() - 1) as u16,
            base: idt as u64,
        };
        core::arch::asm!(
            "lidt [{}]",
            in(reg) core::ptr::addr_of!(SEC_IDTR),
            options(readonly, nostack)
        );
    }
}

fn halt_forever() -> ! {
    loop {
        unsafe {
            core::arch::asm!("cli; hlt", options(nomem, nostack, preserves_flags));
        }
    }
}

// ---------------------------------------------------------------------------
// CPU Identification
// ---------------------------------------------------------------------------

fn get_cpu_brand() -> [u8; 48] {
    let mut brand = [0u8; 48];
    let max_ext: u32;
    unsafe {
        core::arch::asm!(
            "push rbx",
            "cpuid",
            "pop rbx",
            inout("eax") 0x8000_0000u32 => max_ext,
            lateout("ecx") _,
            lateout("edx") _,
            options(nomem, preserves_flags)
        );
    }
    if max_ext < 0x8000_0004 {
        let fallback = b"x86_64 Processor";
        brand[..fallback.len()].copy_from_slice(fallback);
        return brand;
    }
    for (idx, leaf) in [0x8000_0002u32, 0x8000_0003, 0x8000_0004].iter().enumerate() {
        let (a, b, c, d): (u32, u32, u32, u32);
        unsafe {
            core::arch::asm!(
                "push rbx",
                "cpuid",
                "mov {b:e}, ebx",
                "pop rbx",
                inout("eax") *leaf => a,
                b = out(reg) b,
                lateout("ecx") c,
                lateout("edx") d,
                options(nomem, preserves_flags)
            );
        }
        let off = idx * 16;
        brand[off..off + 4].copy_from_slice(&a.to_le_bytes());
        brand[off + 4..off + 8].copy_from_slice(&b.to_le_bytes());
        brand[off + 8..off + 12].copy_from_slice(&c.to_le_bytes());
        brand[off + 12..off + 16].copy_from_slice(&d.to_le_bytes());
    }
    brand
}

// ---------------------------------------------------------------------------
// Independent Stack & Limine Requests
// ---------------------------------------------------------------------------

#[repr(C, align(16))]
struct SecStack([u8; 65536]);

static mut SEC_STACK: SecStack = SecStack([0u8; 65536]);

#[repr(C)]
struct LimineBaseRevision([u64; 3]);

#[used]
#[link_section = ".limine_requests"]
static BASE_REVISION: LimineBaseRevision = LimineBaseRevision([
    0xf9562b2d5c95a6c8,
    0x6a7b384944536bdc,
    2,
]);

#[repr(C)]
struct LimineMemmapResponse {
    revision: u64,
    entry_count: u64,
    entries: *const *const LimineMemmapEntry,
}

#[repr(C)]
struct LimineMemmapEntry {
    base: u64,
    length: u64,
    entry_type: u64,
}

#[repr(C)]
struct LimineMemmapRequest {
    id: [u64; 4],
    revision: u64,
    response: *const LimineMemmapResponse,
}

unsafe impl Sync for LimineMemmapRequest {}

#[used]
#[link_section = ".limine_requests"]
static MEMMAP_REQUEST: LimineMemmapRequest = LimineMemmapRequest {
    id: [
        0xc7b1dd30df4c8b88,
        0x0a82e883a194f07b,
        0x67cf3d9d378a806f,
        0xe304acdfc50c3c62,
    ],
    revision: 0,
    response: core::ptr::null(),
};

// ---------------------------------------------------------------------------
// Physical Memory Management (Replacement Core Service B)
// ---------------------------------------------------------------------------

#[derive(Copy, Clone)]
struct MemRegion {
    base: u64,
    end: u64,
}

struct SecMemManager {
    entries: u64,
    total_kb: u64,
    usable_kb: u64,
    reserved_kb: u64,
    allocated_pages: u64,
    regions: [MemRegion; 8],
    region_count: usize,
    cursor_region: usize,
    cursor_addr: u64,
}

impl SecMemManager {
    fn from_limine() -> Self {
        let mut mgr = Self {
            entries: 0,
            total_kb: 0,
            usable_kb: 0,
            reserved_kb: 0,
            allocated_pages: 0,
            regions: [MemRegion { base: 0, end: 0 }; 8],
            region_count: 0,
            cursor_region: 0,
            cursor_addr: 0,
        };
        let resp = unsafe { core::ptr::read_volatile(core::ptr::addr_of!(MEMMAP_REQUEST.response)) };
        if resp.is_null() {
            return mgr;
        }
        let count = unsafe { (*resp).entry_count };
        let entries = unsafe { (*resp).entries };
        mgr.entries = count;
        if entries.is_null() {
            return mgr;
        }
        for i in 0..count as usize {
            let ep = unsafe { *entries.add(i) };
            if ep.is_null() {
                continue;
            }
            let base = unsafe { (*ep).base };
            let len = unsafe { (*ep).length };
            let ty = unsafe { (*ep).entry_type };
            mgr.total_kb = mgr.total_kb.saturating_add(len / 1024);
            if ty == 0 {
                mgr.usable_kb = mgr.usable_kb.saturating_add(len / 1024);
                let aligned_base = (base + 0xFFF) & !0xFFF;
                let end = base.saturating_add(len) & !0xFFF;
                if aligned_base < end && mgr.region_count < mgr.regions.len() {
                    mgr.regions[mgr.region_count] = MemRegion {
                        base: aligned_base,
                        end,
                    };
                    if mgr.region_count == 0 {
                        mgr.cursor_addr = aligned_base;
                    }
                    mgr.region_count += 1;
                }
            } else {
                mgr.reserved_kb = mgr.reserved_kb.saturating_add(len / 1024);
            }
        }
        mgr
    }

    fn alloc_pages(&mut self, pages: u64) -> Option<u64> {
        let bytes = pages.checked_mul(4096)?;
        if bytes == 0 {
            return None;
        }
        while self.cursor_region < self.region_count {
            let r = self.regions[self.cursor_region];
            let next = self.cursor_addr.checked_add(bytes)?;
            if next <= r.end {
                let out = self.cursor_addr;
                self.cursor_addr = next;
                self.allocated_pages = self.allocated_pages.saturating_add(pages);
                return Some(out);
            }
            self.cursor_region += 1;
            if self.cursor_region < self.region_count {
                self.cursor_addr = self.regions[self.cursor_region].base;
            }
        }
        None
    }

    fn allocated_kb(&self) -> u64 {
        self.allocated_pages.saturating_mul(4)
    }

    fn free_kb(&self) -> u64 {
        self.usable_kb.saturating_sub(self.allocated_kb())
    }
}

// ---------------------------------------------------------------------------
// Read-Only PCI Bus 0 Enumerator (Replacement Core Service D)
// ---------------------------------------------------------------------------

unsafe fn pci_read_u32(bus: u8, dev: u8, func: u8, offset: u8) -> u32 {
    let addr: u32 = 0x8000_0000
        | ((bus as u32) << 16)
        | ((dev as u32) << 11)
        | ((func as u32) << 8)
        | ((offset & 0xFC) as u32);
    outl(PCI_CONFIG_ADDR, addr);
    inl(PCI_CONFIG_DATA)
}

fn print_lspci() {
    serial_write_str("PCI Bus 0 (Secondary read-only scan):\n");
    let mut found = 0u64;
    for dev in 0..32u8 {
        let id0 = unsafe { pci_read_u32(0, dev, 0, 0x00) };
        let vid0 = (id0 & 0xFFFF) as u16;
        if vid0 == 0xFFFF {
            continue;
        }
        let hdr = ((unsafe { pci_read_u32(0, dev, 0, 0x0C) }) >> 16) as u8;
        let max_fn: u8 = if (hdr & 0x80) != 0 { 8 } else { 1 };
        for func in 0..max_fn {
            let id = unsafe { pci_read_u32(0, dev, func, 0x00) };
            let vid = (id & 0xFFFF) as u16;
            if vid == 0xFFFF {
                continue;
            }
            let did = (id >> 16) as u16;
            serial_write_str("  00:");
            serial_write_hex(dev as u64, 2);
            serial_write_str(".");
            serial_write_u64(func as u64);
            serial_write_str(" ");
            serial_write_hex(vid as u64, 4);
            serial_write_str(":");
            serial_write_hex(did as u64, 4);
            serial_write_str("\n");
            found += 1;
        }
    }
    serial_write_str("Total PCI functions: ");
    serial_write_u64(found);
    serial_write_str("\n");
}

// ---------------------------------------------------------------------------
// Dual-Role Shell (Recovery Mode & Replacement Mode)
// ---------------------------------------------------------------------------

#[derive(Copy, Clone, PartialEq, Eq)]
enum SecMode {
    Recovery,
    Replacement,
}

fn print_meminfo(mem: &SecMemManager) {
    serial_write_str("RAM (Secondary)\n");
    serial_write_str("  Entries:   ");
    serial_write_u64(mem.entries);
    serial_write_str("\n  Total:     ");
    serial_write_u64(mem.total_kb);
    serial_write_str(" KB\n  Usable:    ");
    serial_write_u64(mem.usable_kb);
    serial_write_str(" KB\n  Reserved:  ");
    serial_write_u64(mem.reserved_kb);
    serial_write_str(" KB\n  Allocated: ");
    serial_write_u64(mem.allocated_kb());
    serial_write_str(" KB\n  Free:      ");
    serial_write_u64(mem.free_kb());
    serial_write_str(" KB\n");
}

fn print_cpuinfo() {
    let brand = get_cpu_brand();
    let mut len = 0;
    while len < brand.len() && brand[len] != 0 {
        len += 1;
    }
    let s = core::str::from_utf8(&brand[..len]).unwrap_or("x86_64 Processor").trim();
    serial_write_str("CPU (Secondary)\n  Model: ");
    serial_write_str(s);
    serial_write_str("\n  CS:    0x");
    serial_write_hex(read_cs() as u64, 4);
    serial_write_str("\n");
}

fn print_prompt(mode: SecMode) {
    match mode {
        SecMode::Recovery => serial_write_str("ASL-SEC-RECOVERY> "),
        SecMode::Replacement => serial_write_str("ASL-SEC-REPLACE> "),
    }
}

fn run_command(cmd: &str, mode: &mut SecMode, mem: &mut SecMemManager, boot_tsc: u64) {
    match cmd {
        "help" => {
            serial_write_str("Commands: help, status, meminfo, cpuinfo, lspci, uptime, selftest, diagnose, recovery, replace, halt\n");
        }
        "status" => match *mode {
            SecMode::Recovery => {
                serial_write_str("[ASL-SEC] MODE=RECOVERY STATE=OPERATIONAL IDT=READY PRIMARY_STATUS=UNAVAILABLE\n");
            }
            SecMode::Replacement => {
                serial_write_str("[ASL-SEC] MODE=REPLACEMENT STATE=OPERATIONAL IDT=READY PRIMARY_DEPENDENCY=NONE\n");
            }
        },
        "meminfo" => print_meminfo(mem),
        "cpuinfo" => print_cpuinfo(),
        "lspci" => print_lspci(),
        "uptime" => {
            let delta = read_tsc().wrapping_sub(boot_tsc);
            serial_write_str("[ASL-SEC] UPTIME_TSC_DELTA=0x");
            serial_write_hex(delta, 16);
            serial_write_str("\n");
        }
        "selftest" => {
            let a = mem.alloc_pages(1);
            let oom = mem.alloc_pages(u64::MAX / 4096);
            serial_write_str("[ASL-SEC-TEST] IDT=INITIALIZED\n");
            serial_write_str("[ASL-SEC-TEST] ALLOC_1PAGE=");
            match a {
                Some(addr) => {
                    serial_write_str("OK phys=0x");
                    serial_write_hex(addr, 16);
                    serial_write_str("\n");
                }
                None => serial_write_str("FAIL\n"),
            }
            serial_write_str("[ASL-SEC-TEST] OOM_GUARD=");
            serial_write_str(if oom.is_none() { "PASS\n" } else { "FAIL\n" });
        }
        "diagnose" => {
            serial_write_str("[ASL-SEC-DIAG] PRIMARY_IMAGE=NOT_LOADED_BY_SECONDARY\n");
            serial_write_str("[ASL-SEC-DIAG] PRIMARY_INTEGRITY=UNKNOWN (no pre-exec SHA-256 Stage-1 Boot Supervisor)\n");
        }
        "recovery" => {
            *mode = SecMode::Recovery;
            serial_write_str("[ASL-SEC] SWITCHED MODE=RECOVERY\n");
        }
        "replace" => {
            *mode = SecMode::Replacement;
            serial_write_str("[ASL-SEC] SWITCHED MODE=REPLACEMENT\n");
        }
        "halt" => {
            serial_write_str("[ASL-SEC] OPERATOR HALT\n");
            halt_forever();
        }
        "" => {}
        _ => {
            serial_write_str("[ASL-SEC] unknown command: ");
            serial_write_str(cmd);
            serial_write_str(" (type 'help')\n");
        }
    }
}

#[no_mangle]
#[link_section = ".text.entry"]
pub extern "C" fn _start() -> ! {
    unsafe {
        let stack_top = (core::ptr::addr_of_mut!(SEC_STACK) as u64) + 65536;
        core::arch::asm!(
            "cli",
            "mov rsp, {sp}",
            "xor rbp, rbp",
            "call {main}",
            sp = in(reg) stack_top,
            main = sym secondary_main,
            options(noreturn)
        );
    }
}

extern "C" fn secondary_main() -> ! {
    let boot_tsc = read_tsc();
    init_sec_idt();
    serial_write_str("\n[ASL-SEC] SECONDARY KERNEL INDEPENDENT BOOT START\n");
    serial_write_str("[ASL-SEC] VERSION=1.0.7 DUAL_ROLE=TRUE CORE_SERVICES=TRUE\n");
    serial_write_str("[ASL-SEC] STACK INITIALIZED (64 KB independent stack)\n");
    serial_write_str("[ASL-SEC] IDT INITIALIZED (#DE, #GP, #PF handlers active)\n");

    let mut mem = SecMemManager::from_limine();
    serial_write_str("[ASL-SEC] PMM INITIALIZED (entries=");
    serial_write_u64(mem.entries);
    serial_write_str(", usable_kb=");
    serial_write_u64(mem.usable_kb);
    serial_write_str(", regions=");
    serial_write_u64(mem.region_count as u64);
    serial_write_str(")\n");

    let mut mode = SecMode::Recovery;
    serial_write_str("[ASL-SEC] MODE=RECOVERY READY (interactive shell active; no controlled halt)\n");
    print_cpuinfo();
    print_meminfo(&mem);
    print_prompt(mode);

    let mut line = [0u8; 64];
    let mut len: usize = 0;

    loop {
        if let Some(b) = serial_try_read_byte() {
            match b {
                b'\r' | b'\n' => {
                    serial_write_str("\n");
                    let cmd = core::str::from_utf8(&line[..len]).unwrap_or("").trim();
                    run_command(cmd, &mut mode, &mut mem, boot_tsc);
                    len = 0;
                    print_prompt(mode);
                }
                0x08 | 0x7F => {
                    if len > 0 {
                        len -= 1;
                        serial_write_str("\x08 \x08");
                    }
                }
                0x20..=0x7E => {
                    if len < line.len() {
                        line[len] = b;
                        len += 1;
                        serial_write_byte(b);
                    }
                }
                _ => {}
            }
        } else {
            unsafe {
                core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
            }
        }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    serial_write_str("[ASL-SEC] PANIC: Controlled Halt\n");
    halt_forever();
}
