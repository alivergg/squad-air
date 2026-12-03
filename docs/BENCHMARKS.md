# Benchmarks & Capability Comparison

All runtime numbers on this page come strictly from real measurements on the test machine below (raw captures in [`bench/`](../bench/)). Unmeasured scenarios are explicitly marked as not yet measured.

---

## 1. Test Setup & Methodology

- **Machine:** AMD Ryzen 7 7700 (limited to 4 threads), 8 GB DDR5 usable, AMD Radeon R9 290X
- **OS:** Windows 11 Pro 25H2 (Build 26200)
- **Versions tested:** SquadAir `1.10` vs Discord `1.0.9270`
- **Game:** Counter-Strike 2 (`1280×960`, all low)
- **Workload:** Active 2-person voice call, **no screen share**
- **Tools:** CapFrameX (`bench/*.json`) + Windows Task Manager snapshot
- **Run order:** `discord` → `squadair` → `baseline (none)` → `discord` → `squadair`

---

## 2. Task Manager RAM & CPU Snapshot (In-Game, 2-Person Voice Call, No Screen Share)

| Client | RAM Snapshot | CPU Snapshot | Measurement Conditions |
| :--- | ---: | ---: | :--- |
| **SquadAir 1.10** | **7.2 MB** | **0.8%** | Working set, window minimized to tray, Windows `SetProcessWorkingSetSize` trimming active |
| **Discord 1.0.9270** | **865 MB** | **3.8%** | Group of 6 processes (+2.6 MB and +3.2 MB for two separate System Helper entries) |

> **What is NOT measured yet:** Commit size, SquadAir window-open RAM, time-averaged CPU, active 1080p60 screen-share RAM/CPU, Linux/macOS memory snapshots, and self-hosted coordinator live RSS.
> **Per-OS trimming caveat:** Minimize-to-tray memory trimming calls `SetProcessWorkingSetSize` on Windows and `malloc_zone_pressure_relief` on macOS (`crates/squad-core/src/mem.rs:1-23`). Linux builds currently do not trim heap memory in tray.

---

## 3. CS2 FPS (CapFrameX, 2-Person Voice Call, No Screen Share)

| Profile | Runs | Avg FPS (Mean) | Delta vs Baseline | 1% Low Avg (Mean) | Delta vs Baseline |
| :--- | :---: | ---: | ---: | ---: | ---: |
| Baseline (no VoIP) | `n=1` | `269.3` | — | `142.6` | — |
| **SquadAir 1.10** | `n=2` | **`250.7`** (`250.7 / 250.6`) | `-6.9%` | **`133.0`** (`134.8 / 131.1`) | `-6.8%` |
| Discord 1.0.9270 | `n=2` | `248.4` (`249.1 / 247.6`) | `-7.8%` | `131.9` (`135.0 / 128.7`) | `-7.5%` |

**Honest conclusion:** On this 4-thread machine, CS2 average FPS with SquadAir and Discord differs by **less than 1%**; both sit roughly **7% below baseline** with no voice app running. Because `n=1–2` is too small for tail-latency claims, Min FPS, Max FPS, and 0.1% lows are intentionally omitted.

---

## 4. Verified Build & Installer Sizes

| Artifact | Verified Size | Source |
| :--- | ---: | :--- |
| macOS Apple Silicon `.pkg` installer | **11.7 MiB** (`12,254,693 B`) | `dist/SquadAir-Installer-macos-arm64.pkg` |
| macOS Apple Silicon `squad-client` release binary | **28.1 MiB** (`29,477,376 B`) | `cargo build --release --locked` |
| Windows `x86_64` `.exe` standalone installer | **35.5 MiB** (`37,214,208 B`) | `dist/SquadAir-Setup-windows-x86_64.exe` |
| Android `arm64-v8a` signed `.apk` | **14.2 MiB** (`14,847,422 B`) | `dist/SquadAir-android-arm64.apk` |
| `squad-rendezvous` release binary (macOS ARM64) | **1.8 MiB** (`1,836,640 B`) | `cargo build --release --locked` |

---

## 5. Feature & Privacy Comparison

| Capability | SquadAir | Discord | TeamSpeak 6 | Mumble | Element (Matrix) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **No account / email / phone** | Yes (local `X25519` keys) | No | `myTS` for cloud features | Yes | No (homeserver account) |
| **End-to-end encryption** | Yes (`ChaCha20-Poly1305`) | Voice/video (DAVE); text not E2EE | Server-encrypted / P2P DM | Client-to-server TLS + OCB-AES | Yes (Olm/Megolm + Element Call) |
| **Free 1080p 60fps screen share** | Yes (Win/macOS send; all view) | Paid Nitro required | Yes (P2P / server-dependent) | No (upstream) | Yes (Element Call / SFU) |
| **6-digit code & zero-config LAN** | Yes (`SPAKE2` + LAN failover) | No | No | No | No |
| **Self-hostable server** | Yes (`1.8 MiB`, 1 UDP port) | No | Proprietary Docker/binary | Yes (`mumble-server`) | Yes (Matrix homeserver + SFU) |
| **Measured Windows RAM (2-person call)** | `7.2 MB` (tray) | `865 MB` (6 procs) | Not measured | Not measured | Not measured |
| **Open-source license** | `GNU AGPLv3` | Closed (`libdave` MIT) | Proprietary | `BSD 3-Clause` | `AGPLv3` / `Apache-2.0` |

*Last verified: **2026-12-03** against public product documentation and the Windows 11 Pro 25H2 benchmark above.*

---

## 6. How to Reproduce

1. Install [CapFrameX](https://www.capframex.com/) and launch CS2 at fixed settings on a repeatable benchmark map/route.
2. Alternate runs (`discord`, `squadair`, `none`) to reduce thermal/background drift; set `Info.Comment` accordingly.
3. For Task Manager RAM/CPU, minimize SquadAir to the tray (`minimize_to_tray = true`) during an active 2-person voice call and record working set alongside Discord's full process group.
4. Submit PRs with raw CapFrameX JSONs in `bench/` and full hardware/OS/version details.
