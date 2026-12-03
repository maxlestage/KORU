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
//! transform from that standing pose: 10 frames of breathing, 16 of walking, 12 of jogging, 12 of swimming, 10 of
//! treading water and 8 seated, hands forward (riding a horse, a bike, a quad).

use std::path::{Path, PathBuf};

use image::{DynamicImage, RgbImage, imageops::FilterType};
use serde_json::Value;

type M = [[f32; 4]; 4];

/// The animated translation and rotation of each node, by name.
/// Room around a limb: the bone from one point to another, and the radius at both ends.
type Room = Option<([f32; 3], [f32; 3], f32, f32)>;

/// How a garment's cloth is painted: position and normal at rest, grain, noise → shade.
type Cloth<'a> = &'a dyn Fn([f32; 3], [f32; 3], f32, f32) -> f32;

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
    /// The bone that carries each vertex most.
    main: Vec<u8>,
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
                main: Vec::new(),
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
                p.main.push(map[best.0]);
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
        main: Vec::new(),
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
            q.main.push(p.main[i]);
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

/// Where the bones stand, at rest, in the game's space: the landmarks the clothes are cut
/// and painted by.
struct Marks {
    at: std::collections::HashMap<String, [f32; 3]>,
}

impl Marks {
    fn get(&self, b: &str) -> [f32; 3] {
        self.at[b]
    }
    /// How far `p` is along the bone from `a` to `b` (0 at `a`, 1 at `b`).
    fn along(&self, p: [f32; 3], a: &str, b: &str) -> f32 {
        let (a, b) = (self.get(a), self.get(b));
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let l = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1] + (p[2] - a[2]) * d[2]) / l.max(1e-9)
    }
}

/// A garment: the part of the body it covers (`keep`, by main bone and position at rest),
/// smoothed (the muscles disappear under the cloth) and moved out along the normals by
/// `offset` metres. It keeps the body's bones, weights and texture coordinates.
/// A body made natural: the skin smoothed from the neck to the ankles (no more carved
/// muscles), then slimmed around each bone by `slim(bone)` (across, front to back), the
/// bones blending by their weights. The face, the hands and the feet do not move.
#[allow(clippy::needless_range_loop)]
fn naturalize(
    body: &mut Piece,
    bones: &[String],
    marks: &Marks,
    slim: &dyn Fn(&str) -> (f32, f32),
    passes: usize,
) {
    let fixed = |b: &str| {
        b == "Head"
            || b.starts_with("hand")
            || ["index", "middle", "pinky", "ring", "thumb", "foot", "ball"]
                .iter()
                .any(|f| b.starts_with(f))
    };
    // Weld the copies of a vertex along the texture seams.
    let mut weld: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    let mut group = Vec::with_capacity(body.positions.len());
    for q in &body.positions {
        let key = q.map(|x| (x * 20000.0).round() as i64);
        let next = weld.len();
        group.push(*weld.entry(key).or_insert(next));
    }
    let n = weld.len();
    let mut pos = vec![[0.0f32; 3]; n];
    let mut free = vec![true; n];
    let mut weights = vec![([0u8; 4], [0.0f32; 4]); n];
    for (v, &g) in group.iter().enumerate() {
        pos[g] = body.positions[v];
        weights[g] = (body.joints[v], body.weights[v]);
        if fixed(&bones[usize::from(body.main[v])]) {
            free[g] = false;
        }
    }
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); n];
    for t in body.indices.chunks(3) {
        let g = [
            group[t[0] as usize],
            group[t[1] as usize],
            group[t[2] as usize],
        ];
        for (a, b) in [(g[0], g[1]), (g[1], g[2]), (g[2], g[0])] {
            if !near[a].contains(&b) {
                near[a].push(b);
            }
            if !near[b].contains(&a) {
                near[b].push(a);
            }
        }
    }
    for pass in 0..passes * 2 {
        let k = if pass % 2 == 0 { 0.5 } else { -0.53 };
        let before = pos.clone();
        for g in 0..n {
            if !free[g] || near[g].is_empty() {
                continue;
            }
            let mut m = [0.0f32; 3];
            for &o in &near[g] {
                for i in 0..3 {
                    m[i] += before[o][i] / near[g].len() as f32;
                }
            }
            for i in 0..3 {
                pos[g][i] = before[g][i] + (m[i] - before[g][i]) * k;
            }
        }
    }
    // Slimmer around each bone (towards the bone, along its length).
    let child = |b: &str| -> Option<String> {
        let s = if b.ends_with("_l") || b.ends_with("_r") {
            &b[b.len() - 2..]
        } else {
            ""
        };
        Some(match b.trim_end_matches(s) {
            "upperarm" => format!("lowerarm{s}"),
            "lowerarm" => format!("hand{s}"),
            "thigh" => format!("calf{s}"),
            "calf" => format!("foot{s}"),
            "clavicle" => format!("upperarm{s}"),
            "pelvis" => "spine_01".to_owned(),
            "spine_01" => "spine_02".to_owned(),
            "spine_02" => "spine_03".to_owned(),
            "spine_03" => "neck_01".to_owned(),
            "neck_01" => "Head".to_owned(),
            _ => return None,
        })
    };
    for g in 0..n {
        if !free[g] {
            continue;
        }
        let q = pos[g];
        let (js, ws) = weights[g];
        let mut moved = [0.0f32; 3];
        let mut total = 0.0;
        for k in 0..4 {
            if ws[k] <= 0.0 {
                continue;
            }
            let b = bones[usize::from(js[k])].as_str();
            let target = match child(b) {
                Some(c) => {
                    let (a, e) = (marks.get(b), marks.get(&c));
                    let d = [e[0] - a[0], e[1] - a[1], e[2] - a[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).max(1e-9);
                    let t = (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1] + (q[2] - a[2]) * d[2])
                        / l)
                        .clamp(0.0, 1.0);
                    let c = [0, 1, 2].map(|i| a[i] + d[i] * t);
                    let (across, deep) = slim(b);
                    // Limbs shrink all round; the trunk across (x) and front to back (z).
                    let round = ["upperarm", "lowerarm", "thigh", "calf"]
                        .iter()
                        .any(|r| b.starts_with(r));
                    if round {
                        [0, 1, 2].map(|i| c[i] + (q[i] - c[i]) * across)
                    } else {
                        [
                            c[0] + (q[0] - c[0]) * across,
                            q[1],
                            c[2] + (q[2] - c[2]) * deep,
                        ]
                    }
                }
                None => q,
            };
            for i in 0..3 {
                moved[i] += target[i] * ws[k];
            }
            total += ws[k];
        }
        if total > 0.0 {
            pos[g] = moved.map(|x| x / total);
        }
    }
    // Back on the vertices, with fresh normals.
    let mut normal = vec![[0.0f32; 3]; n];
    for t in body.indices.chunks(3) {
        let g = [
            group[t[0] as usize],
            group[t[1] as usize],
            group[t[2] as usize],
        ];
        let (a, b, c) = (pos[g[0]], pos[g[1]], pos[g[2]]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let f = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        for &x in &g {
            for i in 0..3 {
                normal[x][i] += f[i];
            }
        }
    }
    for (v, &g) in group.iter().enumerate() {
        if !free[g] {
            continue;
        }
        let m = normal[g];
        let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-9);
        let mut m = m.map(|x| x / l);
        let old = body.normals[v];
        if m[0] * old[0] + m[1] * old[1] + m[2] * old[2] < 0.0 {
            m = m.map(|x| -x);
        }
        body.normals[v] = m;
        body.positions[v] = pos[g];
    }
}

