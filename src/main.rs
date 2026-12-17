//! Terminal frontend for pulse-inspect.
#![forbid(unsafe_code)]
use clap::{Arg, ArgAction, Command, value_parser};
use pulse_inspect::{Category, Report};
use std::{
    io::{self, Write},
    path::PathBuf,
    process::ExitCode,
};

fn print_report(out: &mut impl Write, r: &Report, top: usize) -> io::Result<()> {
    let m = &r.manifest;
    writeln!(out, "Package: {}", m.package.escape_debug())?;
    if let Some(s) = &m.split {
        writeln!(out, "Split: {}", s.escape_debug())?
    }
    let num = |n: Option<i64>| n.map_or_else(|| "-".into(), |n| n.to_string());
    writeln!(
        out,
        "Version: {} (code {})",
        m.version_name.as_deref().unwrap_or("-").escape_debug(),
        m.version_code.map_or_else(|| "-".into(), |v| v.to_string())
    )?;
    writeln!(
        out,
        "SDK: min {} / target {}",
        num(m.min_sdk.map(i64::from)),
        num(m.target_sdk.map(i64::from))
    )?;
    writeln!(
        out,
        "APK: {} bytes, {} files, {} DEX",
        r.apk_bytes,
        r.total.files,
        r.files(Category::Dex).count()
    )?;
    writeln!(out, "\nTechnology hints")?;
    if r.detections.is_empty() {
        writeln!(out, "  No matching markers")?;
    }
    for d in &r.detections {
        writeln!(out, "  {} ({:?})", d.technology, d.confidence)?;
        for s in &d.evidence {
            write!(out, "    {}", s.escape_debug())?;
            if let Some(v) = r.versions.get(s) {
                write!(out, " ({v})")?;
            }
            writeln!(out)?;
        }
    }
    writeln!(
        out,
        "\n{:<16}{:>8}{:>15}{:>15}",
        "Category", "Files", "Packed (B)", "Unpacked (B)"
    )?;
    for (kind, t) in &r.breakdown {
        writeln!(
            out,
            "{:<16}{:>8}{:>15}{:>15}",
            format!("{kind:?}"),
            t.files,
            t.packed,
            t.unpacked
        )?;
    }
    for (abi, t) in &r.abis {
        writeln!(
            out,
            "  {}: {} native libraries, {} packed bytes",
            abi.escape_debug(),
            t.files,
            t.packed
        )?;
    }
    if top != 0 {
        writeln!(out, "\nLargest files by packed bytes")?;
        for f in r.largest(top) {
            writeln!(out, "{:>12}  {}", f.packed, f.path.escape_debug())?;
        }
    }
    Ok(())
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Command::new("pulse-inspect")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Inspect one local APK without executing or extracting it")
        .arg(
            Arg::new("apk")
                .value_name("APK")
                .required(true)
                .value_parser(value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("json")
                .long("json")
                .help("Emit the complete versioned JSON report")
                .action(ArgAction::SetTrue),
        )
        .arg(
            Arg::new("top")
                .long("top")
                .value_name("N")
                .help("List N largest files in text mode (default 10)")
                .value_parser(value_parser!(usize))
                .conflicts_with("json"),
        )
        .get_matches();
    let r = pulse_inspect::inspect(args.get_one::<PathBuf>("apk").expect("required argument"))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    if args.get_flag("json") {
        serde_json::to_writer_pretty(&mut out, &r)?;
        writeln!(out)?;
    } else {
        print_report(&mut out, &r, args.get_one("top").copied().unwrap_or(10))?;
    }
    out.flush()?;
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
                || e.downcast_ref::<serde_json::Error>()
                    .is_some_and(|e| e.io_error_kind() == Some(io::ErrorKind::BrokenPipe)) =>
        {
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("pulse-inspect: {e}");
            ExitCode::FAILURE
        }
    }
}
