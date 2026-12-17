//! Offline checks requiring the local corpus listed in NATIVE-VALIDATION.md.
use pulse_inspect::{
    code::Native,
    deep::{Catalog, Control, Operations, Session},
};
use std::{path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::args_os().nth(1).ok_or("sample directory")?);
    let dir_cache = tempfile::tempdir()?;
    let mut events = 0;
    let mut worker = Operations::new(Control::default(), |_| events += 1);
    {
        let file = std::fs::read(dir.join("flutter.apk"))?;
        let s = Session::new(&file, Default::default())?;
        let paths = [
            "assets/flutter_assets/FontManifest.json",
            "assets/flutter_assets/AssetManifest.bin",
            "lib/arm64-v8a/libapp.so",
        ];
        let mut rows = 0;
        let t = Instant::now();
        let mut cat = worker.index(&s, &paths, 2, 4 << 20, |r| rows += r.len())?;
        let index = t.elapsed();
        assert!(cat.warnings.is_empty());
        assert_eq!(cat.records.len(), rows);
        let target = cat.search("DartIsolateSnapshot", 1)[0].target.clone();
        assert!(target.binary);
        cat.workspace.tabs.push(target);
        let p = dir_cache.path().join("session");
        cat.save(&p, &file)?;
        let t = Instant::now();
        let saved = Catalog::restore(&p, &file, 8 << 20)?;
        println!(
            "{rows} records. Index {index:?}, SHA + restore {:?}",
            t.elapsed()
        );
        assert_eq!(saved.workspace.tabs, cat.workspace.tabs);
        let files = worker.export(&s, &paths[..2], &dir_cache.path().join("export"))?;
        assert_eq!(std::fs::read(&files[0])?, s.read(paths[0])?);
    }
    for sample in ["brushold", "brush"] {
        let bytes = std::fs::read(dir.join(format!("{sample}.apk")))?;
        let s = Session::new(&bytes, Default::default())?;
        let fields = s.il2cpp_fields("assets/bin/Data/Managed/Metadata/global-metadata.dat", 1)?;
        println!("{sample} class 1 fields {}", fields.len());
        assert_eq!(fields.len(), if sample == "brush" { 3 } else { 82 });
        assert!(fields.iter().all(|s| !s.is_empty()));
    }
    {
        let b = std::fs::read(dir.join("unity.apk"))?;
        let s = Session::new(&b, Default::default())?;
        let d = worker.document(|| s.open("assets/bin/Data/Managed/Assembly-CSharp.dll"))?;
        assert!(!d.namespaces().is_empty());
        assert!(
            d.items
                .iter()
                .any(|i| i.kind == "field" && d.resolve(&i.links[0]).is_some())
        );
    }
    {
        let b = std::fs::read(dir.join("debug.apk"))?;
        let s = Session::new(&b, Default::default())?;
        let path = "assets/flutter_assets/kernel_blob.bin";
        let d = s.open(path)?;
        let row = d
            .items
            .iter()
            .position(|r| r.kind == "kernel_library")
            .unwrap();
        assert!(!s.unit_bytes(path, row)?.is_empty());
    }
    {
        let b = std::fs::read(dir.join("metro.apk"))?;
        let s = Session::new(&b, Default::default())?;
        assert!(
            s.module("assets/index.android.bundle", "0", None)?
                .0
                .starts_with("__d(")
        );
    }
    let path = dir.join("godot.apk");
    let elf = Native::from_apk(&path, "lib/arm64-v8a/libc++_shared.so", 64 << 20)?;
    assert!(elf.groups().len() > 1);
    let mut source = None;
    for sym in elf
        .symbols
        .iter()
        .filter(|v| v.function && v.address != 0)
        .take(32)
    {
        if let Some(pos) = elf.source_line(sym.address)? {
            source = Some(pos);
            break;
        }
    }
    println!("DWARF {source:?}");
    assert!(source.is_some());
    let name = "lib/armeabi-v7a/libc++_shared.so";
    let mut file = worker.library(&path, name, 64 << 20)?;
    let native = Native::from_apk(path, name, 64 << 20)?;
    let offset = file
        .sections
        .iter()
        .find(|s| s.name == ".text")
        .unwrap()
        .offset;
    assert_eq!(
        serde_json::to_vec(&file.page(offset, None, 1000)?)?,
        serde_json::to_vec(&*native.page(offset, None, 1000)?)?
    );
    assert!(events > 4);
    Ok(())
}
