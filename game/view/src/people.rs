//! The 250 characters the player can choose from: young explorers made of the pieces of
//! Quaternius' human kits (CC0, `assets/people`, turned by `examples/import_people.rs`): a
//! body with its eyes and brows and a hairstyle, and clothes made by the converter from the
//! body itself (a T-shirt, long sleeves or a hoodie; jeans, joggers or shorts), dyed here,
//! with low-top sneakers drawn here, in colourways. Each pose (standing and breathing, walking, jogging) of each
//! character is a model of its own, posed here by skinning: the engines only draw it.

use std::sync::OnceLock;

use crate::mesh::{Mesh, Place, Rgba, V3, cross, glow, hex, mix, normalize, sub};
use crate::model::{Model, Part};

/// How many characters there are to choose from.
pub const COUNT: u16 = 250;
pub const IDLE_FRAMES: u8 = 10;
pub const WALK_FRAMES: u8 = 16;
pub const JOG_FRAMES: u8 = 12;
pub const SWIM_FRAMES: u8 = 12;
pub const FLOAT_FRAMES: u8 = 10;
pub const RIDE_FRAMES: u8 = 8;
/// Metres covered by one stroke cycle, and seconds of treading water.
pub const SWIM_STRIDE: f32 = 1.4;
pub const FLOAT_SECONDS: f32 = 3.333;
/// Seconds of the seated loop (riding).
pub const RIDE_SECONDS: f32 = 1.667;
/// Metres covered by one cycle (two steps) of the walk and of the jog.
pub const WALK_STRIDE: f32 = 1.5;
pub const JOG_STRIDE: f32 = 2.4;
/// Seconds of one breath, standing.
pub const IDLE_SECONDS: f32 = 2.5;

/// A pose of a character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Idle(u8),
    Walk(u8),
    Jog(u8),
    /// Swimming forward, and treading water.
    Swim(u8),
    Float(u8),
    /// Seated, hands forward: on a horse, a bike, a motorbike or a quad.
    Ride(u8),
}

impl Pose {
    /// The pose of a model key: `idle3`, `walk7`, `jog2` (`idle`, `walk` alone: frame 0).
    pub fn parse(s: &str) -> Option<Pose> {
        let num = |n: &str, max: u8| n.parse::<u8>().unwrap_or(0) % max;
        if let Some(n) = s.strip_prefix("idle") {
            return Some(Pose::Idle(num(n, IDLE_FRAMES)));
        }
        if let Some(n) = s.strip_prefix("walk") {
            return Some(Pose::Walk(num(n, WALK_FRAMES)));
        }
        if let Some(n) = s.strip_prefix("swim") {
            return Some(Pose::Swim(num(n, SWIM_FRAMES)));
        }
        if let Some(n) = s.strip_prefix("float") {
            return Some(Pose::Float(num(n, FLOAT_FRAMES)));
        }
        if let Some(n) = s.strip_prefix("ride") {
            return Some(Pose::Ride(num(n, RIDE_FRAMES)));
        }
        if let Some(n) = s.strip_prefix("jog").or_else(|| s.strip_prefix("run")) {
            return Some(Pose::Jog(num(n, JOG_FRAMES)));
        }
        None
    }

    /// Its name in a model key.
    pub fn key(self) -> String {
        match self {
            Pose::Idle(f) => format!("idle{f}"),
            Pose::Walk(f) => format!("walk{f}"),
            Pose::Jog(f) => format!("jog{f}"),
            Pose::Swim(f) => format!("swim{f}"),
            Pose::Float(f) => format!("float{f}"),
            Pose::Ride(f) => format!("ride{f}"),
        }
    }
}

/// What a character is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Person {
    pub female: bool,
    /// 0 to 3, from light to dark.
    pub skin: u8,
    /// One of the hairstyles of the sex (and a beard, for some men).
    pub hair: u8,
    pub beard: bool,
    pub hair_colour: u8,
    /// 0: a T-shirt, 1: long sleeves, 2: a hoodie; then its colour.
    pub top: u8,
    pub top_colour: u8,
    /// 0: jeans, 1: joggers, 2: shorts, 3: a skirt (women); then their colour.
    pub bottom: u8,
    pub bottom_colour: u8,
    pub sneakers: u8,
}

const TOPS: [&str; 3] = ["tee", "long", "hoodie"];
const BOTTOMS: [&str; 4] = ["jeans", "joggers", "shorts", "skirt"];
const TOP_COLOURS: [&str; 12] = [
    "#f4f4f0", "#2a2a2e", "#a3a5ab", "#2c3e66", "#3f6b4e", "#b8343a", "#d8a335", "#8ec5ea",
    "#b49ad8", "#e2753a", "#efe3c8", "#2f8f8a",
];
const JEANS: [&str; 5] = ["#4a6a9c", "#2c3856", "#8eaad0", "#2a2a2e", "#8a8d94"];
const FLEECE: [&str; 6] = [
    "#2a2a2e", "#8a8d94", "#2c3e66", "#3f6b4e", "#c9b48a", "#efe3c8",
];
const SKIRTS: [&str; 7] = [
    "#2a2a2e", "#2c3e66", "#b8343a", "#d9a7c7", "#efe3c8", "#3f6b4e", "#8a6cc8",
];

const HAIR_COLOURS: [&str; 8] = [
    "#2a2220", "#4a2f22", "#6e4428", "#8a3b1e", "#b8834a", "#dcc08a", "#c25a2c", "#3a3a48",
];

