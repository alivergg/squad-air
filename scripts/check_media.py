#!/usr/bin/env python3
"""Inventory site/assets/media/ clips and enforce size budgets."""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MEDIA_DIR = ROOT / "site" / "assets" / "media"
DOCS_MEDIA_DIR = ROOT / "docs" / "media"

EXPECTED_CLIPS: list[tuple[str, float]] = [
    ("hero-loop", 1.2),
    ("join-code", 4.0),
    ("stream-60fps", 4.0),
    ("lan-room", 4.0),
    ("fps-compare", 4.0),
    ("overlay", 4.0),
    ("install", 4.0),
    ("android", 4.0),
]


def fmt_mb(size_bytes: int) -> str:
    return f"{size_bytes / (1024 * 1024):.2f} MB"


def main() -> int:
    over_budget: list[str] = []
    present_count = 0

    print(f"Media inventory ({MEDIA_DIR.relative_to(ROOT)}):")
    for base, budget_mb in EXPECTED_CLIPS:
        mp4 = MEDIA_DIR / f"{base}.mp4"
        webm = MEDIA_DIR / f"{base}.webm"
        jpg = MEDIA_DIR / f"{base}.jpg"
        parts = []
        any_present = False
        for ext, path in [("mp4", mp4), ("webm", webm), ("jpg", jpg)]:
            if path.exists():
                any_present = True
                size = path.stat().st_size
                mb = size / (1024 * 1024)
                flag = ""
                if ext in ("mp4", "webm") and mb > budget_mb:
                    flag = f" [OVER {budget_mb} MB]"
                    over_budget.append(f"{path.relative_to(ROOT)} ({mb:.2f} MB > {budget_mb} MB)")
                parts.append(f"{ext}={fmt_mb(size)}{flag}")
            else:
                parts.append(f"{ext}=missing")
        if any_present:
            present_count += 1
        status = "READY" if (mp4.exists() and webm.exists() and jpg.exists()) else ("PARTIAL" if any_present else "POSTER-FALLBACK")
        print(f"  {base:14s} [{status:15s}] (budget <= {budget_mb:.1f} MB) | " + ", ".join(parts))

    hero_gif = DOCS_MEDIA_DIR / "hero.gif"
    if hero_gif.exists():
        print(f"  docs/media/hero.gif: {fmt_mb(hero_gif.stat().st_size)}")
    else:
        print("  docs/media/hero.gif: missing")

    print(f"\nSummary: {present_count}/{len(EXPECTED_CLIPS)} clip slots populated.")
    if over_budget:
        print("Budget violations:", file=sys.stderr)
        for item in over_budget:
            print(f"  - {item}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
