<p align="center">
  <img src="assets/icons/icon.png" alt="SquadAir" width="96" height="96">
</p>

<h1 align="center">SquadAir</h1>

<p align="center">
  <strong>Mumble without the server, Discord without the account.</strong><br>
  Encrypted peer-to-peer voice chat and free 1080p 60fps screen sharing built in native Rust.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GNU%20AGPLv3-blue.svg" alt="License: GNU AGPLv3"></a>
  <a href="https://github.com/alivergg/squad-air/actions/workflows/ci.yml"><img src="https://img.shields.io/badge/tests-184%20Rust%20passing-brightgreen.svg" alt="184 Rust tests passing"></a>
  <img src="https://img.shields.io/badge/platforms-Win%20%7C%20macOS%20arm64%20%7C%20Linux%20%7C%20Android-informational.svg" alt="Platforms">
  <a href="https://apps.microsoft.com/detail/9PH8NXTQMC73"><img src="https://img.shields.io/badge/Microsoft%20Store-%241.99%20Signed%20MSIX-0078D4.svg" alt="Microsoft Store"></a>
  <a href="https://snapcraft.io/squad-air"><img src="https://img.shields.io/badge/Snap%20Store-squad--air-82BEA0.svg" alt="Snap Store"></a>
  <a href="https://squadair.app/"><img src="https://img.shields.io/badge/website-squadair.app-4cc38a.svg" alt="Website"></a>
</p>

<p align="center">
  <img src="docs/media/hero.gif" alt="SquadAir desktop demo showing instant room entry and free 1080p 60fps screen sharing" width="800">
</p>

---

- **Tiny background RAM footprint:** Native Rust + `iced` 0.13 desktop client (no Chromium/Electron). Minimized to the Windows tray during an active 2-person voice call, SquadAir measured **7.2 MB** working-set RAM and **0.8% CPU** vs **865 MB** and **3.8% CPU** for Discord ([methodology & raw data](docs/BENCHMARKS.md)).
- **Free 1080p 60fps screen sharing:** Stream monitors or windows at 720p, 1080p, or Native (30 / 60 FPS) with system audio on Windows and macOS — no Nitro subscription, with a P2P forwarding tree, AIMD Auto bitrate, and paused video/audio capture when zero viewers are watching.
- **No accounts, instant connect:** End-to-end encrypted (`ChaCha20-Poly1305` + `BLAKE3`) rooms for up to **10 peers**. Join by 6-digit `SPAKE2` code, `squad://` link, `X25519` friend QR, or one-click offline LAN rooms (`UDP 3479`).

---

## Install

