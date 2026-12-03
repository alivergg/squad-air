#!/usr/bin/env python3
"""Validate marketing claims in site/ and README.md against site/facts.json."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FACTS_PATH = ROOT / "site" / "facts.json"

FORBIDDEN_PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    ("zero FPS tax/loss (EN)", re.compile(r"(?:zero|without the)\s+fps\s+(?:tax|loss)|don'?t cost you fps|more fps than discord", re.I)),
    ("zero FPS tax/loss (RU)", re.compile(r"(?:нулев\w+\s+просадк\w+|без\s+просадок)\s+fps", re.I)),
    ("zero FPS tax/loss (UK)", re.compile(r"(?:нульов\w+\s+просідан\w+|без\s+просідань)\s+fps", re.I)),
    ("zero FPS tax/loss (TR)", re.compile(r"(?:sıfır\s+fps\s+kaybı|fps\s+kaybı\s+olmadan)", re.I)),
    ("zero FPS tax/loss (PT)", re.compile(r"(?:zero\s+perda\s+de\s+fps|sem\s+perder\s+fps)", re.I)),
    ("unverified ~48 MB / <50 MB RAM", re.compile(r"(?:~48\s*(?:–|-)?\s*(?:64\s*)?mb|under\s+50\s*mb\s+ram|around\s+48\s*mb)", re.I)),
    ("contradicted ~3.5-6 MB tray RAM", re.compile(r"~?3\.5(?:\s*(?:–|-)\s*6)?\s*mb", re.I)),
    ("unverified <1.5% CPU", re.compile(r"<\s*1\.5\s*%|under\s+1\.5\s*%\s*cpu", re.I)),
    ("contradicted ~21 MB size", re.compile(r"~21\s*mb", re.I)),
    ("outdated 5-crate workspace", re.compile(r"\b5-crate\b|5\s+крейт|5\s+crates", re.I)),
    ("outdated 97 workspace tests", re.compile(r"\b97\s+workspace\b", re.I)),
    ("contradicted 20s presence TTL", re.compile(r"\b20\s*s\b[^\n]{0,40}presence|presence[^\n]{0,40}\b20\s*s\b", re.I)),
    ("contradicted 120s short-code TTL", re.compile(r"\b120\s*s\b[^\n]{0,40}(?:code|short)|(?:code|short)[^\n]{0,40}\b120\s*s\b", re.I)),
    ("unverified competitor RAM/size", re.compile(r"~?(?:190|680\+|350\+|120)\s*mb", re.I)),
    ("unverified hardware encoding claim (EN)", re.compile(r"hardware\s+(?:backend\s+support|h\.264|h\.265|video\s+encod)", re.I)),
    ("unverified hardware encoding claim (RU/UK)", re.compile(r"аппаратн\w+\s+(?:кодирован|ускорен)|апаратн\w+\s+(?:кодуван|прискорен)", re.I)),
    ("unverified NVENC/AMF/QSV on Windows", re.compile(r"nvenc,\s*amd\s*amf|amd\s*amf.*qsv", re.I)),
    ("unresolved MANUAL placeholder", re.compile(r"<<MANUAL:", re.I)),
]


def load_facts() -> dict:
    with FACTS_PATH.open("r", encoding="utf-8") as fh:
        return json.load(fh)


def check_file(path: Path, errors: list[str]) -> None:
    text = path.read_text(encoding="utf-8")
    rel = path.relative_to(ROOT)
    for lineno, line in enumerate(text.splitlines(), start=1):
        for label, pattern in FORBIDDEN_PATTERNS:
            if pattern.search(line):
                errors.append(f"{rel}:{lineno}: forbidden/contradicted claim [{label}]: {line.strip()[:140]}")


def check_tracked_values(facts: dict, errors: list[str]) -> None:
    index_path = ROOT / "site" / "index.html"
    index_text = index_path.read_text(encoding="utf-8")
    expected_version = str(facts["project"]["version"]["value"])
    m = re.search(r'"softwareVersion"\s*:\s*"([^"]+)"', index_text)
    if not m or m.group(1) != expected_version:
        got = m.group(1) if m else "MISSING"
        errors.append(f"site/index.html: JSON-LD softwareVersion={got!r}, expected {expected_version!r} from facts.json")

    expected_peers = str(facts["protocol"]["max_room_peers"]["value"])
    expected_tests = str(facts["project"]["rust_tests_passed"]["value"])
    expected_tray_ram = str(facts["benchmarks"]["squadair_tray_ram_mb"]["value"])
    expected_discord_ram = str(facts["benchmarks"]["discord_ram_mb"]["value"])

    readme_text = (ROOT / "README.md").read_text(encoding="utf-8")
    for label, needle, haystack, fname in [
        ("max_room_peers", expected_peers, index_text, "site/index.html"),
        ("tray RAM 7.2 MB", expected_tray_ram, index_text, "site/index.html"),
        ("Discord RAM 865 MB", expected_discord_ram, index_text, "site/index.html"),
        ("Rust tests count", expected_tests, index_text, "site/index.html"),
        ("Rust tests count", expected_tests, readme_text, "README.md"),
        ("tray RAM 7.2 MB", expected_tray_ram, readme_text, "README.md"),
    ]:
        if needle not in haystack:
            errors.append(f"{fname}: missing facts.json value for {label} ({needle!r})")

    # Verify TTL consistency in security/privacy/technical pages if TTLs are mentioned
    for page in [ROOT / "site" / "privacy.html", ROOT / "site" / "security.html", ROOT / "site" / "technical.html"]:
        if not page.exists():
            continue
        t = page.read_text(encoding="utf-8")
        if "Presence" in t and str(facts["coordinator"]["presence_ttl_secs"]["value"]) not in t:
            errors.append(f"{page.relative_to(ROOT)}: presence TTL mismatch (expected {facts['coordinator']['presence_ttl_secs']['value']} s)")
        if "6-Digit" in t and str(facts["coordinator"]["short_code_ttl_secs"]["value"]) not in t:
            errors.append(f"{page.relative_to(ROOT)}: short code TTL mismatch (expected {facts['coordinator']['short_code_ttl_secs']['value']} s)")


def main() -> int:
    if not FACTS_PATH.exists():
        print(f"ERROR: missing {FACTS_PATH}", file=sys.stderr)
        return 1

    facts = load_facts()
    errors: list[str] = []

    targets: list[Path] = []
    targets.extend(sorted((ROOT / "site").rglob("*.html")))
    targets.extend(sorted((ROOT / "site" / "assets" / "i18n").glob("*.json")))
    for extra in [ROOT / "README.md", ROOT / "site" / "llms.txt"]:
        if extra.exists():
            targets.append(extra)

    for target in targets:
        check_file(target, errors)

    check_tracked_values(facts, errors)

    if errors:
        print(f"check_claims FAILED with {len(errors)} issue(s):", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"check_claims PASSED ({len(targets)} files checked against site/facts.json)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
