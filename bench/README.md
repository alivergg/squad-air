# SquadAir Raw Benchmark Captures (`bench/`)

Raw [CapFrameX](https://www.capframex.com/) capture JSON files from our Windows 11 CS2 voice-call test comparing no voice app (`none`), **Discord 1.0.9270** (`discord`), and **SquadAir 1.10** (`squadair`).

## Test Machine & Conditions

- **CPU:** AMD Ryzen 7 7700 (boot-limited to **4 threads** during test)
- **RAM:** 8 GB DDR5 usable during test (physical kit reported by CapFrameX metadata: `32GB (2x16GB) 5200MT/s`, limited via Windows boot config)
- **GPU:** AMD Radeon R9 290X
- **OS:** Windows 11 Pro 25H2 (Build 26200)
- **Game:** Counter-Strike 2, `1280×960`, all low settings
- **Call condition:** Active 2-person voice call, **no screen share**
- **Run order:** `discord` → `squadair` → `none` (baseline) → `discord` → `squadair`

## Files

| File | `Info.Comment` | Frames | Avg FPS | 1% Low Avg (CapFrameX GUI) | P1 FPS |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `CapFrameX-cs2.exe-2026-12-01T053921.json` | `discord` | 27,638 | 249.1 | 135.0 | 144.9 |
| `CapFrameX-cs2.exe-2026-12-01T054412.json` | `squadair` | 27,839 | 250.7 | 134.8 | 143.0 |
| `CapFrameX-cs2.exe-2026-12-01T055808.json` | `none` | 31,479 | 269.3 | 142.6 | 150.4 |
| `CapFrameX-cs2.exe-2026-12-01T060248.json` | `discord` | 27,502 | 247.6 | 128.7 | 138.4 |
| `CapFrameX-cs2.exe-2026-12-01T060843.json` | `squadair` | 27,893 | 250.6 | 131.1 | 138.7 |

## Summary

- **Baseline (`n=1`):** Avg `269.3`, 1% low avg `142.6`, P1 `150.4`
- **SquadAir 1.10 (`n=2`):** Mean avg `250.7` (`-6.9%` vs baseline), mean 1% low avg `133.0` (`-6.8%`)
- **Discord 1.0.9270 (`n=2`):** Mean avg `248.4` (`-7.8%` vs baseline), mean 1% low avg `131.9` (`-7.5%`)
- **Conclusion:** FPS with SquadAir and Discord differs by `<1%` on this setup; both are ~7% below baseline. Do not extrapolate Min FPS, Max FPS, or 0.1% lows from `n=1–2` runs.

See [docs/BENCHMARKS.md](../docs/BENCHMARKS.md) for the Task Manager RAM/CPU snapshot and full methodology.
