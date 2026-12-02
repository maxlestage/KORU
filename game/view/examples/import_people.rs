//! Turns Quaternius' free human kits (CC0) into `assets/people`: the pieces the 250
//! characters are made of, their textures and their poses, read by `koru_view::people`.
//!
//! The kits ("Universal Base Characters", "Modular Character Outfits – Fantasy" and
//! "Universal Animation Library", standard versions, from quaternius.itch.io) are unzipped
//! in one folder, given as the argument:
//!
//! `cargo run --release -p koru-view --example import_people -- /path/to/kits`
//!
//! Every piece is moved into the common standing (bind) pose, turned to face −Z, and kept
//! with its texture slot, its bones and their weights. The poses are, for every bone, the
//! transform from that standing pose: 10 frames of breathing, 16 of walking, 12 of jogging.

use std::path::{Path, PathBuf};

use image::{DynamicImage, RgbImage, imageops::FilterType};
use serde_json::Value;

type M = [[f32; 4]; 4];

/// The animated translation and rotation of each node, by name.
type Moves = std::collections::HashMap<String, (Option<Vec<f32>>, Option<Vec<f32>>)>;

const IDENTITY: M = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

fn mul(a: &M, b: &M) -> M {
    let mut m = [[0.0; 4]; 4];
    for (r, row) in m.iter_mut().enumerate() {
        for (c, v) in row.iter_mut().enumerate() {
            *v = (0..4).map(|k| a[r][k] * b[k][c]).sum();
        }
    }
    m
}

fn invert(m: &M) -> M {
    // An affine transform: invert the 3×3 part, then the translation.
    let a = |r: usize, c: usize| m[r][c];
    let det = a(0, 0) * (a(1, 1) * a(2, 2) - a(1, 2) * a(2, 1))
        - a(0, 1) * (a(1, 0) * a(2, 2) - a(1, 2) * a(2, 0))
        + a(0, 2) * (a(1, 0) * a(2, 1) - a(1, 1) * a(2, 0));
    let k = 1.0 / det;
    let mut r = IDENTITY;
    r[0][0] = (a(1, 1) * a(2, 2) - a(1, 2) * a(2, 1)) * k;
    r[0][1] = (a(0, 2) * a(2, 1) - a(0, 1) * a(2, 2)) * k;
    r[0][2] = (a(0, 1) * a(1, 2) - a(0, 2) * a(1, 1)) * k;
    r[1][0] = (a(1, 2) * a(2, 0) - a(1, 0) * a(2, 2)) * k;
    r[1][1] = (a(0, 0) * a(2, 2) - a(0, 2) * a(2, 0)) * k;
    r[1][2] = (a(0, 2) * a(1, 0) - a(0, 0) * a(1, 2)) * k;
    r[2][0] = (a(1, 0) * a(2, 1) - a(1, 1) * a(2, 0)) * k;
    r[2][1] = (a(0, 1) * a(2, 0) - a(0, 0) * a(2, 1)) * k;
    r[2][2] = (a(0, 0) * a(1, 1) - a(0, 1) * a(1, 0)) * k;
    for row in r.iter_mut().take(3) {
        row[3] = -(0..3).map(|j| row[j] * m[j][3]).sum::<f32>();
    }
    r
}

fn trs(t: &[f32], q: &[f32], s: &[f32]) -> M {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    let r = [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - z * w),
            2.0 * (x * z + y * w),
        ],
        [
            2.0 * (x * y + z * w),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - x * w),
        ],
        [
            2.0 * (x * z - y * w),
            2.0 * (y * z + x * w),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ];
    let mut m = IDENTITY;
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = r[i][j] * s[j];
        }
        m[i][3] = t[i];
    }
    m
}

fn apply(m: &M, p: [f32; 3], w: f32) -> [f32; 3] {
    let mut o = [0.0; 3];
    for (i, v) in o.iter_mut().enumerate() {
        *v = m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3] * w;
    }
    o
}

