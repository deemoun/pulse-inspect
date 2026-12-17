use pulse_inspect::{Category, Confidence, Error, Inspector, Technology as T, inspect_bytes};
use std::io::{Cursor, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

// A self-contained binary XML document: <manifest package="dev.pulse.demo"/>.
// No Android SDK, third-party APK or signing key is needed for the tests.
fn manifest() -> Vec<u8> {
    fn words(v: &mut Vec<u8>, values: &[u32]) {
        for w in values {
            v.extend(w.to_le_bytes());
        }
    }
    let mut strings = vec![];
    let mut offsets = vec![];
    for s in ["manifest", "package", "dev.pulse.demo"] {
        offsets.push(strings.len() as u32);
        strings.extend([s.len() as u8, s.len() as u8]);
        strings.extend(s.as_bytes());
        strings.push(0);
    }
    while strings.len() % 4 != 0 {
        strings.push(0)
    }
    let pool = 40 + strings.len() as u32;
    let mut bytes = vec![];
    let none = u32::MAX;
    words(
        &mut bytes,
        &[
            0x80003,
            8 + pool + 56 + 24,
            0x1c0001,
            pool,
            3,
            0,
            0x100,
            40,
            0,
        ],
    );
    words(&mut bytes, &offsets);
    bytes.extend(strings);
    words(
        &mut bytes,
        &[
            0x100102, 56, 1, none, none, 0, 0x140014, 1, 0, none, 1, 2, 0x03000008, 2,
        ],
    );
    words(&mut bytes, &[0x100103, 24, 1, none, none, 0]);
    bytes
}
fn archive(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(vec![]));
    for (name, bytes) in files {
        let options =
            SimpleFileOptions::default().compression_method(if name.starts_with("assets/") {
                CompressionMethod::Deflated
            } else {
                CompressionMethod::Stored
            });
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}
fn apk(paths: &[&str]) -> Vec<u8> {
    let m = manifest();
    let mut files = vec![("AndroidManifest.xml", m.as_slice())];
    files.extend(paths.iter().map(|p| (*p, &b"data"[..])));
    archive(&files)
}
#[test]
fn mixed_stack_and_independent_signals() {
    let r = inspect_bytes(&apk(&[
        "lib/x86/libflutter.so",
        "lib/arm64-v8a/libflutter.so",
        "assets/flutter_assets/AssetManifest.bin",
        "assets/index.android.bundle",
        "lib/arm64-v8a/libreactnative.so",
        "lib/arm64-v8a/libhermes.so",
    ]))
    .unwrap();
    assert_eq!(r.manifest.package, "dev.pulse.demo");
    assert_eq!(r.abis["arm64-v8a"].files, 3);
    assert_eq!(r.detections.len(), 3);
    for (tech, strength) in [
        (T::Flutter, Confidence::Likely),
        (T::ReactNative, Confidence::Likely),
        (T::Hermes, Confidence::Possible),
    ] {
        let d = r.detections.iter().find(|d| d.technology == tech).unwrap();
        assert_eq!(d.confidence, strength);
        assert!(
            d.evidence
                .iter()
                .all(|p| r.entries.iter().any(|e| e.path == *p))
        );
    }
}
#[test]
fn multiple_abis_do_not_promote_one_marker() {
    let a = inspect_bytes(&apk(&[
        "lib/x86/libflutter.so",
        "lib/arm64-v8a/libflutter.so",
    ]))
    .unwrap();
    let b = inspect_bytes(&apk(&[
        "lib/arm64-v8a/libflutter.so",
        "lib/x86/libflutter.so",
    ]))
    .unwrap();
    assert_eq!(a, b);
    assert_eq!(a.detections[0].confidence, Confidence::Possible);
    assert_eq!(a.detections[0].evidence, ["lib/arm64-v8a/libflutter.so"]);
}
#[test]
fn no_guess_from_generic_names() {
    let r = inspect_bytes(&apk(&[
        "lib/x86/libapp.so",
        "assets/docs/libflutter.so",
        "lib/x86/sub/libunity.so",
        "classes.dex",
        "assets/page.js",
        "assets/flutter_assets_fake/file",
    ]))
    .unwrap();
    assert!(r.detections.is_empty());
}
#[test]
fn technology_table() {
    for (path, tech) in [
        ("lib/x86/libunity.so", T::Unity),
        ("lib/arm64-v8a/libil2cpp.so", T::Il2Cpp),
        ("lib/x86/libmonosgen-2.0.so", T::Mono),
        ("assemblies/assemblies.blob", T::DotNet),
        ("assemblies/Mono.Android.dll", T::Xamarin),
        ("assemblies/Microsoft.Maui.dll", T::Maui),
        ("assets/www/cordova.js", T::Cordova),
        ("assets/capacitor.config.json", T::Capacitor),
        ("assets/public/index.html", T::Web),
        ("assets/project.binary", T::Godot),
        ("kotlin/kotlin.kotlin_builtins", T::Kotlin),
        ("META-INF/foo.kotlin_module", T::Kotlin),
    ] {
        let r = inspect_bytes(&apk(&[path])).unwrap();
        assert!(r.detections.iter().any(|d| d.technology == tech), "{path}");
    }
}
#[test]
fn version_labels_are_bounded_and_checked() {
    let runtime = "META-INF/androidx.compose.runtime_runtime.version";
    let ui = "META-INF/androidx.compose.ui_ui.version";
    let bytes = archive(&[
        ("AndroidManifest.xml", &manifest()),
        (runtime, b"1.9.2\n"),
        (ui, &[b'9'; 129]),
    ]);
    let r = inspect_bytes(&bytes).unwrap();
    assert_eq!(r.versions[runtime], "1.9.2");
    assert!(!r.versions.contains_key(ui));
    assert_eq!(r.detections[0].technology, T::Compose);
}
#[test]
fn categories_and_sizes() {
    let r = inspect_bytes(&apk(&[
        "classes.dex",
        "classes2.dex",
        "classes10.dex",
        "classes1.dex",
        "classes02.dex",
        "assets/classes.dex",
        "resources.arsc",
        "res/layout/main.xml",
        "META-INF/X",
        "lib/x86/test.so",
    ]))
    .unwrap();
    assert_eq!(r.files(Category::Dex).count(), 3);
    assert_eq!(r.breakdown[&Category::Resources].files, 2);
    assert_eq!(r.total.files, 11);
    assert_eq!(r.total.unpacked, manifest().len() as u64 + 40);
    assert_eq!(
        r.total.packed,
        r.breakdown.values().map(|v| v.packed).sum::<u64>()
    );
    assert_eq!(r.largest(1)[0].path, "AndroidManifest.xml");
    assert!(r.largest(0).is_empty());
}
#[test]
fn reject_bad_containers() {
    for bad in [
        vec![],
        b"not zip".to_vec(),
        archive(&[("classes.dex", b"123")]),
        archive(&[("AndroidManifest.xml", b"<manifest/>")]),
        apk(&["../file"]),
        apk(&["assets/a//b"]),
    ] {
        assert!(inspect_bytes(&bad).is_err());
    }
}
#[test]
fn reject_truncation_crc_and_duplicate_names() {
    let mut bytes = apk(&["a.dat", "b.dat"]);
    assert!(inspect_bytes(&bytes[..bytes.len() - 9]).is_err());
    let offset = bytes
        .windows(14)
        .position(|w| w == b"dev.pulse.demo")
        .unwrap();
    bytes[offset] = b'x';
    assert!(matches!(inspect_bytes(&bytes), Err(Error::Invalid(_))));
    bytes[offset] = b'd';
    while let Some(i) = bytes.windows(5).position(|w| w == b"b.dat") {
        bytes[i] = b'a';
    }
    assert!(matches!(inspect_bytes(&bytes), Err(Error::InvalidEntry(_))));
}
#[test]
fn limits_work_for_files_and_slices() {
    let bytes = apk(&["classes.dex"]);
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("demo.apk");
    std::fs::write(&file, &bytes).unwrap();
    assert_eq!(
        pulse_inspect::inspect(&file).unwrap(),
        inspect_bytes(&bytes).unwrap()
    );
    for limits in [
        Inspector {
            max_bytes: 1,
            ..Default::default()
        },
        Inspector {
            max_entries: 1,
            ..Default::default()
        },
        Inspector {
            max_manifest_bytes: 4,
            ..Default::default()
        },
    ] {
        assert!(limits.inspect_bytes(&bytes).is_err());
        assert!(limits.inspect(&file).is_err());
    }
}
#[cfg(feature = "cli")]
#[test]
fn cli_json_text_and_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("пример app.apk");
    let bytes = apk(&["assets/www/cordova.js", "classes.dex"]);
    std::fs::write(&path, &bytes).unwrap();
    let cli = || std::process::Command::new(env!("CARGO_BIN_EXE_pulse-inspect"));
    let json = cli().arg(&path).arg("--json").output().unwrap();
    assert!(json.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&json.stdout).unwrap(),
        serde_json::to_value(inspect_bytes(&bytes).unwrap()).unwrap()
    );
    let text = cli().arg("--top").arg("0").arg(&path).output().unwrap();
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("Cordova") && !text.contains("Largest files"));
    let conflict = cli()
        .args(["--top", "2", "--json"])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(conflict.status.code(), Some(2));
    std::fs::write(&path, b"corrupt").unwrap();
    let bad = cli().arg(&path).output().unwrap();
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty());
    assert!(!bad.stderr.is_empty());
}

