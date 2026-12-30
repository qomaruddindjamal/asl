# V107 Baseline Verification Report (`v1.0.6`)

**Mission ID:** `ASL-V107-INIT-01`  
**Date:** 2026-12-29

## 1. Git Baseline Verification
- Verified canonical HEAD: `7b661e805c282ee465f80f90a3b352d07d7d4767` (`Merge pull request #25 from qomaruddindjamal/docs/v1.0.6-post-release-readme`).
- Preceding commits confirm `v1.0.6` release (`785c074`) and README update (`08d4a0a`, `8c1925c`).

## 2. Historical vs Re-Verified Evidence
| Check | Historical (`v1.0.6` README) | This Mission (`ASL-V107-INIT-01`) |
|---|---|---|
| Cargo Workspace | 32 members | Confirmed in `asl-kernel/Cargo.toml` |
| Host Tests | `381 passed, 0 failed, 0 ignored` | Not re-run in setup-only mission (historical baseline preserved) |
| QEMU VM (`q35`) | `VERIFIED-ON-VM` (`-m 4M` & `-m 256M`) | Historical baseline preserved |
| Physical Hardware | `0 devices` (`VERIFIED-ON-HARDWARE`) | Unchanged (`0 devices`) |
| Primary / Shell / Secondary | Synced at `v1.0.6` (`49/49` Shell, `14/14` Secondary) | Source audited read-only |

**Status:** **PASS** — Baseline `7b661e8` verified and preserved intact.