/// A garment made of rings around a path (the trunk, an arm): each ring follows the body
/// where it is cut (the farthest skin in each direction, of the bones `allowed`), a little
/// away from it, smoothed around and along. From the top down, the cloth narrows at most
/// `slack` metres per ring: it drapes from the chest (men) or follows the waist (women).
/// Texture coordinates: `u` around in `[u0, u1]`, `v` along in `[v0, v1]`.
#[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
fn tube(
    body: &Piece,
    bones: &[String],
    allowed: &dyn Fn(&str, [f32; 3]) -> bool,
    weigh: &dyn Fn(&str) -> bool,
    path: &[[f32; 3]],
    reference: [f32; 3],
    offset: f32,
    slack: f32,
    flare: f32,
    uv: [f32; 4],
    name: &str,
    slot: &str,
) -> Piece {
    const BINS: usize = 32;
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let norm = |a: [f32; 3]| {
        let l = dot(a, a).sqrt().max(1e-9);
        [a[0] / l, a[1] / l, a[2] / l]
    };
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let rings = path.len();
    // The frame of each ring.
    let frames: Vec<([f32; 3], [f32; 3], [f32; 3])> = (0..rings)
        .map(|i| {
            let t = if i + 1 < rings {
                sub(path[i + 1], path[i])
            } else {
                sub(path[i], path[i - 1])
            };
            let t = norm(t);
            let e1 = norm(sub(
                reference,
                [
                    t[0] * dot(reference, t),
                    t[1] * dot(reference, t),
                    t[2] * dot(reference, t),
                ],
            ));
            let e2 = cross(t, e1);
            (t, e1, e2)
        })
        .collect();
    let spacing = (0..rings - 1)
        .map(|i| dot(sub(path[i + 1], path[i]), sub(path[i + 1], path[i])).sqrt())
        .sum::<f32>()
        / (rings - 1) as f32;
    let band = spacing * 0.75;
    let kept: Vec<usize> = (0..body.positions.len())
        .filter(|&v| allowed(&bones[usize::from(body.main[v])], body.positions[v]))
        .collect();
    let sources: Vec<usize> = (0..body.positions.len())
        .filter(|&v| weigh(&bones[usize::from(body.main[v])]))
        .collect();
    let mut radius = vec![[f32::NAN; BINS]; rings];
    for i in 0..rings {
        let (t, e1, e2) = frames[i];
        for &v in &kept {
            let d = sub(body.positions[v], path[i]);
            let along = dot(d, t);
            if along.abs() > band {
                continue;
            }
            let (a, b) = (dot(d, e1), dot(d, e2));
            let r = (a * a + b * b).sqrt();
            let angle = b.atan2(a).rem_euclid(std::f32::consts::TAU);
            let k = ((angle / std::f32::consts::TAU) * BINS as f32) as usize % BINS;
            if radius[i][k].is_nan() || r > radius[i][k] {
                radius[i][k] = r;
            }
        }
        // Empty directions: from their neighbours around (an empty ring: from the next
        // ones, below).
        if radius[i].iter().all(|r| r.is_nan()) {
            continue;
        }
        for _ in 0..BINS {
            let before = radius[i];
            for k in 0..BINS {
                if before[k].is_nan() {
                    let (l, r) = (before[(k + BINS - 1) % BINS], before[(k + 1) % BINS]);
                    radius[i][k] = match (l.is_nan(), r.is_nan()) {
                        (false, false) => (l + r) / 2.0,
                        (false, true) => l,
                        (true, false) => r,
                        _ => f32::NAN,
                    };
                }
            }
        }
    }
    for i in (0..rings).rev() {
        if radius[i].iter().all(|r| r.is_nan()) {
            radius[i] = if i + 1 < rings {
                radius[i + 1]
            } else {
                [0.05; BINS]
            };
        }
    }
    // Smooth around, then along (never inside the skin), then drape from the top down.
    let raw = radius.clone();
    for _ in 0..2 {
        for i in 0..rings {
            let r = radius[i];
            for k in 0..BINS {
                radius[i][k] = (r[(k + BINS - 1) % BINS] + 2.0 * r[k] + r[(k + 1) % BINS]) / 4.0;
            }
        }
        let r = radius.clone();
        for i in 1..rings - 1 {
            for k in 0..BINS {
                radius[i][k] = (r[i - 1][k] + 2.0 * r[i][k] + r[i + 1][k]) / 4.0;
            }
        }
    }
    for i in 0..rings {
        for k in 0..BINS {
            radius[i][k] = radius[i][k].max(raw[i][k]);
        }
    }
    for i in 1..rings {
        for k in 0..BINS {
            radius[i][k] = radius[i][k].max(radius[i - 1][k] - slack);
        }
    }
    let mut p = Piece {
        name: name.to_owned(),
        slot: slot.to_owned(),
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
        main: Vec::new(),
        indices: Vec::new(),
    };
    for i in 0..rings {
        let (_, e1, e2) = frames[i];
        let along = i as f32 / (rings - 1) as f32;
        let grow = 1.0 + flare * along.powi(2);
        // A little more room at the end, over what is worn under it.
        let room = if slack > 0.0 {
            0.012 * ((along - 0.75) / 0.25).clamp(0.0, 1.0)
        } else {
            0.0
        };
        for k in 0..=BINS {
            let a = k as f32 / BINS as f32 * std::f32::consts::TAU;
            let dir = [0, 1, 2].map(|j| e1[j] * a.cos() + e2[j] * a.sin());
            let r = radius[i][k % BINS] * grow + offset + room;
            let q = [0, 1, 2].map(|j| path[i][j] + dir[j] * r);
            // Bones and weights: those of the nearest skin, blended over eight points, so
            // that the cloth moves in one piece.
            let mut near: Vec<(f32, usize)> = sources
                .iter()
                .map(|&x| {
                    let d = sub(body.positions[x], q);
                    (dot(d, d), x)
                })
                .collect();
            let k = near.len().min(8);
            near.select_nth_unstable_by(k.saturating_sub(1), |a, b| a.0.total_cmp(&b.0));
            let mut sum: std::collections::HashMap<u8, f32> = std::collections::HashMap::new();
            for &(_, x) in &near[..k] {
                for j in 0..4 {
                    *sum.entry(body.joints[x][j]).or_default() += body.weights[x][j];
                }
            }
            let mut best: Vec<(u8, f32)> = sum.into_iter().collect();
            best.sort_by(|a, b| b.1.total_cmp(&a.1));
            best.truncate(4);
            let total: f32 = best.iter().map(|b| b.1).sum::<f32>().max(1e-6);
            let mut joints = [0u8; 4];
            let mut weights = [0.0f32; 4];
            for (j, (bone, w)) in best.iter().enumerate() {
                joints[j] = *bone;
                weights[j] = w / total;
            }
            let main = best.first().map_or(0, |b| b.0);
            p.positions.push(q);
            p.normals.push(dir);
            p.uvs.push([
                uv[0] + (uv[1] - uv[0]) * k as f32 / BINS as f32,
                uv[2] + (uv[3] - uv[2]) * i as f32 / (rings - 1) as f32,
            ]);
            p.joints.push(joints);
            p.weights.push(weights);
            p.main.push(main);
        }
    }
    let w = (BINS + 1) as u32;
    for i in 0..rings as u32 - 1 {
        for k in 0..BINS as u32 {
            let (a, b) = (i * w + k, i * w + k + 1);
            let (c, d) = (a + w, b + w);
            p.indices.extend([a, c, b, b, c, d]);
        }
    }
    p
}

