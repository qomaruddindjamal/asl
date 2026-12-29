# R&D-12 — Risk & Deviation Register

1. **Physical Hardware:** `VERIFIED-ON-HARDWARE = 0 devices` (OPEN).
2. **Memory Floor:** `-m 3M` (`3072K`) fails with `0 B` serial; lowest verified bootable RAM in QEMU `q35` is **`4M` (`4096K`, `4,383 B` serial)**.
3. **Ring 3 Live `iretq`:** External `/apps/hello-userspace` module is validated (`[ASL-ELF64] ET_EXEC VALIDATED & LOADED`), but live `iretq` jump to `0x400000` is deferred to `v1.0.7`.
4. **COM2–COM4:** `UNKNOWN/NOT_TESTED` (not probed invasively).
5. **Stub/Unimplemented Drivers:** Physical NICs (`e1000`/`igb`/`r8169`/Broadcom), USB host/HID/MSC, GPU/DRM, Audio HDA/AC'97, Wi-Fi/BT, Printer.
6. **Multi-Arch:** `AArch64` partial (`aarch64_virt.ld` only); `RV64GC` not implemented; 150-arch scope is architectural ambition, not 150 working ports.
7. **Network Protocols:** No IPv4 fragmentation, no full RFC 9293 TCP congestion/window scaling.
8. **Pre-existing Compiler Warnings:** Minor `unused_*` and `non_camel_case_types` warnings remain in legacy crates; 0 warnings in new `discovery.rs`.
