# PulseInspect 0.8.0 validation

Baseline f3147bf (0.7.0), local macOS ARM64, release builds. See [the previous report](VALIDATION-0.7.md) for corpus links. Values are medians of three warm-filesystem process launches and maximum observed process RSS, in milliseconds and MiB. The measurements do not establish a cross-platform speed guarantee.

## Paged ELF

Each cell reports open milliseconds / peak MiB. The peak includes the 1,000-instruction page. The 0.7 and 0.8 Paged columns time equivalent opens. The cache measurements follow a separate priming run. Mapped uses anonymous memory. Indexed builds Deflate checkpoints on every run. Stored entries use a direct archive window in all new modes.

| Member | 0.7 | 0.8 Auto | 0.8 Cache hit | 0.8 Mapped | 0.8 Indexed |
|---|---:|---:|---:|---:|---:|
| godot / arm64-v8a/libc++_shared.so | 8.13 / 3.86 | 8.26 / 3.47 | 0.49 / 3.48 | 6.94 / 10.08 | 27.53 / 3.95 |
| godot / armeabi-v7a/libc++_shared.so | 6.33 / 4.78 | 6.51 / 4.34 | 0.84 / 4.38 | 5.95 / 8.50 | 16.39 / 4.69 |
| unity / armeabi-v7a/libunity.so | 36.31 / 3.88 | 37.40 / 3.92 | 1.03 / 4.06 | 34.07 / 21.05 | 58.95 / 4.42 |
| godot / x86/libc++_shared.so | 7.39 / 5.09 | 7.56 / 4.72 | 0.40 / 4.88 | 6.85 / 10.12 | 26.81 / 5.17 |
| godot / x86_64/libc++_shared.so | 7.57 / 5.16 | 7.76 / 4.78 | 0.48 / 4.89 | 7.00 / 11.19 | 27.78 / 5.25 |
| qt / arm64-v8a/libqfield_arm64-v8a.so | 159.63 / 8.78 | 164.11 / 8.14 | 5.94 / 8.17 | 149.92 / 107.19 | 222.11 / 9.03 |
| godot / arm64-v8a/libgodot_android.so | 144.83 / 3.53 | 145.31 / 3.56 | 6.31 / 3.56 | 128.58 / 109.30 | 190.64 / 4.03 |
| flutter / arm64-v8a/libapp.so | 2.03 / 3.44 | 0.12 / 3.27 | 0.12 / 3.27 | 0.12 / 3.27 | 0.13 / 3.27 |
| brush / arm64-v8a/libil2cpp.so | 101.72 / 4.08 | 102.77 / 3.91 | 3.94 / 3.91 | 93.51 / 71.34 | 147.23 / 4.31 |

The time targets for a full first open of compressed QField, Godot and Open Brush remain unmet. The optional cache removes repeated inflation and uses private disk space. Loading the index also costs time. The mapped strategy uses significantly more resident memory. Keep Auto for low memory.

The resume example timed a prefix read and decode from a saved .text location. Each result was compared byte-for-byte as serialized instructions with the full reader. This was one validation pass, separate from the three-run open benchmark.

```text
lib/arm64-v8a/libqfield_arm64-v8a.so 39.01ms cache 6324us
lib/arm64-v8a/libgodot_android.so 38.32ms cache 6474us
lib/arm64-v8a/libil2cpp.so 26.54ms cache 4182us
lib/arm64-v8a/libapp.so 2.24ms direct 89us
```

## Full native reader

These are full metadata load times. UI page decode time is excluded.

| Case | 0.7 ms | 0.8 ms | 0.7 MiB | 0.8 MiB |
|---|---:|---:|---:|---:|
| `godot/arm64-v8a/libc++_shared.so` | 17.18 | 17.19 | 13.33 | 13.34 |
| `godot/armeabi-v7a/libc++_shared.so` | 15.89 | 15.88 | 12.19 | 12.23 |
| `unity/armeabi-v7a/libunity.so` | 34.06 | 33.92 | 21.53 | 21.52 |
| `godot/x86/libc++_shared.so` | 14.49 | 14.42 | 12.84 | 12.88 |
| `godot/x86_64/libc++_shared.so` | 14.61 | 14.60 | 13.89 | 13.95 |
| `qt/arm64-v8a/libqfield_arm64-v8a.so` | 247.72 | 248.68 | 125.58 | 125.62 |
| `godot/arm64-v8a/libgodot_android.so` | 128.40 | 129.00 | 110.06 | 110.08 |
| `flutter/arm64-v8a/libapp.so` | 1.74 | 2.09 | 17.61 | 17.59 |
| `brush/arm64-v8a/libil2cpp.so` | 96.42 | 97.01 | 72.81 | 72.77 |

## Deep CLI documents

Includes startup, decoding and JSON serialization. Kernel here lists component ranges only. Use --framework kernel to read declarations.