/// Pieces joined into one.
fn join(name: &str, slot: &str, parts: Vec<Piece>) -> Piece {
    let mut out = Piece {
        name: name.to_owned(),
        slot: slot.to_owned(),
        positions: Vec::new(),
        normals: Vec::new(),
        uvs: Vec::new(),
        joints: Vec::new(),
        weights: Vec::new(),
        main: Vec::new(),
        indices: Vec::new(),
    };
    for p in parts {
        let base = out.positions.len() as u32;
        out.positions.extend(p.positions);
        out.normals.extend(p.normals);
        out.uvs.extend(p.uvs);
        out.joints.extend(p.joints);
        out.weights.extend(p.weights);
        out.main.extend(p.main);
        out.indices.extend(p.indices.iter().map(|i| i + base));
    }
    out
}

/// A woman's shape: a rounder bust, wider hips, smoothly, on the skin at rest.
fn feminine(body: &mut Piece, bones: &[String], marks: &Marks) {
    let chest = marks.get("spine_03");
    let pelvis = marks.get("pelvis")[1];
    // Where the bust is fullest: the frontmost skin of the chest.
    let bust_y = body
        .positions
        .iter()
        .filter(|p| p[0].abs() < 0.12 && p[1] > chest[1] - 0.05 && p[1] < chest[1] + 0.08)
        .min_by(|a, b| a[2].total_cmp(&b[2]))
        .map_or(chest[1] + 0.02, |p| p[1]);
    for v in 0..body.positions.len() {
        let b = bones[usize::from(body.main[v])].as_str();
        let q = body.positions[v];
        // The bust: two soft rounds forward, each side of the middle.
        if (b.starts_with("spine") || b.starts_with("clavicle")) && q[2] < chest[2] {
            let mut push = 0.0f32;
            for side in [-1.0f32, 1.0] {
                let dx = q[0] - side * 0.085;
                let dy = q[1] - bust_y;
                let d2 = (dx * dx) / (0.075f32 * 0.075) + (dy * dy) / (0.07f32 * 0.07);
                push += 0.028 * (-d2).exp();
            }
            body.positions[v][2] -= push;
            body.positions[v][1] -= push * 0.25;
        }
        // The hips: wider and rounder around the top of the thighs.
        if b == "pelvis" || b.starts_with("thigh") || b == "spine_01" {
            let dy = (q[1] - (pelvis - 0.03)) / 0.11;
            let k = 0.13 * (-dy * dy).exp();
            body.positions[v][0] *= 1.0 + k;
            if q[2] > 0.0 {
                body.positions[v][2] += q[2] * k * 0.6;
            }
        }
    }
}

/// How a garment hangs: its distance from the skin, how much it is smoothed, the least
/// room it leaves around a limb (`room`: a bone from `a` to `b` and a radius at both ends),
/// whether it drapes straight down the front and the back of the chest, and the height of
/// a straight bottom hem.
struct Fit<'a> {
    offset: f32,
    passes: usize,
    room: &'a dyn Fn(&str, [f32; 3]) -> Room,
    /// From where to where the cloth drapes, and how much (1: straight down).
    drape: Option<(f32, f32, f32)>,
    hem: Option<f32>,
    /// A band of cloth hanging straight from the bottom edge, this long: the hips are
    /// covered in one piece, not leg by leg.
    skirt: Option<(f32, f32)>,
}

