//! Dart Kernel v60 component index, canonical names and library dependencies.
//! Layout reference <https://github.com/dart-lang/sdk/blob/2.13.0/pkg/kernel/binary.md>
use crate::{InspectError, InspectResult};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
fn bad() -> InspectError {
    InspectError::Invalid("malformed Kernel v60 index".into())
}
fn be(b: &[u8], i: usize) -> InspectResult<usize> {
    Ok(u32::from_be_bytes(
        b.get(i..i.checked_add(4).ok_or_else(bad)?)
            .ok_or_else(bad)?
            .try_into()
            .unwrap(),
    ) as usize)
}
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn uint(&mut self) -> InspectResult<usize> {
        let x = *self.0.first().ok_or_else(bad)? as usize;
        let (value, n) = match x {
            0..128 => (x, 1),
            128..192 => (
                ((x & 63) << 8) | *self.0.get(1).ok_or_else(bad)? as usize,
                2,
            ),
            _ => (be(self.0, 0)? & 0x3fff_ffff, 4),
        };
        self.0 = &self.0[n..];
        Ok(value)
    }
    fn count(&mut self) -> InspectResult<usize> {
        let n = self.uint()?;
        if n > 500000 || n > self.0.len() {
            return Err(InspectError::Limit);
        }
        Ok(n)
    }
}
/// A named declaration with byte offset when present in a fixed-width index.
#[derive(Debug, Serialize)]
pub struct Declaration {
    /// Owning library URI.
    pub library: String,
    /// Class name, when known.
    pub class: Option<String>,
    /// Declaration name.
    pub name: String,
    /// Class, method, getter, setter, constructor or factory.
    pub kind: String,
    /// Offset within the kernel member.
    pub offset: Option<usize>,
}
/// Names are serialized canonical names. Synthetic accessors can also describe properties.
#[derive(Default, Debug, Serialize)]
pub struct Kernel {
    /// Library URI to file offset.
    pub libraries: BTreeMap<String, usize>,
    /// Imports and exports between libraries.
    pub dependencies: BTreeMap<String, BTreeSet<String>>,
    /// Libraries with annotation or combinator data that prevented complete import decoding.
    pub partial: BTreeSet<String>,
    /// Canonical declarations.
    pub declarations: Vec<Declaration>,
}
fn offsets(b: &[u8], end: usize, start: usize) -> InspectResult<(usize, Vec<usize>)> {
    let count = be(b, end.checked_sub(4).ok_or_else(bad)?)?;
    if count > 250000 {
        return Err(InspectError::Limit);
    }
    let p = end
        .checked_sub((count + 2) * 4)
        .filter(|&v| v >= start)
        .ok_or_else(bad)?;
    let list = (0..count)
        .map(|j| be(b, p + j * 4))
        .collect::<InspectResult<Vec<_>>>()?;
    if list.iter().any(|&v| v < start || v >= p) || list.windows(2).any(|w| w[0] >= w[1]) {
        return Err(bad());
    }
    Ok((p, list))
}
impl Kernel {
    /// Parse a v60 component. Other revisions retain the legacy library span viewer.
    pub fn parse(b: &[u8]) -> InspectResult<Self> {
        if b.len() < 56
            || be(b, 0)? != 0x90abcdef
            || be(b, 4)? != 60
            || be(b, b.len() - 4)? != b.len()
        {
            return Err(InspectError::Invalid(
                "expected single Dart Kernel v60 component".into(),
            ));
        }
        let (index, libs) = offsets(b, b.len() - 4, 18)?;
        let base = index.checked_sub(32).ok_or_else(bad)?;
        let canonical = be(b, base + 4)?;
        let strings = be(b, base + 16)?;
        let mut reader = Reader(b.get(strings..base).ok_or_else(bad)?);
        let mut ends = vec![0];
        for _ in 0..reader.count()? {
            ends.push(reader.uint()?)
        }
        let string = |id: usize| -> InspectResult<&str> {
            let s = reader
                .0
                .get(*ends.get(id).ok_or_else(bad)?..*ends.get(id + 1).ok_or_else(bad)?)
                .ok_or_else(bad)?;
            if s.len() > 4096 {
                return Err(InspectError::Limit);
            }
            std::str::from_utf8(s).map_err(|_| bad())
        };
        let mut data = Reader(b.get(canonical..strings).ok_or_else(bad)?);
        let mut names = vec![(0, "")];
        for _ in 0..data.count()? {
            let parent = data.uint()?;
            if parent >= names.len() {
                return Err(bad());
            }
            names.push((parent, string(data.uint()?)?));
        }
        let get = |i: usize| names.get(i).map(|v| v.1).ok_or_else(bad);
        let mut out = Self::default();
        let mut positions = BTreeMap::new();
        let mut limit = 32usize << 20;
        for (j, &p) in libs.iter().enumerate() {
            let next = be(b, index + (j + 1) * 4)?;
            if next > canonical {
                return Err(bad());
            }
            let mut r = Reader(b.get(p + 1..next).ok_or_else(bad)?);
            r.uint()?;
            r.uint()?;
            let uri = get(r.uint()?)?;
            limit = limit
                .checked_sub(uri.len() + 96)
                .ok_or(InspectError::Limit)?;
            out.libraries.insert(uri.into(), p);
            r.uint()?;
            r.uint()?;
            let imports = out.dependencies.entry(uri.into()).or_default();
            if r.uint()? != 0 || r.uint()? != 0 {
                out.partial.insert(uri.into());
            } else {
                for _ in 0..r.count()? {
                    r.uint()?;
                    r.uint()?;
                    if r.uint()? != 0 {
                        out.partial.insert(uri.into());
                        break;
                    }
                    let target = get(r.uint()?)?;
                    limit = limit
                        .checked_sub(target.len() + 64)
                        .ok_or(InspectError::Limit)?;
                    imports.insert(target.into());
                    r.uint()?;
                    for _ in 0..r.count()? {
                        r.uint()?;
                        for _ in 0..r.count()? {
                            r.uint()?;
                        }
                    }
                }
            }
            let (proc_idx, mut methods) = offsets(b, next, p)?;
            let (classes_idx, classes) = offsets(b, proc_idx, p)?;
            for (k, &at) in classes.iter().enumerate() {
                if b.get(at) != Some(&2) {
                    return Err(bad());
                }
                positions.insert(Reader(&b[at + 1..]).uint()?, at);
                let end = be(b, classes_idx + (k + 1) * 4)?;
                if end > classes_idx {
                    return Err(bad());
                }
                methods.extend(offsets(b, end, at)?.1);
            }
            for at in methods {
                positions.insert(Reader(&b[at + 1..]).uint()?, at);
            }
        }
        for (id, &(parent, name)) in names.iter().enumerate().skip(1) {
            if parent == 0 || name.starts_with('@') || name.contains(':') {
                continue;
            }
            let mut chain = Vec::new();
            let mut at = parent;
            while at > 0 {
                if chain.len() >= 12 {
                    return Err(bad());
                }
                chain.push(names[at].1);
                at = names[at].0;
            }
            let library = chain.pop().ok_or_else(bad)?;
            let tag = chain.iter().find(|v| v.starts_with('@')).copied();
            let kind = match tag {
                None if positions.contains_key(&id) => "class",
                Some("@methods") => "method",
                Some("@getters") if !positions.contains_key(&id) => "field candidate",
                Some("@getters") => "getter",
                Some("@setters") => "setter",
                Some("@constructors") => "constructor",
                Some("@factories") => "factory",
                _ => continue,
            };
            let class = chain.last().filter(|s| !s.starts_with('@')).copied();
            limit = limit
                .checked_sub(160 + library.len() + class.unwrap_or("").len() + name.len())
                .ok_or(InspectError::Limit)?;
            out.declarations.push(Declaration {
                library: library.into(),
                class: class.map(str::to_owned),
                name: name.into(),
                kind: kind.into(),
                offset: positions.get(&id).copied(),
            });
        }
        Ok(out)
    }
}
impl Kernel {
    /// Group package URIs by published package. SDK and file URIs are excluded.
    pub fn packages(&self) -> BTreeMap<&str, Vec<&str>> {
        let mut out = BTreeMap::<_, Vec<_>>::new();
        for uri in self.libraries.keys() {
            if let Some((package, path)) =
                uri.strip_prefix("package:").and_then(|u| u.split_once('/'))
            {
                out.entry(package).or_default().push(path)
            }
        }
        out
    }
}