| Case | 0.7 ms | 0.8 ms | 0.7 MiB | 0.8 MiB |
|---|---:|---:|---:|---:|
| `old assets/flutter_assets/AssetManifest.json` | 7.00 | 7.10 | 4.7 | 4.6 |
| `flutter assets/flutter_assets/AssetManifest.bin` | 4.60 | 4.30 | 4.6 | 4.5 |
| `flutter assets/flutter_assets/FontManifest.json` | 3.90 | 3.70 | 4.6 | 4.5 |
| `flutter assets/flutter_assets/NOTICES.Z` | 5.90 | 5.80 | 8.6 | 8.5 |
| `flutter lib/arm64-v8a/libapp.so` | 5.40 | 5.10 | 18.8 | 18.8 |
| `debug assets/flutter_assets/kernel_blob.bin` | 53.90 | 54.10 | 41.2 | 41.2 |
| `unity assets/bin/Data/data.unity3d` | 3.70 | 3.80 | 7.9 | 7.7 |
| `unity assets/bin/Data/data.unity3d!/level0` | 11.70 | 10.60 | 71.4 | 71.3 |
| `unity assets/bin/Data/Managed/Assembly-CSharp.dll` | 5.70 | 5.70 | 11.2 | 11.1 |
| `unity assets/bin/Data/data.unity3d!/resources.assets` | 10.50 | 10.60 | 72.0 | 72.0 |
| `ultra assets/bin/Data/sharedassets14.assets` | 3.00 | 3.00 | 4.4 | 4.3 |
| `ultra assets/bin/Data/level0` | 2.90 | 3.10 | 4.9 | 4.8 |
| `ultra assets/bin/Data/sharedassets1.assets` | 3.50 | 3.50 | 4.8 | 4.6 |
| `brush assets/bin/Data/Managed/Metadata/global-metadata.dat` | 64.70 | 63.20 | 55.2 | 55.0 |
| `metro assets/index.android.bundle` | 101.30 | 99.20 | 130.2 | 130.1 |
| `rn assets/index.android.bundle` | 47.80 | 46.90 | 66.5 | 66.5 |
| `logseq assets/public/js/code-editor.js.map` | 16.60 | 16.60 | 19.9 | 19.7 |

## Inventory

All 14 inputs produced equivalent JSON on the two versions. The byte-level export comparison additionally matched both Hermes reports and IL2CPP. Small differences of a few percent can reflect host load.

| Case | 0.7 ms | 0.8 ms | 0.7 MiB | 0.8 MiB |
|---|---:|---:|---:|---:|
| `flutter` | 36.23 | 36.44 | 54.53 | 54.55 |
| `old` | 73.09 | 73.31 | 42.22 | 42.23 |
| `debug` | 290.27 | 292.71 | 110.78 | 110.77 |
| `unity` | 69.29 | 69.57 | 89.06 | 89.09 |
| `ultra` | 57.80 | 57.94 | 56.25 | 56.31 |
| `brush` | 138.47 | 138.48 | 317.09 | 317.08 |
| `brushold` | 144.49 | 143.95 | 193.25 | 193.23 |
| `rn` | 168.16 | 167.92 | 204.06 | 204.06 |
| `rn94` | 231.12 | 231.46 | 97.28 | 97.27 |
| `logseq` | 59.61 | 59.65 | 77.44 | 77.5 |
| `metro` | 168.67 | 168.87 | 82.56 | 82.45 |
| `qt` | 309.03 | 308.14 | 132.84 | 132.95 |
| `godot` | 70.63 | 70.72 | 216.38 | 216.41 |
| `dotnet` | 208.68 | 208.11 | 93.11 | 93.25 |

## Reproduction

Build both checkouts with `cargo build --locked --release --bin pulse-inspect --example bench_native --example bench_paged`. Use the original samples with [compare-versions.py](scripts/compare-versions.py), [compare-inventory.py](scripts/compare-inventory.py) and [verify-export.py](scripts/verify-export.py). Build the new paged worker with `--all-features` for all modes. Run [benchmark-native.py](scripts/benchmark-native.py) with the old worker, then the new worker with PULSE_BACKING unset, a private directory, mapped or indexed. Never use a shared or untrusted directory. The directory can be removed after closing readers.

## Coverage and limits

- The debug APK contained one v60 component with 798 libraries, 73,302 named entries, 4,649 dependency directives and 3,548 resolved superclass edges. 564 classes had a confirmed chain to Widget. Four library dependency lists remained partial. Versions 54, 69 and 74 have synthetic index fixtures only.
- Ballance validated the static mesh, material links, OBJ and GLB. UltraStar Play supplied the animation-independent transform and MonoBehaviour header, PNG and audio previews. Open Brush exercised two metadata layouts. The v24.1 case and Rive v7 subset have synthetic coverage. Skinned meshes, external atlases, animation variants and complete TypeTree decoding need a wider corpus.
- Run `sh scripts/check-release.sh` with BASELINE set to the 0.7 checkout, APK_DIR set to the corpus and pyelftools available. `python3 scripts/features.py` checks all distinct feature closures. Fuzz targets are headers and unity_elf. Neither CI nor publication is part of those commands.

