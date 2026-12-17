use pulse_inspect::code::{Backing, PagedElf};
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap();
    let name = args.next().unwrap();
    let dir = tempfile::tempdir()?;
    let strategy = Backing::Cache(dir.path().to_owned());
    let mut elf = PagedElf::open_with(&path, &name, 192 << 20, strategy.clone(), |_, _| true)?;
    let hint = elf.first_window(None)?;
    let expected = elf.cached_page(hint.offset, None, 1000)?;
    assert!(Arc::ptr_eq(
        &expected,
        &elf.cached_page(hint.offset, None, 1000)?
    ));
    let start = Instant::now();
    let preview = PagedElf::preview_window(&path, &name, hint, 1000, |_, _| true)?;
    let ms = start.elapsed().as_secs_f64() * 1e3;
    assert_eq!(
        serde_json::to_vec(&preview)?,
        serde_json::to_vec(&*expected)?
    );
    let reader = Arc::new(Mutex::new(elf));
    if let Some(next) = preview.next {
        PagedElf::prefetch(reader.clone(), next, None, 1000)
            .join()
            .unwrap()?;
    }
    let second = PagedElf::open_with(&path, &name, 192 << 20, strategy, |_, _| true)?;
    println!(
        "{} {:.2}ms {} {}us",
        name, ms, second.metrics.source, second.metrics.open_us
    );
    Ok(())
}
