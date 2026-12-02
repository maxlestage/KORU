//! The player's character: a young explorer with real human proportions, from "Animated
//! Human" by Quaternius (CC0, `assets/human`), turned by `examples/import_human.rs` into
//! `human.bin`: the mesh, its bones, and the matrices of a standing pose, a walk (12
//! frames) and a run (10 frames). Each frame is posed here by skinning, painted with the
//! player's choices (skin, hair, outfit), given shoes, a hairstyle and a backpack that
//! follow the bones, and becomes a model of its own: the director picks the frame.

use std::sync::OnceLock;

use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, mix, normalize};
use crate::model::{Look, Model, Part};

/// Frames of the walk and of the run.
pub const WALK_FRAMES: u8 = 12;
pub const RUN_FRAMES: u8 = 10;
/// Metres covered by one cycle of each (two steps): the legs do not slide on the ground.
pub const WALK_STRIDE: f32 = 1.45;
pub const RUN_STRIDE: f32 = 2.3;

/// A pose of the character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Idle,
    Walk(u8),
    Run(u8),
}

impl Pose {
    /// The pose of a model key: `idle`, `walk3`, `run7` (`walk` alone is the first frame).
    pub fn parse(s: &str) -> Option<Pose> {
        if s == "idle" {
            return Some(Pose::Idle);
        }
        if let Some(n) = s.strip_prefix("walk") {
            return Some(Pose::Walk(n.parse().unwrap_or(0) % WALK_FRAMES));
        }
        s.strip_prefix("run")
            .map(|n| Pose::Run(n.parse().unwrap_or(0) % RUN_FRAMES))
    }

    /// Its name in a model key.
    pub fn key(self) -> String {
        match self {
            Pose::Idle => "idle".to_owned(),
            Pose::Walk(f) => format!("walk{f}"),
            Pose::Run(f) => format!("run{f}"),
        }
    }
}

/// A bone matrix: three rows of an affine transform.
type Bone = [f32; 12];

struct Vertex {
    p: V3,
    n: V3,
    /// 0 skin, 1 eyes and brows, 2 hair, 3 shirt, 4 trousers, 5 shoes.
    paint: u8,
    joints: [u8; 4],
    weights: [f32; 4],
}

struct Human {
    scale: f32,
    floor: f32,
    centre: [f32; 2],
    head: usize,
    chest: usize,
    feet: [usize; 2],
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
    idle: Vec<Bone>,
    walk: Vec<Vec<Bone>>,
    run: Vec<Vec<Bone>>,
}

static DATA: &[u8] = include_bytes!("../assets/human/human.bin");

fn human() -> &'static Human {
    static HUMAN: OnceLock<Human> = OnceLock::new();
    HUMAN.get_or_init(|| read(DATA))
}

/// Reads little-endian numbers one after the other.
struct Reader<'a> {
    b: &'a [u8],
    o: usize,
}

impl Reader<'_> {
    fn bytes(&mut self, n: usize) -> &[u8] {
        let s = &self.b[self.o..self.o + n];
        self.o += n;
        s
    }
    fn u8(&mut self) -> u8 {
        self.bytes(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.bytes(2).try_into().unwrap())
    }
    fn u32(&mut self) -> usize {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap()) as usize
    }
    fn f32(&mut self) -> f32 {
        f32::from_le_bytes(self.bytes(4).try_into().unwrap())
    }
    fn text(&mut self) -> String {
        let l = self.u32();
        String::from_utf8_lossy(self.bytes(l)).into_owned()
    }
}