/// Sneakers: upper, overlays, laces and sole.
const SNEAKERS: [(&str, &str, &str); 12] = [
    ("#f4f4f0", "#1e1e22", "#f4f4f0"),
    ("#f4f4f0", "#2e7d4f", "#f4f4f0"),
    ("#f4f4f0", "#8ec5ea", "#f4f4f0"),
    ("#c9c9c4", "#1f2a4a", "#f4f4f0"),
    ("#f4f4f0", "#c8282e", "#f4f4f0"),
    ("#1e1e22", "#e8742a", "#f4f4f0"),
    ("#f4f4f0", "#f2a7bd", "#f4f4f0"),
    ("#e9dcc4", "#7a5a3a", "#efe6d4"),
    ("#f4f4f0", "#5b3d99", "#f2c94c"),
    ("#f2c94c", "#1e1e22", "#f4f4f0"),
    ("#9fb8a8", "#2f4f3f", "#efe6d4"),
    ("#f4f4f0", "#7a7a80", "#f4f4f0"),
];

fn mixer(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The 250 characters, always the same ones: women and men in turn, all different.
pub fn everyone() -> &'static [Person] {
    static ALL: OnceLock<Vec<Person>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all: Vec<Person> = Vec::new();
        let mut seed = 0u64;
        while all.len() < usize::from(COUNT) {
            let female = all.len().is_multiple_of(2);
            seed += 1;
            let r = mixer(seed);
            let pick = |shift: u32, n: u64| ((r >> shift) % n) as u8;
            let hair = pick(0, 3);
            let top = [0u8, 0, 0, 0, 1, 1, 1, 2, 2, 2][pick(18, 10) as usize];
            let bottom = if female {
                [0u8, 0, 0, 1, 1, 2, 2, 3, 3, 3][pick(34, 10) as usize]
            } else {
                [0u8, 0, 0, 0, 0, 1, 1, 1, 2, 2][pick(34, 10) as usize]
            };
            let p = Person {
                female,
                skin: pick(4, 4),
                hair,
                beard: !female && pick(8, 3) == 0,
                hair_colour: pick(12, HAIR_COLOURS.len() as u64),
                top,
                top_colour: pick(22, TOP_COLOURS.len() as u64),
                bottom,
                bottom_colour: pick(
                    26,
                    match bottom {
                        0 => JEANS.len(),
                        3 => SKIRTS.len(),
                        _ => FLEECE.len(),
                    } as u64,
                ),
                sneakers: pick(30, SNEAKERS.len() as u64),
            };
            // Keep the people different enough: not the same look with other sneakers.
            let same = |q: &Person| {
                q.female == p.female
                    && q.skin == p.skin
                    && q.hair == p.hair
                    && q.hair_colour == p.hair_colour
                    && q.top == p.top
                    && q.top_colour == p.top_colour
            };
            if !all.iter().any(same) {
                all.push(p);
            }
        }
        all
    })
}

/// A bone transform: three rows of an affine matrix.
type Bone = [f32; 12];

struct Vertex {
    p: V3,
    n: V3,
    uv: [f32; 2],
    joints: [u8; 4],
    weights: [f32; 4],
}

