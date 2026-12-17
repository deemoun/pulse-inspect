fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut apk = pulse_inspect::PulseInspect::open(std::env::args().nth(1).unwrap())?;
    let k =
        pulse_inspect::kernel::Kernel::parse(&apk.read("assets/flutter_assets/kernel_blob.bin")?)?;
    println!(
        "libraries {} partial {} declarations {} indexed {} edges {}",
        k.libraries.len(),
        k.partial.len(),
        k.declarations.len(),
        k.declarations.iter().filter(|d| d.offset.is_some()).count(),
        k.dependencies.values().map(|v| v.len()).sum::<usize>()
    );
    Ok(())
}
