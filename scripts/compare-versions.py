"""Compare two release builds and the separate disk-backed page view. Python 3.11+."""
import json
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent


def run(script, corpus, binary):
    return subprocess.check_output(
        [sys.executable, here / script, corpus, Path(binary).resolve()], text=True
    ).splitlines()


def compare(corpus, old, new, old_worker, worker, paged):
    tables = []
    for exe in (old_worker, worker, paged):
        tables.append([json.loads(row) for row in run("benchmark-native.py", corpus, exe)])
    for a, b, c in zip(*tables, strict=True):
        for key in ("sample", "path", "rows", "valid"):
            if a[key] != b[key] or b[key] != c[key]:
                raise ValueError((key, a, b, c))
        yield dict(case=a["sample"] + "/" + a["path"], before=a, after=b, paged=c)
    for a, b in zip(run("benchmark-deep.py", corpus, old),
                    run("benchmark-deep.py", corpus, new), strict=True):
        left, x, _, r, _ = a.rsplit(" ", 4)
        right, y, _, s, _ = b.rsplit(" ", 4)
        if left != right:
            raise ValueError((a, b))
        yield dict(case=left, before=dict(ms=float(x), peak=r), after=dict(ms=float(y), peak=s))


if __name__ == "__main__":
    for case in compare(*sys.argv[1:]):
        print(json.dumps(case), flush=True)
