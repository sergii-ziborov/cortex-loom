#!/usr/bin/env python3
"""Verify the workspace license and crate publication metadata."""

from pathlib import Path
import tomllib

ROOT = Path(__file__).resolve().parents[1]
PUBLISHED = {"cortex-domain", "cortex-context", "cortex-router", "cortex-skills"}

root_license = (ROOT / "LICENSE").read_text(encoding="utf-8")
assert root_license.startswith("MIT License\n")
for folder in ("apps", "crates"):
    for manifest in sorted((ROOT / folder).glob("*/Cargo.toml")):
        package = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]
        name = package["name"]
        assert package["license"] == "MIT", name
        if name in PUBLISHED:
            assert package.get("publish") is True, name
            assert (manifest.parent / "LICENSE").read_text(encoding="utf-8") == root_license, name
        else:
            assert package.get("publish") is False, name
print("license policy ok")