struct Piece {
    name: String,
    slot: String,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

struct Sex {
    /// Where each bone stands, at rest.
    rest: Vec<V3>,
    idle: Vec<Vec<Bone>>,
    walk: Vec<Vec<Bone>>,
    jog: Vec<Vec<Bone>>,
    swim: Vec<Vec<Bone>>,
    float: Vec<Vec<Bone>>,
    ride: Vec<Vec<Bone>>,
}

struct Kit {
    bones: Vec<String>,
    sexes: [Sex; 2],
    pieces: Vec<Piece>,
}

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
    fn i8(&mut self) -> f32 {
        f32::from(self.u8() as i8) / 127.0
    }
    fn i16(&mut self) -> f32 {
        f32::from(i16::from_le_bytes(self.bytes(2).try_into().unwrap())) / 16000.0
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

fn read(b: &[u8]) -> Option<Kit> {
    if b.len() < 8 || &b[..8] != b"KORUPPL2" {
        return None;
    }
    let mut r = Reader { b, o: 8 };
    let nb = r.u32();
    let bones: Vec<String> = (0..nb).map(|_| r.text()).collect();
    let mut sex = || {
        let rest: Vec<V3> = (0..nb).map(|_| [r.f32(), r.f32(), r.f32()]).collect();
        let clips = r.u32();
        let (mut idle, mut walk, mut jog) = (Vec::new(), Vec::new(), Vec::new());
        let (mut swim, mut float, mut ride) = (Vec::new(), Vec::new(), Vec::new());
        for _ in 0..clips {
            let name = r.text();
            let frames = r.u32();
            let all: Vec<Vec<Bone>> = (0..frames)
                .map(|_| {
                    (0..nb)
                        .map(|_| {
                            let mut m = [0.0; 12];
                            for x in &mut m {
                                *x = r.f32();
                            }
                            m
                        })
                        .collect()
                })
                .collect();
            match name.as_str() {
                "idle" => idle = all,
                "walk" => walk = all,
                "swim" => swim = all,
                "float" => float = all,
                "ride" => ride = all,
                _ => jog = all,
            }
        }
        Sex {
            rest,
            idle,
            walk,
            jog,
            swim,
            float,
            ride,
        }
    };
    let sexes = [sex(), sex()];
    let np = r.u32();
    let mut pieces = Vec::with_capacity(np);
    for _ in 0..np {
        let name = r.text();
        let slot = r.text();
        let nv = r.u32();
        let vertices = (0..nv)
            .map(|_| {
                let p = [r.i16(), r.i16(), r.i16()];
                let n = [r.i8(), r.i8(), r.i8()];
                let uv = [r.i16(), r.i16()];
                let joints = [r.u8(), r.u8(), r.u8(), r.u8()];
                let mut weights = [0.0f32; 4];
                for w in &mut weights {
                    *w = f32::from(r.u8()) / 255.0;
                }
                Vertex {
                    p,
                    n,
                    uv,
                    joints,
                    weights,
                }
            })
            .collect();
        let ni = r.u32();
        let indices = (0..ni).map(|_| u32::from(r.u16())).collect();
        pieces.push(Piece {
            name,
            slot,
            vertices,
            indices,
        });
    }
    refit_tops(&mut pieces, &bones, &sexes);
    Some(Kit {
        bones,
        sexes,
        pieces,
    })
}

/// The men's tops come out of the converter as boxes: from the shoulders down, the cloth
/// falls straight at the width of the shoulders. Below the armpits, each ring of the body
/// of the top is brought back towards the trunk it covers (a little room, a little more
/// towards the hem), never wider than it was, and drapes smoothly from one ring to the
/// next. The sleeves and what is above the armpits stay as they are.
fn refit_tops(pieces: &mut [Piece], bones: &[String], sexes: &[Sex; 2]) {
    const BINS: usize = 32;
    let trunk_bone = |j: u8| {
        bones
            .get(usize::from(j))
            .is_some_and(|b| b == "pelvis" || b.starts_with("spine") || b.starts_with("clavicle"))
    };
    let main = |v: &Vertex| {
        let mut best = 0;
        for k in 1..4 {
            if v.weights[k] > v.weights[best] {
                best = k;
            }
        }
        v.joints[best]
    };
    let rest = |sex: usize, name: &str| {
        bones
            .iter()
            .position(|b| b == name)
            .and_then(|i| sexes[sex].rest.get(i).copied())
    };
    // The trunk, and what is worn under the top (the waist of the trousers), so that the
    // top always covers it.
    let mut body: Vec<V3> = match pieces.iter().find(|p| p.name == "m_body") {
        Some(b) => b
            .vertices
            .iter()
            .filter(|v| {
                trunk_bone(main(v))
                    || bones
                        .get(usize::from(main(v)))
                        .is_some_and(|b| b.starts_with("thigh"))
            })
            .map(|v| v.p)
            .collect(),
        None => return,
    };
    for under in pieces
        .iter()
        .filter(|p| BOTTOMS.iter().any(|b| p.name == format!("m_{b}")))
    {
        body.extend(under.vertices.iter().map(|v| v.p));
    }
    let Some(arm) = rest(0, "upperarm_l") else {
        return;
    };
    // Below the armpit; and the hips, where the cloth starts to fall freely again.
    let armpit = arm[1] - 0.07;
    let hips = rest(0, "pelvis").map_or(armpit - 0.4, |p| p[1]);
    for piece in pieces
        .iter_mut()
        .filter(|p| p.name.starts_with("m_") && TOPS.iter().any(|t| p.name.ends_with(t)))
    {
        // The body of the top: the part of the texture left of 0.63 (the sleeves are on
        // the right), in rings around the spine.
        let trunk: Vec<usize> = (0..piece.vertices.len())
            .filter(|&i| {
                let p = piece.vertices[i].p;
                piece.vertices[i].uv[0] <= 0.63 || (p[1] < armpit - 0.1 && p[0].abs() < 0.3)
            })
            .collect();
        if trunk.is_empty() {
            continue;
        }
        // The spine's depth: where the rings are widest sideways.
        let mut sides: Vec<(f32, f32)> = trunk
            .iter()
            .map(|&i| piece.vertices[i].p)
            .map(|p| (p[0].abs(), p[2]))
            .collect();
        sides.sort_by(|a, b| b.0.total_cmp(&a.0));
        let take = sides.len().clamp(1, 40);
        let zc = sides[..take].iter().map(|s| s.1).sum::<f32>() / take as f32;
        let polar = |p: V3| {
            let (x, z) = (p[0], p[2] - zc);
            let a = x.atan2(-z).rem_euclid(std::f32::consts::TAU);
            (a, x.hypot(z))
        };
        let bin = |a: f32| ((a / std::f32::consts::TAU) * BINS as f32) as usize % BINS;
        // The rings, from the top down.
        let mut heights: Vec<f32> = trunk.iter().map(|&i| piece.vertices[i].p[1]).collect();
        heights.sort_by(|a, b| b.total_cmp(a));
        heights.dedup_by(|a, b| (*a - *b).abs() < 0.004);
        let rings: Vec<Vec<usize>> = heights
            .iter()
            .map(|&y| {
                trunk
                    .iter()
                    .copied()
                    .filter(|&i| (piece.vertices[i].p[1] - y).abs() < 0.004)
                    .collect()
            })
            .collect();
        // What each ring measures now, and the body under it, in each direction.
        let measured: Vec<[f32; BINS]> = rings
            .iter()
            .map(|ring| {
                let mut m = [0.0f32; BINS];
                for &i in ring {
                    let (a, r) = polar(piece.vertices[i].p);
                    m[bin(a)] = m[bin(a)].max(r);
                }
                m
            })
            .collect();
        let mut target: Vec<[f32; BINS]> = Vec::with_capacity(rings.len());
        for (n, &y) in heights.iter().enumerate() {
            let mut skin = [f32::NAN; BINS];
            for p in body.iter().filter(|p| (p[1] - y).abs() < 0.02) {
                let (a, r) = polar(*p);
                let k = bin(a);
                if skin[k].is_nan() || r > skin[k] {
                    skin[k] = r;
                }
            }
            for _ in 0..BINS {
                let before = skin;
                for k in 0..BINS {
                    if before[k].is_nan() {
                        let (l, r) = (before[(k + BINS - 1) % BINS], before[(k + 1) % BINS]);
                        skin[k] = if l.is_nan() {
                            r
                        } else if r.is_nan() {
                            l
                        } else {
                            (l + r) / 2.0
                        };
                    }
                }
            }
            // Smooth around: cloth does not follow every muscle.
            for _ in 0..4 {
                let smooth = skin;
                for k in 0..BINS {
                    skin[k] =
                        (smooth[(k + BINS - 1) % BINS] + 2.0 * smooth[k] + smooth[(k + 1) % BINS])
                            / 4.0;
                }
            }
            // Some room at the chest, more towards the hem.
            let fall = ((armpit - y) / (armpit - hips).max(0.05)).clamp(0.0, 1.0);
            let room = 0.026 + 0.02 * fall;
            let mut now = [0.0f32; BINS];
            for k in 0..BINS {
                let fit = if skin[k].is_nan() {
                    measured[n][k]
                } else {
                    skin[k] + room
                };
                now[k] = if y > armpit {
                    measured[n][k]
                } else {
                    match target.last() {
                        // Draping down from the chest; from the hips, straight down.
                        Some(prev) if y < hips => fit.max(prev[k]),
                        Some(prev) => fit.max(prev[k] - 0.005),
                        None => fit,
                    }
                };
                now[k] = now[k].min(measured[n][k]);
            }
            target.push(now);
        }
        // Smooth along, below the armpits, without going inside what was fitted.
        for _ in 0..3 {
            let t = target.clone();
            for n in 1..t.len().saturating_sub(1) {
                if heights[n] > armpit {
                    continue;
                }
                for k in 0..BINS {
                    let s = (t[n - 1][k] + 2.0 * t[n][k] + t[n + 1][k]) / 4.0;
                    target[n][k] = s.max(t[n][k] * 0.985).min(measured[n][k]);
                }
            }
        }
        for (n, ring) in rings.iter().enumerate() {
            if heights[n] > armpit {
                continue;
            }
            for &i in ring {
                let p = piece.vertices[i].p;
                let (a, r) = polar(p);
                let want = target[n][bin(a)].min(r);
                if r > 1e-4 {
                    let k = want / r;
                    piece.vertices[i].p = [p[0] * k, p[1], zc + (p[2] - zc) * k];
                }
            }
        }
        // Normals again, from the faces, for the body of the top.
        let mut normals = vec![[0.0f32; 3]; piece.vertices.len()];
        for t in piece.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| i as usize);
            let (pa, pb, pc) = (
                piece.vertices[a].p,
                piece.vertices[b].p,
                piece.vertices[c].p,
            );
            let n = cross(sub(pb, pa), sub(pc, pa));
            for i in [a, b, c] {
                for j in 0..3 {
                    normals[i][j] += n[j];
                }
            }
        }
        for &i in &trunk {
            let n = normalize(normals[i]);
            // Keep the side the converter chose (outwards).
            let old = piece.vertices[i].n;
            let same = n[0] * old[0] + n[1] * old[1] + n[2] * old[2] >= 0.0;
            piece.vertices[i].n = if same { n } else { [-n[0], -n[1], -n[2]] };
        }
    }
}

