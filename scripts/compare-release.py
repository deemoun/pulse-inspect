"""Compare two all-feature release builds. Pass corpus, 0.8 bin dir and 0.9 bin dir."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import statistics

scripts = Path(__file__).resolve().parent


def lines(script, *args, backing=None):
    env = os.environ.copy()
    env.pop("PULSE_BACKING", None)
    if backing:
        env["PULSE_BACKING"] = str(backing)
    return subprocess.check_output([sys.executable, scripts / script, *args],
                                   env=env, text=True).splitlines()


def compare(root, old, new):
    before, after = (d / "pulse-inspect" for d in (old, new))
    inv = [json.loads(s) for s in lines("compare-inventory.py", root, before, after)]
    deep = []
    for a, b in zip(*(lines("benchmark-deep.py", root, exe)
                      for exe in (before, after)), strict=True):
        name, t0, _, m0, _ = a.rsplit(" ", 4)
        name2, t1, _, m1, _ = b.rsplit(" ", 4)
        if name != name2:
            raise ValueError((name, name2))
        deep.append(dict(case=name, before=dict(ms=float(t0), peak=float(m0)),
                         after=dict(ms=float(t1), peak=float(m1))))
    def native(folder, strategy=None):
        return [json.loads(s) for s in lines("benchmark-native.py", root,
                folder / "bench_paged", backing=strategy)]
    with tempfile.TemporaryDirectory() as tmp:
        native_runs = [native(old), native(new), native(new, tmp),
                       native(new, "persist=" + tmp)]
    elf = []
    for series in zip(*native_runs, strict=True):
        for key in ("sample", "path", "rows", "valid"):
            if len({row[key] for row in series}) != 1:
                raise ValueError((key, series))
        elf.append(dict(zip(("before","after","expanded","indexed"), series)))
    return dict(inventory=inv, documents=deep, native=elf)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("root","old","new"):
        parser.add_argument(key, type=Path)
    parser.add_argument("--max-median-regression", type=float,
                        help="Relative threshold per workload, e.g. 0.15")
    args = parser.parse_args()
    result = compare(args.root.resolve(), args.old.resolve(), args.new.resolve())
    json.dump(result, sys.stdout, indent=2)
    if args.max_median_regression is not None:
        for name, entries in result.items():
            for key in (("load_ms", "peak") if name == "native" else ("ms", "peak")):
                ratios = [r["after"][key]/r["before"][key] for r in entries if r["before"][key]]
                if ratios and statistics.median(ratios) > 1 + args.max_median_regression:
                    raise SystemExit(f"{name} {key} regression")
