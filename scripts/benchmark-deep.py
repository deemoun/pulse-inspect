"""Validate deep CLI output and measure wall time / process peak RSS. Python 3.11+."""
import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time
import zipfile
from collections import Counter

HASHES = {
    "flutter": "9e392521bab55d38a893b506da66700a5712b874fea63182932ed0b8aa8ccf2d",
    "old": "2c7f5fd4872da25115bb8e5e62f92de94dda47b0f249ff387ac667b13871dc3e",
    "unity": "0be85c668bb1c61fcdc083fcc55e8397aba9f97e23c708807473e7cf0d065898",
    "ultra": "f667ea768286d2a1dded178b67358eebf3c5178dea4adbd838ae397392c3ea7b",
    "rn": "f5cf596d7ffc62b61c7c98d2f2149e3624f4fd283b09e9acb0cca210745ced79",
    "metro": "0d6849e631908aea1749300a99326943219373fd828623d639a73b65dbcf735d",
    "debug": "6152e9295046471ad81a5fede0ee07807ebde1725fc550e8e1064897b57c08f3",
    "logseq": "804d8e9cd8df8b0f08fbf6f2838c8ae0b9ba37849e51276191fa313b43c25094",
    "brush": "489814d48d457875e07924b98729ed3f82781a87e728473a2072762435fbd570",
}
F = "assets/flutter_assets/"
U = "assets/bin/Data/"
CASES = [
    ("old", F+"AssetManifest.json", {"asset": 23}),
    ("flutter", F+"AssetManifest.bin", {"asset": 23}),
    ("flutter", F+"FontManifest.json", {"font": 4}),
    ("flutter", F+"NOTICES.Z", {"license": 1702}),
    ("flutter", "lib/arm64-v8a/libapp.so", {"dart_snapshot": 2}),
    ("debug", F+"kernel_blob.bin", {"kernel_library": 798}),
    ("unity", U+"data.unity3d", {"scene": 1, "member": 8}),
    ("unity", U+"data.unity3d!/level0", {"GameObject": 75}),
    ("unity", U+"Managed/Assembly-CSharp.dll", {"class": 640, "method": 3611}),
    ("unity", U+"data.unity3d!/resources.assets", {"Texture2D": 29, "Material": 4, "TextAsset": 12}),
    ("ultra", U+"sharedassets14.assets", {"AudioClip": 4}),
    ("ultra", U+"level0", {"GameObject": 84}),
    ("ultra", U+"sharedassets1.assets", {"TextAsset": 6}),
    ("brush", U+"Managed/Metadata/global-metadata.dat", {"class": 23646, "method": 161963, "assembly": 154}),
    ("metro", "assets/index.android.bundle", {"metro": 1804, "javascript": 1}),
    ("rn", "assets/index.android.bundle", {"function": 72150, "string": 119712}),
    ("logseq", "assets/public/js/code-editor.js.map", {"source": 293}),
]


def measure(cmd):
    start = time.perf_counter()
    with subprocess.Popen(cmd, stdout=subprocess.DEVNULL) as proc:
        if hasattr(os, "wait4"):
            _, status, usage = os.wait4(proc.pid, 0)
            proc.returncode = os.waitstatus_to_exitcode(status)
            rss = usage.ru_maxrss / (1048576 if sys.platform == "darwin" else 1024)
        else:
            proc.wait()
            rss = None
        if proc.returncode:
            raise RuntimeError(cmd)
    return (time.perf_counter()-start)*1000, rss


def run(folder, binary, repeat):
    if not __debug__ or repeat < 1:
        raise ValueError("Run without -O and specify a positive sample count")
    for name, sha in HASHES.items():
        with (folder / (name+".apk")).open("rb") as apk:
            assert hashlib.file_digest(apk, "sha256").hexdigest() == sha, name
    for name, path, counts in CASES:
        cmd = [binary, folder / (name+".apk"), "--open", path]
        result = json.loads(subprocess.check_output(cmd))
        got = Counter(r["kind"] for r in result["items"])
        assert counts.items() <= got.items(), (name, path, got)
        if name == "rn":
            ins = json.loads(subprocess.check_output(cmd+["--function", "0"]))
            assert ins["items"][0]["name"] == "DeclareGlobalVar"
        if name == "brush":
            rows = result["items"]
            owners = {i["fields"]["index"] for i in rows if i["kind"] == "class"}
            assert sum(i["fields"]["types"] for i in rows if i["kind"] == "assembly") == len(owners)
            assert all(i["fields"]["class"] in owners for i in rows if i["kind"] == "method")
        del result
        samples = [measure(cmd) for _ in range(repeat)]
        ms = statistics.median(t for t, _ in samples)
        peak = max((rss for _, rss in samples if rss is not None), default=None)
        print(name, path, round(ms, 1), "ms", round(peak, 1) if peak else "n/a", "MiB", flush=True)
    with tempfile.TemporaryDirectory() as td:
        icon = F+"assets/img/logo-128.png"
        target = Path(td)/"preview.png"
        apk = folder/"flutter.apk"
        cmd = [binary, apk, "--open", icon]
        subprocess.run(cmd+["--thumbnail", target], check=True)
        assert target.read_bytes().startswith(b"\x89PNG")
        dest = Path(td)/"raw.png"
        subprocess.run(cmd+["--export", dest], check=True)
        with zipfile.ZipFile(apk) as z:
            assert z.read(icon) == dest.read_bytes()


if __name__ == "__main__":
    run(Path(sys.argv[1]), Path(sys.argv[2]).resolve(), int(sys.argv[3]) if len(sys.argv)>3 else 3)