static KIT: OnceLock<Option<Kit>> = OnceLock::new();

/// The kit's data, as the server sends it to the browser.
#[cfg(not(target_arch = "wasm32"))]
pub fn data() -> &'static [u8] {
    include_bytes!("../assets/people/people.bin")
}

/// Gives the kit's data (`people.bin`), for the browser, which fetches it. Elsewhere it is
/// built in.
pub fn provide(bytes: &[u8]) {
    let _ = KIT.set(read(bytes));
}

fn kit() -> Option<&'static Kit> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        KIT.get_or_init(|| read(data())).as_ref()
    }
    #[cfg(target_arch = "wasm32")]
    {
        KIT.get().and_then(|k| k.as_ref())
    }
}

/// Whether the characters can be drawn (in the browser, once their data has arrived).
pub fn ready() -> bool {
    kit().is_some()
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

fn skin(bones: &[Bone], v: &Vertex) -> (V3, V3) {
    let (mut p, mut n) = ([0.0; 3], [0.0; 3]);
    for k in 0..4 {
        let w = v.weights[k];
        if w > 0.0 {
            let m = &bones[usize::from(v.joints[k])];
            let a = apply(m, v.p);
            let b = turn(m, v.n);
            for i in 0..3 {
                p[i] += a[i] * w;
                n[i] += b[i] * w;
            }
        }
    }
    (p, normalize(n))
}

/// Skin tones: the texture, and the colour laid over it.
fn skin_tone(tone: u8) -> (&'static str, Rgba) {
    match tone {
        0 => ("light", [1.0, 1.0, 1.0, 1.0]),
        1 => ("light", [0.93, 0.84, 0.76, 1.0]),
        2 => ("dark", [1.0, 1.0, 1.0, 1.0]),
        _ => ("dark", [0.8, 0.76, 0.74, 1.0]),
    }
}

/// The texture names, as `'static` strings.
fn texture(name: &str) -> &'static str {
    crate::textures::NAMES
        .iter()
        .find(|n| **n == name)
        .copied()
        .unwrap_or("white")
}