fn read(b: &[u8]) -> Human {
    assert_eq!(&b[..8], b"KORUHUM1");
    let mut r = Reader { b, o: 8 };
    let scale = r.f32();
    let floor = r.f32();
    let bones = r.u32();
    let names: Vec<String> = (0..bones).map(|_| r.text()).collect();
    let n = r.u32();
    let mut vertices = Vec::with_capacity(n);
    for _ in 0..n {
        let p = [r.f32(), r.f32(), r.f32()];
        let nn = [r.f32(), r.f32(), r.f32()];
        let band = r.u8();
        let joints = [r.u8(), r.u8(), r.u8(), r.u8()];
        let mut weights = [0.0f32; 4];
        for w in &mut weights {
            *w = f32::from(r.u8());
        }
        let sum: f32 = weights.iter().sum::<f32>().max(1.0);
        weights.iter_mut().for_each(|w| *w /= sum);
        // Bare feet become shoes: skin carried by the feet and the ankles.
        let main = (0..4)
            .max_by(|&a, &c| weights[a].total_cmp(&weights[c]))
            .unwrap_or(0);
        let bone = names[usize::from(joints[main])].as_str();
        let foot = bone.contains("Foot")
            || bone.contains("Toe")
            || bone == "LeftLeg"
            || bone == "RightLeg";
        let paint = if band == 0 && foot { 5 } else { band };
        vertices.push(Vertex {
            p,
            n: nn,
            paint,
            joints,
            weights,
        });
    }
    let ni = r.u32();
    let indices = (0..ni).map(|_| r.u16()).collect();
    let clips = r.u32();
    let mut idle = Vec::new();
    let mut walk = Vec::new();
    let mut run = Vec::new();
    for _ in 0..clips {
        let name = r.text();
        let frames = r.u32();
        let mut all: Vec<Vec<Bone>> = (0..frames)
            .map(|_| {
                (0..bones)
                    .map(|_| {
                        let mut bone = [0.0; 12];
                        for x in &mut bone {
                            *x = r.f32();
                        }
                        bone
                    })
                    .collect()
            })
            .collect();
        match name.as_str() {
            "idle" => idle = all.swap_remove(0),
            "walk" => walk = all,
            _ => run = all,
        }
    }
    let find = |n: &str| names.iter().position(|x| x == n).unwrap_or(0);
    let mut h = Human {
        scale,
        floor,
        centre: [0.0; 2],
        head: find("Head"),
        chest: find("Spine2"),
        feet: [find("LeftFoot"), find("RightFoot")],
        vertices,
        indices,
        idle,
        walk,
        run,
    };
    // Centred over the feet, standing.
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for v in &h.vertices {
        if v.paint == 5 {
            let p = skin_point(&h.idle, v);
            lo = [lo[0].min(p[0]), lo[1].min(p[2])];
            hi = [hi[0].max(p[0]), hi[1].max(p[2])];
        }
    }
    h.centre = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    h
}

fn apply(m: &Bone, p: V3) -> V3 {
    [
        m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
        m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
        m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
    ]
}

fn turn(m: &Bone, n: V3) -> V3 {
    [
        m[0] * n[0] + m[1] * n[1] + m[2] * n[2],
        m[4] * n[0] + m[5] * n[1] + m[6] * n[2],
        m[8] * n[0] + m[9] * n[1] + m[10] * n[2],
    ]
}

/// The inverse of an affine transform.
fn invert(m: &Bone) -> Bone {
    let [a, b, c, tx, d, e, f, ty, g, h, i, tz] = *m;
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    let k = 1.0 / det;
    let r = [
        (e * i - f * h) * k,
        (c * h - b * i) * k,
        (b * f - c * e) * k,
        (f * g - d * i) * k,
        (a * i - c * g) * k,
        (c * d - a * f) * k,
        (d * h - e * g) * k,
        (b * g - a * h) * k,
        (a * e - b * d) * k,
    ];
    let t = [
        -(r[0] * tx + r[1] * ty + r[2] * tz),
        -(r[3] * tx + r[4] * ty + r[5] * tz),
        -(r[6] * tx + r[7] * ty + r[8] * tz),
    ];
    [
        r[0], r[1], r[2], t[0], r[3], r[4], r[5], t[1], r[6], r[7], r[8], t[2],
    ]
}

fn compose(a: &Bone, b: &Bone) -> Bone {
    let mut m = [0.0; 12];
    for r in 0..3 {
        for c in 0..4 {
            m[r * 4 + c] = (0..3).map(|k| a[r * 4 + k] * b[k * 4 + c]).sum::<f32>()
                + if c == 3 { a[r * 4 + 3] } else { 0.0 };
        }
    }
    m
}

