# V1.0.3 TEST RESULTS
- **Workspace Unit Tests (`cargo test --workspace --lib`):** **289 passed, 0 failed, 0 ignored**.
- **Release Build (`x86_64-unknown-none`):** **PASS** (`3.36s`).
- **Q0:** COMPLETE | **Q1:** PARTIAL (cold boot PASS; Ring 3 NOT VERIFIED).
- **Q2 (NVMe):** PARTIAL — `q2_nvme_16m.img` (`16,777,216` bytes, SHA-256 `080ACF35A507AC9849CFCBA47DC2AD83E01B75663A516279C8B9D243B719643E`), QEMU `10.2.50`, PCI discovery 7 devices on Bus 0 **VERIFIED**; NVMe controller init, Identify NS, live DMA, 4 KiB R/W, and Flush **NOT VERIFIED** (PCI discovery does not prove NVMe driver init or block I/O).
