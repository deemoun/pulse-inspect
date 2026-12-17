#![cfg(feature = "native")]
use pulse_inspect::code::*;
use std::sync::Arc;
fn elf() -> Vec<u8> {
    let mut b = vec![0u8; 200];
    b[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    for (p, v) in [
        (16, 3u16),
        (18, 183),
        (20, 1),
        (32, 64),
        (52, 64),
        (54, 56),
        (56, 1),
        (64, 1),
        (68, 5),
        (80, 4096),
        (96, 200),
        (104, 216),
    ] {
        b[p..p + 2].copy_from_slice(&v.to_le_bytes());
    }
    for v in b[120..].as_chunks_mut::<4>().0 {
        v.copy_from_slice(&[31, 32, 3, 213]);
    }
    b
}
#[test]
fn addresses_pages_and_jobs() {
    let lib = Arc::new(Native::parse(elf()).unwrap());
    assert_eq!(lib.address(120), Some(4216));
    assert_eq!(lib.offset(4296), None);
    assert!(lib.hex(u64::MAX, 2).is_err());
    assert!(matches!(lib.page(120, None, 4097), Err(Diagnostic::Limit)));
    assert!(matches!(
        lib.page(120, Some(Isa::X86), 1),
        Err(Diagnostic::Architecture)
    ));
    let first = lib.page(120, None, 1).unwrap();
    assert_eq!(first.next, Some(124));
    assert!(Arc::ptr_eq(&first, &lib.page(120, None, 1).unwrap()));
    for i in 1..=16 {
        lib.page(120 + i * 4, None, 1).unwrap();
    }
    assert!(!Arc::ptr_eq(&first, &lib.page(120, None, 1).unwrap()));
    let last = lib.spawn(196, None, 2).unwrap().join().unwrap();
    assert_eq!(last.next, None);
    let job = lib.spawn(120, None, 10).unwrap();
    job.cancel();
    assert!(matches!(job.join(), Err(Diagnostic::Cancelled)));
}
#[test]
fn mixed_arm_page() {
    let mut b = elf();
    b[120..130].copy_from_slice(&[0, 240, 32, 227, 1, 2, 3, 4, 0, 191]);
    let mut lib = Native::parse(b).unwrap();
    lib.header.isa = Isa::Arm;
    for (address, name) in [(4216, "$a"), (4220, "$d.1"), (4224, "$t.2")] {
        lib.symbols.push(Symbol {
            name: name.into(),
            display: None,
            origin: Origin::Internal,
            function: false,
            binding: 0,
            visibility: 0,
            address,
            size: 0,
            isa: Isa::Arm,
        });
    }
    let p = lib.page(120, None, 3).unwrap();
    assert_eq!(p.rows[1].category, "data");
    assert_eq!(p.next, Some(130));
    assert_eq!(lib.page(120, Some(Isa::Arm), 3).unwrap().next, Some(132));
    assert_eq!(lib.page(128, None, 1).unwrap().rows[0].bytes.len(), 2);
}
#[test]
fn native_names_and_navigation() {
    assert_eq!(demangle("_Z3foov").unwrap(), "foo()");
    assert_eq!(
        demangle("_ZN4demo4work17h0123456789abcdefE").unwrap(),
        "demo::work"
    );
    let loc = |offset| Location {
        member: "libfixture.so".into(),
        isa: Isa::Arm64,
        offset,
    };
    let mut n = Navigation::default();
    n.bookmarks.insert(loc(8));
    for p in [0, 4, 4, 8] {
        n.visit(loc(p));
    }
    let mut n: Navigation = serde_json::from_slice(&serde_json::to_vec(&n).unwrap()).unwrap();
    assert!(n.bookmarks.contains(&loc(8)));
    assert_eq!(n.back(), Some(&loc(4)));
    assert_eq!(n.forward(), Some(&loc(8)));
    n.back();
    n.visit(loc(12));
    assert_eq!(n.forward(), None);
}
#[test]
fn source_positions() {
    use pulse_inspect::deep::lookup;
    let map=br#"{"version":3,"sections":[{"offset":{"line":2,"column":3},"map":{"version":3,"sources":["a.ts"],"names":[],"mappings":"AAAA"}}]}"#;
    assert!(lookup(map, 1, 0).unwrap().is_none());
    assert_eq!(lookup(map, 2, 3).unwrap().unwrap().source, "a.ts");
    assert!(lookup(b"{}", 0, 0).is_err());
}
const MODES: [Isa; 7] = [
    Isa::Arm64,
    Isa::Arm,
    Isa::Thumb,
    Isa::X86,
    Isa::X64,
    Isa::RiscV32,
    Isa::RiscV64,
];
#[test]
fn instruction_modes() {
    for (isa, bytes) in MODES.into_iter().zip([
        &[31, 32, 3, 213][..],
        &[0, 240, 32, 227],
        &[0, 191],
        &[144],
        &[144],
        &[19, 0, 0, 0],
        &[19, 0, 0, 0],
    ]) {
        let p = decode(bytes, isa, 0, 0, 1).unwrap();
        assert!(p[0].valid);
        assert_eq!(p[0].bytes, bytes);
    }
    let p = decode(&[0x20, 4, 0x40, 0xf9], Isa::Arm64, 0, 0, 1).unwrap();
    assert_eq!(p[0].operands().len(), 2);
}
#[test]
fn seeded_fuzz_truncation_and_random_windows() {
    let mut x = 209u32;
    for i in 0..2048 {
        let mut b = [0; 32];
        for t in &mut b {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            *t = (x >> 24) as u8;
        }
        let bytes = &b[..i % 33];
        for isa in MODES {
            let rows = decode(bytes, isa, 0, 0, 32).unwrap();
            let mut pos = 0;
            for r in rows {
                assert_eq!(r.offset, pos as u64);
                assert!(!r.bytes.is_empty());
                assert_eq!(&bytes[pos..pos + r.bytes.len()], r.bytes);
                pos += r.bytes.len();
            }
            assert_eq!(pos, bytes.len());
        }
        let mut data = elf();
        data[72..104].copy_from_slice(&b);
        data.truncate(i % 201);
        let _ = Native::parse(data);
    }
}
#[test]
fn byte_selection_and_help() {
    let lib = Native::parse(elf()).unwrap();
    let p = lib.page(120, None, 2).unwrap();
    assert_eq!(lib.row_at(&p, 127).unwrap().offset, 124);
    assert!(lib.row_at(&p, 128).is_none());
    assert_eq!(p.rows[0].help(), "No operation");
    assert!(symbol_help("free@LIBC").is_some());
    assert!(lib.source_line(4216).unwrap().is_none());
}

#[test]
fn paged_traits_and_cache() {
    fn compatible<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    compatible::<PagedElf>();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("app.apk");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
    use std::io::Write;
    for (name, method) in [
        ("direct", zip::CompressionMethod::Stored),
        ("compressed", zip::CompressionMethod::Deflated),
    ] {
        zip.start_file(
            name,
            zip::write::SimpleFileOptions::default().compression_method(method),
        )
        .unwrap();
        zip.write_all(&elf()).unwrap();
    }
    zip.finish().unwrap();
    let open = |name| {
        PagedElf::open_with(
            &path,
            name,
            1024,
            Backing::Cache(dir.path().join("cache")),
            |_, _| true,
        )
        .unwrap()
    };
    #[cfg(feature = "indexed")]
    {
        let ix = || {
            PagedElf::open_with(
                &path,
                "compressed",
                1024,
                Backing::Persistent(dir.path().into()),
                |_, _| true,
            )
            .unwrap()
            .metrics
            .source
        };
        assert_eq!(ix(), "indexed");
        assert_eq!(ix(), "indexed-cache");
        let file = std::fs::read_dir(dir.path().join("pulse-index-v1"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        std::fs::write(file, [0; 64]).unwrap();
        assert_eq!(ix(), "indexed");
    }
    assert_eq!(open("direct").metrics.source, "direct");
    assert_eq!(open("compressed").metrics.source, "scratch");
    assert_eq!(open("compressed").metrics.source, "cache");
    let item = std::fs::read_dir(dir.path().join("cache"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap();
    std::fs::write(item.path(), [0; 200]).unwrap();
    assert_eq!(open("compressed").metrics.source, "scratch");
    assert!(matches!(
        PagedElf::open(&path, "compressed", 1024, |_, _| false),
        Err(Diagnostic::Cancelled)
    ));
}
