//! Print capabilities, stream selected assets and save a bookmark in memory.
use pulse_inspect::{PulseInspect, desktop::Key, workspace::Report};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected an APK path")?;
    let mut app = PulseInspect::builder()
        .available_memory_mb(512)
        .open(path)?;
    println!("{}", serde_json::to_string(&app.summary())?);
    println!(
        "{}",
        serde_json::to_string(&Report::new("capabilities", app.capabilities()))?
    );
    let paths: Vec<_> = app
        .entries()
        .iter()
        .filter(|e| e.path.ends_with(".json"))
        .take(8)
        .map(|e| e.path.clone())
        .collect();
    if let Some(path) = paths.first() {
        let mark = app.bookmark(Key::File { path: path.clone() })?;
        assert!(app.restore(&mark)?.is_some());
    }
    let refs: Vec<_> = paths.iter().map(String::as_str).collect();
    app.stream_documents(&refs, |i, p, d| {
        println!(
            "{i} {p} {:?}",
            d.map(|doc| doc.items.len()).map_err(|e| e.code())
        );
        true
    })?;
    Ok(())
}
