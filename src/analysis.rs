use crate::{Category, Entry, Error, Explorer, NativeLibrary, Report, Totals};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// Disjoint payload groups. Engine attribution is based on conventional file names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SizeGroup {
    /// Recognized runtime libraries.
    Engine,
    /// DEX, Dart payloads, managed assemblies and recognized bundles.
    Code,
    /// Other shared objects.
    Native,
    /// Android resources.
    Resources,
    /// Remaining asset files.
    Assets,
    /// Manifest, metadata and other entries.
    Other,
}
pub(crate) fn sizes(entries: &[Entry], x: &Explorer) -> Result<BTreeMap<SizeGroup, Totals>, Error> {
    let mut totals = BTreeMap::<SizeGroup, Totals>::new();
    for e in entries {
        let group = match e.category {
            Category::Dex => SizeGroup::Code,
            _ if x.dart_payloads.contains_key(&e.path)
                || x.assemblies.binary_search(&e.path).is_ok()
                || x.bundles.get(&e.path).is_some_and(|s| s != "Unknown") =>
            {
                SizeGroup::Code
            }
            Category::Native => match e.path.rsplit('/').next().unwrap_or_default() {
                "libflutter.so"
                | "libunity.so"
                | "libil2cpp.so"
                | "libhermes.so"
                | "libreactnative.so"
                | "libreactnativejni.so"
                | "libUE4.so"
                | "libUnreal.so"
                | "libgodot_android.so"
                | "libgodot.so"
                | "libmonobdwgc-2.0.so"
                | "libmonosgen-2.0.so"
                | "libmono.so"
                | "libcocos2dcpp.so"
                | "libNativeScript.so" => SizeGroup::Engine,
                _ => SizeGroup::Native,
            },
            Category::Resources => SizeGroup::Resources,
            Category::Assets => SizeGroup::Assets,
            _ => SizeGroup::Other,
        };
        totals.entry(group).or_default().add(e)?;
    }
    Ok(totals)
}

/// One DT_NEEDED edge, with indices into Report.native.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dependency {
    /// Requesting library index.
    pub from: usize,
    /// Requested file or SONAME.
    pub needed: String,
    /// Unique same-ABI candidate, if present.
    pub to: Option<usize>,
    /// Multiple candidates in this ABI.
    pub ambiguous: bool,
}
pub(crate) fn graph(libs: &[NativeLibrary]) -> Vec<Dependency> {
    let mut index = BTreeMap::new();
    for (i, n) in libs.iter().enumerate() {
        for name in
            std::iter::once(n.name.as_str()).chain(n.elf().and_then(|v| v.soname.as_deref()))
        {
            index
                .entry((n.abi.as_str(), name))
                .and_modify(|v| {
                    if *v != Some(i) {
                        *v = None
                    }
                })
                .or_insert(Some(i));
        }
    }
    let mut edges = vec![];
    for (from, n) in libs.iter().enumerate() {
        if let Some(elf) = n.elf() {
            for needed in &elf.needed {
                let target = index.get(&(n.abi.as_str(), needed.as_str()));
                edges.push(Dependency {
                    from,
                    needed: needed.clone(),
                    to: target.copied().flatten(),
                    ambiguous: matches!(target, Some(None)),
                });
            }
        }
    }
    edges
}

/// Differences in framework, version, SDK and native inventories.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Comparison {
    /// Old package.
    pub before: String,
    /// New package.
    pub after: String,
    /// Signed whole-file byte difference.
    pub byte_delta: i128,
    /// Labels unique to the second report.
    pub added: BTreeSet<String>,
    /// Labels unique to the first report.
    pub removed: BTreeSet<String>,
    /// Same path but different ELF SHA-256.
    pub changed_libraries: Vec<String>,
    /// Same path but no comparable ELF hash.
    pub unverified_libraries: Vec<String>,
}
impl Report {
    fn labels(&self) -> BTreeSet<String> {
        self.detections
            .iter()
            .map(|d| format!("Framework: {}", d.technology))
            .chain(self.explorer.sdks.keys().map(|n| format!("SDK: {n}")))
            .chain(
                self.components
                    .iter()
                    .map(|v| format!("Version: {} {}", v.component, v.version)),
            )
            .chain(self.native.iter().map(|n| format!("Library: {}", n.path)))
            .collect()
    }
    /// Compare this report against a newer one. No package equality requirement.
    pub fn compare(&self, new: &Self) -> Comparison {
        let a = self.labels();
        let b = new.labels();
        let mut changed_libraries = vec![];
        let mut unverified_libraries = vec![];
        for n in &new.native {
            if let Ok(i) = self.native.binary_search_by(|v| v.path.cmp(&n.path)) {
                match (self.native[i].elf(), n.elf()) {
                    (Some(x), Some(y)) => {
                        if x.sha256 != y.sha256 {
                            changed_libraries.push(n.path.clone());
                        }
                    }
                    _ => unverified_libraries.push(n.path.clone()),
                }
            }
        }
        Comparison {
            before: self.manifest.package.clone(),
            after: new.manifest.package.clone(),
            byte_delta: i128::from(new.apk_bytes) - i128::from(self.apk_bytes),
            added: b.difference(&a).cloned().collect(),
            removed: a.difference(&b).cloned().collect(),
            changed_libraries,
            unverified_libraries,
        }
    }
}
