# PulseInspect

A Rust library and CLI for inspecting a single Android APK. Open a local file or pass a byte slice to get a deterministic inventory, size breakdown and technology hints with supporting paths. No Java, Android SDK, network calls or app execution at runtime.

Version 0.1.0 is local development work. The package has `publish = false`. No distribution license has been selected.

## Try the CLI

From the repository root, with stable Rust and Cargo installed, run:

```sh
cargo run --release --locked -- app.apk
cargo run --release --locked -- app.apk --top 5
cargo run --release --locked -- app.apk --json > report.json
```

The executable is `target/release/pulse-inspect` on macOS and Linux, or `target\release\pulse-inspect.exe` on Windows. Text mode lists the ten largest compressed payloads by default. Use `--top 0` to hide them. JSON always contains all entries, so `--json` and `--top` are mutually exclusive. Exit codes are 0 for success, 1 for an inspection or output error and 2 for invalid arguments.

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

- `schema_version` is 1. Consumers should allow additional fields and new technology IDs.
- `manifest` contains the application ID, split name, literal version name, combined version code and SDK levels. Missing values are null. Version names stored as resource references are not resolved.
- `apk_bytes` includes headers, padding and any signing block. `total` and `breakdown` count non-directory payloads. Use the same denominator when comparing packed or unpacked sizes. ABI subtotals overlap the native category.
- `entries` lists paths in lexical order. `largest(n)` ranks by packed bytes and then by path. DEX and ABI classifications describe filenames. No ELF, DEX or signature validation is implied.
- `detections` lists each technology once. A **possible** match has one marker family. A **likely** match has at least two. Each family contributes one example path, even if the same library ships for several ABIs. These are heuristics. A bundled SDK may be unused, renamed or distributed across split APKs. No matches means no recognized markers.
- `versions` maps Compose runtime and UI marker paths to their individual version strings when readable. These are component versions.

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

The path API reads the file into memory. Default limits are 512 MiB of input, 200,000 ZIP records and 8 MiB for the binary manifest. Only the manifest and two optional version markers (128 bytes each) are decoded. Payload sizes come from the central directory. CRC checks cover the decoded data only. Corrupt optional version labels are omitted.

The inspector rejects missing or unreadable binary manifests, ambiguous paths, duplicate names, incomplete directory counts, overlapping files and oversized inputs. Inspect a split APK separately. Bundle formats, plain XML projects, decompilation and runtime inspection are outside 0.1.0.

## Development

```sh
cargo test --locked
cargo test --no-default-features --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo doc --locked --no-deps
cargo run --example inventory --no-default-features -- app.apk
```

Tests build their own ZIP containers and binary XML in memory. They require no external APKs. See [the design notes](DESIGN.md) for dependency choices and validation.
