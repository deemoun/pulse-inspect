# PulseInspect

A Rust library and CLI for inspecting a single Android APK. Open a local file or pass a byte slice to get a deterministic inventory, size breakdown and technology hints with supporting paths. No Java, Android SDK, network calls or app execution at runtime.

Version 0.2.0 is local development work. The package has `publish = false`. No distribution license has been selected.

## Try the CLI

From the repository root, with stable Rust and Cargo installed, run:

```sh
cargo run --release --locked -- app.apk
cargo run --release --locked -- app.apk --top 5
cargo run --release --locked -- app.apk --json > report.json
```

The executable is `target/release/pulse-inspect` on macOS and Linux, or `target\release\pulse-inspect.exe` on Windows. Text mode lists the ten largest compressed payloads by default. Use `--top 0` to hide them. The default JSON report contains all entries, so `--json` and `--top` are mutually exclusive. Exit codes are 0 for success, 1 for an inspection or output error and 2 for invalid arguments.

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

- `schema_version` is 2. Consumers should allow additional fields and new technology IDs.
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
| Android | Kotlin metadata, Jetpack Compose |
| Cross-platform | Flutter, React Native, Hermes |
| Games | Unity, IL2CPP, Mono, Godot |
| Managed | .NET for Android, Xamarin.Android, .NET MAUI |
| Web | Cordova, Capacitor, packaged web entry points |

For example, `lib/arm64-v8a/libflutter.so` together with `assets/flutter_assets/AssetManifest.bin` produces a likely Flutter match. A generic `libapp.so` alone produces none. See [detection rules](src/detect.rs).

## Scope and limits

The path API reads the file into memory. Default limits are 512 MiB of input, 200,000 ZIP records and 8 MiB for the binary manifest. Native inspection defaults to 64 MiB per member and 256 MiB in total, in lexical order. Use `Inspector { max_native_bytes: 0, ..Default::default() }` to skip ELF parsing. This also skips the Dart and Flutter engine checks.

Optional version probes read up to 128 bytes per META-INF marker, 16 MiB per Unity file and 48 MiB for the Android bundle. With React Native markers present, PulseInspect examines at most 16 DEX files with a 32 MiB individual and 96 MiB combined budget. Large or unreadable optional sources may yield no version. ZIP sizes are declared values. CRC checks cover decoded data only. These budgets limit input sizes, not peak process memory.

The inspector rejects missing or unreadable binary manifests, ambiguous paths, duplicate names, incomplete directory counts, overlapping files and oversized inputs. Inspect a split APK separately. Bundle formats, plain XML projects, decompilation and runtime inspection are outside 0.2.0.

## Development

```sh
cargo test --locked
cargo test --no-default-features --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo doc --locked --no-deps
cargo run --example inventory --no-default-features -- app.apk
```

Tests build their own ZIP containers and binary XML in memory. They require no external APKs. See [the design notes](DESIGN.md) for dependency choices and validation.