/// A half turn around Y: the kits face +Z, the game −Z.
const TURN: M = [
    [-1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, -1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

struct Gltf {
    json: Value,
    buffers: Vec<Vec<u8>>,
}

impl Gltf {
    fn load(path: &Path) -> Gltf {
        let b = std::fs::read(path).unwrap_or_else(|_| panic!("{}", path.display()));
        if b.starts_with(b"glTF") {
            let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
            let jl = u(12);
            let json: Value = serde_json::from_slice(&b[20..20 + jl]).unwrap();
            let bo = 20 + jl;
            let bl = u(bo);
            return Gltf {
                json,
                buffers: vec![b[bo + 8..bo + 8 + bl].to_vec()],
            };
        }
        let json: Value = serde_json::from_slice(&b).unwrap();
        let dir = path.parent().unwrap();
        let buffers = json["buffers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| std::fs::read(dir.join(x["uri"].as_str().unwrap())).unwrap())
            .collect();
        Gltf { json, buffers }
    }

    fn read(&self, i: u64) -> (Vec<f32>, usize) {
        let a = &self.json["accessors"][i as usize];
        let v = &self.json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        let buf = &self.buffers[v["buffer"].as_u64().unwrap_or(0) as usize];
        let n = match a["type"].as_str().unwrap() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            t => panic!("{t}"),
        };
        let normalized = a["normalized"].as_bool().unwrap_or(false);
        let (size, kind) = match a["componentType"].as_u64().unwrap() {
            5126 => (4, 'f'),
            5121 => (1, 'b'),
            5123 => (2, 'h'),
            5125 => (4, 'i'),
            k => panic!("{k}"),
        };
        let stride = v["byteStride"].as_u64().unwrap_or((size * n) as u64) as usize;
        let start = v["byteOffset"].as_u64().unwrap_or(0) as usize
            + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        let count = a["count"].as_u64().unwrap() as usize;
        let mut out = Vec::with_capacity(count * n);
        for e in 0..count {
            for c in 0..n {
                let o = start + e * stride + c * size;
                let b = &buf[o..o + size];
                out.push(match kind {
                    'f' => f32::from_le_bytes(b.try_into().unwrap()),
                    'b' if normalized => b[0] as f32 / 255.0,
                    'b' => b[0] as f32,
                    'h' if normalized => u16::from_le_bytes(b.try_into().unwrap()) as f32 / 65535.0,
                    'h' => u16::from_le_bytes(b.try_into().unwrap()) as f32,
                    _ => u32::from_le_bytes(b.try_into().unwrap()) as f32,
                });
            }
        }
        (out, n)
    }

    fn names(&self) -> Vec<String> {
        self.json["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["name"].as_str().unwrap_or("").to_owned())
            .collect()
    }

    /// The local translation and rotation of every animated node of `clip` at `time`, by
    /// node name.
    fn sample(&self, clip: &str, time: f32) -> Moves {
        let names = self.names();
        let anim = self.json["animations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"].as_str() == Some(clip))
            .unwrap_or_else(|| panic!("{clip}"));
        let mut out: Moves = std::collections::HashMap::new();
        for ch in anim["channels"].as_array().unwrap() {
            let sm = &anim["samplers"][ch["sampler"].as_u64().unwrap() as usize];
            let (ts, _) = self.read(sm["input"].as_u64().unwrap());
            let (vs, n) = self.read(sm["output"].as_u64().unwrap());
            let at = time.min(*ts.last().unwrap());
            let k = ts.iter().position(|&x| x >= at).unwrap_or(ts.len() - 1);
            let path = ch["target"]["path"].as_str().unwrap();
            let v: Vec<f32> = if k == 0 {
                vs[0..n].to_vec()
            } else {
                let u = ((at - ts[k - 1]) / (ts[k] - ts[k - 1]).max(1e-6)).clamp(0.0, 1.0);
                let a = &vs[(k - 1) * n..k * n];
                let mut b = vs[k * n..(k + 1) * n].to_vec();
                if path == "rotation" && a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() < 0.0 {
                    b.iter_mut().for_each(|x| *x = -*x);
                }
                let mut v: Vec<f32> = a
                    .iter()
                    .zip(&b)
                    .map(|(x, y)| x * (1.0 - u) + y * u)
                    .collect();
                if path == "rotation" {
                    let l = v.iter().map(|x| x * x).sum::<f32>().sqrt();
                    v.iter_mut().for_each(|x| *x /= l);
                }
                v
            };
            let e = out
                .entry(names[ch["target"]["node"].as_u64().unwrap() as usize].clone())
                .or_default();
            match path {
                "translation" => e.0 = Some(v),
                "rotation" => e.1 = Some(v),
                _ => {}
            }
        }
        out
    }

    /// The world matrix of every node at rest, the rotations of the bones named in `moves`
    /// replaced (and the translation of `root_bone`, scaled by `scale`).
    fn retarget(&self, moves: &Moves, root_bone: &str, scale: f32) -> Vec<M> {
        let nodes = self.json["nodes"].as_array().unwrap();
        let names = self.names();
        let f = |v: &Value, d: &[f32]| -> Vec<f32> {
            v.as_array()
                .map(|a| a.iter().map(|x| x.as_f64().unwrap() as f32).collect())
                .unwrap_or_else(|| d.to_vec())
        };
        let mut parent = vec![None; nodes.len()];
        for (i, n) in nodes.iter().enumerate() {
            for c in n["children"].as_array().into_iter().flatten() {
                parent[c.as_u64().unwrap() as usize] = Some(i);
            }
        }
        let local = |i: usize| {
            let mut t = f(&nodes[i]["translation"], &[0.0; 3]);
            let mut r = f(&nodes[i]["rotation"], &[0.0, 0.0, 0.0, 1.0]);
            let s = f(&nodes[i]["scale"], &[1.0; 3]);
            if let Some((mt, mr)) = moves.get(&names[i]) {
                if let Some(mr) = mr {
                    r = mr.clone();
                }
                if names[i] == root_bone
                    && let Some(mt) = mt
                {
                    t = mt.iter().map(|x| x * scale).collect();
                }
            }
            trs(&t, &r, &s)
        };
        let mut world: Vec<Option<M>> = vec![None; nodes.len()];
        fn get(
            i: usize,
            parent: &[Option<usize>],
            local: &dyn Fn(usize) -> M,
            w: &mut [Option<M>],
        ) -> M {
            if let Some(m) = w[i] {
                return m;
            }
            let m = match parent[i] {
                Some(p) => mul(&get(p, parent, local, w), &local(i)),
                None => local(i),
            };
            w[i] = Some(m);
            m
        }
        (0..nodes.len())
            .map(|i| get(i, &parent, &local, &mut world))
            .collect()
    }

    /// The world matrix of every node, at rest or in `clip` at `time` (seconds).
    fn pose(&self, clip: Option<&str>, time: f32) -> Vec<M> {
        let nodes = self.json["nodes"].as_array().unwrap();
        let f = |v: &Value, d: &[f32]| -> Vec<f32> {
            v.as_array()
                .map(|a| a.iter().map(|x| x.as_f64().unwrap() as f32).collect())
                .unwrap_or_else(|| d.to_vec())
        };
        let mut t: Vec<Vec<f32>> = nodes
            .iter()
            .map(|n| f(&n["translation"], &[0.0; 3]))
            .collect();
        let mut r: Vec<Vec<f32>> = nodes
            .iter()
            .map(|n| f(&n["rotation"], &[0.0, 0.0, 0.0, 1.0]))
            .collect();
        let mut s: Vec<Vec<f32>> = nodes.iter().map(|n| f(&n["scale"], &[1.0; 3])).collect();
        if let Some(clip) = clip {
            let anim = self.json["animations"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["name"].as_str() == Some(clip))
                .unwrap_or_else(|| panic!("{clip}"));
            for ch in anim["channels"].as_array().unwrap() {
                let sm = &anim["samplers"][ch["sampler"].as_u64().unwrap() as usize];
                let (ts, _) = self.read(sm["input"].as_u64().unwrap());
                let (vs, n) = self.read(sm["output"].as_u64().unwrap());
                let at = time.min(*ts.last().unwrap());
                let k = ts.iter().position(|&x| x >= at).unwrap_or(ts.len() - 1);
                let path = ch["target"]["path"].as_str().unwrap();
                let v: Vec<f32> = if k == 0 {
                    vs[0..n].to_vec()
                } else {
                    let u = ((at - ts[k - 1]) / (ts[k] - ts[k - 1]).max(1e-6)).clamp(0.0, 1.0);
                    let a = &vs[(k - 1) * n..k * n];
                    let mut b = vs[k * n..(k + 1) * n].to_vec();
                    if path == "rotation" && a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() < 0.0
                    {
                        b.iter_mut().for_each(|x| *x = -*x);
                    }
                    let mut v: Vec<f32> = a
                        .iter()
                        .zip(&b)
                        .map(|(x, y)| x * (1.0 - u) + y * u)
                        .collect();
                    if path == "rotation" {
                        let l = v.iter().map(|x| x * x).sum::<f32>().sqrt();
                        v.iter_mut().for_each(|x| *x /= l);
                    }
                    v
                };
                let node = ch["target"]["node"].as_u64().unwrap() as usize;
                match path {
                    "translation" => t[node] = v,
                    "rotation" => r[node] = v,
                    _ => s[node] = v,
                }
            }
        }
        let mut parent = vec![None; nodes.len()];
        for (i, n) in nodes.iter().enumerate() {
            for c in n["children"].as_array().into_iter().flatten() {
                parent[c.as_u64().unwrap() as usize] = Some(i);
            }
        }
        let mut world: Vec<Option<M>> = vec![None; nodes.len()];
        fn get(
            i: usize,
            parent: &[Option<usize>],
            local: &dyn Fn(usize) -> M,
            w: &mut [Option<M>],
        ) -> M {
            if let Some(m) = w[i] {
                return m;
            }
            let m = match parent[i] {
                Some(p) => mul(&get(p, parent, local, w), &local(i)),
                None => local(i),
            };
            w[i] = Some(m);
            m
        }
        let local = |i: usize| trs(&t[i], &r[i], &s[i]);
        (0..nodes.len())
            .map(|i| get(i, &parent, &local, &mut world))
            .collect()
    }
}

/// A piece of a character, in the standing pose, facing −Z.
struct Piece {
    name: String,
    slot: String,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    joints: Vec<[u8; 4]>,
    weights: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

/// Every primitive of the meshes of `file` whose name passes `keep`, as pieces named
/// `prefix` + mesh name, their slot given by `slot(material)`. `cut` keeps only the
/// triangles whose three vertices it accepts (by main bone name and position).
fn pieces(
    file: &Path,
    prefix: &str,
    bones: &[String],
    canon: &[M],
    keep: &dyn Fn(&str) -> bool,
    slot: &dyn Fn(&str) -> Option<String>,
    cut: &dyn Fn(&str, [f32; 3]) -> bool,
) -> Vec<Piece> {
    let g = Gltf::load(file);
    let names = g.names();
    let rest = g.pose(None, 0.0);
    let mut out = Vec::new();
    for node in g.json["nodes"].as_array().unwrap() {
        let (Some(mi), Some(si)) = (node["mesh"].as_u64(), node["skin"].as_u64()) else {
            continue;
        };
        let mesh = &g.json["meshes"][mi as usize];
        let mname = mesh["name"].as_str().unwrap_or("");
        if !keep(mname) {
            continue;
        }
        let skin = &g.json["skins"][si as usize];
        let sj: Vec<usize> = skin["joints"]
            .as_array()
            .unwrap()
            .iter()
            .map(|j| j.as_u64().unwrap() as usize)
            .collect();
        let (ibm, _) = g.read(skin["inverseBindMatrices"].as_u64().unwrap());
        let mats: Vec<M> = sj
            .iter()
            .enumerate()
            .map(|(k, &node)| {
                let c = &ibm[k * 16..k * 16 + 16];
                let mut m = [[0.0; 4]; 4];
                for (r, row) in m.iter_mut().enumerate() {
                    for (col, v) in row.iter_mut().enumerate() {
                        *v = c[col * 4 + r];
                    }
                }
                let b = bones
                    .iter()
                    .position(|b| *b == names[node])
                    .expect("a known bone");
                let _ = &rest;
                mul(&TURN, &mul(&canon[b], &m))
            })
            .collect();
        let map: Vec<u8> = sj
            .iter()
            .map(|&n| {
                bones
                    .iter()
                    .position(|b| *b == names[n])
                    .unwrap_or_else(|| panic!("bone {}", names[n])) as u8
            })
            .collect();
        for (pi, prim) in mesh["primitives"].as_array().unwrap().iter().enumerate() {
            let material = g.json["materials"][prim["material"].as_u64().unwrap() as usize]["name"]
                .as_str()
                .unwrap_or("");
            let Some(slot) = slot(material) else { continue };
            let at = |n: &str| prim["attributes"][n].as_u64().unwrap();
            let (pos, _) = g.read(at("POSITION"));
            let (nor, _) = g.read(at("NORMAL"));
            let (uv, _) = g.read(at("TEXCOORD_0"));
            let (jo, _) = g.read(at("JOINTS_0"));
            let (we, _) = g.read(at("WEIGHTS_0"));
            let (idx, _) = g.read(prim["indices"].as_u64().unwrap());
            let n = pos.len() / 3;
            let mut p = Piece {
                name: format!(
                    "{prefix}{mname}{}",
                    if pi > 0 {
                        format!(".{pi}")
                    } else {
                        String::new()
                    }
                ),
                slot,
                positions: Vec::new(),
                normals: Vec::new(),
                uvs: Vec::new(),
                joints: Vec::new(),
                weights: Vec::new(),
                indices: Vec::new(),
            };
            let mut main = Vec::with_capacity(n);
            for v in 0..n {
                let (mut q, mut m) = ([0.0f32; 3], [0.0f32; 3]);
                let mut js = [0u8; 4];
                let mut ws = [0.0f32; 4];
                let mut best = (0usize, -1.0f32);
                for k in 0..4 {
                    let w = we[v * 4 + k];
                    let j = jo[v * 4 + k] as usize;
                    js[k] = map[j];
                    ws[k] = w;
                    if w > best.1 {
                        best = (j, w);
                    }
                    if w > 0.0 {
                        let a = apply(&mats[j], [pos[v * 3], pos[v * 3 + 1], pos[v * 3 + 2]], 1.0);
                        let b = apply(&mats[j], [nor[v * 3], nor[v * 3 + 1], nor[v * 3 + 2]], 0.0);
                        for i in 0..3 {
                            q[i] += a[i] * w;
                            m[i] += b[i] * w;
                        }
                    }
                }
                let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-6);
                p.positions.push(q);
                p.normals.push([m[0] / l, m[1] / l, m[2] / l]);
                p.uvs.push([uv[v * 2], uv[v * 2 + 1]]);
                p.joints.push(js);
                p.weights.push(ws);
                main.push(names[sj[best.0]].clone());
            }
            for t in idx.chunks(3) {
                let tri = [t[0] as usize, t[1] as usize, t[2] as usize];
                if tri.iter().all(|&v| cut(&main[v], p.positions[v])) {
                    p.indices.extend(tri.iter().map(|&v| v as u32));
                }
            }
            out.push(compact(p));
        }
    }
    out
}

/// Drops the vertices no triangle uses.
fn compact(p: Piece) -> Piece {
    let mut map = vec![u32::MAX; p.positions.len()];
    let mut q = Piece {
        name: p.name,
        slot: p.slot,
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
        indices: Vec::new(),
    };
    for &i in &p.indices {
        let i = i as usize;
        if map[i] == u32::MAX {
            map[i] = q.positions.len() as u32;
            q.positions.push(p.positions[i]);
            q.normals.push(p.normals[i]);
            q.uvs.push(p.uvs[i]);
            q.joints.push(p.joints[i]);
            q.weights.push(p.weights[i]);
        }
        q.indices.push(map[i]);
    }
    q
}

fn save_jpeg(img: &RgbImage, path: &Path) {
    let mut f = std::fs::File::create(path).unwrap();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut f, 88)
        .encode_image(img)
        .unwrap();
}

fn rgb(path: &Path) -> RgbImage {
    image::open(path)
        .unwrap_or_else(|_| panic!("{}", path.display()))
        .to_rgb8()
}

fn resized(img: &RgbImage, size: u32) -> RgbImage {
    DynamicImage::ImageRgb8(img.clone())
        .resize_exact(size, size, FilterType::Lanczos3)
        .to_rgb8()
}

/// Hair in shades of grey, light, so that any colour can be laid over it.
fn grey(img: &RgbImage) -> RgbImage {
    let mut l: Vec<f32> = img
        .pixels()
        .map(|p| 0.3 * p[0] as f32 + 0.59 * p[1] as f32 + 0.11 * p[2] as f32)
        .collect();
    let mut sorted = l.clone();
    sorted.sort_by(f32::total_cmp);
    let top = sorted[sorted.len() * 97 / 100].max(1.0);
    for v in &mut l {
        *v = (*v / top * 235.0).min(255.0);
    }
    RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let v = l[(y * img.width() + x) as usize] as u8;
        image::Rgb([v, v, v])
    })
}

