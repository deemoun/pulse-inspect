"""Check each distinct public feature closure once. Uses only local dependencies."""
from itertools import product
import subprocess
import tomllib
from pathlib import Path
features = tomllib.loads(Path("Cargo.toml").read_text())["features"]
def closure(names):
    result = set(names)
    while True:
        before = len(result)
        result.update(dep for name in list(result) for dep in features[name] if dep in features)
        if len(result) == before:
            return tuple(sorted(result))
combos = {closure(k for k, use in zip(features, mask) if use)
          for mask in product([False, True], repeat=len(features))}
for i, combo in enumerate(sorted(combos), 1):
    print(i, len(combos), combo, flush=True)
    cmd = ["cargo","check","--locked","--offline","--quiet","--no-default-features"]
    if combo:
        cmd += ["--features", ",".join(combo)]
    subprocess.run(cmd, check=True)
