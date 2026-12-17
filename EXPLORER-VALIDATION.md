# PulseInspect 0.6.0 validation

Compared the local 0.6.0 release build to 0.5.0 at `ff0e959` on macOS ARM64. All checks were static. [Inventory fixtures](VALIDATION.md), [framework fixtures](DEEP-VALIDATION.md) and [additional releases](NATIVE-VALIDATION.md) describe the same 14 APKs and hashes used previously. No APK is part of this package.

## Dependencies evaluated

- [zip](https://docs.rs/zip/latest/zip/read/struct.ZipArchive.html) handles seekable archives and ZIP-based nested formats. The existing apkscope reader still validates the root APK and renders Android binary XML.
- [object](https://docs.rs/object/latest/object/read/trait.ReadRef.html) with a seekable file allows paged reading. The existing goblin reader retains full metadata and ARM mapping support. [gimli](https://docs.rs/gimli/latest/gimli/read/struct.Dwarf.html) supplies line programs.
- [resvg](https://docs.rs/resvg/latest/resvg/) renders SVG with image resolution disabled, [roxmltree](https://docs.rs/roxmltree/latest/roxmltree/) validates XML. Compared [ttf-parser](https://docs.rs/ttf-parser/latest/ttf_parser/) with ab_glyph and chose the latter for sample glyph rasterization. [Symphonia](https://docs.rs/symphonia/latest/symphonia/) produces PCM without playback devices.
- Retained [unity-bundle-assets](https://docs.rs/unity-bundle-assets/latest/unity_bundle_assets/) for object boundaries and added narrow, checked readers for player data. Retained hermes_rs and Oxc for versioned instructions and Metro module spans. These are implementation choices, not head-to-head speed measurements of the dependencies.

## Method

Three fresh processes per case and version. Timings are medians, memory is the highest whole-process RSS via wait4. The OS file cache was not flushed. The inventory runs alternate versions. The native and deep suites run by version. Small differences, especially below one millisecond, need more repetitions to establish a trend. The 40 scenarios comprise 14 inventory, 9 native and 17 document cases.

## Inventory

All 14 default JSON reports were equal after parsing. Each time includes process startup and output to a null sink. Default analysis limits apply, so large libraries may be skipped. The separate large-native validation also checked 948 ELF entries against pyelftools.

| Input | 0.5 ms | 0.6 ms | 0.5 MiB | 0.6 MiB |
|---|---:|---:|---:|---:|
| `flutter` | 36.45 | 36.28 | 54.31 | 54.59 |
| `old` | 73.46 | 73.15 | 41.98 | 42.27 |
| `debug` | 292.82 | 292.53 | 110.52 | 110.86 |
| `unity` | 69.67 | 69.91 | 88.86 | 89.06 |
| `ultra` | 57.48 | 57.5 | 56.05 | 56.28 |
| `brush` | 136.36 | 136.21 | 316.86 | 317.12 |
| `brushold` | 144.32 | 144.86 | 193.08 | 193.25 |
| `rn` | 168.02 | 167.8 | 203.86 | 204.06 |
| `rn94` | 232.78 | 231.86 | 96.98 | 97.23 |
| `logseq` | 59.44 | 59.86 | 77.23 | 77.45 |
| `metro` | 168.35 | 169.04 | 82.25 | 82.45 |
| `qt` | 308.71 | 308.58 | 132.62 | 132.77 |
| `godot` | 69.39 | 69.66 | 216.2 | 216.41 |
| `dotnet` | 207.15 | 207.11 | 92.95 | 93.25 |

## Native libraries

Open starts before opening the APK. The full reader computes symbol and dependency metadata up front. The separate 0.6 paged workload streams one decompressed member into an anonymous temporary file, reads section information and decodes the first 1,000 rows of .text. It defers name demangling. Temporary disk usage can reach the full size of that library. RSS excludes most OS file caching. The full worker additionally tests search, cache, paging, cancellation, section export and DWARF. Paged RSS therefore represents an alternative browsing workload. It is not a drop-in estimate of full analysis cost.

| Case | Open ms 0.5 / 0.6 / paged | 1k rows ms 0.5 / 0.6 / paged | Peak MiB 0.5 / 0.6 / paged |
|---|---|---|---|
| `godot/arm64-v8a/libc++_shared.so` | 15.54 / 17.03 / 10.24 | 0.368 / 0.387 / 0.510 | 13.14 / 13.31 / 3.84 |
| `godot/armeabi-v7a/libc++_shared.so` | 16.29 / 16.11 / 6.78 | 0.551 / 0.522 / 0.585 | 11.88 / 12.09 / 4.78 |
| `unity/armeabi-v7a/libunity.so` | 34.33 / 33.81 / 37.48 | 0.573 / 0.549 / 0.559 | 21.52 / 21.50 / 3.88 |
| `godot/x86/libc++_shared.so` | 14.92 / 14.47 / 7.52 | 0.717 / 0.688 / 0.748 | 12.69 / 12.84 / 5.05 |
| `godot/x86_64/libc++_shared.so` | 15.04 / 14.80 / 7.66 | 0.750 / 0.693 / 0.785 | 13.73 / 13.88 / 5.11 |
| `qt/arm64-v8a/libqfield_arm64-v8a.so` | 249.38 / 248.92 / 166.22 | 0.355 / 0.357 / 0.367 | 125.55 / 125.58 / 8.77 |
| `godot/arm64-v8a/libgodot_android.so` | 130.47 / 129.44 / 148.07 | 0.388 / 0.359 / 0.400 | 109.94 / 110.09 / 3.52 |
| `flutter/arm64-v8a/libapp.so` | 2.14 / 1.94 / 2.08 | 0.439 / 0.458 / 0.420 | 17.56 / 17.67 / 3.44 |
| `brush/arm64-v8a/libil2cpp.so` | 99.07 / 97.47 / 101.51 | 0.360 / 0.347 / 0.387 | 72.66 / 72.81 / 4.05 |

The full reader remains close to the previous version overall. Paged mode reduces RSS, but Godot, Ballance and Open Brush take longer to open than with the full 0.6 reader. QField and Godot still miss the 100 ms opening goal. x86, x86-64 and some ARM samples exceed 0.5 ms per 1,000 rows. Equal valid-row counts were checked across versions. QField and mixed ARM/Thumb Godot also passed direct page comparisons between 0.6 readers.

## Framework documents

Each run includes process startup, APK read, document parsing and JSON serialization. Mono in 0.6 also reads field records. The Flutter binary asset manifest regressed in this sample. Large framework documents can still consume substantial memory because the deep CLI holds the APK and decoded records together.

| Input | 0.5 ms | 0.6 ms | 0.5 MiB | 0.6 MiB |
|---|---:|---:|---:|---:|
| `old assets/flutter_assets/AssetManifest.json` | 4.5 | 5 | 20.6 | 20.9 |
| `flutter assets/flutter_assets/AssetManifest.bin` | 7.1 | 10.2 | 48.7 | 49.0 |
| `flutter assets/flutter_assets/FontManifest.json` | 7.2 | 7.7 | 48.7 | 48.9 |
| `flutter assets/flutter_assets/NOTICES.Z` | 10.6 | 11.2 | 53.2 | 53.4 |
| `flutter lib/arm64-v8a/libapp.so` | 7.2 | 8.4 | 48.7 | 49.0 |
| `debug assets/flutter_assets/kernel_blob.bin` | 55.9 | 57 | 108.2 | 108.4 |
| `unity assets/bin/Data/data.unity3d` | 10.2 | 10.6 | 70.7 | 70.9 |
| `unity assets/bin/Data/data.unity3d!/level0` | 10.2 | 10.6 | 71.2 | 71.4 |
| `unity assets/bin/Data/Managed/Assembly-CSharp.dll` | 11.7 | 13.1 | 72.6 | 75.3 |
| `unity assets/bin/Data/data.unity3d!/resources.assets` | 10.4 | 10.9 | 71.8 | 71.9 |
| `ultra assets/bin/Data/sharedassets14.assets` | 6 | 6.3 | 35.6 | 35.8 |
| `ultra assets/bin/Data/level0` | 5.9 | 6.4 | 36.0 | 36.2 |
| `ultra assets/bin/Data/sharedassets1.assets` | 6.6 | 6.5 | 35.9 | 36.1 |
| `brush assets/bin/Data/Managed/Metadata/global-metadata.dat` | 126.4 | 125.4 | 472.5 | 472.7 |
| `metro assets/index.android.bundle` | 111 | 111.9 | 175.2 | 175.5 |
| `rn assets/index.android.bundle` | 85.8 | 85.3 | 267.0 | 267.2 |
| `logseq assets/public/js/code-editor.js.map` | 22.3 | 22.8 | 62.0 | 62.5 |

## Additional checks and limits

- LocalSend index over three selected members yielded 58 records in 1.35 ms. SHA-256 plus restoring those records took 19.30 ms in a single smoke test, excluding initial file reading. Small indexes can be cheaper to rebuild. There is no equivalent 0.5 cache.
- Ballance yielded 75 scene objects with locally resolvable parent links. The sphere contained 439 positions and 2,280 indices. Font Material referenced local Texture2D 10103. Mono field owners resolved. Open Brush v29 and v108 returned 82 and 3 fields for class 1 respectively.
- Verified a real TTF from LocalSend and an SVG from QField, PNG and Ogg previews, source-map lookup, Dart Kernel ranges and Metro module 0. Nested ZIP/JAR, ARB and WAV checks use fixtures.
- For Joplin function 1, the readable view translated 37 of 130 instructions on HBC 96 and 20 of 59 on HBC 90. Other rows preserve original operations. Both full bytecode inventories passed length checks, covering 108,699 functions. DWARF resolved a Godot libc++ address to algorithm.cpp line 60.
- Only macOS ARM64 was exercised. Windows, Linux and the declared minimum Rust toolchain still need release checks.

## Reproduce

Build 0.5.0 separately at ff0e959 and preserve its CLI and bench_native binaries in OLD. Set DIR to an absolute sample directory. Use Python 3.11+ and pyelftools. All scripts run locally.

```sh
cargo build --release --locked --bin pulse-inspect --example bench_native --example bench_paged
cargo run --release --locked --example deep -- "$DIR"
cargo run --release --locked --example studio -- "$DIR"
python3 scripts/verify-samples.py "$DIR" target/release/pulse-inspect
python3 scripts/verify-native.py "$DIR" target/release/pulse-inspect
python3 scripts/verify-studio.py "$DIR" target/release/pulse-inspect
python3 scripts/compare-inventory.py "$DIR" "$OLD/pulse-inspect" target/release/pulse-inspect
python3 scripts/compare-versions.py "$DIR" "$OLD/pulse-inspect" target/release/pulse-inspect "$OLD/bench_native" target/release/examples/bench_native target/release/examples/bench_paged
```