#[allow(clippy::needless_range_loop)]
fn shell(
    body: &Piece,
    bones: &[String],
    name: &str,
    slot: &str,
    keep: &dyn Fn(&str, [f32; 3]) -> bool,
    fit: &Fit<'_>,
) -> Piece {
    let (offset, passes) = (fit.offset, fit.passes);
    let kept: Vec<bool> = (0..body.positions.len())
        .map(|v| keep(&bones[usize::from(body.main[v])], body.positions[v]))
        .collect();
    let mut p = Piece {
        name: name.to_owned(),
        slot: slot.to_owned(),
        positions: body.positions.clone(),
        normals: body.normals.clone(),
        uvs: body.uvs.clone(),
        joints: body.joints.clone(),
        weights: body.weights.clone(),
        main: body.main.clone(),
        indices: Vec::new(),
    };
    for t in body.indices.chunks(3) {
        if t.iter().all(|&v| kept[v as usize]) {
            p.indices.extend_from_slice(t);
        }
    }
    let mut p = compact(p);
    // Weld the copies of a vertex along the texture seams: they move together.
    let mut weld: std::collections::HashMap<[i64; 3], usize> = std::collections::HashMap::new();
    let mut group = Vec::with_capacity(p.positions.len());
    for q in &p.positions {
        let key = q.map(|x| (x * 20000.0).round() as i64);
        let next = weld.len();
        group.push(*weld.entry(key).or_insert(next));
    }
    let n = weld.len();
    let mut pos = vec![[0.0f32; 3]; n];
    for (v, &g) in group.iter().enumerate() {
        pos[g] = p.positions[v];
    }
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); n];
    for t in p.indices.chunks(3) {
        let g = [
            group[t[0] as usize],
            group[t[1] as usize],
            group[t[2] as usize],
        ];
        for (a, b) in [(g[0], g[1]), (g[1], g[2]), (g[2], g[0])] {
            if !near[a].contains(&b) {
                near[a].push(b);
            }
            if !near[b].contains(&a) {
                near[b].push(a);
            }
        }
    }
    // The edges of the garment (its hems) stay where they are.
    let mut edge_count: std::collections::HashMap<(usize, usize), u32> =
        std::collections::HashMap::new();
    for t in p.indices.chunks(3) {
        let g = [
            group[t[0] as usize],
            group[t[1] as usize],
            group[t[2] as usize],
        ];
        for (a, b) in [(g[0], g[1]), (g[1], g[2]), (g[2], g[0])] {
            *edge_count.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let mut hem = vec![false; n];
    for ((a, b), c) in &edge_count {
        if *c == 1 {
            hem[*a] = true;
            hem[*b] = true;
        }
    }
    // Taubin smoothing: smooth without shrinking.
    for pass in 0..passes * 2 {
        let k = if pass % 2 == 0 { 0.5 } else { -0.53 };
        let before = pos.clone();
        for g in 0..n {
            if hem[g] || near[g].is_empty() {
                continue;
            }
            let mut m = [0.0f32; 3];
            for &o in &near[g] {
                for i in 0..3 {
                    m[i] += before[o][i] / near[g].len() as f32;
                }
            }
            for i in 0..3 {
                pos[g][i] = before[g][i] + (m[i] - before[g][i]) * k;
            }
        }
    }
    // The bone of each welded vertex.
    let mut main = vec![0u8; n];
    for (v, &g) in group.iter().enumerate() {
        main[g] = p.main[v];
    }
    let name_of = |g: usize| bones[usize::from(main[g])].as_str();
    // Draping: the cloth falls straight from the chest (front) and the shoulder blades
    // (back) down to the hem, instead of following the belly and the waist.
    if let Some((low, high, amount)) = fit.drape {
        let bin = |x: f32| (x * 60.0).round() as i64;
        let mut front: std::collections::HashMap<i64, Vec<(f32, f32)>> =
            std::collections::HashMap::new();
        let mut back: std::collections::HashMap<i64, Vec<(f32, f32)>> =
            std::collections::HashMap::new();
        for g in 0..n {
            let b = name_of(g);
            if !(b.starts_with("spine") || b == "pelvis" || b.starts_with("clavicle")) {
                continue;
            }
            let q = pos[g];
            if q[1] > low && q[1] < high {
                let side = if q[2] < 0.0 { &mut front } else { &mut back };
                side.entry(bin(q[0])).or_default().push((q[1], q[2]));
            }
        }
        for g in 0..n {
            let b = name_of(g);
            if !(b.starts_with("spine") || b == "pelvis" || b.starts_with("clavicle")) {
                continue;
            }
            let q = pos[g];
            if q[1] <= low - 0.08 || q[1] >= high {
                continue;
            }
            let k = bin(q[0]);
            if q[2] < 0.0 {
                if let Some(c) = front.get(&k) {
                    let most = c
                        .iter()
                        .filter(|(y, _)| *y >= q[1])
                        .map(|(_, z)| *z)
                        .fold(q[2], f32::min);
                    pos[g][2] = q[2] + (most - q[2]) * amount;
                }
            } else if let Some(c) = back.get(&k) {
                let most = c
                    .iter()
                    .filter(|(y, _)| *y >= q[1])
                    .map(|(_, z)| *z)
                    .fold(q[2], f32::max);
                pos[g][2] = q[2] + (most - q[2]) * amount;
            }
        }
    }
    // Room around the limbs: sleeves and trouser legs are tubes, not skin.
    for g in 0..n {
        if let Some((a, b, ra, rb)) = (fit.room)(name_of(g), pos[g]) {
            let q = pos[g];
            let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).max(1e-9);
            let t = (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1] + (q[2] - a[2]) * d[2]) / l)
                .clamp(0.0, 1.0);
            let c = [0, 1, 2].map(|i| a[i] + d[i] * t);
            let r = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
            let len = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
            let want = ra + (rb - ra) * t;
            if len > 1e-5 && len < want {
                pos[g] = [0, 1, 2].map(|i| c[i] + r[i] / len * want);
            }
        }
    }
    // Straight cuffs: the edge of a sleeve or a trouser leg lies across its limb.
    let mut ends: std::collections::HashMap<u8, Vec<(usize, f32)>> =
        std::collections::HashMap::new();
    for g in 0..n {
        if !hem[g] {
            continue;
        }
        if let Some((a, b, _, _)) = (fit.room)(name_of(g), pos[g]) {
            let q = pos[g];
            let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).max(1e-9);
            let t = ((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1] + (q[2] - a[2]) * d[2]) / l;
            if t > 0.2 {
                ends.entry(main[g]).or_default().push((g, t));
            }
        }
    }
    for (_, list) in ends {
        let mean = list.iter().map(|(_, t)| t).sum::<f32>() / list.len() as f32;
        for (g, t) in list {
            if (t - mean).abs() < 0.2
                && let Some((a, b, _, _)) = (fit.room)(name_of(g), pos[g])
            {
                let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                pos[g] = [0, 1, 2].map(|i| pos[g][i] + d[i] * (mean - t));
            }
        }
    }
    // A straight bottom hem.
    if let Some(y) = fit.hem {
        for g in 0..n {
            if hem[g] && pos[g][1] < y + 0.06 {
                pos[g][1] = y - 0.01;
            }
        }
    }
    // Normals of the smooth shape, turned the way the body's looked.
    let mut normal = vec![[0.0f32; 3]; n];
    for t in p.indices.chunks(3) {
        let g = [
            group[t[0] as usize],
            group[t[1] as usize],
            group[t[2] as usize],
        ];
        let (a, b, c) = (pos[g[0]], pos[g[1]], pos[g[2]]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let f = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        for &x in &g {
            for i in 0..3 {
                normal[x][i] += f[i];
            }
        }
    }
    for (v, &g) in group.iter().enumerate() {
        let mut m = normal[g];
        let l = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt().max(1e-9);
        m = m.map(|x| x / l);
        let old = p.normals[v];
        if m[0] * old[0] + m[1] * old[1] + m[2] * old[2] < 0.0 {
            m = m.map(|x| -x);
        }
        p.normals[v] = m;
        p.positions[v] = [0, 1, 2].map(|i| pos[g][i] + m[i] * offset);
    }
    if let (Some((length, spread)), Some(cut)) = (fit.skirt, fit.hem) {
        // The bottom edge, as one ring around the hips, in order.
        let mut ring: Vec<usize> = Vec::new();
        let mut seen = vec![false; n];
        for (v, &g) in group.iter().enumerate() {
            if hem[g] && !seen[g] && p.positions[v][1] < cut + 0.02 {
                seen[g] = true;
                ring.push(v);
            }
        }
        if ring.len() > 8 {
            let cx = ring.iter().map(|&v| p.positions[v][0]).sum::<f32>() / ring.len() as f32;
            let cz = ring.iter().map(|&v| p.positions[v][2]).sum::<f32>() / ring.len() as f32;
            let angle = |v: usize| (p.positions[v][2] - cz).atan2(p.positions[v][0] - cx);
            ring.sort_by(|&a, &b| angle(a).total_cmp(&angle(b)));
            let base = p.positions.len() as u32;
            for (k, &v) in ring.iter().enumerate() {
                let q = p.positions[v];
                let out = [q[0] - cx, 0.0, q[2] - cz];
                let l = (out[0] * out[0] + out[2] * out[2]).sqrt().max(1e-6);
                let out = [out[0] / l, 0.0, out[2] / l];
                // A wide skirt falls in pleats: the flare alternates around the hem.
                let pleat = if spread > 0.05 {
                    if k % 2 == 0 { 1.18 } else { 0.82 }
                } else {
                    1.0
                };
                for (dy, flare) in [(0.0, 0.0), (length, spread * pleat)] {
                    p.positions
                        .push([q[0] + out[0] * flare, q[1] - dy, q[2] + out[2] * flare]);
                    p.normals.push(out);
                    p.uvs.push(p.uvs[v]);
                    p.joints.push(p.joints[v]);
                    p.weights.push(p.weights[v]);
                    p.main.push(p.main[v]);
                }
                let next = ((k + 1) % ring.len()) as u32;
                let (a, b) = (base + k as u32 * 2, base + next * 2);
                p.indices.extend([a, b, a + 1, b, b + 1, a + 1]);
            }
        }
    }
    p
}

