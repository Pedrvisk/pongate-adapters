"""Build a catalog v1 fragment from the exact files staged for GitHub Releases.

Usage: python scripts/native-release-catalog.py DIST OWNER/REPO NAME NAME-native-vMAJOR.MINOR.PATCH
"""

import hashlib
import json
from pathlib import Path
import re
import sys
import tomllib


def asset(path, limit):
    size = path.stat().st_size
    if not 0 < size <= limit:
        raise ValueError(f"Invalid asset size: {path}")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return {"file": path.name, "size": size, "sha256": digest}


def catalog(directory, repository, name, tag):
    component = r"[A-Za-z0-9_-](?:[A-Za-z0-9_.-]{0,126}[A-Za-z0-9_-])?"
    if not re.fullmatch(f"{component}/{component}", repository):
        raise ValueError("Expected OWNER/REPO")
    if name not in {"mysql", "datacom", "ssh", "telnet", "snmp", "netconf", "http"}:
        raise ValueError("Unsupported native adapter")
    prefix = f"{name}-native-"
    if len(tag) > 128 or not re.fullmatch(rf"{prefix}v[0-9]+\.[0-9]+\.[0-9]+", tag):
        raise ValueError(f"Expected {prefix}vMAJOR.MINOR.PATCH")

    targets = {}
    for package in sorted(directory.glob(f"{prefix}*")):
        target = package.name.removeprefix(prefix)
        suffix = ".exe" if "-windows-" in target else ""
        if not re.fullmatch(component, target) or len(target) > 107:
            raise ValueError(f"Invalid target: {target}")
        manifest = package / f"pongate-adapter-{target}.toml"
        executable = package / f"pongate-{name}-{target}{suffix}"
        manifest_asset = asset(manifest, 64 * 1024)
        with manifest.open("rb") as stream:
            document = tomllib.load(stream)
        adapter = document["adapter"]
        if (adapter.get("name"), adapter.get("native"), adapter.get("version")) != (
            name, f"pongate-{name}{suffix}", tag.removeprefix(f"{prefix}v")
        ) or "wasm" in adapter:
            raise ValueError(f"Manifest does not match the release: {manifest}")
        names = document.get("provides", {}).get("drivers", [])
        if names != (["datacom_dmos"] if name == "datacom" else []):
            raise ValueError(f"Unexpected driver declarations: {manifest}")
        drivers = {driver: package / f"{driver}-{target}.toml" for driver in names}
        if set(package.iterdir()) != {manifest, executable, *drivers.values()}:
            raise ValueError(f"Unexpected contents in {package}")
        files = {"manifest": manifest_asset, "executable": asset(executable, 64 * 1024 * 1024)}
        if drivers:
            files["drivers"] = {driver: asset(path, 64 * 1024) for driver, path in drivers.items()}
        targets[target] = files
    if not targets:
        raise ValueError("No native assets staged for release")

    return {"version": 1, "entries": [
        {"name": name, "repository": repository, "release": tag, "targets": targets}
    ]}


if __name__ == "__main__":
    print(json.dumps(catalog(Path(sys.argv[1]), *sys.argv[2:]), indent=2))
