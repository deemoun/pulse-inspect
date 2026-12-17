# PulseInspect 0.9.0 local validation

## Coverage against the 68 requested improvements

The rows describe implemented scope. They are not a claim of complete support for every file layout or platform.

| Items | Implemented and verified scope | Limits and remaining work |
|---|---|---|
| 1–3 | PulseInspect facade, summary, native library iterator, stable InspectError codes. Semver comparison against 0094b17 for default features. | Lower-level APIs retain their original errors. Semver checks do not validate behavior. |
| 4–6 | Member digest and record parser checks on restore. Batch and export progress, cooperative cancellation and no-clobber temp file output. | Missing or changed records may need reselection. Single decoder calls cannot always be interrupted. |
| 7–8 | Tokio blocking worker, streamed documents, per-document errors, caller-controlled stop. | Serial callback delivery with backpressure. No implicit UI runtime. |
| 9–12 | Typed envelope, summary and capability schemas, existing inventory and index versions, feature matrix, workspace and framework examples. | Legacy document JSON has no exhaustive per-decoder schema. Examples cover common paths, not every public item. |
| 13–14 | Kernel concatenation, bounds for unknown revisions, added index layouts 75, 77, 82. | Real v60 debug APK. The other six revisions and concatenation use synthetic layouts. |
| 15–18 | Kernel 60 type headers, parameters, direct interfaces, mixins, widget descendants, package grouping and dependency edges. | 4,228 headers read, 470 skipped, 682 generic classes, 1,064 implementing interfaces. Unsupported annotations and complex types remain partial. Widget ancestry is not a live widget tree. |
| 19–22 | Explicit JSON route maps and lists, JSON Pointer translation keys, ARB metadata filtering, manifest and JSON asset links, numeric Rive properties. | No inference of runtime routes or references from compiled Dart. Rive 7 inspection stops at unknown encodings. |
| 23–24 | Snapshot platform and pointer flag evidence, existing Framework comparison and localization delta. | No source reconstruction. Framework summaries identify candidates and do not establish semantic equivalence. |
| 25–28 | More common TypeTree names, sibling PPtrs, cycle-checked scene paths, serialized prefab source and modifications. | Little-endian 17–22. Requires an embedded schema for overrides. Does not instantiate nested prefabs or merge overrides. |
| 29–32 | Named material slots, shader object metadata, EAC R/RG signed and unsigned, atlas rectangle PNG. | Rectangular crop only. No rotation or tight mesh mask. Shader fields require a usable schema. |
| 33–35 | Inline vertex colors, normalized byte and 16-bit weights, additional scalar curves. | Four influences per vertex. No compressed clips or full animation controllers. |
| 36–38 | Configurable single FSB5 stream input limit, full supported stream export, GLB normals, UV and optional PNG material, scene and object comparison. | Static mesh export. Scene diff uses local IDs. The real mesh has 439 vertices. Textured GLB regression uses a generated PNG. |
| 39–42 | Buffered Deflate input, persistent checkpoints keyed by compressed bytes, caller-supplied memory estimate and automatic checkpoint pruning. | Peak RSS is not capped. Checkpoints use best-effort 256 MiB retention. Expanded cache retention remains caller-managed. |
| 43–46 | Existing parallel summary workers and digest reuse, streamed copy in 64 KiB blocks, paired benchmark suite and optional median regression thresholds. | Rehashing still reads the expanded input. Queued exports are serial. |
| 47–49 | Manual workflow covers Windows x64, Linux x64 and ARM64, macOS x64 and ARM64. Local results below. | Windows MSVC, Linux native execution and physical Intel Mac tests await actual runners. |
| 50–52 | Long Unicode paths, partial copies, cache corruption, malformed inputs, type header truncations and two fuzz targets. | Two fuzz harnesses do not exercise every parser. |
| 53–56 | Rust 1.89 default with async, mmap and indexed. Rust 1.92 all features. Stable feature matrix. Manual CLI artifacts and local rustdoc. | No hosted docs.rs build or five-platform release artifacts until a future release. |
| 57–60 | Dependency audit, license check, package verification, migration guide, changelog, draft release text. | Local only. The manifest disables publication. |
| 61–64 | Lazy resource tree, preview provider, global path and resource-document search, breadcrumbs. | Nested UnityFS uses Session. Search does not scan every binary payload. |
| 65–68 | Member bookmarks, queued raw export, packed and expanded statistics, per-feature candidate counts and reasons. | Save bookmarks under a per-APK namespace. Candidates require decoder confirmation. |

