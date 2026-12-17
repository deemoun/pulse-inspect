//! Run with cargo run --example inventory -- app.apk
use pulse_inspect::{Category, Inspector};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected an APK path")?;
    let report = Inspector {
        max_bytes: 256 << 20,
        ..Default::default()
    }
    .inspect(path)?;
    println!(
        "{}: {} DEX, {} native libraries",
        report.manifest.package.escape_debug(),
        report.files(Category::Dex).count(),
        report.files(Category::Native).count()
    );
    for d in &report.detections {
        println!("{} ({:?}): {:?}", d.technology, d.confidence, d.evidence);
    }
    Ok(())
}
