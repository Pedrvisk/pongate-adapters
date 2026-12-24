"""Build a catalog v1 fragment from the exact files staged for GitHub Releases."""

import hashlib
import json
from pathlib import Path
import re
import sys
import tomllib


def asset(path, limit):
    size = path.stat().st_size
    if not 0 < size <= limit:
        raise ValueError(f"Invalid asset size: {path} ({size} bytes)")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return {"file": path.name, "size": size, "sha256": digest}


def catalog(directory, repository, tag):
    component = r"[A-Za-z0-9_-](?:[A-Za-z0-9_.-]{0,126}[A-Za-z0-9_-])?"
    if not re.fullmatch(rf"{component}/{component}", repository):
        raise ValueError("Expected a GitHub OWNER/REPO")
    if not re.fullmatch(r"mysql-native-v[0-9]+\.[0-9]+\.[0-9]+", tag) or len(tag) > 128:
        raise ValueError("Expected mysql-native-vMAJOR.MINOR.PATCH")

    targets = {}
    for package in sorted(directory.glob("mysql-native-*")):
        target = package.name.removeprefix("mysql-native-")
        suffix = ".exe" if "-windows-" in target else ""
        if not re.fullmatch(component, target) or len(target) > 107:
            raise ValueError(f"Invalid release target: {target}")
        manifest = package / f"pongate-adapter-{target}.toml"
        executable = package / f"pongate-mysql-{target}{suffix}"
        if set(package.iterdir()) != {manifest, executable}:
            raise ValueError(f"Expected exactly one manifest and one executable in {package}")
        manifest_asset = asset(manifest, 64 * 1024)
        with manifest.open("rb") as stream:
            adapter = tomllib.load(stream)["adapter"]
        if (adapter.get("name"), adapter.get("native"), adapter.get("version")) != (
            "mysql", f"pongate-mysql{suffix}", tag.removeprefix("mysql-native-v")
        ) or "wasm" in adapter:
            raise ValueError(f"Manifest does not match the release: {manifest}")
        targets[target] = {"manifest": manifest_asset, "executable": asset(executable, 64 * 1024 * 1024)}

    if not targets:
        raise ValueError("No native assets staged for release")

    return {"version": 1, "entries": [
        {"name": "mysql", "repository": repository, "release": tag, "targets": targets}
    ]}


if __name__ == "__main__":
    print(json.dumps(catalog(Path(sys.argv[1]), sys.argv[2], sys.argv[3]), indent=2))
