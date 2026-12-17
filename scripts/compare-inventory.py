"""Paired inventory comparison, identical inputs, default limits. Python 3.11+."""
from pathlib import Path
from statistics import median
import json
import runpy
import subprocess
import sys

measure = runpy.run_path(str(Path(__file__).with_name("benchmark-deep.py")))["measure"]


def main(root, old, new):
    corpus = "flutter old debug unity ultra brush brushold rn rn94 logseq metro qt godot dotnet"
    for name in corpus.split():
        path = root / (name + ".apk")
        versions = [[exe, path, "--json"] for exe in (old, new)]
        a, b = [json.loads(subprocess.check_output(cmd)) for cmd in versions]
        if name == "old" and a != b:
            extra = [c for c in b["components"] if c not in a["components"]]
            if not extra or any(c["component"] not in {"Flutter SDK candidate", "Flutter engine revision"} for c in extra):
                raise ValueError(extra)
            print("Confirmed additional engine matches", extra, file=sys.stderr)
            b["components"] = [c for c in b["components"] if c not in extra]
        if a != b:
            raise ValueError((name, [k for k in a if a[k] != b.get(k)]))
        del a, b
        runs = [[], []]
        for order in ((0, 1), (1, 0), (0, 1)):
            for i in order:
                runs[i].append(measure(versions[i]))
        result = {"case": name}
        for key, series in zip(("before", "after"), runs):
            peaks = [p for _, p in series if p is not None]
            result[key] = dict(ms=round(median(t for t, _ in series), 2),
                               peak=round(max(peaks), 2) if peaks else None)
        print(json.dumps(result), flush=True)


if __name__ == "__main__":
    main(*map(Path, sys.argv[1:]))