| Platform / Channel | Command or Link | Status |
| :--- | :--- | :--- |
| **Windows (Free `.exe`)** | [GitHub Releases](https://github.com/alivergg/squad-air/releases/latest) (`SquadAir-Setup-windows-x86_64.exe`, `35.5 MiB`, `/S` silent) | Live (unsigned; SmartScreen prompt) |
| **Windows (Microsoft Store)** | [Microsoft Store ($1.99)](https://apps.microsoft.com/detail/9PH8NXTQMC73) — Microsoft-signed MSIX, zero SmartScreen | Live (CI-automated `msstore publish`) |
| **Windows (Scoop)** | `scoop bucket add squadair https://github.com/alivergg/scoop-bucket && scoop install squadair/squadair` | Live (auto-updated) |
| **Windows (Winget)** | `winget install SquadAir.SquadAir` | Pending ([winget-pkgs PR #485946](https://github.com/microsoft/winget-pkgs/pull/485946)) |
| **macOS Apple Silicon (`arm64`)** | `brew install --cask alivergg/tap/squadair` or [`.pkg` (`11.7 MiB`)](https://github.com/alivergg/squad-air/releases/latest) | Live (ad-hoc signed, unnotarized) |
| **Linux (`x86_64`, Snap)** | `sudo snap install squad-air` | Live (auto-updated `latest/stable`) |
| **Linux (`.deb`/`.rpm`/Arch/tar)** | [GitHub Releases](https://github.com/alivergg/squad-air/releases/latest) (`apt`, `dnf`, `pacman`, `.tar.gz`) | Live (CI-built per release) |
| **Android (`arm64-v8a`, 8.0+)** | [SquadAir-android-arm64.apk (`14.2 MiB`)](https://github.com/alivergg/squad-air/releases/latest/download/SquadAir-android-arm64.apk) | Live (release-keystore signed APK) |

---

## Screenshots

| Active Squad Room & 1080p60 Stream | Lobby, 6-Digit Code & LAN Rooms |
| :---: | :---: |
| ![SquadAir active voice room with live stream and encrypted chat](docs/img/room.png) | ![SquadAir lobby with 6-digit SPAKE2 code, LAN host, and X25519 friends](docs/img/lobby.png) |

---

## Limitations (Current Scope)

- **Squad-sized rooms only:** Up to **10 peers** per room. No persistent servers, channels, roles, bots, or moderation logs.
- **P2P exposes peer IPs to room teammates:** Joining a room exchanges public `IP:port` and local LAN hints with other peers in that room. There is no hide-IP / relay-only mode.
- **UDP required:** Signaling (`UDP 3478`), LAN discovery (`UDP 3479`), and P2P media require UDP.
- **CPU screen-share encoding:** Currently uses a multi-threaded CPU 4-lane JPEG-stripe & 64×64 dirty-tile codec with 5+1 XOR-FEC (no GPU hardware encoder wired in yet).
- **Platform gaps:** Linux currently supports voice, chat, files, LAN rooms, and viewing streams — **screen-share sending, global hotkeys, and Wayland layer-shell overlay are not implemented yet**. macOS builds target **Apple Silicon (`arm64`) only** (no Intel `x86_64`). Android is **receive-only** for screen share.
- **Cryptography audit:** No independent third-party audit has been completed yet. See [SECURITY.md](SECURITY.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

---

## Verify It Yourself

1. **Check release hashes:** Compare downloaded assets against `SHA256SUMS.txt` attached to every [GitHub Release](https://github.com/alivergg/squad-air/releases/latest).
2. **Build & test from source** (6-crate Rust workspace, **184 passing unit + E2E tests**):
   ```bash
   cargo test --workspace --locked -- --test-threads=1
   cargo build --release --locked -p squad-client -p squad-rendezvous
   ```
3. **Reproduce the benchmark:** Raw CapFrameX captures live in [`bench/`](bench/) with full methodology in [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) and [`bench/README.md`](bench/README.md).

---

## Documentation

- [docs/FEATURES.md](docs/FEATURES.md) — Full feature breakdown, DSP/Opus settings, hotkeys, and OS support matrix
- [docs/BENCHMARKS.md](docs/BENCHMARKS.md) — Windows RAM/CPU & CS2 CapFrameX benchmark results + comparison table
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — 6-crate workspace, 3-tier UDP transport, crypto primitives, and stream relay tree
- [docs/SELF_HOSTING.md](docs/SELF_HOSTING.md) — Running your own `squad-rendezvous` coordinator (`1.8 MiB` binary or Docker)
- [docs/BUILD.md](docs/BUILD.md) — Building desktop, Android APK, and installers from source
- [CONTRIBUTING.md](CONTRIBUTING.md) · [SECURITY.md](SECURITY.md) · [CHANGELOG.md](CHANGELOG.md)

---

## Roadmap

- Native GPU video encoders (VideoToolbox on macOS, MediaFoundation/NVENC/AMF/QSV on Windows, VA-API on Linux)
- Linux screen-share capture (PipeWire Portal / X11), global hotkeys, and Wayland layer-shell overlay
- OS `squad://` protocol handler registration on Windows & macOS; Intel macOS (`x86_64`) & Linux `arm64` builds
- OS keychain integration for local `X25519` identity secrets and cryptographic release signature verification

---

## License

Licensed under the **GNU Affero General Public License v3.0 (`AGPL-3.0-only`)** — see [LICENSE](LICENSE).