/// A lighter skin from a darker one, by the ratio of the two head textures.
fn lighter(img: &RgbImage, dark: &RgbImage, light: &RgbImage) -> RgbImage {
    let mean = |i: &RgbImage| {
        let mut s = [0.0f64; 3];
        for p in i.pixels() {
            for k in 0..3 {
                s[k] += p[k] as f64;
            }
        }
        let n = (i.width() * i.height()) as f64;
        [s[0] / n, s[1] / n, s[2] / n]
    };
    let (d, l) = (mean(dark), mean(light));
    let ratio = [l[0] / d[0], l[1] / d[1], l[2] / d[2]];
    RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y);
        image::Rgb([0, 1, 2].map(|k| (p[k] as f64 * ratio[k]).min(255.0) as u8))
    })
}

fn hsv(p: &image::Rgb<u8>) -> (f32, f32, f32) {
    let [r, g, b] = [p[0], p[1], p[2]].map(|c| c as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d < 1e-6 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    (h, if max > 0.0 { d / max } else { 0.0 }, max)
}

fn from_hsv(h: f32, s: f32, v: f32) -> image::Rgb<u8> {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match (h.rem_euclid(360.0) / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    image::Rgb([r, g, b].map(|u| ((u + m).clamp(0.0, 1.0) * 255.0) as u8))
}

/// A texture with the colours `pick` selects changed by `change` (hue, saturation, value).
fn recolour(
    img: &RgbImage,
    pick: impl Fn(f32, f32, f32) -> bool,
    change: impl Fn(f32, f32, f32) -> (f32, f32, f32),
) -> RgbImage {
    RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y);
        let (h, s, v) = hsv(p);
        if pick(h, s, v) {
            let (h, s, v) = change(h, s, v);
            from_hsv(h, s.clamp(0.0, 1.0), v.clamp(0.0, 1.0))
        } else {
            *p
        }
    })
}

