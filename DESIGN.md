# PulseInspect 0.1.0 design notes

The first release targets a read-only overview for a desktop application. Both frontends use the same owned report. The parser dependency stays behind the library entry points. The CLI adds argument handling and JSON output. There is no dependency on PulseAPK or PulseDEX.

## Existing Rust projects reviewed

| Crate | Relevance |
| --- | --- |
| [apkscope 0.2.0](https://crates.io/crates/apkscope/0.2.0) | Selected. Provides borrowed ZIP entries, binary XML, manifest attributes and configurable parser limits. Declares Rust 1.88. |
| [droidsaw-apk 2.0.0](https://crates.io/crates/droidsaw-apk/2.0.0) | Closest overlap. Its SDK inventory scans file markers. It also includes a broader analysis stack and declares Rust 1.93. |
| [apk-info 1.1.1](https://crates.io/crates/apk-info/1.1.1) | Useful for package metadata and multi-APK containers. Declares Rust 1.95. |
| [apkscan 1.0.4](https://crates.io/crates/apkscan/1.0.4) | Existing audit CLI for manifest, permissions, components and sizes. |
| [erek-pkg 0.1.0](https://crates.io/crates/erek-pkg/0.1.0) | Container and bytecode identification worth evaluating if the input scope expands. |

PulseInspect builds its own inventory, grouping and evidence rules over apkscope. Independent evidence is counted by kind. For instance, two ABI copies of one runtime and a separate asset tree give two signals rather than three. Ordering is deterministic. A generic native library is insufficient to attribute an APK to a particular framework.

## Initial 0.1.0 validation

The release binary was checked on macOS ARM64. Every non-directory path and its compressed and uncompressed sizes were compared with Python's zipfile reader.

| Package | Files | Observations |
| --- | ---: | --- |
| org.fossify.math | 1,584 | Kotlin built-ins and Compose UI and runtime labels at 1.9.2 |
| rkr.simplekeyboard.inputmethod | 494 | No recognized markers |
| org.pulse.fixture | 6 | Three native libraries, no recognized framework |

No APK files are included. See [0.2.0 validation](VALIDATION.md) for real framework APKs. The Rust 1.89 baseline is a target. The initial checks used stable Rust 1.99.1.

## 0.2.0 changes

ELF parsing uses goblin, also used by apkscope. Each library is processed independently. Program metadata is serialized into owned Rust values without loading or executing any shared object. ELF and version detection share a bounded payload reader. Flutter banner and revision matching reuse the same decompressed library.

JSON schema 2 adds native and components. Inspector gains two native budgets. For source compatibility with future settings, construct it with a struct update from Default. The application does not request a network connection. Refreshing the Flutter table is an explicit maintainer task.
