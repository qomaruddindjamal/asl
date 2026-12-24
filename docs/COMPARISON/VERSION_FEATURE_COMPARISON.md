# VERSION FEATURE COMPARISON
| Feature | V1.0.2 | V1.0.3 | V1.0.4–V1.0.9 |
|---|---|---|---|
| `x86_64` Cold Boot | VERIFIED | VERIFIED | Planned |
| `asl-kernel-core` Modular | No (5,126 LoC) | **VERIFIED (86 LoC, 8 modules)** | Maintained |
| ELF64 + Ring 3 + 4 Syscalls | Missing | **Unit-Tested (9 tests); QEMU NOT VERIFIED** | Full Userspace |
| NVMe / VirtIO-blk / VirtIO-net | Missing | **Unit-Tested (6 tests); QEMU NOT VERIFIED** | Full Hardware |