fn skin_point(bones: &[Bone], v: &Vertex) -> V3 {
    let mut o = [0.0; 3];
    for k in 0..4 {
        if v.weights[k] > 0.0 {
            let q = apply(&bones[v.joints[k] as usize], v.p);
            for i in 0..3 {
                o[i] += q[i] * v.weights[k];
            }
        }
    }
    o
}

impl Human {
    /// From the model's space to the game's: metres, standing on the origin, facing −Z.
    fn place(&self, p: V3) -> V3 {
        [
            -(p[0] - self.centre[0]) * self.scale,
            (p[1] - self.floor) * self.scale,
            -(p[2] - self.centre[1]) * self.scale,
        ]
    }

    /// The game-space transform carrying what stands on `bone` from the standing pose
    /// to the pose `bones`.
    fn carry(&self, bones: &[Bone], bone: usize) -> Bone {
        let s = self.scale;
        let to_model: Bone = [
            -1.0 / s,
            0.0,
            0.0,
            self.centre[0],
            0.0,
            1.0 / s,
            0.0,
            self.floor,
            0.0,
            0.0,
            -1.0 / s,
            self.centre[1],
        ];
        let to_game = invert(&to_model);
        let m = compose(&bones[bone], &invert(&self.idle[bone]));
        compose(&to_game, &compose(&m, &to_model))
    }
}

/// A mesh with one normal per face: the low-poly look of the character.
fn facets(m: &Mesh) -> Mesh {
    let mut out = Mesh::default();
    for t in m.indices.chunks(3) {
        let [a, b, c] = [t[0] as usize, t[1] as usize, t[2] as usize];
        let (pa, pb, pc) = (m.positions[a], m.positions[b], m.positions[c]);
        let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let n = normalize([
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]);
        for i in [a, b, c] {
            out.indices.push(out.positions.len() as u32);
            out.positions.push(m.positions[i]);
            out.normals.push(n);
            out.colors.push(m.colors[i]);
        }
    }
    out
}

/// A mesh moved by an affine transform.
fn carried(m: &Mesh, t: &Bone) -> Mesh {
    let mut out = m.clone();
    for p in &mut out.positions {
        *p = apply(t, *p);
    }
    for n in &mut out.normals {
        *n = normalize(turn(t, *n));
    }
    out
}

/// The colours of a look: skin, hair, shirt, trousers, shoes.
fn colours(look: Look) -> [Rgba; 6] {
    let skins = ["#f6d7c3", "#eab894", "#c98d62", "#8d5a3a", "#5a3624"];
    let hairs = ["#5a3825", "#1e1a1c", "#d8b25a", "#a4482a", "#3f6fc0"];
    let outfits = [
        ("#5f9e6e", "#3e4a5c", "#6a4428"),
        ("#4f86c6", "#b8a27a", "#3a2c24"),
        ("#e08a3c", "#55606e", "#5a3a26"),
        ("#8a6cc8", "#2e2e38", "#7a4a2a"),
    ];
    let (shirt, pants, shoes) = outfits[usize::from(look.outfit.min(3))];
    [
        hex(skins[usize::from(look.skin.min(4))]),
        hex("#262222"),
        hex(hairs[usize::from(look.hair.min(4))]),
        hex(shirt),
        hex(pants),
        hex(shoes),
    ]
}

