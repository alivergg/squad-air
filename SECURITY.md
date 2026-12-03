# Security Policy

## Reporting a Vulnerability

Please report security vulnerabilities privately to **[security@squadair.app](mailto:security@squadair.app)** (also published at [`/.well-known/security.txt`](site/.well-known/security.txt) per RFC 9116).

**Do not open a public GitHub issue** for unpatched security bugs. Include:

- Affected crate, platform, or release tag (e.g. `v1.10`)
- Reproduction steps or proof of concept
- Estimated security impact

---

## Audit Status & Scope Disclosure

- **Independent Audit Status:** SquadAir has **not yet undergone an independent third-party cryptographic audit**. The entire GNU AGPLv3 codebase is open for review and currently passes **184** Rust workspace unit & E2E tests.
- **Cryptography Used:**
  - Room media, chat, and files: `ChaCha20-Poly1305` AEAD with `BLAKE3` KDF, 18-byte `P2pHeader` AAD, randomized 32-bit per-session sequence epochs, and 128/2048-packet replay windows.
  - Friend invites (`sqf_`): Dual-DH `X25519` + `BLAKE3` + `ChaCha20-Poly1305` (96-byte AAD).
  - 6-digit voice codes & LAN passwords: `SPAKE2` (`Ed25519Group`) with `5` fails / `60 s` → `60 s` IP rate limits on both coordinator and host.
- **Known Trust Boundaries:**
  - **Peer IP addresses:** Direct P2P rooms share public `IP:port` and local LAN hints among room members. No hide-IP / relay-only mode exists.
  - **6-digit voice codes:** Because 6-digit codes are registered on the coordinator for discovery, a passive coordinator cannot read the room secret, but an untrusted active coordinator could participate in SPAKE2. Use full `squad://` invite links or a self-hosted `squad-rendezvous` instance when coordinator trust is required.
  - **Release integrity:** Desktop auto-updates verify SHA-256 against `SHA256SUMS.txt` over HTTPS/TLS 1.2+ (no GPG/cosign signature check yet). Android updates additionally verify APK signing certificate compatibility and non-downgrade `versionCode`. Windows GitHub `.exe` is unsigned (Microsoft Store MSIX is signed by Microsoft); macOS `.app` is ad-hoc signed and unnotarized.
  - **Local key storage:** `config.toml`, `friends.json`, and encrypted chat history (`SQH1` `ChaCha20-Poly1305`) use Unix `0600` permissions (Windows user-profile ACLs); OS keychain integration is on the roadmap.
