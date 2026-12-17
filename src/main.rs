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
            writeln!(out, "    {}", s.escape_debug())?;
        }
    }
    if !r.components.is_empty() {
        writeln!(out, "\nComponent versions")?;
        for c in &r.components {
            writeln!(
                out,
                "  {} {}  [{}]",
                c.component,
                c.version,
                c.source.escape_debug()
            )?;
        }
    }
    let missing = r.native.iter().filter(|n| n.elf().is_none()).count();
    if missing > 0 {
        writeln!(
            out,
            "Native entries skipped or invalid: {missing} (see --native)"
        )?;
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
fn print_native(out: &mut impl Write, libs: &[&pulse_inspect::NativeLibrary]) -> io::Result<()> {
    use pulse_inspect::NativeInspection::*;
    writeln!(out, "Native libraries: {}", libs.len())?;
    for n in libs {
        writeln!(
            out,
            "\n{} ({} packed / {} bytes)",
            n.path.escape_debug(),
            n.packed,
            n.unpacked
        )?;
        match &n.inspection {
            Parsed(info) => {
                writeln!(
                    out,
                    "  ELF{} {} {} · ABI {} · min PT_LOAD alignment {} B",
                    info.bits,
                    info.architecture,
                    if info.little_endian { "LE" } else { "BE" },
                    match info.abi_matches {
                        Some(true) => "matches",
                        Some(false) => "MISMATCH",
                        None => "unknown",
                    },
                    info.min_load_alignment
                )?;
                if let Some(name) = &info.soname {
                    writeln!(out, "  SONAME: {}", name.escape_debug())?;
                }
                if let Some(id) = &info.build_id {
                    writeln!(out, "  Build ID: {id}")?;
                }
                for dep in &info.needed {
                    writeln!(out, "  Needs: {}", dep.escape_debug())?;
                }
            }
            Invalid { reason } => writeln!(out, "  Invalid: {reason}")?,
            Skipped { reason } => writeln!(out, "  Skipped: {reason}")?,
            _ => writeln!(out, "  Unknown inspection status")?,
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
        .arg(
            Arg::new("native")
                .long("native")
                .help("Show ELF metadata and direct dependencies; JSON returns a library array")
                .action(ArgAction::SetTrue)
                .conflicts_with("top"),
        )
        .arg(
            Arg::new("abi")
                .long("abi")
                .value_name("ABI")
                .help("Select an ABI directory")
                .requires("native"),
        )
        .arg(
            Arg::new("library")
                .long("library")
                .value_name("NAME")
                .help("Match an exact library file name")
                .requires("native"),
        )
        .arg(
            Arg::new("needs")
                .long("needs")
                .value_name("SONAME")
                .help("Select libraries directly depending on SONAME")
                .requires("native"),
        )
        .get_matches();
    let r = pulse_inspect::inspect(args.get_one::<PathBuf>("apk").expect("required argument"))?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    if args.get_flag("native") {
        let libs: Vec<_> = r
            .native
            .iter()
            .filter(|n| {
                args.get_one::<String>("abi").is_none_or(|v| v == &n.abi)
                    && args
                        .get_one::<String>("library")
                        .is_none_or(|v| v == &n.name)
                    && args
                        .get_one::<String>("needs")
                        .is_none_or(|v| n.elf().is_some_and(|i| i.needed.contains(v)))
            })
            .collect();
        if args.get_flag("json") {
            serde_json::to_writer_pretty(&mut out, &libs)?;
            writeln!(out)?;
        } else {
            print_native(&mut out, &libs)?;
        }
    } else if args.get_flag("json") {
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