/// A character in a pose: textured parts (head, eyes, brows, hair, clothes, hands) and the
/// sneakers, about 1.7 m tall, standing on the origin, facing −Z. `None` for a number past
/// [`COUNT`], or until the data is there (in the browser).
pub fn model(n: u16, pose: Pose) -> Option<Model> {
    let kit = kit()?;
    let who = *everyone().get(usize::from(n))?;
    let sex = &kit.sexes[usize::from(who.female)];
    let frames = match pose {
        Pose::Idle(f) => sex.idle.get(usize::from(f)),
        Pose::Walk(f) => sex.walk.get(usize::from(f)),
        Pose::Jog(f) => sex.jog.get(usize::from(f)),
        Pose::Swim(f) => sex.swim.get(usize::from(f)),
        Pose::Float(f) => sex.float.get(usize::from(f)),
        Pose::Ride(f) => sex.ride.get(usize::from(f)),
    };
    let bones = frames.or(sex.idle.first())?;
    let s = if who.female { "f" } else { "m" };
    let (tone, tint) = skin_tone(who.skin);
    let hair_tint = hex(HAIR_COLOURS[usize::from(who.hair_colour) % HAIR_COLOURS.len()]);
    let hair = match (who.female, who.hair) {
        (false, 0) => "m_hair_buzzed",
        (false, _) => "m_hair_parted",
        // Long hair, or a bun.
        (true, 1) => "f_hair_buns",
        (true, _) => "f_hair_long",
    };
    let top = TOPS[usize::from(who.top) % TOPS.len()];
    let bottom = BOTTOMS[usize::from(who.bottom) % BOTTOMS.len()];
    let top_colour = hex(TOP_COLOURS[usize::from(who.top_colour) % TOP_COLOURS.len()]);
    let bottom_colour = hex(match who.bottom {
        0 => JEANS[usize::from(who.bottom_colour) % JEANS.len()],
        3 => SKIRTS[usize::from(who.bottom_colour) % SKIRTS.len()],
        _ => FLEECE[usize::from(who.bottom_colour) % FLEECE.len()],
    });
    let mut wanted: Vec<(String, &'static str, Rgba)> = vec![
        (
            format!("{s}_body"),
            texture(&format!("head_{s}_{tone}")),
            tint,
        ),
        (format!("{s}_eyes"), "eye", [1.0; 4]),
        (
            format!("{s}_brows"),
            texture(&format!("hair_{}", if who.female { 2 } else { 1 })),
            hair_tint,
        ),
        (hair.to_owned(), "", hair_tint),
        (
            format!("{s}_{bottom}"),
            texture(&format!("{bottom}_{s}")),
            bottom_colour,
        ),
        (
            format!("{s}_{top}"),
            texture(&format!("{top}_{s}")),
            top_colour,
        ),
    ];
    if who.beard {
        wanted.push(("m_beard".to_owned(), "", hair_tint));
    }
    let mut parts = Vec::new();
    for (name, tex, colour) in &wanted {
        for piece in kit.pieces.iter().filter(|p| p.name == *name) {
            // The hair takes the texture of its slot.
            let (tex, colour) = if tex.is_empty() {
                (texture(&piece.slot), *colour)
            } else {
                (*tex, *colour)
            };
            let mut mesh = Mesh::default();
            for v in &piece.vertices {
                let (p, n) = skin(bones, v);
                mesh.positions.push(p);
                mesh.normals.push(n);
                mesh.colors.push(colour);
                mesh.uvs.push(v.uv);
            }
            mesh.indices = piece.indices.clone();
            if TOPS.iter().any(|t| name.ends_with(t)) {
                shade_cloth(&mut mesh);
            }
            parts.push(Part::textured("person", tex, mesh));
        }
    }
    if who.female && hair == "f_hair_long" {
        // Long hair: locks falling down the back and over the shoulders.
        let mut locks = long_hair(kit, sex, bones, hair_tint);
        locks.uvs = locks
            .positions
            .iter()
            .map(|p| [p[0] * 3.0, p[1] * 2.0])
            .collect();
        parts.push(Part::textured("person", texture("hair_2"), locks));
    }
    let mut shoe = sneakers(kit, sex, bones, who.sneakers);
    if who.top == 2 {
        shoe.add(&hood(kit, sex, bones, top_colour), Place::at([0.0; 3]));
    }
    parts.push(Part::fixed("person", shoe));
    // A shadow on the ground; none in the water (the ripples show where one swims).
    if !matches!(pose, Pose::Swim(_) | Pose::Float(_)) {
        parts.push(Part::fixed(
            "shadow",
            Mesh::default().with(
                &Mesh::disc(0.34, glow(hex("#0d2a22")), 16),
                Place::at([0.0, 0.01, 0.0]),
            ),
        ));
    }
    Some(Model {
        parts,
        environment: None,
    })
}

/// The cloth of a top, whose texture is plain: stitched bands at the hem, the collar and
/// the ends of the sleeves, and soft shadows on the sides and underneath (under the arms,
/// below the chest), so that it reads as fabric with volume and not as a flat shape.
fn shade_cloth(mesh: &mut Mesh) {
    if mesh.positions.is_empty() {
        return;
    }
    let (mut low, mut high, mut wide) = (f32::MAX, f32::MIN, 0.0f32);
    for p in &mesh.positions {
        low = low.min(p[1]);
        high = high.max(p[1]);
        wide = wide.max(p[0].abs());
    }
    let tall = (high - low).max(0.01);
    for i in 0..mesh.positions.len() {
        let p = mesh.positions[i];
        let n = mesh.normals[i];
        let mut k = 1.0f32;
        // Stitched bands: the hem, the collar, the cuffs.
        if p[1] - low < tall * 0.045 {
            k *= 0.8;
        }
        if high - p[1] < tall * 0.06 {
            k *= 0.78;
        }
        if wide - p[0].abs() < wide * 0.05 {
            k *= 0.8;
        }
        // Shadows: facing down (under the arms, the lower edge), facing sideways.
        k *= 1.0 - 0.22 * (-n[1]).max(0.0) - 0.12 * n[0].abs();
        // Lighter on the chest and the shoulders, a little darker towards the hem, and
        // soft folds where the cloth gathers at the waist.
        let h = (p[1] - low) / tall;
        k *= 0.86 + 0.18 * h + 0.08 * n[1].max(0.0);
        if h < 0.35 {
            k *= 1.0 - 0.06 * ((p[0] * 38.0).sin() * 0.5 + 0.5) * (1.0 - h / 0.35);
        }
        let c = &mut mesh.colors[i];
        for ch in c.iter_mut().take(3) {
            *ch = (*ch * k).clamp(0.0, 1.0);
        }
    }
}

/// A sole or upper outline: a rounded foot shape, `length` long and `width` wide, the toe
/// towards −Z, as points around (x, z).
fn outline(length: f32, width: f32, steps: usize) -> Vec<[f32; 2]> {
    (0..steps)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / steps as f32;
            let (c, s) = (a.cos(), a.sin());
            // A superellipse, narrower at the heel (+Z) than at the toe.
            let e = 2.6;
            let x = c.signum() * c.abs().powf(2.0 / e) * width / 2.0;
            let z = s.signum() * s.abs().powf(2.0 / e) * length / 2.0;
            let narrow = if z > 0.0 {
                1.0 - 0.18 * (z / (length / 2.0))
            } else {
                1.0 - 0.1 * (-z / (length / 2.0)).powi(3)
            };
            [x * narrow, z]
        })
        .collect()
}

