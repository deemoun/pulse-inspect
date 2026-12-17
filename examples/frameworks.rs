//! Optional verification on local APKs, with no bundled app data.
use pulse_inspect::{PulseInspect, deep::Session};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::args_os().nth(1).ok_or("APK directory")?);
    let read = |name: &str| PulseInspect::open(root.join(format!("{name}.apk")));
    let flutter = read("flutter")?.flutter(true)?;
    assert!(!flutter.plugins.is_empty() && !flutter.snapshots.is_empty());
    let mut release = read("flutter")?;
    assert!(
        !release
            .asset_references("assets/flutter_assets/AssetManifest.bin")?
            .is_empty()
    );
    assert!(matches!(
        release.preview("assets/flutter_assets/assets/img/logo-128.png")?,
        pulse_inspect::desktop::Preview::Media(pulse_inspect::deep::Preview::Png(_))
    ));
    let old = read("old")?.flutter(false)?;
    assert!(old.versions.iter().any(|v| v.version == "3.24.5"));
    assert!(!old.files.diff(&flutter.files).changed.is_empty());
    let mut debug = read("debug")?;
    assert!(debug.flutter(false)?.modes.contains("debug (kernel)"));
    let types = pulse_inspect::kernel::Kernel::types(
        &debug.read("assets/flutter_assets/kernel_blob.bin")?,
    )?;
    println!(
        "{} class headers, {} skipped, {} generic, {} implementing interfaces",
        types.classes.len(),
        types.skipped,
        types
            .classes
            .values()
            .filter(|x| !x.parameters.is_empty())
            .count(),
        types
            .classes
            .values()
            .filter(|x| !x.interfaces.is_empty())
            .count()
    );
    assert!(types.classes.len() > 1000);
    let mut parts = debug.dart_components("assets/flutter_assets/kernel_blob.bin")?;
    let analysis = parts.remove(0).analysis.ok_or("unknown component")?;
    assert!(!analysis.widget_tree().is_empty());
    assert!(!analysis.package_edges().is_empty());
    println!(
        "{} superclass links, {} widgets, {} imports/exports",
        analysis.parents.len(),
        analysis.widgets().len(),
        analysis.links.len()
    );
    assert!(!analysis.widgets().is_empty());
    let kernel = analysis.kernel;
    assert_eq!(kernel.libraries.len(), 798);
    assert!(!kernel.packages().is_empty());
    assert!(
        kernel
            .declarations
            .iter()
            .any(|d| d.kind == "method" && d.offset.is_some())
    );
    println!(
        "{} declarations, {} partial libraries",
        kernel.declarations.len(),
        kernel.partial.len()
    );
    for name in ["unity", "ultra", "brush"] {
        let r = read(name)?.unity()?;
        assert!(!r.versions.is_empty());
        println!("{name}: {:?}", r.sizes);
    }
    let a = read("brushold")?.unity()?;
    let b = read("brush")?.unity()?;
    assert!(!a.files.diff(&b.files).changed.is_empty());
    let bytes = std::fs::read(root.join("unity.apk"))?;
    let session = Session::new(&bytes, Default::default())?;
    let path = "assets/bin/Data/unity default resources";
    let m = session.mesh_data(path, 10200)?;
    assert_eq!(
        (m.geometry.positions.len(), m.normals.len(), m.uv.len()),
        (439, 439, 439)
    );
    assert!(m.obj()?.contains("f "));
    let glb = m.glb_with_material(Some([1.; 4]), None)?;
    let len = u32::from_le_bytes(glb[12..16].try_into()?) as usize;
    let doc: serde_json::Value = serde_json::from_slice(&glb[20..20 + len])?;
    let attributes = &doc["meshes"][0]["primitives"][0]["attributes"];
    assert_eq!(attributes["NORMAL"], 2);
    assert_eq!(attributes["TEXCOORD_0"], 3);
    assert_eq!(session.unity_target(path, 0, 10103)?, path);
    let shader = session.shader_info(path, 17)?;
    assert!(shader["bytes"].as_u64().unwrap() > 0);
    assert!(
        session
            .asset_links(path, 10100)?
            .contains(&"0#object:10103".into())
    );
    assert!(
        session
            .object_diff(path, &session, path)?
            .changed
            .is_empty()
    );
    let properties = session.material_properties(path, 10100)?;
    println!("Material {properties:?}");
    assert!(properties.contains_key("_Color"));
    let bytes = std::fs::read(root.join("ultra.apk"))?;
    let session = Session::new(&bytes, Default::default())?;
    let path = "assets/bin/Data/level0";
    let wav = session.preview_wav("assets/bin/Data/sharedassets14.assets", 2)?;
    assert_eq!(&wav[..4], b"RIFF");
    let transform = session.transform(path, 85)?;
    assert!(transform["position"].is_array());
    println!("transform {transform}");
    let doc = session.open(path)?;
    if let Some(o) = doc.items.iter().find(|i| i.kind == "MonoBehaviour") {
        let behaviour = session.behaviour(path, o.fields["id"].as_i64().unwrap(), &[])?;
        assert!(behaviour["script"].is_array());
        println!("MonoBehaviour {behaviour}");
    }
    Ok(())
}
