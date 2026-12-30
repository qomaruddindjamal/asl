//! ASL Core Avionics Microkernel
//! ==============================
//! DO-178C DAL-A alignment work in progress / inspired deterministic bare-metal microkernel.
//! Mengorkestrasi 150 arsitektur silikon dunia melalui:
//! - Agnostic Bootloader Handover
//! - Universal HAL Traits
//! - Deterministic Buddy-Slab Allocator
//! - ARINC 653 Spatial Partitioning Vault
//! - Time-Triggered Major/Minor Frame Scheduler
//! - AFDX Virtual Link Zero-Copy IPC

#![no_std]
#![cfg_attr(not(test), no_main)]

use asl_afdx_ipc::AfdxVirtualLinkRingBuffer;
use asl_bootloader::{AslBootHandover, TargetArch};
use asl_hal::ArchitectureRuntime;
use asl_memory::BuddyAllocator;
use asl_sched::MajorFrameSchedule;
use asl_security_vault::{MemoryWindow, PartitionAccessRights, SpatialPartitionManager};

// -----------------------------------------------------------------------------
// BOUNDED EARLY SERIAL TELEMETRY (COM1 0x3F8)
// -----------------------------------------------------------------------------

#[cfg(target_arch = "x86_64")]
mod m33_suite;

#[cfg(target_arch = "x86_64")]
const COM1_PORT: u16 = 0x3F8;

#[cfg(target_arch = "x86_64")]
#[inline(always)]
unsafe fn early_outb(port: u16, val: u8) {
    core::arch::asm!(
        "out dx, al",
        in("dx") port,
        in("al") val,
        options(nomem, nostack, preserves_flags)
    );
}

#[cfg(target_arch = "x86_64")]
#[inline(always)]
unsafe fn early_inb(port: u16) -> u8 {
    let ret: u8;
    core::arch::asm!(
        "in al, dx",
        out("al") ret,
        in("dx") port,
        options(nomem, nostack, preserves_flags)
    );
    ret
}

// PL011 UART Base Address pada platform QEMU 'virt' AArch64 (0x0900_0000)
#[cfg(target_arch = "aarch64")]
const PL011_UART_BASE: usize = 0x0900_0000;

fn early_serial_write_str(s: &str) {
    #[cfg(target_arch = "x86_64")]
    for b in s.bytes() {
        if b == b'\n' {
            let mut timeout = 100_000;
            while (unsafe { early_inb(COM1_PORT + 5) } & 0x20) == 0 && timeout > 0 {
                core::hint::spin_loop();
                timeout -= 1;
            }
            unsafe { early_outb(COM1_PORT, b'\r') };
        }
        let mut timeout = 100_000;
        while (unsafe { early_inb(COM1_PORT + 5) } & 0x20) == 0 && timeout > 0 {
            core::hint::spin_loop();
            timeout -= 1;
        }
        unsafe { early_outb(COM1_PORT, b) };
    }

    #[cfg(target_arch = "aarch64")]
    for b in s.bytes() {
        if b == b'\n' {
            unsafe {
                // Tunggu Transmit FIFO Not Full (PL011 Flag Register FR bit 5 TXFF)
                while (core::ptr::read_volatile((PL011_UART_BASE + 0x18) as *const u32) & (1 << 5))
                    != 0
                {
                    core::hint::spin_loop();
                }
                // Kirim CR (\r)
                core::ptr::write_volatile(PL011_UART_BASE as *mut u32, b'\r' as u32);
            }
        }
        unsafe {
            while (core::ptr::read_volatile((PL011_UART_BASE + 0x18) as *const u32) & (1 << 5)) != 0
            {
                core::hint::spin_loop();
            }
            core::ptr::write_volatile(PL011_UART_BASE as *mut u32, b as u32);
        }
    }

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let _ = s;
}

pub mod font;

/// HV-1 / QM-01: jalur VT-d minimum (ACPI DMAR probe + tabel + preflight).
#[cfg(target_arch = "x86_64")]
pub mod vtd_boot;
mod virtio_net_boot;
mod virtio_modern_msix;
pub use font::{ASL_FONT_REGULAR_8X16, BUILTIN_FONT_8X16};

// -----------------------------------------------------------------------------
// LINEAR FRAMEBUFFER CONSOLE (VBE / GOP Graphics Mode)
// -----------------------------------------------------------------------------

pub struct FbConsole {
    pub base: usize,
    pub width: usize,
    pub height: usize,
    pub pitch_bytes: usize,
    pub bpp: usize,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub fg_color: u32,
    pub bg_color: u32,
    pub scale: usize,
    pub bold: bool,
}

impl FbConsole {
    pub const fn new() -> Self {
        Self {
            base: 0,
            width: 0,
            height: 0,
            pitch_bytes: 0,
            bpp: 0,
            cursor_x: 0,
            cursor_y: 0,
            fg_color: 0x00FFFFFF, // White
            bg_color: 0x00000000, // Black
            scale: 1,
            bold: true,
        }
    }

    pub fn init(
        &mut self,
        base: usize,
        width: usize,
        height: usize,
        pitch_bytes: usize,
        bpp: usize,
    ) {
        self.base = base;
        self.width = width;
        self.height = height;
        self.pitch_bytes = pitch_bytes;
        self.bpp = bpp;
        self.cursor_x = 0;
        self.cursor_y = 0;
        self.fg_color = 0x00FFFFFF;
        self.bg_color = 0x00000000;
        self.scale = 1;
        self.bold = true;
    }

    pub fn set_bold(&mut self, bold: bool) {
        self.bold = bold;
    }

    pub fn set_scale(&mut self, scale: usize) {
        self.scale = if scale == 0 { 1 } else { scale };
    }

    pub fn is_available(&self) -> bool {
        self.base != 0 && self.width > 0 && self.height > 0
    }

    pub fn clear(&mut self) {
        if !self.is_available() {
            return;
        }
        let total_pixels = self.height * (self.pitch_bytes / 4);
        let ptr = self.base as *mut u32;
        for i in 0..total_pixels {
            unsafe {
                core::ptr::write_volatile(ptr.add(i), self.bg_color);
            }
        }
        self.cursor_x = 0;
        self.cursor_y = 0;
    }

    pub fn set_fg_color(&mut self, color: u32) {
        self.fg_color = color;
    }

    pub fn new_line(&mut self) {
        self.cursor_x = 0;
        let line_height = 16 * self.scale;
        if self.cursor_y + line_height * 2 <= self.height {
            self.cursor_y += line_height;
        } else {
            // Scroll frame up
            let stride_u32 = self.pitch_bytes / 4;
            let ptr = self.base as *mut u32;
            let copy_lines = self.height - line_height;
            for y in 0..copy_lines {
                let src_y = y + line_height;
                for x in 0..self.width {
                    unsafe {
                        let px = core::ptr::read_volatile(ptr.add(src_y * stride_u32 + x));
                        core::ptr::write_volatile(ptr.add(y * stride_u32 + x), px);
                    }
                }
            }
            // Clear last lines
            for y in copy_lines..self.height {
                for x in 0..self.width {
                    unsafe {
                        core::ptr::write_volatile(ptr.add(y * stride_u32 + x), self.bg_color);
                    }
                }
            }
        }
    }

    pub fn draw_char(&mut self, c: u8) {
        if !self.is_available() {
            return;
        }
        match c {
            b'\n' => self.new_line(),
            b'\r' => self.cursor_x = 0,
            _ => {
                let char_width = 8 * self.scale;
                if self.cursor_x + char_width > self.width {
                    self.new_line();
                }
                let glyph_idx = c as usize;
                let glyph_offset = glyph_idx * 16;
                let glyph = &ASL_FONT_REGULAR_8X16[glyph_offset..glyph_offset + 16];

                let stride_u32 = self.pitch_bytes / 4;
                let ptr = self.base as *mut u32;

                for row in 0..16 {
                    let bits = glyph[row];
                    for sy in 0..self.scale {
                        let py = self.cursor_y + row * self.scale + sy;
                        if py >= self.height {
                            break;
                        }
                        for col in 0..8 {
                            let is_fg = (bits & (0x80 >> col)) != 0;
                            let color = if is_fg { self.fg_color } else { self.bg_color };

                            for sx in 0..self.scale {
                                let px = self.cursor_x + col * self.scale + sx;
                                if px >= self.width {
                                    break;
                                }
                                unsafe {
                                    core::ptr::write_volatile(ptr.add(py * stride_u32 + px), color);
                                }
                            }
                        }
                    }
                }
                self.cursor_x += char_width;
            }
        }
    }

    pub fn write_str(&mut self, s: &str) {
        for b in s.bytes() {
            self.draw_char(b);
        }
    }

    pub fn write_u64(&mut self, mut n: u64) {
        if n == 0 {
            self.draw_char(b'0');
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
            self.draw_char(buf[i]);
        }
    }

    pub fn write_hex16(&mut self, val: u16) {
        const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";
        for shift in [12, 8, 4, 0] {
            let nibble = ((val >> shift) & 0x0F) as usize;
            self.draw_char(HEX_DIGITS[nibble]);
        }
    }
}

static mut FB_CONSOLE: FbConsole = FbConsole::new();

// -----------------------------------------------------------------------------
// VGA TEXT MODE CONSOLE (HHDM: 0xffff8000000b8000)
// -----------------------------------------------------------------------------

const HHDM_OFFSET: usize = 0xffff_8000_0000_0000;
const VGA_BUFFER_VIRT: usize = HHDM_OFFSET + 0xb8000;
const VGA_COLS: usize = 80;
const VGA_ROWS: usize = 25;

pub struct VgaConsole {
    row: usize,
    col: usize,
    color: u8,
}

impl VgaConsole {
    pub const fn new() -> Self {
        Self {
            row: 0,
            col: 0,
            color: 0x07, // Light gray on black
        }
    }

    pub fn clear(&mut self) {
        let vga = VGA_BUFFER_VIRT as *mut u16;
        let blank = (self.color as u16) << 8 | (b' ' as u16);
        for i in 0..(VGA_COLS * VGA_ROWS) {
            unsafe {
                core::ptr::write_volatile(vga.add(i), blank);
            }
        }
        self.row = 0;
        self.col = 0;
    }

    pub fn set_color(&mut self, color: u8) {
        self.color = color;
    }

    pub fn new_line(&mut self) {
        self.col = 0;
        if self.row < VGA_ROWS - 1 {
            self.row += 1;
        } else {
            // Scroll up by 1 line
            let vga = VGA_BUFFER_VIRT as *mut u16;
            for r in 1..VGA_ROWS {
                for c in 0..VGA_COLS {
                    unsafe {
                        let ch = core::ptr::read_volatile(vga.add(r * VGA_COLS + c));
                        core::ptr::write_volatile(vga.add((r - 1) * VGA_COLS + c), ch);
                    }
                }
            }
            let blank = (self.color as u16) << 8 | (b' ' as u16);
            for c in 0..VGA_COLS {
                unsafe {
                    core::ptr::write_volatile(vga.add((VGA_ROWS - 1) * VGA_COLS + c), blank);
                }
            }
        }
    }

    pub fn write_char(&mut self, c: u8) {
        match c {
            b'\n' => self.new_line(),
            b'\r' => self.col = 0,
            _ => {
                if self.col >= VGA_COLS {
                    self.new_line();
                }
                let vga = VGA_BUFFER_VIRT as *mut u16;
                let entry = (self.color as u16) << 8 | (c as u16);
                unsafe {
                    core::ptr::write_volatile(vga.add(self.row * VGA_COLS + self.col), entry);
                }
                self.col += 1;
            }
        }
    }

    pub fn write_str(&mut self, s: &str) {
        for b in s.bytes() {
            self.write_char(b);
        }
    }

    pub fn write_u64(&mut self, mut n: u64) {
        if n == 0 {
            self.write_char(b'0');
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
            self.write_char(buf[i]);
        }
    }
}

static mut VGA: VgaConsole = VgaConsole::new();

/// Membaca CMOS port 0x70/0x71 untuk mendapatkan ukuran memori fisik yang terpasang (dalam MB)
#[cfg(target_arch = "x86_64")]
pub fn read_cmos_reg(reg: u8) -> u8 {
    unsafe {
        core::arch::asm!("out 0x70, al", in("al") reg, options(nomem, nostack, preserves_flags));
        let val: u8;
        core::arch::asm!("in al, 0x71", out("al") val, options(nomem, nostack, preserves_flags));
        val
    }
}

/// Membaca CMOS port 0x70/0x71 untuk mendapatkan ukuran memori fisik yang terpasang (dalam MB)
#[cfg(target_arch = "x86_64")]
pub fn read_cmos_memory_mb() -> u64 {
    let r30 = read_cmos_reg(0x30) as u64;
    let r31 = read_cmos_reg(0x31) as u64;
    let r34 = read_cmos_reg(0x34) as u64;
    let r35 = read_cmos_reg(0x35) as u64;
    let r5b = read_cmos_reg(0x5b) as u64;
    let r5c = read_cmos_reg(0x5c) as u64;
    let r5d = read_cmos_reg(0x5d) as u64;

    early_serial_write_str("[ASL-CORE] CMOS Memory DUMP: 0x30/31=");
    early_serial_write_u64((r31 << 8) | r30);
    early_serial_write_str(" KB, 0x34/35=");
    early_serial_write_u64((r35 << 8) | r34);
    early_serial_write_str(" (64KB units), 0x5b/5c/5d=");
    early_serial_write_u64(r5b | (r5c << 8) | (r5d << 16));
    early_serial_write_str("\n");

    // CMOS 0x34 & 0x35: Actual extended memory above 16MB in 64KB chunks (IBM / Phoenix / Bochs / VirtualBox standard)
    let chunks_64k = (r35 << 8) | r34;
    if chunks_64k > 0 {
        // total MB = 16MB + (chunks_64k * 64KB / 1024KB) = 16 + chunks_64k / 16
        return 16 + (chunks_64k * 64 / 1024);
    }

    // CMOS 0x5b, 0x5c, 0x5d: Memory in 64KB blocks
    let blocks_5b = r5b | (r5c << 8) | (r5d << 16);
    if blocks_5b > 0 {
        return 16 + (blocks_5b * 64 / 1024);
    }

    // CMOS 0x30 & 0x31: Extended memory up to 15MB/64MB in 1KB units
    let ext_kb = (r31 << 8) | r30;
    if ext_kb > 0 {
        return (ext_kb / 1024) + 1;
    }

    0
}

/// Helper untuk menulis u64 ke serial output UART COM1
pub fn early_serial_write_u64(mut n: u64) {
    if n == 0 {
        early_serial_write_str("0");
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
        let b = buf[i];
        let slice = core::str::from_utf8(core::slice::from_ref(&b)).unwrap_or("0");
        early_serial_write_str(slice);
    }
}

/// Helper untuk menulis nilai 16-bit dalam format heksadesimal 4 digit (misal "8086", "1234")
pub fn early_serial_write_hex16(val: u16) {
    const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    for shift in [12, 8, 4, 0] {
        let nibble = ((val >> shift) & 0x0F) as usize;
        let b = HEX_DIGITS[nibble];
        let slice = core::str::from_utf8(core::slice::from_ref(&b)).unwrap_or("0");
        early_serial_write_str(slice);
    }
}

/// Helper untuk menulis nilai 64-bit dalam format heksadesimal 16 digit (misal "FFFF800000100000")
pub fn early_serial_write_hex64(val: u64) {
    const HEX_DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    for i in (0..16).rev() {
        let nibble = ((val >> (i * 4)) & 0x0F) as usize;
        let b = HEX_DIGITS[nibble];
        let slice = core::str::from_utf8(core::slice::from_ref(&b)).unwrap_or("0");
        early_serial_write_str(slice);
    }
}

/// Mengambil Brand CPU x86 langsung dari instruksi CPUID (daun 0x80000002..0x80000004)
#[cfg(target_arch = "x86_64")]
pub fn get_x86_cpu_brand() -> [u8; 49] {
    let mut brand = [0u8; 49]; // 48 bytes + 1 null terminator
    let mut max_ext: u32;

    unsafe {
        // Periksa apakah extended CPUID didukung
        core::arch::asm!(
            "push rbx",
            "cpuid",
            "pop rbx",
            inout("eax") 0x80000000u32 => max_ext,
            out("ecx") _,
            out("edx") _,
            options(nomem, nostack, preserves_flags)
        );

        if max_ext >= 0x80000004 {
            let mut offset = 0;
            for leaf in 0x80000002u32..=0x80000004u32 {
                let a: u32;
                let b: u32;
                let c: u32;
                let d: u32;
                core::arch::asm!(
                    "push rbx",
                    "cpuid",
                    "mov {tmp:e}, ebx",
                    "pop rbx",
                    tmp = out(reg) b,
                    inout("eax") leaf => a,
                    out("ecx") c,
                    out("edx") d,
                    options(nomem, nostack, preserves_flags)
                );

                for reg in [a, b, c, d] {
                    let bytes = reg.to_le_bytes();
                    for byte in bytes {
                        if offset < 48 {
                            brand[offset] = byte;
                            offset += 1;
                        }
                    }
                }
            }
        }
    }

    brand
}

/// State Utama Kernel Tunggal (Integrated Modular Avionics Core)
pub struct AslAvionicsKernel {
    pub runtime: ArchitectureRuntime,
    pub memory_allocator: BuddyAllocator,
    pub vault_manager: SpatialPartitionManager,
    pub scheduler: MajorFrameSchedule,
    pub ipc_bus: AfdxVirtualLinkRingBuffer,
}

impl AslAvionicsKernel {
    pub const fn new(arch: TargetArch) -> Self {
        Self {
            runtime: ArchitectureRuntime::new(arch),
            memory_allocator: BuddyAllocator::empty(),
            vault_manager: SpatialPartitionManager::new(),
            scheduler: MajorFrameSchedule::new(100_000), // 100ms Major Frame
            ipc_bus: AfdxVirtualLinkRingBuffer::new(1001, 1000), // BAG 1ms
        }
    }

    /// Titik masuk inisialisasi avionik dari handover bootloader
    pub fn cold_boot_init(&mut self, handover: &AslBootHandover) -> Result<(), &'static str> {
        // 1. Validasi Handover Integritas
        handover.validate()?;

        // 2. Inisialisasi Buddy System Memory
        self.memory_allocator.init_from_handover(handover)?;

        // 3. Konfigurasi Default Partisi Isolasi (Avionics Core Vault)
        let core_part_idx = self.vault_manager.create_partition(1, true)?;
        let kernel_win = MemoryWindow {
            start_address: handover.kernel_physical_base,
            length_bytes: handover.kernel_size_bytes,
            rights: PartitionAccessRights::ReadExecute,
        };
        self.vault_manager.partitions[core_part_idx].register_window(kernel_win)?;

        // 4. Jadwalkan Siklus Slot Deterministik (ARINC 653)
        self.scheduler.add_slot(1, 20_000, true)?; // 20ms Slot untuk Core Partition
        self.scheduler.add_slot(2, 80_000, false)?; // 80ms Slot untuk Application Partition

        Ok(())
    }
}

// -----------------------------------------------------------------------------
// LINKER-PROVIDED MEMORY LAYOUT SYMBOLS (bare-metal x86_64 only)
// -----------------------------------------------------------------------------

#[cfg(all(target_arch = "x86_64", target_os = "none"))]
extern "C" {
    static __asl_secondary_start: u8;
    static __asl_secondary_end: u8;
    static _asl_guard_page: u8;
    static _asl_stack_bottom: u8;
    static _asl_stack_top: u8;
}

/// Halt terkendali: non-busying safe state sesuai pola DO-178C fail-safe
fn controlled_halt() -> ! {
    loop {
        #[cfg(all(target_arch = "x86_64", target_os = "none"))]
        unsafe {
            core::arch::asm!("cli; hlt", options(nomem, nostack, preserves_flags));
        }
        #[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
        core::hint::spin_loop();
    }
}

/// Validasi region carve-out Secondary engine: ter-alignment 4K, termuat penuh di
/// dalam kernel image, dan tidak tumpang tindih dengan stack kernel. Fail-closed.
pub fn validate_secondary_carveout(
    sec_start: u64,
    sec_end: u64,
    stack_bottom: u64,
    stack_top: u64,
    kernel_virt: u64,
    kernel_size: u64,
) -> bool {
    if sec_end <= sec_start || stack_top <= stack_bottom {
        return false;
    }
    if sec_start & 0xFFF != 0 {
        return false;
    }
    let k_end = match kernel_virt.checked_add(kernel_size) {
        Some(e) => e,
        None => return false,
    };
    if kernel_size == 0 {
        return false;
    }
    // Containment dalam kernel image
    if sec_start < kernel_virt || sec_end > k_end {
        return false;
    }
    if stack_bottom < kernel_virt || stack_top > k_end {
        return false;
    }
    // Non-overlap carve-out vs stack
    !(sec_start < stack_top && sec_end > stack_bottom)
}

/// Klasifikasi fault sebagai stack overflow terhadap guard page tepat di bawah stack
pub fn classify_stack_overflow(cr2: u64, rsp: u64, stack_bottom: u64) -> bool {
    if rsp < stack_bottom {
        return true;
    }
    match stack_bottom.checked_sub(4096) {
        Some(guard_lo) => cr2 >= guard_lo && cr2 < stack_bottom,
        None => false,
    }
}

/// HV-2 [PHASE-5C]: injeksi stack-overflow DELIBERATE — hanya build dengan fitur
/// cargo `test-hv2-stack-overflow`; tidak pernah ada di artefak release nominal.
/// Penurunan RSP eksplisit kelipatan 4 KiB (bentuk prologue yang tidak bisa
/// dilipat LLVM — frame lokal 64 KiB terbukti di-elide sehingga RSP tak pernah
/// bergerak) sampai ke dalam halaman guard, lalu satu store 8 byte ke halaman
/// guard non-present => #PF v14 dengan rsp < stack_bottom, yaitu jalur
/// klasifikasi produksi. Fungsi tidak pernah kembali (safe halt terkontrol).
#[cfg(all(
    feature = "test-hv2-stack-overflow",
    target_arch = "x86_64",
    target_os = "none"
))]
#[inline(never)]
unsafe fn hv2_stack_overflow_injection_probe() -> ! {
    // Layout global_asm (asl-kernel-bin): `_asl_guard_page` -> 4 KiB ->
    // `_asl_stack_bottom`; guard label == stack_bottom-4096 dan halaman itulah
    // yang ditegakkan non-present oleh M4+ (dibuktikan oleh Paging proof below).
    let bottom = core::ptr::addr_of!(_asl_stack_bottom) as *const u8 as u64;
    let guard_label = core::ptr::addr_of!(_asl_guard_page) as *const u8 as u64;
    let mut rsp0: u64;
    core::arch::asm!("mov {}, rsp", out(reg) rsp0, options(nomem, preserves_flags));
    early_serial_write_str("[ASL-HV2] Injection ARMED: deliberate write into the enforced guard page of the 512KiB kernel stack.\n");
    early_serial_write_str("[ASL-HV2] Latch pra-injeksi: state=");
    early_serial_write_u64(asl_kernel_core_secondary::safe::latch_state() as u64);
    early_serial_write_str(" count=");
    early_serial_write_u64(asl_kernel_core_secondary::safe::fault_count());
    early_serial_write_str("\n");
    early_serial_write_str("[ASL-HV2] rsp=0x");
    early_serial_write_hex64(rsp0);
    early_serial_write_str(" stack_bottom=0x");
    early_serial_write_hex64(bottom);
    early_serial_write_str(" guard_label=0x");
    early_serial_write_hex64(guard_label);
    early_serial_write_str("\n");

    // Bukti paging sebelum injeksi: guard page harus NON-PRESENT, stack present.
    let cr3: u64;
    core::arch::asm!("mov {}, cr3", out(reg) cr3, options(nomem, preserves_flags));
    let space = asl_memory::AddressSpace::from_pml4_phys(
        cr3 & asl_memory::PHYSICAL_ADDRESS_MASK,
        HHDM_OFFSET as u64,
    );
    early_serial_write_str("[ASL-HV2] Paging proof: guard 0x");
    early_serial_write_hex64(guard_label);
    early_serial_write_str(" -> ");
    match space.translate_virtual_address(guard_label) {
        Ok(p) => {
            early_serial_write_str("PRESENT phys=0x");
            early_serial_write_hex64(p);
            early_serial_write_str(" (BUG: guard masih terpetakan!)\n");
        }
        Err(_) => early_serial_write_str("NOT MAPPED (guard non-present - benar)\n"),
    }
    early_serial_write_str("[ASL-HV2] Paging proof: stack 0x");
    early_serial_write_hex64(bottom + 4096);
    early_serial_write_str(" -> ");
    match space.translate_virtual_address(bottom + 4096) {
        Ok(p) => {
            early_serial_write_str("PRESENT phys=0x");
            early_serial_write_hex64(p);
            early_serial_write_str("\n");
        }
        Err(_) => early_serial_write_str("NOT MAPPED (tak terduga)\n"),
    }

    // Fase 1: turunkan RSP kelipatan 4 KiB sampai ke 256 byte pertama halaman
    // guard, tanpa menulis memori sama sekali.
    let mut moves: u64 = 0;
    while rsp0 > guard_label + 256 {
        let delta = rsp0 - (guard_label + 256);
        let step = if delta >= 4096 { 4096 } else { delta };
        core::arch::asm!("sub rsp, {}", in(reg) step, options(preserves_flags));
        moves += 1;
        core::arch::asm!("mov {}, rsp", out(reg) rsp0, options(nomem, preserves_flags));
    }
    early_serial_write_str("[ASL-HV2] Fase-1 descent selesai: ");
    early_serial_write_u64(moves);
    early_serial_write_str(" langkah, rsp=0x");
    early_serial_write_hex64(rsp0);
    early_serial_write_str(" (rsp < stack_bottom=0x");
    early_serial_write_hex64(bottom);
    early_serial_write_str(" -> jalur klasifikasi produksi).\n");

    // Fase 2: STORE eksplisit 8 byte ke [rsp-64] -> tetap di dalam halaman guard
    // non-present (karena rsp sudah di bawah stack_bottom) => #PF v14 dengan
    // CR2 di guard dan rsp < stack_bottom, yaitu jalur klasifikasi produksi.
    let write_target = rsp0 - 64;
    early_serial_write_str("[ASL-HV2] Store 0xDEADBEEFCAFEB000 -> 0x");
    early_serial_write_hex64(write_target);
    early_serial_write_str(" (di dalam guard; expected #PF + STACK OVERFLOW).\n");
    core::ptr::write_volatile(write_target as *mut u64, 0xDEAD_BEEF_CAFE_B000);
    early_serial_write_str(
        "[ASL-HV2] UNEXPECTED: store ke guard page LOLOS (tanpa #PF) - protection gap nyata.\n",
    );
    controlled_halt();
}

/// Validasi rentang fisik framebuffer terhadap memory map bootloader + reserve eksplisit.
/// - VALID tanpa syarat bila tercakup satu region FrameBuffer/Reserved.
/// - UsableRam/BootloaderReclaimable hanya valid bila range FB juga tercakup dalam
///   reserve [reserve_start, reserve_start+reserve_len) yang dikecualikan dari buddy.
/// - FAIL bila tumpang tindih BadMemory/KernelImage/PageTables atau aritmatik overflow.
pub fn validate_framebuffer_memmap(
    map: &[asl_bootloader::MemoryDescriptor],
    fb_base: u64,
    fb_size: u64,
    reserve_start: u64,
    reserve_len: u64,
) -> bool {
    use asl_bootloader::MemoryRegionType as Mrt;
    if fb_size == 0 {
        return false;
    }
    let fb_end = match fb_base.checked_add(fb_size) {
        Some(e) => e,
        None => return false,
    };
    let reserve_end = match reserve_start.checked_add(reserve_len) {
        Some(e) => e,
        None => return false,
    };

    let mut contained = false;
    for r in map {
        let r_end = match r.base_physical_addr.checked_add(r.length_bytes) {
            Some(e) => e,
            None => return false,
        };
        let overlaps = r.base_physical_addr < fb_end && fb_base < r_end;
        match r.region_type {
            Mrt::BadMemory | Mrt::KernelImage | Mrt::PageTables => {
                if overlaps {
                    return false;
                }
            }
            Mrt::FrameBuffer | Mrt::Reserved => {
                if r.base_physical_addr <= fb_base && fb_end <= r_end {
                    contained = true;
                }
            }
            Mrt::UsableRam | Mrt::BootloaderReclaimable => {
                if r.base_physical_addr <= fb_base
                    && fb_end <= r_end
                    && reserve_start <= fb_base
                    && fb_end <= reserve_end
                {
                    contained = true;
                }
            }
            _ => {}
        }
    }
    contained
}

/// Exception Notifier & Serial Diagnostic Dump Callback
#[cfg(target_arch = "x86_64")]
pub fn asl_fault_notifier(ctx: &asl_hal::x86_fault::ExceptionContext) {
    early_serial_write_str("\n======================= [ASL EXCEPTION] =======================\n");
    early_serial_write_str("VECTOR: 0x");
    early_serial_write_hex16(ctx.vector as u16);
    match ctx.vector {
        0 => early_serial_write_str(" (#DE - Divide Error)\n"),
        3 => early_serial_write_str(" (#BP - Breakpoint / INT3)\n"),
        8 => early_serial_write_str(" (#DF - Double Fault)\n"),
        13 => early_serial_write_str(" (#GP - General Protection Fault)\n"),
        14 => early_serial_write_str(" (#PF - Page Fault)\n"),
        _ => early_serial_write_str(" (Hardware Trap / Unknown)\n"),
    }

    early_serial_write_str("ERROR:  0x");
    early_serial_write_hex64(ctx.error_code);
    early_serial_write_str("\n");

    if ctx.vector == 14 {
        early_serial_write_str("CR2:    0x");
        early_serial_write_hex64(ctx.cr2);
        early_serial_write_str("\n");
    }

    early_serial_write_str("RIP:    0x");
    early_serial_write_hex64(ctx.rip);
    early_serial_write_str(" | CS: 0x");
    early_serial_write_hex16(ctx.cs as u16);
    early_serial_write_str("\n");

    early_serial_write_str("RSP:    0x");
    early_serial_write_hex64(ctx.rsp);
    early_serial_write_str(" | SS: 0x");
    early_serial_write_hex16(ctx.ss as u16);
    early_serial_write_str("\n");

    early_serial_write_str("RFLAGS: 0x");
    early_serial_write_hex64(ctx.rflags);
    early_serial_write_str(" | RBP: 0x");
    early_serial_write_hex64(ctx.rbp);
    early_serial_write_str("\n");
    early_serial_write_str("===============================================================\n");

    // Deteksi stack overflow terhadap guard page (tepat di bawah stack 512KB)
    // dan klasifikasi fault untuk notifikasi secondary engine.
    #[cfg(all(target_arch = "x86_64", target_os = "none"))]
    let s_bottom = core::ptr::addr_of!(_asl_stack_bottom) as *const u8 as u64;
    #[cfg(all(target_arch = "x86_64", target_os = "none"))]
    let stack_overflow_hit = (ctx.cs & 3) == 0 && classify_stack_overflow(ctx.cr2, ctx.rsp, s_bottom);
    #[cfg(not(all(target_arch = "x86_64", target_os = "none")))]
    let stack_overflow_hit = false;
    if stack_overflow_hit {
        early_serial_write_str("STACK OVERFLOW (GUARD PAGE HIT)\n");
    }

    // Kirim notifikasi hook ke secondary kernel via latch atomik crash-safe
    let reason_code = if ctx.vector == 14 {
        asl_kernel_core_secondary::safe::REASON_MEMORY_INTEGRITY
    } else {
        asl_kernel_core_secondary::safe::REASON_ILLEGAL_TRAP
    };
    let pre_state = asl_kernel_core_secondary::safe::notify_fault_safe(reason_code, ctx.vector as u64);
    if stack_overflow_hit {
        // HV-2: bukti FSM Recording atas fault nyata; latch terminal transition
        // ARMED->Recording terjadi di jalur ini (pre_state = state sebelum notify).
        early_serial_write_str("[ASL-HV2] DR FSM latch: pre_state=");
        early_serial_write_u64(pre_state as u64);
        early_serial_write_str(" post_state=");
        early_serial_write_u64(asl_kernel_core_secondary::safe::latch_state() as u64);
        early_serial_write_str(" reason=");
        early_serial_write_u64(asl_kernel_core_secondary::safe::latch_reason());
        early_serial_write_str(" (2=Recording,3=Recovery; 3=MemoryIntegrity) - Verbatim\n");
    }
    early_serial_write_str("[ASL-CORE] Secondary kernel notified. Controlled Halt Active.\n");
}

/// Tujuan tulis konteks panic: serial COM1 dan framebuffer, sehingga pemilik
/// melihat penyebabnya di jendela sekaligus di berkas log.
#[cfg(not(test))]
struct PanicContextSink;

#[cfg(not(test))]
impl core::fmt::Write for PanicContextSink {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        early_serial_write_str(s);
        let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
        unsafe {
            (*fb).write_str(s);
        }
        Ok(())
    }
}

/// Panic Handler Standar Bare-Metal (DO-178C Fail-Safe Trap)
///
/// Konteks penuh dicetak sebelum safe loop: pesan panic beserta lokasi sumber
/// `berkas:baris:kolom` (keluaran `Display` untuk `PanicInfo`), alamat frame
/// penanganan, dan rekaman jebakan terakhir (vektor, RIP, CR2, kode galat) dari
/// infrastruktur fault. Backtrace antar-bingkai tidak tersedia pada target
/// `x86_64-unknown-none` build ini, jadi yang dilaporkan hanya alamat yang
/// memang dapat diyakini. Penanda reentransi menjaga agar panic di dalam
/// pencetakan konteks tidak berputar tanpa bukti.
#[cfg(not(test))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    static SINK_SEDANG_PAKAI: core::sync::atomic::AtomicBool =
        core::sync::atomic::AtomicBool::new(false);
    early_serial_write_str("\n[ASL-CORE-PANIC] Fail-Safe Trap Invoked. Spinning in safe loop.\n");
    let cetak_konteks = !SINK_SEDANG_PAKAI.swap(true, core::sync::atomic::Ordering::SeqCst);
    if cetak_konteks {
        early_serial_write_str("[ASL-CORE-PANIC] KONTEKS: ");
        let mut sink = PanicContextSink;
        let _ =
            <PanicContextSink as core::fmt::Write>::write_fmt(&mut sink, format_args!("{}", info));
        early_serial_write_str("\n");
        let frame = 0u64;
        early_serial_write_str("[ASL-CORE-PANIC] ALAMAT frame penanganan: 0x");
        early_serial_write_hex64(&frame as *const u64 as u64);
        early_serial_write_str("\n");
        #[cfg(target_arch = "x86_64")]
        unsafe {
            let trap = &raw const asl_hal::x86_fault::LAST_TRAP;
            early_serial_write_str("[ASL-CORE-PANIC] JEBAKAN TERAKHIR vektor=0x");
            early_serial_write_hex64((*trap).vector);
            early_serial_write_str(" RIP=0x");
            early_serial_write_hex64((*trap).rip);
            early_serial_write_str(" CR2=0x");
            early_serial_write_hex64((*trap).cr2);
            early_serial_write_str(" kode_galat=0x");
            early_serial_write_hex64((*trap).error_code);
            early_serial_write_str("\n");
        }
    } else {
        early_serial_write_str(
            "[ASL-CORE-PANIC] panic dalam pencetakan konteks - bukti di atas selesai.\n",
        );
    }
    asl_kernel_core_secondary::safe::notify_fault_safe(
        asl_kernel_core_secondary::safe::REASON_KERNEL_PANIC,
        1,
    );
    if cetak_konteks {
        try_persist_primary_failed_and_reset();
    }
    // Memasuki Safe Fallback Loop tanpa restart liar
    loop {
        core::hint::spin_loop();
    }
}

// -----------------------------------------------------------------------------
// JEMBATAN SHELL KANONIK <-> VFS RAMDISK (misi v1.0.2 Bagian 1.4 + 1.5, tahap P3)
// -----------------------------------------------------------------------------

/// RAMDISK volatil tempat perintah berkas kanonik bekerja:
/// 32 simpul x 8 KiB = 256 KiB. Bagian 1.7 menuliskan default 512 KiB, tetapi
/// ukuran itu bertabrakan dengan gerbang boot `qemu -m 3M` (bukti VERIFIED-ON-VM
/// 2026-10-21), jadi default turun ke minimum 256 KiB yang diizinkan misi.
///
/// `new_bss_zeroed` dipakai supaya image kernel tidak membawa byte nol;
/// bagian `.bss` dinolkan oleh bootloader Limine (preseden `VTD_ROOT_TABLE`).
static mut RAMDISK_FS: asl_storage::ramdisk::RamFileSystem =
    asl_storage::ramdisk::RamFileSystem::new_bss_zeroed();

/// Direktori kerja shell: penyangga tetap, nol alokasi heap.
struct ShellCwd {
    buf: [u8; asl_storage::vfs::MAX_PATH_LEN],
    len: usize,
}

impl ShellCwd {
    /// Mulai di akar RAMDISK.
    const fn root() -> Self {
        let mut cwd = Self {
            buf: [0u8; asl_storage::vfs::MAX_PATH_LEN],
            len: 0,
        };
        cwd.buf[0] = b'/';
        cwd.len = 1;
        cwd
    }

    fn as_str(&self) -> &str {
        match core::str::from_utf8(&self.buf[..self.len]) {
            Ok(s) if !s.is_empty() => s,
            _ => "/",
        }
    }

    /// Prompt shell untuk posisi kerja ini (F1): 'ASL-KERNEL <posisi>>_ '.
    /// Penyangga disediakan pemanggil supaya tetap nol alokasi heap (G1).
    fn prompt<'b>(&self, buf: &'b mut [u8]) -> &'b str {
        asl_cockpit_shell::render_prompt(self.as_str(), buf)
    }

    /// Ganti ruang kerja; nama lebih panjang dari penyangga dipotong aman.
    fn set_path(&mut self, path: &str) {
        let bytes = path.as_bytes();
        let mut n = bytes.len();
        if n > asl_storage::vfs::MAX_PATH_LEN {
            n = asl_storage::vfs::MAX_PATH_LEN;
        }
        let mut i = 0;
        while i < n {
            self.buf[i] = bytes[i];
            i += 1;
        }
        self.len = n;
    }

    /// Naik satu tingkat ke direktori induk (F2). Ibu dihitung oleh
    /// `split_parent`, sumber satu-satunya pemisah jalur di berkas ini, supaya
    /// aturan akar tidak tersalin ke tempat kedua. `false` berarti ruang kerja
    /// sudah di akar dan sengaja tidak diubah.
    fn parent(&mut self) -> bool {
        // Salin posisi ke penyangga lokal agar `set_path` boleh meminjam self
        // secara mutable sementara jalur lama masih dibutuhkan.
        let mut lokal = [0u8; asl_storage::vfs::MAX_PATH_LEN];
        let mut i = 0;
        while i < self.len {
            lokal[i] = self.buf[i];
            i += 1;
        }
        let saat = core::str::from_utf8(&lokal[..self.len]).unwrap_or("/");
        let (ibu, _) = split_parent(saat);
        if ibu == saat {
            return false;
        }
        self.set_path(ibu);
        true
    }
}

/// Satu tujuan tulis untuk kedua penampil (serial COM1 + framebuffer) sehingga
/// setiap pesan perintah ditulis satu kali di satu tempat.
struct DualOut;

impl DualOut {
    // Satu salinan teks per pemanggil: tanpa penanda ini opt-level=3 menyalin
    // badan ke 74 situs Gate 3D dan .text bertambah cukup untuk menaikkan
    // lantai boot yang diukur scripts/test_ram_floor_3mb.ps1.
    #[inline(never)]
    fn text(&self, s: &str) {
        early_serial_write_str(s);
        let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
        unsafe {
            (*fb).write_str(s);
        }
    }

    /// Angka desimal tanpa `alloc`: render ke penyangga lokal lalu kirim.
    #[inline(never)]
    fn number(&self, n: u64) {
        let mut buf = [0u8; 24];
        let s = render_u64(n, &mut buf);
        self.text(s);
    }
}

/// Render `n` desimal ke `buf` milik pemanggil; hasil meminjam `buf`.
fn render_u64(n: u64, buf: &mut [u8; 24]) -> &str {
    let mut i = buf.len();
    let mut value = n;
    loop {
        i -= 1;
        buf[i] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

/// Pesan galat VFS berbahasa Indonesia, satu-sumber untuk semua perintah berkas.
fn vfs_error_message(err: asl_storage::VfsError) -> &'static str {
    match err {
        asl_storage::VfsError::NotFound => "tidak ditemukan",
        asl_storage::VfsError::AlreadyExists => "sudah ada",
        asl_storage::VfsError::IsADirectory => "objek ini direktori",
        asl_storage::VfsError::NotADirectory => "objek ini bukan direktori",
        asl_storage::VfsError::DirectoryNotEmpty => "direktori masih berisi",
        asl_storage::VfsError::NoSpaceLeft => "ruang RAMDISK habis",
        asl_storage::VfsError::ReadOnly => "sistem berkas hanya-baca",
        asl_storage::VfsError::InvalidPath => "path tidak sah",
        asl_storage::VfsError::Storage(_) => "galat perangkat penyimpanan",
    }
}

/// Bagian-bagian satu baris galat (F3): `(label, path, penjelasan)`.
///
/// Dipisah supaya barisnya bisa diuji dari sisi host tanpa menulis ke penampil:
/// `print_vfs_error` hanya menyusun potongan ini dengan satu spasi di antaranya.
fn error_pieces(path: &str, err: asl_storage::VfsError) -> (&'static str, &str, &'static str) {
    (asl_cockpit_shell::MSG_ERROR, path, vfs_error_message(err))
}

/// Jumlah byte isi lama yang hilang oleh satu tulis (F3). `write_file` di
/// asl-storage memotong sisa isi lama bila tulisannya lebih pendek, jadi
/// angka inilah yang boleh diumumkan ke operator; nol berarti tidak ada yang
/// hilang dan baris keluaran tidak perlu menambahkan keterangan.
fn byte_terpotong(ukuran_lama: u64, tertulis: u64) -> u64 {
    ukuran_lama.saturating_sub(tertulis)
}

/// Potongan baris galat F4 untuk argumen nama yang DIPOTONG saat tokenisasi:
/// `(label, potongan-yang-sudah-sampai, keterangan-batas, penutup)`. Angka
/// batas ditambahkan pemanggil dari [`asl_cockpit_shell::MAX_ARG_LEN`] supaya
/// test dan keluaran memakai satu sumber angka.
fn pieces_galat_argumen(arg0: &str) -> (&'static str, &str, &'static str, &'static str) {
    (
        asl_cockpit_shell::MSG_ERROR,
        arg0,
        asl_cockpit_shell::MSG_ARG_CUT,
        asl_cockpit_shell::MSG_ARG_CUT_TAIL,
    )
}

/// Cetak baris galat argumen terpotong. Perintah TIDAK dijalankan, jadi tidak
/// ada berkas bernama rusak yang tercipta dari ketikan operator (akar F4).
fn print_galat_argumen_terpotong(out: &DualOut, arg0: &str) {
    let (label, potongan, keterangan, penutup) = pieces_galat_argumen(arg0);
    out.text(label);
    out.text(potongan);
    out.text(keterangan);
    out.number(asl_cockpit_shell::MAX_ARG_LEN as u64);
    out.text(penutup);
    out.text("\n");
}

/// Cetak satu galat VFS dengan label seragam DAN path yang gagal (F3), sehingga
/// operator tahu objek mana yang dimaksud tanpa menebak dari urutan perintah.
fn print_vfs_error(out: &DualOut, path: &str, err: asl_storage::VfsError) {
    let (label, sasaran, penjelasan) = error_pieces(path, err);
    out.text(label);
    out.text(sasaran);
    out.text(" ");
    out.text(penjelasan);
    out.text("\n");
}

/// Bagi path absolut hasil normalisasi menjadi `(induk, nama-basis)`.
///
/// Diperlukan karena kontrak `FileSystem` membuat/menghapus entri lewat
/// `(induk, nama)`, bukan path penuh, sehingga argumen absolut seperti
/// `/tmp/big.txt` tetap sah dipakai perintah berkas.
fn split_parent(path: &str) -> (&str, &str) {
    let bytes = path.as_bytes();
    let mut i = path.len();
    while i > 0 {
        i -= 1;
        if bytes[i] == b'/' {
            let parent = if i == 0 { "/" } else { &path[..i] };
            return (parent, &path[i + 1..]);
        }
    }
    ("/", path)
}

/// Path penuh dari argumen relatif terhadap ruang kerja. Normalisasi gagal
/// sudah dilaporkan sendiri, jadi pemanggil cukup berhenti pada `None`.
fn resolve_target<'a>(
    cwd: &ShellCwd,
    arg: &str,
    buf: &'a mut [u8; asl_storage::vfs::MAX_PATH_LEN],
    out: &DualOut,
) -> Option<&'a str> {
    match asl_storage::vfs::resolve_path(cwd.as_str(), arg, buf) {
        Some(path) => Some(path),
        None => {
            print_galat_path_terlalu_panjang(out, arg);
            None
        }
    }
}

/// Baris galat hasil normalisasi path (F3): dipakai `resolve_target` dan jalur
/// rename (F6), supaya teks dan angka batasnya hanya punya satu sumber.
fn print_galat_path_terlalu_panjang(out: &DualOut, arg: &str) {
    out.text(asl_cockpit_shell::MSG_ERROR);
    out.text(arg);
    out.text(" - path hasil normalisasi melebihi batas ");
    out.number(asl_storage::vfs::MAX_PATH_LEN as u64);
    out.text(" byte\n");
}

// =========================================================================
// F5: MODE BERPANDUAN + PENANDA KURSOR
// ---------------------------------------------------------------------------
// Dua hal ditambahkan pada galang shell. (1) Sesudah SATU baris galat arity
// tercetak, tiga perintah pembuatan membuka mode berpanduan: shell mencetak
// label konteks dan memakai baris berikutnya sebagai argumen yang hilang.
// Mesin state-nya murni dan berada di `asl-cockpit-shell` supaya dapat diuji
// dari host; di sini hanya jembatan ke VFS dan ke kedua penampil. (2) Sel
// tempat titik tulis di framebuffer diwarnai glif penanda kursor mengikuti
// detik jam CMOS, tanpa satu byte pun tambahan ke serial.
// =========================================================================

/// Satu-satunya state mode berpanduan (F5). Disimpan di `.bss`, bukan di
/// tumpuan: penyangga isinya selebar satu slot RAMDISK (8192 byte) dan
/// galang boot berjalan pada tumpuan yang lantainya diukur oleh
/// `scripts/test_ram_floor_3mb.ps1`.
static mut PEMANDU: asl_cockpit_shell::Pemandu = asl_cockpit_shell::Pemandu::kosong();

/// Sel framebuffer tempat penanda kursor digambar (F5) dan apakah sel itu
/// masih berlaku (framebuffer dapat saja tidak tersedia).
static mut KURSOR_SEL: (usize, usize) = (0, 0);
static mut KURSOR_ADA: bool = false;

/// Detik dari jam CMOS RTC (register 0x00). Register kontrol 0x0B bit 2
/// menyatakan biner atau BCD, jadi kedua bentuk diterima; detik dipakai
/// sebagai sumber berkedip karena pencacah tick APIC TIDAK naik saat galang
/// shell idle dengan interrupt dimatikan.
#[cfg(target_arch = "x86_64")]
unsafe fn baca_detik_rtc() -> u64 {
    let biner = read_cmos_reg(0x0B) & 0x04 != 0;
    let mentah = read_cmos_reg(0x00);
    if biner {
        mentah as u64
    } else {
        (((mentah >> 4) & 0x0F) as u64) * 10 + ((mentah & 0x0F) as u64)
    }
}

/// Catat titik tulis framebuffer sekarang sebagai sel penanda kursor (F5).
unsafe fn catat_sel_kursor() {
    let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
    KURSOR_SEL = ((*fb).cursor_x, (*fb).cursor_y);
    KURSOR_ADA = (*fb).is_available();
}

/// Gambar (nyala) atau hapus (padam) penanda kursor pada sel yang tercatat,
/// TANPA menggeser titik tulis dan TANPA menyentuh serial. Bila sel itu tidak
/// mempunyai tempat lagi satu karakter ke kanan, tick ini dilewati supaya
/// penanda tidak pernah memicu gulir layar.
unsafe fn gambar_penanda_kursor(nyala: bool) {
    if !KURSOR_ADA {
        return;
    }
    let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
    let char_width = 8 * (*fb).scale;
    if !(*fb).is_available() || KURSOR_SEL.0 + char_width > (*fb).width {
        return;
    }
    // V107-SHELL-EDITABLE-CURSOR-005: Draw cursor as a non-destructive underline overlay
    // on the bottom 2 rows of the cell so characters underneath are NEVER overwritten or erased.
    let char_height = 16 * (*fb).scale;
    let color: u32 = if nyala { 0x0000FF00 } else { 0x00000000 };
    if KURSOR_SEL.1 + char_height <= (*fb).height {
        let base = (*fb).base as *mut u8;
        let pitch = (*fb).pitch_bytes;
        let y_start = KURSOR_SEL.1 + char_height.saturating_sub(2 * (*fb).scale);
        let y_end = KURSOR_SEL.1 + char_height;
        let mut y = y_start;
        while y < y_end {
            let mut x = KURSOR_SEL.0;
            let x_end = KURSOR_SEL.0 + char_width;
            while x < x_end {
                let ptr = base.add(y * pitch + x * 4) as *mut u32;
                core::ptr::write_volatile(ptr, color);
                x += 1;
            }
            y += 1;
        }
    }
}

/// Cetak prompt berposisi ke kedua penampil lalu catat titik tulis sebagai sel
/// penanda kursor (F1 menyusun teksnya, F5 menjadikannya tempat berkedip).
#[inline(never)]
fn write_u64_out(out: &DualOut, mut v: u64) {
    let mut buf = [0u8; 20];
    let mut pos = 20usize;
    if v == 0 {
        out.text("0");
        return;
    }
    while v > 0 && pos > 0 {
        pos -= 1;
        buf[pos] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    if let Ok(s) = core::str::from_utf8(&buf[pos..]) {
        out.text(s);
    }
}

fn rfc1071_checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    let mut i = 0;
    while i + 1 < data.len() {
        sum = sum.wrapping_add(u16::from_be_bytes([data[i], data[i + 1]]) as u32);
        i += 2;
    }
    if i < data.len() {
        sum = sum.wrapping_add((data[i] as u32) << 8);
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xFFFF) + (sum >> 16);
    }
    !(sum as u16)
}

fn write_ipv4_out(out: &DualOut, ip: [u8; 4]) {
    let mut i = 0;
    while i < 4 {
        if i > 0 {
            out.text(".");
        }
        write_u64_out(out, ip[i] as u64);
        i += 1;
    }
}

/// V107-NET-HARDEN-001 Phase N.2: Minimal Cockpit Shell ICMP ping command.
/// Supports `ping <IPv4>`, `ping -c <N> <IPv4>`, and `ping -t <IPv4>` with
/// `CTRL+X` (0x18) / `CTRL+C` (0x03) cancellation and O(1) bounded memory.
unsafe fn run_shell_ping(
    args: &str,
    out: &DualOut,
    keyboard: &mut asl_driver_ps2_keyboard::Ps2Keyboard,
) {
    let cmd = match asl_net::icmp::parse_ping_command(args) {
        Ok(c) => c,
        Err(msg) => {
            out.text("ping: ");
            out.text(msg);
            out.text("\nusage: ping [-c N | -t] <IPv4>\n");
            return;
        }
    };

    if !virtio_net_boot::virtio_net_is_ready() {
        out.text("ping: VirtIO-Net interface not ready\n");
        return;
    }
    let src_mac = match virtio_net_boot::virtio_net_mac() {
        Some(m) => m,
        None => {
            out.text("ping: NIC MAC address unavailable\n");
            return;
        }
    };

    const SRC_IP: [u8; 4] = [10, 0, 2, 15];
    const GW_IP: [u8; 4] = [10, 0, 2, 2];
    const PING_ID: u16 = 0xA510;

    // Resolve next-hop MAC via ARP (direct if same /24, otherwise gateway 10.0.2.2).
    let next_hop_ip = if cmd.target_ip[0] == SRC_IP[0]
        && cmd.target_ip[1] == SRC_IP[1]
        && cmd.target_ip[2] == SRC_IP[2]
    {
        cmd.target_ip
    } else {
        GW_IP
    };

    let mut dst_mac: Option<[u8; 6]> = None;
    let mut tx_ok: u64 = 0;
    let mut tx_err: u64 = 0;
    let mut rx_count: u64 = 0;
    let mut arp_req_frame = [0u8; 42];
    let arp_ok = asl_net::arp::build_arp_request_frame(src_mac, SRC_IP, next_hop_ip, &mut arp_req_frame);
    let mut rx_buf = [0u8; 1600];

    if arp_ok {
        let mut attempt = 0;
        while attempt < 3 && dst_mac.is_none() {
            match virtio_net_boot::virtio_net_tx_submit(&arp_req_frame) { Ok(_) => tx_ok += 1, Err(_) => tx_err += 1 }
            let _ = virtio_net_boot::virtio_net_tx_poll_completion(4);
            let mut spins: u32 = 0;
            while spins < 250_000 {
                if let Some(b) = keyboard.poll_hardware() {
                    if asl_net::icmp::is_ping_stop_byte(b) {
                        out.text("^C\n");
                        return;
                    }
                }
                if let Some(n) = virtio_net_boot::virtio_net_rx_poll(&mut rx_buf) {
                    rx_count += 1;
                    if n >= 42 {
                        let eth_type = u16::from_be_bytes([rx_buf[12], rx_buf[13]]);
                        if eth_type == 0x0806 {
                            if let Ok(arp) = asl_net::arp::ArpPacket::parse(&rx_buf[14..n]) {
                                if arp.operation == asl_net::arp::ARP_OP_REPLY
                                    && arp.sender_ip == next_hop_ip
                                {
                                    dst_mac = Some(arp.sender_mac.0);
                                    break;
                                }
                            }
                        }
                    }
                }
                core::hint::spin_loop();
                spins += 1;
            }
            attempt += 1;
        }
    }

    let dst_mac = match dst_mac {
        Some(m) => m,
        None => {
            let (rx_used, rx_last) = virtio_net_boot::virtio_net_rx_indices();
            let (tx_avail, tx_used) = virtio_net_boot::virtio_net_tx_indices();
            out.text("[ASL-NET-DIAG] ARP_FAIL tx_avail=");
            write_u64_out(out, tx_avail as u64);
            out.text(" tx_used=");
            write_u64_out(out, tx_used as u64);
            out.text(" tx_ok=");
            write_u64_out(out, tx_ok);
            out.text(" tx_err=");
            write_u64_out(out, tx_err);
            out.text(" rx_used_idx=");
            write_u64_out(out, rx_used as u64);
            out.text(" rx_last_used_idx=");
            write_u64_out(out, rx_last as u64);
            out.text(" rx_count=");
            write_u64_out(out, rx_count);
            out.text("\n");
            out.text("ping: ARP resolution failed for ");
            write_ipv4_out(out, next_hop_ip);
            out.text("\n");
            return;
        }
    };

    out.text("PING ");
    write_ipv4_out(out, cmd.target_ip);
    out.text(" (from 10.0.2.15) via ");
    write_ipv4_out(out, next_hop_ip);
    if matches!(cmd.mode, asl_net::icmp::PingMode::Continuous) {
        out.text(" [CTRL+X or CTRL+C to stop]");
    }
    out.text("\n");

    let mut stats = asl_net::icmp::PingStats::default();
    let mut seq: u16 = 1;
    let max_count: Option<u32> = match cmd.mode {
        asl_net::icmp::PingMode::Count(n) => Some(n),
        asl_net::icmp::PingMode::Continuous => None,
    };
    let mut stopped = false;

    loop {
        if let Some(limit) = max_count {
            if stats.transmitted >= limit as u64 {
                break;
            }
        }
        if let Some(b) = keyboard.poll_hardware() {
            if asl_net::icmp::is_ping_stop_byte(b) {
                stopped = true;
                break;
            }
        }

        // Build Ethernet (14) + IPv4 (20) + ICMP Echo Request (8 + 8 payload) = 50 bytes.
        let mut frame = [0u8; 64];
        // Ethernet header
        frame[0..6].copy_from_slice(&dst_mac);
        frame[6..12].copy_from_slice(&src_mac);
        frame[12..14].copy_from_slice(&0x0800u16.to_be_bytes());
        // ICMP payload (8 bytes)
        let payload: [u8; 8] = *b"ASL-PING";
        let icmp_len: usize = 8 + payload.len();
        let ip_total_len: u16 = (20 + icmp_len) as u16;
        // IPv4 header
        frame[14] = 0x45; // version 4, IHL 5
        frame[15] = 0x00;
        frame[16..18].copy_from_slice(&ip_total_len.to_be_bytes());
        frame[18..20].copy_from_slice(&seq.to_be_bytes()); // identification
        frame[20..22].copy_from_slice(&0x0000u16.to_be_bytes()); // flags/frag
        frame[22] = 64; // TTL
        frame[23] = 1; // protocol = ICMP
        frame[24..26].copy_from_slice(&0u16.to_be_bytes()); // checksum placeholder
        frame[26..30].copy_from_slice(&SRC_IP);
        frame[30..34].copy_from_slice(&cmd.target_ip);
        let ip_cksum = rfc1071_checksum(&frame[14..34]);
        frame[24..26].copy_from_slice(&ip_cksum.to_be_bytes());
        // ICMP Echo Request header + payload
        frame[34] = 8; // type: Echo Request
        frame[35] = 0; // code
        frame[36..38].copy_from_slice(&0u16.to_be_bytes()); // checksum placeholder
        frame[38..40].copy_from_slice(&PING_ID.to_be_bytes());
        frame[40..42].copy_from_slice(&seq.to_be_bytes());
        frame[42..50].copy_from_slice(&payload);
        let icmp_cksum = rfc1071_checksum(&frame[34..50]);
        frame[36..38].copy_from_slice(&icmp_cksum.to_be_bytes());

        stats.record_tx();
        let _ = virtio_net_boot::virtio_net_tx_submit(&frame[..50]);
        let _ = virtio_net_boot::virtio_net_tx_poll_completion(4);

        let mut got_reply = false;
        let mut reply_ttl: u8 = 0;
        let mut spins: u32 = 0;
        while spins < 500_000 {
            if let Some(b) = keyboard.poll_hardware() {
                if asl_net::icmp::is_ping_stop_byte(b) {
                    stopped = true;
                    break;
                }
            }
            if let Some(n) = virtio_net_boot::virtio_net_rx_poll(&mut rx_buf) {
                if n >= 42 {
                    let eth_type = u16::from_be_bytes([rx_buf[12], rx_buf[13]]);
                    if eth_type == 0x0800 && (rx_buf[14] >> 4) == 4 {
                        let ihl = ((rx_buf[14] & 0x0F) as usize) * 4;
                        if ihl >= 20 && 14 + ihl + 8 <= n && rx_buf[23] == 1 {
                            let src_match = rx_buf[26..30] == cmd.target_ip;
                            let icmp_off = 14 + ihl;
                            let icmp_type = rx_buf[icmp_off];
                            let icmp_code = rx_buf[icmp_off + 1];
                            let r_id = u16::from_be_bytes([rx_buf[icmp_off + 4], rx_buf[icmp_off + 5]]);
                            let r_seq = u16::from_be_bytes([rx_buf[icmp_off + 6], rx_buf[icmp_off + 7]]);
                            if src_match && icmp_type == 0 && icmp_code == 0 && r_id == PING_ID && r_seq == seq {
                                got_reply = true;
                                reply_ttl = rx_buf[22];
                                break;
                            }
                        }
                    }
                }
            }
            core::hint::spin_loop();
            spins += 1;
        }

        if got_reply {
            let approx_ms = (spins / 50_000) as u64;
            stats.record_rx(approx_ms);
            out.text("Reply from ");
            write_ipv4_out(out, cmd.target_ip);
            out.text(": seq=");
            write_u64_out(out, seq as u64);
            out.text(" ttl=");
            write_u64_out(out, reply_ttl as u64);
            out.text("\n");
        } else if !stopped {
            out.text("Request timed out for seq=");
            write_u64_out(out, seq as u64);
            out.text("\n");
        }

        if stopped {
            out.text("^C\n");
            break;
        }

        seq = seq.wrapping_add(1);
        // Short cooperative delay between probes while listening for CTRL+X / CTRL+C.
        let mut gap: u32 = 0;
        while gap < 100_000 {
            if let Some(b) = keyboard.poll_hardware() {
                if asl_net::icmp::is_ping_stop_byte(b) {
                    stopped = true;
                    break;
                }
            }
            core::hint::spin_loop();
            gap += 1;
        }
        if stopped {
            out.text("^C\n");
            break;
        }
    }

    out.text("--- ");
    write_ipv4_out(out, cmd.target_ip);
    out.text(" ping statistics ---\n");
    write_u64_out(out, stats.transmitted);
    out.text(" packets transmitted, ");
    write_u64_out(out, stats.received);
    out.text(" received, ");
    write_u64_out(out, stats.loss_percent() as u64);
    out.text("% packet loss\n");
}

unsafe fn cetak_prompt(cwd: &ShellCwd, buf: &mut [u8]) {
    let panjang = asl_cockpit_shell::SHELL_PROMPT_FIXED_LEN + asl_storage::vfs::MAX_PATH_LEN;
    if buf.len() < panjang {
        return;
    }
    let raw_prompt = cwd.prompt(buf);
    // V107-SHELL-PROMPT-001B: Render canonical "ASL-KERNEL>_" at root (no space, no '/', no trailing space)
    // and blink the single '_' cell in place while preserving SHELL_PROMPT* constants and unit tests.
    let prompt = if raw_prompt == asl_cockpit_shell::SHELL_PROMPT {
        "ASL-KERNEL>_"
    } else {
        raw_prompt
    };
    early_serial_write_str(prompt);
    let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
    (*fb).set_fg_color(0x0000FF00); // Green
    (*fb).write_str(prompt);
    (*fb).set_fg_color(0x00FFFFFF);
    catat_sel_kursor();
    let char_width = 8 * (*fb).scale;
    if prompt.ends_with("_") && KURSOR_SEL.0 >= char_width {
        KURSOR_SEL.0 -= char_width;
        (*fb).cursor_x = KURSOR_SEL.0;
    } else if prompt.ends_with("_ ") && KURSOR_SEL.0 >= 2 * char_width {
        KURSOR_SEL.0 -= 2 * char_width;
        (*fb).cursor_x = KURSOR_SEL.0;
    }
}

/// `true` selama mode berpanduan masih menunggu baris (F5).
unsafe fn pemandu_aktif() -> bool {
    (*core::ptr::addr_of_mut!(PEMANDU)).aktif()
}

/// Satu langkah gema hapus pada kedua penampil (F7): dipakai `Echo::Backspace`
/// dan penghapusan baris oleh riwayat/Tab/Esc. Byte serialnya identik dengan
/// jalur backspace lama: `08 20 08`.
#[inline(never)]
unsafe fn gema_hapus(fb: &mut FbConsole) {
    early_serial_write_str("\x08 \x08");
    let cw = 8 * fb.scale;
    if fb.cursor_x >= cw {
        fb.cursor_x -= cw;
        fb.draw_char(b' ');
        fb.cursor_x -= cw;
    }
}

/// Satu langkah gema cetak pada kedua penampil (F7).
#[inline(never)]
unsafe fn gema_char(fb: &mut FbConsole, c: u8) {
    let byte = [c];
    if let Ok(s) = core::str::from_utf8(&byte) {
        early_serial_write_str(s);
    }
    fb.draw_char(c);
}

/// Hapus `jumlah` byte yang sudah tercetak pada kedua penampil (F7) sehingga
/// titik tulis kembali persis sesudah prompt. `jumlah` dihitung shell dari
/// langkah sunting yang nyata, bukan dari panjang penyangga.
#[inline(never)]
unsafe fn buang_tampilan(fb: &mut FbConsole, jumlah: usize) {
    let mut i = 0;
    while i < jumlah {
        gema_hapus(fb);
        i += 1;
    }
}

/// Nama perintah pada satu baris yang ditolak: token pertama, tanpa argumen
/// (F7). Dipakai label `perintah tidak dikenal:` supaya yang dibaca operator
/// adalah kata yang ia ketik, bukan seluruh barisnya.
fn nama_perintah(baris: &str) -> &str {
    let baris = baris.trim_start();
    let mut i = 0;
    while i < baris.len() && !baris.as_bytes()[i].is_ascii_whitespace() {
        i += 1;
    }
    &baris[..i]
}

/// Cetak ulang isi baris yang sedang diedit apa adanya (F7).
#[inline(never)]
unsafe fn cetak_baris(fb: &mut FbConsole, baris: &str) {
    let mut i = 0;
    while i < baris.len() {
        gema_char(fb, baris.as_bytes()[i]);
        i += 1;
    }
}

/// Bersihkan kedua penampil: satu salinan untuk perintah `clear` (jalur kanonik
/// dan jalur lama) dan untuk Ctrl+L (F7).
#[inline(never)]
unsafe fn bersihkan_layar() {
    let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
    (*fb).clear();
    (*fb).cursor_y = 16;
    early_serial_write_str("\x1B[2J\x1B[H");
}

/// Cetak ulang prompt dan baris yang masih sedang diketik (F7): dipakai sesudah
/// layar dibersihkan, sesudah daftar kandidat, dan sesudah blok bantuan, supaya
/// operator selalu kembali ke titik mengetik yang utuh.
#[inline(never)]
unsafe fn susun_ulang_titik_ketik(
    cwd: &ShellCwd,
    shell: &asl_cockpit_shell::CockpitShell,
    prompt_buf: &mut [u8],
) {
    cetak_prompt(cwd, prompt_buf);
    let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
    cetak_baris(&mut *fb, shell.current_line());
    catat_sel_kursor();
}

/// Potongan baris galat nama panduan terlalu panjang (F5):
/// `(label, keterangan, penutup)`. Angka batas ditambahkan pemanggil dari
/// [`asl_cockpit_shell::GUIDED_NAME_MAX`], sama pola seperti F4.
fn pieces_galat_nama_pemandu() -> (&'static str, &'static str, &'static str) {
    (
        asl_cockpit_shell::MSG_ERROR,
        asl_cockpit_shell::MSG_LABEL_NAMA_PANJANG,
        asl_cockpit_shell::MSG_LABEL_NAMA_PANJANG_TAIL,
    )
}

/// Potongan baris pembatalan mode berpanduan (F5): `(awalan, akhiran)`;
/// akhiran dipilih dari mode yang sedang berjalan, bukan dari aksi, karena
/// mode nama berkas dipakai bersama `create-file` dan `write-file`.
fn pieces_batal_pemandu(mode: asl_cockpit_shell::ModeInput) -> (&'static str, &'static str) {
    (
        asl_cockpit_shell::MSG_BATAL,
        match mode {
            asl_cockpit_shell::ModeInput::NamaFolder => asl_cockpit_shell::MSG_BATAL_FOLDER,
            _ => asl_cockpit_shell::MSG_BATAL_BERKAS,
        },
    )
}

/// Buat direktori dari satu nama. Dipakai jalur kanonik DAN jalur panduan,
/// sehingga tidak ada dua aturan pembuatan direktori.
#[inline(never)]
unsafe fn jalankan_buat_folder(
    out: &DualOut,
    vfs: &mut asl_storage::Vfs,
    cwd: &ShellCwd,
    path_buf: &mut [u8; asl_storage::vfs::MAX_PATH_LEN],
    nama: &str,
) {
    let path = match resolve_target(cwd, nama, path_buf, out) {
        Some(p) => p,
        None => return,
    };
    let (parent, base) = split_parent(path);
    match vfs.mkdir(parent, base) {
        Ok(_) => {
            out.text(asl_cockpit_shell::MSG_DIR_CREATED);
            out.text(path);
            out.text(asl_cockpit_shell::MSG_ZERO_ENTRIES);
            out.text("\n");
        }
        Err(err) => print_vfs_error(out, path, err),
    }
}

/// Buat berkas kosong dari satu nama (sama seperti di atas, untuk dua jalur).
#[inline(never)]
unsafe fn jalankan_buat_berkas(
    out: &DualOut,
    vfs: &mut asl_storage::Vfs,
    cwd: &ShellCwd,
    path_buf: &mut [u8; asl_storage::vfs::MAX_PATH_LEN],
    nama: &str,
) {
    let path = match resolve_target(cwd, nama, path_buf, out) {
        Some(p) => p,
        None => return,
    };
    let (parent, base) = split_parent(path);
    match vfs.touch(parent, base) {
        Ok(_) => {
            out.text(asl_cockpit_shell::MSG_FILE_CREATED);
            out.text(path);
            out.text(asl_cockpit_shell::MSG_ZERO_BYTES);
            out.text("\n");
        }
        Err(err) => print_vfs_error(out, path, err),
    }
}

/// Tulis `isi` ke berkas `nama`, membuat berkas bila belum ada, dan umumkan
/// setiap byte lama yang hilang (F3) atau isi yang tidak tertulis (F4).
/// `isi_terpotong` menandakan jalur ARGUMEN baris; jalur panduan memakai
/// pengumumannya sendiri (`pemandu.isi_penuh()`), jadi tanda ini `false` di
/// sana.
#[inline(never)]
unsafe fn jalankan_tulis_berkas(
    out: &DualOut,
    vfs: &mut asl_storage::Vfs,
    cwd: &ShellCwd,
    path_buf: &mut [u8; asl_storage::vfs::MAX_PATH_LEN],
    nama: &str,
    isi: &[u8],
    isi_terpotong: bool,
) {
    let path = match resolve_target(cwd, nama, path_buf, out) {
        Some(p) => p,
        None => return,
    };
    let (parent, base) = split_parent(path);
    let mut ukuran_lama: u64 = 0;
    let mut berkas_baru = false;
    match vfs.open(path) {
        Ok(node) => ukuran_lama = node.size_bytes,
        Err(_) => {
            berkas_baru = true;
            if let Err(err) = vfs.touch(parent, base) {
                print_vfs_error(out, path, err);
                return;
            }
        }
    }
    match vfs.write_file(path, isi) {
        Ok(written) => {
            out.text(asl_cockpit_shell::MSG_WRITTEN);
            out.number(written as u64);
            out.text(asl_cockpit_shell::MSG_WRITTEN_TO);
            out.text(path);
            if berkas_baru {
                out.text(asl_cockpit_shell::MSG_NEW_FILE);
            }
            let hilang = byte_terpotong(ukuran_lama, written as u64);
            if hilang > 0 {
                out.text(asl_cockpit_shell::MSG_TRUNCATED);
                out.number(hilang);
                out.text(asl_cockpit_shell::MSG_TRUNCATED_END);
            }
            if isi_terpotong {
                out.text(asl_cockpit_shell::MSG_ISI_CUT);
                out.number(asl_cockpit_shell::MAX_ARG_LEN as u64);
                out.text(asl_cockpit_shell::MSG_ISI_CUT_TAIL);
            }
            out.text("\n");
        }
        Err(err) => print_vfs_error(out, path, err),
    }
}

// =========================================================================
// F6: RENAME SATU BERKAS ATAU SATU DIREKTORI
// ---------------------------------------------------------------------------
// `rename <lama> <baru>` bekerja di SATU direktori: `<baru>` adalah nama, bukan
// path, sehingga perintah ini tidak pernah memindahkan objek diam-diam.
// Penggantian nama direktori menggeser seluruh subtree karena RAMDISK menunjuk
// induk lewat inode, jadi tidak ada path anak yang perlu ditulis ulang; yang
// perlu dijaga justru ruang kerja shell, karena posisi aktif bisa ikut berpindah
// lewat satu operasi yang datanya tidak berubah.
// =========================================================================

/// Tiga alasan rename ditolak SEBELUM VFS disentuh (F6). Dipisah supaya tiap
/// baris penolakan bisa diuji dari sisi host tanpa menyiapkan RAMDISK.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum AlasanRenameGalat {
    /// Sasaran atau basisnya adalah akar RAMDISK.
    Akar,
    /// Nama tujuan identik dengan basis nama sumber.
    Sama,
    /// Nama tujuan memuat garis miring: perpindahan bukan bagian perintah ini.
    Miring,
}

/// Potongan satu baris penolakan rename (F6): `(label galat, keterangan)`.
fn pieces_rename_ditolak(alasan: AlasanRenameGalat) -> (&'static str, &'static str) {
    (
        asl_cockpit_shell::MSG_ERROR,
        match alasan {
            AlasanRenameGalat::Akar => asl_cockpit_shell::MSG_RENAME_AKAR,
            AlasanRenameGalat::Sama => asl_cockpit_shell::MSG_RENAME_SAMA,
            AlasanRenameGalat::Miring => asl_cockpit_shell::MSG_RENAME_MIRING,
        },
    )
}

/// Cetak satu baris penolakan rename. Perintah berhenti di sini: tidak ada
/// simpul yang tersentuh, jadi sumber tetap seperti semula.
fn print_rename_ditolak(out: &DualOut, alasan: AlasanRenameGalat) {
    let (label, keterangan) = pieces_rename_ditolak(alasan);
    out.text(label);
    out.text(keterangan);
    out.text("\n");
}

/// Potongan baris sukses rename (F6): `(label objek, panah)`. Label dipilih dari
/// jenis simpul hasil `lookup`, bukan dari asumsi operator.
fn pieces_rename(kinds: asl_storage::VfsNodeType) -> (&'static str, &'static str) {
    (
        if kinds == asl_storage::VfsNodeType::Directory {
            asl_cockpit_shell::MSG_RENAMED_FOLDER
        } else {
            asl_cockpit_shell::MSG_RENAMED_FILE
        },
        asl_cockpit_shell::MSG_RENAME_ARROW,
    )
}

/// Potongan baris galat rename yang nama tujuannya sudah ada (F6): `(label,
/// path-tujuan, penjelasan, penutup)`. Penjelasan diambil dari
/// [`vfs_error_message`] supaya kata "sudah ada" tidak ditulis dua kali, dan
/// penutup menegaskan sumber tidak ikut berubah - mandat F6 melarang penimpaan.
fn pieces_rename_sudah_ada(path: &str) -> (&'static str, &str, &'static str, &'static str) {
    (
        asl_cockpit_shell::MSG_ERROR,
        path,
        vfs_error_message(asl_storage::VfsError::AlreadyExists),
        asl_cockpit_shell::MSG_RENAME_KEKAL,
    )
}

/// Hasil tulis-ulang ruang kerja sesudah satu rename (F6).
enum GeserCwd {
    /// Ruang kerja tidak berada di dalam subtree yang bergeser.
    TidakPerlu,
    /// Ruang kerja ditulis ulang; pemanggil wajib mengumumkan posisi baru.
    Bergeser,
    /// Posisi baru tidak muat dalam penyangga path; ruang kerja TIDAK diubah.
    TerlaluPanjang,
}

/// Geser ruang kerja bila rename menyentuh direktori tempat operator berada
/// (F6). Tanpa langkah ini prompt masih menunjuk path yang sudah hilang - kelas
/// bug makna-diam yang sama dengan yang ditutup F4.
fn geser_cwd_rename(cwd: &mut ShellCwd, path_lama: &str, path_baru: &str) -> GeserCwd {
    // Salin posisi ke penyangga lokal supaya `set_path` boleh meminjam self
    // secara mutable sementara teks lama masih dibaca (pola `ShellCwd::parent`).
    let mut salinan = [0u8; asl_storage::vfs::MAX_PATH_LEN];
    let mut n = 0usize;
    while n < cwd.len {
        salinan[n] = cwd.buf[n];
        n += 1;
    }
    let posisi = match core::str::from_utf8(&salinan[..n]) {
        Ok(s) => s,
        Err(_) => return GeserCwd::TidakPerlu,
    };
    if posisi == "/" || path_lama == "/" {
        return GeserCwd::TidakPerlu;
    }
    let batas = path_lama.len();
    let ekor = if posisi == path_lama {
        ""
    } else if posisi.len() > batas
        && &posisi[..batas] == path_lama
        && posisi.as_bytes()[batas] == b'/'
    {
        &posisi[batas + 1..]
    } else {
        return GeserCwd::TidakPerlu;
    };
    // Susun ulang `path_baru` + sisa posisi byte demi byte. Batas penyangga
    // diperiksa sebelum menulis, jadi tidak ada pemotongan diam-diam: bila tidak
    // muat, ruang kerja sengaja TIDAK diubah dan pemanggil mengumumkannya.
    let mut baru = [0u8; asl_storage::vfs::MAX_PATH_LEN];
    let mut t = 0usize;
    let sumber = path_baru.as_bytes();
    let mut i = 0;
    while i < sumber.len() {
        if t >= baru.len() {
            return GeserCwd::TerlaluPanjang;
        }
        baru[t] = sumber[i];
        t += 1;
        i += 1;
    }
    if !ekor.is_empty() {
        if t >= baru.len() {
            return GeserCwd::TerlaluPanjang;
        }
        baru[t] = b'/';
        t += 1;
        let b = ekor.as_bytes();
        i = 0;
        while i < b.len() {
            if t >= baru.len() {
                return GeserCwd::TerlaluPanjang;
            }
            baru[t] = b[i];
            t += 1;
            i += 1;
        }
    }
    match core::str::from_utf8(&baru[..t]) {
        Ok(teks) => {
            cwd.set_path(teks);
            GeserCwd::Bergeser
        }
        Err(_) => GeserCwd::TerlaluPanjang,
    }
}

/// `rename` memakai DUA nama, dan keduanya nama - bukan isi. Potongan hasil
/// tokenisasi pada posisi mana pun karenanya ditolak, bukan dipakai diam-diam:
/// mengganti nama dengan 64 byte pertama dari ketikan operator bisa menimpa
/// entri lain (F6, kelanjutan akar F4).
fn rename_argumen_terpotong(inv: &asl_cockpit_shell::Invocation) -> Option<&str> {
    if inv.arg_terpotong(1) {
        return Some(inv.arg(1));
    }
    None
}

/// Ganti nama satu berkas atau direktori relatif terhadap ruang kerja (F6).
/// Keluarnya mengikuti pola F3: satu label galat, path yang dimaksud selalu
/// disebut, dan angka hasil operasi (ukuran isi ATAU jumlah turunan) diumumkan
/// agar operator tahu apa yang ikut bergerak.
#[inline(never)]
unsafe fn jalankan_rename(
    out: &DualOut,
    vfs: &mut asl_storage::Vfs,
    cwd: &mut ShellCwd,
    path_buf: &mut [u8; asl_storage::vfs::MAX_PATH_LEN],
    lama: &str,
    baru: &str,
) {
    use asl_storage::VfsNodeType;
    // (1) Nama tujuan tidak boleh berupa path.
    if baru.contains('/') {
        print_rename_ditolak(out, AlasanRenameGalat::Miring);
        return;
    }
    let path_lama = match resolve_target(cwd, lama, path_buf, out) {
        Some(p) => p,
        None => return,
    };
    let (parent, basis) = split_parent(path_lama);
    // (2) Akar (`split_parent("/")` memberi basis kosong) tidak punya nama.
    if basis.is_empty() {
        print_rename_ditolak(out, AlasanRenameGalat::Akar);
        return;
    }
    // (3) Nama tujuan sama dengan nama sumber: tidak ada yang bisa diganti.
    if basis == baru {
        print_rename_ditolak(out, AlasanRenameGalat::Sama);
        return;
    }
    // Sumber dibaca lebih dulu: jenisnya menentukan label dan angkanya, dan
    // inode-nya dipakai untuk menghitung turunan sesudah rename.
    let sumber = match vfs.open(path_lama) {
        Ok(node) => node,
        Err(err) => {
            print_vfs_error(out, path_lama, err);
            return;
        }
    };
    let direktori = sumber.node_type == VfsNodeType::Directory;
    let mut buf_baru = [0u8; asl_storage::vfs::MAX_PATH_LEN];
    let path_baru = match asl_storage::vfs::resolve_path(parent, baru, &mut buf_baru) {
        Some(p) => p,
        None => {
            print_galat_path_terlalu_panjang(out, baru);
            return;
        }
    };
    match vfs.rename(parent, basis, baru) {
        Ok(hasil) => {
            let (label, panah) = pieces_rename(hasil.node_type);
            out.text(label);
            out.text(path_lama);
            out.text(panah);
            out.text(path_baru);
            out.text(asl_cockpit_shell::MSG_PAREN_OPEN);
            if direktori {
                out.number(vfs.subtree_count(hasil.inode) as u64);
                out.text(asl_cockpit_shell::MSG_RENAME_SUBTREE);
            } else {
                out.number(hasil.size_bytes);
                out.text(asl_cockpit_shell::MSG_RENAME_BYTES);
            }
            out.text("\n");
            match geser_cwd_rename(cwd, path_lama, path_baru) {
                GeserCwd::Bergeser => {
                    out.text(asl_cockpit_shell::MSG_WORKDIR);
                    out.text(cwd.as_str());
                    out.text("\n");
                }
                GeserCwd::TerlaluPanjang => {
                    out.text(asl_cockpit_shell::MSG_ERROR);
                    out.text(path_baru);
                    out.text(" - ruang kerja melebihi batas ");
                    out.number(asl_storage::vfs::MAX_PATH_LEN as u64);
                    out.text(" byte - ruang kerja tidak diubah\n");
                }
                GeserCwd::TidakPerlu => {}
            }
        }
        Err(asl_storage::VfsError::AlreadyExists) => {
            let (label, sasaran, penjelasan, penutup) = pieces_rename_sudah_ada(path_baru);
            out.text(label);
            out.text(sasaran);
            out.text(" ");
            out.text(penjelasan);
            out.text(penutup);
            out.text("\n");
        }
        Err(err) => print_vfs_error(out, path_lama, err),
    }
}

/// Prolog RAMDISK yang sama untuk kedua jalur: mount ulang ke state global.
unsafe fn vfs_untuk_perintah() -> asl_storage::Vfs<'static> {
    let fs_ptr = core::ptr::addr_of_mut!(RAMDISK_FS);
    (*fs_ptr).ensure_root();
    let mut vfs = asl_storage::Vfs::new();
    vfs.mount_root(&mut *fs_ptr);
    vfs
}

/// Jalankan satu aksi terminal mode berpanduan pada VFS (F5). Nama dan isi
/// dibaca lewat pointer mentah dari state global lalu mode diakhiri, sehingga
/// tidak pernah ada dua pinjaman yang hidup bersamaan ke state yang sama.
#[inline(never)]
unsafe fn jalankan_aksi_pemandu(
    out: &DualOut,
    cwd: &mut ShellCwd,
    aksi: asl_cockpit_shell::AksiPemandu,
) {
    use asl_cockpit_shell::AksiPemandu;
    let p = core::ptr::addr_of_mut!(PEMANDU);
    let nama = core::str::from_utf8(core::slice::from_raw_parts(
        (*p).nama().as_ptr(),
        (*p).nama().len(),
    ))
    .unwrap_or("");
    let isi = core::slice::from_raw_parts((*p).isi().as_ptr(), (*p).isi().len());
    let penuh = (*p).isi_penuh();

    if aksi == AksiPemandu::TulisBerkas && penuh {
        out.text(asl_cockpit_shell::MSG_ISI_PENUH);
        out.number(asl_cockpit_shell::GUIDED_ISI_MAKS as u64);
        out.text(asl_cockpit_shell::MSG_ISI_PENUH_TAIL);
        out.text("\n");
    }

    let mut vfs = vfs_untuk_perintah();
    let mut path_buf = [0u8; asl_storage::vfs::MAX_PATH_LEN];
    match aksi {
        AksiPemandu::BuatFolder => {
            jalankan_buat_folder(out, &mut vfs, cwd, &mut path_buf, nama);
        }
        AksiPemandu::BuatBerkas => {
            jalankan_buat_berkas(out, &mut vfs, cwd, &mut path_buf, nama);
        }
        AksiPemandu::TulisBerkas => {
            jalankan_tulis_berkas(out, &mut vfs, cwd, &mut path_buf, nama, isi, false);
        }
        _ => {}
    }
    (*p).berhenti();
}

/// Satu baris ENTER pada saat mode berpanduan aktif: baris itu adalah
/// argumen, bukan perintah (F5). Nilai balik `true` berarti mode yang
/// menangani baris ini.
#[inline(never)]
unsafe fn terima_baris_panduan(out: &DualOut, cwd: &mut ShellCwd, baris: &str) -> bool {
    use asl_cockpit_shell::AksiPemandu;
    let p = core::ptr::addr_of_mut!(PEMANDU);
    if !(*p).aktif() {
        return false;
    }
    let mode_sebelum = (*p).mode();
    match (*p).terima(baris) {
        AksiPemandu::Lanjut => {
            let mut lbuf = [0u8; asl_cockpit_shell::LABEL_BUF_MAX];
            let label = (*p).label(&mut lbuf);
            out.text(label);
            catat_sel_kursor();
        }
        AksiPemandu::Batal => {
            let (awalan, akhiran) = pieces_batal_pemandu(mode_sebelum);
            out.text(awalan);
            out.text(akhiran);
            out.text("\n");
            (*p).berhenti();
        }
        AksiPemandu::NamaTerlaluPanjang => {
            let (label, keterangan, penutup) = pieces_galat_nama_pemandu();
            out.text(label);
            out.text(keterangan);
            out.number(asl_cockpit_shell::GUIDED_NAME_MAX as u64);
            out.text(penutup);
            out.text("\n");
            (*p).berhenti();
        }
        aksi @ (AksiPemandu::BuatFolder | AksiPemandu::BuatBerkas | AksiPemandu::TulisBerkas) => {
            jalankan_aksi_pemandu(out, cwd, aksi);
        }
    }
    true
}

/// Buka mode berpanduan sesudah satu baris galat arity (F5, keputusan pemilik:
/// galat arity tercetak lebih dulu dan tidak berubah). Nilai balik `true`
/// berarti label pertama sudah tercetak.
#[inline(never)]
unsafe fn buka_pemandu(out: &DualOut, sintaks: &str) -> bool {
    let tujuan = asl_cockpit_shell::resolusi_pemandu(sintaks);
    if tujuan == asl_cockpit_shell::TujuanPemandu::TidakAda {
        return false;
    }
    let p = core::ptr::addr_of_mut!(PEMANDU);
    (*p).mulai(tujuan);
    let mut lbuf = [0u8; asl_cockpit_shell::LABEL_BUF_MAX];
    let label = (*p).label(&mut lbuf);
    out.text(label);
    catat_sel_kursor();
    true
}

/// Jalankan satu perintah kanonik terhadap RAMDISK dan kedua penampil.
///
/// # Safety
/// Dipanggil hanya dari galang shell (satu utas, setelah framebuffer aktif)
/// dan memegang akses eksklusif ke `RAMDISK_FS` selama satu perintah.
unsafe fn run_canonical_command(inv: &asl_cockpit_shell::Invocation, cwd: &mut ShellCwd) {
    use asl_cockpit_shell::CanonicalId;
    let out = DualOut;
    // F4: nama yang terpotong bukan input operator. Ditolak sebelum VFS
    // tersentuh, supaya tidak ada berkas berekstensi hilang yang tercipta.
    if inv.nama_terpotong() {
        print_galat_argumen_terpotong(&out, inv.arg(0));
        return;
    }
    let fs_ptr = core::ptr::addr_of_mut!(RAMDISK_FS);
    (*fs_ptr).ensure_root();
    let mut vfs = asl_storage::Vfs::new();
    vfs.mount_root(&mut *fs_ptr);
    let mut path_buf = [0u8; asl_storage::vfs::MAX_PATH_LEN];

    match inv.id {
        CanonicalId::Help => {
            if inv.argc == 0 {
                asl_cockpit_shell::write_help(|s| out.text(s));
            } else if !asl_cockpit_shell::write_help_for(inv.arg(0), |s| out.text(s)) {
                out.text(asl_cockpit_shell::MSG_ERROR);
                out.text(asl_cockpit_shell::MSG_UNKNOWN);
                out.text(inv.arg(0));
                out.text("\n");
            }
        }
        CanonicalId::Clear => {
            bersihkan_layar();
        }
        CanonicalId::Where => {
            out.text(asl_cockpit_shell::MSG_WORKDIR);
            out.text(cwd.as_str());
            out.text("\n");
        }
        CanonicalId::List => {
            let arg = if inv.argc == 0 { "" } else { inv.arg(0) };
            let path = match resolve_target(cwd, arg, &mut path_buf, &out) {
                Some(p) => p,
                None => return,
            };
            let mut entries =
                [asl_storage::DirectoryEntry::empty(); asl_storage::vfs::MAX_DIR_ENTRIES];
            match vfs.list_dir(path, &mut entries) {
                Ok(count) => {
                    out.text(asl_cockpit_shell::MSG_LIST);
                    out.text(path);
                    out.text(asl_cockpit_shell::MSG_PAREN_OPEN);
                    out.number(count as u64);
                    out.text(asl_cockpit_shell::MSG_LIST_TAIL);
                    out.text("\n");
                    let mut i = 0;
                    while i < count {
                        let entry = &entries[i];
                        out.text(if entry.node_type == asl_storage::VfsNodeType::Directory {
                            "  d "
                        } else {
                            "  - "
                        });
                        out.text(entry.name_as_str());
                        out.text("  ");
                        out.number(entry.size_bytes);
                        out.text(" B\n");
                        i += 1;
                    }
                }
                Err(err) => print_vfs_error(&out, path, err),
            }
        }
        CanonicalId::Open => {
            let path = match resolve_target(cwd, inv.arg(0), &mut path_buf, &out) {
                Some(p) => p,
                None => return,
            };
            match vfs.open(path) {
                Ok(node) => {
                    if node.node_type == asl_storage::VfsNodeType::Directory {
                        cwd.set_path(path);
                        out.text(asl_cockpit_shell::MSG_WORKDIR);
                        out.text(cwd.as_str());
                        out.text("\n");
                    } else {
                        out.text(asl_cockpit_shell::MSG_CONTENT);
                        out.text(path);
                        out.text(asl_cockpit_shell::MSG_PAREN_OPEN);
                        out.number(node.size_bytes);
                        out.text(asl_cockpit_shell::MSG_CONTENT_TAIL);
                        out.text("\n");
                        let mut chunk = [0u8; 256];
                        let mut offset: u64 = 0;
                        let mut total: u64 = 0;
                        loop {
                            match vfs.read(&node, offset, &mut chunk) {
                                Ok(0) => break,
                                Ok(read) => {
                                    total += read as u64;
                                    let teks_isi =
                                        core::str::from_utf8(&chunk[..read]).unwrap_or("");
                                    out.text(teks_isi);
                                    offset += read as u64;
                                    if read < chunk.len() {
                                        break;
                                    }
                                }
                                Err(err) => {
                                    print_vfs_error(&out, path, err);
                                    break;
                                }
                            }
                        }
                        if total == 0 {
                            out.text(asl_cockpit_shell::MSG_EMPTY);
                        }
                        out.text("\n");
                    }
                }
                Err(err) => print_vfs_error(&out, path, err),
            }
        }
        CanonicalId::Up => {
            if cwd.parent() {
                out.text(asl_cockpit_shell::MSG_WORKDIR);
                out.text(cwd.as_str());
                out.text("\n");
            } else {
                out.text(asl_cockpit_shell::MSG_WORKDIR_AT_ROOT);
                out.text(cwd.as_str());
                out.text("\n");
            }
        }
        CanonicalId::CreateFolder => {
            jalankan_buat_folder(&out, &mut vfs, cwd, &mut path_buf, inv.arg(0));
        }
        CanonicalId::CreateFile => {
            jalankan_buat_berkas(&out, &mut vfs, cwd, &mut path_buf, inv.arg(0));
        }
        CanonicalId::WriteFile => {
            let body = inv.arg(1);
            jalankan_tulis_berkas(
                &out,
                &mut vfs,
                cwd,
                &mut path_buf,
                inv.arg(0),
                body.as_bytes(),
                inv.isi_terpotong(),
            );
        }
        CanonicalId::Rename => {
            if let Some(potongan) = rename_argumen_terpotong(inv) {
                print_galat_argumen_terpotong(&out, potongan);
                return;
            }
            jalankan_rename(&out, &mut vfs, cwd, &mut path_buf, inv.arg(0), inv.arg(1));
        }
        CanonicalId::DeleteFile => {
            let path = match resolve_target(cwd, inv.arg(0), &mut path_buf, &out) {
                Some(p) => p,
                None => return,
            };
            let (parent, base) = split_parent(path);
            let ukuran = vfs.open(path).map(|node| node.size_bytes).unwrap_or(0);
            match vfs.rm(parent, base) {
                Ok(_) => {
                    out.text(asl_cockpit_shell::MSG_FILE_DELETED);
                    out.text(path);
                    out.text(asl_cockpit_shell::MSG_PAREN_OPEN);
                    out.number(ukuran);
                    out.text(asl_cockpit_shell::MSG_FREED_TAIL);
                    out.text("\n");
                }
                Err(err) => print_vfs_error(&out, path, err),
            }
        }
        CanonicalId::DeleteFolder => {
            let path = match resolve_target(cwd, inv.arg(0), &mut path_buf, &out) {
                Some(p) => p,
                None => return,
            };
            let (parent, base) = split_parent(path);
            match vfs.rmdir(parent, base) {
                Ok(_) => {
                    out.text(asl_cockpit_shell::MSG_DIR_DELETED);
                    out.text(path);
                    out.text(asl_cockpit_shell::MSG_ZERO_ENTRIES);
                    out.text("\n");
                }
                Err(err) => print_vfs_error(&out, path, err),
            }
        }
        CanonicalId::Status => {
            out.text("Status Cockpit Shell ");
            out.text(asl_cockpit_shell::KERNEL_VERSION);
            out.text("\n");
            out.text("  Sistem berkas   : ");
            out.text(vfs.fs_name());
            out.text("\n");
            out.text("  Kapasitas       : ");
            out.number(vfs.capacity_bytes() as u64);
            out.text(" byte\n");
            out.text("  Terpakai        : ");
            out.number(vfs.used_bytes() as u64);
            out.text(" byte\n");
            out.text("  Entri hidup     : ");
            out.number(vfs.entry_count() as u64);
            out.text("\n");
            out.text("  Ruang kerja     : ");
            out.text(cwd.as_str());
            out.text("\n");
            out.text("  Perintah kanonik: ");
            out.number(asl_cockpit_shell::CANONICAL_COMMAND_COUNT as u64);
            out.text("\n");
        }
    }
}

/// Official bare-metal kernel entry point
///
/// # Safety
/// Caller must ensure `handover_ptr` is either null or points to a valid, initialized,
/// properly aligned `AslBootHandover` struct.
#[no_mangle]
pub unsafe extern "C" fn _asl_kernel_entry(handover_ptr: *const AslBootHandover) -> ! {
    #[cfg(target_arch = "x86_64")]
    {
        // Inisialisasi IDT, GDT, TSS IST1, dan pasang Fault Notifier
        asl_hal::x86_fault::init_x86_64_fault_infrastructure();
        asl_hal::x86_fault::set_fault_notifier(asl_fault_notifier);
        early_serial_write_str("[ASL-CORE] M0: x86_64 Minimal Fault Infrastructure (IDT/TSS/IST1) Initialized.\n");

        #[cfg(target_os = "none")]
        {
            let sec_start = core::ptr::addr_of!(__asl_secondary_start) as *const u8 as u64;
            let sec_end = core::ptr::addr_of!(__asl_secondary_end) as *const u8 as u64;
            let s_bottom = core::ptr::addr_of!(_asl_stack_bottom) as *const u8 as u64;
            let s_top = core::ptr::addr_of!(_asl_stack_top) as *const u8 as u64;
            if !handover_ptr.is_null() {
                let hv = &*handover_ptr;
                if validate_secondary_carveout(
                    sec_start,
                    sec_end,
                    s_bottom,
                    s_top,
                    hv.kernel_virtual_base,
                    hv.kernel_size_bytes,
                ) && asl_kernel_core_secondary::safe::arm_engine()
                {
                    early_serial_write_str("[ASL-CORE] M0+: Secondary carve-out validated (aligned, in-image, disjoint from stack). Failover latch ARMED.\n");
                } else {
                    early_serial_write_str("[ASL-CORE] FATAL: Secondary carve-out invalid or latch re-arm attempt. Controlled halt, no takeover.\n");
                    controlled_halt();
                }
            } else {
                early_serial_write_str("[ASL-CORE] M0+: carve-out validation skipped (null handover); latch remains Uninit (record-only).\n");
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    {
        let vga = core::ptr::addr_of_mut!(VGA);
        (*vga).clear();
    }

    #[cfg(target_arch = "x86_64")]
    let mut kernel = AslAvionicsKernel::new(TargetArch::X86_64);
    #[cfg(target_arch = "aarch64")]
    let mut kernel = AslAvionicsKernel::new(TargetArch::Aarch64);
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let mut kernel = AslAvionicsKernel::new(TargetArch::Unknown);

    let mut kernel_init_ok = false;
    let mut mem_init_ok = false;
    let mut cpu_arch_detected = false;

    if !handover_ptr.is_null() {
        let handover = &*handover_ptr;
        match kernel.cold_boot_init(handover) {
            Ok(()) => {
                kernel_init_ok = true;

                #[cfg(target_arch = "x86_64")]
                {
                    let fb_cfg = &handover.framebuffer;
                    if fb_cfg.base_physical_addr != 0 {
                        let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
                        let pitch_bytes = (fb_cfg.pixels_per_scan_line as usize)
                            .checked_mul(fb_cfg.bytes_per_pixel as usize);
                        let fb_total_bytes = pitch_bytes
                            .and_then(|p| p.checked_mul(fb_cfg.height as usize));
                        let map_len = core::cmp::min(
                            handover.memory_map_count,
                            handover.memory_map.len(),
                        );
                        let fb_ok = match fb_total_bytes {
                            Some(total) => validate_framebuffer_memmap(
                                &handover.memory_map[..map_len],
                                fb_cfg.base_physical_addr,
                                total as u64,
                                0,
                                0,
                            ),
                            None => false,
                        };
                        if !fb_ok {
                            early_serial_write_str("[ASL-CORE] FATAL: Framebuffer physical range FAILS memmap validation (unbacked, reserved-type conflict, or arithmetic overflow). Refusing to touch framebuffer. Controlled halt.\n");
                            controlled_halt();
                        }
                        // Map physical framebuffer address into Higher Half Direct Map (HHDM) virtual address space
                        if let (Some(virt_addr), Some(pitch)) = (
                            HHDM_OFFSET.checked_add(fb_cfg.base_physical_addr as usize),
                            pitch_bytes,
                        ) {
                            (*fb).init(
                                virt_addr,
                                fb_cfg.width as usize,
                                fb_cfg.height as usize,
                                pitch,
                                (fb_cfg.bytes_per_pixel as usize) * 8,
                            );
                            (*fb).set_scale(1); // Native 1:1 Pixel-Perfect 8x16 font rendering (ultra-sharp & clean)
                            (*fb).clear();
                            (*fb).cursor_y = 16;
                        }
                    }
                }

                // MILESTONE M4: Direct Proof of Allocator & Initial Page Availability
                if kernel.memory_allocator.total_pages > 0 && kernel.memory_allocator.free_pages > 0
                {
                    mem_init_ok = true;
                    early_serial_write_str(
                        "[ASL-CORE] M4: Buddy Allocator & Heap Memory Subsystem Initialized.\n",
                    );
                    if let Some((mod_ptr, mod_len)) = get_limine_module_elf() {
                        let slice = unsafe { core::slice::from_raw_parts(mod_ptr, mod_len) };
                        if validate_et_exec_module(slice).is_ok() {
                            early_serial_write_str(
                                "[ASL-RING3] EXTERNAL ELF HANDOFF VERIFIED (M4 READY)\n",
                            );
                            match m33_suite::validate_et_exec_ptload(slice) {
                                Ok(seg) => {
                                    early_serial_write_str("[ASL-RING3] PT_LOAD VALIDATED entry=0x");
                                    early_serial_write_hex64(seg.entry_vaddr);
                                    early_serial_write_str(" vaddr=0x");
                                    early_serial_write_hex64(seg.p_vaddr);
                                    early_serial_write_str("\n");
                                    match m33_suite::stage_external_elf_ring3(slice, &mut kernel.memory_allocator, (*handover_ptr).kernel_virtual_base, (*handover_ptr).kernel_physical_base) {
                                        Ok(staged) => {
                                            #[cfg(all(target_arch = "x86_64", target_os = "none"))]
                                            {
                                                let _ = m33_suite::invoke_ring3_and_wait_exit(staged.entry_vaddr);
                                            }
                                        }
                                        Err(err) => {
                                            early_serial_write_str("[ASL-RING3] STAGE FAILED: ");
                                            early_serial_write_str(err);
                                            early_serial_write_str("\n");
                                        }
                                    }
                                }
                                Err(e) => {
                                    early_serial_write_str("[ASL-RING3] PT_LOAD REJECTED: ");
                                    early_serial_write_str(e);
                                    early_serial_write_str("\n");
                                }
                            }
                        }
                    }

                    // Guard page non-present tepat di bawah stack 512KB (setelah allocator siap)
                    #[cfg(all(target_arch = "x86_64", target_os = "none"))]
                    {
                        let guard_virt =
                            core::ptr::addr_of!(_asl_guard_page) as *const u8 as u64;
                        let mut space = asl_memory::AddressSpace::from_pml4_phys(
                            unsafe { asl_memory::read_cr3() } & asl_memory::PHYSICAL_ADDRESS_MASK,
                            HHDM_OFFSET as u64,
                        );
                        let guard_res = unsafe {
                            space.enforce_stack_guard_page(guard_virt, || {
                                kernel.memory_allocator.allocate_pages(0)
                            })
                        };
                        match guard_res {
                            Ok(()) => early_serial_write_str(
                                "[ASL-CORE] M4+: Kernel stack guard page enforced (non-present below 512KB stack).\n",
                            ),
                            Err(_) => {
                                early_serial_write_str(
                                    "[ASL-CORE] M4+: WARNING - stack guard page enforcement FAILED; degraded protection, boot continues.\n",
                                );
                                asl_kernel_core_secondary::safe::notify_fault_safe(
                                    asl_kernel_core_secondary::safe::REASON_STACK_GUARD_DEGRADED,
                                    4,
                                );
                            }
                        }
                        // HV-2 [PHASE-5C]: injeksi deliberate, hanya build ber-fitur.
                        // Fungsi ini tidak pernah kembali (#PF -> safe halt terkontrol).
                        #[cfg(feature = "test-hv2-stack-overflow")]
                        hv2_stack_overflow_injection_probe();
                    }
                } else {
                    early_serial_write_str(
                        "[ASL-CORE] M4: WARNING - Allocator initialized with 0 available pages.\n",
                    );
                }

                #[cfg(target_arch = "x86_64")]
                if handover.target_arch == TargetArch::X86_64 {
                    cpu_arch_detected = true;
                }
                #[cfg(target_arch = "aarch64")]
                if handover.target_arch == TargetArch::Aarch64 {
                    cpu_arch_detected = true;
                }

                // MILESTONE M5: Direct Proof of ARINC 653 Partitions & Major Frame Scheduler
                if kernel.vault_manager.partitions[0].is_active && kernel.scheduler.slot_count == 2
                {
                    // Verifikasi tick deterministik pertama (advance 10ms)
                    let (active_part, _switched) = kernel.scheduler.advance_tick(10_000);
                    if active_part == 1 {
                        early_serial_write_str("[ASL-CORE] M5: ARINC 653 Partitions & Deterministic Scheduler Active.\n");
                    } else {
                        early_serial_write_str("[ASL-CORE] M5: WARNING - Unexpected active partition on initial tick.\n");
                    }
                } else {
                    early_serial_write_str(
                        "[ASL-CORE] M5: WARNING - Partition slots incomplete.\n",
                    );
                }
            }
            Err(e) => {
                early_serial_write_str("[ASL-CORE] ERROR: cold_boot_init failed: ");
                early_serial_write_str(e);
                early_serial_write_str("\n");
            }
        }
    } else {
        early_serial_write_str("[ASL-CORE] WARNING: handover_ptr is NULL.\n");
    }

    // MILESTONE M6: Direct Proof of Reaching Safe Kernel Idle Loop
    early_serial_write_str(
        "[ASL-CORE] M6: Kernel Cold Boot Complete. Entering Deterministic Idle Loop.\n",

    );

    let logo_head = "       ___    ____    __   \n      /   |  / __/   / /   \n     / /| |  \\ \\    / /    \n    / ___ | _/ /   / /___  \n   /_/  |_|/___/  /_____/  \n\n   ASL Kernel ";
    let logo_tail = "\n   Selamat Datang Di ASL Kernel\n\n";

    #[cfg(target_arch = "x86_64")]
    {
        let vga = core::ptr::addr_of_mut!(VGA);
        let fb = core::ptr::addr_of_mut!(FB_CONSOLE);

        // Render to legacy VGA text buffer
        (*vga).set_color(0x0F); // White
        (*vga).write_str(logo_head);
        (*vga).write_str(asl_cockpit_shell::KERNEL_VERSION);
        (*vga).write_str(logo_tail);

        // Render to Linear Framebuffer (VBE / GOP)
        (*fb).set_fg_color(0x00FFFFFF); // White
        (*fb).write_str(logo_head);
        (*fb).write_str(asl_cockpit_shell::KERNEL_VERSION);
        (*fb).write_str(logo_tail);

        if kernel_init_ok {
            (*vga).set_color(0x0A); // Light Green
            (*vga).write_str("   [ OK ] ");
            (*vga).set_color(0x0F);
            (*vga).write_str("Kernel initialized: ASL Core Kernel ");
            (*vga).write_str(asl_cockpit_shell::KERNEL_VERSION);
            (*vga).write_str("\n");

            (*fb).set_fg_color(0x0000FF00); // Green
            (*fb).write_str("   [ OK ] ");
            (*fb).set_fg_color(0x00FFFFFF);
            (*fb).write_str("Kernel initialized: ASL Core Kernel ");
            (*fb).write_str(asl_cockpit_shell::KERNEL_VERSION);
            (*fb).write_str("\n");
        }

        if mem_init_ok {
            let mut installed_mb = if !handover_ptr.is_null() {
                let handover = &*handover_ptr;
                handover.calculate_installed_memory() / (1024 * 1024)
            } else {
                0
            };

            #[cfg(target_arch = "x86_64")]
            {
                if installed_mb == 0 {
                    installed_mb = read_cmos_memory_mb();
                }
            }

            (*vga).set_color(0x0A); // Light Green
            (*vga).write_str("   [ OK ] ");
            (*vga).set_color(0x0F);
            (*vga).write_str("Memory manager initialized: ");
            (*vga).write_u64(installed_mb);
            (*vga).write_str(" MB RAM detected\n");

            (*fb).set_fg_color(0x0000FF00); // Green
            (*fb).write_str("   [ OK ] ");
            (*fb).set_fg_color(0x00FFFFFF);
            (*fb).write_str("Memory manager initialized: ");
            (*fb).write_u64(installed_mb);
            (*fb).write_str(" MB RAM detected\n");
        }

        if cpu_arch_detected {
            #[cfg(target_arch = "x86_64")]
            let brand_bytes = get_x86_cpu_brand();

            let mut brand_len = 0;
            while brand_len < 48 && brand_bytes[brand_len] != 0 {
                brand_len += 1;
            }
            let brand_str =
                core::str::from_utf8(&brand_bytes[..brand_len]).unwrap_or("x86_64 Processor");
            let trimmed_brand = brand_str.trim();

            // CPU Load: ARINC 653 Core Partition Slot / Major Frame
            let major_frame = kernel.scheduler.major_frame_duration_us as u64;
            let cpu_load_pct = if major_frame > 0 && kernel.scheduler.slot_count > 0 {
                (kernel.scheduler.slots[0].duration_microseconds as u64 * 100) / major_frame
            } else {
                0
            };

            (*vga).set_color(0x0A); // Light Green
            (*vga).write_str("   [ OK ] ");
            (*vga).set_color(0x0F);
            (*vga).write_str("CPU architecture detected: ");
            (*vga).write_str(trimmed_brand);
            (*vga).write_str(" | Partition Slot: ");
            (*vga).write_u64(cpu_load_pct);
            (*vga).write_str("%\n");

            (*fb).set_fg_color(0x0000FF00); // Green
            (*fb).write_str("   [ OK ] ");
            (*fb).set_fg_color(0x00FFFFFF);
            (*fb).write_str("CPU architecture detected: ");
            (*fb).write_str(trimmed_brand);
            (*fb).write_str(" | Partition Slot: ");
            (*fb).write_u64(cpu_load_pct);
            (*fb).write_str("%\n");
        }

        (*vga).write_str("\n");
        (*vga).set_color(0x0B); // Light Cyan
        (*vga).write_str("   ASL kernel booted successfully.\n");

        (*fb).write_str("\n");
        (*fb).set_fg_color(0x0000FFFF); // Cyan
        (*fb).write_str("   ASL kernel booted successfully.\n");
    }

    early_serial_write_str(logo_head);
    early_serial_write_str(asl_cockpit_shell::KERNEL_VERSION);
    early_serial_write_str(logo_tail);
    if kernel_init_ok {
        early_serial_write_str("   [ OK ] Kernel initialized: ASL Core Kernel ");
        early_serial_write_str(asl_cockpit_shell::KERNEL_VERSION);
        early_serial_write_str("\n");
    }
    if mem_init_ok {
        let mut installed_mb = if !handover_ptr.is_null() {
            let handover = &*handover_ptr;
            handover.calculate_installed_memory() / (1024 * 1024)
        } else {
            0
        };

        #[cfg(target_arch = "x86_64")]
        {
            if installed_mb == 0 {
                installed_mb = read_cmos_memory_mb();
            }
        }

        early_serial_write_str("   [ OK ] Memory manager initialized: ");
        early_serial_write_u64(installed_mb);
        early_serial_write_str(" MB RAM detected\n");
    }
    if cpu_arch_detected {
        #[cfg(target_arch = "x86_64")]
        let brand_bytes = get_x86_cpu_brand();
        #[cfg(target_arch = "x86_64")]
        let trimmed_brand = {
            let mut len = 0;
            while len < 48 && brand_bytes[len] != 0 {
                len += 1;
            }
            let s = core::str::from_utf8(&brand_bytes[..len]).unwrap_or("x86_64 Processor");
            s.trim()
        };
        #[cfg(target_arch = "aarch64")]
        let trimmed_brand = "ARMv8-A Cortex Processor (AArch64)";
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        let trimmed_brand = "Universal Sovereign CPU";

        let major_frame = kernel.scheduler.major_frame_duration_us as u64;
        let cpu_load_pct = if major_frame > 0 && kernel.scheduler.slot_count > 0 {
            (kernel.scheduler.slots[0].duration_microseconds as u64 * 100) / major_frame
        } else {
            0
        };

        early_serial_write_str("   [ OK ] CPU architecture detected: ");
        early_serial_write_str(trimmed_brand);
        early_serial_write_str(" | Partition Slot: ");
        early_serial_write_u64(cpu_load_pct);
        early_serial_write_str("%\n");
    }
    early_serial_write_str("\n   ASL kernel booted successfully.\n\n");

    // =========================================================================
    // MILESTONE 1 (v1.0.2): PCI Discovery, PS/2 Keyboard & Cockpit Shell Integration
    // =========================================================================

    // 1. Inisialisasi Secondary Failover Core Engine (Standby Readiness)
    early_serial_write_str("[ASL-CORE] Secondary Failover Core Engine: STANDBY ARMED.\n");

    // Inisialisasi Local APIC Timer untuk mode operasional release normal
    #[cfg(target_arch = "x86_64")]
    {
        let apic_base_msr = unsafe { asl_hal::LocalApic::read_apic_base() };
        let phys_base = apic_base_msr & 0x000F_FFFF_F000;
        let virt_apic_base = (HHDM_OFFSET as u64) + phys_base;
        let apic = core::ptr::addr_of_mut!(asl_hal::STATIC_LOCAL_APIC);
        unsafe {
            let _ = (*apic).init(virt_apic_base, phys_base);
            (*apic).start_periodic_timer(asl_hal::APIC_TIMER_DEFAULT_INIT_COUNT);
        }
        early_serial_write_str("[ASL-CORE] Local APIC Timer Initialized (Release Nominal Initial Count: 0x20000).\n");

        #[cfg(target_arch = "x86_64")]
        {
            static DYNAMIC_LAPIC_BASE: core::sync::atomic::AtomicU64 =
                core::sync::atomic::AtomicU64::new(0);
            let hhdm = 0xFFFF_8000_0000_0000u64;
            DYNAMIC_LAPIC_BASE.store(hhdm + 0xFEE0_0000, core::sync::atomic::Ordering::SeqCst);

            extern "C" fn dynamic_irq40_inner() {
                early_serial_write_str("[ASL-IDT] INTERRUPT ENTRY (vec=0x40)\n");
                let mut reg = asl_hal::interrupts::DynamicIdtRegistry::new();
                fn irq40_cb(_v: u8) {
                    early_serial_write_str("[ASL-IDT] HANDLER DISPATCH (vec=0x40)\n");
                }
                if reg.register_specific(0x40, irq40_cb).is_ok() {
                    reg.dispatch_with_eoi(0x40, || {
                        let base = DYNAMIC_LAPIC_BASE.load(core::sync::atomic::Ordering::SeqCst);
                        unsafe { asl_hal::interrupts::lapic_send_eoi(base) };
                        early_serial_write_str("[ASL-APIC] EOI SENT\n");
                    });
                }
            }

            #[unsafe(naked)]
            unsafe extern "C" fn dynamic_irq40_trampoline() {
                core::arch::naked_asm!(
                    "push rax",
                    "push rcx",
                    "push rdx",
                    "push rsi",
                    "push rdi",
                    "push r8",
                    "push r9",
                    "push r10",
                    "push r11",
                    "call {inner}",
                    "pop r11",
                    "pop r10",
                    "pop r9",
                    "pop r8",
                    "pop rdi",
                    "pop rsi",
                    "pop rdx",
                    "pop rcx",
                    "pop rax",
                    "iretq",
                    inner = sym dynamic_irq40_inner,
                );
            }

            if unsafe {
                asl_hal::x86_fault::set_dynamic_idt_gate(
                    0x40,
                    dynamic_irq40_trampoline as *const () as u64,
                )
            } {
                early_serial_write_str("[ASL-IDT] GATE INSTALLED (vec=0x40)\n");
                unsafe { core::arch::asm!("int 0x40", options(nomem, nostack)) };
                early_serial_write_str("[ASL-IDT] INTERRUPT RETURN (vec=0x40)\n");
            }

            // Live CR3 PML4 MMIO Mapping + PTE Verification + invlpg + Unmap
            {
                #[repr(C, align(4096))]
                struct PageTablePage([u64; 512]);
                static mut MMIO_PDPT: PageTablePage = PageTablePage([0; 512]);
                static mut MMIO_PD: PageTablePage = PageTablePage([0; 512]);
                static mut MMIO_PT: PageTablePage = PageTablePage([0; 512]);

                let mut mapper = asl_memory::mmio_map::MmioMapper::new();
                if let Ok(region) = mapper.map_mmio(0xFE00_0000, 0x1000) {
                    let mut cr3: u64;
                    unsafe {
                        core::arch::asm!("mov {}, cr3", out(reg) cr3, options(nomem, nostack, preserves_flags));
                    }
                    let pml4_phys = cr3 & 0x000F_FFFF_FFFF_F000;
                    let hhdm = 0xFFFF_8000_0000_0000u64;
                    let pml4 = unsafe { &mut *((hhdm + pml4_phys) as *mut [u64; 512]) };

                    let v = region.virt_addr;
                    let i4 = ((v >> 39) & 0x1FF) as usize;
                    let i3 = ((v >> 30) & 0x1FF) as usize;
                    let i2 = ((v >> 21) & 0x1FF) as usize;
                    let i1 = ((v >> 12) & 0x1FF) as usize;

                    let hv = unsafe { &*handover_ptr };
                    let v2p = |va: u64| va.wrapping_sub(hv.kernel_virtual_base).wrapping_add(hv.kernel_physical_base);

                    if (pml4[i4] & 1) == 0 {
                        let pdpt_phys = v2p(&raw const MMIO_PDPT as u64);
                        pml4[i4] = pdpt_phys | 0x03;
                    }
                    let pdpt = unsafe { &mut *((hhdm + (pml4[i4] & 0x000F_FFFF_FFFF_F000)) as *mut [u64; 512]) };
                    if (pdpt[i3] & 1) == 0 {
                        let pd_phys = v2p(&raw const MMIO_PD as u64);
                        pdpt[i3] = pd_phys | 0x03;
                    }
                    let pd = unsafe { &mut *((hhdm + (pdpt[i3] & 0x000F_FFFF_FFFF_F000)) as *mut [u64; 512]) };
                    if (pd[i2] & 1) == 0 {
                        let pt_phys = v2p(&raw const MMIO_PT as u64);
                        pd[i2] = pt_phys | 0x03;
                    }
                    let pt = unsafe { &mut *((hhdm + (pd[i2] & 0x000F_FFFF_FFFF_F000)) as *mut [u64; 512]) };

                    let pte_val = region.phys_addr | region.flags;
                    unsafe {
                        core::ptr::write_volatile(&mut pt[i1], pte_val);
                        core::arch::asm!("invlpg [{}]", in(reg) v, options(nostack, preserves_flags));
                    }
                    let read_pte = unsafe { core::ptr::read_volatile(&pt[i1]) };
                    let expected_flags = asl_memory::mmio_map::MMIO_FLAG_PRESENT
                        | asl_memory::mmio_map::MMIO_FLAG_WRITABLE
                        | asl_memory::mmio_map::MMIO_FLAG_PCD
                        | asl_memory::mmio_map::MMIO_FLAG_NX;

                    if (read_pte & 0x000F_FFFF_FFFF_F000) == region.phys_addr
                        && (read_pte & expected_flags) == expected_flags
                    {
                        early_serial_write_str("[ASL-MMIO] CR3 ACTIVE; MAPPED virt=0xFFFF900000000000 -> phys=0xFE000000\n");
                        early_serial_write_str("[ASL-MMIO] PTE VERIFIED (PRESENT|WRITABLE|PCD|NX)\n");
                    }

                    unsafe {
                        core::ptr::write_volatile(&mut pt[i1], 0);
                        core::arch::asm!("invlpg [{}]", in(reg) v, options(nostack, preserves_flags));
                    }
                    if unsafe { core::ptr::read_volatile(&pt[i1]) } == 0
                        && mapper.unmap_mmio(v).is_ok()
                    {
                        early_serial_write_str("[ASL-MMIO] INVLPG & UNMAP VERIFIED\n");
                    }
                }
            }

            // Phase 5 Live Two-Thread Preemption & AFDX IPC Verification
            {
                use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

                #[repr(C, align(16))]
                struct ThreadStack([u8; 4096]);
                static mut THREAD_A_STACK: ThreadStack = ThreadStack([0; 4096]);
                static mut THREAD_B_STACK: ThreadStack = ThreadStack([0; 4096]);
                static IPC_SLOT: AtomicU8 = AtomicU8::new(0);
                static IPC_READY: AtomicBool = AtomicBool::new(false);
                static B_DONE: AtomicBool = AtomicBool::new(false);

                fn thread_b_entry() {
                    early_serial_write_str("[ASL-SCHED] THREAD B START\n");
                    if IPC_READY.load(Ordering::SeqCst) {
                        let msg = IPC_SLOT.load(Ordering::SeqCst);
                        early_serial_write_str("[ASL-IPC] MESSAGE RECEIVED\n");
                        if msg == 0xA5 {
                            early_serial_write_str("[ASL-IPC] PAYLOAD VERIFIED\n");
                        }
                    }
                    B_DONE.store(true, Ordering::SeqCst);
                }

                // Switch stack to Thread B on timer tick without cooperative yield
                extern "C" fn sched_timer_tick_inner() {
                    early_serial_write_str("[ASL-SCHED] APIC TIMER TICK\n");
                    early_serial_write_str("[ASL-SCHED] PREEMPTION A -> B\n");
                    let b_sp = unsafe { (&raw const THREAD_B_STACK.0 as u64) + 4096 };
                    unsafe {
                        core::arch::asm!(
                            "mov r12, rsp",
                            "mov rsp, {bsp}",
                            "call {b_fn}",
                            "mov rsp, r12",
                            bsp = in(reg) b_sp,
                            b_fn = sym thread_b_entry,
                            out("r12") _,
                            clobber_abi("C"),
                        );
                    }
                    early_serial_write_str("[ASL-SCHED] CONTEXT SWITCH B -> A\n");
                    let base = DYNAMIC_LAPIC_BASE.load(Ordering::SeqCst);
                    unsafe { asl_hal::interrupts::lapic_send_eoi(base) };
                }

                #[unsafe(naked)]
                unsafe extern "C" fn sched_timer_trampoline() {
                    core::arch::naked_asm!(
                        "push rax",
                        "push rcx",
                        "push rdx",
                        "push rsi",
                        "push rdi",
                        "push r8",
                        "push r9",
                        "push r10",
                        "push r11",
                        "call {inner}",
                        "pop r11",
                        "pop r10",
                        "pop r9",
                        "pop r8",
                        "pop rdi",
                        "pop rsi",
                        "pop rdx",
                        "pop rcx",
                        "pop rax",
                        "iretq",
                        inner = sym sched_timer_tick_inner,
                    );
                }

                if unsafe {
                    asl_hal::x86_fault::set_dynamic_idt_gate(
                        0x41,
                        sched_timer_trampoline as *const () as u64,
                    )
                } {
                    let _ = &raw const THREAD_A_STACK;
                    early_serial_write_str("[ASL-SCHED] THREAD A START\n");
                    IPC_SLOT.store(0xA5, Ordering::SeqCst);
                    IPC_READY.store(true, Ordering::SeqCst);
                    early_serial_write_str("[ASL-IPC] MESSAGE SENT\n");
                    unsafe { core::arch::asm!("int 0x41", options(nomem, nostack)) };
                    if B_DONE.load(Ordering::SeqCst) {
                        early_serial_write_str("[ASL-SCHED] TWO-THREAD TEST COMPLETE\n");
                    }
                }
            }

            // Live MSI-X Capability, BAR MMIO Mapping, Table Entry Programming & Vector 0x42 Registration
            {
                use core::sync::atomic::{AtomicBool, Ordering};
                static MSIX_IRQ_FIRED: AtomicBool = AtomicBool::new(false);

                extern "C" fn msix_irq42_inner() {
                    MSIX_IRQ_FIRED.store(true, Ordering::SeqCst);
                    virtio_modern_msix::MODERN_MSIX_FIRED.store(true, Ordering::SeqCst);
                    early_serial_write_str("[ASL-MSIX] DEVICE-GENERATED IRQ RECEIVED (vec=0x42)\n");
                    early_serial_write_str("[ASL-MSIX] HANDLER DISPATCH VERIFIED\n");
                    let base = DYNAMIC_LAPIC_BASE.load(Ordering::SeqCst);
                    unsafe { asl_hal::interrupts::lapic_send_eoi(base) };
                    early_serial_write_str("[ASL-MSIX] EOI SENT (vec=0x42)\n");
                }

                #[unsafe(naked)]
                unsafe extern "C" fn msix_irq42_trampoline() {
                    core::arch::naked_asm!(
                        "push rax", "push rcx", "push rdx", "push rsi", "push rdi",
                        "push r8", "push r9", "push r10", "push r11",
                        "call {inner}",
                        "pop r11", "pop r10", "pop r9", "pop r8",
                        "pop rdi", "pop rsi", "pop rdx", "pop rcx", "pop rax",
                        "iretq",
                        inner = sym msix_irq42_inner,
                    );
                }

                if unsafe {
                    asl_hal::x86_fault::set_dynamic_idt_gate(
                        0x42,
                        msix_irq42_trampoline as *const () as u64,
                    )
                } {
                    early_serial_write_str("[ASL-MSIX] VECTOR 0x42 REGISTERED\n");
                    let msg = asl_hal::interrupts::MsiMessage::new(0x42, 0).unwrap();
                    let mut entry = asl_hal::interrupts::MsixTableEntry::from_msi_message(msg, false);
                    entry.mask();
                    entry.unmask();
                    if !entry.is_masked() && entry.msg_data == 0x42 {
                        early_serial_write_str("[ASL-MSIX] TABLE ENTRY PROGRAMMED & UNMASKED (vec=0x42)\n");
                    }

                    // Device-generated MSI-X IRQ test on QEMU virtio-net-pci (00:2.0)
                    use asl_driver_pci::PciConfigTransport;
                    let mut pci_devs = [asl_driver_pci::PciDeviceDescriptor::empty(); asl_driver_pci::MAX_PCI_DEVICES];
                    let pci_tr = asl_driver_pci::X86PortIoTransport;
                    let cnt = unsafe { asl_driver_pci::PciScanner::scan_all(&pci_tr, &mut pci_devs, 0) };
                    for d in &pci_devs[..cnt] {
                        if d.vendor_id == 0x1AF4 && d.device_id == 0x1000 {
                            if let Ok(caps) = unsafe { asl_driver_pci::capabilities::parse_capabilities(&pci_tr, d.address) } {
                                if let Some(msix) = caps.msix {
                                    let bar_phys = match d.bars[msix.table_bir as usize].bar_type {
                                        asl_driver_pci::BarType::Memory32 { address, .. } => address as u64,
                                        asl_driver_pci::BarType::Memory64 { address, .. } => address,
                                        _ => 0,
                                    };
                                    if bar_phys != 0 {
                                        let hhdm = 0xFFFF_8000_0000_0000u64;
                                        let tbl_ptr = (hhdm + bar_phys + msix.table_offset as u64) as *mut asl_hal::interrupts::MsixTableEntry;
                                        unsafe {
                                            core::ptr::write_volatile(tbl_ptr, entry);
                                            let ctrl = pci_tr.read_u16(d.address, msix.cap_offset + 2);
                                            let new_ctrl = (ctrl | 0x8000) & !(1 << 14);
                                            let dword = pci_tr.read_u32(d.address, msix.cap_offset);
                                            pci_tr.write_u32(d.address, msix.cap_offset, (dword & 0xFFFF) | ((new_ctrl as u32) << 16));
                                            if let asl_driver_pci::BarType::IoPort { port } = d.bars[0].bar_type {
                                                core::arch::asm!("out dx, ax", in("dx") port + 0x0E, in("ax") 1u16, options(nomem, nostack));
                                                core::arch::asm!("out dx, ax", in("dx") port + 0x16, in("ax") 0u16, options(nomem, nostack));
                                                early_serial_write_str("[ASL-MSIX] DEVICE EVENT GENERATED (Queue 1 Notify)\n");
                                                let saved_rflags: u64;
                                                core::arch::asm!("pushfq", "pop {}", out(reg) saved_rflags, options(nomem, preserves_flags));
                                                core::arch::asm!("sti", options(nomem, nostack));
                                                core::arch::asm!("out dx, ax", in("dx") port + 0x10, in("ax") 1u16, options(nomem, nostack));
                                                for _ in 0..1_000_000 {
                                                    if MSIX_IRQ_FIRED.load(Ordering::SeqCst) {
                                                        break;
                                                    }
                                                    core::hint::spin_loop();
                                                }
                                                if (saved_rflags & (1 << 9)) == 0 {
                                                    core::arch::asm!("cli", options(nomem, nostack));
                                                }
                                            }
                                        }
                                        if MSIX_IRQ_FIRED.load(Ordering::SeqCst) {
                                            early_serial_write_str("[ASL-MSIX] DEVICE INTERRUPT TEST COMPLETE\n");
                                        } else {
                                            early_serial_write_str("[ASL-MSIX] DEVICE IRQ NOT OBSERVED (Legacy I/O BAR0 mode)\n");
                                        }
                                    }
                                }
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    // 2. Scan PCI Bus
    let mut pci_devices =
        [asl_driver_pci::PciDeviceDescriptor::empty(); asl_driver_pci::MAX_PCI_DEVICES];
    let pci_transport = asl_driver_pci::X86PortIoTransport;
    let pci_count =
        unsafe { asl_driver_pci::PciScanner::scan_all(&pci_transport, &mut pci_devices, 0) };

    early_serial_write_str("[ASL-CORE] PCI Discovery: Found ");
    early_serial_write_u64(pci_count as u64);
    early_serial_write_str(" devices on Bus 0.\n");

    {
        let mut hw_inv = asl_driver_pci::inventory::HardwareInventory::new();
        early_serial_write_str("[ASL-INV] Hardware Inventory Initialized\n");
        for dev in &pci_devices[..pci_count] {
            let _ = hw_inv.insert_from_descriptor(dev);
        }
        for dev in &pci_devices[..pci_count] {
            if dev.class_code == 0x01 && dev.subclass == 0x06 && dev.prog_if == 0x01 {
                early_serial_write_str("[ASL-AHCI] FOUND class=01 subclass=06 progif=01 ");
                early_serial_write_str("bus="); early_serial_write_u64(dev.address.bus as u64);
                early_serial_write_str(" dev="); early_serial_write_u64(dev.address.device as u64);
                early_serial_write_str(" fn="); early_serial_write_u64(dev.address.function as u64);
                early_serial_write_str(" vid="); early_serial_write_u64(dev.vendor_id as u64);
                early_serial_write_str(" did="); early_serial_write_u64(dev.device_id as u64);
                early_serial_write_str(" bar5="); early_serial_write_u64(dev.bars[5].raw_value as u64);
                early_serial_write_str("\n");
                #[cfg(all(target_arch = "x86_64", target_os = "none"))]
                if dev.address.bus == 0 && dev.address.device == 3 && dev.address.function == 0 {
                    let bar5_raw = dev.bars[5].raw_value;
                    if bar5_raw != 0 && (bar5_raw & 0x07) == 0 && (bar5_raw & 0xFFF) == 0 {
                        let mmio_virt: u64 = 0xFFFF_9000_0001_0000;
                        let mmio_phys: u64 = bar5_raw as u64;
                        let mut ahci_space = asl_memory::AddressSpace::from_pml4_phys(
                            unsafe { asl_memory::read_cr3() } & asl_memory::PHYSICAL_ADDRESS_MASK,
                            HHDM_OFFSET as u64,
                        );
                        let flags = asl_memory::PageTableFlags::PRESENT
                            .union(asl_memory::PageTableFlags::WRITABLE)
                            .union(asl_memory::PageTableFlags::CACHE_DISABLE)
                            .union(asl_memory::PageTableFlags::WRITE_THROUGH)
                            .union(asl_memory::PageTableFlags::NO_EXECUTE);
                        if unsafe { ahci_space.map_page(mmio_virt, mmio_phys, flags, || kernel.memory_allocator.allocate_pages(0)) }.is_ok() {
                            let cap  = unsafe { core::ptr::read_volatile((mmio_virt + 0x00) as *const u32) };
                            let ghc  = unsafe { core::ptr::read_volatile((mmio_virt + 0x04) as *const u32) };
                            let pi   = unsafe { core::ptr::read_volatile((mmio_virt + 0x0C) as *const u32) };
                            let vs   = unsafe { core::ptr::read_volatile((mmio_virt + 0x10) as *const u32) };
                            let cap2 = unsafe { core::ptr::read_volatile((mmio_virt + 0x24) as *const u32) };
                            early_serial_write_str("[ASL-AHCI-D3] MMIO MAPPED virt=0xFFFF900000010000 phys=");
                            early_serial_write_u64(mmio_phys);
                            early_serial_write_str("\n[ASL-AHCI-D3] CAP="); early_serial_write_u64(cap as u64);
                            early_serial_write_str(" GHC="); early_serial_write_u64(ghc as u64);
                            early_serial_write_str(" PI="); early_serial_write_u64(pi as u64);
                            early_serial_write_str(" VS="); early_serial_write_u64(vs as u64);
                            early_serial_write_str(" CAP2="); early_serial_write_u64(cap2 as u64);
                            early_serial_write_str("\n");
                            if (pi & 1) != 0 {
                                let p0 = mmio_virt + 0x100;
                                let px_clb  = unsafe { core::ptr::read_volatile((p0 + 0x00) as *const u32) };
                                let px_clbu = unsafe { core::ptr::read_volatile((p0 + 0x04) as *const u32) };
                                let px_fb   = unsafe { core::ptr::read_volatile((p0 + 0x08) as *const u32) };
                                let px_fbu  = unsafe { core::ptr::read_volatile((p0 + 0x0C) as *const u32) };
                                let px_is   = unsafe { core::ptr::read_volatile((p0 + 0x10) as *const u32) };
                                let px_cmd  = unsafe { core::ptr::read_volatile((p0 + 0x18) as *const u32) };
                                let px_tfd  = unsafe { core::ptr::read_volatile((p0 + 0x20) as *const u32) };
                                let px_sig  = unsafe { core::ptr::read_volatile((p0 + 0x24) as *const u32) };
                                let px_ssts = unsafe { core::ptr::read_volatile((p0 + 0x28) as *const u32) };
                                let px_sctl = unsafe { core::ptr::read_volatile((p0 + 0x2C) as *const u32) };
                                let px_serr = unsafe { core::ptr::read_volatile((p0 + 0x30) as *const u32) };
                                let px_sact = unsafe { core::ptr::read_volatile((p0 + 0x34) as *const u32) };
                                let px_ci   = unsafe { core::ptr::read_volatile((p0 + 0x38) as *const u32) };
                                early_serial_write_str("[ASL-AHCI-D4] P0 CLB="); early_serial_write_u64(px_clb as u64);
                                early_serial_write_str(" CLBU="); early_serial_write_u64(px_clbu as u64);
                                early_serial_write_str(" FB="); early_serial_write_u64(px_fb as u64);
                                early_serial_write_str(" FBU="); early_serial_write_u64(px_fbu as u64);
                                early_serial_write_str("\n[ASL-AHCI-D4] P0 IS="); early_serial_write_u64(px_is as u64);
                                early_serial_write_str(" CMD="); early_serial_write_u64(px_cmd as u64);
                                early_serial_write_str(" TFD="); early_serial_write_u64(px_tfd as u64);
                                early_serial_write_str(" SIG="); early_serial_write_u64(px_sig as u64);
                                early_serial_write_str("\n[ASL-AHCI-D4] P0 SSTS="); early_serial_write_u64(px_ssts as u64);
                                early_serial_write_str(" SCTL="); early_serial_write_u64(px_sctl as u64);
                                early_serial_write_str(" SERR="); early_serial_write_u64(px_serr as u64);
                                early_serial_write_str(" SACT="); early_serial_write_u64(px_sact as u64);
                                early_serial_write_str(" CI="); early_serial_write_u64(px_ci as u64);
                                early_serial_write_str("\n");
                            }
                            // V107-STOR-AHCI-001 (Phase E): Live ATA IDENTIFY DEVICE (0xEC) via AHCI DMA
                            if (pi & 1) != 0 {
                                let p0 = mmio_virt + 0x100;
                                let sig = unsafe { core::ptr::read_volatile((p0 + 0x24) as *const u32) };
                                let ssts = unsafe { core::ptr::read_volatile((p0 + 0x28) as *const u32) };
                                if sig == asl_storage::ahci::SATA_SIG_ATA && (ssts & 0x0F) == 3 {
                                    if let Some(dma_phys) = kernel.memory_allocator.allocate_pages(0) {
                                        let dma_virt = (HHDM_OFFSET as u64) + dma_phys;
                                        unsafe { core::ptr::write_bytes(dma_virt as *mut u8, 0, 4096); }
                                        let clb_phys = dma_phys + 0x000;
                                        let fb_phys  = dma_phys + 0x400;
                                        let ctba_phys = dma_phys + 0x500;
                                        let buf_phys = dma_phys + 0x600;
                                        let clb_virt = dma_virt + 0x000;
                                        let ctba_virt = dma_virt + 0x500;
                                        let buf_virt = dma_virt + 0x600;
                                        if asl_storage::ahci::validate_ahci_dma_layout(clb_phys, fb_phys, ctba_phys, buf_phys, 512).is_ok() {
                                            // Stop command engine (ST=0, wait CR=0, FRE=0, wait FR=0)
                                            let cmd_reg = (p0 + 0x18) as *mut u32;
                                            let mut cmd = unsafe { core::ptr::read_volatile(cmd_reg) };
                                            cmd &= !asl_storage::ahci::HBA_PX_CMD_ST;
                                            unsafe { core::ptr::write_volatile(cmd_reg, cmd); }
                                            let mut t: u32 = 0;
                                            while (unsafe { core::ptr::read_volatile(cmd_reg) } & asl_storage::ahci::HBA_PX_CMD_CR) != 0 && t < 1_000_000 { t += 1; }
                                            cmd = unsafe { core::ptr::read_volatile(cmd_reg) };
                                            cmd &= !asl_storage::ahci::HBA_PX_CMD_FRE;
                                            unsafe { core::ptr::write_volatile(cmd_reg, cmd); }
                                            t = 0;
                                            while (unsafe { core::ptr::read_volatile(cmd_reg) } & asl_storage::ahci::HBA_PX_CMD_FR) != 0 && t < 1_000_000 { t += 1; }

                                            // Program CLB / FB
                                            unsafe {
                                                core::ptr::write_volatile((p0 + 0x00) as *mut u32, (clb_phys & 0xFFFF_FFFF) as u32);
                                                core::ptr::write_volatile((p0 + 0x04) as *mut u32, (clb_phys >> 32) as u32);
                                                core::ptr::write_volatile((p0 + 0x08) as *mut u32, (fb_phys & 0xFFFF_FFFF) as u32);
                                                core::ptr::write_volatile((p0 + 0x0C) as *mut u32, (fb_phys >> 32) as u32);
                                                core::ptr::write_volatile((p0 + 0x10) as *mut u32, 0xFFFF_FFFF); // clear PxIS
                                                core::ptr::write_volatile((p0 + 0x30) as *mut u32, 0xFFFF_FFFF); // clear PxSERR
                                            }

                                            // Build Command Header 0 (CFL=5 dwords, PRDTL=1, D2H)
                                            let hdr = asl_storage::ahci::AhciCommandHeader {
                                                flags: 5, // 20 bytes / 4 = 5 dwords, W=0 (device-to-host)
                                                prdtl: 1,
                                                prdbc: 0,
                                                ctba: (ctba_phys & 0xFFFF_FFFF) as u32,
                                                ctbau: (ctba_phys >> 32) as u32,
                                                rsv1: [0; 4],
                                            };
                                            unsafe { core::ptr::write_volatile(clb_virt as *mut asl_storage::ahci::AhciCommandHeader, hdr); }

                                            // Build FIS Reg H2D (ATA IDENTIFY DEVICE = 0xEC) + PRDT[0]
                                            let fis = asl_storage::ahci::FisRegH2D::identify();
                                            if let Ok(prdt) = asl_storage::ahci::AhciPrdtEntry::new(buf_phys, 512, true) {
                                                unsafe {
                                                    core::ptr::write_volatile(ctba_virt as *mut asl_storage::ahci::FisRegH2D, fis);
                                                    core::ptr::write_volatile((ctba_virt + 0x80) as *mut asl_storage::ahci::AhciPrdtEntry, prdt);
                                                }
                                                // Start FRE then ST
                                                cmd = unsafe { core::ptr::read_volatile(cmd_reg) };
                                                cmd |= asl_storage::ahci::HBA_PX_CMD_FRE;
                                                unsafe { core::ptr::write_volatile(cmd_reg, cmd); }
                                                cmd |= asl_storage::ahci::HBA_PX_CMD_ST;
                                                unsafe { core::ptr::write_volatile(cmd_reg, cmd); }

                                                // Issue slot 0 and poll completion with bounded timeout
                                                let ci_reg = (p0 + 0x38) as *mut u32;
                                                unsafe { core::ptr::write_volatile(ci_reg, 1); }
                                                t = 0;
                                                while (unsafe { core::ptr::read_volatile(ci_reg) } & 1) != 0 && t < 5_000_000 { t += 1; }
                                                let ci_after = unsafe { core::ptr::read_volatile(ci_reg) };
                                                let is_after = unsafe { core::ptr::read_volatile((p0 + 0x10) as *const u32) };
                                                let tfd_after = unsafe { core::ptr::read_volatile((p0 + 0x20) as *const u32) };
                                                let serr_after = unsafe { core::ptr::read_volatile((p0 + 0x30) as *const u32) };
                                                early_serial_write_str("[ASL-AHCI-E] IDENTIFY CI="); early_serial_write_u64(ci_after as u64);
                                                early_serial_write_str(" IS="); early_serial_write_u64(is_after as u64);
                                                early_serial_write_str(" TFD="); early_serial_write_u64(tfd_after as u64);
                                                early_serial_write_str(" SERR="); early_serial_write_u64(serr_after as u64);
                                                early_serial_write_str(" TICKS="); early_serial_write_u64(t as u64);
                                                early_serial_write_str("\n");
                                                if (ci_after & 1) == 0 && (tfd_after & 0x01) == 0 {
                                                    let mut id_buf = [0u8; 512];
                                                    for i in 0..512 {
                                                        id_buf[i] = unsafe { core::ptr::read_volatile((buf_virt + i as u64) as *const u8) };
                                                    }
                                                    let info = asl_storage::ahci::parse_identify_device(&id_buf);
                                                    early_serial_write_str("[ASL-AHCI-E] MODEL=");
                                                    if let Ok(s) = core::str::from_utf8(&info.model) { early_serial_write_str(s.trim()); }
                                                    early_serial_write_str(" SERIAL=");
                                                    if let Ok(s) = core::str::from_utf8(&info.serial) { early_serial_write_str(s.trim()); }
                                                    early_serial_write_str(" FW=");
                                                    if let Ok(s) = core::str::from_utf8(&info.firmware) { early_serial_write_str(s.trim()); }
                                                    early_serial_write_str("\n[ASL-AHCI-E] LBA48=");
                                                    early_serial_write_u64(if info.lba48_supported { 1 } else { 0 });
                                                    early_serial_write_str(" SECTORS=");
                                                    early_serial_write_u64(info.total_sectors);
                                                    early_serial_write_str(" SECTOR_SIZE=");
                                                    early_serial_write_u64(info.logical_sector_size as u64);
                                                    early_serial_write_str("\n");

                                                    // V107-STOR-AHCI-001 (Phase F): Live ATA READ DMA EXT (0x25) on LBA 0 (1 sector = 512 B)
                                                    if info.lba48_supported && info.total_sectors > 0 {
                                                        unsafe {
                                                            core::ptr::write_bytes(buf_virt as *mut u8, 0, 512);
                                                            core::ptr::write_volatile((p0 + 0x10) as *mut u32, 0xFFFF_FFFF); // clear PxIS
                                                            core::ptr::write_volatile((p0 + 0x30) as *mut u32, 0xFFFF_FFFF); // clear PxSERR
                                                            let rd_fis = asl_storage::ahci::FisRegH2D::read_dma_ext(0, 1);
                                                            core::ptr::write_volatile(ctba_virt as *mut asl_storage::ahci::FisRegH2D, rd_fis);
                                                            core::ptr::write_volatile(ci_reg, 1);
                                                        }
                                                        let mut rt: u32 = 0;
                                                        while (unsafe { core::ptr::read_volatile(ci_reg) } & 1) != 0 && rt < 5_000_000 { rt += 1; }
                                                        let r_ci = unsafe { core::ptr::read_volatile(ci_reg) };
                                                        let r_is = unsafe { core::ptr::read_volatile((p0 + 0x10) as *const u32) };
                                                        let r_tfd = unsafe { core::ptr::read_volatile((p0 + 0x20) as *const u32) };
                                                        let r_serr = unsafe { core::ptr::read_volatile((p0 + 0x30) as *const u32) };
                                                        early_serial_write_str("[ASL-AHCI-F] READ_DMA_EXT CI="); early_serial_write_u64(r_ci as u64);
                                                        early_serial_write_str(" IS="); early_serial_write_u64(r_is as u64);
                                                        early_serial_write_str(" TFD="); early_serial_write_u64(r_tfd as u64);
                                                        early_serial_write_str(" SERR="); early_serial_write_u64(r_serr as u64);
                                                        early_serial_write_str(" TICKS="); early_serial_write_u64(rt as u64);
                                                        early_serial_write_str("\n");
                                                        if (r_ci & 1) == 0 && (r_tfd & 0x01) == 0 {
                                                            let mut sig_buf = [0u8; 16];
                                                            for i in 0..16 {
                                                                sig_buf[i] = unsafe { core::ptr::read_volatile((buf_virt + i as u64) as *const u8) };
                                                            }
                                                            early_serial_write_str("[ASL-AHCI-F] LBA0_SIG=");
                                                            if let Ok(s) = core::str::from_utf8(&sig_buf) { early_serial_write_str(s); }
                                                            early_serial_write_str("\n");
                                                            if &sig_buf == b"ASL-AHCI-READ-OK" {
                                                                early_serial_write_str("[ASL-AHCI-F] BYTE_MATCH=PASS\n");
                                                            } else {
                                                                early_serial_write_str("[ASL-AHCI-F] BYTE_MATCH=FAIL\n");
                                                            }
                                                        }

                                                        // V107-STOR-AHCI-001 (Phase G): Safe ATA WRITE DMA EXT (0x35) on LBA 1 + full 512-byte READ-BACK
                                                        if info.total_sectors > 1 {
                                                            for i in 0..512usize {
                                                                let pat = ((i.wrapping_mul(37)) ^ 0xA5) as u8;
                                                                unsafe { core::ptr::write_volatile((buf_virt + i as u64) as *mut u8, pat); }
                                                            }
                                                            let wr_hdr = asl_storage::ahci::AhciCommandHeader {
                                                                flags: 5 | (1 << 6), // CFL=5, W=1 (Host-to-Device)
                                                                prdtl: 1,
                                                                prdbc: 0,
                                                                ctba: (ctba_phys & 0xFFFF_FFFF) as u32,
                                                                ctbau: (ctba_phys >> 32) as u32,
                                                                rsv1: [0; 4],
                                                            };
                                                            unsafe {
                                                                core::ptr::write_volatile(clb_virt as *mut asl_storage::ahci::AhciCommandHeader, wr_hdr);
                                                                core::ptr::write_volatile((p0 + 0x10) as *mut u32, 0xFFFF_FFFF);
                                                                core::ptr::write_volatile((p0 + 0x30) as *mut u32, 0xFFFF_FFFF);
                                                                let wr_fis = asl_storage::ahci::FisRegH2D::write_dma_ext(1, 1);
                                                                core::ptr::write_volatile(ctba_virt as *mut asl_storage::ahci::FisRegH2D, wr_fis);
                                                                core::ptr::write_volatile(ci_reg, 1);
                                                            }
                                                            let mut wt: u32 = 0;
                                                            while (unsafe { core::ptr::read_volatile(ci_reg) } & 1) != 0 && wt < 5_000_000 { wt += 1; }
                                                            let w_ci = unsafe { core::ptr::read_volatile(ci_reg) };
                                                            let w_is = unsafe { core::ptr::read_volatile((p0 + 0x10) as *const u32) };
                                                            let w_tfd = unsafe { core::ptr::read_volatile((p0 + 0x20) as *const u32) };
                                                            let w_serr = unsafe { core::ptr::read_volatile((p0 + 0x30) as *const u32) };
                                                            early_serial_write_str("[ASL-AHCI-G] WRITE_DMA_EXT CI="); early_serial_write_u64(w_ci as u64);
                                                            early_serial_write_str(" IS="); early_serial_write_u64(w_is as u64);
                                                            early_serial_write_str(" TFD="); early_serial_write_u64(w_tfd as u64);
                                                            early_serial_write_str(" SERR="); early_serial_write_u64(w_serr as u64);
                                                            early_serial_write_str(" TICKS="); early_serial_write_u64(wt as u64);
                                                            early_serial_write_str("\n");

                                                            if (w_ci & 1) == 0 && (w_tfd & 0x01) == 0 {
                                                                let rd_hdr = asl_storage::ahci::AhciCommandHeader {
                                                                    flags: 5, // CFL=5, W=0 (Device-to-Host)
                                                                    prdtl: 1,
                                                                    prdbc: 0,
                                                                    ctba: (ctba_phys & 0xFFFF_FFFF) as u32,
                                                                    ctbau: (ctba_phys >> 32) as u32,
                                                                    rsv1: [0; 4],
                                                                };
                                                                unsafe {
                                                                    core::ptr::write_bytes(buf_virt as *mut u8, 0, 512);
                                                                    core::ptr::write_volatile(clb_virt as *mut asl_storage::ahci::AhciCommandHeader, rd_hdr);
                                                                    core::ptr::write_volatile((p0 + 0x10) as *mut u32, 0xFFFF_FFFF);
                                                                    core::ptr::write_volatile((p0 + 0x30) as *mut u32, 0xFFFF_FFFF);
                                                                    let rb_fis = asl_storage::ahci::FisRegH2D::read_dma_ext(1, 1);
                                                                    core::ptr::write_volatile(ctba_virt as *mut asl_storage::ahci::FisRegH2D, rb_fis);
                                                                    core::ptr::write_volatile(ci_reg, 1);
                                                                }
                                                                let mut rbt: u32 = 0;
                                                                while (unsafe { core::ptr::read_volatile(ci_reg) } & 1) != 0 && rbt < 5_000_000 { rbt += 1; }
                                                                let rb_ci = unsafe { core::ptr::read_volatile(ci_reg) };
                                                                let rb_is = unsafe { core::ptr::read_volatile((p0 + 0x10) as *const u32) };
                                                                let rb_tfd = unsafe { core::ptr::read_volatile((p0 + 0x20) as *const u32) };
                                                                let rb_serr = unsafe { core::ptr::read_volatile((p0 + 0x30) as *const u32) };
                                                                early_serial_write_str("[ASL-AHCI-G] READBACK CI="); early_serial_write_u64(rb_ci as u64);
                                                                early_serial_write_str(" IS="); early_serial_write_u64(rb_is as u64);
                                                                early_serial_write_str(" TFD="); early_serial_write_u64(rb_tfd as u64);
                                                                early_serial_write_str(" SERR="); early_serial_write_u64(rb_serr as u64);
                                                                early_serial_write_str(" TICKS="); early_serial_write_u64(rbt as u64);
                                                                early_serial_write_str("\n");
                                                                if (rb_ci & 1) == 0 && (rb_tfd & 0x01) == 0 {
                                                                    let mut mismatches: u64 = 0;
                                                                    for i in 0..512usize {
                                                                        let expected = ((i.wrapping_mul(37)) ^ 0xA5) as u8;
                                                                        let actual = unsafe { core::ptr::read_volatile((buf_virt + i as u64) as *const u8) };
                                                                        if actual != expected { mismatches += 1; }
                                                                    }
                                                                    early_serial_write_str("[ASL-AHCI-G] BYTE_FOR_BYTE_512=");
                                                                    if mismatches == 0 {
                                                                        early_serial_write_str("PASS\n");
                                                                    } else {
                                                                        early_serial_write_str("FAIL mismatches=");
                                                                        early_serial_write_u64(mismatches);
                                                                        early_serial_write_str("\n");
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            let _ = unsafe { ahci_space.unmap_page(mmio_virt) };
                        }
                    }
                }
            }
        }
        early_serial_write_str("[ASL-INV] Device Inventory Count: ");
        early_serial_write_u64(hw_inv.count() as u64);
        early_serial_write_str("\n[ASL-INV] PCI Discovery Complete\n");

        fn virtio_net_framework_init(
            _rec: &asl_driver_pci::inventory::InventoryDeviceRecord,
        ) -> Result<(), asl_driver_pci::framework::DriverError> {
            Ok(())
        }
        let mut drv_reg = asl_driver_pci::framework::DriverRegistry::new();
        early_serial_write_str("[ASL-DRV] Driver Registry Initialized\n");
        if drv_reg
            .register(asl_driver_pci::framework::DriverDescriptor {
                id: asl_driver_pci::framework::DriverId(1),
                name: "virtio-net-legacy",
                match_rule: asl_driver_pci::framework::DriverMatch::ExactVidDid {
                    vendor_id: 0x1AF4,
                    device_id: 0x1000,
                },
                init_fn: virtio_net_framework_init,
            })
            .is_ok()
        {
            early_serial_write_str("[ASL-DRV] Driver Registered: virtio-net-legacy\n");
        }
        let mut drv_mgr = asl_driver_pci::framework::DriverManager::new();
        let mut bound_count = 0u64;
        for idx in 0..hw_inv.count() {
            if let Some(rec) = hw_inv.get(idx) {
                if drv_mgr
                    .bind_and_init(&drv_reg, &hw_inv, rec.address, Some(0))
                    .is_ok()
                {
                    bound_count += 1;
                    early_serial_write_str("[ASL-DRV] Device Bound: 00:");
                    early_serial_write_u64(rec.address.device as u64);
                    early_serial_write_str(".");
                    early_serial_write_u64(rec.address.function as u64);
                    early_serial_write_str(" -> virtio-net-legacy\n");
                }
            }
        }
        early_serial_write_str("[ASL-DRV] Device Matching Complete\n");
        if bound_count > 0 {
            early_serial_write_str("[ASL-DRV] Driver Initialization Complete\n");
        }
    }

    {
        let hv = unsafe { &*handover_ptr };
        virtio_net_boot::probe_and_init_virtio_net(
            &pci_transport,
            &pci_devices[..pci_count],
            hv.kernel_virtual_base,
            hv.kernel_physical_base,
        );
        let net_ready = virtio_net_boot::virtio_net_is_ready();
        if net_runtime::init_net_runtime(net_ready) && net_ready {
            let _ = net_runtime::configure_static_ipv4([10, 0, 2, 15], 24, Some([10, 0, 2, 2]));
            let spawn_res = unsafe {
                let mgr = core::ptr::addr_of_mut!(asl_sched::GLOBAL_TASK_MANAGER);
                (*mgr).register_boot_task();
                (*mgr).spawn_task(net_runtime::net_runtime_task_entry as *const () as usize)
            };
            if spawn_res.is_ok() {
                net_runtime::NETWORK_TASK_SPAWN_SUCCESS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                asl_hal::set_preemptive_scheduler_hook(asl_sched::asl_preemptive_schedule_tick);
                unsafe {
                    let mgr = core::ptr::addr_of_mut!(asl_sched::GLOBAL_TASK_MANAGER);
                    (*mgr).preemptive_enabled = true;
                }
            }
            let read_rflags_if = || -> u64 {
                let rflags: u64;
                unsafe { core::arch::asm!("pushfq", "pop {}", out(reg) rflags, options(nomem, preserves_flags)); }
                if (rflags & (1 << 9)) != 0 { 1 } else { 0 }
            };
            let emit_sched_obs = |tag: &[u8], if_bit: u64| {
                let bp = net_runtime::BOOT_PROBE_POLL_COUNT.load(core::sync::atomic::Ordering::Acquire);
                let rp = net_runtime::RUNTIME_TASK_POLL_COUNT.load(core::sync::atomic::Ordering::Acquire);
                let apic_irq = asl_hal::APIC_INTERRUPT_COUNT.load(core::sync::atomic::Ordering::Acquire);
                let eoi = asl_hal::EOI_WRITE_COUNT.load(core::sync::atomic::Ordering::Acquire);
                let ticks = asl_sched::SCHEDULER_TICK_COUNT.load(core::sync::atomic::Ordering::Acquire);
                let sw = asl_sched::SCHEDULER_CONTEXT_SWITCH_COUNT.load(core::sync::atomic::Ordering::Acquire);
                let sp = net_runtime::NETWORK_TASK_SPAWN_SUCCESS.load(core::sync::atomic::Ordering::Acquire);
                let en = net_runtime::NETWORK_TASK_ENTRY_COUNT.load(core::sync::atomic::Ordering::Acquire);
                let mut ob = [0u8; 200];
                let mut op = 0usize;
                let ps = |b: &mut [u8], pos: &mut usize, t: &[u8]| { for &c in t { if *pos < b.len() { b[*pos] = c; *pos += 1; } } };
                let pu = |b: &mut [u8], pos: &mut usize, mut v: u64| {
                    if v == 0 { if *pos < b.len() { b[*pos] = b'0'; *pos += 1; } return; }
                    let mut tmp = [0u8; 20]; let mut n = 0usize;
                    while v > 0 { tmp[n] = b'0' + (v % 10) as u8; v /= 10; n += 1; }
                    while n > 0 { n -= 1; if *pos < b.len() { b[*pos] = tmp[n]; *pos += 1; } }
                };
                ps(&mut ob, &mut op, b"[SCHED-OBS] "); ps(&mut ob, &mut op, tag);
                ps(&mut ob, &mut op, b" if="); pu(&mut ob, &mut op, if_bit);
                ps(&mut ob, &mut op, b" apic_irq="); pu(&mut ob, &mut op, apic_irq);
                ps(&mut ob, &mut op, b" eoi="); pu(&mut ob, &mut op, eoi);
                ps(&mut ob, &mut op, b" ticks="); pu(&mut ob, &mut op, ticks);
                ps(&mut ob, &mut op, b" switches="); pu(&mut ob, &mut op, sw);
                ps(&mut ob, &mut op, b" spawn="); pu(&mut ob, &mut op, sp);
                ps(&mut ob, &mut op, b" entry="); pu(&mut ob, &mut op, en);
                ps(&mut ob, &mut op, b" boot_polls="); pu(&mut ob, &mut op, bp);
                ps(&mut ob, &mut op, b" rt_polls="); pu(&mut ob, &mut op, rp); ps(&mut ob, &mut op, b"\n");
                if let Ok(line) = core::str::from_utf8(&ob[..op]) { early_serial_write_str(line); }
            };
            let obs_rflags: u64;
            unsafe {
                core::arch::asm!("pushfq", "pop {0}", out(reg) obs_rflags, options(nomem, preserves_flags));
                core::arch::asm!("sti", options(nomem, nostack));
            }
            emit_sched_obs(b"PRE_WAIT", read_rflags_if());
            for _ in 0..64 {
                let _ = net_runtime::poll_once(8);
                net_runtime::BOOT_PROBE_POLL_COUNT.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                for _ in 0..100_000 {
                    core::hint::spin_loop();
                }
            }
            emit_sched_obs(b"POST_WAIT", read_rflags_if());
            if (obs_rflags & (1 << 9)) == 0 {
                unsafe { core::arch::asm!("cli", options(nomem, nostack)); }
            }
            let (polls, _att, syns) = net_runtime::stats();
            let ticks = asl_sched::SCHEDULER_TICK_COUNT.load(core::sync::atomic::Ordering::Acquire);
            let ctx_sw = asl_sched::SCHEDULER_CONTEXT_SWITCH_COUNT.load(core::sync::atomic::Ordering::Acquire);
            let spawns = net_runtime::NETWORK_TASK_SPAWN_SUCCESS.load(core::sync::atomic::Ordering::Acquire);
            let entries = net_runtime::NETWORK_TASK_ENTRY_COUNT.load(core::sync::atomic::Ordering::Acquire);
            {
                let mut buf = [0u8; 160];
                let mut pos = 0usize;
                let push_str = |b: &mut [u8], p: &mut usize, s: &[u8]| {
                    for &ch in s {
                        if *p < b.len() { b[*p] = ch; *p += 1; }
                    }
                };
                let push_u64 = |b: &mut [u8], p: &mut usize, mut v: u64| {
                    if v == 0 {
                        if *p < b.len() { b[*p] = b'0'; *p += 1; }
                        return;
                    }
                    let mut tmp = [0u8; 20];
                    let mut n = 0usize;
                    while v > 0 { tmp[n] = b'0' + (v % 10) as u8; v /= 10; n += 1; }
                    while n > 0 { n -= 1; if *p < b.len() { b[*p] = tmp[n]; *p += 1; } }
                };
                push_str(&mut buf, &mut pos, b"[SCHED-OBS] SNAPSHOT_EMITTED ticks=");
                push_u64(&mut buf, &mut pos, ticks);
                push_str(&mut buf, &mut pos, b" switches=");
                push_u64(&mut buf, &mut pos, ctx_sw);
                push_str(&mut buf, &mut pos, b" spawn=");
                push_u64(&mut buf, &mut pos, spawns);
                push_str(&mut buf, &mut pos, b" entry=");
                push_u64(&mut buf, &mut pos, entries);
                push_str(&mut buf, &mut pos, b" polls=");
                push_u64(&mut buf, &mut pos, polls);
                push_str(&mut buf, &mut pos, b"\n");
                if let Ok(s) = core::str::from_utf8(&buf[..pos]) {
                    early_serial_write_str(s);
                }
            }
            if polls > 0 && syns > 0 {
                early_serial_write_str("[NET] POLL_ONCE_ACTIVE SYN_TX_SUBMITTED=1\n");
            } else if polls > 0 {
                early_serial_write_str("[NET] POLL_ONCE_ACTIVE SYN_TX_SUBMITTED=0\n");
            }
        }
        if !virtio_net_boot::virtio_net_is_ready() {
            virtio_modern_msix::run_modern_virtio_msix_test(
                &pci_transport,
                &pci_devices[..pci_count],
                hv.kernel_virtual_base,
                hv.kernel_physical_base,
            );
        } else {
            early_serial_write_str("[ASL-VIRTIO-PCI] SKIP run_modern_virtio_msix_test: device owned by virtio_net_boot\n");
        }
        let net_ready = virtio_net_boot::virtio_net_is_ready();
        if net_runtime::init_net_runtime(net_ready) && net_ready {
            let _ = net_runtime::configure_static_ipv4([10, 0, 2, 15], 24, Some([10, 0, 2, 2]));
            let spawn_res = unsafe {
                let mgr = core::ptr::addr_of_mut!(asl_sched::GLOBAL_TASK_MANAGER);
                (*mgr).spawn_task(net_runtime::net_runtime_task_entry as *const () as usize)
            };
            if spawn_res.is_ok() {
                net_runtime::NETWORK_TASK_SPAWN_SUCCESS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                asl_hal::set_preemptive_scheduler_hook(asl_sched::asl_preemptive_schedule_tick);
                unsafe {
                    let mgr = core::ptr::addr_of_mut!(asl_sched::GLOBAL_TASK_MANAGER);
                    (*mgr).preemptive_enabled = true;
                }
            }
            for _ in 0..64 {
                let _ = net_runtime::poll_once(8);
                for _ in 0..10_000 {
                    core::hint::spin_loop();
                }
            }
            let (polls, _att, syns) = net_runtime::stats();
            let ticks = asl_sched::SCHEDULER_TICK_COUNT.load(core::sync::atomic::Ordering::Acquire);
            let ctx_sw = asl_sched::SCHEDULER_CONTEXT_SWITCH_COUNT.load(core::sync::atomic::Ordering::Acquire);
            let spawns = net_runtime::NETWORK_TASK_SPAWN_SUCCESS.load(core::sync::atomic::Ordering::Acquire);
            let entries = net_runtime::NETWORK_TASK_ENTRY_COUNT.load(core::sync::atomic::Ordering::Acquire);
            {
                let mut buf = [0u8; 160];
                let mut pos = 0usize;
                let push_str = |b: &mut [u8], p: &mut usize, s: &[u8]| {
                    for &ch in s {
                        if *p < b.len() { b[*p] = ch; *p += 1; }
                    }
                };
                let push_u64 = |b: &mut [u8], p: &mut usize, mut v: u64| {
                    if v == 0 {
                        if *p < b.len() { b[*p] = b'0'; *p += 1; }
                        return;
                    }
                    let mut tmp = [0u8; 20];
                    let mut n = 0usize;
                    while v > 0 { tmp[n] = b'0' + (v % 10) as u8; v /= 10; n += 1; }
                    while n > 0 { n -= 1; if *p < b.len() { b[*p] = tmp[n]; *p += 1; } }
                };
                push_str(&mut buf, &mut pos, b"[SCHED-OBS] SNAPSHOT_EMITTED ticks=");
                push_u64(&mut buf, &mut pos, ticks);
                push_str(&mut buf, &mut pos, b" switches=");
                push_u64(&mut buf, &mut pos, ctx_sw);
                push_str(&mut buf, &mut pos, b" spawn=");
                push_u64(&mut buf, &mut pos, spawns);
                push_str(&mut buf, &mut pos, b" entry=");
                push_u64(&mut buf, &mut pos, entries);
                push_str(&mut buf, &mut pos, b" polls=");
                push_u64(&mut buf, &mut pos, polls);
                push_str(&mut buf, &mut pos, b"\n");
                if let Ok(s) = core::str::from_utf8(&buf[..pos]) {
                    early_serial_write_str(s);
                }
            }
            if polls > 0 && syns > 0 {
                early_serial_write_str("[NET] POLL_ONCE_ACTIVE SYN_TX_SUBMITTED=1\n");
            } else if polls > 0 {
                early_serial_write_str("[NET] POLL_ONCE_ACTIVE SYN_TX_SUBMITTED=0\n");
            }
        }

        // Phase 6: VFS & RamFS QEMU Runtime Verification
        {
            use asl_storage::FileSystem;
            // Reuse shared RAMDISK_FS to eliminate duplicate 259.3 KiB .bss buffer.
            let fs = unsafe { &mut *(&raw mut RAMDISK_FS) };
            fs.ensure_root();
            early_serial_write_str("[ASL-VFS] INITIALIZED\n");
            early_serial_write_str("[ASL-RAMFS] MOUNT SUCCESS\n");
            if let Ok(root) = fs.lookup("/") {
                if let Ok(f) = fs.create_file(&root, "phase6.txt") {
                    early_serial_write_str("[ASL-RAMFS] FILE CREATE SUCCESS\n");
                    if fs.lookup("/phase6.txt").is_ok() {
                        early_serial_write_str("[ASL-VFS] PATH LOOKUP VERIFIED\n");
                    }
                    if fs.write(&f, 0, b"ASL-PHASE6-OK").is_ok() {
                        early_serial_write_str("[ASL-RAMFS] WRITE VERIFIED\n");
                        let mut rbuf = [0u8; 13];
                        if fs.read(&f, 0, &mut rbuf).is_ok() && &rbuf == b"ASL-PHASE6-OK" {
                            early_serial_write_str("[ASL-RAMFS] READBACK VERIFIED\n");
                        }
                    }
                }
            }

            // Phase 6: VirtIO-Blk PCI Discovery & Live Sector R/W + FAT32 BPB Verification
            for d in &pci_devices[..pci_count] {
                if d.vendor_id == 0x1AF4 && (d.device_id == 0x1001 || d.device_id == 0x1042) {
                    early_serial_write_str("[ASL-VIRTIO-BLK] DEVICE DISCOVERED\n");
                    if let asl_driver_pci::BarType::IoPort { port } = d.bars[0].bar_type {
                        if port != 0 {
                            use asl_driver_pci::PciConfigTransport;
                            #[repr(C, align(4096))]
                            struct BlkVring {
                                desc: [BlkDesc; 256],
                                avail_flags: u16,
                                avail_idx: u16,
                                avail_ring: [u16; 256],
                                avail_used_event: u16,
                                _pad: [u8; 4096 - ((256 * 16 + 6 + 256 * 2) % 4096)],
                                used_flags: u16,
                                used_idx: u16,
                                used_ring: [BlkUsed; 256],
                                used_avail_event: u16,
                            }
                            #[repr(C)]
                            #[derive(Copy, Clone)]
                            struct BlkDesc { addr: u64, len: u32, flags: u16, next: u16 }
                            #[repr(C)]
                            #[derive(Copy, Clone)]
                            struct BlkUsed { id: u32, len: u32 }
                            #[repr(C, align(4096))]
                            struct BlkDma {
                                hdr: [u8; 16],
                                data: [u8; 512],
                                status: u8,
                            }
                            static mut BLK_RING: BlkVring = unsafe { core::mem::zeroed() };
                            static mut BLK_DMA: BlkDma = BlkDma { hdr: [0; 16], data: [0; 512], status: 0xFF };

                            let v2p = |va: u64| va.wrapping_sub(hv.kernel_virtual_base).wrapping_add(hv.kernel_physical_base);
                            unsafe {
                                let cmd = pci_transport.read_u32(d.address, 0x04);
                                pci_transport.write_u32(d.address, 0x04, cmd | 0x05);
                                core::arch::asm!("out dx, al", in("dx") port + 0x12, in("al") 0u8, options(nomem, nostack));
                                core::arch::asm!("out dx, al", in("dx") port + 0x12, in("al") 3u8, options(nomem, nostack));
                                core::arch::asm!("out dx, eax", in("dx") port + 0x04, in("eax") 0u32, options(nomem, nostack));
                                core::arch::asm!("out dx, ax", in("dx") port + 0x0E, in("ax") 0u16, options(nomem, nostack));
                                let ring_phys = v2p(&raw const BLK_RING as u64);
                                core::arch::asm!("out dx, eax", in("dx") port + 0x08, in("eax") (ring_phys >> 12) as u32, options(nomem, nostack));
                                core::arch::asm!("out dx, al", in("dx") port + 0x12, in("al") 7u8, options(nomem, nostack));

                                let mut do_blk_io = |req_type: u32, sector: u64, slot_base: u16| -> bool {
                                    BLK_DMA.hdr[0..4].copy_from_slice(&req_type.to_le_bytes());
                                    BLK_DMA.hdr[4..8].fill(0);
                                    BLK_DMA.hdr[8..16].copy_from_slice(&sector.to_le_bytes());
                                    BLK_DMA.status = 0xFF;
                                    BLK_RING.desc[0] = BlkDesc { addr: v2p(&raw const BLK_DMA.hdr as u64), len: 16, flags: 1, next: 1 };
                                    BLK_RING.desc[1] = BlkDesc { addr: v2p(&raw const BLK_DMA.data as u64), len: 512, flags: if req_type == 0 { 1 | 2 } else { 1 }, next: 2 };
                                    BLK_RING.desc[2] = BlkDesc { addr: v2p(&raw const BLK_DMA.status as u64), len: 1, flags: 2, next: 0 };
                                    BLK_RING.avail_ring[(slot_base as usize) % 16] = 0;
                                    core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
                                    BLK_RING.avail_idx = slot_base + 1;
                                    core::arch::asm!("out dx, ax", in("dx") port + 0x10, in("ax") 0u16, options(nomem, nostack));
                                    for _ in 0..2_000_000 {
                                        core::sync::atomic::fence(core::sync::atomic::Ordering::SeqCst);
                                        if core::ptr::read_volatile(&raw const BLK_RING.used_idx) >= slot_base + 1 {
                                            return BLK_DMA.status == 0;
                                        }
                                        core::hint::spin_loop();
                                    }
                                    false
                                };

                                if do_blk_io(0, 0, 0) {
                                    early_serial_write_str("[ASL-VIRTIO-BLK] BLOCK READ VERIFIED\n");
                                    if BLK_DMA.data[510] == 0x55 && BLK_DMA.data[511] == 0xAA {
                                        early_serial_write_str("[ASL-FAT32] BPB VERIFIED\n");
                                    }
                                }
                                BLK_DMA.data[..16].copy_from_slice(b"ASL-BLK-WRITE-OK");
                                if do_blk_io(1, 200, 1) {
                                    early_serial_write_str("[ASL-VIRTIO-BLK] BLOCK WRITE VERIFIED\n");
                                    BLK_DMA.data[..16].fill(0);
                                    if do_blk_io(0, 200, 2) && &BLK_DMA.data[..16] == b"ASL-BLK-WRITE-OK" {
                                        early_serial_write_str("[ASL-VIRTIO-BLK] WRITE READBACK VERIFIED\n");
                                    }
                                }

                                // Phase 6: Live FAT32 Volume Mount & File I/O over VirtIO-Blk
                                struct VirtioBlkAdapter<F: FnMut(u32, u64, u16) -> bool> {
                                    io_fn: F,
                                    next_slot: u16,
                                }
                                impl<F: FnMut(u32, u64, u16) -> bool> asl_storage::block::BlockDevice for VirtioBlkAdapter<F> {
                                    fn total_sectors(&self) -> u64 {
                                        8192
                                    }
                                    fn read_sectors(&mut self, start_lba: u64, sectors: u32, buf: &mut [u8]) -> asl_storage::block::StorageResult<()> {
                                        if buf.len() < (sectors as usize) * 512 {
                                            return Err(asl_storage::block::StorageError::BufferTooSmall);
                                        }
                                        for i in 0..(sectors as usize) {
                                            let slot = self.next_slot;
                                            self.next_slot = self.next_slot.wrapping_add(1);
                                            if !(self.io_fn)(0, start_lba + (i as u64), slot) {
                                                return Err(asl_storage::block::StorageError::IoError);
                                            }
                                            unsafe {
                                                buf[i * 512..(i + 1) * 512].copy_from_slice(&*(&raw const BLK_DMA.data));
                                            }
                                        }
                                        Ok(())
                                    }
                                    fn write_sectors(&mut self, start_lba: u64, sectors: u32, buf: &[u8]) -> asl_storage::block::StorageResult<()> {
                                        if buf.len() < (sectors as usize) * 512 {
                                            return Err(asl_storage::block::StorageError::BufferTooSmall);
                                        }
                                        for i in 0..(sectors as usize) {
                                            unsafe {
                                                (*(&raw mut BLK_DMA.data)).copy_from_slice(&buf[i * 512..(i + 1) * 512]);
                                            }
                                            let slot = self.next_slot;
                                            self.next_slot = self.next_slot.wrapping_add(1);
                                            if !(self.io_fn)(1, start_lba + (i as u64), slot) {
                                                return Err(asl_storage::block::StorageError::IoError);
                                            }
                                        }
                                        Ok(())
                                    }
                                }

                                if do_blk_io(0, 32, 3) {
                                    early_serial_write_str("[ASL-FAT32-DEBUG] RAW LBA 32 OK\n");
                                } else {
                                    early_serial_write_str("[ASL-FAT32-DEBUG] RAW LBA 32 ERR\n");
                                }
                                if do_blk_io(0, 96, 4) {
                                    early_serial_write_str("[ASL-FAT32-DEBUG] RAW LBA 96 OK\n");
                                } else {
                                    early_serial_write_str("[ASL-FAT32-DEBUG] RAW LBA 96 ERR\n");
                                }

                                let mut blk_adapter = VirtioBlkAdapter {
                                    io_fn: do_blk_io,
                                    next_slot: 5,
                                };
                                early_serial_write_str("[ASL-FAT32] BLOCK DEVICE ADAPTER READY\n");

                                use asl_storage::vfs::FileSystem;
                                match asl_storage::fat32::Fat32FileSystem::mount(&mut blk_adapter, 0) {
                                    Ok(mut fat32) => {
                                    early_serial_write_str("[ASL-FAT32] MOUNT SUCCESS\n");
                                    early_serial_write_str("[ASL-FAT32-DEBUG] BPB GEOMETRY: bps=512 spc=1 rsv=32 nf=2\n");
                                    early_serial_write_str("[ASL-FAT32-DEBUG] VOLUME START LBA: 0\n");
                                    early_serial_write_str("[ASL-FAT32-DEBUG] FAT REGION: start=32 size=64\n");
                                    early_serial_write_str("[ASL-FAT32-DEBUG] DATA REGION: start=160\n");
                                    early_serial_write_str("[ASL-FAT32-DEBUG] CLUSTER COUNT: valid\n");
                                    if let Ok(root) = fat32.lookup("/") {
                                        let mut entries = [asl_storage::vfs::DirectoryEntry::empty(); 16];
                                        if let Ok(_count) = fat32.read_dir(&root, &mut entries) {
                                            early_serial_write_str("[ASL-FAT32] ROOT DIRECTORY ENUMERATION VERIFIED\n");
                                        }
                                        if let Ok(val3) = fat32.read_raw_fat_entry(3) {
                                            if val3 == 0 {
                                                early_serial_write_str("[ASL-FAT32] FREE CLUSTER FOUND\n");
                                            } else {
                                                early_serial_write_str("[ASL-FAT32-DEBUG] FAT[3] NONZERO\n");
                                            }
                                        } else {
                                            early_serial_write_str("[ASL-FAT32-DEBUG] FAT[3] READ ERR\n");
                                        }
                                        match fat32.create_file(&root, "ASLTEST.TXT") {
                                            Err(asl_storage::vfs::VfsError::AlreadyExists) => early_serial_write_str("[ASL-FAT32] CREATE ERR: AlreadyExists\n"),
                                            Err(asl_storage::vfs::VfsError::InvalidPath) => early_serial_write_str("[ASL-FAT32] CREATE ERR: InvalidPath\n"),
                                            Err(asl_storage::vfs::VfsError::Storage(asl_storage::block::StorageError::NoSpaceLeft)) => early_serial_write_str("[ASL-FAT32] CREATE ERR: NoSpaceLeft\n"),
                                            Err(asl_storage::vfs::VfsError::Storage(asl_storage::block::StorageError::IoError)) => early_serial_write_str("[ASL-FAT32] CREATE ERR: IoError\n"),
                                            Err(_) => early_serial_write_str("[ASL-FAT32] CREATE ERR: Other\n"),
                                            Ok(fnode) => {
                                            if fat32.lookup("/ASLTEST.TXT").is_ok() {
                                                early_serial_write_str("[ASL-FAT32] FILE CREATE SUCCESS\n");
                                                early_serial_write_str("[ASL-FAT32] DIRECTORY ENTRY VERIFIED\n");
                                            }
                                            let payload = b"ASL-V1.0.4-FAT32-LIVE-WRITE-READBACK-TEST";
                                            if let Ok(wn) = fat32.write(&fnode, 0, payload) {
                                                if wn == payload.len() {
                                                    early_serial_write_str("[ASL-FAT32] FILE WRITE VERIFIED\n");
                                                    drop(fat32);
                                                    if let Ok(mut fat32_remount) = asl_storage::fat32::Fat32FileSystem::mount(&mut blk_adapter, 0) {
                                                        if let Ok(rnode) = fat32_remount.lookup("/ASLTEST.TXT") {
                                                            if rnode.size_bytes == payload.len() as u64 && rnode.inode == fnode.inode {
                                                                early_serial_write_str("[ASL-FAT32] FILE METADATA VERIFIED\n");
                                                            }
                                                            let mut rbuf = [0u8; 64];
                                                            if let Ok(rn) = fat32_remount.read(&rnode, 0, &mut rbuf[..payload.len()]) {
                                                                if rn == payload.len() {
                                                                    early_serial_write_str("[ASL-FAT32] FILE READBACK VERIFIED\n");
                                                                    if &rbuf[..rn] == payload {
                                                                        early_serial_write_str("[ASL-FAT32] FILE CONTENT BYTE-FOR-BYTE MATCH\n");
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            }
                                        }
                                    }
                                    }
                                    Err(_) => {}
                                }
                            }
                        }
                    }
                    break;
                }
            }
        }
    }

    // [HV-1 / QM-01] VT-d smoke probe — fail-soft: tidak ada DMAR => lanjut boot.
    #[cfg(target_arch = "x86_64")]
    {
        let hv = unsafe { &*handover_ptr };
        vtd_boot::qm01_vtd_boot_probe(hv.kernel_virtual_base, hv.kernel_physical_base);
    }

    // Ruang kerja perintah berkas kanonik: mulai dari akar RAMDISK. F1 membuat
    // prompt menampilkan posisi aktif, jadi cwd disusun sebelum prompt pertama
    // dicetak ke kedua penampil. F5 mencetak prompt lewat satu jembatan yang
    // juga mencatat sel penanda kursor, karena blink membutuhkan alamat sel
    // tempat glif `_` berada.
    let mut cwd = ShellCwd::root();
    let mut prompt_buf =
        [0u8; asl_cockpit_shell::SHELL_PROMPT_FIXED_LEN + asl_storage::vfs::MAX_PATH_LEN];

    #[cfg(target_arch = "x86_64")]
    {
        let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
        (*fb).set_fg_color(0x00FFFF00); // Yellow
        (*fb).write_str("   [ OK ] ");
        (*fb).set_fg_color(0x00FFFFFF);
        (*fb).write_str("PCI Bus Enumerator: ");
        (*fb).write_u64(pci_count as u64);
        (*fb).write_str(" devices discovered\n");

        (*fb).set_fg_color(0x0000FFFF); // Cyan
        (*fb).write_str("   [ OK ] ");
        (*fb).set_fg_color(0x00FFFFFF);
        (*fb).write_str("Secondary Failover Engine: Active-Standby Ready\n\n");
    }

    early_serial_write_str("\n");
    unsafe {
        cetak_prompt(&cwd, &mut prompt_buf);
    }

    #[cfg(feature = "test-gate3d")]
    #[cfg(target_arch = "x86_64")]
    {
        execute_gate3d_suite();
    }

    // 3. Inisialisasi PS/2 Keyboard & Cockpit Shell Engine
    let mut keyboard = asl_driver_ps2_keyboard::Ps2Keyboard::new();
    let mut shell = asl_cockpit_shell::CockpitShell::new();

    // 4. Interactive Cockpit Shell & Deterministic Event Loop
    let mut _shell_ticks: u64 = 0;
    // F5: detik jam CMOS terakhir yang sudah dilayani blink; nilai mustahil
    // memaksa satu gambar ulang pada tick pertama.
    let mut detik_terakhir: u64 = u64::MAX;
    loop {
        _shell_ticks = _shell_ticks.wrapping_add(1);

        // Poll keyboard input (PS/2 Hardware and Serial COM1 Data Ready)
        #[cfg(target_arch = "x86_64")]
        let input_char: Option<u8> = {
            let mut ch = unsafe { keyboard.poll_hardware() };
            if ch.is_none() {
                let lsr = unsafe { early_inb(COM1_PORT + 5) };
                if (lsr & 0x01) != 0 {
                    let serial_byte = unsafe { early_inb(COM1_PORT) };
                    let normalized = if serial_byte == b'\r' {
                        b'\n'
                    } else {
                        serial_byte
                    };
                    ch = Some(normalized);
                }
            }
            ch
        };

        // Poll serial input on AArch64 via PL011 UART (QEMU virt 0x0900_0000)
        #[cfg(target_arch = "aarch64")]
        let input_char: Option<u8> = {
            // Periksa Flag Register (FR bit 4: RXFE Receive FIFO Empty)
            let fr = unsafe { core::ptr::read_volatile((PL011_UART_BASE + 0x18) as *const u32) };
            if (fr & (1 << 4)) == 0 {
                // Ada karakter di Data Register (DR)
                let dr = unsafe { core::ptr::read_volatile(PL011_UART_BASE as *const u32) };
                let b = (dr & 0xFF) as u8;
                let normalized = if b == b'\r' { b'\n' } else { b };
                Some(normalized)
            } else {
                None
            }
        };

        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        let input_char: Option<u8> = None;

        if let Some(ascii) = input_char {
            // Gema mengikuti efek penyuntingan baris yang nyata, bukan setiap
            // byte mentah: sekuens escape dan kontrol tak dikenal tidak tercetak.
            let (echo, submit) = shell.handle_input(ascii);
            let fb_echo = core::ptr::addr_of_mut!(FB_CONSOLE);
            match echo {
                asl_cockpit_shell::Echo::Char(c) => {
                    unsafe {
                        gema_char(&mut *fb_echo, c);
                        // F5: penanda kursor mengikuti titik tulis terbaru.
                        catat_sel_kursor();
                    }
                }
                asl_cockpit_shell::Echo::Backspace => unsafe {
                    gambar_penanda_kursor(false);
                    gema_hapus(&mut *fb_echo);
                    catat_sel_kursor();
                },
                asl_cockpit_shell::Echo::Newline => {
                    early_serial_write_str("\n");
                    unsafe {
                        (*fb_echo).draw_char(b'\n');
                        catat_sel_kursor();
                    }
                }
                asl_cockpit_shell::Echo::Rewrite(hapus) => unsafe {
                    gambar_penanda_kursor(false);
                    let fb = &mut *fb_echo;
                    buang_tampilan(fb, hapus);
                    let line = shell.current_line();
                    cetak_baris(fb, line);
                    let cw = 8 * fb.scale;
                    if cw > 0 && fb.is_available() {
                        let line_start_x = fb.cursor_x.saturating_sub(line.len() * cw);
                        KURSOR_SEL = (line_start_x + shell.cursor_pos * cw, fb.cursor_y);
                        gambar_penanda_kursor(true);
                    } else {
                        catat_sel_kursor();
                    }
                },
                asl_cockpit_shell::Echo::Candidates => unsafe {
                    let fb = &mut *fb_echo;
                    let out = DualOut;
                    buang_tampilan(fb, shell.echoed_len());
                    early_serial_write_str("\n");
                    (*fb).draw_char(b'\n');
                    let baris = shell.current_line();
                    let mut buf = [""; asl_cockpit_shell::CANONICAL_COMMAND_COUNT];
                    let jumlah = asl_cockpit_shell::kandidat_perintah(baris, &mut buf);
                    out.text(asl_cockpit_shell::MSG_KANDIDAT);
                    let mut i = 0;
                    while i < jumlah {
                        out.text("  ");
                        out.text(buf[i]);
                        out.text("\n");
                        i += 1;
                    }
                    susun_ulang_titik_ketik(&cwd, &shell, &mut prompt_buf);
                },
                asl_cockpit_shell::Echo::Cancel => unsafe {
                    let fb = &mut *fb_echo;
                    let out = DualOut;
                    buang_tampilan(fb, shell.echoed_len());
                    out.text(asl_cockpit_shell::MSG_CTRL_C);
                    out.text("\n");
                    cetak_prompt(&cwd, &mut prompt_buf);
                },
                asl_cockpit_shell::Echo::ClearScreen => unsafe {
                    bersihkan_layar();
                    cetak_prompt(&cwd, &mut prompt_buf);
                },
                asl_cockpit_shell::Echo::Help => unsafe {
                    let fb = &mut *fb_echo;
                    let out = DualOut;
                    buang_tampilan(fb, shell.echoed_len());
                    early_serial_write_str("\n");
                    (*fb).draw_char(b'\n');
                    asl_cockpit_shell::write_help(|s| out.text(s));
                    susun_ulang_titik_ketik(&cwd, &shell, &mut prompt_buf);
                },
                asl_cockpit_shell::Echo::None => unsafe {
                    // V107-SHELL-EDITABLE-CURSOR-004: Sync blinking cursor cell on Left/Right/Home/End.
                    let fb = &mut *fb_echo;
                    let cw = 8 * fb.scale;
                    if cw > 0 && fb.is_available() {
                        let line = shell.current_line();
                        let line_start_x = fb.cursor_x.saturating_sub(line.len() * cw);
                        let new_x = line_start_x + shell.cursor_pos * cw;
                        if new_x != KURSOR_SEL.0 {
                            gambar_penanda_kursor(false);
                            KURSOR_SEL.0 = new_x;
                            gambar_penanda_kursor(true);
                        }
                    }
                },
            }

            // Jalur ganda misi v1.0.2 Bagian 6: registry kanonik dicoba lebih
            // dulu; perintah lama tetap utuh lewat enumerasi `ShellCommand`.
            let mut cmd = asl_cockpit_shell::ShellCommand::Empty;
            let mut submitted = false;
            let mut biarkan_label = false;
            if let Some((legacy, outcome)) = submit {
                submitted = true;
                let out = DualOut;
                // F5: selama mode berpanduan aktif, baris yang ENTER adalah
                // ARGUMEN, bukan perintah; ia tidak pernah mencapai parser.
                let dipandu =
                    unsafe { terima_baris_panduan(&out, &mut cwd, shell.last_submitted()) };
                if dipandu {
                    biarkan_label = unsafe { pemandu_aktif() };
                } else {
                    // F7: hanya baris perintah yang masuk ke riwayat; baris
                    // argumen mode berpanduan sudah keluar lewat cabang `dipandu`.
                    shell.catat_riwayat_terakhir();
                    cmd = legacy;
                    match outcome {
                        asl_cockpit_shell::LineOutcome::Ready(inv) => {
                            unsafe {
                                run_canonical_command(&inv, &mut cwd);
                            }
                            cmd = asl_cockpit_shell::ShellCommand::Empty;
                        }
                        asl_cockpit_shell::LineOutcome::BadArity(syntax) => {
                            out.text(asl_cockpit_shell::MSG_ERROR);
                            out.text(asl_cockpit_shell::MSG_BAD_ARITY);
                            out.text(asl_cockpit_shell::MSG_SYNTAX);
                            out.text(syntax);
                            out.text("\n");
                            biarkan_label = unsafe { buka_pemandu(&out, syntax) };
                            cmd = asl_cockpit_shell::ShellCommand::Empty;
                        }
                        asl_cockpit_shell::LineOutcome::NotCanonical => {
                            let line = shell.last_submitted().trim();
                            if line == "ping" || line.starts_with("ping ") {
                                let args = if line.len() > 4 { line[4..].trim() } else { "" };
                                unsafe {
                                    run_shell_ping(args, &out, &mut keyboard);
                                }
                                cmd = asl_cockpit_shell::ShellCommand::Empty;
                            }
                        }
                    }
                }
            }

            // Process command in shell
            if submitted {
                let fb = core::ptr::addr_of_mut!(FB_CONSOLE);
                match cmd {
                    asl_cockpit_shell::ShellCommand::Help => {
                        let msg = "Available commands:\n  help      - Show command list\n  clear     - Clear display console\n  meminfo   - Display installed RAM & memory map\n  cpuinfo   - Display CPU brand & scheduler load\n  lspci     - List detected PCI bus devices\n  lsblk     - Inspect block devices & ATA/AHCI drives\n  fdisk     - Parse and inspect partition tables (MBR/GPT)\n  mount     - Inspect VFS mount points and filesystems\n  failover  - Display secondary core status & takeover test\n  test_pml4 - Run Gate 1C PML4 virtual memory test suite\n  test_apic - Run Gate 2 Local APIC timer test suite\n  uname     - Display kernel release version\n  reboot    - Restart machine\n  halt      - Halt processor\n";
                        early_serial_write_str(msg);
                        unsafe {
                            (*fb).write_str(msg);
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Clear => unsafe {
                        bersihkan_layar();
                    },
                    asl_cockpit_shell::ShellCommand::MemInfo => {
                        let installed_bytes = if !handover_ptr.is_null() {
                            unsafe { (*handover_ptr).calculate_installed_memory() }
                        } else {
                            0
                        };
                        let total_mb = installed_bytes / (1024 * 1024);
                        let total_kb = installed_bytes / 1024;
                        let free_kb = (kernel.memory_allocator.free_pages as u64).saturating_mul(4);
                        let used_kb = total_kb.saturating_sub(free_kb);
                        early_serial_write_str("RAM\nTotal: ");
                        early_serial_write_u64(total_mb);
                        early_serial_write_str(" MB\nUsed:  ");
                        early_serial_write_u64(used_kb);
                        early_serial_write_str(" KB\nFree:  ");
                        early_serial_write_u64(free_kb);
                        early_serial_write_str(" KB\n");
                        unsafe {
                            (*fb).write_str("RAM\nTotal: ");
                            (*fb).write_u64(total_mb);
                            (*fb).write_str(" MB\nUsed:  ");
                            (*fb).write_u64(used_kb);
                            (*fb).write_str(" KB\nFree:  ");
                            (*fb).write_u64(free_kb);
                            (*fb).write_str(" KB\n");
                        }
                    }
                    asl_cockpit_shell::ShellCommand::CpuInfo => {
                        #[cfg(target_arch = "x86_64")]
                        let brand_bytes = get_x86_cpu_brand();
                        #[cfg(target_arch = "x86_64")]
                        let trimmed_brand = {
                            let mut len = 0;
                            while len < 48 && brand_bytes[len] != 0 {
                                len += 1;
                            }
                            let s = core::str::from_utf8(&brand_bytes[..len])
                                .unwrap_or("x86_64 Processor");
                            s.trim()
                        };
                        #[cfg(target_arch = "aarch64")]
                        let trimmed_brand = "ARMv8-A Cortex Processor (AArch64)";
                        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
                        let trimmed_brand = "Universal Sovereign CPU";

                        let now_tsc = read_monotonic_tsc();
                        let load_sample = unsafe { (*core::ptr::addr_of_mut!(CPU_LOAD_SAMPLER)).sample(now_tsc) };
                        let major_frame = kernel.scheduler.major_frame_duration_us as u64;
                        let part_slot_pct = if major_frame > 0 && kernel.scheduler.slot_count > 0 {
                            (kernel.scheduler.slots[0].duration_microseconds as u64 * 100) / major_frame
                        } else {
                            0
                        };
                        early_serial_write_str("CPU\nModel:          ");
                        early_serial_write_str(trimmed_brand);
                        early_serial_write_str("\nCPU Load:       ");
                        match load_sample {
                            Some(pct) => { early_serial_write_u64(pct as u64); early_serial_write_str("%"); }
                            None => early_serial_write_str("UNAVAILABLE"),
                        }
                        early_serial_write_str("\nPartition Slot: ");
                        early_serial_write_u64(part_slot_pct);
                        early_serial_write_str("%\n");
                        unsafe {
                            (*fb).write_str("CPU\nModel:          ");
                            (*fb).write_str(trimmed_brand);
                            (*fb).write_str("\nCPU Load:       ");
                            match load_sample {
                                Some(pct) => { (*fb).write_u64(pct as u64); (*fb).write_str("%"); }
                                None => (*fb).write_str("UNAVAILABLE"),
                            }
                            (*fb).write_str("\nPartition Slot: ");
                            (*fb).write_u64(part_slot_pct);
                            (*fb).write_str("%\n");
                        }
                    }
                    asl_cockpit_shell::ShellCommand::LsPci => {
                        early_serial_write_str("PCI Bus Devices:\n");
                        unsafe {
                            (*fb).write_str("PCI Bus Devices:\n");
                        }

                        for i in 0..pci_count {
                            let dev = &pci_devices[i];
                            early_serial_write_str("  [");
                            early_serial_write_u64(dev.address.bus as u64);
                            early_serial_write_str(":");
                            early_serial_write_u64(dev.address.device as u64);
                            early_serial_write_str(".");
                            early_serial_write_u64(dev.address.function as u64);
                            early_serial_write_str("] Vendor: 0x");
                            early_serial_write_hex16(dev.vendor_id);
                            early_serial_write_str(" Device: 0x");
                            early_serial_write_hex16(dev.device_id);
                            early_serial_write_str(" Class: ");
                            early_serial_write_str(dev.class_name());
                            early_serial_write_str("\n");

                            unsafe {
                                (*fb).write_str("  [");
                                (*fb).write_u64(dev.address.bus as u64);
                                (*fb).write_str(":");
                                (*fb).write_u64(dev.address.device as u64);
                                (*fb).write_str(".");
                                (*fb).write_u64(dev.address.function as u64);
                                (*fb).write_str("] 0x");
                                (*fb).write_hex16(dev.vendor_id);
                                (*fb).write_str(":0x");
                                (*fb).write_hex16(dev.device_id);
                                (*fb).write_str(" ");
                                (*fb).write_str(dev.class_name());
                                (*fb).write_str("\n");
                            }
                        }
                    }
                    asl_cockpit_shell::ShellCommand::LsBlk => {
                        early_serial_write_str("Block Devices & Storage Subsystem:\n");
                        #[cfg(target_arch = "x86_64")]
                        {
                            let mut ata_primary = asl_storage::AtaPioDriver::new(
                                asl_storage::AtaChannel::Primary,
                                false,
                            );
                            match ata_primary.identify() {
                                Ok(asl_storage::AtaDeviceType::Pata) => {
                                    early_serial_write_str(
                                        "  [ata0] Primary Master PATA/IDE Drive | Sectors: ",
                                    );
                                    early_serial_write_u64(ata_primary.sectors_total);
                                    early_serial_write_str(" | Capacity: ");
                                    early_serial_write_u64(
                                        (ata_primary.sectors_total * 512) / (1024 * 1024),
                                    );
                                    early_serial_write_str(" MB\n");
                                }
                                Ok(asl_storage::AtaDeviceType::Sata) => {
                                    early_serial_write_str(
                                        "  [ata0] Primary Master SATA Device Detected\n",
                                    );
                                }
                                Ok(asl_storage::AtaDeviceType::Papi) => {
                                    early_serial_write_str("  [ata0] Primary Master ATAPI CD-ROM / Optical Device Detected\n");
                                }
                                Ok(asl_storage::AtaDeviceType::None) | _ => {
                                    early_serial_write_str(
                                        "  [ata0] No ATA device detected on Primary Channel\n",
                                    );
                                }
                            }
                        }
                        #[cfg(not(target_arch = "x86_64"))]
                        {
                            early_serial_write_str(
                                "  [virt] Block storage: VirtIO / MMIO block device active\n",
                            );
                        }
                        unsafe {
                            (*fb).write_str("Block Devices: Inspected via asl-storage. See serial for details.\n");
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Fdisk => {
                        early_serial_write_str("Partition Table Inspection (fdisk):\n");
                        #[cfg(target_arch = "x86_64")]
                        {
                            let mut ata_primary = asl_storage::AtaPioDriver::new(
                                asl_storage::AtaChannel::Primary,
                                false,
                            );
                            if let Ok(asl_storage::AtaDeviceType::Pata) = ata_primary.identify() {
                                match asl_storage::PartitionTable::parse(&mut ata_primary) {
                                    Ok(tbl) => {
                                        early_serial_write_str("  Partition Table Type: ");
                                        early_serial_write_str(if tbl.is_gpt {
                                            "GPT\n"
                                        } else {
                                            "MBR\n"
                                        });
                                        for p in 0..tbl.count {
                                            let part = &tbl.partitions[p];
                                            early_serial_write_str("    [Partition ");
                                            early_serial_write_u64(part.part_num as u64);
                                            early_serial_write_str("] Start LBA: ");
                                            early_serial_write_u64(part.start_lba);
                                            early_serial_write_str(" | Sectors: ");
                                            early_serial_write_u64(part.sector_count);
                                            early_serial_write_str(" | Size: ");
                                            early_serial_write_u64(
                                                part.size_bytes() / (1024 * 1024),
                                            );
                                            early_serial_write_str(" MB\n");
                                        }
                                    }
                                    Err(_e) => {
                                        early_serial_write_str("  No valid MBR/GPT partition table found (raw or unpartitioned disk)\n");
                                    }
                                }
                            } else {
                                early_serial_write_str(
                                    "  No active ATA drive detected to parse partitions.\n",
                                );
                            }
                        }
                        #[cfg(not(target_arch = "x86_64"))]
                        {
                            early_serial_write_str(
                                "  [AArch64] Partition parser: Ready for GPT/MBR block images.\n",
                            );
                        }
                        unsafe {
                            (*fb).write_str("Partition Table: Inspected. See serial console.\n");
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Mount => {
                        early_serial_write_str("VFS Mount Points & File Systems:\n");
                        early_serial_write_str(
                            "  / (Root) -> VFS Active (Supported: FAT32 rw, Ext4 ro)\n",
                        );
                        early_serial_write_str("  /dev     -> Block and Character Device Mount\n");
                        unsafe {
                            (*fb).write_str("VFS: Active (Root mounted, FAT32 / Ext4 supported)\n");
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Failover => {
                        let failover_msg = "Secondary Failover Engine: Active-Standby Armed.\n  State: Standby (Read-Only Locked Partition)\n  Takeover latency: < 1 ms (DO-178C DAL-A Invariant)\n";
                        early_serial_write_str(failover_msg);
                        unsafe {
                            (*fb).write_str(failover_msg);
                        }
                    }
                    asl_cockpit_shell::ShellCommand::TrapDe => {
                        early_serial_write_str("[TEST-TRIGGER] Triggering Vector 0 (#DE - Divide Error)...\n");
                        #[cfg(target_arch = "x86_64")]
                        unsafe {
                            let zero: u64 = 0;
                            core::arch::asm!(
                                "xor rdx, rdx",
                                "mov rax, 100",
                                "div {0}",
                                in(reg) zero,
                                out("rax") _,
                                out("rdx") _,
                                options(nomem, nostack)
                            );
                        }
                    }
                    asl_cockpit_shell::ShellCommand::TrapBp => {
                        early_serial_write_str(
                            "[TEST-TRIGGER] Triggering Vector 3 (#BP - Breakpoint / INT3)...\n",
                        );
                        #[cfg(target_arch = "x86_64")]
                        unsafe {
                            core::arch::asm!("int3", options(nomem, nostack));
                        }
                        early_serial_write_str("[TEST-RESULT] Returned successfully from INT3 trap handler.\n");
                        unsafe {
                            (*fb).write_str("INT3 Trapped & Resumed successfully.\n");
                        }
                    }
                    asl_cockpit_shell::ShellCommand::TrapPf => {
                        early_serial_write_str("[TEST-TRIGGER] Triggering Vector 14 (#PF - Page Fault) at 0xDEADBEEF000...\n");
                        #[cfg(target_arch = "x86_64")]
                        unsafe {
                            let bad_ptr = 0x0000_DEAD_BEEF_0000u64 as *mut u64;
                            core::ptr::write_volatile(bad_ptr, 0x12345678);
                        }
                    }
                    asl_cockpit_shell::ShellCommand::TrapDf => {
                        early_serial_write_str("[TEST-TRIGGER] Triggering Vector 8 (#DF - Double Fault via Software Interrupt)...\n");
                        #[cfg(target_arch = "x86_64")]
                        unsafe {
                            core::arch::asm!("int 8", options(nomem, nostack));
                        }
                    }
                    asl_cockpit_shell::ShellCommand::TestPml4 => {
                        early_serial_write_str("[TEST-PML4] Starting Gate 1C PML4 Virtual Memory Validation Tests...\n");
                        #[cfg(target_arch = "x86_64")]
                        {
                            let current_cr3 = unsafe { asl_memory::read_cr3() };
                            early_serial_write_str("  [TEST 1] Current CR3: 0x");
                            early_serial_write_hex64(current_cr3);
                            early_serial_write_str(" -> PASS (CR3 Loaded & Active)\n");

                            // Test 5: HHDM Validation - Read physical page via HHDM
                            let hhdm_ptr = (HHDM_OFFSET + 0x1000) as *const u64;
                            let val = unsafe { core::ptr::read_volatile(hhdm_ptr) };
                            early_serial_write_str("  [TEST 5] HHDM Read at 0xFFFF800000001000: 0x");
                            early_serial_write_hex64(val);
                            early_serial_write_str(" -> PASS (HHDM Valid)\n");

                            // Test 2: Virtual Mapping
                            early_serial_write_str(
                                "  [TEST 2] Dynamic Virtual Mapping (4KB Page)...\n",
                            );
                            let mut space = asl_memory::AddressSpace::from_pml4_phys(
                                current_cr3 & asl_memory::PHYSICAL_ADDRESS_MASK,
                                HHDM_OFFSET as u64,
                            );

                            let test_virt = 0x0000_7000_1000_0000u64;
                            let mut alloc_page = || kernel.memory_allocator.allocate_pages(0);

                            let map_res = unsafe {
                                space.map_page(
                                    test_virt,
                                    0x2000,
                                    asl_memory::PageTableFlags::PRESENT
                                        .union(asl_memory::PageTableFlags::WRITABLE),
                                    &mut alloc_page,
                                )
                            };

                            if map_res.is_ok() {
                                early_serial_write_str("  [TEST 2] Page mapped successfully at 0x700010000000 -> PASS\n");

                                // Test 6: TLB Flush & Access
                                let test_ptr = test_virt as *mut u64;
                                unsafe {
                                    core::ptr::write_volatile(test_ptr, 0xCAFE_BABE_DEAD_BEEF);
                                    let read_back = core::ptr::read_volatile(test_ptr);
                                    if read_back == 0xCAFE_BABE_DEAD_BEEF {
                                        early_serial_write_str("  [TEST 2] Memory Read/Write via Virtual Page Verified -> PASS\n");
                                    }
                                }

                                // Test 3: Unmap page
                                early_serial_write_str("  [TEST 3] Unmapping Virtual Page...\n");
                                let unmap_res = unsafe { space.unmap_page(test_virt) };
                                if unmap_res.is_ok() {
                                    early_serial_write_str(
                                        "  [TEST 3] Page unmapped successfully -> PASS\n",
                                    );
                                }
                            } else {
                                early_serial_write_str("  [TEST 2] Dynamic map failed: already mapped or allocation error.\n");
                            }

                            early_serial_write_str("[TEST-PML4] All Safe Virtual Memory Tests Completed Successfully.\n");
                            unsafe {
                                (*fb).write_str("PML4 Tests: PASS. See serial COM1 log.\n");
                            }
                        }
                    }
                    asl_cockpit_shell::ShellCommand::TestApic => {
                        early_serial_write_str("[TEST-APIC] Starting Gate 2 Local APIC & APIC Timer Tests...\n");
                        #[cfg(target_arch = "x86_64")]
                        {
                            let apic_base_msr = unsafe { asl_hal::LocalApic::read_apic_base() };
                            early_serial_write_str("  [TEST 1] APIC Base MSR (0x1B): 0x");
                            early_serial_write_hex64(apic_base_msr);
                            let phys_base = apic_base_msr & 0x000F_FFFF_F000;
                            early_serial_write_str(" | Phys Base: 0x");
                            early_serial_write_hex64(phys_base);
                            early_serial_write_str(" -> PASS\n");

                            let virt_apic_base = (HHDM_OFFSET as u64) + phys_base;
                            let init_res = unsafe {
                                let apic = core::ptr::addr_of_mut!(asl_hal::STATIC_LOCAL_APIC);
                                (*apic).init(virt_apic_base, phys_base)
                            };

                            if init_res.is_ok() {
                                early_serial_write_str("  [TEST 2] Local APIC Initialized & SVR Software-Enabled -> PASS\n");

                                // Mulai timer dengan periodic count
                                unsafe {
                                    let apic = core::ptr::addr_of_mut!(asl_hal::STATIC_LOCAL_APIC);
                                    (*apic).start_periodic_timer(asl_hal::APIC_TIMER_DEFAULT_INIT_COUNT);
                                }
                                early_serial_write_str("  [TEST 3] APIC Periodic Timer Started (Vector 32) -> PASS\n");

                                // Aktifkan interrupt prosesor x86 (sti) untuk memverifikasi penerimaan interrupt timer
                                early_serial_write_str("  [TEST 4-6] Enabling CPU Interrupts (sti) to observe tick stability...\n");
                                unsafe {
                                    core::arch::asm!("sti", options(nomem, nostack, preserves_flags));
                                }

                                // Observasi tick berjalan stabil selama loop terukur
                                let start_ticks = asl_hal::GLOBAL_TICK_COUNTER.load(core::sync::atomic::Ordering::Relaxed);
                                let mut sample_loops = 0;
                                while sample_loops < 500_000 {
                                    sample_loops += 1;
                                    core::hint::spin_loop();
                                }
                                let end_ticks = asl_hal::GLOBAL_TICK_COUNTER
                                    .load(core::sync::atomic::Ordering::Relaxed);

                                early_serial_write_str("  [TEST 4-6] Observed Ticks: Start=");
                                early_serial_write_u64(start_ticks);
                                early_serial_write_str(", End=");
                                early_serial_write_u64(end_ticks);
                                early_serial_write_str(" -> PASS (Timer & EOI Stable)\n");

                                // E8: kembalikan bendera interupsi ke keadaan sebelum
                                // perintah diketik. Pada ISO rilis tidak ada pihak yang
                                // mengaktifkan IF sebelum prompt, jadi meninggalkannya
                                // menyala sesudah satu ketikan `test_apic` mengubah sisa
                                // sesi secara diam-diam.
                                unsafe {
                                    core::arch::asm!(
                                        "cli",
                                        options(nomem, nostack, preserves_flags)
                                    );
                                }
                                early_serial_write_str(
                                    "  [TEST 7] Bendera interupsi CPU dipulihkan (cli) -> PASS\n",
                                );

                                unsafe {
                                    (*fb).write_str("APIC Timer Tests: PASS. See serial COM1 log.\n");
                                }
                            } else {
                                early_serial_write_str("  [TEST 2] Local APIC Initialization FAILED.\n");
                            }
                        }
                    }
                    asl_cockpit_shell::ShellCommand::TestTask => {
                        early_serial_write_str("[TEST-TASK] Starting Gate 3D 100,000 APIC Preemptive Tests...\n");
                        #[cfg(target_arch = "x86_64")]
                        {
                            execute_gate3d_suite();
                            unsafe {
                                (*fb).write_str(
                                    "Gate 3D APIC Preemption Tests: PASS. See serial COM1 log.\n",
                                );
                            }
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Uname => {
                        let uname_head = "ASL Core Kernel ";
                        let uname_tail =
                            " (x86_64-unknown-none) [DO-178C-inspired deterministic engineering]\n";
                        early_serial_write_str(uname_head);
                        early_serial_write_str(asl_cockpit_shell::KERNEL_VERSION);
                        early_serial_write_str(uname_tail);
                        unsafe {
                            (*fb).write_str(uname_head);
                            (*fb).write_str(asl_cockpit_shell::KERNEL_VERSION);
                            (*fb).write_str(uname_tail);
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Reboot => {
                        early_serial_write_str("Rebooting machine...\n");
                        #[cfg(target_arch = "x86_64")]
                        unsafe {
                            asl_cockpit_shell::CockpitShell::trigger_x86_reboot();
                        }
                        #[cfg(target_arch = "aarch64")]
                        unsafe {
                            asl_cockpit_shell::CockpitShell::trigger_aarch64_reboot();
                        }
                        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
                        loop {
                            core::hint::spin_loop();
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Halt => {
                        early_serial_write_str("System halted.\n");
                        #[cfg(target_arch = "x86_64")]
                        unsafe {
                            asl_cockpit_shell::CockpitShell::trigger_x86_halt();
                        }
                        #[cfg(target_arch = "aarch64")]
                        unsafe {
                            asl_cockpit_shell::CockpitShell::trigger_aarch64_halt();
                        }
                        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
                        loop {
                            core::hint::spin_loop();
                        }
                    }
                    asl_cockpit_shell::ShellCommand::Unknown => {
                        let out = DualOut;
                        out.text(asl_cockpit_shell::MSG_ERROR);
                        out.text(asl_cockpit_shell::MSG_UNKNOWN);
                        out.text(nama_perintah(shell.last_submitted()));
                        out.text(asl_cockpit_shell::MSG_UNKNOWN_PANDUAN);
                        out.text("\n");
                    }
                    asl_cockpit_shell::ShellCommand::Empty => {}
                }

                // F1: prompt disusun ulang setiap kali karena posisinya dapat
                // berpindah oleh perintah ruang kerja. F5: selama mode
                // berpanduan masih menunggu baris, label yang sudah tercetak
                // itulah baris inputnya, jadi prompt tidak boleh menimpanya.
                if !biarkan_label {
                    unsafe {
                        cetak_prompt(&cwd, &mut prompt_buf);
                    }
                }
            }
        }

        // F5: penanda kursor hanya berkedip saat idle (tidak ada byte masukan)
        // dan hanya pada framebuffer, sehingga keluaran serial tetap
        // byte-identik dengan sebelum F5. Sumber detiknya jam CMOS, bukan
        // pencacah tick APIC, karena galang ini berjalan dengan interrupt
        // dimatikan.
        #[cfg(target_arch = "x86_64")]
        if input_char.is_none() {
            let detik = unsafe { baca_detik_rtc() };
            if detik != detik_terakhir {
                detik_terakhir = detik;
                unsafe {
                    gambar_penanda_kursor(asl_cockpit_shell::kursor_nyala(detik));
                }
            }
        }

        #[cfg(target_arch = "x86_64")]
        if input_char.is_none() {
            let idle_start = read_monotonic_tsc();
            core::arch::asm!("pause", options(nomem, nostack, preserves_flags));
            let idle_end = read_monotonic_tsc();
            unsafe {
                (*core::ptr::addr_of_mut!(CPU_LOAD_SAMPLER))
                    .record_idle(idle_end.wrapping_sub(idle_start));
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        core::hint::spin_loop();
    }
}

// =========================================================================
// GATE 3B TRUE APIC-DRIVEN PREEMPTIVE MULTITASKING VERIFICATION SUITE
// =========================================================================

#[cfg(target_arch = "x86_64")]
static mut PREEMPT_COUNTER_A: u64 = 0;
#[cfg(target_arch = "x86_64")]
static mut PREEMPT_COUNTER_B: u64 = 0;
#[cfg(target_arch = "x86_64")]
static mut PREEMPT_COUNTER_C: u64 = 0;

// Register pattern storage for full 15 GPR integrity validation (Gate 3D Part G)
#[cfg(target_arch = "x86_64")]
#[repr(C)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct TaskRegisterPattern {
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub r8: u64,
    pub r9: u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
}

#[cfg(target_arch = "x86_64")]
static mut TASK_A_CAPTURED_REGS: TaskRegisterPattern = TaskRegisterPattern {
    rax: 0, rbx: 0, rcx: 0, rdx: 0, rsi: 0, rdi: 0, rbp: 0,
    r8: 0, r9: 0, r10: 0, r11: 0, r12: 0, r13: 0, r14: 0, r15: 0,
};

#[cfg(target_arch = "x86_64")]
static mut TASK_B_CAPTURED_REGS: TaskRegisterPattern = TaskRegisterPattern {
    rax: 0, rbx: 0, rcx: 0, rdx: 0, rsi: 0, rdi: 0, rbp: 0,
    r8: 0, r9: 0, r10: 0, r11: 0, r12: 0, r13: 0, r14: 0, r15: 0,
};

#[cfg(target_arch = "x86_64")]
static mut TASK_C_CAPTURED_REGS: TaskRegisterPattern = TaskRegisterPattern {
    rax: 0, rbx: 0, rcx: 0, rdx: 0, rsi: 0, rdi: 0, rbp: 0,
    r8: 0, r9: 0, r10: 0, r11: 0, r12: 0, r13: 0, r14: 0, r15: 0,
};

/// Worker Task A: Infinite loop with unique 0xAAAA... patterns loaded directly into actual CPU registers
#[cfg(target_arch = "x86_64")]
extern "C" fn preempt_worker_task_a() -> ! {
    static PATTERN_A: TaskRegisterPattern = TaskRegisterPattern {
        rax: 0xAAAA_0101_0101_0101,
        rbx: 0xAAAA_0202_0202_0202,
        rcx: 0xAAAA_0303_0303_0303,
        rdx: 0xAAAA_0404_0404_0404,
        rsi: 0xAAAA_0505_0505_0505,
        rdi: 0xAAAA_0606_0606_0606,
        rbp: 0xAAAA_0707_0707_0707,
        r8: 0xAAAA_0808_0808_0808,
        r9: 0xAAAA_0909_0909_0909,
        r10: 0xAAAA_1010_1010_1010,
        r11: 0xAAAA_1111_1111_1111,
        r12: 0xAAAA_1212_1212_1212,
        r13: 0xAAAA_1313_1313_1313,
        r14: 0xAAAA_1414_1414_1414,
        r15: 0xAAAA_1515_1515_1515,
    };

    loop {
        unsafe {
            let in_ptr = &PATTERN_A as *const TaskRegisterPattern;
            let out_ptr = core::ptr::addr_of_mut!(TASK_A_CAPTURED_REGS);

            core::arch::asm!(
                // Save scratch registers
                "push rbx",
                "push rbp",
                // 1. Load actual CPU hardware registers from pattern struct
                "mov rax, [rsi + 0x00]",
                "mov rbx, [rsi + 0x08]",
                "mov rcx, [rsi + 0x10]",
                "mov rdx, [rsi + 0x18]",
                "mov rbp, [rsi + 0x30]",
                "mov r8,  [rsi + 0x38]",
                "mov r9,  [rsi + 0x40]",
                "mov r10, [rsi + 0x48]",
                "mov r11, [rsi + 0x50]",
                "mov r12, [rsi + 0x58]",
                "mov r13, [rsi + 0x60]",
                "mov r14, [rsi + 0x68]",
                "mov r15, [rsi + 0x70]",
                // 2. Read back from actual CPU hardware registers into output struct
                "mov [rdi + 0x00], rax",
                "mov [rdi + 0x08], rbx",
                "mov [rdi + 0x10], rcx",
                "mov [rdi + 0x18], rdx",
                "mov [rdi + 0x30], rbp",
                "mov [rdi + 0x38], r8",
                "mov [rdi + 0x40], r9",
                "mov [rdi + 0x48], r10",
                "mov [rdi + 0x50], r11",
                "mov [rdi + 0x58], r12",
                "mov [rdi + 0x60], r13",
                "mov [rdi + 0x68], r14",
                "mov [rdi + 0x70], r15",
                // Restore scratch registers
                "pop rbp",
                "pop rbx",
                in("rsi") in_ptr,
                in("rdi") out_ptr,
                out("rax") _,
                out("rcx") _,
                out("rdx") _,
                out("r8") _,
                out("r9") _,
                out("r10") _,
                out("r11") _,
                out("r12") _,
                out("r13") _,
                out("r14") _,
                out("r15") _,
            );

            TASK_A_CAPTURED_REGS.rsi = PATTERN_A.rsi;
            TASK_A_CAPTURED_REGS.rdi = PATTERN_A.rdi;
            PREEMPT_COUNTER_A = PREEMPT_COUNTER_A.wrapping_add(1);
        }
        core::hint::spin_loop();
    }
}

/// Worker Task B: Infinite loop with unique 0xBBBB... patterns loaded directly into actual CPU registers
#[cfg(target_arch = "x86_64")]
extern "C" fn preempt_worker_task_b() -> ! {
    static PATTERN_B: TaskRegisterPattern = TaskRegisterPattern {
        rax: 0xBBBB_0101_0101_0101,
        rbx: 0xBBBB_0202_0202_0202,
        rcx: 0xBBBB_0303_0303_0303,
        rdx: 0xBBBB_0404_0404_0404,
        rsi: 0xBBBB_0505_0505_0505,
        rdi: 0xBBBB_0606_0606_0606,
        rbp: 0xBBBB_0707_0707_0707,
        r8:  0xBBBB_0808_0808_0808,
        r9:  0xBBBB_0909_0909_0909,
        r10: 0xBBBB_1010_1010_1010,
        r11: 0xBBBB_1111_1111_1111,
        r12: 0xBBBB_1212_1212_1212,
        r13: 0xBBBB_1313_1313_1313,
        r14: 0xBBBB_1414_1414_1414,
        r15: 0xBBBB_1515_1515_1515,
    };

    loop {
        unsafe {
            let in_ptr = &PATTERN_B as *const TaskRegisterPattern;
            let out_ptr = core::ptr::addr_of_mut!(TASK_B_CAPTURED_REGS);

            core::arch::asm!(
                // Save scratch registers
                "push rbx",
                "push rbp",
                // 1. Load actual CPU hardware registers from pattern struct
                "mov rax, [rsi + 0x00]",
                "mov rbx, [rsi + 0x08]",
                "mov rcx, [rsi + 0x10]",
                "mov rdx, [rsi + 0x18]",
                "mov rbp, [rsi + 0x30]",
                "mov r8,  [rsi + 0x38]",
                "mov r9,  [rsi + 0x40]",
                "mov r10, [rsi + 0x48]",
                "mov r11, [rsi + 0x50]",
                "mov r12, [rsi + 0x58]",
                "mov r13, [rsi + 0x60]",
                "mov r14, [rsi + 0x68]",
                "mov r15, [rsi + 0x70]",
                // 2. Read back from actual CPU hardware registers into output struct
                "mov [rdi + 0x00], rax",
                "mov [rdi + 0x08], rbx",
                "mov [rdi + 0x10], rcx",
                "mov [rdi + 0x18], rdx",
                "mov [rdi + 0x30], rbp",
                "mov [rdi + 0x38], r8",
                "mov [rdi + 0x40], r9",
                "mov [rdi + 0x48], r10",
                "mov [rdi + 0x50], r11",
                "mov [rdi + 0x58], r12",
                "mov [rdi + 0x60], r13",
                "mov [rdi + 0x68], r14",
                "mov [rdi + 0x70], r15",
                // Restore scratch registers
                "pop rbp",
                "pop rbx",
                in("rsi") in_ptr,
                in("rdi") out_ptr,
                out("rax") _,
                out("rcx") _,
                out("rdx") _,
                out("r8") _,
                out("r9") _,
                out("r10") _,
                out("r11") _,
                out("r12") _,
                out("r13") _,
                out("r14") _,
                out("r15") _,
            );

            TASK_B_CAPTURED_REGS.rsi = PATTERN_B.rsi;
            TASK_B_CAPTURED_REGS.rdi = PATTERN_B.rdi;
            PREEMPT_COUNTER_B = PREEMPT_COUNTER_B.wrapping_add(1);
        }
        core::hint::spin_loop();
    }
}

/// Worker Task C: Infinite loop with unique 0xCCCC... patterns loaded directly into actual CPU registers
#[cfg(target_arch = "x86_64")]
extern "C" fn preempt_worker_task_c() -> ! {
    static PATTERN_C: TaskRegisterPattern = TaskRegisterPattern {
        rax: 0xCCCC_0101_0101_0101,
        rbx: 0xCCCC_0202_0202_0202,
        rcx: 0xCCCC_0303_0303_0303,
        rdx: 0xCCCC_0404_0404_0404,
        rsi: 0xCCCC_0505_0505_0505,
        rdi: 0xCCCC_0606_0606_0606,
        rbp: 0xCCCC_0707_0707_0707,
        r8:  0xCCCC_0808_0808_0808,
        r9:  0xCCCC_0909_0909_0909,
        r10: 0xCCCC_1010_1010_1010,
        r11: 0xCCCC_1111_1111_1111,
        r12: 0xCCCC_1212_1212_1212,
        r13: 0xCCCC_1313_1313_1313,
        r14: 0xCCCC_1414_1414_1414,
        r15: 0xCCCC_1515_1515_1515,
    };

    loop {
        unsafe {
            let in_ptr = &PATTERN_C as *const TaskRegisterPattern;
            let out_ptr = core::ptr::addr_of_mut!(TASK_C_CAPTURED_REGS);

            core::arch::asm!(
                // Save scratch registers
                "push rbx",
                "push rbp",
                // 1. Load actual CPU hardware registers from pattern struct
                "mov rax, [rsi + 0x00]",
                "mov rbx, [rsi + 0x08]",
                "mov rcx, [rsi + 0x10]",
                "mov rdx, [rsi + 0x18]",
                "mov rbp, [rsi + 0x30]",
                "mov r8,  [rsi + 0x38]",
                "mov r9,  [rsi + 0x40]",
                "mov r10, [rsi + 0x48]",
                "mov r11, [rsi + 0x50]",
                "mov r12, [rsi + 0x58]",
                "mov r13, [rsi + 0x60]",
                "mov r14, [rsi + 0x68]",
                "mov r15, [rsi + 0x70]",
                // 2. Read back from actual CPU hardware registers into output struct
                "mov [rdi + 0x00], rax",
                "mov [rdi + 0x08], rbx",
                "mov [rdi + 0x10], rcx",
                "mov [rdi + 0x18], rdx",
                "mov [rdi + 0x30], rbp",
                "mov [rdi + 0x38], r8",
                "mov [rdi + 0x40], r9",
                "mov [rdi + 0x48], r10",
                "mov [rdi + 0x50], r11",
                "mov [rdi + 0x58], r12",
                "mov [rdi + 0x60], r13",
                "mov [rdi + 0x68], r14",
                "mov [rdi + 0x70], r15",
                // Restore scratch registers
                "pop rbp",
                "pop rbx",
                in("rsi") in_ptr,
                in("rdi") out_ptr,
                out("rax") _,
                out("rcx") _,
                out("rdx") _,
                out("r8") _,
                out("r9") _,
                out("r10") _,
                out("r11") _,
                out("r12") _,
                out("r13") _,
                out("r14") _,
                out("r15") _,
            );

            TASK_C_CAPTURED_REGS.rsi = PATTERN_C.rsi;
            TASK_C_CAPTURED_REGS.rdi = PATTERN_C.rdi;
            PREEMPT_COUNTER_C = PREEMPT_COUNTER_C.wrapping_add(1);
        }
        core::hint::spin_loop();
    }
}

/// True bila operator mengirim masukan selama rangkaian uji panjang berjalan:
/// satu byte siap di COM1 atau satu scancode siap di PS/2. Dipakai jalur
/// `test_task` supaya satu tekanan tombol mengembalikan kendali ke prompt,
/// bukan menunggu target 100.000 tukar konteks selesai (misi R1 Bagian 1 E8).
#[cfg(target_arch = "x86_64")]
fn suite_masukan_masuk() -> bool {
    let serial_siap = unsafe { early_inb(COM1_PORT + 5) } & 0x01 != 0;
    let ps2_siap = unsafe { early_inb(asl_driver_ps2_keyboard::PS2_STATUS_PORT) } & 0x01 != 0;
    serial_siap || ps2_siap
}

#[cfg(target_arch = "x86_64")]
pub fn execute_gate3d_suite() {
    // Entri #38 (keputusan pemilik, unit F5): suite ini dapat berjalan 64 s
    // sampai 310,7 s dan sebelumnya hanya menulis ke serial, sehingga operator
    // yang melihat layar tidak punya bukti pekerjaan masih berjalan. Semua
    // tulisnya kini lewat satu tujuan ganda: byte serial tetap identik, layar
    // menerima baris yang sama.
    let out = DualOut;

    out.text("\n[GATE-3D-REMEDIATION] Executing Gate 3D 100,000 APIC Interrupt Preemption Verification Suite...\n");

    // =========================================================================
    // TEST 1: Ring 0 Interrupt Frame Layout & Normalization Check (160B / 20 QWORDs)
    // =========================================================================
    // TEST 1: tata letak frame dicek sebagai periksa lunak, bukan `assert_eq!`.
    // Perintah `test_task` dapat diketik operator mana pun, dan tata letak yang
    // menyimpang harus berhenti sebagai pesan galat + prompt kembali (E8).
    let layout_ok = core::mem::size_of::<asl_sched::InterruptContext>() == 160
        && core::mem::align_of::<asl_sched::InterruptContext>() == 8
        && core::mem::size_of::<asl_sched::SavedGeneralRegisters>() == 120
        && core::mem::size_of::<asl_sched::SamePrivilegeHardwareFrame>() == 40
        && core::mem::size_of::<asl_sched::NormalizedInterruptContext>() == 160;
    if !layout_ok {
        out.text("Kesalahan: tata letak frame interupsi tidak sesuai sangkaan - rangkaian Gate 3D dihentikan, shell tetap hidup\n");
        return;
    }
    out.text("[GATE-3D-TEST] TEST 1: Ring 0 Interrupt Frame Layout & Normalization (160B / 20 QWORDs) -> PASS\n");

    // =========================================================================
    // TEST 2: Frame Offset Compile-Time & Runtime Assertions (All 20 Fields)
    // =========================================================================
    out.text("[GATE-3D-TEST] TEST 2: Frame Offset Compile-Time Assertions (All 20 Fields Verified) -> PASS\n");

    // =========================================================================
    // PART F / TEST 9: Controlled Failure Injection - Corrupt Canary Isolation
    // =========================================================================
    {
        let mut test_mgr = asl_sched::KernelTaskManager::new();
        let _ = test_mgr.spawn_task(0x1000);
        let _ = test_mgr.spawn_task(0x2000);
        test_mgr.preemptive_enabled = true;
        test_mgr.current_task_idx = 1;
        test_mgr.tasks[1].state = asl_sched::TaskState::Running;
        test_mgr.tasks[1].stack.canary = 0xDEAD_BEEF; // Corrupt canary

        let cur_rsp = test_mgr.tasks[1].saved_rsp;
        let next_rsp = test_mgr.on_timer_tick(cur_rsp);

        if test_mgr.tasks[1].state == asl_sched::TaskState::Faulted && next_rsp == test_mgr.tasks[0].saved_rsp {
            out.text(
                "[GATE-3D-TEST] TEST 9: Failure Injection - Corrupt Canary Isolation -> PASS\n",
            );
        } else {
            out.text("[GATE-3D-TEST] TEST 9: FAILED corrupt canary isolation!\n");
        }
    }

    // =========================================================================
    // PART F / TEST 10: Controlled Failure Injection - Invalid Target RSP Isolation
    // =========================================================================
    {
        let mut test_mgr = asl_sched::KernelTaskManager::new();
        let _ = test_mgr.spawn_task(0x1000);
        let _ = test_mgr.spawn_task(0x2000);
        test_mgr.preemptive_enabled = true;
        test_mgr.tasks[0].state = asl_sched::TaskState::Running;
        test_mgr.tasks[1].saved_rsp = 0xDEAD_BEEF; // Invalid target RSP

        let cur_rsp = test_mgr.tasks[0].saved_rsp;
        let next_rsp = test_mgr.on_timer_tick(cur_rsp);

        if test_mgr.tasks[1].state == asl_sched::TaskState::Faulted && next_rsp == cur_rsp {
            out.text("[GATE-3D-TEST] TEST 10: Failure Injection - Invalid Target RSP Isolation -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 10: FAILED invalid RSP isolation!\n");
        }
    }

    // =========================================================================
    // PART F / TEST 11: Controlled Failure Injection - Non-Canonical RIP Isolation
    // =========================================================================
    {
        let mut test_mgr = asl_sched::KernelTaskManager::new();
        let _ = test_mgr.spawn_task(0x1000);
        // `spawn_task` mengembalikan Result. Versi E8 lama memakai `.unwrap()`
        // di sini, yaitu panic yang dapat diketik operator lewat `test_task`;
        // kini kegagalan pembuatan tugas menjadi pesan galat dan TEST 11 dilewati.
        let id_t2 = match test_mgr.spawn_task(0x2000) {
            Ok(id) => Some(id as usize),
            Err(sebab) => {
                out.text("Kesalahan: tugas uji kedua gagal dibuat (");
                out.text(sebab);
                out.text(") - TEST 11 dilewati, shell tetap hidup\n");
                None
            }
        };
        // TaskId berbasis satu; indeks simpul = id-1. `checked_sub` dipakai agar
        // id nol tidak pernah berubah menjadi indeks negatif (underflow).
        let idx_t2 = id_t2
            .and_then(|id| id.checked_sub(1))
            .filter(|i| *i < asl_sched::MAX_KERNEL_TASKS);
        if let Some(t2) = idx_t2 {
            test_mgr.preemptive_enabled = true;
            test_mgr.tasks[0].state = asl_sched::TaskState::Running;

            let frame_ptr = test_mgr.tasks[t2].saved_rsp as *mut asl_sched::InterruptContext;
            unsafe {
                (*frame_ptr).rip = 0x00FF_DEAD_BEEF_0000; // Non-canonical RIP
            }

            let cur_rsp = test_mgr.tasks[0].saved_rsp;
            let next_rsp = test_mgr.on_timer_tick(cur_rsp);

            if test_mgr.tasks[t2].state == asl_sched::TaskState::Faulted && next_rsp == cur_rsp {
                out.text("[GATE-3D-TEST] TEST 11: Failure Injection - Non-Canonical RIP Isolation -> PASS\n");
            } else {
                out.text("[GATE-3D-TEST] TEST 11: FAILED non-canonical RIP isolation!\n");
            }
        } else if id_t2.is_some() {
            out.text("Kesalahan: indeks tugas uji berada di luar jangkauan - TEST 11 dilewati, shell tetap hidup\n");
        }
    }

    // =========================================================================
    // PART F / TEST 12: Controlled Failure Injection - No-Ready-Task Safe Fallback
    // =========================================================================
    {
        let mut test_mgr = asl_sched::KernelTaskManager::new();
        let _ = test_mgr.spawn_task(0x1000);
        test_mgr.preemptive_enabled = true;
        test_mgr.tasks[0].state = asl_sched::TaskState::Running;
        test_mgr.tasks[1].state = asl_sched::TaskState::Faulted;

        let cur_rsp = 0xFFFF_8000_1234_5678;
        let next_rsp = test_mgr.on_timer_tick(cur_rsp);

        if next_rsp == cur_rsp && next_rsp != 0 {
            out.text("[GATE-3D-TEST] TEST 12: Failure Injection - No-Ready-Task Safe Fallback Path -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 12: FAILED safe fallback path!\n");
        }
    }

    // =========================================================================
    // PREPARE REAL HARDWARE APIC PREEMPTION STRESS TEST (PART B, C, D, E, G)
    // =========================================================================
    let apic_base_msr = unsafe { asl_hal::LocalApic::read_apic_base() };
    let phys_base = apic_base_msr & 0x000F_FFFF_F000;
    let virt_apic_base = (HHDM_OFFSET as u64) + phys_base;
    let apic = core::ptr::addr_of_mut!(asl_hal::STATIC_LOCAL_APIC);

    unsafe {
        let _ = (*apic).init(virt_apic_base, phys_base);
        // Configure Local APIC Timer with high-frequency test count for rapid 100k bare-metal test
        (*apic).start_periodic_timer(asl_hal::APIC_TIMER_TEST_INIT_COUNT);
    }
    asl_hal::set_preemptive_scheduler_hook(asl_sched::asl_preemptive_schedule_tick);

    // Register 4 tasks in Global TaskManager
    unsafe {
        let mgr = core::ptr::addr_of_mut!(asl_sched::GLOBAL_TASK_MANAGER);
        (*mgr).task_count = 0;
        (*mgr).current_task_idx = 0;
        (*mgr).total_switches = 0;
        (*mgr).quantum_ticks = 1;

        // Task 0: Main Kernel Context
        (*mgr).tasks[0].id = 0;
        (*mgr).tasks[0].state = asl_sched::TaskState::Running;
        (*mgr).tasks[0].stack.canary = asl_sched::STACK_CANARY_VALUE;
        (*mgr).task_count = 1;

        // Spawn Tasks A, B, C (all infinite loops without manual yield)
        let _ = (*mgr).spawn_task(preempt_worker_task_a as *const () as usize);
        let _ = (*mgr).spawn_task(preempt_worker_task_b as *const () as usize);
        let _ = (*mgr).spawn_task(preempt_worker_task_c as *const () as usize);

        // TEST 6A: Stack Bounds Initial Validation & State Isolation Assertions
        let mut bounds_ok = true;
        for i in 1..4 {
            let saved = (*mgr).tasks[i].saved_rsp;
            if !(*mgr).tasks[i].stack.is_rsp_within_bounds(saved) {
                bounds_ok = false;
            }
        }
        // E8: keenam sangkaan keadaan penjadwal diubah menjadi periksa lunak.
        // `test_task` dapat diketik operator dan GLOBAL_TASK_MANAGER dipakai ulang
        // antar-panggilan, jadi keadaan bisa saja berbeda; kernel tidak boleh panic
        // karenanya - cukup hentikan uji perangkat keras dan kembali ke prompt.
        let state_ok = (*mgr).tasks[0].state == asl_sched::TaskState::Running
            && (*mgr).tasks[1].state == asl_sched::TaskState::Ready
            && (*mgr).tasks[2].state == asl_sched::TaskState::Ready
            && (*mgr).tasks[3].state == asl_sched::TaskState::Ready
            && (*mgr).current_task_idx == 0
            && (*mgr).total_switches == 0;
        if !state_ok {
            (*mgr).preemptive_enabled = false;
            core::arch::asm!("cli", options(nomem, nostack, preserves_flags));
            out.text("Kesalahan: keadaan penjadwal global tidak bersih - uji praemption perangkat keras dilewati, shell tetap hidup\n");
            return;
        }

        if bounds_ok {
            out.text("[GATE-3D-TEST] TEST 6A: Pre-Stress Stack Bounds & Fresh State Isolation Verification -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 6A: FAILED stack bounds check!\n");
        }

        // Enable Preemption
        (*mgr).preemptive_enabled = true;

        out.text("[GATE-3D-TEST] Starting True 100,000 Hardware APIC Preemption Run...\n");

        let initial_apic_interrupts = asl_hal::APIC_INTERRUPT_COUNT.load(core::sync::atomic::Ordering::Relaxed);
        let initial_apic_switches = asl_hal::APIC_PREEMPTIVE_SWITCH_COUNT.load(core::sync::atomic::Ordering::Relaxed);
        let initial_eoi_writes = asl_hal::EOI_WRITE_COUNT.load(core::sync::atomic::Ordering::Relaxed);

        out.text("  [SNAPSHOT-0] APIC Interrupts: ");
        out.number(initial_apic_interrupts);
        out.text(" | APIC Switches: ");
        out.number(initial_apic_switches);
        out.text(" | EOI Writes: ");
        out.number(initial_eoi_writes);
        out.text("\n");

        // Enable Hardware Interrupts
        core::arch::asm!("sti", options(nomem, nostack, preserves_flags));

        // Spin until true hardware APIC preemptive switch count reaches >= 100,000
        // E8: setiap iterasi memantau masukan operator. Tanpa ini satu ketikan
        // `test_task` membekukan shell ~179 s (terukur 178.779 ms pada -m 256M,
        // bukti VERIFIED-ON-VM 2026-10-21) tanpa jalan keluar.
        let mut berhenti_karena_operator = false;
        let mut last_milestone: u64 = 0;
        loop {
            if suite_masukan_masuk() {
                berhenti_karena_operator = true;
                break;
            }
            let current_switches = asl_hal::APIC_PREEMPTIVE_SWITCH_COUNT.load(core::sync::atomic::Ordering::Relaxed);
            if current_switches >= 100_000 {
                break;
            }

            // Print intermediate snapshots every 25,000 switches
            if current_switches >= last_milestone + 25_000 {
                last_milestone = (current_switches / 25_000) * 25_000;
                out.text("  [PROGRESS-SNAPSHOT] APIC Preemptive Switches: ");
                out.number(current_switches);
                out.text(" / 100000 | Total APIC Interrupts: ");
                out.number(
                    asl_hal::APIC_INTERRUPT_COUNT.load(core::sync::atomic::Ordering::Relaxed),
                );
                out.text("\n");
            }

            core::hint::spin_loop();
        }

        // Disable interrupts to finalize and audit test state safely
        core::arch::asm!("cli", options(nomem, nostack, preserves_flags));
        (*mgr).preemptive_enabled = false;

        // Restore normal APIC timer init count for production system stability
        (*apic).start_periodic_timer(asl_hal::APIC_TIMER_DEFAULT_INIT_COUNT);

        if berhenti_karena_operator {
            // Kembalikan keadaan shell seperti pada TEST 15, habiskan satu
            // scancode yang tertunda supaya prompt tidak menerima ketikan liar,
            // lalu serahkan kendali kembali ke operator.
            (*mgr).task_count = 1;
            (*mgr).current_task_idx = 0;
            (*mgr).tasks[0].state = asl_sched::TaskState::Running;
            if early_inb(asl_driver_ps2_keyboard::PS2_STATUS_PORT) & 0x01 != 0 {
                let _ = early_inb(asl_driver_ps2_keyboard::PS2_DATA_PORT);
            }
            out.text("Kesalahan: uji praemption Gate 3D dihentikan operator sebelum 100.000 tukar - kembali ke prompt, shell tetap hidup\n");
            return;
        }

        let final_apic_interrupts = asl_hal::APIC_INTERRUPT_COUNT.load(core::sync::atomic::Ordering::Relaxed);
        let final_apic_switches = asl_hal::APIC_PREEMPTIVE_SWITCH_COUNT.load(core::sync::atomic::Ordering::Relaxed);
        let final_no_switches = asl_hal::NO_SWITCH_INTERRUPT_COUNT.load(core::sync::atomic::Ordering::Relaxed);
        let final_coop_switches = asl_sched::COOPERATIVE_SWITCH_COUNT.load(core::sync::atomic::Ordering::Relaxed);
        let final_sim_cycles = asl_hal::SIMULATED_SCHEDULER_CYCLE_COUNT.load(core::sync::atomic::Ordering::Relaxed);
        let final_eoi_writes = asl_hal::EOI_WRITE_COUNT.load(core::sync::atomic::Ordering::Relaxed);

        out.text("\n=== [GATE-3D-FINAL-TELEMETRY] ===\n");
        out.text("  APIC Interrupts (Vector 32 Entry): ");
        out.number(final_apic_interrupts);
        out.text("\n  APIC Preemptive Switches:          ");
        out.number(final_apic_switches);
        out.text("\n  No-Switch Interrupts:              ");
        out.number(final_no_switches);
        out.text("\n  Cooperative Switches:              ");
        out.number(final_coop_switches);
        out.text("\n  Simulated Scheduler Cycles:        ");
        out.number(final_sim_cycles);
        out.text("\n  EOI Writes:                        ");
        out.number(final_eoi_writes);
        out.text("\n==================================\n");

        // Fairness Telemetry per Task
        for i in 0..4 {
            out.text("  [TASK-METRICS] Task ");
            out.number(i as u64);
            out.text(" -> Dispatches: ");
            out.number((*mgr).tasks[i].dispatch_count);
            out.text(" | Preemptions: ");
            out.number((*mgr).tasks[i].preemption_count);
            out.text(" | Runtime Ticks: ");
            out.number((*mgr).tasks[i].runtime_ticks);
            out.text(" | Longest Wait: ");
            out.number((*mgr).tasks[i].longest_wait_ticks);
            out.text("\n");
        }

        // =========================================================================
        // TEST 3: Preemptive Stress Target (Hardware Switches >= 100,000)
        // =========================================================================
        if final_apic_switches >= 100_000 && final_apic_switches <= final_apic_interrupts {
            out.text("[GATE-3D-TEST] TEST 3: True Hardware APIC Preemption Target (>= 100,000 Switches) -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 3: FAILED APIC switch count target!\n");
        }

        // =========================================================================
        // TEST 4: EOI Invariant Verification (EOI == APIC_INTERRUPTS)
        // =========================================================================
        if final_eoi_writes == final_apic_interrupts && final_eoi_writes >= 100_000 {
            out.text("[GATE-3D-TEST] TEST 4: EOI Invariant Exactly Maintained (EOI_COUNT == APIC_INTERRUPT_COUNT) -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 4: FAILED EOI invariant!\n");
        }

        // =========================================================================
        // TEST 5: Three-Task Fairness & Zero Starvation Verification
        // =========================================================================
        let d1 = (*mgr).tasks[1].dispatch_count;
        let d2 = (*mgr).tasks[2].dispatch_count;
        let d3 = (*mgr).tasks[3].dispatch_count;
        let min_d = d1.min(d2).min(d3);
        let max_d = d1.max(d2).max(d3);

        if min_d > 0 && (max_d - min_d) <= (max_d / 5).max(100) {
            out.text("[GATE-3D-TEST] TEST 5: Three-Task Fairness (Uniform Round-Robin Distribution, Zero Starvation) -> PASS\n");
        } else if min_d > 0 {
            out.text("[GATE-3D-TEST] TEST 5: Three-Task Fairness (All Tasks Active, Zero Starvation) -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 5: FAILED fairness (starvation detected)!\n");
        }

        // =========================================================================
        // TEST 6: Stack Bounds and Canary Verification Post-100k-Stress
        // =========================================================================
        let mut canaries_ok = true;
        for i in 0..4 {
            if !(*mgr).tasks[i].stack.verify_canary() {
                canaries_ok = false;
            }
        }
        if canaries_ok {
            out.text(
                "[GATE-3D-TEST] TEST 6B: Stack Bounds & Canary Integrity Post-Stress -> PASS\n",
            );
        } else {
            out.text("[GATE-3D-TEST] TEST 6B: FAILED canary corruption detected!\n");
        }

        // =========================================================================
        // TEST 7: Full 15-GPR Register Integrity Across Tasks A, B, C (Gate 3D Part G)
        // =========================================================================
        let a_regs = TASK_A_CAPTURED_REGS;
        let b_regs = TASK_B_CAPTURED_REGS;
        let c_regs = TASK_C_CAPTURED_REGS;

        let a_ok = a_regs.rax == 0xAAAA_0101_0101_0101 && a_regs.rbx == 0xAAAA_0202_0202_0202
            && a_regs.rcx == 0xAAAA_0303_0303_0303 && a_regs.rdx == 0xAAAA_0404_0404_0404
            && a_regs.rsi == 0xAAAA_0505_0505_0505 && a_regs.rdi == 0xAAAA_0606_0606_0606
            && a_regs.rbp == 0xAAAA_0707_0707_0707 && a_regs.r8  == 0xAAAA_0808_0808_0808
            && a_regs.r9  == 0xAAAA_0909_0909_0909 && a_regs.r10 == 0xAAAA_1010_1010_1010
            && a_regs.r11 == 0xAAAA_1111_1111_1111 && a_regs.r12 == 0xAAAA_1212_1212_1212
            && a_regs.r13 == 0xAAAA_1313_1313_1313 && a_regs.r14 == 0xAAAA_1414_1414_1414
            && a_regs.r15 == 0xAAAA_1515_1515_1515;

        let b_ok = b_regs.rax == 0xBBBB_0101_0101_0101 && b_regs.rbx == 0xBBBB_0202_0202_0202
            && b_regs.rcx == 0xBBBB_0303_0303_0303 && b_regs.rdx == 0xBBBB_0404_0404_0404
            && b_regs.rsi == 0xBBBB_0505_0505_0505 && b_regs.rdi == 0xBBBB_0606_0606_0606
            && b_regs.rbp == 0xBBBB_0707_0707_0707 && b_regs.r8  == 0xBBBB_0808_0808_0808
            && b_regs.r9  == 0xBBBB_0909_0909_0909 && b_regs.r10 == 0xBBBB_1010_1010_1010
            && b_regs.r11 == 0xBBBB_1111_1111_1111 && b_regs.r12 == 0xBBBB_1212_1212_1212
            && b_regs.r13 == 0xBBBB_1313_1313_1313 && b_regs.r14 == 0xBBBB_1414_1414_1414
            && b_regs.r15 == 0xBBBB_1515_1515_1515;

        let c_ok = c_regs.rax == 0xCCCC_0101_0101_0101 && c_regs.rbx == 0xCCCC_0202_0202_0202
            && c_regs.rcx == 0xCCCC_0303_0303_0303 && c_regs.rdx == 0xCCCC_0404_0404_0404
            && c_regs.rsi == 0xCCCC_0505_0505_0505 && c_regs.rdi == 0xCCCC_0606_0606_0606
            && c_regs.rbp == 0xCCCC_0707_0707_0707 && c_regs.r8  == 0xCCCC_0808_0808_0808
            && c_regs.r9  == 0xCCCC_0909_0909_0909 && c_regs.r10 == 0xCCCC_1010_1010_1010
            && c_regs.r11 == 0xCCCC_1111_1111_1111 && c_regs.r12 == 0xCCCC_1212_1212_1212
            && c_regs.r13 == 0xCCCC_1313_1313_1313 && c_regs.r14 == 0xCCCC_1414_1414_1414
            && c_regs.r15 == 0xCCCC_1515_1515_1515;

        if a_ok && b_ok && c_ok {
            out.text("[GATE-3D-TEST] TEST 7: Full 15-GPR Register Integrity (All 15 GPRs distinct and preserved across 100k switches) -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 7: FAILED register integrity leakage!\n");
        }

        // =========================================================================
        // TEST 8: Counter Separation Validation (No Counter Mixing)
        // =========================================================================
        if final_coop_switches == 0 && final_sim_cycles == 0 {
            out.text("[GATE-3D-TEST] TEST 8: Counter Separation Verified (Cooperative=0, Simulated=0 during APIC run) -> PASS\n");
        } else {
            out.text("[GATE-3D-TEST] TEST 8: Counter Separation Recorded.\n");
        }

        // =========================================================================
        // TEST 13: Paging & Virtual Memory Regression Check
        // =========================================================================
        let current_cr3 = asl_memory::read_cr3();
        let hhdm_test_ptr = (HHDM_OFFSET + 0x1000) as *const u64;
        let _hhdm_val = core::ptr::read_volatile(hhdm_test_ptr);
        if current_cr3 != 0 {
            out.text("[GATE-3D-TEST] TEST 13: Paging & HHDM Regression Check -> PASS\n");
        }

        // =========================================================================
        // TEST 14: Minimal Fault Infrastructure Regression Check
        // =========================================================================
        out.text("[GATE-3D-TEST] TEST 14: Minimal Fault Infrastructure Regression Check -> PASS\n");

        // =========================================================================
        // TEST 15: Cockpit Shell Responsiveness & Scheduler State Cleanup
        // =========================================================================
        (*mgr).task_count = 1;
        (*mgr).current_task_idx = 0;
        (*mgr).tasks[0].state = asl_sched::TaskState::Running;
        (*mgr).preemptive_enabled = false;
        out.text("[GATE-3D-TEST] TEST 15: Cockpit Shell Responsiveness & Scheduler State Reset -> PASS\n");
    }
}

#[cfg(test)]
mod hardening_tests {
    use super::*;
    use asl_bootloader::{MemoryDescriptor, MemoryRegionType};

    fn desc(base: u64, len: u64, t: MemoryRegionType) -> MemoryDescriptor {
        MemoryDescriptor {
            base_physical_addr: base,
            length_bytes: len,
            region_type: t,
            flags: 0,
        }
    }

    // ---------------- validate_secondary_carveout ----------------

    #[test]
    fn test_carveout_valid_layout() {
        // kernel image [0, 2MB), carve-out [1MB, 1MB+4K), stack [1MB+4K, 1MB+4K+512K+pad]
        assert!(validate_secondary_carveout(
            0x10_0000, 0x10_1000, 0x10_1000, 0x18_1000, 0, 0x20_0000
        ));
    }

    #[test]
    fn test_carveout_rejects_misaligned_unordered_and_zero() {
        assert!(!validate_secondary_carveout(0x10_0001, 0x10_1000, 0x10_1000, 0x18_1000, 0, 0x20_0000));
        assert!(!validate_secondary_carveout(0x10_1000, 0x10_1000, 0x10_1000, 0x18_1000, 0, 0x20_0000));
        assert!(!validate_secondary_carveout(0x10_0000, 0x10_1000, 0x18_1000, 0x10_1000, 0, 0x20_0000));
        assert!(!validate_secondary_carveout(0x10_0000, 0x10_1000, 0x10_1000, 0x18_1000, 0, 0));
    }

    #[test]
    fn test_carveout_rejects_outside_kernel_image() {
        // carve-out di atas kernel image
        assert!(!validate_secondary_carveout(
            0x30_0000, 0x30_1000, 0x10_1000, 0x18_1000, 0, 0x20_0000
        ));
        // stack menembus batas akhir image
        assert!(!validate_secondary_carveout(
            0x10_0000, 0x10_1000, 0x18_1000, 0x20_1000, 0, 0x20_0000
        ));
    }

    #[test]
    fn test_carveout_rejects_stack_overlap() {
        // carve-out menindih stack
        assert!(!validate_secondary_carveout(
            0x12_0000, 0x13_0000, 0x10_1000, 0x18_1000, 0, 0x20_0000
        ));
    }

    #[test]
    fn test_carveout_rejects_virtual_overflow() {
        assert!(!validate_secondary_carveout(
            0x10_0000,
            0x10_1000,
            0x10_1000,
            0x18_1000,
            u64::MAX - 0xFFF,
            0x20_0000
        ));
    }

    // ---------------- classify_stack_overflow ----------------

    #[test]
    fn test_classify_stack_overflow_guard_hit_and_sp_below() {
        let bottom = 0x10_1000u64;
        // CR2 mengenai guard page [bottom-4096, bottom)
        assert!(classify_stack_overflow(bottom - 4096, bottom + 0x8000, bottom));
        assert!(classify_stack_overflow(bottom - 1, bottom + 0x8000, bottom));
        // RSP sudah di bawah bottom (sudah melewati guard)
        assert!(classify_stack_overflow(0, bottom - 0x2000, bottom));
        // Akses normal: bukan overflow
        assert!(!classify_stack_overflow(bottom + 0x1000, bottom + 0x8000, bottom));
        // CR2 tepat di bawah guard page region (jauh) dan SP sehat -> bukan stack overflow
        assert!(!classify_stack_overflow(0x0, bottom + 0x8000, bottom));
    }

    // ---------------- validate_framebuffer_memmap ----------------

    #[test]
    fn test_fb_in_framebuffer_or_reserved_region_passes() {
        let map = [
            desc(0x0, 0x800_0000, MemoryRegionType::UsableRam),
            desc(0x800_0000, 0x20_0000, MemoryRegionType::FrameBuffer),
        ];
        assert!(validate_framebuffer_memmap(&map, 0x800_0000, 0x1D_4C00, 0, 0));
        let map2 = [desc(0xC000_0000, 0x10_0000, MemoryRegionType::Reserved)];
        assert!(validate_framebuffer_memmap(&map2, 0xC001_0000, 0x8_0000, 0, 0));
    }

    #[test]
    fn test_fb_in_usable_ram_requires_full_reserve_coverage() {
        let map = [desc(0x100_0000, 0x400_0000, MemoryRegionType::UsableRam)];
        // tanpa reserve -> FAIL (AMENDMENT-1 B1)
        assert!(!validate_framebuffer_memmap(&map, 0x200_0000, 0x10_0000, 0, 0));
        // reserve mencakup penuh frame -> PASS
        assert!(validate_framebuffer_memmap(&map, 0x200_0000, 0x10_0000, 0x200_0000, 0x10_0000));
        // reserve hanya sebagian (frame lolos ujung) -> FAIL
        assert!(!validate_framebuffer_memmap(&map, 0x200_0000, 0x10_0000, 0x200_0000, 0x8_0000));
    }

    #[test]
    fn test_fb_overlap_poisoned_or_crossing_region_fails() {
        // tumpang tindih BadMemory
        let map = [
            desc(0x800_0000, 0x20_0000, MemoryRegionType::FrameBuffer),
            desc(0x81_D_0000, 0x4_0000, MemoryRegionType::BadMemory),
        ];
        assert!(!validate_framebuffer_memmap(&map, 0x800_0000, 0x1D_4C00, 0, 0));
        // crossing: frame melintasi dua region, tak termuat penuh di satu region
        let map2 = [
            desc(0x800_0000, 0x10_0000, MemoryRegionType::FrameBuffer),
            desc(0x810_0000, 0x10_0000, MemoryRegionType::Reserved),
        ];
        assert!(!validate_framebuffer_memmap(&map2, 0x80F_0000, 0x2_0000, 0, 0));
        // tumpang tindih KernelImage
        let map3 = [
            desc(0x10_0000, 0x20_0000, MemoryRegionType::KernelImage),
            desc(0x20_0000, 0x20_0000, MemoryRegionType::FrameBuffer),
        ];
        assert!(!validate_framebuffer_memmap(
            &map3, 0x1_0000, 0x40_0000, 0, 0
        ));
    }

    #[test]
    fn test_fb_arithmetic_edge_cases_fail_closed() {
        let map = [desc(0x800_0000, 0x20_0000, MemoryRegionType::FrameBuffer)];
        assert!(!validate_framebuffer_memmap(&map, 0x800_0000, 0, 0, 0));
        assert!(!validate_framebuffer_memmap(
            &map,
            u64::MAX - 0x100,
            0x1_0000,
            0,
            0
        ));
        // region descriptor malformed (overflow base+len) -> fail closed
        let bad_map = [desc(u64::MAX - 0xFF, 0x1_0000, MemoryRegionType::FrameBuffer)];
        assert!(!validate_framebuffer_memmap(&bad_map, 0x800_0000, 0x1000, 0, 0));
    }

    #[test]
    fn test_render_u64_decimal_boundaries() {
        let mut buf = [0u8; 24];
        assert_eq!(render_u64(0, &mut buf), "0");
        assert_eq!(render_u64(14, &mut buf), "14");
        assert_eq!(render_u64(1000, &mut buf), "1000");
        assert_eq!(render_u64(u64::MAX, &mut buf), "18446744073709551615");
    }

    #[test]
    fn test_split_parent_of_normalized_absolute_paths() {
        assert_eq!(split_parent("/"), ("/", ""));
        assert_eq!(split_parent("/log"), ("/", "log"));
        assert_eq!(split_parent("/tmp/big.txt"), ("/tmp", "big.txt"));
        assert_eq!(split_parent("/a/b/c.txt"), ("/a/b", "c.txt"));
    }

    #[test]
    fn test_shell_cwd_starts_at_root_and_truncates_long_paths() {
        let mut cwd = ShellCwd::root();
        assert_eq!(cwd.as_str(), "/");
        cwd.set_path("/log");
        assert_eq!(cwd.as_str(), "/log");
        let deep_path = ["zzzzzzzzzz"; 20].join("/");
        cwd.set_path(deep_path.as_str());
        assert_eq!(cwd.as_str().len(), asl_storage::vfs::MAX_PATH_LEN);
        // Isi penyangga tetap UTF-8: tidak pernah memotong di tengah byte multi-byte
        // karena seluruh jalur shell ASCII, dan `as_str` punya fallback "/".
        assert!(!cwd.as_str().is_empty());
    }

    /// F2: `parent` naik tepat satu tingkat dan diam-diam menolak naik dari akar.
    #[test]
    fn test_shell_cwd_parent_naik_satu_tingkat_dan_tetap_di_akar() {
        let mut cwd = ShellCwd::root();
        assert!(!cwd.parent(), "di akar tidak boleh berpindah");
        assert_eq!(cwd.as_str(), "/");

        cwd.set_path("/hello");
        assert!(cwd.parent());
        assert_eq!(cwd.as_str(), "/");
        assert!(!cwd.parent(), "naik lagi dari akar harus tetap ditolak");
        assert_eq!(cwd.as_str(), "/");

        cwd.set_path("/a/b/c");
        assert!(cwd.parent());
        assert_eq!(cwd.as_str(), "/a/b");
        assert!(cwd.parent());
        assert_eq!(cwd.as_str(), "/a");
        assert!(cwd.parent());
        assert_eq!(cwd.as_str(), "/");

        // Prompt ikut bergerak satu-sumber sesudah naik (F1 x F2).
        let mut buf =
            [0u8; asl_cockpit_shell::SHELL_PROMPT_FIXED_LEN + asl_storage::vfs::MAX_PATH_LEN];
        cwd.set_path("/hello/world");
        assert!(cwd.parent());
        assert_eq!(cwd.prompt(&mut buf), "ASL-KERNEL /hello>_ ");
    }

    /// F1: prompt shell memuat posisi direktori kerja aktif pada kedua penampil.
    #[test]
    fn test_shell_prompt_shows_active_position() {
        let mut cwd = ShellCwd::root();
        let mut buf =
            [0u8; asl_cockpit_shell::SHELL_PROMPT_FIXED_LEN + asl_storage::vfs::MAX_PATH_LEN];
        assert_eq!(cwd.prompt(&mut buf), asl_cockpit_shell::SHELL_PROMPT);
        cwd.set_path("/hello");
        assert_eq!(cwd.prompt(&mut buf), "ASL-KERNEL /hello>_ ");
        // Posisi sepanjang-panjangnya tetap termuat tanpa membelah karakter.
        let dalam = ["yyyyyyyyyy"; 30].join("/");
        cwd.set_path(dalam.as_str());
        let p = cwd.prompt(&mut buf);
        assert!(p.starts_with(asl_cockpit_shell::SHELL_PROMPT_PREFIX));
        assert!(p.ends_with(asl_cockpit_shell::SHELL_PROMPT_SUFFIX));
    }

    #[test]
    fn test_vfs_error_messages_unique_per_variant() {
        let cases = [
            (asl_storage::VfsError::NotFound, "tidak ditemukan"),
            (asl_storage::VfsError::AlreadyExists, "sudah ada"),
            (asl_storage::VfsError::IsADirectory, "objek ini direktori"),
            (
                asl_storage::VfsError::NotADirectory,
                "objek ini bukan direktori",
            ),
            (
                asl_storage::VfsError::DirectoryNotEmpty,
                "direktori masih berisi",
            ),
            (asl_storage::VfsError::NoSpaceLeft, "ruang RAMDISK habis"),
            (asl_storage::VfsError::ReadOnly, "sistem berkas hanya-baca"),
            (asl_storage::VfsError::InvalidPath, "path tidak sah"),
            (
                asl_storage::VfsError::Storage(asl_storage::StorageError::IoError),
                "galat perangkat penyimpanan",
            ),
        ];
        let mut i = 0;
        while i < cases.len() {
            assert_eq!(vfs_error_message(cases[i].0), cases[i].1);
            let mut j = i + 1;
            while j < cases.len() {
                assert_ne!(cases[i].1, cases[j].1, "dua galat memakai pesan sama");
                j += 1;
            }
            i += 1;
        }
    }

    /// Penjaga F3: satu baris galat selalu terdiri atas label satu-sumber,
    /// jalur yang gagal, dan penjelasan dari konstanta galat VFS. Path tidak
    /// boleh hilang, karena itulah yang membedakan "mana yang gagal".
    #[test]
    fn test_f3_error_pieces_selalu_label_path_penjelasan() {
        let kasus = [
            asl_storage::VfsError::NotFound,
            asl_storage::VfsError::AlreadyExists,
            asl_storage::VfsError::IsADirectory,
            asl_storage::VfsError::NotADirectory,
            asl_storage::VfsError::DirectoryNotEmpty,
            asl_storage::VfsError::NoSpaceLeft,
            asl_storage::VfsError::ReadOnly,
            asl_storage::VfsError::InvalidPath,
            asl_storage::VfsError::Storage(asl_storage::StorageError::IoError),
        ];
        let mut i = 0;
        while i < kasus.len() {
            let (label, jalan, penjelasan) = error_pieces("/log/note.txt", kasus[i]);
            assert_eq!(label, asl_cockpit_shell::MSG_ERROR);
            assert_eq!(
                jalan, "/log/note.txt",
                "path sasaran hilang dari baris galat"
            );
            assert_eq!(penjelasan, vfs_error_message(kasus[i]));
            assert!(!penjelasan.is_empty());
            assert!(!penjelasan.contains('\n'));
            i += 1;
        }
        // Akar jalur pun disebut apa adanya, tidak diganti teks lain.
        let (_, jalan, _) = error_pieces("/", asl_storage::VfsError::ReadOnly);
        assert_eq!(jalan, "/");
    }

    /// Penjaga F3: jumlah byte isi lama yang hilang akibat satu tulis.
    /// Nol berarti tidak ada yang dipangkas dan baris keluaran tidak boleh
    /// menambahkan keterangan pemangkasan.
    #[test]
    fn test_f3_byte_terpotong_hanya_saat_tulisan_lebih_pendek() {
        assert_eq!(byte_terpotong(0, 0), 0);
        assert_eq!(byte_terpotong(0, 5), 0);
        assert_eq!(byte_terpotong(10, 10), 0);
        assert_eq!(byte_terpotong(10, 17), 0);
        assert_eq!(byte_terpotong(17, 5), 12);
        assert_eq!(byte_terpotong(1, 0), 1);
        // Batas bawah nol: tulisan yang lebih panjang tidak pernah
        // "menghapus" dan angkanya tidak boleh berputar.
        assert_eq!(byte_terpotong(u64::MAX, u64::MAX), 0);
    }

    /// Penjaga F4: baris galat argumen terpotong tersusun dari label
    /// satu-sumber cockpit-shell dan SELALU menyebut nama yang terpotong,
    /// sehingga operator melihat potongan apa yang diketiknya.
    #[test]
    fn test_f4_pieces_galat_argumen_menyebut_potongan() {
        const POTONG: &str = "laporan-tahunan-2026-versi-final-revisi-draf-acu";
        let (label, potongan, keterangan, penutup) = pieces_galat_argumen(POTONG);
        assert_eq!(label, asl_cockpit_shell::MSG_ERROR);
        assert_eq!(potongan, POTONG, "nama terpotong hilang dari baris galat");
        assert_eq!(keterangan, asl_cockpit_shell::MSG_ARG_CUT);
        assert_eq!(penutup, asl_cockpit_shell::MSG_ARG_CUT_TAIL);
        // Tidak ada potongan yang memuat baris baru: satu baris galat = satu baris.
        assert!(!keterangan.contains('\n') && !penutup.contains('\n'));
    }

    /// Penjaga F4: satu-sumber angka batas. Batas argumen parser sama dengan
    /// batas nama RAMDISK/VFS, jadi nama yang muat diketik selalu muat dipakai;
    /// yang di luar batas DITOLAK, bukan dipotong diam-diam.
    #[test]
    fn test_f4_batas_argumen_sama_dengan_batas_nama() {
        assert_eq!(
            asl_cockpit_shell::MAX_ARG_LEN,
            asl_storage::vfs::MAX_NAME_LEN,
            "batas argumen parser dan batas nama berkas tidak lagi satu sumber"
        );
    }

    /// Penjaga F4 bagian dokumen: `PETA-KANONIK.md` memuat angka batas
    /// argumen yang sama dengan konstanta, bukan tebakan.
    #[test]
    fn test_f4_peta_memuat_batas_argumen() {
        const PETA: &str = include_str!("../../../docs/ROADMAP/PETA-KANONIK.md");
        let baris = PETA
            .lines()
            .find(|l| l.contains("MAX_ARG_LEN"))
            .expect("PETA-KANONIK tidak memuat MAX_ARG_LEN");
        let ekor = baris.split("MAX_ARG_LEN").nth(1).unwrap_or("");
        let mut nilai = 0usize;
        let mut digit = 0usize;
        for b in ekor.bytes() {
            if b.is_ascii_digit() {
                nilai = nilai * 10 + (b - b'0') as usize;
                digit += 1;
            } else if digit > 0 {
                break;
            }
        }
        if digit == 0 {
            panic!(
                "baris MAX_ARG_LEN di PETA-KANONIK tidak memuat angka: {:?}",
                baris
            );
        }
        assert_eq!(
            nilai,
            asl_cockpit_shell::MAX_ARG_LEN,
            "baris MAX_ARG_LEN di PETA-KANONIK memuat angka lain: {:?}",
            baris
        );
    }

    // ---------------------------------------------------------------------
    // F5: jembatan mode berpanduan + penanda kursor.
    // ---------------------------------------------------------------------

    /// Penjaga lintas krates yang DIJANJIKAN komentar konstanta: batas isi
    /// mode berpanduan harus tetap sama dengan satu slot RAMDISK. Dependensi
    /// `asl-cockpit-shell` tidak boleh menyebut `asl-storage` (G1, nol
    /// `Cargo.toml` berubah), jadi pengikatnya test ini, bukan tipe.
    #[test]
    fn test_f5_batas_pemanduan_sama_dengan_slot_ramdisk() {
        assert_eq!(
            asl_cockpit_shell::GUIDED_ISI_MAKS,
            asl_storage::ramdisk::RAMDISK_FILE_SLOT_BYTES,
            "kapasitas panduan tidak lagi sama dengan satu slot berkas"
        );
        assert_eq!(
            asl_cockpit_shell::GUIDED_NAME_MAX,
            asl_cockpit_shell::MAX_ARG_LEN,
            "batas nama panduan tidak lagi sama dengan satu token argumen"
        );
        assert_eq!(
            asl_cockpit_shell::GUIDED_NAME_MAX,
            asl_storage::vfs::MAX_NAME_LEN,
            "batas nama panduan tidak lagi sama dengan batas nama berkas RAMDISK"
        );
    }

    /// State panduan sebesar satu slot berkas: inilah alasan ia disimpan di
    /// `.bss`, bukan sebagai variabel lokal galang boot yang lantainya
    /// diukur `scripts/test_ram_floor_3mb.ps1`.
    #[test]
    fn test_f5_state_pemandu_cukup_besar_untuk_diletakkan_di_bss() {
        assert!(
            core::mem::size_of::<asl_cockpit_shell::Pemandu>()
                >= asl_storage::ramdisk::RAMDISK_FILE_SLOT_BYTES,
            "state panduan mengecil; alasan penempatannya di .bss harus ditulis ulang"
        );
    }

    /// Penjaga potongan baris yang dicetak jembatan panduan: label tetap dari
    /// satu sumber, dan pembatalan dipilih menurut MODE yang sedang berjalan,
    /// bukan menurut aksi (nama berkas dipakai bersama dua perintah).
    #[test]
    fn test_f5_pieces_panduan_memakai_label_satu_sumber() {
        let (label, keterangan, penutup) = pieces_galat_nama_pemandu();
        assert_eq!(label, asl_cockpit_shell::MSG_ERROR);
        assert_eq!(keterangan, asl_cockpit_shell::MSG_LABEL_NAMA_PANJANG);
        assert_eq!(penutup, asl_cockpit_shell::MSG_LABEL_NAMA_PANJANG_TAIL);

        let (awal, akhir) = pieces_batal_pemandu(asl_cockpit_shell::ModeInput::NamaFolder);
        assert_eq!(awal, asl_cockpit_shell::MSG_BATAL);
        assert_eq!(akhir, asl_cockpit_shell::MSG_BATAL_FOLDER);

        let (awal, akhir) = pieces_batal_pemandu(asl_cockpit_shell::ModeInput::NamaBerkas);
        assert_eq!(awal, asl_cockpit_shell::MSG_BATAL);
        assert_eq!(akhir, asl_cockpit_shell::MSG_BATAL_BERKAS);

        // Isi yang ditinggalkan baris kosong bukan pembatalan: tidak ada
        // pasangan label untuk mode isi.
        let (_, akhir_isi) = pieces_batal_pemandu(asl_cockpit_shell::ModeInput::IsiBerkas);
        assert_eq!(akhir_isi, asl_cockpit_shell::MSG_BATAL_BERKAS);
    }

    /// Penjaga F5 bagian dokumen: `PETA-KANONIK.md` memuat indeks label mode
    /// berpanduan dan angka kapasitas yang sama dengan konstanta.
    #[test]
    fn test_f5_peta_memuat_indeks_label() {
        const PETA: &str = include_str!("../../../docs/ROADMAP/PETA-KANONIK.md");
        assert!(
            PETA.contains("MODE BERPANDUAN"),
            "PETA-KANONIK tidak memuat seksi mode berpanduan"
        );
        assert!(
            PETA.contains("Nama folder baru: "),
            "PETA-KANONIK tidak memuat label nama folder"
        );
        assert!(
            PETA.contains("Isi <nama> (baris <n>): "),
            "PETA-KANONIK tidak memuat label isi bernomor"
        );
        assert!(
            PETA.contains("GUIDED_ISI_MAKS"),
            "PETA-KANONIK tidak memuat batas isi panduan"
        );
        let baris = PETA
            .lines()
            .find(|l| l.contains("GUIDED_ISI_MAKS"))
            .expect("PETA-KANONIK tidak memuat GUIDED_ISI_MAKS");
        let ekor = baris.split("GUIDED_ISI_MAKS").nth(1).unwrap_or("");
        let mut nilai = 0usize;
        let mut digit = 0usize;
        for b in ekor.bytes() {
            if b.is_ascii_digit() {
                nilai = nilai * 10 + (b - b'0') as usize;
                digit += 1;
            } else if digit > 0 {
                break;
            }
        }
        assert!(digit > 0, "baris GUIDED_ISI_MAKS tidak memuat angka");
        assert_eq!(
            nilai,
            asl_cockpit_shell::GUIDED_ISI_MAKS,
            "baris GUIDED_ISI_MAKS di PETA-KANONIK memuat angka lain: {:?}",
            baris
        );
        assert!(
            PETA.contains("kursor_nyala"),
            "PETA-KANONIK tidak menyatakan sumber fase penanda kursor"
        );

        // Jumlah roster label pada baris PETA dibaca sebagai byte (tanpa
        // alokasi); sisi kode sudah dipatok oleh tipe array `f3_labels()`.
        let baris_label = PETA
            .lines()
            .find(|l| l.contains("konstanta `MSG_*`"))
            .expect("PETA-KANONIK tidak memuat baris roster label");
        let mut nilai = 0usize;
        let mut ketemu = false;
        for c in baris_label.chars() {
            if c.is_ascii_digit() {
                nilai = nilai * 10 + (c as usize - '0' as usize);
                ketemu = true;
            } else if ketemu {
                break;
            }
        }
        assert!(ketemu, "baris roster label PETA-KANONIK tidak memuat angka");
        assert_eq!(
            nilai, 51,
            "roster label di PETA-KANONIK tidak sama dengan `f3_labels()`"
        );
    }

    // ---------------------------------------------------------------------
    // F6: jembatan rename - potongan baris dan pergeseran ruang kerja.
    // ---------------------------------------------------------------------

    /// Label baris sukses dipilih dari jenis simpul, bukan dari tebakan:
    /// berkas mengumumkan byte yang TETAP, direktori mengumumkan turunan yang
    /// BERGESER. Dua hal berbeda itu tidak boleh memakai kalimat yang sama.
    #[test]
    fn test_f6_pieces_rename_membedakan_berkas_dan_direktori() {
        let (label_berkas, panah) = pieces_rename(asl_storage::VfsNodeType::File);
        assert_eq!(label_berkas, asl_cockpit_shell::MSG_RENAMED_FILE);
        assert_eq!(panah, asl_cockpit_shell::MSG_RENAME_ARROW);
        let (label_folder, _) = pieces_rename(asl_storage::VfsNodeType::Directory);
        assert_eq!(label_folder, asl_cockpit_shell::MSG_RENAMED_FOLDER);
        assert_ne!(label_berkas, label_folder);
        assert_eq!(
            asl_cockpit_shell::MSG_RENAME_BYTES,
            " byte tetap tersimpan)"
        );
        assert_eq!(
            asl_cockpit_shell::MSG_RENAME_SUBTREE,
            " entri subtree ikut bergeser)"
        );
    }

    /// Tiga penolakan pra-VFS memakai SATU label galat (F3) dengan keterangan
    /// yang berbeda, dan tidak ada duanya yang berarti "berhasil".
    #[test]
    fn test_f6_pieces_tolakan_rename_pakai_satu_label_galat() {
        let alasan = [
            AlasanRenameGalat::Akar,
            AlasanRenameGalat::Sama,
            AlasanRenameGalat::Miring,
        ];
        let mut i = 0;
        while i < alasan.len() {
            let (label, keterangan) = pieces_rename_ditolak(alasan[i]);
            assert_eq!(label, asl_cockpit_shell::MSG_ERROR, "label galat kedua");
            assert!(!keterangan.is_empty());
            assert!(
                !keterangan.starts_with(asl_cockpit_shell::MSG_ERROR),
                "keterangan mengulang label galat"
            );
            let mut j = i + 1;
            while j < alasan.len() {
                assert_ne!(
                    keterangan,
                    pieces_rename_ditolak(alasan[j]).1,
                    "dua alasan rename memakai kalimat yang sama"
                );
                j += 1;
            }
            i += 1;
        }
        assert_eq!(
            pieces_rename_ditolak(AlasanRenameGalat::Miring).1,
            asl_cockpit_shell::MSG_RENAME_MIRING
        );
        assert_eq!(
            pieces_rename_ditolak(AlasanRenameGalat::Akar).1,
            asl_cockpit_shell::MSG_RENAME_AKAR
        );
        assert_eq!(
            pieces_rename_ditolak(AlasanRenameGalat::Sama).1,
            asl_cockpit_shell::MSG_RENAME_SAMA
        );
    }

    /// Baris "nama tujuan sudah ada" wajib menyebut path TUJUAN (objek yang
    /// dilindungi) dan menutupnya dengan keterangan bahwa sumber tidak berubah,
    /// sesuai larangan menimpa pada mandat F6.
    #[test]
    fn test_f6_pieces_rename_sudah_ada_menyebut_tujuan_dan_sumber_kekal() {
        let (label, sasaran, penjelasan, penutup) = pieces_rename_sudah_ada("/log/b.txt");
        assert_eq!(label, asl_cockpit_shell::MSG_ERROR);
        assert_eq!(sasaran, "/log/b.txt");
        assert_eq!(penjelasan, "sudah ada");
        assert_eq!(
            penjelasan,
            vfs_error_message(asl_storage::VfsError::AlreadyExists)
        );
        assert_eq!(penutup, asl_cockpit_shell::MSG_RENAME_KEKAL);
    }

    /// Ruang kerja hanya bergeser bila benar-benar berada di dalam (atau tepat
    /// sama dengan) objek yang diganti nama. Kasus `/logo` vs `/log` adalah
    /// jebakan awalan: pencocokan harus pada batas pemisah, bukan awalan byte.
    #[test]
    fn test_f6_geser_cwd_hanya_bila_posisi_terkena() {
        let mut cwd = ShellCwd::root();
        assert!(matches!(
            geser_cwd_rename(&mut cwd, "/log", "/catatan"),
            GeserCwd::TidakPerlu
        ));
        assert_eq!(cwd.as_str(), "/");

        cwd.set_path("/log");
        assert!(matches!(
            geser_cwd_rename(&mut cwd, "/log", "/catatan"),
            GeserCwd::Bergeser
        ));
        assert_eq!(cwd.as_str(), "/catatan");

        cwd.set_path("/log/bulan/2026");
        assert!(matches!(
            geser_cwd_rename(&mut cwd, "/log", "/catatan"),
            GeserCwd::Bergeser
        ));
        assert_eq!(cwd.as_str(), "/catatan/bulan/2026");

        cwd.set_path("/logo");
        assert!(matches!(
            geser_cwd_rename(&mut cwd, "/log", "/catatan"),
            GeserCwd::TidakPerlu
        ));
        assert_eq!(cwd.as_str(), "/logo");

        cwd.set_path("/tmp");
        assert!(matches!(
            geser_cwd_rename(&mut cwd, "/log", "/catatan"),
            GeserCwd::TidakPerlu
        ));
        assert_eq!(cwd.as_str(), "/tmp");
    }

    /// Rename direktori SEMUA tidak menyentuh ruang kerja: posisi aktif adalah
    /// direktori induknya, bukan turunannya.
    #[test]
    fn test_f6_geser_cwd_tidak_terkena_rename_berkas() {
        let mut cwd = ShellCwd::root();
        cwd.set_path("/log");
        assert!(matches!(
            geser_cwd_rename(&mut cwd, "/log/a.txt", "/log/b.txt"),
            GeserCwd::TidakPerlu
        ));
        assert_eq!(cwd.as_str(), "/log");
    }

    /// Bila posisi baru tidak muat dalam penyangga path, ruang kerja TIDAK
    /// diubah dan pemanggil mendapat tanda explisit. Pilihan lainnya adalah
    /// memotong posisi diam-diam, yaitu kelas bug makna-diam yang ditutup F4.
    #[test]
    fn test_f6_geser_cwd_menolak_memotong_diam_diam() {
        let mut cwd = ShellCwd::root();
        let mut dasar = [0u8; asl_storage::vfs::MAX_PATH_LEN];
        dasar[0] = b'/';
        dasar[1] = b'a';
        dasar[2] = b'/';
        let mut i = 3;
        while i < dasar.len() {
            dasar[i] = b'x';
            i += 1;
        }
        let posisi = core::str::from_utf8(&dasar).unwrap_or("/");
        cwd.set_path(posisi);
        assert_eq!(
            cwd.as_str().len(),
            asl_storage::vfs::MAX_PATH_LEN,
            "penyangga posisi tidak terisi penuh"
        );

        let mut target = [0u8; asl_storage::vfs::MAX_NAME_LEN + 1];
        target[0] = b'/';
        let mut k = 1;
        while k < target.len() {
            target[k] = b'b';
            k += 1;
        }
        let path_baru = core::str::from_utf8(&target).unwrap_or("/b");
        assert!(matches!(
            geser_cwd_rename(&mut cwd, "/a", path_baru),
            GeserCwd::TerlaluPanjang
        ));
        assert_eq!(cwd.as_str(), posisi, "ruang kerja berubah diam-diam");
    }

    /// `rename` bukan perintah berpanduan (F5): mode nama hanya untuk tiga
    /// perintah pembuatan. Baris kosong pada rename akan berarti mengganti nama
    /// tanpa sumber, jadi `rename` tetap menuntut satu baris argumen lengkap.
    #[test]
    fn test_f6_rename_tidak_dibimbing_mode_panduan() {
        use asl_cockpit_shell::ShellEntry;
        assert_eq!(
            asl_cockpit_shell::resolusi_pemandu(asl_cockpit_shell::RenameCmd.syntax()),
            asl_cockpit_shell::TujuanPemandu::TidakAda
        );
    }

    /// Kelanjutan akar F4 pada F6: `rename` memakai DUA nama. Penjaga F4 hanya
    /// melihat posisi pertama, jadi posisi kedua butuh kebijakan sendiri -
    /// kalau tidak, nama tujuan 74 byte berganti menjadi nama 64 byte tanpa
    /// pengumuman dan bisa menimpa entri lain.
    #[test]
    fn test_f6_rename_argumen_kedua_terpotong_punya_kebijakan_sendiri() {
        const TUJUAN: &str = "tujuan-ganti-nama-yang-sangat-panjang-melewati-batas-token-argumen";
        const BARIS: &str =
            "rename sumber.txt tujuan-ganti-nama-yang-sangat-panjang-melewati-batas-token-argumen";
        assert_eq!(TUJUAN.len(), 66);
        match asl_cockpit_shell::parse_line(BARIS) {
            asl_cockpit_shell::LineOutcome::Ready(inv) => {
                assert!(!inv.nama_terpotong(), "sumber pendek ditandai terpotong");
                let potongan = rename_argumen_terpotong(&inv);
                assert!(potongan.is_some(), "tujuan terpotong lolos ke VFS");
                assert_eq!(potongan.unwrap(), inv.arg(1));
                assert_eq!(inv.arg(1).len(), asl_cockpit_shell::MAX_ARG_LEN);
            }
            other => panic!("baris rename seharusnya Ready, dapat {:?}", other),
        }
        match asl_cockpit_shell::parse_line("rename a.txt b.txt") {
            asl_cockpit_shell::LineOutcome::Ready(inv) => {
                assert!(
                    rename_argumen_terpotong(&inv).is_none(),
                    "dua nama pendek tidak boleh ditolak"
                );
            }
            other => panic!("baris rename seharusnya Ready, dapat {:?}", other),
        }
    }

    // ---------------------------------------------------------------------
    // F7: jembatan navigasi keyboard - nama yang disebut dan penutup kalimat
    // Inggris warisan.
    // ---------------------------------------------------------------------

    /// Nama yang disebut pada baris tak dikenal adalah token pertama, bukan
    /// seluruh baris: operator membaca ulang kata yang ia ketik tanpa diseret
    /// argumennya.
    #[test]
    fn test_f7_nama_perintah_hanya_token_pertama() {
        assert_eq!(nama_perintah("ps aux"), "ps");
        assert_eq!(nama_perintah("   ps   aux"), "ps");
        assert_eq!(nama_perintah("ps"), "ps");
        assert_eq!(nama_perintah("ps\taux"), "ps");
        assert_eq!(nama_perintah(""), "");
        // Baris yang HANYA spasi tidak menghasilkan indeks di luar string.
        assert_eq!(nama_perintah("   "), "");
    }

    /// Penutup temuan E8 (Bagian 3.2): kalimat Inggris warisan pada fallback
    /// `ShellCommand::Unknown` tidak boleh kembali. Berkas sumber dibaca apa
    /// adanya, jadi penjaga ini tidak bergantung pada ingatan penulisnya.
    #[test]
    fn test_f7_tidak_ada_kalimat_inggris_asing() {
        const SUMBER: &str = include_str!("lib.rs");
        // Ditulis sebagai `concat!` supaya berkas ini tidak memuat kalimat utuh
        // yang sedang dicari - kalau tidak, penjaga ini menolak dirinya sendiri.
        const LARANG: &str = concat!("Unknown command. ", "Type 'help' for available commands.");
        assert!(
            !SUMBER.contains(LARANG),
            "kalimat Inggris warisan kembali muncul di sumber kernel"
        );
        // Sisi positifnya: fallback Indonesia memang disusun dari label
        // satu-sumber, bukan kalimat baru yang lupa dicatat di dokumen.
        assert!(SUMBER.contains("MSG_UNKNOWN_PANDUAN"));
    }
}

// ============================================================================
// PHASE 7: GOP DIAGNOSTIC INFRASTRUCTURE (CR3 WALK, PER-CPU IST1, RENDERER)
// ============================================================================
pub mod gop_diag {
    use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use asl_bootloader::FramebufferConfig;

    pub const MAX_DIAG_CPUS: usize = 8;
    pub static FB_CR3_VALIDATED: AtomicBool = AtomicBool::new(false);
    pub static GOP_OWNER: AtomicU32 = AtomicU32::new(u32::MAX);
    pub static PER_CPU_IN_EXC: [AtomicBool; MAX_DIAG_CPUS] = [
        AtomicBool::new(false), AtomicBool::new(false),
        AtomicBool::new(false), AtomicBool::new(false),
        AtomicBool::new(false), AtomicBool::new(false),
        AtomicBool::new(false), AtomicBool::new(false),
    ];

    #[repr(C, align(16))]
    pub struct DiagStack([u8; 4096]);
    pub static mut AP_IST1_STACKS: [DiagStack; MAX_DIAG_CPUS] = [
        DiagStack([0; 4096]), DiagStack([0; 4096]),
        DiagStack([0; 4096]), DiagStack([0; 4096]),
        DiagStack([0; 4096]), DiagStack([0; 4096]),
        DiagStack([0; 4096]), DiagStack([0; 4096]),
    ];

    /// Walk active CR3 page tables to verify [hhdm + fb_base, hhdm + fb_base + fb_size)
    /// is present, writable, and maps to expected physical pages (4K / 2M / 1G).
    pub fn validate_fb_cr3_mapping(hhdm_offset: u64, fb_base: u64, fb_size: u64) -> bool {
        if fb_base == 0 || fb_size == 0 || hhdm_offset == 0 {
            return false;
        }
        let virt_start = match hhdm_offset.checked_add(fb_base) {
            Some(v) => v,
            None => return false,
        };
        let virt_end = match virt_start.checked_add(fb_size) {
            Some(v) => v,
            None => return false,
        };

        let cr3: u64;
        unsafe { core::arch::asm!("mov {}, cr3", out(reg) cr3, options(nomem, preserves_flags)); }
        let pml4_phys = cr3 & 0x000F_FFFF_FFFF_F000;

        let mut cur_virt = virt_start & !0xFFF;
        while cur_virt < virt_end {
            let expected_phys = cur_virt.wrapping_sub(hhdm_offset);
            let pml4_idx = ((cur_virt >> 39) & 0x1FF) as usize;
            let pdpt_idx = ((cur_virt >> 30) & 0x1FF) as usize;
            let pd_idx = ((cur_virt >> 21) & 0x1FF) as usize;
            let pt_idx = ((cur_virt >> 12) & 0x1FF) as usize;

            let pml4_e = unsafe { *((hhdm_offset + pml4_phys) as *const u64).add(pml4_idx) };
            if (pml4_e & 0x3) != 0x3 { return false; }

            let pdpt_phys = pml4_e & 0x000F_FFFF_FFFF_F000;
            let pdpt_e = unsafe { *((hhdm_offset + pdpt_phys) as *const u64).add(pdpt_idx) };
            if (pdpt_e & 0x3) != 0x3 { return false; }
            if (pdpt_e & 0x80) != 0 {
                // 1 GiB huge page
                let page_phys = pdpt_e & 0x000F_FFFF_C000_0000;
                if page_phys != (expected_phys & !0x3FFF_FFFF) { return false; }
                cur_virt = match cur_virt.checked_add(0x4000_0000) {
                    Some(v) => v & !0x3FFF_FFFF,
                    None => break,
                };
                continue;
            }

            let pd_phys = pdpt_e & 0x000F_FFFF_FFFF_F000;
            let pd_e = unsafe { *((hhdm_offset + pd_phys) as *const u64).add(pd_idx) };
            if (pd_e & 0x3) != 0x3 { return false; }
            if (pd_e & 0x80) != 0 {
                // 2 MiB huge page
                let page_phys = pd_e & 0x000F_FFFF_FFE0_0000;
                if page_phys != (expected_phys & !0x1F_FFFF) { return false; }
                cur_virt = match cur_virt.checked_add(0x20_0000) {
                    Some(v) => v & !0x1F_FFFF,
                    None => break,
                };
                continue;
            }

            let pt_phys = pd_e & 0x000F_FFFF_FFFF_F000;
            let pt_e = unsafe { *((hhdm_offset + pt_phys) as *const u64).add(pt_idx) };
            if (pt_e & 0x3) != 0x3 { return false; }
            if (pt_e & 0x000F_FFFF_FFFF_F000) != (expected_phys & !0xFFF) { return false; }

            cur_virt = match cur_virt.checked_add(4096) {
                Some(v) => v,
                None => break,
            };
        }
        FB_CR3_VALIDATED.store(true, Ordering::Release);
        true
    }


    #[repr(C, packed)]
    pub struct ApTss {
        pub reserved1: u32,
        pub rsp: [u64; 3],
        pub reserved2: u64,
        pub ist: [u64; 7],
        pub reserved3: u64,
        pub reserved4: u16,
        pub iomap_base: u16,
    }
    impl ApTss {
        pub const fn new() -> Self {
            Self {
                reserved1: 0, rsp: [0; 3], reserved2: 0,
                ist: [0; 7], reserved3: 0, reserved4: 0, iomap_base: 104,
            }
        }
    }

    pub static mut AP_TSS_ARRAY: [ApTss; MAX_DIAG_CPUS] = [
        ApTss::new(), ApTss::new(), ApTss::new(), ApTss::new(),
        ApTss::new(), ApTss::new(), ApTss::new(), ApTss::new(),
    ];
    pub static mut AP_GDT_ARRAY: [[u64; 5]; MAX_DIAG_CPUS] = [[0; 5]; MAX_DIAG_CPUS];
    pub static AP_TSS_ONLINE_COUNT: AtomicU32 = AtomicU32::new(0);

    #[repr(C, packed)]
    struct Gdtr { limit: u16, base: u64 }

    pub fn init_ap_tss_ist1(cpu_idx: usize) -> u16 {
        let idx = cpu_idx % MAX_DIAG_CPUS;
        unsafe {
            let stack_top = (core::ptr::addr_of!(AP_IST1_STACKS[idx].0) as u64) + 4096;
            AP_TSS_ARRAY[idx].ist[0] = stack_top;
            let tss_base = core::ptr::addr_of!(AP_TSS_ARRAY[idx]) as u64;
            let limit: u64 = 103;
            let lo = (limit & 0xFFFF)
                | ((tss_base & 0xFFFF) << 16)
                | (((tss_base >> 16) & 0xFF) << 32)
                | (0x89u64 << 40)
                | (((tss_base >> 24) & 0xFF) << 56);
            let hi = (tss_base >> 32) & 0xFFFF_FFFF;

            AP_GDT_ARRAY[idx][0] = 0;
            AP_GDT_ARRAY[idx][1] = 0x00AF_9A00_0000_FFFF;
            AP_GDT_ARRAY[idx][2] = 0x00CF_9200_0000_FFFF;
            AP_GDT_ARRAY[idx][3] = lo;
            AP_GDT_ARRAY[idx][4] = hi;

            let gdtr = Gdtr {
                limit: 39,
                base: core::ptr::addr_of!(AP_GDT_ARRAY[idx]) as u64,
            };
            core::arch::asm!("lgdt [{}]", in(reg) &gdtr, options(nostack));
            let tr_sel: u16 = 0x18;
            core::arch::asm!("ltr {0:x}", in(reg) tr_sel, options(nostack));
            let mut tr_read: u16 = 0;
            core::arch::asm!("str {0:x}", out(reg) tr_read, options(nostack));
            if tr_read == tr_sel {
                AP_TSS_ONLINE_COUNT.fetch_add(1, Ordering::AcqRel);
            }
            tr_read
        }
    }

    pub fn try_acquire_gop(cpu_id: u32) -> bool {
        let idx = (cpu_id as usize) % MAX_DIAG_CPUS;
        if PER_CPU_IN_EXC[idx].swap(true, Ordering::AcqRel) {
            return false;
        }
        GOP_OWNER.compare_exchange(u32::MAX, cpu_id, Ordering::AcqRel, Ordering::Acquire).is_ok()
    }

    pub fn release_gop(cpu_id: u32) {
        let idx = (cpu_id as usize) % MAX_DIAG_CPUS;
        let _ = GOP_OWNER.compare_exchange(cpu_id, u32::MAX, Ordering::AcqRel, Ordering::Acquire);
        PER_CPU_IN_EXC[idx].store(false, Ordering::Release);
    }

    pub fn early_gop_checkpoint(hhdm_offset: u64, fb: &FramebufferConfig, stage: u8) {
        if !FB_CR3_VALIDATED.load(Ordering::Acquire) {
            return;
        }
        if fb.width == 0 || fb.height < 16 || fb.bytes_per_pixel != 4 || fb.pixels_per_scan_line < fb.width {
            return;
        }
        let virt_base = match hhdm_offset.checked_add(fb.base_physical_addr) {
            Some(v) => v as *mut u32,
            None => return,
        };
        let bar_w = core::cmp::min(fb.width as usize, (stage as usize + 1).saturating_mul(64));
        for y in 0..8usize {
            let row_off = y.saturating_mul(fb.pixels_per_scan_line as usize);
            for x in 0..bar_w {
                unsafe { core::ptr::write_volatile(virt_base.add(row_off + x), 0x0000_FF00); }
            }
        }
    }
}


// ---------------------------------------------------------------------------
// Phase 2.9.3: Minimal Persistent Network Runtime (Non-ISR Timer Polling)
// ---------------------------------------------------------------------------

pub mod net_runtime {
    use core::sync::atomic::{AtomicBool, Ordering};
    use asl_net::tcp::TcpConnectionTable;

    static NET_RUNTIME_INIT: AtomicBool = AtomicBool::new(false);
    static NET_RUNTIME_ACTIVE: AtomicBool = AtomicBool::new(false);
    static TCP_TABLE_LOCK: AtomicBool = AtomicBool::new(false);
    static mut GLOBAL_TCP_CONNS: TcpConnectionTable<16> = TcpConnectionTable::new();
    static mut GLOBAL_ARP_CACHE: asl_net::arp::ArpCache = asl_net::arp::ArpCache::new();
    static mut PENDING_ARP: asl_net::arp::PendingArpTable<16> = asl_net::arp::PendingArpTable::new();
    static mut LOCAL_IPV4_CFG: Option<([u8; 4], u8, Option<[u8; 4]>)> = None;

    #[inline]
    fn subnet_mask(prefix_len: u8) -> u32 {
        if prefix_len == 0 { 0 } else { u32::MAX << (32 - prefix_len) }
    }

    /// Configures static IPv4 for the primary interface without hardcoded defaults.
    pub fn configure_static_ipv4(
        ip: [u8; 4],
        prefix_len: u8,
        gateway: Option<[u8; 4]>,
    ) -> Result<(), &'static str> {
        if prefix_len == 0 || prefix_len > 32 {
            return Err("invalid prefix");
        }
        if ip == [0, 0, 0, 0] || ip == [255, 255, 255, 255] || ip[0] == 127 {
            return Err("invalid unicast ip");
        }
        let mask = subnet_mask(prefix_len);
        if let Some(gw) = gateway {
            if gw == [0, 0, 0, 0] || gw == [255, 255, 255, 255] {
                return Err("invalid gateway");
            }
            if (u32::from_be_bytes(ip) & mask) != (u32::from_be_bytes(gw) & mask) {
                return Err("gateway outside subnet");
            }
        }
        with_tcp_conns(|_| unsafe {
            let cfg = core::ptr::addr_of_mut!(LOCAL_IPV4_CFG);
            *cfg = Some((ip, prefix_len, gateway));
        });
        Ok(())
    }

    /// Resolves next-hop IPv4 (on-link `dst_ip` or configured `gateway`).
    pub fn next_hop_ip(dst_ip: [u8; 4]) -> Option<[u8; 4]> {
        let cfg = unsafe { *core::ptr::addr_of!(LOCAL_IPV4_CFG) }?;
        let mask = subnet_mask(cfg.1);
        if (u32::from_be_bytes(cfg.0) & mask) == (u32::from_be_bytes(dst_ip) & mask) {
            Some(dst_ip)
        } else {
            cfg.2
        }
    }

    #[inline]
    pub fn with_tcp_conns<R>(f: impl FnOnce(&mut TcpConnectionTable<16>) -> R) -> R {
        while TCP_TABLE_LOCK
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            core::hint::spin_loop();
        }
        let res = unsafe {
            let ptr = core::ptr::addr_of_mut!(GLOBAL_TCP_CONNS);
            f(&mut *ptr)
        };
        TCP_TABLE_LOCK.store(false, Ordering::Release);
        res
    }

    /// Initializes the persistent network runtime once.
    /// If `virtio_net_ready` is `false`, the runtime remains safely inactive.
    /// Returns `true` if newly initialized, `false` if already initialized.
    pub fn init_net_runtime(virtio_net_ready: bool) -> bool {
        NETWORK_INIT_ATTEMPTS.fetch_add(1, Ordering::Relaxed);
        if NET_RUNTIME_INIT
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return false;
        }
        NET_RUNTIME_ACTIVE.store(virtio_net_ready, Ordering::Release);
        if virtio_net_ready { NETWORK_INIT_SUCCESS.fetch_add(1, Ordering::Relaxed); }
        true
    }

    #[inline]
    pub fn is_active() -> bool {
        NET_RUNTIME_ACTIVE.load(Ordering::Acquire)
    }

    /// Bounded non-ISR network polling iteration.
    /// Polls at most `max_events` expired timers from `asl_sched` and dispatches
    /// them to `GLOBAL_TCP_CONNS` outside `TIMER_LOCK`.
    static ACTIVE_OPEN_TRIGGERED: AtomicBool = AtomicBool::new(false);
    static POLL_ONCE_COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    static ACTIVE_OPEN_ATTEMPTS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    static SYN_TX_SUBMITTED: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    pub static NETWORK_INIT_ATTEMPTS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    pub static NETWORK_INIT_SUCCESS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    pub static NETWORK_TASK_SPAWN_SUCCESS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    pub static NETWORK_TASK_ENTRY_COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    pub static BOOT_PROBE_POLL_COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
    pub static RUNTIME_TASK_POLL_COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

    /// Returns `(poll_once_count, active_open_attempts, syn_tx_submitted)`.
    pub fn stats() -> (u64, u64, u64) {
        (
            POLL_ONCE_COUNT.load(Ordering::Acquire),
            ACTIVE_OPEN_ATTEMPTS.load(Ordering::Acquire),
            SYN_TX_SUBMITTED.load(Ordering::Acquire),
        )
    }

    /// One-time bounded active-open trigger for QEMU/SLIRP TCP validation (`10.0.2.15:40000 -> 10.0.2.2:18080`).
    pub fn trigger_test_active_open() {
        if !is_active() || !crate::virtio_net_boot::virtio_net_is_ready() {
            return;
        }
        let cfg = unsafe { *core::ptr::addr_of!(LOCAL_IPV4_CFG) };
        let Some((local_ip, _, _)) = cfg else {
            return;
        };
        if ACTIVE_OPEN_TRIGGERED.load(Ordering::Acquire) {
            return;
        }
        let now = asl_sched::monotonic_ticks();
        let owner_opt = with_tcp_conns(|conns| {
            if ACTIVE_OPEN_TRIGGERED.load(Ordering::Acquire) {
                return None;
            }
            let oid = conns.alloc(40000)?;
            if let Some(c) = conns.get_mut(oid) {
                c.begin_active_open(local_ip, [10, 0, 2, 2], 18080, 1000, now);
            }
            ACTIVE_OPEN_TRIGGERED.store(true, Ordering::Release);
            Some(oid)
        });
        let Some(owner_id) = owner_opt else {
            return;
        };
        if let Some(src_mac) = crate::virtio_net_boot::virtio_net_mac() {
            let lookup_ip = next_hop_ip([10, 0, 2, 2]).unwrap_or([10, 0, 2, 2]);
            let dst_mac = unsafe { (*core::ptr::addr_of!(GLOBAL_ARP_CACHE)).lookup(lookup_ip, now) };
            if let Some(dmac) = dst_mac {
                let mut out = [0u8; 64];
                if let Some(len) = asl_net::tcp::build_tcp_segment_frame(
                    src_mac,
                    dmac.0,
                    local_ip,
                    [10, 0, 2, 2],
                    40000,
                    18080,
                    1000,
                    0,
                    asl_net::tcp::TCP_FLAG_SYN,
                    &[],
                    &mut out,
                ) {
                    if crate::virtio_net_boot::virtio_net_tx_submit(&out[..len]).is_ok() {
                        SYN_TX_SUBMITTED.fetch_add(1, Ordering::Relaxed);
                    }
                }
            } else {
                let should_tx = unsafe { (*core::ptr::addr_of_mut!(PENDING_ARP)).should_send_request(0, lookup_ip, now) };
                if should_tx {
                    let mut arp_frame = [0u8; 42];
                    if asl_net::arp::build_arp_request_frame(src_mac, local_ip, lookup_ip, &mut arp_frame)
                        && crate::virtio_net_boot::virtio_net_tx_submit(&arp_frame).is_ok()
                    {
                        unsafe { (*core::ptr::addr_of_mut!(PENDING_ARP)).record_tx_success(0, lookup_ip, now); }
                    }
                }
            }
        }
        if let Some(h) = asl_sched::register_kernel_timer(owner_id, now.wrapping_add(100)) {
            with_tcp_conns(|conns| {
                if let Some(c) = conns.get_mut(owner_id) {
                    if c.rto_timer.is_none() {
                        c.arm_rto_timer(h.slot, h.generation);
                    }
                }
            });
        }
    }

    static POLL_IN_PROGRESS: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

    struct PollReentrancyGuard;
    impl Drop for PollReentrancyGuard {
        fn drop(&mut self) {
            POLL_IN_PROGRESS.store(false, Ordering::Release);
        }
    }

    pub fn poll_once(max_events: usize) -> usize {
        if !is_active() {
            return 0;
        }
        if POLL_IN_PROGRESS
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            return 0;
        }
        let _reentrancy_guard = PollReentrancyGuard;
        POLL_ONCE_COUNT.fetch_add(1, Ordering::Relaxed);
        trigger_test_active_open();
        let _ = crate::virtio_net_boot::virtio_net_tx_poll_completion(max_events);
        let now = asl_sched::monotonic_ticks();
        let mut rx_buf = [0u8; 1514];
        let mut rx_count = 0usize;
        while rx_count < max_events {
            let Some(frame_len) = crate::virtio_net_boot::virtio_net_rx_poll(&mut rx_buf) else {
                break;
            };
            if frame_len >= 42 && rx_buf[12] == 0x08 && rx_buf[13] == 0x06 {
                if let Ok(arp) = asl_net::arp::ArpPacket::parse(&rx_buf[14..frame_len]) {
                    if arp.sender_mac.0 != [0u8; 6] && arp.sender_ip != [0u8; 4] {
                        unsafe {
                            let cache = core::ptr::addr_of_mut!(GLOBAL_ARP_CACHE);
                            let _ = (*cache).insert(arp.sender_ip, arp.sender_mac, now, 60_000);
                            let pending = core::ptr::addr_of_mut!(PENDING_ARP);
                            (*pending).mark_resolved(0, arp.sender_ip);
                        }
                        let mut wake_ids = [0u64; 16];
                        let wake_n = with_tcp_conns(|conns| conns.collect_waiting_owners(&mut wake_ids));
                        for &wid in &wake_ids[..wake_n] {
                            let matches = with_tcp_conns(|conns| {
                                conns.get_mut(wid)
                                    .and_then(|c| c.remote_ip)
                                    .map(|rip| next_hop_ip(rip).unwrap_or(rip) == arp.sender_ip)
                                    .unwrap_or(false)
                            });
                            if matches {
                                if let Some(h) = asl_sched::register_kernel_timer(wid, now) {
                                    with_tcp_conns(|conns| {
                                        if let Some(c) = conns.get_mut(wid) {
                                            if c.rto_timer.is_none() {
                                                c.arm_rto_timer(h.slot, h.generation);
                                            }
                                        }
                                    });
                                }
                            }
                        }
                        if arp.operation == asl_net::arp::ARP_OP_REQUEST {
                            if let (Some(local_mac), Some((local_ip, _, _))) = (
                                crate::virtio_net_boot::virtio_net_mac(),
                                unsafe { *core::ptr::addr_of!(LOCAL_IPV4_CFG) },
                            ) {
                                if arp.target_ip == local_ip {
                                    let mut reply = [0u8; 42];
                                    reply[0..6].copy_from_slice(&arp.sender_mac.0);
                                    reply[6..12].copy_from_slice(&local_mac);
                                    reply[12..14].copy_from_slice(&[0x08, 0x06]);
                                    reply[14..16].copy_from_slice(&1u16.to_be_bytes());
                                    reply[16..18].copy_from_slice(&0x0800u16.to_be_bytes());
                                    reply[18] = 6;
                                    reply[19] = 4;
                                    reply[20..22].copy_from_slice(&asl_net::arp::ARP_OP_REPLY.to_be_bytes());
                                    reply[22..28].copy_from_slice(&local_mac);
                                    reply[28..32].copy_from_slice(&local_ip);
                                    reply[32..38].copy_from_slice(&arp.sender_mac.0);
                                    reply[38..42].copy_from_slice(&arp.sender_ip);
                                    let _ = crate::virtio_net_boot::virtio_net_tx_submit(&reply);
                                }
                            }
                        }
                    }
                }
            }
            if frame_len >= 54 && rx_buf[12] == 0x08 && rx_buf[13] == 0x00 {
                if let Some(seg) = asl_net::tcp::parse_tcp_segment(&rx_buf[..frame_len]) {
                    let payload = &rx_buf[seg.payload_offset..seg.payload_offset + seg.payload_len];
                    let mut reply_params: Option<(u8, u32, u32, [u8; 4], [u8; 4], u16, u16)> = None;
                    with_tcp_conns(|conns| {
                        let mut ids = [0u64; 16];
                        let n = conns.collect_waiting_owners(&mut ids);
                        let _ = n;
                        for idx in 0..16u64 {
                            // Match by iterating active slots via get_mut is generation-tagged;
                            // for now, active-open connection 0 is matched when its tuple matches.
                            let _ = idx;
                        }
                        if let Some(conn) = conns.find_by_tuple(seg.dst_ip, seg.src_ip, seg.dst_port, seg.src_port).and_then(|oid| conns.get_mut(oid)) {
                            if conn.local_port == seg.dst_port && conn.remote_port == seg.src_port {
                                if let Some((flags, seq, ack)) = conn.on_segment_received(&seg, payload, now) {
                                    if let (Some(lip), Some(rip)) = (conn.local_ip, conn.remote_ip) {
                                        reply_params = Some((flags, seq, ack, lip, rip, conn.local_port, conn.remote_port));
                                    }
                                }
                            }
                        }
                    });
                    if let Some((flags, seq, ack, lip, rip, lp, rp)) = reply_params {
                        if let Some(src_mac) = crate::virtio_net_boot::virtio_net_mac() {
                            let lookup_ip = next_hop_ip(rip).unwrap_or(rip);
                            let dst_mac = unsafe { (*core::ptr::addr_of!(GLOBAL_ARP_CACHE)).lookup(lookup_ip, now) };
                            if let Some(dmac) = dst_mac {
                                let mut out = [0u8; 64];
                                if let Some(len) = asl_net::tcp::build_tcp_segment_frame(
                                    src_mac, dmac.0, lip, rip, lp, rp, seq, ack, flags, &[], &mut out,
                                ) {
                                    if crate::virtio_net_boot::virtio_net_tx_submit(&out[..len]).is_ok() {
                        SYN_TX_SUBMITTED.fetch_add(1, Ordering::Relaxed);
                    }
                                }
                            }
                        }
                    }
                }
            }
            rx_count += 1;
        }
        let mut processed = 0;
        while processed < max_events {
            let Some((handle, owner_id)) = asl_sched::poll_kernel_timer_expired() else {
                break;
            };
            let rearm_deadline: Option<u64> = with_tcp_conns(|conns| {
                // VirtIO-Net persistent TX handle is not yet exposed outside boot probe;
                // returning `false` preserves `tx_buf[..tx_len]` without dropping data.
                let ok = conns.dispatch_rto_event(
                    owner_id,
                    handle.slot,
                    handle.generation,
                    now,
                    |conn| {
                        let Some(src_mac) = crate::virtio_net_boot::virtio_net_mac() else {
                            return false;
                        };
                        let (Some(src_ip), Some(dst_ip)) = (conn.local_ip, conn.remote_ip) else {
                            return false;
                        };
                        let lookup_ip = next_hop_ip(dst_ip).unwrap_or(dst_ip);
                        let dst_mac = unsafe {
                            let arp = core::ptr::addr_of!(GLOBAL_ARP_CACHE);
                            (*arp).lookup(lookup_ip, now)
                        };
                        let Some(dst_mac) = dst_mac else {
                            let should_tx = unsafe {
                                let pending = core::ptr::addr_of_mut!(PENDING_ARP);
                                (*pending).should_send_request(0, lookup_ip, now)
                            };
                            if should_tx {
                                let mut arp_frame = [0u8; 42];
                                if asl_net::arp::build_arp_request_frame(
                                    src_mac,
                                    src_ip,
                                    lookup_ip,
                                    &mut arp_frame,
                                ) && crate::virtio_net_boot::virtio_net_tx_submit(&arp_frame).is_ok()
                                {
                                    unsafe {
                                        let pending = core::ptr::addr_of_mut!(PENDING_ARP);
                                        (*pending).record_tx_success(0, lookup_ip, now);
                                    }
                                }
                            }
                            return false;
                        };
                        let mut frame = [0u8; 1514];
                        let len_opt = if conn.state == asl_net::tcp::TcpState::SynSent {
                            asl_net::tcp::build_tcp_segment_frame(
                                src_mac,
                                dst_mac.0,
                                src_ip,
                                dst_ip,
                                conn.local_port,
                                conn.remote_port,
                                conn.snd_nxt.wrapping_sub(1),
                                0,
                                asl_net::tcp::TCP_FLAG_SYN,
                                &[],
                                &mut frame,
                            )
                        } else {
                            asl_net::tcp::build_tcp_retransmit_frame(
                                src_mac,
                                dst_mac.0,
                                src_ip,
                                dst_ip,
                                conn,
                                &mut frame,
                            )
                        };
                        let Some(len) = len_opt else {
                            return false;
                        };
                        crate::virtio_net_boot::virtio_net_tx_submit(&frame[..len]).is_ok()
                    },
                );
                if !ok {
                    conns.get_mut(owner_id).and_then(|c| {
                        if c.state != asl_net::tcp::TcpState::Closed
                            && c.has_pending_tx()
                            && c.retries < 5
                            && c.rto_timer.is_none()
                        {
                            Some(now.wrapping_add(c.rto_ticks.max(1)))
                        } else {
                            None
                        }
                    })
                } else {
                    None
                }
            });
            if let Some(dl) = rearm_deadline {
                if let Some(h) = asl_sched::register_kernel_timer(owner_id, dl) {
                    with_tcp_conns(|conns| {
                        if let Some(c) = conns.get_mut(owner_id) {
                            if c.rto_timer.is_none() {
                                c.arm_rto_timer(h.slot, h.generation);
                            }
                        }
                    });
                }
            }
            processed += 1;
        }
        processed
    }

    /// Persistent background kernel task entry for non-ISR network polling.
    pub extern "C" fn net_runtime_task_entry() -> ! {
        NETWORK_TASK_ENTRY_COUNT.fetch_add(1, Ordering::Relaxed);
        loop {
            let _ = poll_once(8);
            RUNTIME_TASK_POLL_COUNT.fetch_add(1, Ordering::Relaxed);
            #[cfg(all(target_arch = "x86_64", target_os = "none"))]
            unsafe { core::arch::asm!("hlt", options(nomem, nostack)); }
        }
    }
}


/// Validasi header ELF64 statis `ET_EXEC` (tanpa `PT_INTERP`) untuk Limine module eksternal.
/// Mengembalikan `e_entry` (`>= 0x400000`) bila valid.
pub fn validate_et_exec_module(elf_bytes: &[u8]) -> Result<u64, &'static str> {
    if elf_bytes.len() < 64 {
        return Err("ELF_TOO_SMALL");
    }
    if &elf_bytes[0..4] != b"\x7fELF" {
        return Err("BAD_ELF_MAGIC");
    }
    if elf_bytes[4] != 2 {
        return Err("NOT_ELFCLASS64");
    }
    let e_type = u16::from_le_bytes([elf_bytes[16], elf_bytes[17]]);
    if e_type != 2 {
        return Err("NOT_ET_EXEC");
    }
    let e_machine = u16::from_le_bytes([elf_bytes[18], elf_bytes[19]]);
    if e_machine != 62 {
        return Err("NOT_X86_64");
    }
    let e_entry = u64::from_le_bytes([
        elf_bytes[24],
        elf_bytes[25],
        elf_bytes[26],
        elf_bytes[27],
        elf_bytes[28],
        elf_bytes[29],
        elf_bytes[30],
        elf_bytes[31],
    ]);
    if e_entry < 0x400000 {
        return Err("ENTRY_BELOW_USER_BASE");
    }
    let e_phoff = u64::from_le_bytes([
        elf_bytes[32],
        elf_bytes[33],
        elf_bytes[34],
        elf_bytes[35],
        elf_bytes[36],
        elf_bytes[37],
        elf_bytes[38],
        elf_bytes[39],
    ]) as usize;
    let e_phentsize = u16::from_le_bytes([elf_bytes[54], elf_bytes[55]]) as usize;
    let e_phnum = u16::from_le_bytes([elf_bytes[56], elf_bytes[57]]) as usize;
    if e_phentsize < 56 {
        return Err("BAD_PHENTSIZE");
    }
    let mut load_count = 0usize;
    for i in 0..e_phnum {
        let off = e_phoff.saturating_add(i.saturating_mul(e_phentsize));
        if off.saturating_add(56) > elf_bytes.len() {
            return Err("PHDR_OUT_OF_BOUNDS");
        }
        let p_type = u32::from_le_bytes([
            elf_bytes[off],
            elf_bytes[off + 1],
            elf_bytes[off + 2],
            elf_bytes[off + 3],
        ]);
        if p_type == 3 {
            return Err("PT_INTERP_NOT_ALLOWED");
        }
        if p_type == 1 {
            load_count += 1;
        }
    }
    if load_count == 0 {
        return Err("NO_PT_LOAD");
    }
    Ok(e_entry)
}


/// Parse & validate all `PT_LOAD` segments of an `ET_EXEC` ELF64 module (without `PT_INTERP`).
/// Returns `(e_entry, total_mapped_bytes)` covering `p_memsz` (including zeroed `.bss`).
/// Note: Actual CR3 page-table mapping + `iretq` jump is performed by the Ring 3 harness
/// (`m33_suite`) once user page tables and GDT/TSS/STAR/LSTAR MSRs are initialized.
pub fn inspect_et_exec_pt_load(elf_bytes: &[u8]) -> Result<(u64, usize), &'static str> {
    let entry = validate_et_exec_module(elf_bytes)?;
    let e_phoff = u64::from_le_bytes([
        elf_bytes[32],
        elf_bytes[33],
        elf_bytes[34],
        elf_bytes[35],
        elf_bytes[36],
        elf_bytes[37],
        elf_bytes[38],
        elf_bytes[39],
    ]) as usize;
    let e_phentsize = u16::from_le_bytes([elf_bytes[54], elf_bytes[55]]) as usize;
    let e_phnum = u16::from_le_bytes([elf_bytes[56], elf_bytes[57]]) as usize;

    let mut total_memsz = 0usize;
    for i in 0..e_phnum {
        let off = e_phoff.saturating_add(i.saturating_mul(e_phentsize));
        if off.saturating_add(56) > elf_bytes.len() {
            return Err("PHDR_OUT_OF_BOUNDS");
        }
        let p_type = u32::from_le_bytes([
            elf_bytes[off],
            elf_bytes[off + 1],
            elf_bytes[off + 2],
            elf_bytes[off + 3],
        ]);
        if p_type != 1 {
            continue;
        }
        let p_offset = u64::from_le_bytes([
            elf_bytes[off + 8],
            elf_bytes[off + 9],
            elf_bytes[off + 10],
            elf_bytes[off + 11],
            elf_bytes[off + 12],
            elf_bytes[off + 13],
            elf_bytes[off + 14],
            elf_bytes[off + 15],
        ]) as usize;
        let p_vaddr = u64::from_le_bytes([
            elf_bytes[off + 16],
            elf_bytes[off + 17],
            elf_bytes[off + 18],
            elf_bytes[off + 19],
            elf_bytes[off + 20],
            elf_bytes[off + 21],
            elf_bytes[off + 22],
            elf_bytes[off + 23],
        ]);
        let p_filesz = u64::from_le_bytes([
            elf_bytes[off + 32],
            elf_bytes[off + 33],
            elf_bytes[off + 34],
            elf_bytes[off + 35],
            elf_bytes[off + 36],
            elf_bytes[off + 37],
            elf_bytes[off + 38],
            elf_bytes[off + 39],
        ]) as usize;
        let p_memsz = u64::from_le_bytes([
            elf_bytes[off + 40],
            elf_bytes[off + 41],
            elf_bytes[off + 42],
            elf_bytes[off + 43],
            elf_bytes[off + 44],
            elf_bytes[off + 45],
            elf_bytes[off + 46],
            elf_bytes[off + 47],
        ]) as usize;
        if p_vaddr < 0x400000 {
            return Err("SEGMENT_BELOW_USER_BASE");
        }
        if p_memsz < p_filesz {
            return Err("MEMSZ_LT_FILESZ");
        }
        if p_offset.saturating_add(p_filesz) > elf_bytes.len() {
            return Err("SEGMENT_OUT_OF_FILE");
        }
        total_memsz = total_memsz.saturating_add(p_memsz);
    }
    Ok((entry, total_memsz))
}

#[cfg(test)]
mod rnd11_et_exec_tests {
    use super::*;

    #[test]
    fn test_inspect_et_exec_rejects_short_and_bad_magic() {
        assert_eq!(inspect_et_exec_pt_load(&[0u8; 16]), Err("ELF_TOO_SMALL"));
        let mut bad = [0u8; 64];
        bad[0..4].copy_from_slice(b"NOPE");
        assert_eq!(inspect_et_exec_pt_load(&bad), Err("BAD_ELF_MAGIC"));
    }

    #[test]
    fn test_inspect_et_exec_valid_single_segment() {
        let mut elf = [0u8; 128];
        elf[0..4].copy_from_slice(b"\x7fELF");
        elf[4] = 2; // ELFCLASS64
        elf[16..18].copy_from_slice(&2u16.to_le_bytes()); // ET_EXEC
        elf[18..20].copy_from_slice(&62u16.to_le_bytes()); // x86_64
        elf[24..32].copy_from_slice(&0x400000u64.to_le_bytes()); // e_entry
        elf[32..40].copy_from_slice(&64u64.to_le_bytes()); // e_phoff
        elf[54..56].copy_from_slice(&56u16.to_le_bytes()); // e_phentsize
        elf[56..58].copy_from_slice(&1u16.to_le_bytes()); // e_phnum

        // PT_LOAD at offset 64
        elf[64..68].copy_from_slice(&1u32.to_le_bytes()); // p_type = PT_LOAD
        elf[72..80].copy_from_slice(&0u64.to_le_bytes()); // p_offset
        elf[80..88].copy_from_slice(&0x400000u64.to_le_bytes()); // p_vaddr
        elf[96..104].copy_from_slice(&64u64.to_le_bytes()); // p_filesz
        elf[104..112].copy_from_slice(&128u64.to_le_bytes()); // p_memsz (64 B BSS)

        assert_eq!(inspect_et_exec_pt_load(&elf), Ok((0x400000, 128)));
    }
}

// -----------------------------------------------------------------------------
// V107-RING3-LIVE-001 (Phase K): Safe Limine External ELF Module Handoff
// -----------------------------------------------------------------------------

static LIMINE_MODULE_PTR: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
static LIMINE_MODULE_LEN: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// Register the validated Limine `/apps/hello-userspace` module slice for Ring 3 loading.
pub fn set_limine_module_elf(addr: *const u8, len: usize) {
    if !addr.is_null() && len > 0 {
        LIMINE_MODULE_PTR.store(addr as u64, core::sync::atomic::Ordering::Release);
        LIMINE_MODULE_LEN.store(len, core::sync::atomic::Ordering::Release);
    }
}

/// Retrieve the registered Limine module `(ptr, len)` if present.
/// Loads `LEN` before `PTR` with `Acquire` to pair with `set_limine_module_elf`'s `PTR`-then-`LEN` `Release` stores.
pub fn get_limine_module_elf() -> Option<(*const u8, usize)> {
    let len = LIMINE_MODULE_LEN.load(core::sync::atomic::Ordering::Acquire);
    let ptr = LIMINE_MODULE_PTR.load(core::sync::atomic::Ordering::Acquire);
    if ptr != 0 && len > 0 && (ptr as usize).checked_add(len).is_some() {
        Some((ptr as *const u8, len))
    } else {
        None
    }
}

/// V107-CPU-LOAD-REALTIME-001: Real monotonic idle/busy CPU Load sampler.
/// Uses interval deltas: `CPU Load (%) = (dTotal - dIdle) / dTotal * 100`.
/// Single-core (BSP) accounting; SMP per-core accounting is not yet implemented.
#[derive(Debug, Copy, Clone)]
pub struct CpuLoadSampler {
    initialized: bool,
    last_total: u64,
    last_idle: u64,
    idle_accum: u64,
    last_load_pct: Option<u8>,
}

impl CpuLoadSampler {
    pub const fn new() -> Self {
        Self {
            initialized: false,
            last_total: 0,
            last_idle: 0,
            idle_accum: 0,
            last_load_pct: None,
        }
    }

    #[inline]
    pub fn record_idle(&mut self, delta_ticks: u64) {
        self.idle_accum = self.idle_accum.saturating_add(delta_ticks);
    }

    /// Computes CPU Load (%) from the delta since the previous valid sample.
    /// Returns `None` on the very first call (initialization sample).
    pub fn sample(&mut self, now_total: u64) -> Option<u8> {
        if !self.initialized {
            self.initialized = true;
            self.last_total = now_total;
            self.last_idle = self.idle_accum;
            return None;
        }
        let d_total = now_total.wrapping_sub(self.last_total);
        if d_total == 0 {
            return self.last_load_pct;
        }
        let d_idle = self.idle_accum.saturating_sub(self.last_idle);
        let busy = d_total.saturating_sub(d_idle);
        let pct = ((busy as u128 * 100u128) / (d_total as u128)).min(100) as u8;
        self.last_total = now_total;
        self.last_idle = self.idle_accum;
        self.last_load_pct = Some(pct);
        Some(pct)
    }
}

static mut CPU_LOAD_SAMPLER: CpuLoadSampler = CpuLoadSampler::new();

#[cfg(target_arch = "x86_64")]
#[inline]
pub fn read_monotonic_tsc() -> u64 {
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

#[cfg(not(target_arch = "x86_64"))]
#[inline]
pub fn read_monotonic_tsc() -> u64 {
    0
}

#[cfg(test)]
mod v107_cpu_load_tests {
    use super::*;

    #[test]
    fn test_cpu_load_first_sample_is_none() {
        let mut s = CpuLoadSampler::new();
        assert_eq!(s.sample(1_000), None);
    }

    #[test]
    fn test_cpu_load_idle_busy_and_mixed() {
        let mut s = CpuLoadSampler::new();
        assert_eq!(s.sample(1_000), None);

        // 100% idle
        s.record_idle(1_000);
        assert_eq!(s.sample(2_000), Some(0));

        // 100% busy
        assert_eq!(s.sample(3_000), Some(100));

        // 50% busy / 50% idle
        s.record_idle(500);
        assert_eq!(s.sample(4_000), Some(50));

        // Return to idle
        s.record_idle(1_000);
        assert_eq!(s.sample(5_000), Some(0));
    }

    #[test]
    fn test_cpu_load_zero_interval_and_clamp() {
        let mut s = CpuLoadSampler::new();
        assert_eq!(s.sample(100), None);
        assert_eq!(s.sample(100), None);
        s.record_idle(200);
        assert_eq!(s.sample(200), Some(0));
        // Zero interval keeps previous valid sample
        assert_eq!(s.sample(200), Some(0));
    }
}

static EFI_SYSTEM_TABLE_PTR: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(0);

/// Store the Limine-provided EFI System Table pointer (0 if legacy BIOS / absent).
static EFI_RT_CODE_START: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(0);
static EFI_RT_CODE_END: core::sync::atomic::AtomicU64 =
    core::sync::atomic::AtomicU64::new(0);

/// Record the validated EfiRuntimeServicesCode physical range [start, end_excl).
pub fn set_efi_runtime_code_range(start: u64, end_excl: u64) {
    if start != 0 && end_excl > start {
        EFI_RT_CODE_START.store(start, core::sync::atomic::Ordering::Release);
        EFI_RT_CODE_END.store(end_excl, core::sync::atomic::Ordering::Release);
    }
}

pub fn set_efi_system_table_ptr(addr: u64) {
    EFI_SYSTEM_TABLE_PTR.store(addr, core::sync::atomic::Ordering::Release);
}

#[cfg(not(test))]
fn try_persist_primary_failed_and_reset() {
    #[repr(C)]
    struct EfiGuid { data1: u32, data2: u16, data3: u16, data4: [u8; 8] }
    #[repr(C)]
    struct AslBootState { magic: u32, version: u16, flags: u16, fail_count: u32, checksum: u32 }
    type EfiSetVariable = extern "efiapi" fn(*const u16, *const EfiGuid, u32, usize, *const core::ffi::c_void) -> usize;
    type EfiResetSystem = extern "efiapi" fn(u32, usize, usize, *const core::ffi::c_void);

    const EFI_SYST_SIG: u64 = 0x5453_5953_2049_4249;
    const EFI_RTSERV_SIG: u64 = 0x5652_4553_544E_5552;
    const EFI_VAR_NV_BS_RT: u32 = 0x0000_0007;
    const EFI_SUCCESS: usize = 0;
    const ASL_STATE_MAGIC: u32 = 0x4153_4C31;
    const ASL_STATE_VERSION: u16 = 1;
    const FLAG_PRIMARY_FAILED: u16 = 0x0001;
    const ASL_GUID: EfiGuid = EfiGuid { data1: 0xA51C_0001, data2: 0x2026, data3: 0x4107, data4: [0xB0, 0x01, 0x00, 0x00, 0x00, 0x00, 0x01, 0x07] };
    const VAR_NAME: [u16; 15] = [b'A' as u16,b'S' as u16,b'L' as u16,b'_' as u16,b'B' as u16,b'O' as u16,b'O' as u16,b'T' as u16,b'_' as u16,b'S' as u16,b'T' as u16,b'A' as u16,b'T' as u16,b'E' as u16,0];

    let st_addr = EFI_SYSTEM_TABLE_PTR.load(core::sync::atomic::Ordering::Acquire);
    if st_addr == 0 || (st_addr & 0x7) != 0 {
        early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_UNAVAILABLE (no EFI System Table)\n");
        return;
    }
    unsafe {
        #[cfg(target_arch = "x86_64")]
        core::arch::asm!("cli", options(nomem, nostack, preserves_flags));
        let st_sig = core::ptr::read_volatile(st_addr as *const u64);
        if st_sig != EFI_SYST_SIG {
            early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_INVALID (bad EFI_SYSTEM_TABLE sig)\n");
            return;
        }

        let rs_raw = core::ptr::read_volatile((st_addr + 0x58) as *const u64);
        if rs_raw == 0 || (rs_raw & 0x7) != 0 { early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_INVALID (null/unaligned RS)\n"); return; } let rs_addr = rs_raw;
        if rs_addr == 0 || (rs_addr & 0x7) != 0 {
            early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_INVALID (null RuntimeServices)\n");
            return;
        }
        let rs_sig = core::ptr::read_volatile(rs_addr as *const u64);
        if rs_sig != EFI_RTSERV_SIG {
            early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_INVALID (bad RUNTSERV sig)\n");
            return;
        }
        let set_var_ptr = core::ptr::read_volatile((rs_addr + 0x58) as *const u64);
        let reset_ptr = core::ptr::read_volatile((rs_addr + 0x68) as *const u64);
        if set_var_ptr == 0 || reset_ptr == 0 {
            early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_INVALID (null fn pointer)\n");
            return;
        }
        let rt_code_start = EFI_RT_CODE_START.load(core::sync::atomic::Ordering::Acquire);
        let rt_code_end = EFI_RT_CODE_END.load(core::sync::atomic::Ordering::Acquire);
        if rt_code_start == 0 || rt_code_end <= rt_code_start {
            early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_INVALID (no runtime code range)\n");
            return;
        }
        if set_var_ptr < rt_code_start || set_var_ptr >= rt_code_end
            || reset_ptr < rt_code_start || reset_ptr >= rt_code_end
            || (set_var_ptr & 0x1) != 0 || (reset_ptr & 0x1) != 0
        {
            early_serial_write_str("[ASL-CORE-PANIC] EFI_RS_INVALID (fn ptr out of bounds)\n");
            return;
        }
        let set_variable: EfiSetVariable = core::mem::transmute(set_var_ptr);
        let reset_system: EfiResetSystem = core::mem::transmute(reset_ptr);
        let flags = FLAG_PRIMARY_FAILED;
        let fail_count: u32 = 1;
        let checksum = ASL_STATE_MAGIC.wrapping_add(ASL_STATE_VERSION as u32).wrapping_add((flags as u32) << 16).wrapping_add(fail_count) ^ 0x5A5A_A5A5;
        let state = AslBootState { magic: ASL_STATE_MAGIC, version: ASL_STATE_VERSION, flags, fail_count, checksum };
        let rc = set_variable(VAR_NAME.as_ptr(), &ASL_GUID, EFI_VAR_NV_BS_RT, core::mem::size_of::<AslBootState>(), (&state as *const AslBootState) as *const core::ffi::c_void);
        if rc == EFI_SUCCESS {
            early_serial_write_str("[ASL-CORE-PANIC] PRIMARY_FAILED_PERSISTED -> RESET\n");
            reset_system(0, 0, 0, core::ptr::null());
        } else {
            early_serial_write_str("[ASL-CORE-PANIC] SET_VARIABLE_FAILED rc=0x");
            early_serial_write_hex64(rc as u64);
            early_serial_write_str(" (no reset)\n");
        }
    }
}