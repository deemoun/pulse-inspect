//! Inspect a single manifest, then reuse its summary on the next pass.
use pulse_inspect::PulseInspect;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected APK path")?;
    let mut apk = PulseInspect::builder()
        .parallelism(2)
        .memory_limit_mb(128)
        .open(path)?;
    let names = ["AndroidManifest.xml"];
    let first = apk.index(&names, None)?;
    let second = apk.index(&names, Some(&first))?;
    println!("{} files, {} reused", apk.entries().len(), second.reused);
    Ok(())
}
