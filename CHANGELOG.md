# Changelog

All entries below are derived strictly from git tags and commit history in this repository.

---

## [Unreleased]

Changes committed on `main` after `v1.4` (`671c575`) and local working-tree improvements:

- **Core & Networking:**
  - Extracted shared `squad-core` crate and made `tract-onnx` optional (`desktop-dsp` vs `android-ffi`)
  - Added P2P stream relay forwarding tree (`stream_tree.rs`: 2 direct + 2 per desktop relay node) and AIMD `AutoBitrateController` with bitrate presets (`Auto`, `8 / 12 / 20 / 30 Mbps`)
  - Added randomized 32-bit per-session sequence epochs (`random_session_seq_start`), host-side per-IP `SPAKE2` short-code brute-force rate limiting, encrypted per-room chat history at rest (`SQH1` `ChaCha20-Poly1305`, `0600` Unix perms), zero-viewer loopback system audio gating, and case-insensitive `SQUAD://` invite parsing
- **Android Client (`android/`):**
  - Implemented native Jetpack Compose Material 3 Dark UI, `VoiceCallForegroundService`, `AudioRouteController`, UniFFI bindings, zero-copy `ANativeWindow` `StreamStageView` with PiP, Friend QR App Links, 10-language localization, and GitHub release `AppUpdater` with APK signing-certificate verification
- **Desktop UI & Packaging:**
  - Added Material SVG icons, Friend QR modal, clickable chat links, custom context menus, single-instance IPC, 10-language Fluent i18n, Snap `core24` Rust build, and Microsoft Store MSIX publishing workflow
- **Website & Documentation:**
  - Added 5-language switcher (`EN`, `RU`, `UK`, `TR`, `PT`), `add-friend.html`, `technical.html`, `site/facts.json`, automated claim & media checks, verified Windows CapFrameX benchmark data in `bench/`, and Screen Studio demo videos

---

## [v1.4] — 2026-11-20

- `fix(ui): normalize command shortcuts across non-English keyboard layouts` (`671c575`)

## [v1.3] — 2026-11-20

- `fix(invites,dsp): prevent duplicate room invites and normalize loud sound cues` (`94b38ed`)

## [v1.2] — 2026-11-19

- `feat(client,ci): set rv.squadair.app as default server with preset selector and add VPS deploy workflow` (`b25122b`)

## [v1.1] — 2026-11-18

- `ci(workspace): ignore markdown-only pushes in release workflow and embed release version` (`e67358f`)

## [v1.0] — 2026-11-18

- `docs(readme): add project avatar header, 3-tier routing docs, and Linux distro install guides` (`87db632`)
