//! Turns the player's character, `assets/human/Human.glb` ("Animated Human" by Quaternius,
//! CC0, converted from its FBX with `assimp export … -fglb2`), into `assets/human/human.bin`,
//! read by `koru_view::human`: the mesh in its bind pose, the colour band of each vertex,
//! its four bones and their weights, and for each pose the matrix of every bone.
//!
//! `cargo run -p koru-view --example import_human`

use serde_json::Value;

type M = [[f32; 4]; 4];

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

fn trs(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> M {
    let [x, y, z, w] = q;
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

fn apply(m: &M, p: [f32; 3]) -> [f32; 3] {
    let mut o = [0.0; 3];
    for (i, v) in o.iter_mut().enumerate() {
        *v = m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3];
    }
    o
}

struct Gltf {
    json: Value,
    bin: Vec<u8>,
}

impl Gltf {
    fn load(path: &str) -> Gltf {
        let b = std::fs::read(path).expect("the model");
        let u = |o: usize| u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize;
        let jl = u(12);
        let json = serde_json::from_slice(&b[20..20 + jl]).expect("its JSON");
        let bo = 20 + jl;
        let bl = u(bo);
        Gltf {
            json,
            bin: b[bo + 8..bo + 8 + bl].to_vec(),
        }
    }

    /// An accessor as numbers, `n` per element.
    fn read(&self, i: u64) -> (Vec<f32>, usize) {
        let a = &self.json["accessors"][i as usize];
        let v = &self.json["bufferViews"][a["bufferView"].as_u64().unwrap() as usize];
        let n = match a["type"].as_str().unwrap() {
            "SCALAR" => 1,
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            t => panic!("{t}"),
        };
        let (size, kind) = match a["componentType"].as_u64().unwrap() {
            5126 => (4, 'f'),
            5121 => (1, 'b'),
            5123 => (2, 'h'),
            5125 => (4, 'i'),
            k => panic!("{k}"),
        };
        let stride = v["byteStride"].as_u64().unwrap_or(size * n as u64) as usize;
        let start = v["byteOffset"].as_u64().unwrap_or(0) as usize
            + a["byteOffset"].as_u64().unwrap_or(0) as usize;
        let count = a["count"].as_u64().unwrap() as usize;
        let mut out = Vec::with_capacity(count * n);
        for e in 0..count {
            for c in 0..n {
                let o = start + e * stride + c * size as usize;
                let b = &self.bin[o..o + size as usize];
                out.push(match kind {
                    'f' => f32::from_le_bytes(b.try_into().unwrap()),
                    'b' => b[0] as f32,
                    'h' => u16::from_le_bytes(b.try_into().unwrap()) as f32,
                    _ => u32::from_le_bytes(b.try_into().unwrap()) as f32,
                });
            }
        }
        (out, n)
    }

    /// The world matrix of every node, in the pose of `clip` at `time` (seconds).
    fn pose(&self, clip: &str, time: f32) -> Vec<M> {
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
        let anim = self.json["animations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"].as_str().unwrap().ends_with(clip))
            .expect("the clip");
        for ch in anim["channels"].as_array().unwrap() {
            let sm = &anim["samplers"][ch["sampler"].as_u64().unwrap() as usize];
            let (ts, _) = self.read(sm["input"].as_u64().unwrap());
            let (vs, n) = self.read(sm["output"].as_u64().unwrap());
            let end = *ts.last().unwrap();
            let at = if end > 0.0 { time.rem_euclid(end) } else { 0.0 };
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
            let node = ch["target"]["node"].as_u64().unwrap() as usize;
            match path {
                "translation" => t[node] = v,
                "rotation" => r[node] = v,
                _ => s[node] = v,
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
            world: &mut Vec<Option<M>>,
        ) -> M {
            if let Some(m) = world[i] {
                return m;
            }
            let m = match parent[i] {
                Some(p) => mul(&get(p, parent, local, world), &local(i)),
                None => local(i),
            };
            world[i] = Some(m);
            m
        }
        let local = |i: usize| {
            trs(
                [t[i][0], t[i][1], t[i][2]],
                [r[i][0], r[i][1], r[i][2], r[i][3]],
                [s[i][0], s[i][1], s[i][2]],
            )
        };
        (0..nodes.len())
            .map(|i| get(i, &parent, &local, &mut world))
            .collect()
    }
}

/// The colour band of a texel row of the model's palette (32 rows, five bands).
fn band(row: usize) -> u8 {
    match row {
        0..=5 => 0,   // skin
        6..=10 => 1,  // eyes and brows
        11..=15 => 2, // hair
        16..=21 => 3, // shirt
        _ => 4,       // trousers
    }
}

fn main() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/human");
    let g = Gltf::load(&format!("{dir}/Human.glb"));
    let prim = &g.json["meshes"][0]["primitives"][0];
    let at = |name: &str| prim["attributes"][name].as_u64().unwrap();
    let (pos, _) = g.read(at("POSITION"));
    let (nor, _) = g.read(at("NORMAL"));
    let (uv, _) = g.read(at("TEXCOORD_0"));
    let (joints, _) = g.read(at("JOINTS_0"));
    let (weights, _) = g.read(at("WEIGHTS_0"));
    let (index, _) = g.read(prim["indices"].as_u64().unwrap());
    let skin = &g.json["skins"][0];
    let bones: Vec<usize> = skin["joints"]
        .as_array()
        .unwrap()
        .iter()
        .map(|j| j.as_u64().unwrap() as usize)
        .collect();
    let names: Vec<String> = bones
        .iter()
        .map(|&b| g.json["nodes"][b]["name"].as_str().unwrap().to_owned())
        .collect();
    let (ibm, _) = g.read(skin["inverseBindMatrices"].as_u64().unwrap());
    let ibm: Vec<M> = (0..bones.len())
        .map(|k| {
            let c = &ibm[k * 16..k * 16 + 16];
            let mut m = [[0.0; 4]; 4];
            for (r, row) in m.iter_mut().enumerate() {
                for (col, v) in row.iter_mut().enumerate() {
                    *v = c[col * 4 + r];
                }
            }
            m
        })
        .collect();
    let hips = names.iter().position(|n| n == "Hips").expect("hips");
    let n = pos.len() / 3;

    // The poses: standing (taken from the walk, the legs passing), walking, running.
    // Each is kept on the spot: the hips stay above the same point.
    let clips: [(&str, &str, f32, usize, f32); 3] = [
        ("idle", "Walk", 0.0, 1, 0.0),
        ("walk", "Walk", 1.0, 12, 0.0),
        ("run", "Run", 0.625, 10, 0.0),
    ];
    // Standing: the moment of the walk when the feet are closest together.
    let feet = [
        bones[names
            .iter()
            .position(|n| n == "LeftFoot")
            .expect("left foot")],
        bones[names
            .iter()
            .position(|n| n == "RightFoot")
            .expect("right foot")],
    ];
    let idle_at = (0..50)
        .map(|k| k as f32 / 50.0)
        .min_by(|&a, &b| {
            let gap = |t: f32| {
                let w = g.pose("Walk", t);
                let (l, r) = (w[feet[0]], w[feet[1]]);
                (l[0][3] - r[0][3]).powi(2) * 0.0 + (l[2][3] - r[2][3]).powi(2)
            };
            gap(a).total_cmp(&gap(b))
        })
        .unwrap_or(0.0);
    println!("standing at {idle_at} s of the walk");
    let matrices = |clip: &str, time: f32| -> Vec<M> {
        let world = g.pose(clip, time);
        let mut m: Vec<M> = bones
            .iter()
            .zip(&ibm)
            .map(|(&b, i)| mul(&world[b], i))
            .collect();
        // Back over the same spot.
        let h = world[bones[hips]];
        let rest = g.pose("Walk", idle_at)[bones[hips]];
        let (dx, dz) = (h[0][3] - rest[0][3], h[2][3] - rest[2][3]);
        for k in m.iter_mut() {
            k[0][3] -= dx;
            k[2][3] -= dz;
        }
        m
    };
    let skinned = |m: &[M], v: usize| -> [f32; 3] {
        let p = [pos[v * 3], pos[v * 3 + 1], pos[v * 3 + 2]];
        let mut o = [0.0; 3];
        for k in 0..4 {
            let w = weights[v * 4 + k];
            let q = apply(&m[joints[v * 4 + k] as usize], p);
            for i in 0..3 {
                o[i] += q[i] * w;
            }
        }
        o
    };
    // The size: 1.62 m from the soles to the top of the hair, standing.
    let stand = matrices("Walk", idle_at);
    let ys: Vec<f32> = (0..n).map(|v| skinned(&stand, v)[1]).collect();
    let (lo, hi) = ys
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), &y| (a.min(y), b.max(y)));
    let scale = 1.62 / (hi - lo);

    let mut out = Vec::new();
    out.extend_from_slice(b"KORUHUM1");
    let u32le = |out: &mut Vec<u8>, x: usize| out.extend_from_slice(&(x as u32).to_le_bytes());
    let f32le = |out: &mut Vec<u8>, x: f32| out.extend_from_slice(&x.to_le_bytes());
    f32le(&mut out, scale);
    f32le(&mut out, lo);
    u32le(&mut out, bones.len());
    for name in &names {
        u32le(&mut out, name.len());
        out.extend_from_slice(name.as_bytes());
    }
    u32le(&mut out, n);
    for v in 0..n {
        for i in 0..3 {
            f32le(&mut out, pos[v * 3 + i]);
        }
        for i in 0..3 {
            f32le(&mut out, nor[v * 3 + i]);
        }
        let row = ((uv[v * 2 + 1] * 32.0) as usize).min(31);
        out.push(band(row));
        for k in 0..4 {
            out.push(joints[v * 4 + k] as u8);
        }
        for k in 0..4 {
            out.push((weights[v * 4 + k] * 255.0).round() as u8);
        }
    }
    u32le(&mut out, index.len());
    for &i in &index {
        out.extend_from_slice(&(i as u16).to_le_bytes());
    }
    u32le(&mut out, clips.len());
    for (name, clip, length, frames, _) in clips {
        u32le(&mut out, name.len());
        out.extend_from_slice(name.as_bytes());
        u32le(&mut out, frames);
        for f in 0..frames {
            let time = if name == "idle" {
                idle_at
            } else {
                length * f as f32 / frames as f32
            };
            for m in matrices(clip, time) {
                for row in m.iter().take(3) {
                    for &x in row {
                        f32le(&mut out, x);
                    }
                }
            }
        }
    }
    std::fs::write(format!("{dir}/human.bin"), &out).expect("written");
    println!(
        "{} vertices, {} triangles, {} bones, {} bytes, scale {scale}",
        n,
        index.len() / 3,
        bones.len(),
        out.len()
    );
}
