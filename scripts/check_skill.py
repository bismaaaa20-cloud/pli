#!/usr/bin/env python3
"""Fail unless the plugin ships exactly one lean, well-formed skill."""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SKILLS = ROOT / "skills"
MAX_SKILL_BYTES = 3200  # about 800 tokens; loaded whenever the skill triggers
MAX_REFERENCE_BYTES = 4200  # loaded only on demand
FRONTMATTER = re.compile(r"\A---\nname: ([a-z0-9-]+)\ndescription: ([^\n]{20,400})\n---\n")


def main() -> int:
    errors: list[str] = []
    found = sorted(SKILLS.rglob("SKILL.md"))
    if len(found) != 1:
        errors.append(f"expected exactly 1 SKILL.md under skills/, found {len(found)}")
    summary = []
    for path in found:
        rel = path.relative_to(ROOT)
        text = path.read_text(encoding="utf-8")
        match = FRONTMATTER.match(text)
        if not match:
            errors.append(f"{rel}: invalid name/description frontmatter")
        elif match.group(1) != path.parent.name:
            errors.append(f"{rel}: name must equal its folder name")
        size = len(text.encode("utf-8"))
        if size > MAX_SKILL_BYTES:
            errors.append(f"{rel}: {size} bytes exceeds {MAX_SKILL_BYTES}")
        reference = path.parent / "reference.md"
        if not reference.is_file():
            errors.append(f"{rel}: reference.md is missing")
            ref_size = 0
        else:
            ref_size = reference.stat().st_size
            if ref_size > MAX_REFERENCE_BYTES:
                errors.append(f"reference.md: {ref_size} bytes exceeds {MAX_REFERENCE_BYTES}")
        summary.append(f"{path.parent.name}: SKILL.md {size} B, reference.md {ref_size} B")

    manifest = json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))
    names = [path.parent.name for path in found]
    if manifest.get("skills") != names:
        errors.append(f"manifest skills {manifest.get('skills')} do not match {names}")

    for error in errors:
        print(error, file=sys.stderr)
    if not errors:
        print("OK - " + "; ".join(summary))
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
