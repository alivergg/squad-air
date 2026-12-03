# Contributing to SquadAir

Thank you for helping improve SquadAir! All contributions are licensed under the **GNU Affero General Public License v3.0 (`AGPL-3.0-only`)** — see [LICENSE](LICENSE).

---

## Development Setup

See [docs/BUILD.md](docs/BUILD.md) for OS-specific system library prerequisites (CMake, ALSA/GTK/AppIndicator on Linux, Android NDK for APK builds).

### Required Checks Before Opening a Pull Request

```bash
# Formatting
cargo fmt --all -- --check

# Lints (warnings are denied in CI)
cargo clippy --workspace --all-targets --locked -- -D warnings

# Workspace unit + E2E loopback tests (184 tests, serialized)
cargo test --workspace --locked -- --test-threads=1

# Verify Android FFI crate check
cargo check -p squad-core --no-default-features --features android-ffi --locked
```

If your PR modifies `site/**`, `README.md`, or `docs/**`, also run:

```bash
python3 scripts/check_claims.py
python3 scripts/check_media.py
```

---

## Coding & Accuracy Guidelines

- **Real-time audio safety (`crates/squad-dsp`):** Zero heap allocations, zero mutex locks, and zero logging inside `cpal` / AAudio callbacks.
- **Documentation & marketing accuracy:** Every constant, limit, TTL, platform capability, or benchmark cited in `README.md` or `site/` must be backed by code or raw data in `bench/` and tracked in [`site/facts.json`](site/facts.json).
- **Conventional Commits:** Prefer atomic commit messages (`feat(scope): ...`, `fix(scope): ...`, `docs(scope): ...`).
- **Security issues:** Do **not** open a public issue or PR for unpatched vulnerabilities — follow [SECURITY.md](SECURITY.md).