## Scope of the 54 release items

| Items | Implementation | Boundaries |
|---|---|---|
| 1–4 | Kernel 54/60/69/74 indexes, class members, qualified parent names, imports and exports | Single component. Superclass resolution skips unsupported type parameters and annotations. No general expression type inference. |
| 5–7 | Snapshot header and ELF coordinates, resolved Widget descendants, DEX plugin interfaces and candidate names | AOT metadata only. Widget discovery needs debug declarations. Class name suffixes are hints. |
| 8–10 | Asset and font manifest links, JSON string references, Rive 7 records and build deltas | No code-to-asset inference from compiled Dart. Rive stops on unsupported property encodings. |
| 11–13 | TypeTree object selection, recursive field reader, selected IL2CPP 24.1 layout | Little-endian format 17–22. Partial common string vocabulary. No inference from stripped schemas. |
| 14–15 | Prefab ID list, hierarchy and per-object components | Prefab overrides are not reconstructed. Only locally resolved parents appear in the hierarchy. |
| 16–18 | Multi-part triangles, normalized byte channels, bind matrices, bone hashes, fixed four-way skin, modern quaternion and vector curves | No blend shapes, variable weights, compressed clips or complete animation controllers. |
| 19–22 | Sibling atlas lookup, object dependency links, PNG, WAV, OBJ and GLB exports, object byte diff | No arbitrary external archive discovery. WAV is a preview. GLB exports static triangles. IDs are local to a file. |
| 23–26 | Direct stored window, optional anonymous mapping, on-demand section data and filtered symbols | Section headers are read at open. Symbol tables are queried on demand. ARM32 mapping symbols are needed for automatic mode selection. |
| 27–30 | Persistent expanded member cache, experimental Deflate checkpoints, bounded LRU and background prefetch | Disk retention is caller-managed. Page count adapts to the row budget, not system memory pressure. Prefetch is explicit and serializes access to one reader. |
| 31–34 | Parallel pair loading, input and row limits, reader metrics and prefix preview | A saved, verified window is required for early preview. Byte budgets exclude external decoder allocations. |
| 35–38 | Compatibility checks, JSON schema for Index, refresh from 0.7, issue model for search | Existing low-level APIs still expose their original errors. No schema for arbitrary decoder-specific fields. |
| 39–42 | Corruption tests, two fuzz harnesses, 14 inventory goldens, Cargo feature matrix | Fuzzing samples input space. The matrix uses cargo check, with tests on default, minimal and all features. |
| 43–45 | Removed ZIP encoder dependency, opt-in readers, rustdoc configuration and a desktop worker example | docs.rs hosting requires publication. The example has no GUI toolkit dependency. |
| 46–48 | Manual workflow, cross-target checks and isolated Cargo dry run | Shipping checks still need real Windows and Linux runners. No release is created locally. |
| 49–54 | Scoped keys, lazy tree, selected-document search, link navigation and preview union | IDs are scoped to one archive. Selected paths bound the search. Nested UnityFS members use Session. |

### Reader choices

[Unity Asset Decode](https://docs.rs/unity-asset-decode/latest/unity_asset_decode/typetree/index.html) provides a broader TypeTree implementation. This version retains the existing Unity reader with a small schema decoder for selected player layouts. [indexed_deflate](https://docs.rs/indexed_deflate/latest/indexed_deflate/) is opt-in because building its checkpoints requires a full initial pass. [memmap2](https://docs.rs/memmap2/latest/memmap2/struct.MmapMut.html) supplies the anonymous mapping. The narrow GLB writer uses the existing JSON serializer. A full scene exporter would benefit from [gltf-json](https://docs.rs/gltf-json/1.4.1/gltf_json/). Dart readers follow the [Kernel binary specification](https://github.com/dart-lang/sdk/blob/2.13.0/pkg/kernel/binary.md). The Rive reader follows the [runtime header](https://github.com/rive-app/rive-runtime/blob/main/include/rive/runtime_header.hpp) and selected generated property keys.

### Local verification

All 61 tests including the doctest passed with all features on macOS ARM64. The feature matrix checked 288 distinct configurations. Both fuzz targets ran 50,000 iterations each. Inventory JSON matched the 0.7.0 baseline across 14 APKs. Cross-compilation checks covered Linux x86_64 and ARM64, Windows x86_64 GNU and macOS x86_64. These checks do not exercise runtime behaviour on those targets. The Cargo dry run used an isolated copy with publishing enabled only for that check. The repository retains `publish = false`.
