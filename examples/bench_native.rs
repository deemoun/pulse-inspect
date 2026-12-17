//! One member per process, so an external runner can measure peak memory.
use pulse_inspect::code::{Diagnostic, Isa, Native, Origin};
use std::{hint::black_box, sync::Arc, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let apk = args.next().ok_or("APK")?;
    let name = args.next().ok_or("member")?;
    let mode = args.next().ok_or("mode")?;
    let baseline = args.next().is_some();
    let t = Instant::now();
    let lib = Arc::new(Native::from_apk(apk, &name, 192 << 20)?);
    let load = t.elapsed().as_secs_f64() * 1000.;
    let section = lib
        .sections
        .iter()
        .find(|s| s.name == ".text")
        .ok_or("missing text")?;
    let offset = section.offset;
    let isa = match mode.as_str() {
        "thumb" => Isa::Thumb,
        "arm" => Isa::Arm,
        _ => lib.header.isa,
    };
    let override_mode = if mode == "arm" { None } else { Some(isa) };
    if baseline {
        black_box(lib);
        return Ok(());
    }
    let start = Instant::now();
    let page = lib.page(offset, override_mode, 1000)?;
    let page_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    for _ in 0..1000 {
        black_box(lib.page(offset, override_mode, 1000)?);
    }
    let cached_us = start.elapsed().as_secs_f64() * 1000.;
    let t = Instant::now();
    let mut names = 0;
    for _ in 0..10 {
        names = black_box(lib.find("zzzz_AbsentName", false, 0, 4096)).len();
    }
    let find_ms = t.elapsed().as_secs_f64() * 100.;
    assert_eq!(names, 0);
    assert!(!page.rows.is_empty());
    let mut cursor = offset;
    for r in &page.rows {
        assert_eq!(r.offset, cursor);
        assert_eq!(lib.offset(r.address), Some(cursor));
        assert_eq!(lib.hex(cursor, r.bytes.len())?, r.bytes);
        assert_eq!(r.tokens.last().unwrap().end, r.text.len());
        cursor += r.bytes.len() as u64;
    }
    if let Some(next) = page.next {
        assert_eq!(next, cursor);
        let follow = lib.spawn(next, override_mode, 20)?.join()?;
        assert_eq!(follow.rows[0].offset, next);
    }
    let job = lib.spawn(offset, override_mode, 50)?;
    job.cancel();
    assert!(matches!(job.join(), Err(Diagnostic::Cancelled)));
    assert!(Arc::ptr_eq(&page, &lib.page(offset, override_mode, 1000)?));
    let section_index = lib.sections.iter().position(|s| s.name == ".text").unwrap();
    lib.stream(section_index, std::io::sink())?;
    let debug = lib.dwarf(100)?.len();
    let exports = lib
        .symbols
        .iter()
        .filter(|s| s.origin == Origin::Export)
        .count();
    let repeated_search_ms = if lib.symbols.len() >= 50000 {
        let start = Instant::now();
        for _ in 0..10 {
            let query = black_box("zzzz_AbsentName");
            assert_eq!(
                lib.symbols
                    .iter()
                    .cycle()
                    .take(100_000)
                    .filter(|s| s.name.contains(query)
                        || s.display.as_ref().is_some_and(|d| d.contains(query)))
                    .count(),
                0
            );
        }
        Some(start.elapsed().as_secs_f64() * 100.)
    } else {
        None
    };
    let valid = page.rows.iter().filter(|i| i.valid).count();
    println!(
        "{}",
        serde_json::json!({"load_ms":load,"repeated_search_ms":repeated_search_ms,"page_ms":page_ms,"cache_us":cached_us,"search_ms":find_ms,"symbols":lib.symbols.len(),"exports":exports,"debug":debug,"rows":page.rows.len(),"valid":valid,"data":page.rows.iter().filter(|i|i.category=="data").count(),"isa":isa,"bytes":cursor-offset})
    );
    Ok(())
}