## Reader and tool choices

- [indexed_deflate](https://docs.rs/indexed_deflate/) already provides a seekable reader and separate checkpoint stream. This release adds persistent, verified checkpoint storage. Cold reads use the existing flate2 backend with bounded input buffers.
- [unity-asset-decode](https://docs.rs/unity-asset-decode/) was compared with the existing Unity layout readers. The latter were extended with the existing texture2ddecoder dependency to avoid a second object model. Common TypeTree labels were checked against [AssetStudio](https://github.com/Perfare/AssetStudio/blob/master/AssetStudio/CommonString.cs).
- [Schemars](https://docs.rs/schemars/latest/schemars/macro.schema_for.html) was considered for generated schemas. The current JSON envelope has two small typed contracts. Decoder-specific dynamic payloads remain outside that schema.
- Kernel readers follow the binary layouts for [2.13](https://github.com/dart-lang/sdk/blob/2.13.0/pkg/kernel/binary.md), [2.16](https://github.com/dart-lang/sdk/blob/2.16.0/pkg/kernel/binary.md), [2.17](https://github.com/dart-lang/sdk/blob/2.17.0/pkg/kernel/binary.md) and [2.18](https://github.com/dart-lang/sdk/blob/2.18.0/pkg/kernel/binary.md).

## Performance

Release builds with all features on macOS ARM64. The baseline was built from 0094b17. Reuse the [same corpus](VALIDATION-0.7.md) and put each version's pulse-inspect and bench_paged executables into separate directories.

```sh
python3 scripts/compare-release.py /path/to/apks /path/to/old /path/to/new --max-median-regression 0.15
```

Three measurements per case, fresh processes, warm filesystem, median milliseconds and maximum peak RSS in MiB. Each cell is ms / MiB. Inventory compares the complete decoded JSON for equality and alternates process order. Document and native benchmarks run one version block at a time. Native times measure opening with no application cache in the first two columns. RSS includes decoding 1,000 instructions. Expanded and indexed caches are primed separately. These measurements do not predict performance on different machines.

### Inventory

| Case | 0.8.0 | 0.9.0 |
|---|---:|---:|
| flutter | 36.79 / 54.72 | 37.04 / 54.62 |
| old | 72.98 / 42.34 | 73.63 / 42.22 |
| debug | 291.78 / 110.89 | 293.45 / 110.86 |
| unity | 69.30 / 89.27 | 70.18 / 89.19 |
| ultra | 57.83 / 56.39 | 58.55 / 56.33 |
| brush | 138.32 / 317.30 | 138.20 / 317.19 |
| brushold | 145.61 / 193.42 | 145.09 / 193.34 |
| rn | 167.80 / 204.23 | 167.81 / 204.12 |
| rn94 | 230.66 / 97.36 | 232.52 / 97.16 |
| logseq | 59.48 / 77.59 | 59.70 / 77.56 |
| metro | 169.00 / 82.64 | 169.55 / 82.52 |
| qt | 305.63 / 133.06 | 307.91 / 132.97 |
| godot | 70.00 / 216.59 | 70.58 / 216.48 |
| dotnet | 206.21 / 93.39 | 207.90 / 93.23 |

### Documents

| Case | 0.8.0 | 0.9.0 |
|---|---:|---:|
| old assets/flutter_assets/AssetManifest.json | 3.60 / 4.80 | 3.40 / 4.80 |
| flutter assets/flutter_assets/AssetManifest.bin | 3.20 / 4.70 | 3.10 / 4.60 |
| flutter assets/flutter_assets/FontManifest.json | 3.10 / 4.80 | 3.10 / 4.70 |
| flutter assets/flutter_assets/NOTICES.Z | 5.50 / 8.60 | 5.40 / 8.70 |
| flutter lib/arm64-v8a/libapp.so | 4.90 / 19.00 | 5.20 / 18.90 |
| debug assets/flutter_assets/kernel_blob.bin | 53.20 / 41.30 | 54.20 / 41.30 |
| unity assets/bin/Data/data.unity3d | 3.80 / 7.90 | 3.80 / 7.80 |
| unity assets/bin/Data/data.unity3d!/level0 | 10.20 / 71.50 | 10.70 / 71.50 |
| unity assets/bin/Data/Managed/Assembly-CSharp.dll | 5.90 / 11.20 | 5.80 / 11.20 |
| unity assets/bin/Data/data.unity3d!/resources.assets | 10.60 / 72.10 | 10.40 / 72.10 |
| ultra assets/bin/Data/sharedassets14.assets | 2.90 / 4.50 | 2.90 / 4.50 |
| ultra assets/bin/Data/level0 | 3.00 / 5.00 | 3.10 / 4.90 |
| ultra assets/bin/Data/sharedassets1.assets | 3.30 / 4.80 | 3.50 / 4.80 |
| brush assets/bin/Data/Managed/Metadata/global-metadata.dat | 63.00 / 55.20 | 62.50 / 55.30 |
| metro assets/index.android.bundle | 97.30 / 130.30 | 96.60 / 130.30 |
| rn assets/index.android.bundle | 46.20 / 66.60 | 46.30 / 66.80 |
| logseq assets/public/js/code-editor.js.map | 16.60 / 19.90 | 16.60 / 19.90 |

### Native

| Case | 0.8.0 | 0.9.0 | Expanded hit | Indexed hit |
|---|---:|---:|---:|---:|
| godot arm64-v8a/libc++_shared.so | 7.63 / 3.45 | 9.90 / 3.73 | 0.50 / 3.47 | 17.10 / 3.67 |
| godot armeabi-v7a/libc++_shared.so | 6.40 / 4.42 | 5.95 / 4.48 | 0.89 / 4.36 | 8.82 / 4.66 |
| unity armeabi-v7a/libunity.so | 37.54 / 3.92 | 30.91 / 4.34 | 1.01 / 4.05 | 16.32 / 4.23 |
| godot x86/libc++_shared.so | 7.61 / 4.69 | 6.34 / 5.17 | 0.43 / 4.86 | 16.75 / 5.05 |
| godot x86_64/libc++_shared.so | 7.66 / 4.80 | 6.53 / 5.17 | 0.42 / 4.86 | 17.63 / 5.05 |
| qt arm64-v8a/libqfield_arm64-v8a.so | 164.81 / 8.09 | 135.28 / 8.12 | 6.36 / 8.16 | 20.91 / 9.09 |
| godot arm64-v8a/libgodot_android.so | 146.17 / 3.56 | 118.89 / 3.86 | 6.17 / 3.56 | 24.27 / 3.84 |
| flutter arm64-v8a/libapp.so | 0.12 / 3.23 | 0.11 / 3.30 | 0.12 / 3.30 | 0.12 / 3.28 |
| brush arm64-v8a/libil2cpp.so | 102.27 / 3.89 | 85.23 / 4.17 | 4.26 / 3.89 | 19.14 / 4.16 |

The median per-case time ratio changed by +0.71% for inventory, 0% for document opens and −16.66% for native opens. Corresponding peak memory ratios changed by −0.08%, 0% and +7.71%. The first run for Godot ARM64 libc++ showed a slowdown. An additional 11 alternating pairs gave 7.609 → 6.509 ms for libc++ and 146.080 → 118.730 ms for libgodot. The original run is retained above. The large-library stretch targets of 120, 110 and 80 ms were missed.

## Local tests


- All-feature tests passed on macOS ARM64 and under Rosetta x86_64, 65 tests including one doctest on each. All 14 inventory digests matched with the x86_64 CLI and with the locally installed ARM64 package. Native default and minimal test configurations also passed.
- All-feature development CLI binaries were cross-linked for Linux x86_64, Linux ARM64 and Windows x86_64 GNU using temporary Zig wrappers outside the repository. The wrappers adjusted linker flags for compatibility, including omitting the Cortex-A53 workaround flag and using Zig unwind support for Windows. These are build checks only, not distribution artifacts. No Windows MSVC or Linux runtime test was performed.
- 288 distinct feature configurations were checked during development. Rust 1.89 and 1.92 checks, Clippy, rustfmt, rustdoc, license and advisory checks passed. The default feature API comparison passed 208 checks with 71 skipped. The headers and Unity/ELF fuzz targets each completed 50,000 runs with maximum input size 4,096 bytes.
- The manual workflow was edited locally. No CI, remote release, upload or publication was requested by the workflow during validation. Package verification uses a local copy with the publication guard changed solely for Cargo's dry run.
