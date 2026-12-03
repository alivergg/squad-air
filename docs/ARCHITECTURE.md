# SquadAir Architecture & Protocol Overview

SquadAir is organized as a **6-crate Rust workspace** plus a native Jetpack Compose Android client bridged via UniFFI.

---

## 1. Six-Crate Workspace

| Crate | Purpose |
| :--- | :--- |
| [`crates/squad-proto`](../crates/squad-proto) | Big-endian wire framing (`MAX_UDP_PAYLOAD = 1200 B`, `MAX_ROOM_PEERS = 10`), `ChaCha20-Poly1305` AEAD, `BLAKE3` KDF, randomized 32-bit per-session sequence epochs, `ReplayWindow` (`128`) & `LargeReplayWindow` (`2048`), `squad://` URI parsing. |
| [`crates/squad-rendezvous`](../crates/squad-rendezvous) | Stateless RAM-only Tokio UDP coordinator (`--bind 0.0.0.0:3478`, opt-in `--enable-relay`). TTLs: `6 s` room peer, `15 s` presence, `600 s` 6-digit code, `60 s` rate-limit buckets. |
| [`crates/squad-dsp`](../crates/squad-dsp) | 48 kHz mono `10 ms` (480-sample) audio engine using `cpal` (desktop) / `libaaudio.so` (Android) + `ringbuf` SPSC buffers, `rubato` FFT resampler, `Opus` (`24/40/64/96 kbps` desktop, default `40 kbps`; `96 kbps` stream audio), `RNNoise`, WebRTC `AEC3`, optional desktop BYO `DeepFilterNet3`, 4 static jitter profiles (`10/20/30/50 ms`). |
| [`crates/squad-video`](../crates/squad-video) | Screen/window capture (Windows DXGI + GDI, macOS CoreGraphics; Linux capture not yet implemented) and a multi-threaded CPU 4-lane JPEG-stripe + 64×64 dirty-tile / Deflate codec with interleaved 5+1 `XOR-FEC`. |
| [`crates/squad-core`](../crates/squad-core) | Shared desktop & Android engine: 3-tier UDP mesh, P2P stream relay tree (`DIRECT_STREAM_FANOUT = 2`, `RELAY_NODE_FANOUT = 2`), AIMD `AutoBitrateController`, `SPAKE2`/`X25519` crypto, encrypted room history (`30` msgs/room) & `512 MiB` file swarm, LAN broadcast (`UDP 3479`), UniFFI Android bindings. |
| [`crates/squad-client`](../crates/squad-client) | Desktop UI (`iced` 0.13), `wgpu::Texture` video shader, native Win32/AppKit click-through HUD overlay (default opacity `82%`), system tray, 10 Fluent localizations, GitHub `SHA256SUMS.txt` updater. |

---

## 2. Three-Tier Hybrid UDP Transport

```mermaid
graph LR
    A["Peer A (Desktop / Android)"]
    B["Peer B (Desktop / Android)"]
    C["Peer C (Connected Teammate)"]
    RV["squad-rendezvous (UDP 3478)<br/>RAM-only: 6s room · 15s presence · 600s code"]

    A -.->|"Signaling & NAT hints"| RV
    B -.->|"Signaling & NAT hints"| RV
    A <==>|"Tier 1: Direct P2P / LAN UDP (Voice, Video, Chat, Files)"| B
    A -.->|"Tier 2: 1-Hop Peer-Mesh Relay (Voice, Video, Chat)"| C
    C -.->|"Opaque ChaCha20-Poly1305 Envelope"| B
    A -.->|"Tier 3: Opt-In Server Relay (<=320B, 150 pps, Voice & Chat only)"| RV
    RV -.->|"Video (0x51..0x59) & Files (0x40..0x43) Blocked"| B
```

---

## 3. Cryptography & Trust Boundaries

- **Room Media & Chat AEAD:** `ChaCha20-Poly1305` (256-bit key derived via `blake3::derive_key("squad-air-e2ee-chacha20poly1305-v1", &secret)`), 18-byte cleartext `P2pHeader` AAD, 16-byte Poly1305 tag, 96-bit nonce `[peer_id:2B][msg_type:1B][seq_num:8B][0x00]`. Sequence counters start at a random 32-bit epoch per session to avoid deterministic nonce reuse on rejoin.
- **Friend Invites (`sqf_`):** Dual-DH `X25519` (ephemeral-static + static-static), all-zero output rejection, `BLAKE3` KDF, `ChaCha20-Poly1305` with random 12-byte `OsRng` nonce and 96-byte AAD.
- **6-Digit Codes & LAN Passwords:** `SPAKE2` (`Ed25519Group`) sealing `(room_id, secret)` directly P2P. Both coordinator and host enforce `5` failed attempts per `60 s` → `60 s` IP block. *Trust note:* a passive coordinator never sees the room secret, but because 6-digit codes are registered on the coordinator for discovery, share full `squad://` links or self-host `squad-rendezvous` if you do not trust the coordinator operator.
- **Local Storage:** `config.toml` (local `X25519` private key + saved room URIs), `friends.json`, and encrypted per-room chat history (`SQH1` `ChaCha20-Poly1305`) are written atomically with Unix `0600` permissions (Windows uses user-profile ACLs; OS keychain integration is not yet implemented).
- **Peer IP Visibility:** Room members learn each other's public `IP:port` and up to 4 local LAN hints for direct UDP hole punching. No hide-IP / relay-only mode exists.
- **Audit Status:** No independent third-party audit has been completed yet.

---

## 4. Screen-Share Forwarding Tree & ABR

- When `<= 2` viewers subscribe, the streamer transmits directly to each viewer.
- When `> 2` viewers subscribe, `crates/squad-core/src/net/stream_tree.rs` builds a balanced P2P relay tree (`DIRECT_STREAM_FANOUT = 2` from streamer, `RELAY_NODE_FANOUT = 2` per desktop relay-capable viewer; Android remains leaf-only).
- In `Auto` bitrate mode (default; e.g. `14 Mbps` anchor at 1080p60), AIMD congestion control steps bitrate down on PLI bursts (`-20%`) or TX drops (`-15%`) to a `2.5 Mbps` floor and recovers smoothly once stable.
- Video capture/encode and loopback system audio capture/encode stay stopped when zero viewers are watching (and local preview is off).
