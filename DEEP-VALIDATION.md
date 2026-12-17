# Deep analysis validation, 0.4.0

The deep suite uses nine real APKs, including a Flutter debug sample. The existing [inventory suite](VALIDATION.md) adds three other APKs for twelve distinct APKs across both suites. All inspections were local and static. Test inputs are excluded from Git.

Use the five files named flutter.apk, old.apk, unity.apk, ultra.apk and rn.apk from the inventory suite, plus these four.

| File | Public download | Observation |
| --- | --- | --- |
| debug.apk | [Appium Flutter sample](https://raw.githubusercontent.com/appium/appium-flutter-driver/b4a81f8634ddba19173d0aef6ce9935a39f4d29f/example/sample2/app-debug.apk) | Kernel format 60, 798 library ranges |
| brush.apk | [Open Brush 2.34.0](https://github.com/icosa-foundation/open-brush/releases/download/2.34.0/OpenBrush_Android_2.34.0.apk) | IL2CPP v108, 154 images, 23,646 types and 161,963 methods |
| metro.apk | [Joplin 2.8.1 32-bit](https://github.com/laurent22/joplin-android/releases/download/android-v2.8.1/joplin-v2.8.1-32bit.apk) | 1,804 Metro calls and formatted JS |
| logseq.apk | [Logseq 2.0.4](https://github.com/logseq/logseq/releases/download/2.0.4/Logseq-android-2.0.4.apk) | 293 source entries in the editor's indexed map |

The deep script verifies SHA-256 for every input. It checks item counts, IL2CPP owner ranges, the first global Hermes instruction, image conversion and byte-for-byte raw export. The Rust example checks the cache, limits, parallel results, search, navigation, scene references and all 72,150 functions in Joplin 3.7.12. The 2,576,431 decoded instructions cover every function's declared length. This is a consistency check, not independent validation of every operand. The Flutter samples cover release and debug candidates. No profile APK was confirmed. The real IL2CPP test covers the observed v108 layout. v29 has a synthetic fixture. v27 is unverified on real inputs.

## Reproduction

```sh
cargo build --locked --release
python3 scripts/benchmark-deep.py /path/to/samples target/release/pulse-inspect 3
cargo run --locked --release --example deep -- /path/to/samples
```

Python 3.11+ is used only for benchmarking. The script runs one validation pass and three timed processes per case by default. Results include process startup, full APK read, inventory, selected content and JSON serialization to the null device. The table reports median elapsed milliseconds and maximum child RSS across runs on macOS ARM64, with warm filesystem caches. RSS is unavailable on hosts without wait4. Measurements describe these files and this machine only.

| Sample | Member | Median ms | Peak MiB |
| --- | --- | ---: | ---: |
| old | `assets/flutter_assets/AssetManifest.json` | 10.1 | 20.1 |
| flutter | `assets/flutter_assets/AssetManifest.bin` | 8.4 | 48.1 |
| flutter | `assets/flutter_assets/FontManifest.json` | 7.2 | 48.1 |
| flutter | `assets/flutter_assets/NOTICES.Z` | 11.1 | 52.8 |
| flutter | `lib/arm64-v8a/libapp.so` | 7.9 | 48.1 |
| debug | `assets/flutter_assets/kernel_blob.bin` | 56.5 | 107.7 |
| unity | `assets/bin/Data/data.unity3d` | 9.6 | 70.1 |
| unity | `assets/bin/Data/data.unity3d!/level0` | 9.7 | 70.5 |
| unity | `assets/bin/Data/Managed/Assembly-CSharp.dll` | 11.6 | 72.1 |
| unity | `assets/bin/Data/data.unity3d!/resources.assets` | 10.1 | 71.2 |
| ultra | `assets/bin/Data/sharedassets14.assets` | 5.7 | 35.1 |
| ultra | `assets/bin/Data/level0` | 5.6 | 35.4 |
| ultra | `assets/bin/Data/sharedassets1.assets` | 6.1 | 35.3 |
| brush | `assets/bin/Data/Managed/Metadata/global-metadata.dat` | 129.6 | 471.9 |
| metro | `assets/index.android.bundle` | 113.8 | 174.7 |
| rn | `assets/index.android.bundle` | 86.4 | 266.4 |
| logseq | `assets/public/js/code-editor.js.map` | 22.3 | 61.5 |

## Rust dependency review

- [unity-bundle-assets](https://docs.rs/unity-bundle-assets/0.1.1/unity_bundle_assets/) exposes entry data, serialized objects and decompression limits. [unityfs](https://docs.rs/unityfs/0.1.4/unityfs/) was also considered. The selected reader covers the two tested player formats.
- [hermes_rs](https://docs.rs/crate/hermes_rs/0.1.14) supplies v96 opcode definitions and operand decoding. PulseInspect checks table and instruction ranges before decoding.
- [dotnetdll](https://crates.io/crates/dotnetdll/0.5.1) covers a broader CLR model than the inventory requires. The local reader uses bounded PE/CLI tables. Runtime-oriented [il2cpp_rs](https://docs.rs/crate/il2cpp_rs/latest) requires a different execution model. PulseInspect reads metadata files offline.
- [Oxc](https://docs.rs/oxc_parser/0.75.1/oxc_parser/) handles parsing, AST traversal and JS generation. The scope excludes deobfuscation and execution.
- The reviewed Flutter runtime bindings did not supply these offline APK readers. Local parsers implement manifest values, snapshot headers and [Kernel component indices](https://github.com/dart-lang/sdk/blob/main/pkg/kernel/binary.md).
