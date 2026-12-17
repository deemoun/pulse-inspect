# PulseInspect 1.0.0

PulseInspect inspects a single Android APK offline from Rust or the command line. It reports framework evidence, archive contents and native libraries without executing the app. This release is pending publication.

- Explore what an APK contains with `--framework summary` and `--framework capabilities`. Use `--framework components` for concatenated Dart Kernel or `--framework types` for supported v60 type headers.
- Browse widget ancestry, package dependencies, JSON routes and localizations. Flutter release builds expose assets and snapshot metadata where present. These views do not reconstruct Dart source.
- Inspect Unity scene changes, typed prefab overrides, material connections, supported shader records, additional textures and animation curves. Export rectangular sprites and GLB meshes with normals, UVs and optional base-color textures.
- Open compressed native libraries through a larger input window and optionally persist Deflate checkpoints between sessions.
- Integrate with Rust desktop tools using streamed results, content-checked bookmarks and cancellable queued exports.

See [migration](MIGRATION.md), [measurements and limits](VALIDATION-0.9.md) and [the example](examples/workspace.rs). Rust 1.89 is the baseline. Enable the optional Lottie feature on Rust 1.92 or later. The license is GPL-3.0-only.