/// A shape lofted through rings: each ring is the outline scaled by `scale(t, z)` at the
/// height `height(t, z)`, all of one colour, closed at the top and the bottom; only the
/// triangles whose centre passes `keep(t, x, z)` stay (an overlay cut to its panel).
fn loft(
    ring: &[[f32; 2]],
    levels: usize,
    scale: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32) -> f32,
    colour: Rgba,
    keep: impl Fn(f32, f32, f32) -> bool,
    caps: bool,
) -> Mesh {
    let mut m = Mesh::default();
    let n = ring.len();
    let mut level = Vec::new();
    for l in 0..=levels {
        let t = l as f32 / levels as f32;
        for p in ring {
            let k = scale(t, p[1]);
            m.positions
                .push([p[0] * k, height(t, p[1]), p[1] * k.clamp(0.97, 1.0)]);
            m.normals.push([0.0, 1.0, 0.0]);
            m.colors.push(colour);
            level.push(t);
        }
    }
    let centre_of = |m: &Mesh, tri: [u32; 3]| {
        let p = tri.map(|i| m.positions[i as usize]);
        let t = tri.iter().map(|&i| level[i as usize]).sum::<f32>() / 3.0;
        (
            t,
            (p[0][0] + p[1][0] + p[2][0]) / 3.0,
            (p[0][2] + p[1][2] + p[2][2]) / 3.0,
        )
    };
    let mut indices = Vec::new();
    for l in 0..levels {
        for i in 0..n {
            let a = (l * n + i) as u32;
            let b = (l * n + (i + 1) % n) as u32;
            let c = a + n as u32;
            let d = b + n as u32;
            // Whole quads: the panels have clean, stepped edges.
            let (t1, x1, z1) = centre_of(&m, [a, c, b]);
            let (t2, x2, z2) = centre_of(&m, [b, c, d]);
            if keep((t1 + t2) / 2.0, (x1 + x2) / 2.0, (z1 + z2) / 2.0) {
                indices.extend([a, c, b, b, c, d]);
            }
        }
    }
    if caps {
        for (l, up) in [(0usize, false), (levels, true)] {
            let centre = m.positions.len() as u32;
            let mid = (0..n).fold([0.0f32; 3], |s, i| {
                let p = m.positions[l * n + i];
                [
                    s[0] + p[0] / n as f32,
                    s[1] + p[1] / n as f32,
                    s[2] + p[2] / n as f32,
                ]
            });
            m.positions.push(mid);
            m.normals.push([0.0, if up { 1.0 } else { -1.0 }, 0.0]);
            m.colors.push(colour);
            for i in 0..n {
                let a = (l * n + i) as u32;
                let b = (l * n + (i + 1) % n) as u32;
                if up {
                    indices.extend([centre, a, b]);
                } else {
                    indices.extend([centre, b, a]);
                }
            }
        }
    }
    m.indices = indices;
    m.smooth_normals();
    // Outward normals on the sides.
    for i in 0..m.normals.len() {
        let p = m.positions[i];
        let n = m.normals[i];
        if n[1].abs() < 0.9 && n[0] * p[0] + n[2] * p[2] < 0.0 {
            m.normals[i] = [-n[0], n[1], -n[2]];
        }
    }
    m
}

