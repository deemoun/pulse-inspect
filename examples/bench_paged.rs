//! Time the lower-memory ELF reader separately from the full metadata workload.
use pulse_inspect::code::{Isa, PagedElf};
use std::time::Instant;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("path")?;
    let name = args.next().ok_or("member")?;
    let mode = args.next().ok_or("mode")?;
    let start = Instant::now();
    use pulse_inspect::code::Backing;
    let strategy = match std::env::var("PULSE_BACKING").as_deref() {
        #[cfg(feature = "indexed")]
        Ok(s) if s.starts_with("persist=") => Backing::Persistent(s[8..].into()),
        #[cfg(feature = "indexed")]
        Ok("indexed") => Backing::Indexed,
        #[cfg(feature = "mmap")]
        Ok("mapped") => Backing::Mapped,
        Ok(dir) => Backing::Cache(dir.into()),
        _ => Backing::Auto,
    };
    let mut elf = PagedElf::open_with(path, &name, 192 << 20, strategy, |_, _| true)?;
    let load = start.elapsed().as_secs_f64() * 1000.;
    if args.next().is_some() {
        return Ok(());
    }
    let off = elf
        .sections
        .iter()
        .find(|s| s.name == ".text")
        .ok_or("no text")?
        .offset;
    let start = Instant::now();
    let page = elf.page(
        off,
        if mode == "thumb" {
            Some(Isa::Thumb)
        } else {
            None
        },
        1000,
    )?;
    let elapsed = start.elapsed().as_secs_f64() * 1000.;
    assert!(!page.rows.is_empty());
    let count = page.rows.len();
    println!(
        "{}",
        serde_json::json!({"load_ms":load,"page_ms":elapsed,"rows":count,"valid":page.rows.iter().filter(|i|i.valid).count()})
    );
    Ok(())
}
