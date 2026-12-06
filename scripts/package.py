#!/usr/bin/env python3
"""Build a source ZIP while enforcing the 200 KiB distribution budget."""

from __future__ import annotations

import json
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAX_BYTES = 200 * 1024
INCLUDE_FILES = (
    "Cargo.toml",
    "README.md",
    "CHANGELOG.md",
    "CUSTOM-INSTRUCTIONS.md",
    "MIGRATION-V0.3.md",
    "SECURITY.md",
    "manifest.json",
)
INCLUDE_DIRS = ("core-rust", "skills", "docs")


def files_to_package() -> list[Path]:
    selected = [ROOT / item for item in INCLUDE_FILES]
    for dirname in INCLUDE_DIRS:
        folder = ROOT / dirname
        if folder.exists():
            selected.extend(path for path in folder.rglob("*") if path.is_file())
    return sorted(
        path for path in selected
        if path.is_file()
        and not any(part in {".git", "target", "__pycache__", ".codeboost"} for part in path.parts)
        and path.suffix not in {".pyc", ".pyo"}
    )


def main() -> int:
    manifest_path = ROOT / "manifest.json"
    if not manifest_path.is_file():
        print("manifest.json is missing", file=sys.stderr)
        return 2
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    version = manifest.get("version")
    if not isinstance(version, str) or not version:
        print("manifest.json has no version", file=sys.stderr)
        return 2
    output = ROOT / "dist" / f"CodeBoost-v{version}.zip"
    output.parent.mkdir(parents=True, exist_ok=True)
    files = files_to_package()
    if not files:
        print("No package files were found", file=sys.stderr)
        return 2

    with zipfile.ZipFile(output, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for path in files:
            archive.write(path, path.relative_to(ROOT).as_posix())

    size = output.stat().st_size
    if size > MAX_BYTES:
        output.unlink(missing_ok=True)
        print(f"Package is {size} bytes; maximum is {MAX_BYTES} bytes", file=sys.stderr)
        return 1

    print(f"Created {output.relative_to(ROOT)} ({size} / {MAX_BYTES} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
