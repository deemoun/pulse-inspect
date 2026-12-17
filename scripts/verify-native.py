"""Offline checks of CLI results against local APK bytes and known sample metadata."""
from pathlib import Path
import hashlib
import json
import struct
import subprocess
import sys
import tempfile
import zipfile

root, cli = Path(sys.argv[1]), Path(sys.argv[2]).resolve()


def read(sample, *options):
    cmd = [cli, root / (sample + ".apk"), *map(str, options)]
    return json.loads(subprocess.check_output(cmd) or b'null')


for sample, digest in [
    ("rn94", "eea1d811506a57d4afd47de88fd38875377d1e68eefc62e67e1d6e55b4f13f0a"),
    ("brushold", "0b401581525d5c54917d6a04efccb72c31bc8097864b13b5263d2c9ab98447ea"),
]:
    with (root / (sample + ".apk")).open("rb") as file:
        assert hashlib.file_digest(file, "sha256").hexdigest() == digest

for sample, path, role in [
    ("flutter", "arm64-v8a/libapp.so", "Flutter AOT"),
    ("flutter", "arm64-v8a/libflutter.so", "Flutter engine"),
    ("unity", "armeabi-v7a/libunity.so", "Unity player"),
    ("brush", "arm64-v8a/libil2cpp.so", "Unity IL2CPP"),
    ("godot", "armeabi-v7a/libc++_shared.so", None),
]:
    member = "lib/" + path
    args = ["--elf", member, "--large-native"]
    info = read(sample, *args)
    framework = info["framework"]
    if role:
        assert framework["role"] == role and framework["related"]
    if role == "Flutter AOT":
        assert framework["snapshots"]
    if role == "Flutter engine":
        assert framework["versions"]
    if not role:
        assert info["dwarf"]["Ok"] and info["imports"] and info["exports"]
        assert read(sample, *args, "--symbol-query", "std::", "--count", 1)[0]["display"]
    text = next(s for s in info["sections"] if s["name"] == ".text")
    mode = ["--isa", "thumb"] if sample == "unity" else []
    page = read(sample, *args, *mode, "--va", text["address"])
    assert page == read(sample, *args, *mode, "--offset", text["offset"])
    raw = b"".join(bytes(r["bytes"]) for r in page["rows"])
    with zipfile.ZipFile(root / (sample + ".apk")) as z:
        with z.open(member) as f:
            f.seek(text["offset"])
            assert raw == f.read(len(raw))
    assert raw == bytes(read(sample, *args, "--hex", text["offset"], "--count", len(raw)))
    print(path, "OK")

with tempfile.TemporaryDirectory() as tmp:
    for sample, asset, num, size in [
        ("unity", "data.unity3d!/resources.assets", 5, 32),
        ("ultra", "sharedassets11.assets", 3, 64),
        ("ultra", "sharedassets14.assets", 2, None),
    ]:
        out = Path(tmp) / str(num)
        read(sample, "--open", "assets/bin/Data/" + asset,
             "--texture" if size else "--audio", num, "--preview", out)
        data = out.read_bytes()
        if size:
            assert data.startswith(b"\x89PNG") and struct.unpack(">II", data[16:24]) == (size, size)
        else:
            assert data.startswith(b"OggS") and b"vorbis" in data

p = read("logseq", "--open", "assets/public/js/code-editor.js.map", "--position", "1:50")
assert p["source"].endswith("codemirror.js") and (p["line"], p["column"]) == (10, 10)
hbc = read("rn94", "--open", "assets/index.android.bundle", "--function", 0)
assert hbc["items"][0]["name"] == "DeclareGlobalVar"
doc = read("brushold", "--open", "assets/bin/Data/Managed/Metadata/global-metadata.dat")
assert doc["items"][0]["fields"]["version"] == 29
assert any(i["kind"] == "method" for i in doc["items"])
print("PNG, Ogg Vorbis, source map, HBC 90, IL2CPP 29 OK")