/// Low-top basketball sneakers in a colourway: a flat white cupsole with a toe spring,
/// a boxy upper, and its overlays in the second colour, raised over it with crisp edges
/// (toe cap, mudguard along the sole, eyestay around the laces, heel counter), a padded
/// collar, a tongue with its tab, laces. No brand: the colours make them.
pub fn sneaker(colourway: u8) -> Mesh {
    let (upper, overlay, sole) = SNEAKERS[usize::from(colourway) % SNEAKERS.len()];
    let (upper, overlay, sole) = (hex(upper), hex(overlay), hex(sole));
    let outsole = mix(sole, hex("#2a2420"), 0.35);
    let (length, width) = (0.29, 0.11);
    let half = length / 2.0;
    let ring = outline(length, width, 44);
    // The toe lifts a little off the ground.
    let spring = |z: f32| ((-z / half - 0.55).max(0.0) / 0.45).powi(2) * 0.012;
    let mut m = Mesh::default();
    m.add(
        &loft(
            &ring,
            1,
            |_, _| 1.035,
            |t, z| spring(z) + t * 0.008,
            outsole,
            |_, _, _| true,
            true,
        ),
        Place::at([0.0; 3]),
    );
    m.add(
        &loft(
            &ring,
            2,
            |t, _| 1.035 - t * 0.006,
            |t, z| spring(z) + 0.008 + t * (0.026 + if z > 0.0 { 0.004 } else { 0.0 }),
            sole,
            |_, _, _| true,
            true,
        ),
        Place::at([0.0; 3]),
    );
    // The upper: straight sides, then rounding over to the laces; low at the toe.
    let base = |z: f32| spring(z) + 0.034;
    let top = |z: f32| {
        let u = (z / half).clamp(-1.0, 1.0);
        if u < -0.15 {
            0.078 + (u + 1.0) / 0.85 * 0.029
        } else {
            0.107 + (u + 0.15) * 0.008
        }
    };
    let upper_scale = |grow: f32| {
        move |t: f32, z: f32| {
            let u = z / half;
            let toe = if u < -0.4 {
                1.0 - 0.18 * t * ((-u - 0.4) / 0.6)
            } else {
                1.0
            };
            let round = if t < 0.6 {
                1.0 - 0.06 * t
            } else {
                0.964 - (t - 0.6).powi(2) * 2.2
            };
            round * toe * 0.985 * grow
        }
    };
    let height = |t: f32, z: f32| base(z) + (top(z) - base(z)) * t;
    m.add(
        &loft(
            &ring,
            12,
            upper_scale(1.0),
            height,
            upper,
            |_, _, _| true,
            true,
        ),
        Place::at([0.0; 3]),
    );
    // The overlays, a hair larger, kept where they belong.
    m.add(
        &loft(
            &ring,
            12,
            upper_scale(1.018),
            |t, z| height(t, z) + 0.0015,
            overlay,
            |t, x, z| {
                let u = z / half;
                let toe_cap = u < -0.58 && t < 0.95;
                let mudguard = t < 0.24;
                let heel = u > 0.45 && t < 0.98 && !(u < 0.62 && t > 0.75);
                let eyestay =
                    t > 0.72 && x.abs() > 0.022 && x.abs() < 0.04 && (-0.45..0.42).contains(&u);
                toe_cap || mudguard || heel || eyestay
            },
            false,
        ),
        Place::at([0.0; 3]),
    );
    // The padded collar around the opening, the tongue and its tab, the laces.
    let collar: Vec<V3> = (0..=24)
        .map(|i| {
            let a = std::f32::consts::TAU * i as f32 / 24.0;
            [
                a.cos() * 0.036,
                0.113 + (a.sin() * 0.5 + 0.5) * 0.006,
                0.075 + a.sin() * 0.048,
            ]
        })
        .collect();
    m.add(
        &Mesh::tube(&collar, |_| 0.0065, |_| overlay, 8),
        Place::at([0.0; 3]),
    );
    // The lining, dark, inside the opening.
    m.add(
        &Mesh::ellipsoid([0.032, 0.004, 0.044], hex("#2a2a30"), 14),
        Place::at([0.0, 0.112, 0.075]),
    );
    m.add(
        &Mesh::ellipsoid([0.026, 0.008, 0.075], upper, 12),
        Place::at([0.0, 0.112, 0.0]).rot([-9.0, 0.0, 0.0]),
    );
    m.add(
        &Mesh::ellipsoid([0.018, 0.022, 0.006], overlay, 8),
        Place::at([0.0, 0.128, 0.03]).rot([-30.0, 0.0, 0.0]),
    );
    for k in 0..6 {
        let z = -0.06 + k as f32 * 0.018;
        let y = 0.096 + k as f32 * 0.0028;
        m.add(
            &Mesh::tube(
                &[[-0.023, y, z - 0.004], [0.023, y + 0.003, z + 0.004]],
                |_| 0.0028,
                |_| sole,
                5,
            ),
            Place::at([0.0; 3]),
        );
    }
    // A heel tab, in the upper's colour.
    m.add(
        &Mesh::ellipsoid([0.016, 0.02, 0.006], upper, 8),
        Place::at([0.0, 0.1, half - 0.004]),
    );
    m
}

/// Long hair falling from the back of the head down between the shoulder blades and over
/// the shoulders: tapered locks, side by side, carried by the head.
fn long_hair(kit: &Kit, sex: &Sex, bones: &[Bone], colour: Rgba) -> Mesh {
    let find = |b: &str| kit.bones.iter().position(|x| x == b).unwrap_or(0);
    let head = sex.rest[find("Head")];
    let mut m = Mesh::default();
    let count = 13;
    for i in 0..count {
        // Around the back of the head, from one ear to the other.
        let a = (i as f32 / (count - 1) as f32 - 0.5) * 3.3;
        let (sx, sz) = (a.sin(), a.cos());
        let start = [head[0] + sx * 0.085, head[1] + 0.07, head[2] + sz * 0.08];
        let side = sx.abs();
        let length = 0.3 - side * 0.08;
        let path: Vec<V3> = (0..=8)
            .map(|k| {
                let t = k as f32 / 8.0;
                // Out over the head and the neck, then straight down the back.
                let bulge = (std::f32::consts::PI * t.min(0.5) * 2.0).sin() * 0.035;
                [
                    start[0] + sx * (bulge + t * 0.03 * side),
                    start[1] - t * length,
                    start[2] + sz * (bulge + t * 0.05) + t * 0.035,
                ]
            })
            .collect();
        let shade = mix(colour, hex("#000000"), (i % 3) as f32 * 0.06);
        m.add(
            &Mesh::tube(&path, |t| 0.034 * (1.0 - t * 0.55), |_| shade, 6),
            Place::at([0.0; 3]),
        );
    }
    let b = &bones[find("Head")];
    for p in &mut m.positions {
        *p = apply(b, *p);
    }
    for n in &mut m.normals {
        *n = normalize(turn(b, *n));
    }
    m
}

/// The hood of a hoodie, lying folded around the back of the neck, and its two strings,
/// carried by the top of the spine.
fn hood(kit: &Kit, sex: &Sex, bones: &[Bone], colour: Rgba) -> Mesh {
    let find = |b: &str| kit.bones.iter().position(|x| x == b).unwrap_or(0);
    let neck = sex.rest[find("neck_01")];
    let chest = find("spine_03");
    let mut m = Mesh::default();
    let fold = mix(colour, hex("#000000"), 0.12);
    let arc: Vec<V3> = (0..=18)
        .map(|i| {
            let a = (i as f32 / 18.0 - 0.5) * 3.9;
            [
                neck[0] + a.sin() * 0.092,
                neck[1] - 0.025 - (1.0 - a.cos()) * 0.02,
                neck[2] + 0.012 + a.cos() * 0.075,
            ]
        })
        .collect();
    m.add(
        &Mesh::tube(
            &arc,
            |t| 0.022 + 0.03 * (std::f32::consts::PI * t).sin(),
            |_| fold,
            10,
        ),
        Place::at([0.0; 3]),
    );
    for side in [-1.0f32, 1.0] {
        let x = neck[0] + side * 0.035;
        m.add(
            &Mesh::tube(
                &[
                    [x, neck[1] - 0.03, neck[2] - 0.085],
                    [x + side * 0.004, neck[1] - 0.1, neck[2] - 0.105],
                    [x + side * 0.006, neck[1] - 0.17, neck[2] - 0.115],
                ],
                |_| 0.0035,
                |_| mix(colour, hex("#ffffff"), 0.55),
                5,
            ),
            Place::at([0.0; 3]),
        );
    }
    let b = &bones[chest];
    for p in &mut m.positions {
        *p = apply(b, *p);
    }
    for n in &mut m.normals {
        *n = normalize(turn(b, *n));
    }
    m
}

