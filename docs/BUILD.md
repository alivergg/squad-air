# Building SquadAir From Source


## Prerequisites

- **Rust toolchain** (stable 2021 edition, `cargo`, `rustfmt`, `clippy`)
- **CMake** (for building bundled `libopus` via `audiopus_sys`)
- **Linux (`x86_64`) system libraries** (Debian/Ubuntu):
  ```bash
  sudo apt-get update && sudo apt-get install -y \
    cmake pkg-config libasound2-dev libgtk-3-dev libayatana-appindicator3-dev \
    libxkbcommon-dev libwayland-dev libx11-dev libxcb1-dev libxcb-render0-dev \
    libxcb-shape0-dev libxcb-xfixes0-dev
  ```

---

## Build & Test Desktop + Coordinator

```bash
# Run full workspace test suite (184 unit + E2E loopback tests)
cargo test --workspace --locked -- --test-threads=1

# Lint check (matches CI)
cargo clippy --workspace --all-targets --locked -- -D warnings

# Release binaries
cargo build --release --locked -p squad-client -p squad-rendezvous
```

Release binaries are written to `target/release/squad-client` and `target/release/squad-rendezvous`.

> **Build feature flags (`squad-client`):**
> - `--features managed_updates`: disables built-in GitHub updater (used by Snap/Flatpak).
> - `--features ms_store`: disables built-in updater and shows Microsoft Store update notice (used by MSIX).

---

## Build Android APK (`arm64-v8a`, minSdk 26)

Requires Android SDK 34, Android NDK (`26.3.11579264`), Java 17, and `cargo-ndk`:

```bash
./scripts/build_android_apk.sh
```

Output: `dist/SquadAir-android-arm64.apk`. Release signing reads `ANDROID_KEYSTORE_*` environment variables (CI sets `SQUADAIR_REQUIRE_RELEASE_SIGNING=1`).

---

## Packaging Scripts

- macOS `.pkg` + Windows `.exe` cross-build: `./scripts/package_installers.sh`
- Linux `.deb` / `.rpm` / Arch `.pkg.tar.zst` / `.tar.gz`: `./scripts/package_linux.sh <version>`
- Windows MSIX (on Windows): `./scripts/package_msix.ps1`
