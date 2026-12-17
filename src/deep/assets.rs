//! Export supported previews in memory. The caller chooses all output paths.
use super::*;
impl MeshData {
    /// OBJ with original coordinate system and one-based indices.
    pub fn obj(&self) -> Result<String> {
        use std::fmt::Write;
        let mut s = String::new();
        for [x, y, z] in &self.geometry.positions {
            writeln!(s, "v {x} {y} {z}").unwrap()
        }
        for [x, y] in &self.uv {
            writeln!(s, "vt {x} {y}").unwrap()
        }
        for [x, y, z] in &self.normals {
            writeln!(s, "vn {x} {y} {z}").unwrap()
        }
        let n = self.geometry.positions.len();
        if !self.geometry.indices.len().is_multiple_of(3) {
            return Err("invalid triangles".into());
        }
        for face in self.geometry.indices.as_chunks::<3>().0 {
            s.push('f');
            for &j in face {
                if j as usize >= n {
                    return Err("invalid index".into());
                }
                let i = j + 1;
                write!(s, " {i}").unwrap();
                if self.uv.len() == n {
                    write!(s, "/{i}").unwrap()
                } else if self.normals.len() == n {
                    s.push('/')
                }
                if self.normals.len() == n {
                    write!(s, "/{i}").unwrap()
                }
            }
            s.push('\n')
        }
        Ok(s)
    }
    /// Static glTF 2.0 binary (GLB). Mirror X and reverse winding for handedness.
    pub fn glb(&self) -> Result<Vec<u8>> {
        let n = self.geometry.positions.len();
        let ix = &self.geometry.indices;
        if n == 0
            || n > 1_000_000
            || ix.is_empty()
            || ix.len() > 3_000_000
            || !ix.len().is_multiple_of(3)
            || ix.iter().any(|&v| v as usize >= n)
        {
            return Err("mesh limits".into());
        }
        let mut min = [f32::MAX; 3];
        let mut max = [f32::MIN; 3];
        let mut bin = Vec::new();
        for &[x, y, z] in &self.geometry.positions {
            for (i, v) in [-x, y, z].into_iter().enumerate() {
                if !v.is_finite() {
                    return Err("invalid position".into());
                }
                min[i] = min[i].min(v);
                max[i] = max[i].max(v);
                bin.extend(v.to_le_bytes())
            }
        }
        for f in ix.as_chunks::<3>().0 {
            for i in [f[0], f[2], f[1]] {
                bin.extend(i.to_le_bytes())
            }
        }
        let mut meta=serde_json::to_vec(&json!({"asset":{"version":"2.0"},"buffers":[{"byteLength":bin.len()}],
 "bufferViews":[{"buffer":0,"byteLength":12*n,"target":34962},{"buffer":0,"byteOffset":12*n,"byteLength":4*ix.len(),"target":34963}],
 "accessors":[{"bufferView":0,"componentType":5126,"count":n,"type":"VEC3","min":min,"max":max},{"bufferView":1,"componentType":5125,"count":ix.len(),"type":"SCALAR"}],
 "meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1}]}],"nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}],"scene":0})).map_err(|e|e.to_string())?;
        meta.resize(meta.len().next_multiple_of(4), 32);
        let mut out = b"glTF".to_vec();
        out.extend(2u32.to_le_bytes());
        out.extend(((28 + meta.len() + bin.len()) as u32).to_le_bytes());
        for (data, tag) in [(meta, b"JSON"), (bin, b"BIN\0")] {
            out.extend((data.len() as u32).to_le_bytes());
            out.extend(tag);
            out.extend(data)
        }
        Ok(out)
    }
}
impl Session<'_> {
    /// Hierarchy lookup by parent, preserving detached and root objects under None.
    pub fn hierarchy(&self, path: &str) -> Result<BTreeMap<Option<i64>, Vec<i64>>> {
        let mut groups = BTreeMap::<_, Vec<_>>::new();
        for (id, node) in self.scene(path)? {
            groups.entry(node.parent).or_default().push(id)
        }
        Ok(groups)
    }
    /// Serialized prefab roots and prefab instances. Stripped player data may contain neither.
    pub fn prefabs(&self, path: &str) -> Result<Vec<i64>> {
        let f = self.serialized_file(path)?;
        Ok(f.objects()
            .iter()
            .filter(|o| matches!(o.class_id(), 1001 | 1001480554))
            .map(|o| o.path_id())
            .collect())
    }
    /// Direct links for a selected Unity object, including material textures and shaders.
    pub fn asset_links(&self, path: &str, id: i64) -> Result<Vec<String>> {
        let d = self.open(path)?;
        let item = d
            .items
            .iter()
            .find(|r| r.fields["id"] == id)
            .ok_or("object missing")?;
        let mut links = item.links.clone();
        if item.kind == "Material" {
            let m = self.material(path, id)?;
            for (file, obj) in m.textures.into_values().chain([m.shader]) {
                if obj != 0 {
                    links.push(format!("{file}#object:{obj}"))
                }
            }
        } else if let Ok((_, refs)) = self.typed_object(path, id) {
            links.extend(refs)
        }
        links.sort();
        links.dedup();
        Ok(links)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn triangle() {
        let m = MeshData {
            geometry: Geometry {
                positions: vec![[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
                indices: vec![0, 1, 2],
            },
            uv: vec![],
            normals: vec![],
        };
        assert!(m.obj().unwrap().ends_with("f 1 2 3\n"));
        let glb = m.glb().unwrap();
        assert_eq!(&glb[..4], b"glTF");
        assert_eq!(word(&glb, 8).unwrap(), glb.len());
        let doc: Value = serde_json::from_slice(&glb[20..20 + word(&glb, 12).unwrap()]).unwrap();
        assert_eq!(doc["accessors"][0]["min"][0], -1.);
    }
}
