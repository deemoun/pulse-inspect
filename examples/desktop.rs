//! Move the reader to a worker. Return data only to the UI thread.
use pulse_inspect::{InspectResult, PulseInspect, desktop::Key};
fn main() -> InspectResult<()> {
    let path = std::env::args_os().nth(1).expect("APK path");
    let worker = std::thread::spawn(move || {
        let mut apk = PulseInspect::open(path)?;
        apk.expand(
            &Key::Folder {
                path: String::new(),
            },
            0,
            100,
        )
    });
    for node in worker.join().expect("reader")? {
        println!("{} {:?}", node.label, node.key)
    }
    Ok(())
}
