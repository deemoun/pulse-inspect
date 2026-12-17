# PulseInspect 0.7.0 local validation

macOS arm64, optimized Cargo builds. Baseline 0.6.0 at c91483c. Timings are medians of three process runs with a warm filesystem cache. RSS for inventory and deep views is the maximum process peak in MiB. Results include CLI startup and JSON output for those two tables. Machine load can affect individual samples.

## Framework documents

Use the corpus in [DEEP-VALIDATION](DEEP-VALIDATION.md) with [compare-versions.py](scripts/compare-versions.py). Root documents now use the file-backed reader. Nested views still go through Session. The accelerated export was byte-identical for both Hermes bundles and Open Brush metadata via [verify-export.py](scripts/verify-export.py). Full in-memory browsing can use more RAM than the export.

| Case | 0.6 ms | 0.7 ms | 0.6 MiB | 0.7 MiB |
|---|---:|---:|---:|---:|
| `old assets/flutter_assets/AssetManifest.json` | 5.0 | 7.0 | 20.9 | 4.7 |
| `flutter assets/flutter_assets/AssetManifest.bin` | 8.2 | 4.5 | 48.9 | 4.6 |
| `flutter assets/flutter_assets/FontManifest.json` | 7.4 | 3.9 | 48.9 | 4.6 |
| `flutter assets/flutter_assets/NOTICES.Z` | 11.3 | 6.1 | 53.4 | 8.6 |
| `flutter lib/arm64-v8a/libapp.so` | 7.9 | 5.5 | 49.0 | 18.8 |
| `debug assets/flutter_assets/kernel_blob.bin` | 56.9 | 54.8 | 108.5 | 41.2 |
| `unity assets/bin/Data/data.unity3d` | 10.0 | 3.8 | 70.9 | 7.9 |
| `unity assets/bin/Data/data.unity3d!/level0` | 10.7 | 10.7 | 71.4 | 71.4 |
| `unity assets/bin/Data/Managed/Assembly-CSharp.dll` | 12.9 | 5.8 | 75.3 | 11.2 |
| `unity assets/bin/Data/data.unity3d!/resources.assets` | 10.9 | 10.8 | 71.9 | 72.0 |
| `ultra assets/bin/Data/sharedassets14.assets` | 6.2 | 3.1 | 35.8 | 4.4 |
| `ultra assets/bin/Data/level0` | 6.2 | 3.0 | 36.2 | 4.9 |
| `ultra assets/bin/Data/sharedassets1.assets` | 6.6 | 3.4 | 36.1 | 4.7 |
| `brush assets/bin/Data/Managed/Metadata/global-metadata.dat` | 131.0 | 62.4 | 472.7 | 55.2 |
| `metro assets/index.android.bundle` | 111.7 | 99.2 | 175.5 | 130.2 |
| `rn assets/index.android.bundle` | 87.1 | 46.8 | 267.2 | 67.6 |
| `logseq assets/public/js/code-editor.js.map` | 22.5 | 17.0 | 62.5 | 19.9 |

## Inventory

[compare-inventory.py](scripts/compare-inventory.py) checks JSON before timing. The only additional evidence was the 3.24.5 candidate and engine hash for the older LocalSend APK.

| Case | 0.6 ms | 0.7 ms | 0.6 MiB | 0.7 MiB |
|---|---:|---:|---:|---:|
| `flutter` | 36.76 | 36.73 | 54.56 | 54.52 |
| `old` | 74.13 | 74.67 | 42.27 | 42.2 |
| `debug` | 307.41 | 303.53 | 110.88 | 110.77 |
| `unity` | 78.86 | 76.36 | 89.14 | 91.02 |
| `ultra` | 96.29 | 101.02 | 58.28 | 56.48 |
| `brush` | 143.83 | 180.58 | 317.12 | 318.78 |
| `brushold` | 147.69 | 146.22 | 193.28 | 193.22 |
| `rn` | 170.18 | 170.14 | 204.08 | 204.06 |
| `rn94` | 259.29 | 294.85 | 99.16 | 99.17 |
| `logseq` | 59.58 | 60.81 | 77.47 | 77.44 |
| `metro` | 180.64 | 195.73 | 82.56 | 82.56 |
| `qt` | 317.41 | 419.85 | 132.8 | 133.03 |
| `godot` | 70.82 | 71.74 | 216.41 | 216.38 |
| `dotnet` | 225.14 | 221.61 | 93.33 | 93.17 |

## Native load

In-process open time for the full reader and the separate 0.7 paged reader. Paged load still expands compressed members to a temporary file. QField, Godot and Open Brush exceeded the proposed paged time targets. Native instruction counts matched for all nine samples.

| Case | 0.6 full ms | 0.7 full ms | 0.7 paged ms | Paged MiB |
|---|---:|---:|---:|---:|
| `godot/arm64-v8a/libc++_shared.so` | 15.3 | 17.1 | 10.8 | 3.8 |
| `godot/armeabi-v7a/libc++_shared.so` | 16.1 | 15.9 | 6.6 | 4.8 |
| `unity/armeabi-v7a/libunity.so` | 34.0 | 34.2 | 37.0 | 3.9 |
| `godot/x86/libc++_shared.so` | 14.7 | 14.5 | 7.5 | 5.1 |
| `godot/x86_64/libc++_shared.so` | 14.7 | 14.7 | 7.5 | 5.2 |
| `qt/arm64-v8a/libqfield_arm64-v8a.so` | 247.5 | 248.7 | 163.9 | 8.8 |
| `godot/arm64-v8a/libgodot_android.so` | 128.1 | 128.7 | 149.1 | 3.5 |
| `flutter/arm64-v8a/libapp.so` | 1.9 | 1.9 | 2.1 | 3.4 |
| `brush/arm64-v8a/libil2cpp.so` | 96.2 | 96.5 | 140.5 | 4.1 |

## Coverage

- [Framework example](examples/frameworks.rs) checks Appium debug Kernel v60 (798 libraries, 73,302 canonical declarations, 4 incomplete dependency lists), two LocalSend versions, Unity file groups, Ballance mesh channels and material color, UltraStar Play transform and behaviour header, and two Open Brush versions.
- Property candidates are inferred from accessors. The reader does not reconstruct AOT source. Plugin suffix matches are provisional. MonoBehaviour field schemas and uncompressed quaternion tracks have synthetic tests. No claim of corpus coverage for all texture codecs, sprite atlas variants, Rive bodies or animation layouts.
- Run `sh scripts/check-release.sh` with cargo-deny and Rust 1.89 installed alongside stable. Set BASELINE to a 0.6.0 checkout for cargo-semver-checks. Set APK_DIR to the external corpus for the real-file checks and install pyelftools for the independent ELF comparison. Run `cargo +nightly fuzz run headers -- -runs=50000` separately with cargo-fuzz. Fuzz targets stay outside the distributed crate.
- The default-feature API comparison forces a minor-change check. The default Cargo interpretation of 0.6 to 0.7 would skip breaking-change checks. Consumers using no default features must select individual readers.
