"""Run with Python 3.11+: python scripts/check-native-release-catalog.py."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib


repo = Path(__file__).resolve().parents[1]
repository = "Pedrvisk/pongate-adapters"
platforms = (
    ("x86_64-unknown-linux-gnu", "", ""),
    ("x86_64-pc-windows-msvc", ".windows", ".exe"),
    ("aarch64-apple-darwin", "", ""),
)


def metadata(path):
    data = path.read_bytes()
    return {"file": path.name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


for name in ("mysql", "datacom", "ssh", "telnet", "snmp", "netconf", "http"):
    native = repo / "adapters" / name
    version = tomllib.loads((native / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    tag = f"{name}-native-v{version}"
    with tempfile.TemporaryDirectory() as temp:
        command = [sys.executable, str(repo / "scripts/native-release-catalog.py"), temp, repository, name]
        targets = {}
        for target, platform, suffix in platforms:
            package = Path(temp) / f"{name}-native-{target}"
            package.mkdir()
            manifest = package / f"pongate-adapter-{target}.toml"
            manifest.write_bytes((native / f"pongate-adapter{platform}.toml").read_bytes())
            executable = package / f"pongate-{name}-{target}{suffix}"
            executable.write_bytes(f"test executable for {name} on {target}".encode())
            files = {"manifest": metadata(manifest), "executable": metadata(executable)}
            if name == "datacom":
                driver = package / f"datacom_dmos-{target}.toml"
                driver.write_bytes((native / "drivers/datacom_dmos.toml").read_bytes())
                files["drivers"] = {"datacom_dmos": metadata(driver)}
            targets[target] = files
        assert json.loads(subprocess.check_output([*command, tag])) == {
            "version": 1,
            "entries": [{"name": name, "repository": repository, "release": tag, "targets": targets}],
        }
        invalid = subprocess.run([*command, f"{name}-native-v999.999.999"], capture_output=True, check=False)
        assert invalid.returncode != 0 and b"Manifest does not match" in invalid.stderr
        if name == "datacom":
            driver.unlink()
            invalid = subprocess.run([*command, tag], capture_output=True, check=False)
            assert invalid.returncode != 0 and b"Unexpected contents" in invalid.stderr

print("Native release catalog checks passed")
