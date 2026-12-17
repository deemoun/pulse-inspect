//! Exercise the deep API against the release samples in VALIDATION.md.
use pulse_inspect::deep::Session;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("expected sample directory")?,
    );
    let b = std::fs::read(dir.join("flutter.apk"))?;
    let s = Session::new(&b, Default::default())?;
    let files = [
        "assets/flutter_assets/FontManifest.json",
        "assets/flutter_assets/AssetManifest.bin",
        "assets/flutter_assets/NOTICES.Z",
    ];
    let count = AtomicUsize::new(0);
    s.parallel(&files, |_, r| {
        count.fetch_add(r.unwrap().items.len(), Ordering::Relaxed);
    });
    assert_eq!(count.into_inner(), 1729);
    let first = s.open(files[0])?;
    assert!(Arc::ptr_eq(&first, &s.open(files[0])?));
    assert!(s.search(&files, "MaterialIcons", 10)[files[0]].is_ok());
    let icon = &first.items[0].links[0];
    assert!(!s.read(icon)?.is_empty());
    let small = Session::new(
        &b,
        pulse_inspect::deep::Budget {
            member: 128,
            ..Default::default()
        },
    )?;
    assert!(small.open(files[2]).is_err());
    let unity = std::fs::read(dir.join("unity.apk"))?;
    let game = Session::new(&unity, Default::default())?;
    let root = "assets/bin/Data/data.unity3d!/";
    assert!(game.children(root)?.contains(&format!("{root}level0")));
    let scene = game.open(&format!("{root}level0"))?;
    let links: Vec<_> = scene
        .items
        .iter()
        .filter(|r| r.kind == "GameObject")
        .flat_map(|r| &r.links)
        .collect();
    assert!(!links.is_empty() && links.iter().all(|l| scene.resolve(l).is_some()));
    for sample in ["rn.apk", "rn94.apk"] {
        if sample == "rn94.apk" && !dir.join(sample).exists() {
            continue;
        }
        let apk = std::fs::read(dir.join(sample))?;
        let rn = Session::new(&apk, Default::default())?;
        let p = "assets/index.android.bundle";
        let code = rn.read(p)?;
        let doc = rn.open(p)?;
        let mut count = 0;
        let mut instructions = 0;
        for f in doc.items.iter().filter(|r| r.kind == "function") {
            let listing = pulse_inspect::deep::decode_function(&code, count)?;
            instructions += listing.items.len();
            let size = f.fields["bytes"].as_u64().unwrap();
            assert_eq!(
                listing
                    .items
                    .last()
                    .map_or(0, |r| r.fields["offset"].as_u64().unwrap()
                        + r.fields["bytes"].as_u64().unwrap()),
                size
            );
            count += 1;
        }
        if sample == "rn.apk" {
            assert_eq!(count, 72150);
        } else {
            assert!(count > 0);
        }
        println!("{count} functions, {instructions} instructions");
    }
    Ok(())
}
