# PulseInspect 0.5.0 • Native Explorer validation

This is a local macOS ARM64 release-build measurement. All APKs stayed outside the repository and their contents were inspected offline without running the apps.

## Decoder selection

The [comparison harness](bench/decoders) took 1,000 separate 16-byte windows per mode from ELF function starts, using the low function bit to separate ARM and Thumb. Each pass decodes and formats the first instruction of each window. Numbers are mean microseconds per pass across 101 passes. The experiment measures random access including iterator setup. Sequential page timings are below.

| Mode | [Capstone 0.14](https://docs.rs/capstone/0.14.0/capstone/) | Rust alternative | Alternative µs | Size mismatches |
|---|---:|---|---:|---:|
| AArch64 | 1217.13 | [yaxpeax-arm 0.5](https://docs.rs/yaxpeax-arm/0.5.0/yaxpeax_arm/) | 37.51 | 0 |
| ARM | 201.41 | yaxpeax-arm | 98.69 | 7 |
| Thumb | 182.88 | yaxpeax-arm | 90.63 | 3 |
| x86 | 113.37 | [iced-x86 1.22](https://docs.rs/iced-x86/1.22.0/iced_x86/) | 41.30 | 0 |
| x86-64 | 145.86 | iced-x86 | 59.60 | 0 |

The ARM32 discrepancies were failed decodes in yaxpeax. Capstone decoded all sampled windows. Use Capstone for ARM32 and Thumb, plus its RV32/RV64 backend with compressed instructions. Use yaxpeax for AArch64 and iced-x86 for x86 and x86-64. Matching lengths alone cannot establish operand accuracy. RISC-V had no comparative corpus.

The existing goblin parser supplies ELF records. gimli reads DWARF units, cpp_demangle and rustc-demangle handle names. A bounded deque keeps decoded pages without a separate async runtime. Unity previews use unity-bundle-assets, texture2ddecoder and fsbex. Source maps use oxc_sourcemap.

## What the 36 items cover

| Area | Capabilities | Boundaries |
|---|---|---|
| Instructions (8) | AArch64, ARM/Thumb, x86, x86-64, RISC-V, architecture selection, syntax tokens, instruction details | Little endian only. Text, raw bytes, offset, virtual address, operand grouping and heuristic categories. No execution. Use a known instruction boundary. Stripped ARM32 files can require manual mode. |
| ELF (10) | Headers, sections, segments, function search, C++/Rust names, imports, exports, DWARF, hex view, address conversion | Only recorded symbols. DWARF provides uncompressed compilation unit names and versions. File locations cover stored PT_LOAD bytes, excluding zero-fill. |
| Frameworks (8) | Flutter engine and AOT overview, Dart snapshot features, Unity library context, IL2CPP variants, Hermes variants, texture preview, audio preview, source lookup | Related paths are suggestions. No reconstruction of Dart source or Unity scene rendering. Source positions are zero-based. |
| Integration (10) | On-demand rows, pagination, LRU cache, section streaming, bookmarks, history, cancellable workers, typed native diagnostics, benchmarks, deterministic fuzz tests | Rust API and CLI only. The host stores navigation per APK, limits outstanding workers and draws visible rows. The selected ELF is held in memory. Cancellation covers page work. |

## Results

Three fresh processes for each case, median timings from the Rust worker, no OS cache flush. Open includes reading the ZIP directory, expanding one library, parsing and demangling. Page starts at .text and requests 1,000 rows including tokenization. Hit is the mean time to retrieve the same cached page over 1,000 calls. Search averages ten absent-name scans. Baseline RSS uses a separate load-only process. Peak is the largest whole-process RSS from wait4 across three runs, including navigation, cancellation, section streaming and up to 100 DWARF units. RSS differences are estimates.

| APK and member under lib/ | Open ms | Page ms | Hit µs | Symbols | Search ms | Base MiB | Peak MiB | Instructions/rows |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| godot `arm64-v8a/libc++_shared.so` | 19.84 | 0.378 | 0.010 | 9702 | 0.0895 | 12.42 | 13.2 | 1000/1000 |
| godot `armeabi-v7a/libc++_shared.so` | 17.46 | 0.509 | 0.021 | 12794 | 0.1138 | 10.84 | 12.06 | 978/1000 |
| unity `armeabi-v7a/libunity.so` | 38.48 | 0.574 | 0.016 | 610 | 0.0041 | 20.31 | 21.5 | 989/1000 |
| godot `x86/libc++_shared.so` | 17.60 | 0.733 | 0.011 | 6606 | 0.0814 | 10.84 | 12.72 | 1000/1000 |
| godot `x86_64/libc++_shared.so` | 18.33 | 0.753 | 0.010 | 6640 | 0.081 | 11.86 | 13.66 | 1000/1000 |
| qt `arm64-v8a/libqfield_arm64-v8a.so` | 301.80 | 0.395 | 0.010 | 55009 | 1.5414 | 125.06 | 125.56 | 1000/1000 |
| godot `arm64-v8a/libgodot_android.so` | 152.53 | 0.404 | 0.011 | 1090 | 0.0103 | 109.52 | 110.02 | 1000/1000 |
| flutter `arm64-v8a/libapp.so` | 2.33 | 0.463 | 0.010 | 5 | 0.0002 | 16.88 | 17.69 | 993/1000 |
| brush `arm64-v8a/libil2cpp.so` | 115.83 | 0.375 | 0.010 | 2719 | 0.0363 | 72.2 | 72.72 | 1000/1000 |
| fixture `riscv64/libfixture.so` | 0.08 | 0.035 | 0.010 | 34 | 0.0001 | 2.56 | 2.95 | 21/21 |

- Godot ARM32 had 978 instructions and 22 mapped data rows. Forced Thumb in Ballance left 11 raw rows. LocalSend AOT left 7 raw rows. Data or unknown bytes remain visible and round-trip. A decoded row does not guarantee the bytes represent executable code.
- All measured pages and cached lookups met the 10 ms and 2 ms goals. QField had 55,009 symbols. Cycling those names to 100,000 entries took 2.2163 ms per absent-name scan, below 50 ms on this synthetic workload.
- The 100 ms open goal was missed on QField (103,890,200 bytes), Godot engine (111,155,584 bytes) and Open Brush. Incremental peak over the load-only process was below 2 MiB in this run. Total RSS exceeded 100 MiB on QField and Godot. The next optimization target is initial ZIP extraction and symbol indexing.
- The last row uses a locally compiled unsigned RV64 fixture with 21 instructions. RV32 had synthetic coverage only. Neither is a third-party RISC-V app.

## Corpus and correctness

The [inventory](VALIDATION.md) and [deep](DEEP-VALIDATION.md) suites supply 12 APKs. Two additional releases bring the total to 14. The filenames below match the verification scripts.

| Local name | Source | SHA-256 |
|---|---|---|
| rn94.apk | [Joplin 2.14.9](https://github.com/laurent22/joplin-android/releases/download/android-v2.14.9/joplin-v2.14.9.apk) | eea1d811506a57d4afd47de88fd38875377d1e68eefc62e67e1d6e55b4f13f0a |
| brushold.apk | [Open Brush 2.0.0](https://github.com/icosa-foundation/open-brush/releases/download/2.0.0/OpenBrush_Quest_2.0.0.apk) | 0b401581525d5c54917d6a04efccb72c31bc8097864b13b5263d2c9ab98447ea |

- Cross-checked 948 ELF entries from eight APKs against pyelftools including section addresses, sizes, offsets, entry points and segment counts. Godot libc++ yielded 57 AArch64 and 71 ARM32 DWARF units.
- Confirmed Joplin HBC **90** despite the local filename (36,549 functions, 1,326,968 instructions) and HBC 96 (72,150 functions, 2,576,431 instructions). All decoded byte lengths matched. HBC 89 and 93–95 used minimal fixtures.
- Open Brush covers IL2CPP 29 and 108. Fixed layouts 24 (92-byte types), 27 and 31 (36-byte methods) used fixtures. Other subversions can have different record widths.
- Checked 32×32 and 64×64 PNGs from Ballance and UltraStar Play, plus a single-stream FSB5 Vorbis preview from UltraStar Play. Logseq generated position 1:50 resolved to codemirror.js at 10:10.
- Seeded tests exercise 14,336 random/truncated decoder windows and 2,048 ELF mutations. This is deterministic regression coverage. No continuous coverage-guided fuzzing was run.

## Repeat locally

Use an absolute sample directory, Python 3.11+ with pyelftools, stable Rust and a native C toolchain. The optional local fixture needs Android SDK and a RISC-V capable clang or ZIG executable.

```sh
cargo test --locked
cargo test --no-default-features --locked
cargo build --release --locked --bin pulse-inspect --example bench_native
cargo run --release --locked --example deep -- "$DIR"
python3 scripts/verify-samples.py "$DIR" target/release/pulse-inspect
python3 scripts/verify-native.py "$DIR" target/release/pulse-inspect
python3 scripts/benchmark-deep.py "$DIR" target/release/pulse-inspect
python3 scripts/benchmark-native.py "$DIR" target/release/examples/bench_native
# Optional last argument to benchmark-native.py is the path printed by this script
sh scripts/riscv-fixture.sh
python3 bench/decoders/prepare.py "$DIR"
cargo run --release --locked --manifest-path bench/decoders/Cargo.toml -- "$DIR"
```