fn main() {
    let kits = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "/tmp/claude-0/assets".to_owned()),
    );
    let out = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/people"));
    std::fs::create_dir_all(&out).unwrap();
    let ubc = kits.join("ubc/Universal Base Characters[Standard]");
    let base = ubc.join("Base Characters/Godot - UE");
    let textures = ubc.join("Base Characters/Textures");
    let hairs = ubc.join("Hairstyles/Rigged to Head Bone/glTF (Godot -Unreal)");
    let fits = kits.join("outfits/Modular Character Outfits - Fantasy[Standard]");
    let outfits = fits.join("Exports/glTF (Godot-Unreal)/Outfits");
    let anims =
        kits.join("ual/Universal Animation Library[Standard]/Unreal-Godot/UAL1_Standard.glb");

    let ual = Gltf::load(&anims);
    let uj: Vec<usize> = ual.json["skins"][0]["joints"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j.as_u64().unwrap() as usize)
        .collect();
    let unames = ual.names();
    let bones: Vec<String> = uj.iter().map(|&j| unames[j].clone()).collect();
    let ual_rest = ual.pose(None, 0.0);
    let ual_pelvis = ual_rest[uj[bones.iter().position(|b| b == "pelvis").unwrap()]][1][3];

    // Each sex stands on the skeleton of its outfits: every piece is put on it, and the
    // moves of the animation kit (rotations, and the hips scaled) are played on it.
    struct Skeleton {
        file: Gltf,
        nodes: Vec<usize>,
        rest: Vec<M>,
    }
    let skeleton = |file: &str| {
        let g = Gltf::load(&outfits.join(file));
        let names = g.names();
        let nodes: Vec<usize> = bones
            .iter()
            .map(|b| {
                names
                    .iter()
                    .position(|n| n == b)
                    .unwrap_or_else(|| panic!("{b}"))
            })
            .collect();
        let world = g.pose(None, 0.0);
        let rest = nodes.iter().map(|&n| world[n]).collect();
        Skeleton {
            file: g,
            nodes,
            rest,
        }
    };
    let skeletons = [skeleton("Male_Ranger.gltf"), skeleton("Female_Ranger.gltf")];

    let all = |_: &str| true;
    let any_cut = |_: &str, _: [f32; 3]| true;
    let mut list: Vec<Piece> = Vec::new();
    for (k, (sex, file)) in [
        ("m", "Superhero_Male_FullBody"),
        ("f", "Superhero_Female_FullBody"),
    ]
    .into_iter()
    .enumerate()
    {
        let path = base.join(format!("{file}.gltf"));
        let hair_slot = if sex == "m" { "hair_1" } else { "hair_2" };
        let mut ps = pieces(
            &path,
            &format!("{sex}_"),
            &bones,
            &skeletons[k].rest,
            &all,
            &|m: &str| {
                Some(match m {
                    "MI_Eyes" => "eye".to_owned(),
                    m if m.starts_with("MI_Hair") => hair_slot.to_owned(),
                    _ => format!("head_{sex}"),
                })
            },
            // Only the head of the body: the outfits are the rest.
            &|bone: &str, _p: [f32; 3]| bone == "Head" || bone == "neck_01",
        );
        for p in &mut ps {
            p.name = match p.slot.as_str() {
                "eye" => format!("{sex}_eyes"),
                s if s.starts_with("hair") => format!("{sex}_brows"),
                _ => format!("{sex}_head"),
            };
        }
        list.extend(ps);
    }
    for (file, name) in [
        ("Hair_Buzzed", "m_hair_buzzed"),
        ("Hair_SimpleParted", "m_hair_parted"),
        ("Hair_Beard", "m_beard"),
        ("Hair_Long", "f_hair_long"),
        ("Hair_Buns", "f_hair_buns"),
        ("Hair_BuzzedFemale", "f_hair_buzzed"),
    ] {
        let k = usize::from(name.starts_with('f'));
        let mut ps = pieces(
            &hairs.join(format!("{file}.gltf")),
            "",
            &bones,
            &skeletons[k].rest,
            &all,
            &|m: &str| Some(if m.ends_with('1') { "hair_1" } else { "hair_2" }.to_owned()),
            &any_cut,
        );
        for p in &mut ps {
            p.name = name.to_owned();
        }
        list.extend(ps);
    }
    for (k, (sex, file)) in [("m", "Male"), ("f", "Female")].into_iter().enumerate() {
        for outfit in ["Ranger", "Peasant"] {
            let lower = outfit.to_lowercase();
            let mut ps = pieces(
                &outfits.join(format!("{file}_{outfit}.gltf")),
                "",
                &bones,
                &skeletons[k].rest,
                // Trousers are the peasant's (straight, clean over sneakers).
                &|m: &str| {
                    !(m.contains("Hood")
                        || m.contains("Pauldron")
                        || (outfit == "Ranger" && (m.contains("Legs") || m.contains("Feet"))))
                },
                &|m: &str| {
                    Some(if m.contains("Regular") {
                        format!("skin_{sex}")
                    } else {
                        lower.clone()
                    })
                },
                // The shoes of the outfits give way to sneakers: what covers the shins
                // stays, down to above the ankle.
                &|bone: &str, p: [f32; 3]| {
                    !(bone.starts_with("foot") || bone.starts_with("ball")) && p[1] > 0.13
                },
            );
            for p in &mut ps {
                let part = if p.name.contains("Arms") {
                    "arms"
                } else if p.name.contains("Legs") || p.name.contains("Feet") {
                    "legs"
                } else {
                    "body"
                };
                p.name = format!("{sex}_{lower}_{part}");
            }
            list.extend(ps);
        }
    }

    // Textures: the heads, the hands lighter or darker, the hair in grey, the outfits.
    let tex = |p: &str| rgb(&textures.join(p));
    let heads = [
        (
            "m",
            tex("T_Superhero_Male_Ligh.png"),
            tex("T_Superhero_Male_Dark.png"),
        ),
        (
            "f",
            tex("T_Superhero_Female_Light_BaseColor.png"),
            tex("T_Superhero_Female_Dark_BaseColor.png"),
        ),
    ];
    for (sex, light, dark) in &heads {
        save_jpeg(
            &resized(light, 1024),
            &out.join(format!("head_{sex}_light.jpg")),
        );
        save_jpeg(
            &resized(dark, 1024),
            &out.join(format!("head_{sex}_dark.jpg")),
        );
        let skin = rgb(&fits.join(format!(
            "Textures/Base/T_Regular_{}_Dark_BaseColor.png",
            if *sex == "m" { "Male" } else { "Female" }
        )));
        save_jpeg(
            &resized(&skin, 256),
            &out.join(format!("skin_{sex}_dark.jpg")),
        );
        save_jpeg(
            &resized(&lighter(&skin, dark, light), 256),
            &out.join(format!("skin_{sex}_light.jpg")),
        );
    }
    save_jpeg(&resized(&tex("T_Eye_Brown.png"), 128), &out.join("eye.jpg"));
    for h in ["1", "2"] {
        let img = rgb(&ubc.join(format!("Hairstyles/Textures/T_Hair_{h}_BaseColor.png")));
        save_jpeg(
            &resized(&grey(&img), 512),
            &out.join(format!("hair_{h}.jpg")),
        );
    }
    // The outfits, and more colours of them: the ranger's green cloth dyed, the
    // peasant's light shirt and dark trousers dyed.
    let ranger = rgb(&fits.join("Textures/Ranger/T_Ranger_BaseColor.png"));
    let peasant = rgb(&fits.join("Textures/Peasant/T_Peasant_BaseColor.png"));
    let green = |h: f32, s: f32, _v: f32| (60.0..170.0).contains(&h) && s > 0.2;
    let light = |_h: f32, s: f32, v: f32| s < 0.4 && v > 0.5;
    let dark = |h: f32, s: f32, v: f32| v < 0.42 && (5.0..60.0).contains(&h) && s > 0.15;
    let save = |img: &RgbImage, name: &str| {
        save_jpeg(&resized(img, 512), &out.join(format!("{name}.jpg")))
    };
    save(&ranger, "ranger");
    save(
        &rgb(&fits.join("Textures/Ranger/T_Ranger_3_BaseColor.png")),
        "ranger_3",
    );
    save(
        &recolour(&ranger, green, |h, s, v| (h + 115.0, s * 0.9, v)),
        "ranger_blue",
    );
    save(
        &recolour(&ranger, green, |h, s, v| (h - 105.0, s, v * 0.95)),
        "ranger_red",
    );
    save(
        &recolour(&ranger, green, |h, s, v| (h + 160.0, s * 0.8, v)),
        "ranger_purple",
    );
    save(
        &recolour(&ranger, green, |h, s, v| (h, s * 0.12, v * 0.55)),
        "ranger_black",
    );
    save(&peasant, "peasant");
    save(
        &rgb(&fits.join("Textures/Peasant/T_Peasant_2_BaseColor.png")),
        "peasant_2",
    );
    save(
        &recolour(&peasant, light, |_, s, v| (205.0, 0.3 + s * 0.3, v)),
        "peasant_sky",
    );
    save(
        &recolour(&peasant, light, |h, s, v| {
            (h, s * 0.15, (v * 1.12).min(0.97))
        }),
        "peasant_white",
    );
    save(
        &recolour(&peasant, light, |_, s, v| (95.0, 0.25 + s * 0.3, v * 0.92)),
        "peasant_sage",
    );
    save(
        &recolour(&peasant, dark, |_, s, v| (222.0, 0.35 + s * 0.3, v * 1.1)),
        "pants_navy",
    );
    save(
        &recolour(&peasant, dark, |h, s, v| (h, s * 0.2, v * 0.75)),
        "pants_black",
    );
    save(
        &recolour(&peasant, dark, |_, s, v| (70.0, 0.3 + s * 0.3, v * 1.05)),
        "pants_olive",
    );
    save(
        &recolour(&peasant, dark, |h, s, v| (h, s * 0.08, v * 1.5)),
        "pants_grey",
    );

    let clips: [(&str, &str, f32, usize); 3] = [
        ("idle", "Idle_Loop", 2.5, 10),
        ("walk", "Walk_Loop", 1.333, 16),
        ("jog", "Jog_Fwd_Loop", 0.933, 12),
    ];
    let mut o = Vec::new();
    o.extend_from_slice(b"KORUPPL2");
    let u32le = |o: &mut Vec<u8>, x: usize| o.extend_from_slice(&(x as u32).to_le_bytes());
    let text = |o: &mut Vec<u8>, s: &str| {
        o.extend_from_slice(&(s.len() as u32).to_le_bytes());
        o.extend_from_slice(s.as_bytes());
    };
    u32le(&mut o, bones.len());
    for b in &bones {
        text(&mut o, b);
    }
    // For each sex: where each bone stands at rest, then the poses.
    for sk in &skeletons {
        for m in &sk.rest {
            for x in apply(&mul(&TURN, m), [0.0; 3], 1.0) {
                o.extend_from_slice(&x.to_le_bytes());
            }
        }
        let pelvis = sk.rest[bones.iter().position(|b| b == "pelvis").unwrap()][1][3];
        let back: Vec<M> = sk.rest.iter().map(|m| invert(&mul(&TURN, m))).collect();
        u32le(&mut o, clips.len());
        for (name, clip, length, frames) in clips {
            text(&mut o, name);
            u32le(&mut o, frames);
            for f in 0..frames {
                let moves = ual.sample(clip, length * f as f32 / frames as f32);
                let world = sk.file.retarget(&moves, "pelvis", pelvis / ual_pelvis);
                for (k, &node) in sk.nodes.iter().enumerate() {
                    let m = mul(&mul(&TURN, &world[node]), &back[k]);
                    for row in m.iter().take(3) {
                        for &x in row {
                            o.extend_from_slice(&x.to_le_bytes());
                        }
                    }
                }
            }
        }
    }
    u32le(&mut o, list.len());
    let mut total = 0;
    for p in &list {
        text(&mut o, &p.name);
        text(&mut o, &p.slot);
        u32le(&mut o, p.positions.len());
        total += p.positions.len();
        for v in 0..p.positions.len() {
            for x in p.positions[v] {
                o.extend_from_slice(&((x * 16000.0).round() as i16).to_le_bytes());
            }
            for x in p.normals[v] {
                o.push(((x * 127.0).round() as i8) as u8);
            }
            for x in p.uvs[v] {
                o.extend_from_slice(&((x * 16000.0).round() as i16).to_le_bytes());
            }
            o.extend_from_slice(&p.joints[v]);
            let sum: f32 = p.weights[v].iter().sum::<f32>().max(1e-6);
            for w in p.weights[v] {
                o.push((w / sum * 255.0).round() as u8);
            }
        }
        u32le(&mut o, p.indices.len());
        for &i in &p.indices {
            o.extend_from_slice(&(i as u16).to_le_bytes());
        }
    }
    std::fs::write(out.join("people.bin"), &o).unwrap();
    for p in &list {
        println!(
            "{:<16} {:<8} {:>6} vertices {:>6} triangles",
            p.name,
            p.slot,
            p.positions.len(),
            p.indices.len() / 3
        );
    }
    for (sk, sex) in skeletons.iter().zip(["m", "f"]) {
        for b in ["foot_l", "ball_l", "Head", "pelvis"] {
            let k = bones.iter().position(|x| x == b).unwrap();
            println!(
                "{sex} {b} at {:?}",
                apply(&mul(&TURN, &sk.rest[k]), [0.0; 3], 1.0)
            );
        }
    }
    println!("{} pieces, {total} vertices, {} bytes", list.len(), o.len());
}
