<!-- Replace with a release highlight GIF or keep docs/media/hero.gif -->
![SquadAir Release Preview](https://raw.githubusercontent.com/alivergg/squad-air/main/docs/media/hero.gif)

## Highlights

- **Highlight 1:** Concise summary of the primary user-facing change (traced to commits).
- **Highlight 2:** Secondary improvement or platform fix.
- **Highlight 3:** Security, audio/video, or stability fix.

## Verification & Checksums

Verify every downloaded artifact against the attached `SHA256SUMS.txt`:

```bash
# macOS / Linux
shasum -a 256 -c SHA256SUMS.txt --ignore-missing

# Windows (PowerShell)
Get-FileHash .\SquadAir-Setup-windows-x86_64.exe -Algorithm SHA256
```

## Install Channels

- **Windows (Free):** `SquadAir-Setup-windows-x86_64.exe` (unsigned; click *More info → Run anyway*) or `scoop update squadair`
- **Windows (Signed MSIX):** [Microsoft Store ($1.99)](https://apps.microsoft.com/detail/9PH8NXTQMC73)
- **macOS (Apple Silicon `arm64`):** `brew upgrade --cask squadair` or `SquadAir-Installer-macos-arm64.pkg`
- **Linux (`x86_64`):** `sudo snap refresh squad-air` or `.deb` / `.rpm` / `.pkg.tar.zst` / `.tar.gz`
- **Android (`arm64-v8a`, 8.0+):** `SquadAir-android-arm64.apk` (release-keystore signed)
