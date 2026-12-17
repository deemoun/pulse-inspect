"""Compare four local release APKs with pyelftools. No downloads or execution of APK code."""
import hashlib
import io
import json
from pathlib import Path
import subprocess
import sys
import zipfile
from elftools.elf.elffile import ELFFile

SAMPLES = {
    "flutter.apk": ("9e392521bab55d38a893b506da66700a5712b874fea63182932ed0b8aa8ccf2d",
                    "org.localsend.localsend_app", "flutter", 5, {"Flutter SDK candidate": "3.41.9", "Dart SDK": "3.11.5"}),
    "unity.apk": ("0be85c668bb1c61fcdc083fcc55e8397aba9f97e23c708807473e7cf0d065898",
                  "com.MengyuGame.Ballance", "unity", 6, {"Unity": "2021.3.33f1c1"}),
    "ultra.apk": ("f667ea768286d2a1dded178b67358eebf3c5178dea4adbd838ae397392c3ea7b",
                  "com.ultrastar.UltraStarPlay", "unity", 5, {"Unity": "2022.2.4f1"}),
    "rn.apk": ("f5cf596d7ffc62b61c7c98d2f2149e3624f4fd283b09e9acb0cca210745ced79",
               "net.cozic.joplin", "react_native", 108, {"React Native": "0.81.6", "Hermes bytecode": "96"}),
}

def verify(archive, item):
    path = item["path"]
    meta = item["inspection"]
    data = archive.read(path)
    elf = ELFFile(io.BytesIO(data))
    assert meta["status"] == "parsed" and meta["abi_matches"] is True, path
    assert meta["bits"] == elf.elfclass and meta["little_endian"] == elf.little_endian, path
    assert meta["machine"] == int.from_bytes(data[18:20], "little"), path
    assert item["unpacked"] == len(data) and item["packed"] == archive.getinfo(path).compress_size
    load = list(elf.iter_segments("PT_LOAD"))
    assert meta["min_load_alignment"] == min(p["p_align"] for p in load), path
    tags = [t for segment in elf.iter_segments("PT_DYNAMIC") for t in segment.iter_tags()]
    assert meta["soname"] == next((t.soname for t in tags if t.entry.d_tag == "DT_SONAME"), None), path
    assert meta["needed"] == sorted({t.needed for t in tags if t.entry.d_tag == "DT_NEEDED"}), path
    notes = [n for segment in elf.iter_segments("PT_NOTE") for n in segment.iter_notes()]
    assert meta["build_id"] == next((n.n_desc for n in notes if n.n_type == "NT_GNU_BUILD_ID"), None), path

def main(folder, binary):
    if not __debug__:
        raise RuntimeError("Run without -O so all checks are enabled")
    for name, (digest, package, technology, count, versions) in SAMPLES.items():
        apk = folder / name
        with apk.open("rb") as stream:
            assert hashlib.file_digest(stream, "sha256").hexdigest() == digest, name
        report = json.loads(subprocess.check_output([binary, apk, "--json"]))
        assert report["manifest"]["package"] == package
        assert any(d["technology"] == technology and d["confidence"] == "likely" for d in report["detections"])
        assert versions.items() <= {(v["component"], v["version"]) for v in report["components"]}
        with zipfile.ZipFile(apk) as z:
            names = sorted(p for p in z.namelist() if p.startswith("lib/") and p.endswith(".so"))
            assert len(names) == count and names == [i["path"] for i in report["native"]]
            for item in report["native"]:
                verify(z, item)
        print(package, count, "ELF entries verified", versions)
    rn = folder / "rn.apk"
    hits = json.loads(subprocess.check_output([binary, rn, "--json", "--native",
                      "--abi", "arm64-v8a", "--needs", "libjsi.so"]))
    assert any(h["name"] == "libreactnative.so" for h in hits)
    assert all(h["abi"] == "arm64-v8a" for h in hits)

if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]).resolve())