fn hash2(x: i64, y: i64) -> f32 {
    let mut h = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)) as u64;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// The cloth of a garment, painted where its triangles lie in the texture: shades of light
/// grey (the colour comes from the character), with its seams, ribs, pockets and hems,
/// placed by the position and normal of the body at rest.
fn paint(pieces: &[&Piece], size: u32, cloth: Cloth<'_>) -> RgbImage {
    let mut img = RgbImage::from_pixel(size, size, image::Rgb([235, 235, 235]));
    let s = size as f32;
    for p in pieces {
        for t in p.indices.chunks(3) {
            let v = [t[0] as usize, t[1] as usize, t[2] as usize];
            let uv = v.map(|i| [p.uvs[i][0] * s, p.uvs[i][1] * s]);
            let area = (uv[1][0] - uv[0][0]) * (uv[2][1] - uv[0][1])
                - (uv[1][1] - uv[0][1]) * (uv[2][0] - uv[0][0]);
            if area.abs() < 1e-9 {
                continue;
            }
            let lo = [0, 1].map(|k| {
                uv.iter()
                    .map(|q| q[k])
                    .fold(f32::MAX, f32::min)
                    .floor()
                    .max(0.0) as i64
                    - 1
            });
            let hi = [0, 1].map(|k| {
                (uv.iter().map(|q| q[k]).fold(f32::MIN, f32::max).ceil() as i64 + 1)
                    .min(size as i64 - 1)
            });
            for y in lo[1].max(0)..=hi[1] {
                for x in lo[0].max(0)..=hi[0] {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let w0 = ((uv[1][0] - px) * (uv[2][1] - py)
                        - (uv[1][1] - py) * (uv[2][0] - px))
                        / area;
                    let w1 = ((uv[2][0] - px) * (uv[0][1] - py)
                        - (uv[2][1] - py) * (uv[0][0] - px))
                        / area;
                    let w2 = 1.0 - w0 - w1;
                    // A pixel of margin: no seams between the islands.
                    if w0 < -0.06 || w1 < -0.06 || w2 < -0.06 {
                        continue;
                    }
                    let q = [0, 1, 2].map(|k| {
                        p.positions[v[0]][k] * w0
                            + p.positions[v[1]][k] * w1
                            + p.positions[v[2]][k] * w2
                    });
                    let n = [0, 1, 2].map(|k| {
                        p.normals[v[0]][k] * w0 + p.normals[v[1]][k] * w1 + p.normals[v[2]][k] * w2
                    });
                    let grain = hash2(x, y) * 0.5 + hash2(x / 3, y / 3) * 0.5;
                    let g = cloth(q, n, grain, hash2(x + y, y - x)).clamp(0.0, 1.0);
                    let c = (g * 255.0) as u8;
                    img.put_pixel(x as u32, y as u32, image::Rgb([c, c, c]));
                }
            }
        }
    }
    img
}

