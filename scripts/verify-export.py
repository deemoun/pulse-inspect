"""Compare complete serialized reports from the previous and current CLI."""
import hashlib
from pathlib import Path
import subprocess
import sys

root, previous, current = map(Path, sys.argv[1:])
for app, path in (
    ("rn", "assets/index.android.bundle"),
    ("rn94", "assets/index.android.bundle"),
    ("brush", "assets/bin/Data/Managed/Metadata/global-metadata.dat"),
):
    digests = []
    for binary in previous, current:
        report = subprocess.check_output([binary.resolve(), root / (app + ".apk"), "--open", path])
        digests.append(hashlib.sha256(report).hexdigest())
    if digests[0] != digests[1]:
        raise ValueError((app, digests))
    print(app, digests[0])
