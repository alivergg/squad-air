# SquadAir Features & Platform Matrix

Every capability listed below is verified directly against the source tree.

---

## 1. Platform Support Matrix

| Feature | Windows (`x86_64`) | macOS (`Apple Silicon arm64`; no Intel) | Linux (`x86_64`, X11) | Linux (`x86_64`, Wayland) | Android (`arm64-v8a`, 8.0+) |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Voice chat (48 kHz Opus, RNNoise, AEC3)** | Yes (WASAPI) | Yes (CoreAudio) | Yes (ALSA/cpal) | Yes (ALSA/cpal) | Yes (AAudio, 40 kbps) |
| **DeepFilterNet3 ONNX (BYO `.onnx`)** | Yes | Yes | Yes | Yes | No (compiled out) |
| **Screen share — Send (video)** | Yes (DXGI + GDI) | Yes (CoreGraphics) | **Not yet** | **Not yet** | **Not yet** |
| **Screen share — Send (system audio)** | Yes (WASAPI Process Loopback) | Yes (SCK / CoreAudio Tap / virtual) | Partial (ALSA monitor) | Partial (ALSA monitor) | **Not yet** |
| **Screen share — View & audio** | Yes (`wgpu`) | Yes (`wgpu`) | Yes (`wgpu`) | Yes (`wgpu`) | Yes (`SurfaceView` + PiP) |
| **Click-through in-game overlay** | Yes (Win32 `WS_EX_TRANSPARENT`) | Yes (AppKit `ignoresMouseEvents`) | Partial (basic window) | **Not yet** (no layer-shell) | N/A (PiP for streams) |
| **Global hotkeys (PTT/PTM/Mute/Deafen)** | Yes (+ `Mouse3–5`) | Yes (+ `Mouse3–5`, TCC) | **Not yet** | **Not yet** | Touch / notification |
| **System tray / background service** | Yes (+ RAM trim) | Yes (+ RAM trim) | Yes (AppIndicator) | SNI tray host | Foreground service |
| **Auto-update** | Yes (`SHA256SUMS.txt` / Store) | Yes (`SHA256SUMS.txt`) | Yes (`SHA256SUMS.txt` / Snap) | Yes (`SHA256SUMS.txt` / Snap) | Yes (APK cert + SHA-256) |
| **LAN rooms (Host & Join, UDP 3479)** | Yes | Yes | Yes | Yes | Yes (`MulticastLock`) |
| **Friends, QR, Chat & Files (≤512 MiB)** | Yes | Yes | Yes | Yes | Yes |
| **OS `squad://` deep-link handler** | Not yet (paste works) | Not yet (paste works) | Yes (`.desktop`) | Yes (`.desktop`) | Yes (App Links + `squad://`) |
| **UI localizations** | 10 languages | 10 languages | 10 languages | 10 languages | 10 languages |

---

## 2. Audio DSP (`squad-dsp`)

- **Format:** `48 kHz` mono, `10 ms` (`480` samples) frames, `rubato` FFT resampling when device rate differs.
- **Opus:** Selectable `24 / 40 / 64 / 96 kbps` on desktop (default `40 kbps`; Android fixed at `40 kbps`), `96 kbps` for stream system audio, in-band FEC (`5%` loss target), PLC (`MAX_PLC_CONSECUTIVE = 3`), RMS VAD (`-45.0 dB` default, `250 ms` hold) with `1500 ms` DTX keepalives.
- **Noise Suppression & AEC:** `RNNoise` on by default; WebRTC `AEC3` opt-in; optional desktop BYO `DeepFilterNet3` ONNX (`<config_dir>/squad-air/models/deepfilternet3.onnx`, falls back to RNNoise when absent).
- **Jitter Profiles (static, non-adaptive):** `LAN` (`10 ms`), `Low` (`20 ms`), `Balanced` (`30 ms`, default), `Wi-Fi` (`50 ms`).
- **Mixing & Controls:** Per-peer volume `0%–200%`, stream audio volume `0%–200%`, normalized sound cues `0%–200%`, soft limiter.

---

## 3. Screen Share (`squad-video` + `squad-core`)

- **Resolutions & FPS:** `720p`, `1080p` (default), `Native` at `30` or `60 FPS` (default `60`).
- **Bitrate:** `Auto` (AIMD congestion control; e.g. `14 Mbps` anchor at 1080p60) or manual `8 / 12 / 20 / 30 Mbps`.
- **Codec & Recovery:** Multi-threaded CPU 4-lane JPEG-stripe IDR + 64×64 dirty-tile P-frames, interleaved 5+1 `XOR-FEC`, PLI recovery, P2P forwarding tree (2 direct + 2 per desktop relay node).
- **Zero Viewers:** Video capture/encode and loopback system audio stay stopped when nobody is watching (and local preview is off).

---

## 4. Controls, Chat, LAN & Local Storage

- **Default Hotkeys (Windows & macOS):** Push-to-Mute `KeyV`, Push-to-Talk `CapsLock`, Toggle Mute `F9`, Deafen `F10` (plus `Mouse3`/`Mouse4`/`Mouse5`; no overlay toggle hotkey).
- **Overlay:** Default opacity `82%` (range `30%–100%`), optional speaking-only filter.
- **Chat & Files:** Up to `900 B` per text message, last `30` messages encrypted per room on disk (`ChaCha20-Poly1305`, `0600` Unix perms), clipboard inline screenshots `<= 200 KiB` (`Ctrl/Cmd+V`), `BLAKE3`-verified P2P file swarm up to `512 MiB` (`1024 B` chunks), custom avatars `<= 64 KiB` pruned after `30 days`.
- **Config Paths:** `%APPDATA%\squad-air` (Windows), `~/Library/Application Support/squad-air` (macOS), `~/.config/squad-air` (Linux). Logs go to stdout/stderr (`RUST_LOG`) on desktop/server and Android logcat (`SquadAirRust`).
