# PulseInspect

A Rust library and CLI for inspecting a single Android APK. Open a local file or pass a byte slice to get a deterministic inventory, size breakdown and technology hints with supporting paths. No Java, Android SDK, network calls or app execution at runtime.

Version 0.3.0 is local development work. The package has `publish = false`. No distribution license has been selected.

## Try the CLI

From the repository root, with stable Rust and Cargo installed, run:

```sh
cargo run --release --locked -- app.apk
cargo run --release --locked -- app.apk --top 5
cargo run --release --locked -- app.apk --json > report.json
```

The executable is `target/release/pulse-inspect` on macOS and Linux, or `target\release\pulse-inspect.exe` on Windows. Text mode lists the ten largest compressed payloads by default. Use `--top 0` to hide them. The default JSON report contains all entries, so `--json` and `--top` are mutually exclusive. Exit codes are 0 for success, 1 for an inspection or output error and 2 for invalid arguments.

## Framework Explorer

```sh
pulse-inspect app.apk --explore --json
pulse-inspect app.apk --explore --full-js --json
pulse-inspect app.apk --native --symbols --abi arm64-v8a
pulse-inspect app.apk --graph --json
pulse-inspect app.apk --sizes
pulse-inspect old.apk --compare new.apk --progress
```

- `Report.explorer` groups Flutter fonts, package assets, kernel and snapshot files, Unity assemblies, metadata and resources, and React Native bundles. Dart AOT snapshot symbol sizes live in `ElfInfo.dart_snapshots`. Flutter package names cover only packages shipping namespaced assets. Scripting backends are hints, especially for mixed apps.
- Metro and Hermes are detected from bundle markers. Text JS previews retain up to 4096 UTF-8 bytes per file. Set `Inspector.js_preview_bytes` to zero to omit them. Use `--full-js` only when you want source text in the output. Bytecode is identified without decompiling it.
- SDK paths come from DEX class definitions and packaged markers. Rules include Firebase, Crashlytics, Sentry, Adjust, AppsFlyer, AdMob, Facebook, ML Kit, Google Maps, Mixpanel, Amplitude and OneSignal. Presence cannot establish active use. Kotlin Multiplatform metadata can belong to a dependency. Check `explorer.incomplete` for skipped or unreadable probes.
- Match each detection's `signals` to `evidence` by index. A possible match has one signal family. A likely match has two or more. Repeated ABI copies count once.
- Graph edges refer to indices in `Report.native` or the standalone graph's nodes. Each DT_NEEDED is matched against same-ABI file names and SONAMEs. External, missing and ambiguous targets may be unresolved. This is a static candidate graph.
- Size groups partition ZIP payload bytes. Engine attribution uses conventional library names. Use `old.compare(&new)` to compare framework, SDK, version and library inventories. Common ELF paths use uncompressed SHA-256. Unverified paths are reported separately.
- For a GUI, call `Inspector::default().spawn(path)?` once, poll `job.progress()` and `job.is_finished()`, then consume `job.join()`. Call `job.cancel()` or drop the handle to request cancellation. Synchronous clients can return false from the `inspect_with` callback. Checkpoints occur between read chunks, inventory batches, framework probes, DEX class batches and libraries. Parsing an individual ELF or inflating a member can delay cancellation. CLI progress goes to stderr.

## Native Library Explorer

```sh
pulse-inspect app.apk --native
pulse-inspect app.apk --native --abi arm64-v8a --library libreactnative.so
pulse-inspect app.apk --native --needs libjsi.so --abi arm64-v8a --json
```

The first command lists all packaged shared libraries. The second selects a file name in a specific ABI directory. The third returns a JSON array of direct dependents. Filters are exact, case-sensitive and combined. Use the executable path above if the CLI is outside your PATH.

Each result includes a path, ABI directory and sizes. A parsed library has an ELF architecture, bitness, byte order, ABI comparison, optional SONAME and GNU build ID, direct dependencies and minimum load-segment alignment. This alignment alone cannot establish Android page-size compatibility. Missing system libraries in the APK are normal. An invalid or skipped entry keeps its path and reason. Use [the native example](examples/native.rs) for Rust filtering.

## Use the library

Add a local dependency from a sibling project. Disable the default CLI feature to omit Clap and the JSON writer.

```toml
[dependencies]
pulse-inspect = { path = "../PulseInspect", default-features = false }
```

