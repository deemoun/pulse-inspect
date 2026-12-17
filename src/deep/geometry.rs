//! Selected little-endian Unity player layouts.
use super::*;
/// Indexed triangles from an inline float32 position stream.
#[derive(Debug, Serialize)]
pub struct Geometry {
    /// Object-local coordinates.
    pub positions: Vec<[f32; 3]>,
    /// Three indices per triangle.
    pub indices: Vec<u32>,
}
fn string<'a>(b: &'a [u8], p: &mut usize) -> Result<&'a str> {
    let n = word(b, *p)?;
    if n > 16384 {
        return Err("name too long".into());
    }
    let s = utf(slice(b, *p + 4, n)?)?;
    *p = (*p + 4 + n).next_multiple_of(4);
    Ok(s)
}
fn reference(b: &[u8], p: usize) -> Result<(usize, i64)> {
    Ok((
        word(b, p)?,
        i64::from_le_bytes(slice(b, p + 4, 8)?.try_into().unwrap()),
    ))
}
fn mesh(b: &[u8]) -> Result<Geometry> {
    let mut p = 0;
    string(b, &mut p)?;
    let parts = word(b, p)?;
    p += 4;
    if parts != 1 || word(b, p)? != 0 || word(b, p + 8)? != 0 || word(b, p + 12)? != 0 {
        return Err("expected a single triangle submesh".into());
    }
    let count = word(b, p + 4)?;
    p += 48;
    // Empty blend shapes, bind poses, bone hashes, root hash, bounds and weights.
    if slice(b, p, 36)?.iter().any(|v| *v != 0) || slice(b, p + 36, 1)?[0] != 0 {
        return Err("compressed or skinned mesh".into());
    }
    p += 40;
    let width = match word(b, p)? {
        0 => 2,
        1 => 4,
        _ => return Err("bad index format".into()),
    };
    let len = word(b, p + 4)?;
    if count > 3_000_000 || count % 3 != 0 || len != count * width {
        return Err("invalid index buffer".into());
    }
    let ix = slice(b, p + 8, len)?;
    p = (p + 8 + len).next_multiple_of(4);
    let n = word(b, p)?;
    let channels = word(b, p + 4)?;
    if !(1..=1_000_000).contains(&n) || !(1..=32).contains(&channels) {
        return Err("invalid vertex count".into());
    }
    let attrs = slice(b, p + 8, channels * 4)?;
    if attrs[..4] != [0, 0, 0, 3] || attrs.as_chunks::<4>().0.iter().any(|ch| ch[0] != 0) {
        return Err("expected inline float32 positions in one stream".into());
    }
    p += 8 + channels * 4;
    let bytes = word(b, p)?;
    let step = bytes / n;
    if !(12..=256).contains(&step) || n * step != bytes {
        return Err("invalid vertex stride".into());
    }
    let mut positions = Vec::with_capacity(n);
    for v in slice(b, p + 4, bytes)?.chunks_exact(step) {
        let xyz = [0, 4, 8].map(|i| f32::from_le_bytes(v[i..i + 4].try_into().unwrap()));
        if !xyz.iter().all(|v| v.is_finite()) {
            return Err("nonfinite coordinate".into());
        }
        positions.push(xyz);
    }
    let mut indices = Vec::with_capacity(count);
    for i in 0..count {
        let v = if width == 2 {
            short(ix, i * 2)?
        } else {
            word(ix, i * 4)?
        };
        if v >= n {
            return Err("vertex index out of range".into());
        }
        indices.push(v as u32)
    }
    Ok(Geometry { positions, indices })
}
/// Material shader and named texture slots. References use the Unity file and object IDs.
#[derive(Debug, Serialize)]
pub struct Material {
    /// Shader PPtr.
    pub shader: (usize, i64),
    /// Texture PPtrs by property, including empty slots.
    pub textures: BTreeMap<String, (usize, i64)>,
}
impl Session<'_> {
    /// Extract the positions and triangles of a supported Mesh.
    pub fn geometry(&self, path: &str, id: i64) -> Result<Geometry> {
        let f = self.serialized_file(path)?;
        let o = f
            .object(id)
            .filter(|o| o.class_id() == 43)
            .ok_or("not a mesh")?;
        mesh(f.bytes(o).ok_or("missing mesh")?)
    }
    /// Read material properties without loading shaders. Local texture IDs work with texture().
    pub fn material(&self, path: &str, id: i64) -> Result<Material> {
        let f = self.serialized_file(path)?;
        let o = f
            .object(id)
            .filter(|o| o.class_id() == 21)
            .ok_or("not a material")?;
        let b = f.bytes(o).ok_or("missing material")?;
        let mut p = 0;
        string(b, &mut p)?;
        let shader = reference(b, p)?;
        p += 12;
        let strings = |p: &mut usize, mul: usize| -> Result<()> {
            let n = word(b, *p)?;
            if n > 4096 {
                return Err("material list limit".into());
            }
            *p += 4;
            for _ in 0..n * mul {
                string(b, p)?;
            }
            Ok(())
        };
        let v = f
            .unity_version()
            .split('.')
            .take(2)
            .map(|n| n.parse::<u32>().unwrap_or(0))
            .collect::<Vec<_>>();
        if v.as_slice() >= &[2021, 3][..] {
            strings(&mut p, 1)?;
            strings(&mut p, 1)?;
        } else {
            string(b, &mut p)?;
        }
        p += 12;
        strings(&mut p, 2)?;
        strings(&mut p, 1)?;
        let n = word(b, p)?;
        if n > 4096 {
            return Err("material property limit".into());
        }
        p += 4;
        let mut textures = BTreeMap::new();
        for _ in 0..n {
            let key = string(b, &mut p)?;
            let r = reference(b, p)?;
            slice(b, p, 28)?;
            textures.insert(key.into(), r);
            p += 28;
        }
        Ok(Material { shader, textures })
    }
}
/// A scene node keyed by GameObject ID.
#[derive(Debug, Serialize)]
pub struct SceneNode {
    /// Object name.
    pub name: String,
    /// Parent GameObject, if local.
    pub parent: Option<i64>,
    /// Attached component references.
    pub components: Vec<String>,
}
impl Session<'_> {
    /// Map transforms to GameObjects. A flat parent map cannot recurse on cycles.
    pub fn scene(&self, path: &str) -> Result<BTreeMap<i64, SceneNode>> {
        let f = self.serialized_file(path)?;
        let mut parents = BTreeMap::new();
        let mut objects = BTreeMap::new();
        for o in f
            .objects()
            .iter()
            .filter(|o| matches!(o.class_id(), 4 | 224))
        {
            let b = f.bytes(o).ok_or("missing transform")?;
            let (file, owner) = reference(b, 0)?;
            let (parent_file, parent) = reference(b, 56 + 12 * word(b, 52)?)?;
            if file == 0 {
                objects.insert(o.path_id(), owner);
                if parent_file == 0 && parent != 0 {
                    parents.insert(owner, parent);
                }
            }
        }
        drop(f);
        let doc = self.open(path)?;
        let mut out = BTreeMap::new();
        for item in doc.items.iter().filter(|i| i.kind == "GameObject") {
            let id = item.fields["id"].as_i64().ok_or("missing GameObject ID")?;
            out.insert(
                id,
                SceneNode {
                    name: item.name.clone(),
                    parent: parents.get(&id).and_then(|p| objects.get(p)).copied(),
                    components: item.links.clone(),
                },
            );
        }
        Ok(out)
    }
}
