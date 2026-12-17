# PulseInspect 0.2.0 sample validation

Tested locally on macOS ARM64. All four inputs were downloaded from public project releases and inspected as data. No application was installed or started.

| Local name | Release asset | Parsed ELF files | Version observations |
| --- | --- | ---: | --- |
| flutter.apk | [LocalSend 1.19.1 ARM64](https://github.com/localsend/localsend/releases/download/v1.19.1/LocalSend-1.19.1-android-arm64v8.apk) | 5 | Flutter SDK candidate 3.41.9, Dart SDK 3.11.5 |
| unity.apk | [Ballance 1.0.7](https://github.com/imengyu/Ballance/releases/download/v1.0.7/Ballance-1.0.7-android.apk) | 6 | Unity 2021.3.33f1c1 from data.unity3d |
| ultra.apk | [UltraStar Play 0.9.0](https://github.com/UltraStar-Deluxe/Play/releases/download/v0.9.0/UltraStarPlay-v0.9.0-Android.apk) | 5 | Unity 2022.2.4f1 from globalgamemanagers |
| rn.apk | [Joplin 3.7.12](https://github.com/laurent22/joplin-android/releases/download/android-v3.7.12/joplin-v3.7.12.apk) | 108 | React Native 0.81.6 from classes2.dex, Hermes bytecode 96 |

The Flutter candidate agrees with [LocalSend's SDK selection](https://github.com/localsend/localsend/blob/v1.19.1/.fvmrc) and the [official Flutter engine revision](https://github.com/flutter/flutter/blob/3.41.9/bin/internal/engine.version). React Native agrees with [Joplin's dependency declaration](https://github.com/laurent22/joplin/blob/android-v3.7.12/packages/app-mobile/package.json). These cross-checks are independent of the local detector.

## Repeat the checks

Save the exact APKs under the names above in a directory outside this repository. With Python 3.11+ and pyelftools 0.32 available, run from the project root:

```sh
cargo build --release --locked
python3 scripts/verify-samples.py /path/to/samples target/release/pulse-inspect
```

The script checks SHA-256 before inspection. It compares the complete library path list with Python zipfile and verifies size, class, endianness, machine, SONAME, direct dependencies, GNU build ID and minimum load alignment against ELF headers and pyelftools. It also checks the expected framework hints, versions and a reverse-dependency filter. All 124 libraries matched. This sample covers four Android ABI directories. It does not measure recognition rates across other releases.

## Refresh the optional Flutter index

Run `python3 scripts/update-flutter.py` with curl and network access. The script uses the [official Flutter release index](https://storage.googleapis.com/flutter_infra_release/releases/releases_macos.json) and engine.version from each selected Flutter tag. Review the diff and rerun the tests before adopting a new index. Normal builds and inspections use the bundled table.
