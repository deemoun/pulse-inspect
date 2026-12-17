//! cargo run --example native -- app.apk
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected APK path")?;
    let report = pulse_inspect::inspect(path)?;
    for c in &report.components {
        println!(
            "{} {} ({})",
            c.component,
            c.version,
            c.source.escape_debug()
        );
    }
    for lib in report.libraries("arm64-v8a") {
        if let Some(elf) = lib.elf() {
            let soname = elf.soname.as_deref().unwrap_or(&lib.name);
            let count = report.dependents(&lib.abi, soname).count();
            println!("{}: {} direct dependents", lib.path.escape_debug(), count);
        } else {
            eprintln!("{}: {:?}", lib.path.escape_debug(), lib.inspection);
        }
    }
    Ok(())
}