/// The character in a pose: one model, low-poly, about 1.62 m tall, facing −Z.
pub fn avatar(look: Look, pose: Pose) -> Model {
    let h = human();
    let bones: &[Bone] = match pose {
        Pose::Idle => &h.idle,
        Pose::Walk(f) => &h.walk[usize::from(f) % h.walk.len()],
        Pose::Run(f) => &h.run[usize::from(f) % h.run.len()],
    };
    let paint = colours(look);
    let mut body = Mesh::default();
    for v in &h.vertices {
        let p = skin_point(bones, v);
        let mut n = [0.0; 3];
        for k in 0..4 {
            if v.weights[k] > 0.0 {
                let q = turn(&bones[v.joints[k] as usize], v.n);
                for i in 0..3 {
                    n[i] += q[i] * v.weights[k];
                }
            }
        }
        body.positions.push(h.place(p));
        body.normals.push(normalize([-n[0], n[1], -n[2]]));
        body.colors.push(paint[usize::from(v.paint)]);
    }
    // A half turn to face −Z keeps the winding of the triangles.
    body.indices = h.indices.iter().map(|&i| u32::from(i)).collect();

    // The hairstyle and the backpack, built standing, then carried by the head and the
    // chest into the pose.
    let stand: Vec<V3> = h
        .vertices
        .iter()
        .map(|v| h.place(skin_point(&h.idle, v)))
        .collect();
    let bounds = |paint: u8| {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for (v, p) in h.vertices.iter().zip(&stand) {
            if v.paint == paint {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
        }
        (lo, hi)
    };
    let (hl, hh) = bounds(2);
    let hair = paint[2];
    let mut style = Mesh::default();
    let hx = (hl[0] + hh[0]) / 2.0;
    let width = hh[0] - hl[0];
    match look.hair_style {
        1 => {
            // Long: down to the shoulder blades, and over the shoulders.
            style.add(
                &Mesh::ellipsoid([width * 0.5, 0.17, 0.05], hair, 7),
                Place::at([hx, hl[1] - 0.06, hh[2] - 0.04]),
            );
            for side in [-1.0f32, 1.0] {
                style.add(
                    &Mesh::ellipsoid([0.03, 0.12, 0.045], hair, 6),
                    Place::at([hx + side * width * 0.44, hl[1] - 0.02, hh[2] - 0.08]),
                );
            }
        }
        2 => {
            // A bun at the back of the head.
            style.add(
                &Mesh::ellipsoid([0.055, 0.05, 0.05], hair, 7),
                Place::at([hx, hh[1] - 0.06, hh[2] + 0.01]),
            );
        }
        _ => {}
    }
    // A sprout of fern behind the ear: the koru.
    style.add(
        &Mesh::ellipsoid([0.012, 0.035, 0.006], hex("#5fd38d"), 5),
        Place::at([
            hl[0] + 0.01,
            (hl[1] + hh[1]) / 2.0 + 0.02,
            (hl[2] + hh[2]) / 2.0 + 0.02,
        ])
        .rot([0.0, 0.0, 25.0]),
    );
    let mut parts_mesh = carried(&facets(&style), &h.carry(bones, h.head));

    // The backpack on the chest bone: a bag, its flap, a pocket, straps, a blanket.
    let (sl, sh) = bounds(3);
    let back = sh[2];
    let (cx, top) = ((sl[0] + sh[0]) / 2.0, sh[1]);
    let leather = hex("#9a6a3e");
    let dark = hex("#6e4a2c");
    let mut pack = Mesh::default();
    pack.add(
        &Mesh::frustum(0.15, 0.14, 0.34, leather, leather, 4),
        Place::at([cx, top - 0.46, back + 0.06])
            .rot([0.0, 45.0, 0.0])
            .scale([1.0, 1.0, 0.55]),
    );
    pack.add(
        &Mesh::frustum(0.145, 0.12, 0.1, dark, dark, 4),
        Place::at([cx, top - 0.16, back + 0.065])
            .rot([0.0, 45.0, 0.0])
            .scale([1.0, 1.0, 0.6]),
    );
    pack.add(
        &Mesh::frustum(0.09, 0.085, 0.12, dark, dark, 4),
        Place::at([cx, top - 0.42, back + 0.125])
            .rot([0.0, 45.0, 0.0])
            .scale([1.0, 1.0, 0.4]),
    );
    pack.add(
        &Mesh::frustum(0.05, 0.05, 0.3, hex("#a04a3a"), hex("#c06a52"), 7),
        Place::at([cx - 0.15, top - 0.08, back + 0.06]).rot([0.0, 0.0, -90.0]),
    );
    for side in [-1.0f32, 1.0] {
        let x = cx + side * 0.08;
        let strap = [
            [x, top - 0.38, back + 0.01],
            [x, top - 0.08, back + 0.01],
            [x * 1.02, top - 0.01, (back + sl[2]) / 2.0],
            [x, top - 0.08, sl[2] - 0.01],
            [x * 0.95, top - 0.32, sl[2] - 0.015],
        ];
        pack.add(
            &Mesh::tube(&strap, |_| 0.012, |_| dark, 4),
            Place::at([0.0; 3]),
        );
    }
    parts_mesh.add(
        &carried(&facets(&pack), &h.carry(bones, h.chest)),
        Place::at([0.0; 3]),
    );
    // Shoes: soft boots over each foot, a darker sole, carried by the foot.
    let shoes = paint[5];
    for (k, side) in [(0usize, -1.0f32), (1, 1.0)] {
        let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
        for (v, p) in h.vertices.iter().zip(&stand) {
            if v.paint == 5 && p[0] * side < 0.0 {
                for i in 0..3 {
                    lo[i] = lo[i].min(p[i]);
                    hi[i] = hi[i].max(p[i]);
                }
            }
        }
        let c = [
            (lo[0] + hi[0]) / 2.0,
            (lo[1] + hi[1]) / 2.0,
            (lo[2] + hi[2]) / 2.0,
        ];
        let r = [
            (hi[0] - lo[0]) / 2.0,
            (hi[1] - lo[1]) / 2.0,
            (hi[2] - lo[2]) / 2.0,
        ];
        let mut shoe = Mesh::default();
        shoe.add(
            &Mesh::ellipsoid(
                [r[0] * 1.3 + 0.01, r[1] * 0.75 + 0.012, r[2] * 1.18 + 0.01],
                shoes,
                8,
            ),
            Place::at([c[0], lo[1] + r[1] * 0.62, c[2]]),
        );
        shoe.add(
            &Mesh::ellipsoid(
                [r[0] * 1.35 + 0.012, 0.016, r[2] * 1.2 + 0.014],
                mix(shoes, hex("#1a1410"), 0.55),
                8,
            ),
            Place::at([c[0], lo[1] + 0.012, c[2]]),
        );
        shoe.add(
            &Mesh::frustum(
                r[0] * 1.15 + 0.012,
                r[0] * 1.05 + 0.012,
                0.07,
                shoes,
                mix(shoes, hex("#ffffff"), 0.12),
                7,
            ),
            Place::at([c[0], hi[1] - 0.05, c[2] + r[2] * 0.45]),
        );
        parts_mesh.add(
            &carried(&facets(&shoe), &h.carry(bones, h.feet[k])),
            Place::at([0.0; 3]),
        );
    }
    body.add(&parts_mesh, Place::at([0.0; 3]));
    Model {
        parts: vec![
            Part::fixed("body", body),
            Part::fixed(
                "shadow",
                Mesh::default().with(
                    &Mesh::disc(0.32, glow(hex("#0d2a22")), 16),
                    Place::at([0.0, 0.01, 0.0]),
                ),
            ),
        ],
        environment: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_character_stands_walks_and_runs_at_human_size() {
        let look = Look {
            skin: 1,
            hair: 0,
            hair_style: 1,
            outfit: 0,
        };
        for pose in [Pose::Idle, Pose::Walk(0), Pose::Walk(6), Pose::Run(3)] {
            let m = avatar(look, pose);
            let body = &m.parts[0].mesh;
            let top = body.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            let low = body.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            assert!((1.45..1.85).contains(&top), "{pose:?}: {top}");
            assert!(low > -0.2 && low < 0.15, "{pose:?}: {low}");
            assert_eq!(body.positions.len(), body.colors.len());
        }
        // The legs move between frames.
        let a = avatar(look, Pose::Walk(0)).parts[0].mesh.positions.clone();
        let b = avatar(look, Pose::Walk(6)).parts[0].mesh.positions.clone();
        assert!(a.iter().zip(&b).any(|(p, q)| (p[2] - q[2]).abs() > 0.1));
        assert_eq!(Pose::parse("walk3"), Some(Pose::Walk(3)));
        assert_eq!(Pose::parse("run12"), Some(Pose::Run(2)));
        assert_eq!(Pose::parse(&Pose::Idle.key()), Some(Pose::Idle));
    }
}