/// A soft line: 1 on the line at `d` = 0, fading over `width`.
fn line(d: f32, width: f32) -> f32 {
    (1.0 - d.abs() / width).max(0.0)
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

    // Each sex stands on the skeleton of its body: every piece is put on it, and the moves
    // of the animation kit (rotations, and the hips scaled) are played on it.
    struct Skeleton {
        file: Gltf,
        nodes: Vec<usize>,
        rest: Vec<M>,
    }
    let bodies = ["Superhero_Male_FullBody", "Superhero_Female_FullBody"];
    let skeleton = |file: &str| {
        let g = Gltf::load(&base.join(format!("{file}.gltf")));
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
    let skeletons = [skeleton(bodies[0]), skeleton(bodies[1])];

    let all = |_: &str| true;
    let any_cut = |_: &str, _: [f32; 3]| true;
    let mut list: Vec<Piece> = Vec::new();
    let mut clothes: Vec<(String, Vec<usize>)> = Vec::new();
    for (k, sex) in ["m", "f"].into_iter().enumerate() {
        let sk = &skeletons[k];
        let marks = Marks {
            at: bones
                .iter()
                .enumerate()
                .map(|(i, b)| (b.clone(), apply(&mul(&TURN, &sk.rest[i]), [0.0; 3], 1.0)))
                .collect(),
        };
        let hair_slot = if sex == "m" { "hair_1" } else { "hair_2" };
        let mut ps = pieces(
            &base.join(format!("{}.gltf", bodies[k])),
            &format!("{sex}_"),
            &bones,
            &sk.rest,
            &all,
            &|m: &str| {
                Some(match m {
                    "MI_Eyes" => "eye".to_owned(),
                    m if m.starts_with("MI_Hair") => hair_slot.to_owned(),
                    _ => format!("head_{sex}"),
                })
            },
            // The whole body but the feet: the sneakers are there.
            &|bone: &str, _p: [f32; 3]| !(bone.starts_with("foot") || bone.starts_with("ball")),
        );
        for p in &mut ps {
            p.name = match p.slot.as_str() {
                "eye" => format!("{sex}_eyes"),
                s if s.starts_with("hair") => format!("{sex}_brows"),
                _ => format!("{sex}_body"),
            };
        }
        // Natural bodies: young people, not superheroes.
        let slim = |b: &str| -> (f32, f32) {
            let male = sex == "m";
            let part = b.trim_end_matches("_l").trim_end_matches("_r");
            match (part, male) {
                ("upperarm", true) => (0.8, 0.8),
                ("upperarm", false) => (0.78, 0.78),
                ("lowerarm", true) => (0.86, 0.86),
                ("lowerarm", false) => (0.84, 0.84),
                ("thigh", true) => (0.9, 0.9),
                ("thigh", false) => (0.93, 0.93),
                ("calf", true) => (0.9, 0.9),
                ("calf", false) => (0.92, 0.92),
                ("clavicle", true) => (0.82, 0.9),
                ("clavicle", false) => (0.84, 0.92),
                ("spine_03", true) => (0.85, 0.86),
                ("spine_03", false) => (0.88, 0.95),
                ("spine_02", true) => (0.93, 0.92),
                ("spine_02", false) => (0.95, 0.95),
                ("neck_01", true) => (0.86, 0.9),
                ("neck_01", false) => (0.86, 0.9),
                ("spine_01", false) => (0.96, 0.96),
                ("pelvis", false) => (1.12, 1.04),
                _ => (1.0, 1.0),
            }
        };
        if let Some(body) = ps.iter_mut().find(|p| p.name.ends_with("_body")) {
            naturalize(body, &bones, &marks, &slim, 14);
            if sex == "f" {
                feminine(body, &bones, &marks);
            }
        }
        if std::env::var("KORU_MARKS").is_ok() {
            for b in [
                "pelvis",
                "spine_01",
                "spine_02",
                "spine_03",
                "neck_01",
                "clavicle_l",
                "upperarm_l",
                "lowerarm_l",
                "hand_l",
                "thigh_l",
                "calf_l",
            ] {
                println!("{sex} {b} {:?}", marks.get(b));
            }
            let body = ps.iter().find(|p| p.name.ends_with("_body")).unwrap();
            // Frontmost point by height band.
            for k in 0..14 {
                let y = 0.9 + k as f32 * 0.04;
                let front = body
                    .positions
                    .iter()
                    .filter(|p| (p[1] - y).abs() < 0.02 && p[0].abs() < 0.15)
                    .map(|p| p[2])
                    .fold(f32::MAX, f32::min);
                let wide = body
                    .positions
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| {
                        (p[1] - y).abs() < 0.02
                            && !bones[usize::from(body.main[*i])].contains("arm")
                            && !bones[usize::from(body.main[*i])].starts_with("hand")
                    })
                    .map(|(_, p)| p[0].abs())
                    .fold(0.0f32, f32::max);
                println!("{sex} y={y:.2} front z={front:.3} half width={wide:.3}");
            }
        }
        let body = ps
            .iter()
            .find(|p| p.name.ends_with("_body"))
            .expect("a body");
        let (pelvis, neck, foot) = (
            marks.get("pelvis")[1],
            marks.get("neck_01")[1],
            marks.get("foot_l")[1],
        );
        let side = |b: &str| b[b.len() - 2..].to_owned();
        let waist = |b: &str, p: [f32; 3]| {
            (b == "pelvis" && p[1] < pelvis + 0.07) || (b == "spine_01" && p[1] < pelvis + 0.07)
        };
        let at = |b: &str| marks.get(b);
        // The room around the arms and the legs, by garment.
        let legs = |thigh: (f32, f32), calf: (f32, f32)| {
            move |b: &str, _p: [f32; 3]| -> Room {
                let s = &b[b.len() - 2..];
                if b.starts_with("thigh") {
                    Some((at(b), at(&format!("calf{s}")), thigh.0, thigh.1))
                } else if b.starts_with("calf") {
                    Some((at(b), at(&format!("foot{s}")), calf.0, calf.1))
                } else {
                    None
                }
            }
        };
        let jeans_room = legs((0.088, 0.072), (0.07, 0.066));
        let joggers_room = legs((0.09, 0.074), (0.068, 0.05));
        let shorts_room = legs((0.1, 0.096), (0.0, 0.0));
        // Tops, made of rings: the trunk from the neck down to below the belt, and the
        // sleeves along the arms.
        let female = sex == "f";
        let shoulder_x = at("upperarm_l")[0].abs() + 0.04;
        // The trunk is cut through the body, the top of the shoulders and the hips.
        let trunk_bones = |b: &str, q: [f32; 3]| {
            b == "pelvis"
                || b.starts_with("spine")
                || b.starts_with("clavicle")
                || b == "neck_01"
                || b.starts_with("thigh")
                || (b.starts_with("upperarm") && q[0].abs() < shoulder_x)
        };
        // Its bones: the trunk only, so that the hem stays straight while the legs move.
        let trunk_weights = |b: &str| {
            b == "pelvis" || b.starts_with("spine") || b.starts_with("clavicle") || b == "neck_01"
        };
        let neck_at = marks.get("neck_01");
        let top_y = neck_at[1] + 0.012;
        let hem_low = pelvis - 0.075;
        let trunk_path: Vec<[f32; 3]> = {
            let n = ((top_y - hem_low) / 0.018).round() as usize;
            (0..=n)
                .map(|i| {
                    [
                        0.0,
                        top_y - (top_y - hem_low) * i as f32 / n as f32,
                        neck_at[2] * 0.3,
                    ]
                })
                .collect()
        };
        let sleeve = |s: &str, reach: f32, rest: f32| -> Vec<[f32; 3]> {
            // From inside the shoulder along the arm, through the elbow when it is long.
            let (sh, el, wr) = (
                at(&format!("upperarm{s}")),
                at(&format!("lowerarm{s}")),
                at(&format!("hand{s}")),
            );
            let d = [el[0] - sh[0], el[1] - sh[1], el[2] - sh[2]];
            let start = [sh[0] - d[0] * 0.5, sh[1] - d[1] * 0.5, sh[2] - d[2] * 0.5];
            let mut path = Vec::new();
            let n = 12;
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let along = reach * t;
                path.push(if along <= 1.0 {
                    [0, 1, 2].map(|k| start[k] + (el[k] - start[k]) * along)
                } else {
                    let f = (along - 1.0) * rest;
                    [0, 1, 2].map(|k| el[k] + (wr[k] - el[k]) * f)
                });
            }
            path
        };
        let arm_bones =
            |b: &str, _q: [f32; 3]| b.starts_with("upperarm") || b.starts_with("lowerarm");
        let arm_weights = |b: &str| arm_bones(b, [0.0; 3]) || b.starts_with("clavicle");
        // Men's tops fall straight from the chest; women's follow the waist.
        let slack = if female { 0.006 } else { 0.0012 };
        let top = |name: &str, offset: f32, reach: f32, rest: f32, flare: f32| -> Piece {
            let trunk = tube(
                body,
                &bones,
                &trunk_bones,
                &trunk_weights,
                &trunk_path,
                [0.0, 0.0, -1.0],
                offset,
                slack,
                0.04,
                [0.0, 0.62, 0.0, 1.0],
                name,
                name,
            );
            let left = tube(
                body,
                &bones,
                &arm_bones,
                &arm_weights,
                &sleeve("_l", reach, rest),
                [0.0, 1.0, 0.0],
                offset * 0.9,
                0.0,
                flare,
                [0.64, 1.0, 0.0, 0.48],
                name,
                name,
            );
            let right = tube(
                body,
                &bones,
                &arm_bones,
                &arm_weights,
                &sleeve("_r", reach, rest),
                [0.0, 1.0, 0.0],
                offset * 0.9,
                0.0,
                flare,
                [0.64, 1.0, 0.52, 1.0],
                name,
                name,
            );
            let mut p = join(
                &format!("{sex}_{name}"),
                &format!("{name}_{sex}"),
                vec![trunk, left, right],
            );
            p.slot = format!("{name}_{sex}");
            p
        };
        let made = [
            top("tee", 0.012, 0.62, 0.0, 0.1),
            top("long", 0.009, 2.0, 0.95, -0.12),
            top("hoodie", 0.016, 2.0, 0.97, -0.08),
            shell(
                body,
                &bones,
                &format!("{sex}_jeans"),
                &format!("jeans_{sex}"),
                &|b, p| {
                    waist(b, p)
                        || b.starts_with("thigh")
                        || (b.starts_with("calf") && p[1] > foot + 0.05)
                },
                &Fit {
                    offset: 0.008,
                    passes: 12,
                    room: &jeans_room,
                    drape: None,
                    hem: None,
                    skirt: None,
                },
            ),
            shell(
                body,
                &bones,
                &format!("{sex}_joggers"),
                &format!("joggers_{sex}"),
                &|b, p| {
                    waist(b, p)
                        || b.starts_with("thigh")
                        || (b.starts_with("calf") && p[1] > foot + 0.06)
                },
                &Fit {
                    offset: 0.01,
                    passes: 14,
                    room: &joggers_room,
                    drape: None,
                    hem: None,
                    skirt: None,
                },
            ),
            shell(
                body,
                &bones,
                &format!("{sex}_shorts"),
                &format!("shorts_{sex}"),
                &|b, p| {
                    waist(b, p)
                        || (b.starts_with("thigh")
                            && marks.along(p, b, &format!("calf{}", side(b))) < 0.8)
                },
                &Fit {
                    offset: 0.01,
                    passes: 12,
                    room: &shorts_room,
                    drape: None,
                    hem: None,
                    skirt: None,
                },
            ),
        ];
        // Their cloth.
        let fabric = |g: f32, base: f32| base + (g - 0.5) * 0.07;
        let rib = |q: [f32; 3]| 0.5 + 0.5 * ((q[0] * 0.7 + q[2]) * 420.0).sin();
        let neck_at = marks.get("neck_01");
        let collar = |q: [f32; 3]| {
            q[1] > neck - 0.035
                && ((q[0] - neck_at[0]).powi(2) + (q[2] - neck_at[2]).powi(2)).sqrt() < 0.1
        };
        let side_seam = |n: [f32; 3]| {
            if n[0].abs() > 0.9 && n[2].abs() < 0.08 {
                1.0
            } else {
                0.0
            }
        };
        let paints: [Cloth<'_>; 6] = [
            // T-shirt: a ribbed collar, side seams, hems at the sleeves and the bottom.
            &|q, n, g, _| {
                let mut v = fabric(g, 0.92);
                if collar(q) {
                    v = 0.8 + rib(q) * 0.08;
                }
                v -= side_seam(n) * 0.1;
                v
            },
            // Long sleeves: the same, with ribbed cuffs.
            &|q, n, g, _| {
                let mut v = fabric(g, 0.92);
                if collar(q) {
                    v = 0.8 + rib(q) * 0.08;
                }
                v -= side_seam(n) * 0.1;
                let cuff = ["_l", "_r"].iter().any(|s| {
                    let a = marks.along(q, &format!("lowerarm{s}"), &format!("hand{s}"));
                    (0.8..1.0).contains(&a) && {
                        let e = marks.get(&format!("lowerarm{s}"));
                        let h = marks.get(&format!("hand{s}"));
                        let mid = [0, 1, 2].map(|i| e[i] + (h[i] - e[i]) * a);
                        ((q[0] - mid[0]).powi(2)
                            + (q[1] - mid[1]).powi(2)
                            + (q[2] - mid[2]).powi(2))
                        .sqrt()
                            < 0.07
                    }
                });
                if cuff {
                    v = 0.82 + rib(q) * 0.08;
                }
                v
            },
            // Hoodie: fleece, a kangaroo pocket, ribbed waistband and cuffs.
            &|q, n, g, x| {
                let mut v = fabric(g, 0.9) + (x - 0.5) * 0.03;
                let front = n[2] < -0.35;
                let (top, bottom) = (pelvis + 0.14, pelvis - 0.07);
                let half = 0.1 + (top - q[1]).max(0.0) * 0.25;
                if front && q[1] < top && q[1] > bottom && q[0].abs() < half {
                    v -= 0.04;
                    v -= line(q[1] - top, 0.004) * 0.25 + line(q[0].abs() - half, 0.004) * 0.2;
                }
                if q[1] < pelvis + 0.03 {
                    v = 0.8 + rib(q) * 0.1;
                }
                if collar(q) {
                    v -= 0.08;
                }
                let cuff = ["_l", "_r"]
                    .iter()
                    .any(|s| marks.along(q, &format!("lowerarm{s}"), &format!("hand{s}")) > 0.8);
                if cuff && q[1] > pelvis - 0.4 && !front || cuff && q[1] > pelvis - 0.4 {
                    v = v.min(0.82 + rib(q) * 0.1);
                }
                v -= side_seam(n) * 0.08;
                v
            },
            // Jeans: twill, faded on the thighs, seams, pockets, a waistband with loops.
            &|q, n, g, _| {
                let twill = 0.5 + 0.5 * ((q[0] + q[1] + q[2]) * 900.0).sin();
                let mut v = 0.74 + twill * 0.07 + (g - 0.5) * 0.08;
                let thigh = q[1] > pelvis - 0.45 && q[1] < pelvis - 0.1 && n[2] < -0.4;
                if thigh {
                    v += 0.08;
                }
                let knee = (q[1] - (pelvis - 0.48)).abs() < 0.05 && n[2] < -0.3;
                if knee {
                    v += 0.04;
                }
                if side_seam(n) > 0.0 {
                    v = 0.6;
                }
                if q[1] > pelvis + 0.085 {
                    v = 0.68 + twill * 0.06;
                    if n[2] < 0.0 && ((q[0].abs() * 30.0).fract() < 0.08) && q[0].abs() > 0.06 {
                        v = 0.6;
                    }
                }
                if q[1] < foot + 0.08 {
                    v -= 0.05;
                }
                // Front pockets: a curved opening; back pockets: stitched patches.
                let ax = q[0].abs();
                if n[2] < -0.3 && q[1] > pelvis - 0.02 && q[1] < pelvis + 0.085 {
                    let curve = 0.07 + (pelvis + 0.085 - q[1]) * 0.9;
                    v -= line(ax - curve, 0.005) * 0.25;
                }
                if n[2] > 0.3
                    && q[1] < pelvis + 0.02
                    && q[1] > pelvis - 0.11
                    && ax > 0.03
                    && ax < 0.14
                {
                    v += 0.03;
                    v += (line(q[1] - (pelvis + 0.02), 0.004)
                        + line(ax - 0.03, 0.004)
                        + line(ax - 0.14, 0.004))
                        * 0.15;
                }
                v
            },
            // Joggers: fleece, a stripe down each side, ribbed cuffs and waistband.
            &|q, n, g, _| {
                let mut v = fabric(g, 0.86);
                if n[0].abs() > 0.82 && n[2].abs() < 0.5 && q[1] < pelvis + 0.1 {
                    v = 0.99;
                }
                if q[1] < foot + 0.14 || q[1] > pelvis + 0.08 {
                    v = 0.78 + rib(q) * 0.1;
                }
                v
            },
            // Shorts: the same fleece, a side stripe and a hem.
            &|q, n, g, _| {
                let mut v = fabric(g, 0.88);
                if n[0].abs() > 0.82 && n[2].abs() < 0.5 {
                    v = 0.99;
                }
                if q[1] > pelvis + 0.08 {
                    v = 0.78 + rib(q) * 0.1;
                }
                v
            },
        ];
        for (garment, cloth) in made.iter().zip(paints) {
            let img = paint(&[garment], 1024, cloth);
            save_jpeg(&img, &out.join(format!("{}.jpg", garment.slot)));
        }
        // A skirt, for the women: a waistband, then cloth flaring down to above the knees,
        // pleated.
        if sex == "f" {
            let skirt = shell(
                body,
                &bones,
                "f_skirt",
                "skirt_f",
                &|b, p| {
                    (b == "pelvis" || b == "spine_01" || b.starts_with("thigh"))
                        && p[1] > pelvis - 0.02
                        && p[1] < pelvis + 0.04
                },
                &Fit {
                    offset: 0.012,
                    passes: 12,
                    room: &|_, _| None,
                    drape: None,
                    hem: Some(pelvis - 0.02),
                    skirt: Some((0.36, 0.11)),
                },
            );
            let pleats = |q: [f32; 3], g: f32| {
                let around = q[2].atan2(q[0]);
                let pleat = 0.5 + 0.5 * (around * 26.0).sin();
                let mut v = 0.86 + pleat * 0.08 + (g - 0.5) * 0.05;
                if q[1] > pelvis + 0.06 {
                    v = 0.8 + (g - 0.5) * 0.04;
                }
                v
            };
            let img = paint(&[&skirt], 512, &|q, _n, g, _| pleats(q, g));
            save_jpeg(&img, &out.join("skirt_f.jpg"));
            list.push(skirt);
        }
        clothes.push((sex.to_owned(), Vec::new()));
        list.extend(ps);
        list.extend(made);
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

    // Textures: the bodies (light and dark), the eyes, the hair in grey.
    let tex = |p: &str| rgb(&textures.join(p));
    for (sex, light, dark) in [
        (
            "m",
            "T_Superhero_Male_Ligh.png",
            "T_Superhero_Male_Dark.png",
        ),
        (
            "f",
            "T_Superhero_Female_Light_BaseColor.png",
            "T_Superhero_Female_Dark_BaseColor.png",
        ),
    ] {
        save_jpeg(
            &resized(&tex(light), 1024),
            &out.join(format!("head_{sex}_light.jpg")),
        );
        save_jpeg(
            &resized(&tex(dark), 1024),
            &out.join(format!("head_{sex}_dark.jpg")),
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

    let clips: [(&str, &str, f32, usize); 6] = [
        ("idle", "Idle_Loop", 2.5, 10),
        ("walk", "Walk_Loop", 1.333, 16),
        ("jog", "Jog_Fwd_Loop", 0.933, 12),
        ("swim", "Swim_Fwd_Loop", 1.333, 12),
        ("float", "Swim_Idle_Loop", 3.333, 10),
        ("ride", "Driving_Loop", 1.667, 8),
    ];
    // The moment of the walk when the feet are closest.
    let feet = [
        uj[bones.iter().position(|b| b == "foot_l").unwrap()],
        uj[bones.iter().position(|b| b == "foot_r").unwrap()],
    ];
    let passing = (0..60)
        .map(|k| k as f32 / 60.0 * 1.333)
        .min_by(|&a, &b| {
            let gap = |t: f32| {
                let w = ual.pose(Some("Walk_Loop"), t);
                let (l, r) = (w[feet[0]], w[feet[1]]);
                (l[0][3] - r[0][3]).powi(2)
                    + (l[1][3] - r[1][3]).powi(2)
                    + (l[2][3] - r[2][3]).powi(2)
            };
            gap(a).total_cmp(&gap(b))
        })
        .unwrap_or(0.0);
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
                let mut moves = ual.sample(clip, length * f as f32 / frames as f32);
                if name == "idle" {
                    // Standing at ease: the breath of the idle (the trunk), the arms hanging
                    // and the head looking ahead as in the walk when the feet pass each
                    // other, and the legs, the hips and the fingers as they stand at rest.
                    let ease = ual.sample("Walk_Loop", passing);
                    let rest_part = [
                        "Head", "neck_01", "pelvis", "thigh", "calf", "foot", "ball", "index",
                        "middle", "pinky", "ring", "thumb",
                    ];
                    moves.retain(|bone, _| !rest_part.iter().any(|l| bone.starts_with(l)));
                    for (bone, m) in ease {
                        if [
                            "clavicle", "upperarm", "lowerarm", "hand", "Head", "neck_01",
                        ]
                        .iter()
                        .any(|l| bone.starts_with(l))
                        {
                            moves.insert(bone, m);
                        }
                    }
                }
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
            "{:<16} {:<10} {:>6} vertices {:>6} triangles",
            p.name,
            p.slot,
            p.positions.len(),
            p.indices.len() / 3
        );
    }
    let _ = clothes;
    println!("{} pieces, {total} vertices, {} bytes", list.len(), o.len());
}
