"""Compare local release APKs with pyelftools. No downloads or execution of APK code."""
import hashlib
import io
import json
from pathlib import Path
import subprocess
import sys
import zipfile
from elftools.elf.elffile import ELFFile

SAMPLES = {
    "dotnet.apk": ("3f54a1a4f78c05cf2c120fb31c1b83ece37f08649146cbe55c7da7c526f5182e",
                   "com.x8bit.bitwarden", "maui", 620, {}),
    "godot.apk": ("9fcfcf144b5ffd87e6900588b8326b31d009223f5c6c4f75ed10d49440f605ea",
                  "org.godotengine.editor.v4", "godot", 8, {}),
    "qt.apk": ("785dce00fa3c80a5cf7e31c26faff42c754a4b30289b3e708bddad7b3823734d",
               "ch.opengis.qfield", "qt", 192, {}),
    "old.apk": ("2c7f5fd4872da25115bb8e5e62f92de94dda47b0f249ff387ac667b13871dc3e",
                "org.localsend.localsend_app", "flutter", 4, {"Dart SDK": "3.5.4"}),
    "flutter.apk": ("9e392521bab55d38a893b506da66700a5712b874fea63182932ed0b8aa8ccf2d",
                    "org.localsend.localsend_app", "flutter", 5, {"Flutter SDK candidate": "3.41.9", "Dart SDK": "3.11.5"}),
    "unity.apk": ("0be85c668bb1c61fcdc083fcc55e8397aba9f97e23c708807473e7cf0d065898",
                  "com.MengyuGame.Ballance", "unity", 6, {"Unity": "2021.3.33f1c1"}),
    "ultra.apk": ("f667ea768286d2a1dded178b67358eebf3c5178dea4adbd838ae397392c3ea7b",
                  "com.ultrastar.UltraStarPlay", "unity", 5, {"Unity": "2022.2.4f1"}),
    "rn.apk": ("f5cf596d7ffc62b61c7c98d2f2149e3624f4fd283b09e9acb0cca210745ced79",
               "net.cozic.joplin", "react_native", 108, {"React Native": "0.81.6", "Hermes bytecode": "96"}),
}

def verify(archive, item, binary, apk):
    path = item["path"]
    meta = item["inspection"]
    data = archive.read(path)
    elf = ELFFile(io.BytesIO(data))
    view = json.loads(subprocess.check_output([binary, apk, "--elf", path, "--large-native"]))
    assert view["header"]["bits"] == elf.elfclass, path
    assert view["header"]["entry"] == elf.header["e_entry"], path
    assert len(view["segments"]) == elf.num_segments(), path
    assert len(view["sections"]) == elf.num_sections(), path
    for r, section in zip(view["sections"], elf.iter_sections()):
        assert r["offset"] == section["sh_offset"] and r["address"] == section["sh_addr"], path
        assert r["memory"] == section["sh_size"], path
    assert meta["status"] == "parsed" and meta["abi_matches"] is True, path
    assert meta["bits"] == elf.elfclass and meta["little_endian"] == elf.little_endian, path
    assert meta["machine"] == int.from_bytes(data[18:20], "little"), path
    assert item["unpacked"] == len(data) and item["packed"] == archive.getinfo(path).compress_size
    assert hashlib.sha256(data).hexdigest() == meta["sha256"]
    symbols = elf.get_section_by_name(".dynsym")
    assert not meta["symbols_truncated"], path
    if symbols is not None:
        imports, exports = set(), set()
        for s in symbols.iter_symbols():
            if not s.name or s["st_info"]["bind"] not in ("STB_GLOBAL", "STB_WEAK", "STB_LOOS"):
                continue
            if s["st_shndx"] == "SHN_UNDEF":
                imports.add(s.name)
            elif s["st_other"]["visibility"] in ("STV_DEFAULT", "STV_PROTECTED"):
                exports.add(s.name)
        assert imports == set(meta["imports"]), path
        assert exports == set(meta["exports"]), path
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
        report = json.loads(subprocess.check_output([binary, apk, "--json", "--large-native"]))
        assert report["manifest"]["package"] == package
        assert any(d["technology"] == technology and d["confidence"] == ("possible" if technology == "godot" else "likely") for d in report["detections"])
        assert versions.items() <= {(v["component"], v["version"]) for v in report["components"]}
        assert report["schema_version"] == 3
        for key in ["packed", "unpacked", "files"]:
            assert sum(x[key] for x in report["sizes"].values()) == report["total"][key]
        x = report["explorer"]
        if technology == "qt":
            assert "Sentry" in x["sdks"]
        if technology == "flutter":
            assert x["fonts"] and x["packages"] and x["dart_payloads"]
            assert any(len(n["inspection"]["dart_snapshots"]) == 4 for n in report["native"])
        elif technology == "unity":
            assert x["unity_backends"] == ["Mono"] and len(x["assemblies"]) >= 100
        elif technology == "react_native":
            assert x["bundles"]["assets/index.android.bundle"] == "Hermes"
            assert {"ML Kit", "Firebase"} <= x["sdks"].keys()
        libs = report["native"]
        assert len(report["graph"]) == sum(len(n["inspection"]["needed"]) for n in libs)
        for edge in report["graph"]:
            source = libs[edge["from"]]
            matches = [i for i, n in enumerate(libs) if n["abi"] == source["abi"]
                       and edge["needed"] in (n["name"], n["inspection"]["soname"])]
            assert edge["to"] == (matches[0] if len(matches) == 1 else None)
            assert edge["ambiguous"] == (len(matches) > 1)
        with zipfile.ZipFile(apk) as z:
            names = sorted(p for p in z.namelist() if p.startswith("lib/") and p.endswith(".so"))
            assert len(names) == count and names == [i["path"] for i in report["native"]]
            for item in report["native"]:
                verify(z, item, binary, apk)
        print(package, count, "ELF entries verified", versions, "truncated symbols:",
              sum(n["inspection"]["symbols_truncated"] for n in libs), flush=True)
    diff = json.loads(subprocess.check_output([binary, folder / "old.apk", "--compare",
                                              folder / "flutter.apk", "--json"]))
    assert diff["changed_libraries"] == ["lib/arm64-v8a/libapp.so", "lib/arm64-v8a/libflutter.so"]
    assert diff["byte_delta"] == 29399061
    rn = folder / "rn.apk"
    hits = json.loads(subprocess.check_output([binary, rn, "--json", "--native",
                      "--abi", "arm64-v8a", "--needs", "libjsi.so"]))
    assert any(h["name"] == "libreactnative.so" for h in hits)
    assert all(h["abi"] == "arm64-v8a" for h in hits)

if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]).resolve())
