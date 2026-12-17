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
