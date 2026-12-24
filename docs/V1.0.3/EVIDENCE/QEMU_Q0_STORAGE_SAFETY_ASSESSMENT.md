# QEMU Q0 STORAGE SAFETY ASSESSMENT
**Mission ID:** `ASL-V103-QEMU-RUNTIME-Q0-009`

- **Image Format:** `raw` disposable scratch images (`16 MiB` each).
- **Location:** `C:\ASL_V103_RND_REPORTS\scratch_nvme.img` and `scratch_vblk.img` (isolated outside `C:\asl`).
- **Host Disk Isolation:** **VERIFIED** — no physical host drives (`\\.\PhysicalDrive*`) will ever be attached.
- **Q0 Status:** No images created during Q0.
