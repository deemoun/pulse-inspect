"""Exercise 0.6 CLI views without installing APKs."""
from pathlib import Path
import json
import subprocess
import sys

root, binary = Path(sys.argv[1]), Path(sys.argv[2]).resolve()


def read(name, *args):
    return json.loads(subprocess.check_output([binary, root / (name + ".apk"), *map(str, args)]))


def member(name, path, *args):
    return read(name, "--open", path, *args)


flutter = read("flutter", "--tree")["flutter"]
assert "yaru" in flutter["packages"]
for apk, path in [
    ("flutter", flutter["assets"]["ttf"][0]),
    ("qt", "assets/gdal/GDALLogoColor.svg"),
]:
    data = member(apk, path, "--resource")
    assert bytes(data["content"][:4]) == b"\x89PNG"
    print(apk, path, "preview OK")

u = "assets/bin/Data/"
scene = member("unity", u+"data.unity3d!/level0", "--scene")
assert any(o["parent"] is not None for o in scene.values())
assert all(str(o["parent"]) in scene for o in scene.values() if o["parent"] is not None)
model = member("unity", u+"unity default resources", "--mesh", 10200)
assert len(model["indices"]) == 2280 and len(model["positions"]) == 439
assert max(model["indices"]) < 439
material = member("unity", u+"unity default resources", "--material", 10100)
assert material["textures"]["_MainTex"] == [0, 10103]
assets = member("unity", u+"unity default resources")["items"]
assert any(o["kind"] == "Texture2D" and o["fields"]["id"] == 10103 for o in assets)
print(len(scene), "scene objects, mesh and texture reference OK")
for app in ["rn", "rn94"]:
    items = member(app, "assets/index.android.bundle", "--function", 1, "--readable")["items"]
    readable = sum("readable" in i["fields"] for i in items)
    print(app, readable, "of", len(items), "readable")
    assert readable > 0

lib = "lib/arm64-v8a/libqfield_arm64-v8a.so"
args = ["--elf", lib, "--large-native"]
text = next(s for s in read("qt", *args, "--paged") if s["name"] == ".text")
assert read("qt", *args, "--paged", "--offset", text["offset"]) == read("qt", *args, "--offset", text["offset"])
assert read("qt", *args, "--paged", "--symbol-query", "_Z", "--count", 2)
delta = read("godot", "--abi-diff", "libc++_shared.so", "arm64-v8a", "x86")
assert delta["byte_delta"] and not delta["partial"]
print("paged and ABI views OK")
