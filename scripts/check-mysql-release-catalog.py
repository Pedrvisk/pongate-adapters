"""Run with Python 3.11+: python scripts/check-mysql-release-catalog.py."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import tomllib


repo = Path(__file__).resolve().parents[1]
assets = b"fixture executable"
repository = "Pedrvisk/pongate-adapters"
native = repo / "adapters/mysql-native"
tag = "mysql-native-v" + tomllib.loads((native / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
with TemporaryDirectory() as directory:
    dist = Path(directory)
    command = [sys.executable, str(repo / "scripts/mysql-release-catalog.py"), directory, repository]
    targets = {}
    for target, platform, suffix in [
        ("x86_64-unknown-linux-gnu", "", ""),
        ("x86_64-pc-windows-msvc", ".windows", ".exe"),
        ("aarch64-apple-darwin", "", ""),
    ]:
        package = dist / f"mysql-native-{target}"
        package.mkdir()
        manifest = package / f"pongate-adapter-{target}.toml"
        manifest.write_bytes((native / f"pongate-adapter{platform}.toml").read_bytes())
        executable = package / f"pongate-mysql-{target}{suffix}"
        executable.write_bytes(assets)
        targets[target] = {}
        for kind, path in [("manifest", manifest), ("executable", executable)]:
            data = path.read_bytes()
            targets[target][kind] = {"file": path.name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}

    assert json.loads(subprocess.check_output([*command, tag])) == {
        "version": 1,
        "entries": [{"name": "mysql", "repository": repository, "release": tag, "targets": targets}],
    }
    invalid = subprocess.run([*command, "mysql-native-v0.0.0"], capture_output=True, check=False)
    assert invalid.returncode != 0 and b"Manifest does not match" in invalid.stderr

print("Native MySQL release catalog check passed")
