"""Offline compatibility check against the 0.7.0 corpus. No APK payloads stored."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys

root, binary = map(Path, sys.argv[1:])
golden = Path(__file__).resolve().parents[1] / "tests/golden/inventory.json"
for name, expected in json.loads(golden.read_text()).items():
    raw = subprocess.check_output([binary.resolve(), root / (name + ".apk"), "--json"])
    canonical = json.dumps(json.loads(raw), sort_keys=True, separators=(",", ":")).encode()
    if hashlib.sha256(canonical).hexdigest() != expected:
        raise ValueError(f"Inventory changed for {name}")
    print(name, "OK")
