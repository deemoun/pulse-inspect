//! File-backed ELF pages for memory-constrained clients.
use super::*;
use object::{Object, ObjectSection, ObjectSymbol, read::ReadCache};
use std::{
    fs::File,
    io::{Seek, SeekFrom},
};
/// One section in a seekable ELF.
#[derive(Serialize, Debug)]
pub struct Section {
    /// Name in the section table.
    pub name: String,
    /// File offset.
    pub offset: u64,
    /// Virtual address.
    pub address: u64,
    /// Number of stored bytes.
    pub bytes: u64,
    /// Executable section.
    pub executable: bool,
}
/// A decompressed, private temporary file. Dropped with this handle.
pub struct PagedElf {
    file: File,
    markers: Vec<(u64, Option<Isa>)>,
    /// Machine default. For stripped ARM32, pass Thumb explicitly where appropriate.
    pub isa: Isa,
    /// File-backed sections only.
    pub sections: Vec<Section>,
}
impl PagedElf {
    /// Stream a single ZIP member to scratch space, polling the callback every 256 KiB.
    pub fn open(
        path: impl AsRef<Path>,
        name: &str,
        max: u64,
        mut progress: impl FnMut(u64, u64) -> bool,
    ) -> Result<Self> {
        let src = File::open(path).map_err(|_| Diagnostic::Io)?;
        let mut zip = zip::ZipArchive::new(std::io::BufReader::with_capacity(262144, src))
            .map_err(|_| Diagnostic::Invalid)?;
        let mut entry = zip.by_name(name).map_err(|_| Diagnostic::Member)?;
        let size = entry.size();
        if size > max.min(512 << 20) {
            return Err(Diagnostic::Limit);
        }
        let mut file = tempfile::tempfile().map_err(|_| Diagnostic::Io)?;
        let mut buf = vec![0; 262144];
        let mut pos = 0;
        loop {
            if !progress(pos, size) {
                return Err(Diagnostic::Cancelled);
            }
            let n = entry.read(&mut buf).map_err(|_| Diagnostic::Invalid)?;
            if n == 0 {
                break;
            }
            pos += n as u64;
            if pos > size {
                return Err(Diagnostic::Invalid);
            }
            file.write_all(&buf[..n]).map_err(|_| Diagnostic::Io)?;
        }
        if pos != size {
            return Err(Diagnostic::Invalid);
        }
        file.rewind().map_err(|_| Diagnostic::Io)?;
        let reader = ReadCache::new(&mut file);
        let obj = object::File::parse(&reader).map_err(|_| Diagnostic::Invalid)?;
        if !obj.is_little_endian() {
            return Err(Diagnostic::Architecture);
        }
        let isa = match obj.architecture() {
            object::Architecture::Aarch64 => Isa::Arm64,
            object::Architecture::Arm => Isa::Arm,
            object::Architecture::I386 => Isa::X86,
            object::Architecture::X86_64 => Isa::X64,
            object::Architecture::Riscv32 => Isa::RiscV32,
            object::Architecture::Riscv64 => Isa::RiscV64,
            _ => return Err(Diagnostic::Architecture),
        };
        let mut sections = Vec::new();
        let mut budget = 4 << 20usize;
        for s in obj.sections() {
            let Some((offset, bytes)) = s.file_range() else {
                continue;
            };
            let name = s.name().unwrap_or("");
            if name.len() > 4096 || name.len() + 96 > budget {
                return Err(Diagnostic::Limit);
            }
            budget -= name.len() + 96;
            if offset > size || bytes > size - offset || s.address().checked_add(bytes).is_none() {
                return Err(Diagnostic::Invalid);
            }
            sections.push(Section {
                name: name.into(),
                offset,
                address: s.address(),
                bytes,
                executable: s.kind() == object::SectionKind::Text,
            });
        }
        let mut markers = Vec::new();
        if isa == Isa::Arm {
            for s in obj
                .dynamic_symbols()
                .chain(obj.symbols())
                .filter(|s| !s.is_undefined())
            {
                let addr = s.address();
                let mode = match s.name().unwrap_or("").split('.').next().unwrap_or("") {
                    "$a" => Some(Isa::Arm),
                    "$t" => Some(Isa::Thumb),
                    "$d" => None,
                    _ if s.kind() == object::SymbolKind::Text => {
                        Some(if addr & 1 != 0 { Isa::Thumb } else { Isa::Arm })
                    }
                    _ => continue,
                };
                if markers.len() >= 1_000_000 {
                    return Err(Diagnostic::Limit);
                }
                markers.push((addr & !1, mode));
            }
            markers.sort_by_key(|r| r.0)
        }
        Ok(Self {
            markers,
            file,
            isa,
            sections,
        })
    }
    /// Decode a window. Select an explicit ARM state in a mixed section.
    pub fn page(&mut self, offset: u64, mode: Option<Isa>, count: usize) -> Result<Page> {
        if !(1..=4096).contains(&count) {
            return Err(Diagnostic::Limit);
        }
        let s = self
            .sections
            .iter()
            .find(|s| s.executable && offset >= s.offset && offset - s.offset < s.bytes)
            .ok_or(Diagnostic::Range)?;
        let isa = mode.unwrap_or(self.isa);
        if isa != self.isa && !(isa == Isa::Thumb && self.isa == Isa::Arm) {
            return Err(Diagnostic::Architecture);
        }
        let end = s.offset + s.bytes;
        let mut buf = vec![0; (end - offset).min(count as u64 * 16) as usize];
        self.file
            .seek(SeekFrom::Start(offset))
            .and_then(|_| self.file.read_exact(&mut buf))
            .map_err(|_| Diagnostic::Io)?;
        let addr = s.address + (offset - s.offset);
        let rows = if isa == Isa::Arm && mode.is_none() {
            let i = self.markers.partition_point(|r| r.0 <= addr);
            let active = self.markers[..i].last().map_or(Some(isa), |r| r.1);
            let changes = self.markers[i..]
                .iter()
                .take_while(|r| r.0 - addr < buf.len() as u64)
                .map(|r| ((r.0 - addr) as usize, r.1));
            mixed_arm(&buf, addr, offset, count, None, active, changes)?
        } else {
            decode(&buf, isa, addr, offset, count)?
        };
        let next = rows
            .last()
            .map(|r| r.offset + r.bytes.len() as u64)
            .filter(|p| *p < end);
        Ok(Page { rows, next })
    }
    /// Filter by raw symbol before demangling only visible results.
    pub fn functions(
        &mut self,
        query: &str,
        skip: usize,
        limit: usize,
    ) -> Result<Vec<(String, u64, u64)>> {
        let cache = ReadCache::new(&mut self.file);
        let obj = object::File::parse(&cache).map_err(|_| Diagnostic::Invalid)?;
        Ok(obj
            .symbols()
            .chain(obj.dynamic_symbols())
            .filter(|s| s.kind() == object::SymbolKind::Text && !s.is_undefined())
            .filter_map(|s| Some((s.name().ok()?, s.address(), s.size())))
            .filter(|(n, _, _)| n.len() <= 4096 && n.contains(query))
            .skip(skip)
            .take(limit.min(1024))
            .map(|(n, a, b)| (demangle(n).unwrap_or_else(|| n.to_owned()), a, b))
            .collect())
    }
}
/// Grouped function index. Values reference the original table and retain sizes.
impl Native {
    /// Group functions by their demangled namespace or class.
    pub fn groups(&self) -> std::collections::BTreeMap<&str, Vec<usize>> {
        let mut out = std::collections::BTreeMap::<_, Vec<_>>::new();
        for (i, s) in self
            .symbols
            .iter()
            .enumerate()
            .filter(|(_, s)| s.function && s.origin != Origin::Import)
        {
            let label = s.display.as_deref().unwrap_or(&s.name);
            let key = label
                .split('(')
                .next()
                .unwrap_or("")
                .rsplit_once("::")
                .map_or("", |v| v.0);
            out.entry(key).or_default().push(i);
        }
        out
    }
    /// Align a hex selection to an instruction on a previously decoded page.
    pub fn row_at<'a>(&self, page: &'a Page, offset: u64) -> Option<&'a Instruction> {
        let i = page
            .rows
            .partition_point(|r| r.offset <= offset)
            .checked_sub(1)?;
        let row = &page.rows[i];
        (offset - row.offset < row.bytes.len() as u64).then_some(row)
    }
    /// Look up a virtual address in DWARF line programs. Source paths are labels only.
    pub fn source_line(&self, address: u64) -> Result<Option<(String, u64)>> {
        use gimli::{Dwarf, EndianSlice, LittleEndian};
        let d = Dwarf::load(|id: gimli::SectionId| -> Result<_> {
            let bytes = match self.sections.iter().find(|s| s.name == id.name()) {
                Some(s) if s.flags & 0x800 != 0 => return Err(Diagnostic::DebugInfo),
                Some(s) => range(&self.data, s.offset, s.bytes)?,
                None => &[],
            };
            Ok(EndianSlice::new(bytes, LittleEndian))
        })?;
        let err = |_| Diagnostic::DebugInfo;
        let mut units = d.units();
        let mut remaining = 2_000_000;
        while let Some(h) = units.next().map_err(err)? {
            let unit = d.unit(h).map_err(err)?;
            let Some(program) = unit.line_program.clone() else {
                continue;
            };
            let mut rows = program.rows();
            let mut prev = None;
            while let Some((header, r)) = rows.next_row().map_err(err)? {
                if remaining == 0 {
                    return Err(Diagnostic::Limit);
                }
                remaining -= 1;
                if r.address() > address && prev.is_some() {
                    return Ok(prev);
                }
                if r.end_sequence() {
                    prev = None;
                    continue;
                }
                if r.address() <= address {
                    prev = None;
                    if let (Some(file), Some(line)) = (r.file(header), r.line()) {
                        let s = d.attr_string(&unit, file.path_name()).map_err(err)?;
                        prev = Some((String::from_utf8_lossy(s.slice()).into_owned(), line.get()));
                    }
                }
            }
        }
        Ok(None)
    }
}
/// Short offline descriptions for common library symbols.
pub fn symbol_help(name: &str) -> Option<&'static str> {
    Some(match name.split('@').next()? {
        "malloc" => "Allocate a block of memory",
        "calloc" => "Allocate zero-filled elements",
        "realloc" => "Resize an allocation",
        "free" => "Release an allocation",
        "memcpy" => "Copy non-overlapping bytes",
        "memmove" => "Copy possibly overlapping bytes",
        "memset" => "Fill a memory range",
        "strlen" => "Count bytes before the terminating zero",
        "strcmp" => "Compare two C strings",
        "open" => "Open a file descriptor",
        "close" => "Release a file descriptor",
        "read" => "Read bytes from a file descriptor",
        "write" => "Write bytes to a file descriptor",
        "pthread_create" => "Start a thread",
        "pthread_join" => "Wait for a thread",
        "JNI_OnLoad" => "JNI initialization callback",
        "__android_log_print" => "Write a formatted Android log message",
        _ => return None,
    })
}
impl Instruction {
    /// Short description based on instruction family.
    pub fn help(&self) -> &'static str {
        match self.category {
            "branch" => "Transfer control to a target",
            "call" => "Call a subroutine",
            "return" => "Return to the caller",
            "load" => "Read from memory",
            "store" => "Write to memory",
            "transfer" => "Move data or form an address",
            "compare" => "Compare operands",
            "arithmetic" => "Perform arithmetic",
            "nop" => "No operation",
            "data" | "unknown" => "Raw bytes",
            _ => "No description available",
        }
    }
}
