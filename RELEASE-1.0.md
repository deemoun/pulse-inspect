# PulseInspect 1.0.0

PulseInspect inspects a single Android APK offline from Rust or the command line. It reports framework evidence, archive contents and native libraries without executing the app.

## Get started

Choose the archive for your platform below. Use arm64 for Apple Silicon or ARM Linux and x64 for Intel or AMD. Extract the archive and run `pulse-inspect --help` or `pulse-inspect.exe --help` on Windows. Compare the SHA-256 of the downloaded archive with `SHA256SUMS.txt`.

```sh
cargo install pulse-inspect --version 1.0.0 --locked
pulse-inspect app.apk --framework summary
pulse-inspect app.apk --json > report.json
```

For Rust projects, add `pulse-inspect = "1.0"` to your dependencies. [Crate](https://crates.io/crates/pulse-inspect/1.0.0) · [API documentation](https://docs.rs/pulse-inspect/1.0.0/pulse_inspect/) · [Source](https://github.com/deemoun/pulse-inspect/tree/v1.0.0)

## Highlights

- Explore what an APK contains with `--framework summary` and `--framework capabilities`. Use `--framework components` for concatenated Dart Kernel or `--framework types` for supported v60 type headers.
- Browse widget ancestry, package dependencies, JSON routes and localizations. Flutter release builds expose assets and snapshot metadata where present. These views do not reconstruct Dart source.
- Inspect Unity scene changes, typed prefab overrides, material connections, supported shader records, additional textures and animation curves. Export rectangular sprites and GLB meshes with normals, UVs and optional base-color textures.
- Open compressed native libraries through a larger input window and optionally persist Deflate checkpoints between sessions.
- Integrate with Rust desktop tools using streamed results, content-checked bookmarks and cancellable queued exports.

See [migration](https://github.com/deemoun/pulse-inspect/blob/v1.0.0/MIGRATION.md), [measurements and limits](https://github.com/deemoun/pulse-inspect/blob/v1.0.0/VALIDATION-0.9.md) and [the example](https://github.com/deemoun/pulse-inspect/blob/v1.0.0/examples/workspace.rs). Rust 1.89 is the baseline. Enable the optional Lottie feature on Rust 1.92 or later. The license is GPL-3.0-only.