/// The pair of sneakers, each carried by its foot into the pose.
fn sneakers(kit: &Kit, sex: &Sex, bones: &[Bone], colourway: u8) -> Mesh {
    let find = |b: &str| kit.bones.iter().position(|x| x == b).unwrap_or(0);
    let shoe = sneaker(colourway);
    let mut out = Mesh::default();
    for (foot, ball) in [("foot_l", "ball_l"), ("foot_r", "ball_r")] {
        let (f, b) = (find(foot), find(ball));
        let (fp, bp) = (sex.rest[f], sex.rest[b]);
        // Standing: the shoe under the foot, from the heel to beyond the toes.
        let dir = normalize([bp[0] - fp[0], 0.0, bp[2] - fp[2]]);
        let yaw = (-dir[0]).atan2(-dir[2]).to_degrees();
        let centre = [
            fp[0] + (bp[0] - fp[0]) * 0.55,
            0.0,
            fp[2] + (bp[2] - fp[2]) * 0.55,
        ];
        let mut placed = Mesh::default();
        placed.add(&shoe, Place::at(centre).rot([0.0, yaw, 0.0]));
        // Then carried by the foot (the toes do not bend in a sneaker).
        let m = &bones[f];
        for p in &mut placed.positions {
            *p = apply(m, *p);
        }
        for n in &mut placed.normals {
            *n = normalize(turn(m, *n));
        }
        out.add(&placed, Place::at([0.0; 3]));
    }
    let _ = (cross, sub);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mens_tops_follow_the_trunk_and_cover_the_trousers() {
        let kit = kit().expect("the kit");
        let piece = |name: &str| kit.pieces.iter().find(|p| p.name == name).unwrap();
        let tee = piece("m_tee");
        let arm = kit.bones.iter().position(|b| b == "upperarm_l").unwrap();
        let armpit = kit.sexes[0].rest[arm][1] - 0.07;
        let trunk = |y: f32| {
            tee.vertices
                .iter()
                .filter(|v| v.uv[0] <= 0.63 && (v.p[1] - y).abs() < 0.012)
                .map(|v| v.p[0].abs())
                .fold(0.0f32, f32::max)
        };
        let pelvis = kit.bones.iter().position(|b| b == "pelvis").unwrap();
        let hips = kit.sexes[0].rest[pelvis][1];
        let waist = (armpit + hips) / 2.0;
        // Narrower at the waist than under the arms: no more box.
        assert!(
            trunk(waist) < trunk(armpit - 0.02) * 0.9,
            "{} {}",
            trunk(waist),
            trunk(armpit - 0.02)
        );
        // At the hem, wider than the trousers under it.
        let low = tee
            .vertices
            .iter()
            .filter(|v| v.uv[0] <= 0.63)
            .map(|v| v.p[1])
            .fold(f32::MAX, f32::min);
        for bottom in ["m_jeans", "m_joggers"] {
            let under = piece(bottom)
                .vertices
                .iter()
                .filter(|v| (v.p[1] - (low + 0.02)).abs() < 0.01)
                .map(|v| v.p[0].abs())
                .fold(0.0f32, f32::max);
            assert!(
                trunk(low + 0.02) >= under,
                "{bottom}: {} < {under}",
                trunk(low + 0.02)
            );
        }
    }

    #[test]
    fn there_are_250_different_characters_who_stand_walk_and_jog() {
        let all = everyone();
        assert_eq!(all.len(), 250);
        assert!(all.iter().filter(|p| p.female).count() == 125);
        for n in [0u16, 1, 77, 249] {
            for pose in [Pose::Idle(0), Pose::Walk(5), Pose::Jog(3)] {
                let m = model(n, pose).expect("the kit is built in");
                let top = m
                    .parts
                    .iter()
                    .flat_map(|p| p.mesh.positions.iter())
                    .map(|p| p[1])
                    .fold(f32::MIN, f32::max);
                assert!((1.5..2.0).contains(&top), "{n} {pose:?}: {top}");
                assert!(m.parts.iter().any(|p| p.texture.is_some()));
                for p in &m.parts {
                    if p.texture.is_some() {
                        assert_eq!(p.mesh.uvs.len(), p.mesh.positions.len());
                    }
                }
            }
        }
        // The tops are not one flat colour: bands and shadows give them volume.
        let tee = everyone().iter().position(|p| p.top == 0).unwrap() as u16;
        let m = model(tee, Pose::Idle(0)).unwrap();
        let cloth = m
            .parts
            .iter()
            .find(|p| p.texture.is_some_and(|t| t.starts_with("tee_")))
            .unwrap();
        let shades: std::collections::BTreeSet<u32> = cloth
            .mesh
            .colors
            .iter()
            .map(|c| (c[0] * 100.0) as u32)
            .collect();
        assert!(shades.len() > 10, "{}", shades.len());
        // Swimming, no shadow on the water.
        for pose in [Pose::Swim(2), Pose::Float(1)] {
            let m = model(0, pose).unwrap();
            assert!(m.parts.iter().all(|p| p.name != "shadow"));
        }
        assert_eq!(Pose::parse("walk3"), Some(Pose::Walk(3)));
        assert_eq!(Pose::parse(&Pose::Jog(4).key()), Some(Pose::Jog(4)));
    }
}