#[test]
fn incomplete_directory_is_not_a_complete_report() {
    let mut bytes = apk(&["classes.dex"]);
    let at = bytes.windows(4).rposition(|w| w == b"PK\x05\x06").unwrap();
    bytes[at + 10..at + 12].copy_from_slice(&3u16.to_le_bytes());
    assert!(inspect_bytes(&bytes).is_err());
}
#[test]
fn handles_a_deflated_binary_manifest_and_no_dex() {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    writer
        .start_file(
            "AndroidManifest.xml",
            SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
        )
        .unwrap();
    writer.write_all(&manifest()).unwrap();
    let r = inspect_bytes(&writer.finish().unwrap().into_inner()).unwrap();
    assert_eq!(r.manifest.package, "dev.pulse.demo");
    assert_eq!(r.files(Category::Dex).count(), 0);
}

// Minimal ELF64 ET_DYN with one PT_LOAD and no section table.
fn arm64() -> Vec<u8> {
    let mut b = vec![0u8; 120];
    b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    b[16] = 3;
    b[18] = 183;
    b[20] = 1;
    b[32] = 64;
    b[52] = 64;
    b[54] = 56;
    b[56] = 1;
    b[64] = 1;
    b[68] = 5;
    b[96] = 120;
    b[104] = 120;
    b[113] = 64;
    b
}
#[test]
fn native_inventory_separates_bad_members_and_mismatched_abis() {
    use pulse_inspect::NativeInspection;
    let elf = arm64();
    let bytes = archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("lib/x86/liba.so", &elf),
        ("lib/arm64-v8a/libb.so", &elf),
        ("lib/arm64-v8a/libbad.so", b"bad"),
    ]);
    let r = inspect_bytes(&bytes).unwrap();
    assert_eq!(r.native.len(), 3);
    let info = r.libraries("arm64-v8a").next().unwrap().elf().unwrap();
    assert_eq!(
        (
            info.bits,
            info.machine,
            info.abi_matches,
            info.min_load_alignment
        ),
        (64, 183, Some(true), 16384)
    );
    assert_eq!(
        r.libraries("x86")
            .next()
            .unwrap()
            .elf()
            .unwrap()
            .abi_matches,
        Some(false)
    );
    assert!(matches!(
        r.native[1].inspection,
        NativeInspection::Invalid { .. }
    ));
    assert_eq!(r.dependents("x86", "libc.so").count(), 0);
    let limited = Inspector {
        max_native_bytes: 120,
        ..Default::default()
    }
    .inspect_bytes(&bytes)
    .unwrap();
    assert!(limited.native[0].elf().is_some());
    assert!(matches!(
        limited.native[2].inspection,
        NativeInspection::Skipped { .. }
    ));
    let small = Inspector {
        max_library_bytes: 119,
        ..Default::default()
    }
    .inspect_bytes(&bytes)
    .unwrap();
    assert!(matches!(
        small.native[0].inspection,
        NativeInspection::Skipped { .. }
    ));
}
#[test]
fn hermes_header_corroborates_runtime_without_guessing_rn_version() {
    let mut hbc = vec![0u8; 128];
    hbc[..8].copy_from_slice(&0x1F1903C103BC1FC6u64.to_le_bytes());
    hbc[8] = 96;
    hbc[32] = 128;
    let r = inspect_bytes(&archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("lib/arm64-v8a/libhermes.so", &arm64()),
        ("assets/index.android.bundle", &hbc),
    ]))
    .unwrap();
    let hermes = r
        .detections
        .iter()
        .find(|h| h.technology == T::Hermes)
        .unwrap();
    assert_eq!(hermes.confidence, Confidence::Likely);
    assert_eq!(r.components.len(), 1);
    assert_eq!(r.components[0].component, "Hermes bytecode");
    assert_eq!(r.components[0].version, "96");
}
#[test]
fn flutter_versions_keep_both_sources_of_information() {
    let mut elf = arm64();
    elf.extend(b"\x003.11.5 (stable) (date) on \"android_arm64\"\x0042d3d75a56efe1a2e9902f52dc8006099c45d937\x00");
    let path = "lib/arm64-v8a/libflutter.so";
    let r = inspect_bytes(&archive(&[
        ("AndroidManifest.xml", &manifest()),
        (path, &elf),
    ]))
    .unwrap();
    assert_eq!(r.components.len(), 3);
    assert!(r.components.iter().all(|v| v.source == path));
    assert!(r.components.iter().any(|v| v.version == "3.41.9"));
    assert!(r.components.iter().any(|v| v.version == "3.11.5"));
}
#[cfg(feature = "cli")]
#[test]
fn native_cli_filters() {
    use std::process::Command;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.apk");
    let elf = arm64();
    std::fs::write(
        &path,
        archive(&[
            ("AndroidManifest.xml", &manifest()),
            ("lib/x86/liba.so", &elf),
            ("lib/arm64-v8a/liba.so", &elf),
        ]),
    )
    .unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_pulse-inspect"))
            .arg(&path)
            .args(args)
            .output()
            .unwrap()
    };
    let output = run(&[
        "--native",
        "--json",
        "--abi",
        "arm64-v8a",
        "--library",
        "liba.so",
    ]);
    assert!(output.status.success());
    let v: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(v.as_array().unwrap().len(), 1);
    assert_eq!(v[0]["inspection"]["architecture"], "AArch64");
    assert!(
        String::from_utf8(run(&["--native", "--abi", "x86"]).stdout)
            .unwrap()
            .contains("MISMATCH")
    );
    assert_eq!(run(&["--abi", "x86"]).status.code(), Some(2));
    assert_eq!(run(&["--native", "--top", "1"]).status.code(), Some(2));
}
#[test]
fn additional_markers_and_evidence() {
    for (path, t) in [
        (
            "META-INF/kotlin-project-structure-metadata.json",
            T::KotlinMultiplatform,
        ),
        ("assets/www/ionic.js", T::Ionic),
        ("lib/x86/libUE4.so", T::Unreal),
        ("lib/x86/libcocos2dcpp.so", T::Cocos2dX),
        ("lib/x86/libQt6Core_x86.so", T::Qt),
        ("lib/x86/libNativeScript.so", T::NativeScript),
        ("lib/x86/libpython3.11.so", T::Python),
        ("assets/chaquopy/stdlib-common.zip", T::Chaquopy),
        ("assemblies/Xamarin.Forms.Core.dll", T::Xamarin),
        ("assemblies/arm64-v8a/Microsoft.Maui.dll", T::Maui),
    ] {
        let r = inspect_bytes(&apk(&[path])).unwrap();
        let d = r.detections.iter().find(|d| d.technology == t).unwrap();
        assert_eq!(d.evidence, [path]);
        assert_eq!(d.signals.len(), 1);
    }
    let r = inspect_bytes(&apk(&[
        "lib/x86/libQt6Core_x86.so",
        "lib/arm64-v8a/libQt6Core_arm64-v8a.so",
        "META-INF/x.kotlin_module",
    ]))
    .unwrap();
    assert!(
        !r.detections
            .iter()
            .any(|d| d.technology == T::KotlinMultiplatform)
    );
    assert_eq!(
        r.detections
            .iter()
            .find(|d| d.technology == T::Qt)
            .unwrap()
            .confidence,
        Confidence::Possible
    );
}
#[test]
fn framework_groups_and_sizes() {
    let r = inspect_bytes(&apk(&[
        "assets/flutter_assets/packages/icons/a.ttf",
        "assets/flutter_assets/kernel_blob.bin",
        "assets/bin/Data/Managed/Metadata/global-metadata.dat",
        "assets/bin/Data/test.resource",
        "lib/x86/libil2cpp.so",
        "lib/x86/libunity.so",
        "classes.dex",
        "firebase-core.properties",
    ]))
    .unwrap();
    let x = &r.explorer;
    assert!(x.packages.contains("icons"));
    assert_eq!(x.fonts.len(), 1);
    assert_eq!(x.dart_payloads.len(), 1);
    assert!(x.unity_backends.contains("IL2CPP"));
    assert_eq!(x.unity_metadata.len(), 1);
    assert_eq!(x.unity_resources.len(), 1);
    assert!(x.sdks.contains_key("Firebase"));
    assert_eq!(x.incomplete, ["classes.dex"]);
    assert_eq!(
        r.sizes.values().map(|s| s.packed).sum::<u64>(),
        r.total.packed
    );
    assert_eq!(r.sizes[&pulse_inspect::SizeGroup::Code].files, 2);
    assert_eq!(r.sizes[&pulse_inspect::SizeGroup::Engine].files, 2);
}
#[test]
fn bundle_formats_and_preview() {
    let js = format!("__d(foo);__r(0);{}", "алфавит".repeat(900));
    let r = inspect_bytes(&archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("assets/index.android.bundle", js.as_bytes()),
        ("assets/other.bundle", &[0xff]),
        ("assets/public/index.html", b"<ion-app>"),
        ("assets/www/ionic.js", b"abc"),
    ]))
    .unwrap();
    assert_eq!(
        r.explorer.bundles["assets/index.android.bundle"],
        "Metro JavaScript"
    );
    assert_eq!(r.explorer.bundles["assets/other.bundle"], "Unknown");
    let preview = &r.explorer.js_previews["assets/index.android.bundle"];
    assert!(js.starts_with(preview) && preview.len() <= 4096);
    assert_eq!(
        r.detections
            .iter()
            .find(|d| d.technology == T::Ionic)
            .unwrap()
            .confidence,
        Confidence::Likely
    );
}
#[test]
fn compare_hashes_and_labels() {
    let mut data = arm64();
    let a = inspect_bytes(&archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("lib/x86/liba.so", &data),
        ("lib/x86/libb.so", b"oops"),
        ("sentry.properties", b"1"),
    ]))
    .unwrap();
    data.push(1);
    let b = inspect_bytes(&archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("lib/x86/liba.so", &data),
        ("lib/x86/libb.so", b"oops"),
        ("assets/project.binary", b"1"),
    ]))
    .unwrap();
    let diff = a.compare(&b);
    assert_eq!(diff.changed_libraries, ["lib/x86/liba.so"]);
    assert_eq!(diff.unverified_libraries, ["lib/x86/libb.so"]);
    assert!(diff.added.contains("Framework: Godot"));
    assert!(diff.removed.contains("SDK: Sentry"));
    assert!(a.compare(&a).changed_libraries.is_empty());
}
#[test]
fn cancellation_and_background() {
    use pulse_inspect::Progress;
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), apk(&["lib/x86/liba.so"])).unwrap();
    let i = Inspector::default();
    for stop in [
        Progress::Reading(0, 0),
        Progress::Inventory(0, 2),
        Progress::Frameworks(0, 2),
        Progress::Native(0, 1),
        Progress::Summarizing,
    ] {
        assert!(
            matches!(
                i.inspect_with(file.path(), |p| p != stop),
                Err(Error::Cancelled)
            ),
            "{stop:?}"
        );
    }
    let job = i.spawn(file.path()).unwrap();
    assert_eq!(job.join().unwrap(), i.inspect(file.path()).unwrap());
}
#[cfg(feature = "cli")]
#[test]
fn new_cli_views() {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), apk(&["assets/index.android.bundle"])).unwrap();
    for args in [
        vec!["--explore"],
        vec!["--sizes"],
        vec!["--graph"],
        vec!["--compare", file.path().to_str().unwrap()],
        vec!["--native", "--symbols"],
    ] {
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_pulse-inspect"))
            .arg(file.path())
            .args(args)
            .args(["--json", "--progress"])
            .output()
            .unwrap();
        assert!(out.status.success());
        assert!(!out.stderr.is_empty());
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap();
    }
}
#[test]
fn full_js_and_assembly_store() {
    let js = "x".repeat(7000);
    let data = archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("assets/app.jsbundle", js.as_bytes()),
        (
            "assemblies/assemblies.manifest",
            b"1 Microsoft.Maui\n2 Microsoft.Maui.Controls\n",
        ),
    ]);
    let r = Inspector {
        js_preview_bytes: 8192,
        ..Default::default()
    }
    .inspect_bytes(&data)
    .unwrap();
    assert_eq!(r.explorer.js_previews["assets/app.jsbundle"], js);
    assert!(
        r.detections
            .iter()
            .any(|d| d.technology == T::Maui && d.confidence == Confidence::Likely)
    );
    assert!(
        Inspector {
            js_preview_bytes: 0,
            ..Default::default()
        }
        .inspect_bytes(&data)
        .unwrap()
        .explorer
        .js_previews
        .is_empty()
    );
}
#[test]
fn lazy_search_cache_export_and_parallel() {
    use pulse_inspect::deep::{Budget, Session};
    let raw = archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("assets/a.json", br#"{"message":"hello"}"#),
        ("assets/b.txt", b"hello"),
        ("assets/bad.dll", b"MZ"),
    ]);
    let s = Session::new(&raw, Budget::default()).unwrap();
    assert_eq!(
        s.children("assets/").unwrap(),
        ["assets/a.json", "assets/b.txt", "assets/bad.dll"]
    );
    let a = s.open("assets/a.json").unwrap();
    assert!(std::sync::Arc::ptr_eq(
        &a,
        &s.open("assets/a.json").unwrap()
    ));
    let paths = ["assets/a.json", "assets/b.txt", "assets/bad.dll"];
    let matches = s.search(&paths, "HELLO", 5);
    assert_eq!(matches.len(), 3);
    assert_eq!(s.search_all("hello", 5), matches);
    assert!(matches["assets/bad.dll"].is_err());
    let count = std::sync::atomic::AtomicUsize::new(0);
    s.parallel(&paths, |_, r| {
        if r.is_ok() {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    });
    assert_eq!(count.into_inner(), 2);
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("new");
    s.export(paths[1], &dest).unwrap();
    assert!(s.export(paths[0], &dest).is_err());
    assert_eq!(std::fs::read(dest).unwrap(), b"hello");
    assert!(s.read("assets/../x").is_err());
    let small = Session::new(
        &raw,
        Budget {
            member: 3,
            ..Default::default()
        },
    )
    .unwrap();
    assert!(small.open(paths[1]).is_err());
}
#[test]
fn codec_font_and_manifest_links() {
    let data = archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("AssetManifest.bin", &[13, 1, 7, 1, b'a', 12, 1, 7, 1, b'b']),
        ("AssetManifest.json", br#"{"a":["b"]}"#),
        (
            "FontManifest.json",
            br#"[{"family":"MyFont","fonts":[{"asset":"f.ttf","weight":700}]}]"#,
        ),
        ("bad/AssetManifest.bin", &[13, 255, 1]),
    ]);
    let s = pulse_inspect::deep::Session::new(&data, Default::default()).unwrap();
    for p in ["AssetManifest.bin", "AssetManifest.json"] {
        assert_eq!(
            s.open(p).unwrap().items[0].links,
            ["assets/flutter_assets/b"]
        );
    }
    assert_eq!(
        s.open("FontManifest.json").unwrap().items[0].links,
        ["assets/flutter_assets/f.ttf"]
    );
    assert!(s.open("bad/AssetManifest.bin").is_err());
}
#[test]
#[cfg(feature = "react")]
fn metro_maps_and_malformed_members() {
    let data=archive(&[("AndroidManifest.xml",&manifest()),("a.map",br#"{"version":3,"sources":["foo.ts"],"sourcesContent":["x"]}"#),("b.map",br#"{"version":3,"sections":[{"offset":{"line":0,"column":3},"map":{"version":3,"sources":["foo.ts"]}}]}"#),("a.js",b"__d(function(){return 1},42,[]);"),("bad.bundle",b"\xe5\xd1\x0b\xfb"),("kernel_blob.bin",b"asdf"),("level0",b"bad"),("test",b"UnityFS\0")]);
    let s = pulse_inspect::deep::Session::new(&data, Default::default()).unwrap();
    for p in ["a.map", "b.map"] {
        assert_eq!(s.open(p).unwrap().items[0].name, "foo.ts");
    }
    let js = s.open("a.js").unwrap();
    assert_eq!(js.items[0].name, "42");
    assert!(js.items[1].fields.as_str().unwrap().contains("return 1;"));
    for p in ["bad.bundle", "kernel_blob.bin", "level0", "test"] {
        assert!(s.open(p).is_err(), "{p}");
    }
}
#[test]
fn il2cpp_class_method_links() {
    for version in [24, 27, 29, 31] {
        let mut b = vec![0; 512];
        for (p, n) in [
            (0, 0xfab11bafu32),
            (4, version),
            (24, 192),
            (28, 14),
            (48, 256),
            (52, if version == 31 { 36 } else { 32 }),
            (160, 300),
            (164, if version == 24 { 92 } else { 88 }),
            (168, 400),
            (172, 40),
            (256, 4),
            (300, 2),
            (400, 0),
            (412, 1),
        ] {
            b[p..p + 4].copy_from_slice(&n.to_le_bytes());
        }
        b[192..198].copy_from_slice(b"A\0B\0C\0");
        let data = archive(&[
            ("AndroidManifest.xml", &manifest()),
            ("global-metadata.dat", &b),
        ]);
        let s = pulse_inspect::deep::Session::new(&data, Default::default()).unwrap();
        let doc = s.open("global-metadata.dat").unwrap();
        assert_eq!(doc.items[3].name, "C");
        assert_eq!(doc.resolve(&doc.items[3].links[0]).unwrap().name, "B");
    }
}
#[test]
#[cfg(feature = "react")]
fn hbc_reads_small_function_and_rejects_truncation() {
    for version in [89, 90, 93, 94, 95, 96] {
        let mut b = vec![0; 150];
        b[..8].copy_from_slice(&0x1F1903C103BC1FC6u64.to_le_bytes());
        b[8] = version;
        b[32] = 150;
        b[40] = 1;
        b[52] = 1;
        b[60] = 1;
        b[128] = 149;
        b[132] = 1;
        b[147] = 1;
        b[148] = b'x';
        let raw = archive(&[
            ("AndroidManifest.xml", &manifest()),
            ("a.bundle", &b),
            ("bad.bundle", &b[..146]),
        ]);
        let s = pulse_inspect::deep::Session::new(&raw, Default::default()).unwrap();
        let doc = s.open("a.bundle").unwrap();
        assert_eq!(doc.resolve("#string:0").unwrap().name, "x");
        assert_eq!(
            s.disassemble("a.bundle", 0).unwrap().items[0].name,
            "Unreachable"
        );
        assert!(s.disassemble("a.bundle", 1).is_err());
        assert!(s.open("bad.bundle").is_err());
    }
}
#[test]
fn catalog_navigation_cache_and_archive_limits() {
    use pulse_inspect::deep::*;
    let jar = archive(&[("res/readme.txt", b"hello Pulse"), ("same", b"ab")]);
    let outer = archive(&[("nested.jar", &jar)]);
    let bad = archive(&[("../escape", b"no")]);
    let data = archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("assets/a.zip", &outer),
        ("bad.jar", &bad),
        ("a.txt", b"abc"),
        ("b.txt", b"accd"),
    ]);
    let s = Session::new(&data, Default::default()).unwrap();
    let mount = "assets/a.zip!/nested.jar!/";
    let path = format!("{mount}res/readme.txt");
    assert_eq!(
        s.children(&format!("{mount}res/")).unwrap(),
        [path.as_str()]
    );
    assert!(s.open("bad.jar").is_err());
    assert!(s.read("bad.jar!/../escape").is_err());
    assert_eq!(s.changes("a.txt", "b.txt").unwrap(), vec![1..2, 3..4]);
    let doc = s.open("assets/a.zip!/nested.jar").unwrap();
    let target = s.follow(&doc, &path).unwrap();
    let ctrl = Control::default();
    let mut events = vec![];
    let mut cache = s
        .index(&[&path, "a.txt", "b.txt"], 2, 1 << 20, &ctrl, |step, _| {
            events.push(step.completed)
        })
        .unwrap();
    assert_eq!(events, [1, 2, 3]);
    assert_eq!(cache.search("pULse", 1)[0].target.path, path);
    cache.workspace.tabs.push(target.clone());
    cache.workspace.bookmarks.insert(target.clone());
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("index");
    cache.save(&file, &data).unwrap();
    assert!(Catalog::restore(&file, b"another", 1 << 20).is_err());
    assert!(Catalog::restore(&file, &data, 5).is_err());
    let loaded = Catalog::restore(&file, &data, 1 << 20).unwrap();
    assert!(loaded.workspace.bookmarks.contains(&target));
    assert_eq!(loaded.workspace.tabs[0], target);
    let dest = dir.path().join("selected");
    let exported = s
        .export_selected(&[&path, "a.txt"], &dest, &ctrl, |_| {})
        .unwrap();
    assert_eq!(std::fs::read(&exported[0]).unwrap(), b"hello Pulse");
    assert!(s.export_selected(&[&path], &dest, &ctrl, |_| {}).is_err());
    assert!(
        !s.index(&["a.txt"], 1, 1, &ctrl, |_, _| {})
            .unwrap()
            .warnings
            .is_empty()
    );
    assert!(
        s.index(&["a.txt", "b.txt"], 1, 2048, &ctrl, |_, _| ctrl.cancel())
            .is_err()
    );
    assert!(
        s.export_selected(&[], &dir.path().join("cancelled"), &ctrl, |_| {})
            .is_err()
    );
}
#[test]
fn flutter_translations_and_module_bytes() {
    use pulse_inspect::deep::*;
    let path = "assets/flutter_assets/l10n/app_ru.arb";
    let data = archive(&[
        ("AndroidManifest.xml", &manifest()),
        (path, br#"{"@title":{},"title":"Test"}"#),
        ("assets/flutter_assets/packages/p/icon.png", b"x"),
        ("app.js", b"__d(function(){},7,[]);"),
        (
            "app.js.map",
            br#"{"version":3,"sources":["index.ts"],"names":[],"mappings":"AAAA"}"#,
        ),
    ]);
    let s = Session::new(&data, Default::default()).unwrap();
    assert!(s.flutter_tree().packages.contains_key("p"));
    assert_eq!(s.flutter_tree().locales["ru"], [path]);
    assert_eq!(s.translations(path).unwrap().len(), 1);
    #[cfg(feature = "react")]
    {
        let (code, source) = s.module("app.js", "7", Some("app.js.map")).unwrap();
        assert!(code.starts_with("__d("));
        assert_eq!(source.unwrap().source, "index.ts");
        assert!(s.module("app.js", "99", None).is_err());
    }
}
#[test]
#[cfg(feature = "media")]
fn previews_audio_xml_svg_and_binary() {
    use pulse_inspect::deep::*;
    let mut wav = b"RIFF".to_vec();
    wav.extend(40u32.to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1, 0, 1, 0]);
    wav.extend(8000u32.to_le_bytes());
    wav.extend(16000u32.to_le_bytes());
    wav.extend([2, 0, 16, 0]);
    wav.extend(b"data");
    wav.extend(4u32.to_le_bytes());
    wav.extend([0, 0, 1, 0]);
    let b=archive(&[("AndroidManifest.xml",&manifest()),("clip.wav",&wav),("vector.svg",br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><circle r="4"/></svg>"#),("doc.xml",b"<x/>"),("bad.xml",b"<"),("bad.ttf",b"")]);
    let s = Session::new(&b, Default::default()).unwrap();
    assert!(matches!(s.preview("doc.xml"), Ok(Preview::Text(_))));
    assert!(s.preview("bad.xml").is_err());
    assert!(s.preview("bad.ttf").is_err());
    assert!(matches!(
        s.preview("AndroidManifest.xml"),
        Ok(Preview::Text(t)) if t.contains("dev.pulse.demo")
    ));
    assert!(matches!(s.preview("vector.svg"), Ok(Preview::Png(_))));
    assert!(
        matches!(s.preview("clip.wav"),Ok(Preview::Audio{rate:8000,channels:1,samples}) if samples.len()==2)
    );
}
#[test]
#[cfg(feature = "native")]
fn paged_rejects_large_and_cancelled_members() {
    use pulse_inspect::code::*;
    let f = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(f.path(), archive(&[("a.so", b"12345")])).unwrap();
    assert!(matches!(
        PagedElf::open(f.path(), "a.so", 4, |_, _| true),
        Err(Diagnostic::Limit)
    ));
    assert!(matches!(
        PagedElf::open(f.path(), "a.so", 8, |_, _| false),
        Err(Diagnostic::Cancelled)
    ));
    assert!(matches!(
        PagedElf::open(f.path(), "a.so", 8, |_, _| true),
        Err(Diagnostic::Invalid)
    ));
}

fn facade_fixture() -> tempfile::NamedTempFile {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(&archive(&[
        ("AndroidManifest.xml", &manifest()),
        (
            "assets/flutter_assets/packages/demo/a.arb",
            br#"{"en":"a","@note":{},"missing":"b"}"#,
        ),
        ("assets/b.arb", br#"{"en":"c","new":"d"}"#),
        ("assets/bin/Data/demo.dll", b"invalid"),
    ]))
    .unwrap();
    f
}
#[test]
fn facade_incremental_and_schema() {
    use pulse_inspect::*;
    let f = facade_fixture();
    let mut apk = PulseInspect::open(f.path()).unwrap();
    assert_eq!(apk.entries().len(), 4);
    assert!(matches!(apk.read("nope"), Err(InspectError::Missing(_))));
    let files = ["AndroidManifest.xml"];
    let index = apk.index(&files, None).unwrap();
    assert_eq!(
        serde_json::to_value(&index.members[files[0]].kinds).unwrap(),
        serde_json::from_str::<serde_json::Value>(include_str!("golden/manifest.json")).unwrap()
    );
    let mut old: Index = serde_json::from_slice(&serde_json::to_vec(&index).unwrap()).unwrap();
    assert_eq!(apk.index(&files, Some(&old)).unwrap().reused, 1);
    old.schema += 1;
    assert_eq!(apk.index(&files, Some(&old)).unwrap().reused, 0);
    old.members.get_mut(files[0]).unwrap().digest.clear();
    assert_eq!(old.diff(&index).changed, files);
    assert_eq!(index.diff(&apk.index(&[], None).unwrap()).removed, files);
    assert!(matches!(
        PulseInspect::builder().memory_limit_mb(0).open(f.path()),
        Err(InspectError::Limit)
    ));
}
#[test]
fn cancelled_while_reading() {
    use pulse_inspect::*;
    let f = facade_fixture();
    let token = deep::Control::default();
    let result = PulseInspect::builder()
        .cancellation(token.clone())
        .progress(move |s| {
            if matches!(s, Stage::Reading(..)) {
                token.cancel()
            }
        })
        .open(f.path());
    assert!(matches!(result, Err(InspectError::Cancelled)));
}
#[cfg(feature = "async")]
#[test]
fn async_inspection() {
    use pulse_inspect::*;
    let f = facade_fixture();
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let apk = PulseInspect::builder().open_async(f.path()).await.unwrap();
            let apk = apk
                .stream_async(vec!["missing".into()], |i, path, result| {
                    assert_eq!(i, 0);
                    assert_eq!(path, "missing");
                    assert!(result.is_err());
                    true
                })
                .await
                .unwrap();
            let (_, b) = apk
                .run_async(|a| a.read("AndroidManifest.xml"))
                .await
                .unwrap();
            assert_eq!(b, manifest())
        });
}
#[cfg(feature = "flutter")]
#[test]
fn flutter_assets() {
    use pulse_inspect::*;
    let f = facade_fixture();
    let mut apk = PulseInspect::open(f.path()).unwrap();
    let r = apk.flutter(true).unwrap();
    assert_eq!(r.packages["demo"].len(), 1);
    let delta = apk
        .localization_diff(&r.packages["demo"][0], "assets/b.arb")
        .unwrap();
    assert_eq!(delta.added, ["new"]);
    assert_eq!(delta.removed, ["missing"]);
    assert_eq!(delta.changed, ["en"]);
    assert_eq!(
        frameworks::rive_header(b"RIVE\x07\0\x01\x81\x01\0").unwrap(),
        (7, 0, 1, vec![129])
    );
    assert!(frameworks::rive_header(b"RIVE\x07").is_err());
    assert!(kernel::Kernel::parse(&[0; 80]).is_err());
}
#[cfg(feature = "unity")]
#[test]
fn deferred_unity() {
    let f = facade_fixture();
    let mut apk = pulse_inspect::PulseInspect::open(f.path()).unwrap();
    assert_eq!(apk.unity().unwrap().sizes["assemblies"], 7);
    assert!(apk.document("assets/bin/Data/demo.dll").is_err());
}
#[cfg(feature = "lottie")]
#[test]
fn lottie_rgba() {
    let frame = pulse_inspect::frameworks::lottie_frame(
        r#"{"v":"5.7.0","fr":30,"ip":0,"op":30,"w":16,"h":16,"layers":[]}"#,
        0.,
    )
    .unwrap();
    assert_eq!(frame.pixels.len(), 16 * 16 * 4)
}

#[test]
fn streamed_json_matches_document() {
    let f = facade_fixture();
    let mut apk = pulse_inspect::PulseInspect::open(f.path()).unwrap();
    let mut buf = vec![];
    apk.export_json("AndroidManifest.xml", &mut buf).unwrap();
    assert_eq!(
        serde_json::to_vec(&*apk.document("AndroidManifest.xml").unwrap()).unwrap(),
        buf
    );
    apk.clear_cache();
    assert_eq!(apk.cache_usage(), (0, 0));
}
#[test]
fn facade_rejects_ambiguous_paths() {
    let mut f = tempfile::NamedTempFile::new().unwrap();
    f.write_all(&apk(&["assets/../invalid"])).unwrap();
    assert!(matches!(
        pulse_inspect::PulseInspect::open(f.path()),
        Err(pulse_inspect::InspectError::Invalid(_))
    ));
}

#[test]
fn desktop_contract() {
    use pulse_inspect::{PulseInspect, desktop::*};
    let file = facade_fixture();
    let mut apk = PulseInspect::open(file.path()).unwrap();
    let root = Key::Folder {
        path: String::new(),
    };
    let nodes = apk.expand(&root, 0, 10).unwrap();
    assert_eq!(nodes.len(), 2);
    let hit = apk
        .search_documents(&["missing", "AndroidManifest.xml"], "text", 8)
        .unwrap();
    assert_eq!(hit.hits.len(), 1);
    assert_eq!(hit.issues.len(), 1);
    let id = &hit.hits[0].key;
    assert_eq!(
        &serde_json::from_str::<Key>(&serde_json::to_string(id).unwrap()).unwrap(),
        id
    );
    let mut index = apk.index(&["AndroidManifest.xml"], None).unwrap();
    index.parser = "0.7.0-true-true".into();
    let updated = apk
        .refresh_index(&serde_json::to_vec(&index).unwrap())
        .unwrap();
    assert_eq!(updated.reused, 0);
    assert_ne!(index.parser, updated.parser);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(INDEX_SCHEMA).unwrap()["properties"]["schema"]["const"],
        updated.schema
    );
}
#[test]
#[cfg(feature = "unity")]
fn type_tree_truncation() {
    let mut b = vec![0u8; 20];
    b[11] = 17;
    b.extend(b"2020.1.0f1\0");
    b.extend(9i32.to_le_bytes());
    b.push(1);
    b.extend(1i32.to_le_bytes());
    b.extend([0; 23]);
    b.extend(1i32.to_le_bytes());
    b.extend(6i32.to_le_bytes());
    let mut node = [0u8; 24];
    node[8] = 4;
    node[12] = 4;
    b.extend(node);
    b.extend(b"int\0a\0");
    b.extend(1i32.to_le_bytes());
    b.resize(b.len().next_multiple_of(4), 0);
    b.extend(7i64.to_le_bytes());
    b.extend([0; 12]);
    for n in 0..b.len() {
        assert!(pulse_inspect::deep::typetree::tree(&b[..n], 7).is_err())
    }
    let nodes = pulse_inspect::deep::typetree::tree(&b, 7).unwrap();
    assert_eq!(nodes[0].name, "a");
    assert_eq!(nodes[0].ty, "int");
}

#[cfg(feature = "flutter")]
#[test]
fn kernel_index_variants() {
    for rev in [54u32, 60, 69, 74, 75, 77, 82] {
        let mut b = vec![0u8; 128];
        b[..4].copy_from_slice(&0x90abcdefu32.to_be_bytes());
        b[4..8].copy_from_slice(&rev.to_be_bytes());
        // Single library, no classes or procedures, one canonical URI.
        b[19..22].copy_from_slice(&[2, 13, 1]);
        b[50..53].copy_from_slice(&[1, 0, 0]);
        b[54..59].copy_from_slice(&[1, 3, b'a', b':', b'b']);
        let index = 112;
        let base = index - if rev >= 69 { 40 } else { 32 };
        for (at, val) in [
            (base + if rev >= 69 { 12 } else { 4 }, 50u32),
            (base + if rev >= 69 { 24 } else { 16 }, 54),
            (index, 18),
            (index + 4, 50),
            (120, 1),
            (124, 128),
        ] {
            b[at..at + 4].copy_from_slice(&val.to_be_bytes())
        }
        let r = pulse_inspect::kernel::Kernel::analyze(&b).unwrap();
        assert_eq!(r.kernel.libraries["a:b"], 18);
        let parts = pulse_inspect::kernel::Kernel::components(&b.repeat(2)).unwrap();
        assert_eq!(parts[1].offset, 128);
        assert!(parts[0].analysis.is_some());
        assert!(pulse_inspect::kernel::Kernel::components(&[0; 12]).is_err());
        for end in 0..b.len() {
            assert!(pulse_inspect::kernel::Kernel::parse(&b[..end]).is_err())
        }
    }
}
#[test]
fn legacy_24_image_section() {
    let mut b = vec![0; 600];
    for (pos, x) in [
        (0, 0xfab11bafu32),
        (4, 24),
        (8, 272),
        (24, 272),
        (28, 6),
        (48, 300),
        (52, 52),
        (160, 360),
        (164, 100),
        (176, 460),
        (180, 40),
        (300, 4),
        (360, 2),
        (472, 1),
    ] {
        b[pos..pos + 4].copy_from_slice(&x.to_le_bytes())
    }
    b[272..278].copy_from_slice(b"A\0B\0C\0");
    let data = archive(&[
        ("AndroidManifest.xml", &manifest()),
        ("global-metadata.dat", &b),
    ]);
    let s = pulse_inspect::deep::Session::new(&data, Default::default()).unwrap();
    let doc = s.open("global-metadata.dat").unwrap();
    assert_eq!(doc.items[3].name, "C");
    assert_eq!(doc.assemblies()[&1], [2]);
}

#[test]
fn workspace_unicode_long_path_and_exports() {
    use pulse_inspect::{InspectError, PulseInspect, desktop::Key};
    let dir = tempfile::tempdir().unwrap();
    let mut folder = dir.path().to_owned();
    for _ in 0..12 {
        folder.push("Данные Flutter 和 Android");
    }
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("Мой файл.apk");
    let member = "assets/flutter_assets/русский.arb";
    let raw = br#"{"@title":{},"main":{"a/b":"Hi"},"routes":["/a",{"name":"/b"}]}"#;
    std::fs::write(
        &file,
        archive(&[("AndroidManifest.xml", &manifest()), (member, raw)]),
    )
    .unwrap();
    let mut app = PulseInspect::open(&file).unwrap();
    assert_eq!(
        app.summary().data.values().map(|v| v.files).sum::<usize>(),
        2
    );
    assert_eq!(app.capabilities()["flutter"].candidates, 1);
    let key = Key::File {
        path: member.into(),
    };
    assert_eq!(key.breadcrumbs().len(), 4);
    let mark = app.bookmark(key.clone()).unwrap();
    assert_eq!(app.restore(&mark).unwrap(), Some(key));
    assert_eq!(app.global_search("русский", 1).unwrap().hits.len(), 1);
    #[cfg(feature = "flutter")]
    {
        assert_eq!(app.translations(member).unwrap()["/main/a~1b"], "Hi");
        assert_eq!(app.declared_routes(member).unwrap().len(), 2);
    }
    let out = folder.join("экспорт");
    app.export_queue(&[member], &out).unwrap();
    assert_eq!(std::fs::read(out.join("000000.bin")).unwrap(), raw);
    assert!(app.export_queue(&[member], &out).is_err());
    assert!(matches!(
        app.stream_documents(&[member], |_, _, _| false),
        Err(InspectError::Cancelled)
    ));
}

#[test]
fn bounded_copy_cancels_without_publishing_partial_output() {
    use pulse_inspect::{InspectError, PulseInspect, Stage, deep::Control};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("copy.apk");
    let data = vec![42; 150000];
    let member = "assets/big";
    std::fs::write(
        &path,
        archive(&[("AndroidManifest.xml", &manifest()), (member, &data)]),
    )
    .unwrap();
    let control = Control::default();
    let mut app = PulseInspect::builder()
        .cancellation(control.clone())
        .progress(move |stage| {
            if matches!(stage, Stage::Reading(65536, 150000)) {
                control.cancel()
            }
        })
        .open(&path)
        .unwrap();
    let mut bytes = vec![];
    assert!(matches!(
        app.copy_member(member, &mut bytes, 10),
        Err(InspectError::Limit)
    ));
    assert!(bytes.is_empty());
    let out = dir.path().join("out");
    assert!(matches!(
        app.export_queue(&[member], &out),
        Err(InspectError::Cancelled)
    ));
    assert_eq!(std::fs::read_dir(out).unwrap().count(), 0);
}