```rust
use pulse_inspect::{inspect, Category, Error};

fn main() -> Result<(), Error> {
    let report = inspect("app.apk")?;
    println!("{} · {} bytes", report.manifest.package, report.apk_bytes);
    for file in report.files(Category::Dex) {
        println!("{} · {} packed bytes", file.path, file.packed);
    }
    for hit in &report.detections {
        println!("{} ({:?}) {:?}", hit.technology, hit.confidence, hit.evidence);
    }
    Ok(())
}
```

Use `inspect_bytes(&bytes)` for data already in memory. The returned report owns its strings, derives `serde::Serialize` and can outlive the input. For custom budgets see [inventory.rs](examples/inventory.rs).

## Reading a report

- `schema_version` is 3. Consumers should allow additional fields and new technology IDs.
- `manifest` contains the application ID, split name, literal version name, combined version code and SDK levels. Missing values are null. Version names stored as resource references are not resolved.
- `apk_bytes` includes headers, padding and any signing block. `total` and `breakdown` count non-directory payloads. Use the same denominator when comparing packed or unpacked sizes. ABI subtotals overlap the native category.
- `entries` lists paths in lexical order. `largest(n)` ranks by packed bytes and then by path. The inventory describes filenames. Check `native` for ELF metadata and ABI mismatches. APK signatures are not verified.
- `detections` lists each technology once. A **possible** match has one marker family. A **likely** match has at least two. Each family contributes one example path, even if the same library ships for several ABIs. These are heuristics. A bundled SDK may be unused, renamed or distributed across split APKs. No matches means no recognized markers.
- `native` exposes all library inspections. Use `report.libraries(abi)` and `report.dependents(abi, soname)` to filter them.
- `components` lists component, version and source path. Multiple versions can come from the same file. The `versions` map retains individual META-INF version labels for callers of 0.1.
- Flutter SDK candidates come from matching a known engine revision against a bundled table of 62 stable Flutter tags (3.32.0 through 3.50.3). Shared revisions return multiple candidates. Dart SDK banners are reported independently. Missing or custom revisions can leave the Flutter version unknown.
- Unity labels come from UnityFS or serialized player headers. React Native detection recognizes the literal stable Kotlin ReactNativeVersion map when preserved. Hermes bytecode numbers are format revisions. Obfuscation, alternate layouts and prereleases can leave the framework version unknown.
- Kotlin Coroutines, AndroidX, Room and Compose markers describe their own components. See [validation and sample releases](VALIDATION.md).

### Supported hints

| Group | Recognized components |
| --- | --- |
| Android | Kotlin metadata, Kotlin Multiplatform, Jetpack Compose |
| Cross-platform | Flutter, React Native, Hermes, NativeScript, Qt, Python, Chaquopy |
| Games | Unity, IL2CPP, Mono, Godot, Unreal Engine, Cocos2d-x |
| Managed | .NET for Android, Xamarin.Android, .NET MAUI |
| Web | Cordova, Capacitor, Ionic, packaged web entry points |

For example, `lib/arm64-v8a/libflutter.so` together with `assets/flutter_assets/AssetManifest.bin` produces a likely Flutter match. A generic `libapp.so` alone produces none. See [detection rules](src/detect.rs).

## Scope and limits

The path API reads the file into memory. Default limits are 512 MiB of input, 200,000 ZIP records and 8 MiB for the binary manifest. Native inspection defaults to 64 MiB per member and 256 MiB in total, in lexical order. Use `Inspector { max_native_bytes: 0, ..Default::default() }` to skip ELF parsing. This also skips the Dart and Flutter engine checks.

Use `--large-native` for engine-heavy APKs. It raises the per-ELF and aggregate limits to 192 and 768 MiB, and the approximate symbol storage budget from 32 to 128 MiB. Each library gets at most one eighth of that budget. Check `symbols_truncated` on parsed libraries.

Optional version probes read up to 128 bytes per META-INF marker, 16 MiB per Unity file and 48 MiB for the Android bundle. JS probes cover up to 32 bundles and 64 MiB combined. PulseInspect examines at most 16 DEX files with a 32 MiB individual and 96 MiB combined budget. Large or unreadable optional sources may yield no version. ZIP sizes are declared values. CRC checks cover decoded data only. These budgets limit input sizes, not peak process memory.

The inspector rejects missing or unreadable binary manifests, ambiguous paths, duplicate names, incomplete directory counts, overlapping files and oversized inputs. Inspect a split APK separately. Android App Bundles, plain XML projects, decompilation and runtime inspection are outside 0.3.0.

## Development

```sh
cargo test --locked
cargo test --no-default-features --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo doc --locked --no-deps
cargo run --example inventory --no-default-features -- app.apk
```

Tests build their own ZIP containers and binary XML in memory. They require no external APKs. See [the design notes](DESIGN.md) for dependency choices and validation.
