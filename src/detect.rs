use crate::{Entry, library};
use serde::Serialize;
use std::{collections::BTreeMap, fmt};

/// A framework, runtime or web content family. Multiple hints may coexist.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Technology {
    /// Kotlin standard library or module metadata, including dependencies.
    Kotlin,
    /// Jetpack Compose runtime or UI version files.
    Compose,
    /// Flutter engine or Flutter asset tree.
    Flutter,
    /// React Native runtime or conventional Android bundle.
    ReactNative,
    /// Hermes JavaScript runtime.
    Hermes,
    /// Unity runtime or player data.
    Unity,
    /// IL2CPP runtime or metadata.
    Il2Cpp,
    /// Mono runtime, shared by several ecosystems.
    Mono,
    /// Android .NET runtime or assembly store.
    DotNet,
    /// Xamarin.Android binding.
    Xamarin,
    /// .NET MAUI assemblies.
    Maui,
    /// Apache Cordova web bridge.
    Cordova,
    /// Capacitor configuration.
    Capacitor,
    /// Godot engine or project.
    Godot,
    /// Packaged web entry point.
    Web,
}
impl fmt::Display for Technology {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Technology::*;
        f.write_str(match self {
            Flutter => "Flutter",
            ReactNative => "React Native",
            Hermes => "Hermes",
            Unity => "Unity",
            Il2Cpp => "IL2CPP",
            Mono => "Mono",
            DotNet => ".NET for Android",
            Xamarin => "Xamarin.Android",
            Maui => ".NET MAUI",
            Cordova => "Cordova",
            Capacitor => "Capacitor",
            Godot => "Godot",
            Web => "Web assets",
            Kotlin => "Kotlin metadata",
            Compose => "Jetpack Compose",
        })
    }
}
/// Strength of independent path hints, not a statistical probability.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// A single distinctive marker.
    Possible,
    /// At least two different marker families.
    Likely,
}
/// One technology and a representative file for each independent signal.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Detection {
    /// Technology suggested by the inventory.
    pub technology: Technology,
    /// Strength of the evidence.
    pub confidence: Confidence,
    /// Concrete archive paths, one per signal.
    pub evidence: Vec<String>,
}

/// Same engine in four ABI folders still counts as one marker.
/// The second map also keeps reports independent of ZIP entry order.
pub(super) fn detect(entries: &[Entry]) -> Vec<Detection> {
    use Technology::*;
    let mut hits = BTreeMap::<Technology, BTreeMap<&str, &str>>::new();
    for e in entries.iter().filter(|e| e.unpacked > 0) {
        let path = e.path.as_str();
        let mut add = |tech, key: &'static str| {
            hits.entry(tech).or_default().entry(key).or_insert(path);
        };
        if let Some((_, name)) = library(path) {
            match name {
                "libflutter.so" => add(Flutter, "engine"),
                "libreactnative.so" | "libreactnativejni.so" => add(ReactNative, "runtime"),
                "libhermes.so" => add(Hermes, "runtime"),
                "libhermes_executor.so" => add(Hermes, "executor"),
                "libunity.so" => add(Unity, "player"),
                "libil2cpp.so" => add(Il2Cpp, "runtime"),
                "libmono.so" | "libmonobdwgc-2.0.so" | "libmonosgen-2.0.so" => add(Mono, "runtime"),
                "libmonodroid.so" | "libxamarin-app.so" => add(DotNet, "runtime"),
                "libgodot_android.so" | "libgodot.so" => add(Godot, "engine"),
                s if s.starts_with("libassembly-store-") => add(DotNet, "store"),
                _ => {}
            }
        }
        match path {
            COMPOSE_RUNTIME => add(Compose, "runtime"),
            COMPOSE_UI => add(Compose, "ui"),
            "kotlin/kotlin.kotlin_builtins" => add(Kotlin, "builtins"),
            s if s.starts_with("META-INF/") && s.ends_with(".kotlin_module") => {
                add(Kotlin, "module")
            }
            "assets/index.android.bundle" => add(ReactNative, "bundle"),
            "assets/bin/Data/globalgamemanagers" | "assets/bin/Data/data.unity3d" => {
                add(Unity, "data")
            }
            "assets/bin/Data/Managed/Metadata/global-metadata.dat" => {
                add(Il2Cpp, "metadata");
                add(Unity, "data");
            }
            "assets/bin/Data/Managed/mscorlib.dll" => {
                add(Mono, "assembly");
                add(Unity, "data");
            }
            "assemblies/assemblies.blob" | "assemblies/assemblies.manifest" => add(DotNet, "store"),
            "assemblies/Mono.Android.dll" => {
                add(DotNet, "binding");
                add(Xamarin, "binding");
            }
            "assemblies/Microsoft.Maui.dll" | "assemblies/Microsoft.Maui.Controls.dll" => {
                add(DotNet, "maui");
                add(Maui, "assembly");
            }
            "assets/www/cordova.js" => add(Cordova, "bridge"),
            "assets/www/cordova_plugins.js" => add(Cordova, "plugins"),
            "assets/capacitor.config.json" => add(Capacitor, "configuration"),
            "assets/capacitor.plugins.json" => add(Capacitor, "plugins"),
            "assets/project.binary" | "assets/project.godot" => add(Godot, "project"),
            "assets/www/index.html" | "assets/public/index.html" | "assets/index.html" => {
                add(Web, "index")
            }
            s if s.starts_with("assets/flutter_assets/") => add(Flutter, "assets"),
            _ => {}
        }
    }
    hits.into_iter()
        .map(|(technology, markers)| Detection {
            technology,
            confidence: if markers.len() > 1 {
                Confidence::Likely
            } else {
                Confidence::Possible
            },
            evidence: markers.into_values().map(str::to_owned).collect(),
        })
        .collect()
}

const COMPOSE_RUNTIME: &str = "META-INF/androidx.compose.runtime_runtime.version";
const COMPOSE_UI: &str = "META-INF/androidx.compose.ui_ui.version";

/// Only read explicitly supported markers. A malformed optional field must
/// never invalidate the rest of the inventory.
pub(super) fn versions(
    apk: &apkscope::Apk<'_>,
    limits: apkscope::Limits,
) -> BTreeMap<String, String> {
    let mut buf = Vec::new();
    let limits = limits.with_inflate_bytes(128);
    [COMPOSE_RUNTIME, COMPOSE_UI]
        .into_iter()
        .filter_map(|path| {
            let entry = apk.zip().by_name(path.as_bytes())?;
            if entry.uncompressed_size() > 128 || entry.compressed_size() > 256 {
                return None;
            }
            let read = apk.zip().read(&entry, &mut buf, &limits).ok()?;
            if !read.crc_matches || read.data.len() as u64 != entry.uncompressed_size() {
                return None;
            }
            let version = std::str::from_utf8(&read.data).ok()?.trim();
            (version.starts_with(|c: char| c.is_ascii_digit())
                && version
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-+_".contains(&b)))
            .then(|| (path.to_owned(), version.to_owned()))
        })
        .collect()
}
