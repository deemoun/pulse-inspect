"""Refresh the local Flutter tag-to-engine index from official stable releases."""
import concurrent.futures
import json
import pathlib
import re
import subprocess
import sys

def fetch(url):
    return subprocess.check_output(["curl", "-fsSL", "--max-time", "20", "--retry", "1", url])

def engine(tag):
    url = f"https://raw.githubusercontent.com/flutter/flutter/{tag}/bin/internal/engine.version"
    value = fetch(url).decode("ascii").strip()
    if not re.fullmatch("[0-9a-f]{40}", value):
        raise ValueError(tag)
    return f"{value} {tag}\n"

if __name__ == "__main__":
    data = pathlib.Path(sys.argv[1]).read_bytes() if len(sys.argv)>1 else fetch(
        "https://storage.googleapis.com/flutter_infra_release/releases/releases_macos.json")
    versions = {r["version"] for r in json.loads(data)["releases"] if r["channel"]=="stable"}
    def parts(v):
        return tuple(map(int, v.split(".")))
    tags = sorted((v for v in versions if re.fullmatch(r"3\.\d+\.\d+", v)
                   and parts(v) >= (3, 32, 0)),key=parts)
    if not tags:
        raise ValueError("No stable Flutter releases")
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        lines = list(pool.map(engine, tags))
    path = pathlib.Path(__file__).resolve().parents[1] / "src/flutter-engines.txt"
    path.write_text("".join(lines),encoding="ascii")
    print(len(tags), "Flutter releases indexed")
