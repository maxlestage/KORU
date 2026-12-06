//! The places, in low-poly 3D: a relief around a flat clearing where the creatures stand,
//! props (ferns as korus, trees, stones, water, crystals, fireflies, clouds), a sky, the
//! light and the camera. Built from a seed per place: always the same.

use koru_core::PlaceId;

use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix};
use crate::model::{Environment, Model, Part};

/// A small deterministic noise.
/// A small deterministic noise, for the shapes and the scattering of props.
pub struct Noise(pub u64);

impl Noise {
    pub fn hash(&self, x: i32, z: i32) -> f32 {
        let mut h = self.0
            ^ (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (z as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        h ^= h >> 31;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 29;
        (h >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Smooth value noise in 0..1.
    pub fn at(&self, x: f32, z: f32) -> f32 {
        let (xi, zi) = (x.floor() as i32, z.floor() as i32);
        let (fx, fz) = (x - x.floor(), z - z.floor());
        let s = |t: f32| t * t * (3.0 - 2.0 * t);
        let (sx, sz) = (s(fx), s(fz));
        let a = self.hash(xi, zi) + (self.hash(xi + 1, zi) - self.hash(xi, zi)) * sx;
        let b = self.hash(xi, zi + 1) + (self.hash(xi + 1, zi + 1) - self.hash(xi, zi + 1)) * sx;
        a + (b - a) * sz
    }

    pub fn rand(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.rand()
    }
}

/// The look of a place.
pub(crate) struct Look {
    pub(crate) seed: u64,
    pub(crate) low: Rgba,
    pub(crate) high: Rgba,
    /// How tall the relief around the clearing is.
    pub(crate) hills: f32,
    pub(crate) sky_top: &'static str,
    pub(crate) sky_horizon: &'static str,
    pub(crate) sun: &'static str,
    pub(crate) ambient: &'static str,
    pub(crate) sun_direction: V3,
}

pub(crate) fn look(place: PlaceId) -> Look {
    let l = |seed, low, high, hills, sky_top, sky_horizon, sun, ambient, sun_direction| Look {
        seed,
        low: hex(low),
        high: hex(high),
        hills,
        sky_top,
        sky_horizon,
        sun,
        ambient,
        sun_direction,
    };
    match place {
        PlaceId::Camp => l(
            1,
            "#4f9a52",
            "#a6c86a",
            2.2,
            "#3f8ad8",
            "#d6ecff",
            "#fff0d2",
            "#8aa0bc",
            [0.6, -0.6, 0.55],
        ),
        PlaceId::Meadow => l(
            2,
            "#4fa860",
            "#9ad06a",
            1.6,
            "#4a9ad8",
            "#cfeaff",
            "#fff4d6",
            "#7a9ab0",
            [-0.4, -0.8, 0.5],
        ),
        PlaceId::River => l(
            3,
            "#3f8f6a",
            "#7fbf7a",
            1.8,
            "#3d7fc0",
            "#bfe4f0",
            "#fff2dc",
            "#6f93b0",
            [0.5, -0.7, 0.4],
        ),
        PlaceId::Grove => l(
            4,
            "#2f7a4f",
            "#5fae6a",
            3.0,
            "#2f6a5a",
            "#cfe8c0",
            "#f6ffd8",
            "#5a7f6a",
            [-0.3, -0.9, 0.3],
        ),
        PlaceId::Cave => l(
            5,
            "#3a3f4d",
            "#5a5f73",
            5.0,
            "#0f1220",
            "#2b2f3d",
            "#9fb8ff",
            "#3a3f5a",
            [0.2, -0.9, 0.4],
        ),
        PlaceId::Cliffs => l(
            6,
            "#7a8a6a",
            "#a8a8a0",
            6.0,
            "#4f7fb8",
            "#dde9f2",
            "#ffffff",
            "#8a9ab0",
            [0.6, -0.6, 0.5],
        ),
        PlaceId::Lake => l(
            7,
            "#2f5f4f",
            "#4a7f6a",
            0.8,
            "#0b1533",
            "#3a4f8a",
            "#bcd0ff",
            "#3a4a7a",
            [-0.5, -0.6, 0.6],
        ),
        PlaceId::Summit => l(
            8,
            "#8a7a8a",
            "#d8c8d0",
            1.2,
            "#5a4a8a",
            "#f3a86b",
            "#ffe0c0",
            "#8a7a9a",
            [0.7, -0.4, 0.6],
        ),
    }
}

/// The height of the ground: flat where the creatures stand, hilly around.
fn height(noise: &Noise, hills: f32, x: f32, z: f32) -> f32 {
    let centre = [0.0, 1.0];
    let d = ((x - centre[0]).powi(2) + ((z - centre[1]) * 0.8).powi(2)).sqrt();
    let rise = ((d - 3.2) / 6.0).clamp(0.0, 1.0);
    let n = noise.at(x * 0.25, z * 0.25) * 0.7 + noise.at(x * 0.7, z * 0.7) * 0.3;
    rise * rise * hills * (0.6 + n) + n * 0.12 - 0.06
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far `(x, z)` is from the middle of the clearing (stretched along the view).
fn from_clearing(x: f32, z: f32) -> f32 {
    (x.powi(2) + ((z - 1.0) * 0.8).powi(2)).sqrt()
}

/// Whether nothing grows at `(x, z)` (around the clearing at `(0, 1)`): under the water,
/// the tent or the fire.
pub(crate) fn bare(place: PlaceId, x: f32, z: f32) -> bool {
    let near = |cx: f32, cz: f32, r: f32| (x - cx).powi(2) + (z - cz).powi(2) < r * r;
    wet(place, x, z)
        || (place == PlaceId::Camp
            && (near(-2.4, 3.4, 1.8)
                || near(1.8, 2.4, 0.75)
                || near(2.75, 2.6, 0.7)
                || near(-0.6, 5.0, 0.7)))
}

/// Whether `(x, z)` (around the clearing at `(0, 1)`) is on the bank of the water: where
/// reeds grow. `Some(true)` on the water itself, where lilies float.
pub(crate) fn shore(place: PlaceId, x: f32, z: f32) -> Option<bool> {
    match place {
        PlaceId::River => {
            let (dx, dz) = (x - 1.4, z - 7.0);
            let along = dx * 0.62 + dz * 0.79;
            let across = dx * 0.79 - dz * 0.62;
            let bank = (across / 3.0).powi(2) + (along / 17.0).powi(2) < 1.0;
            (bank && !wet(place, x, z)).then_some(false)
        }
        PlaceId::Lake => {
            let d = (x.powi(2) + (z - 9.5).powi(2)).sqrt();
            if (2.0..6.2).contains(&d) {
                Some(true)
            } else if (6.9..8.6).contains(&d) {
                Some(false)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// The height of the lake's water in the scene of the place (in the open world, the pond
/// of the valley is lowered to its own level, `koru_core::world::POND`).
pub(crate) const LAKE_WATER: f32 = 0.45;

/// Whether `(x, z)` is under the water of the place.
fn wet(place: PlaceId, x: f32, z: f32) -> bool {
    match place {
        PlaceId::River => {
            let (dx, dz) = (x - 1.4, z - 7.0);
            let along = dx * 0.62 + dz * 0.79;
            let across = dx * 0.79 - dz * 0.62;
            (across / 2.0).powi(2) + (along / 16.3).powi(2) < 1.0
        }
        PlaceId::Lake => (x.powi(2) + (z - 9.5).powi(2)).sqrt() < 6.9,
        _ => false,
    }
}

/// The ground: a smooth relief, its colour in soft patches, a worn spot in the clearing,
/// rock on the slopes and snow on the summit.
fn ground(place: PlaceId, look: &Look, noise: &Noise) -> Mesh {
    let (size, n) = (34.0f32, 72u32);
    let step = size / n as f32;
    let origin = [-size / 2.0, -6.0];
    let height = |x: f32, z: f32| height(noise, look.hills, x, z);
    let patches = Noise(look.seed * 31 + 7);
    let worn = matches!(
        place,
        PlaceId::Camp | PlaceId::Meadow | PlaceId::Grove | PlaceId::River | PlaceId::Lake
    );
    let light = if place == PlaceId::Cave {
        look.high
    } else {
        hex("#e8ff9a")
    };
    let mut m = Mesh::default();
    for i in 0..=n {
        for j in 0..=n {
            let x = origin[0] + i as f32 * step;
            let z = origin[1] + j as f32 * step;
            let y = height(x, z);
            let dx = height(x + 0.25, z) - height(x - 0.25, z);
            let dz = height(x, z + 0.25) - height(x, z - 0.25);
            let normal = crate::mesh::normalize([-dx * 2.0, 1.0, -dz * 2.0]);
            let p = patches.at(x * 0.18, z * 0.18) * 0.65 + patches.at(x * 0.6, z * 0.6) * 0.35;
            let t = (y / look.hills.max(0.1)).clamp(0.0, 1.0);
            let mut c = mix(look.low, look.high, t * 0.6 + p * 0.4);
            c = mix(c, mix(c, light, 0.35), smoothstep(0.62, 0.8, p));
            if worn {
                let dirt = 1.0 - smoothstep(1.6, 3.0, from_clearing(x, z) + (p - 0.5) * 1.2);
                c = mix(c, mix(hex("#9a7a52"), hex("#b8966a"), p), dirt * 0.4);
            }
            c = mix(
                c,
                mix(hex("#8a8a86"), hex("#b0aca4"), p),
                smoothstep(0.3, 0.55, 1.0 - normal[1]) * 0.8,
            );
            if place == PlaceId::Summit {
                c = mix(c, hex("#ffffff"), smoothstep(0.6, 1.5, y) * 0.75);
            }
            c[3] = 1.0;
            m.positions.push([x, y, z]);
            m.normals.push(normal);
            m.colors.push(c);
        }
    }
    let row = n + 1;
    for i in 0..n {
        for j in 0..n {
            let a = i * row + j;
            // Facing up: cross(b - a, c - a) points up.
            m.indices
                .extend([a, a + 1, a + row, a + row, a + 1, a + row + 1]);
        }
    }
    m
}

/// Grass tufts, flowers and pebbles around the clearing, out of the water and away from
/// the tent and the fire of the camp.
fn cover(place: PlaceId, look: &Look, ground: &dyn Fn(f32, f32) -> f32) -> Mesh {
    use crate::nature::{flowers, grass, mossy_rock};
    let mut m = Mesh::default();
    if place == PlaceId::Cave {
        return m;
    }
    let mut noise = Noise(look.seed * 613 + 1);
    let density = Noise(look.seed * 17 + 3);
    let rocky = matches!(place, PlaceId::Cliffs | PlaceId::Summit);
    let base = mix(look.low, hex("#1d5a2a"), 0.45);
    let tip = mix(look.high, hex("#b8e86a"), 0.35);
    let step = 0.5f32;
    let mut x = -15.0f32;
    while x < 15.0 {
        let mut z = -4.5f32;
        while z < 22.0 {
            let (px, pz) = (x + noise.range(-0.22, 0.22), z + noise.range(-0.22, 0.22));
            z += step;
            let d = from_clearing(px, pz);
            // The clearing stays bare, but for short tufts in front of the creatures.
            let front = pz < -0.4 && d > 1.2;
            if (d < 2.3 && !front) || bare(place, px, pz) {
                continue;
            }
            let y = ground(px, pz);
            if place == PlaceId::Summit && y > 0.9 {
                continue;
            }
            let at = [px, y - 0.02, pz];
            let thick = density.at(px * 0.2, pz * 0.2);
            let chance = if rocky { 0.12 } else { 0.25 + 0.55 * thick };
            let roll = noise.rand();
            if roll < chance {
                let tall = smoothstep(2.3, 6.0, d);
                grass(
                    &mut m,
                    at,
                    noise.range(0.2, 0.32) + tall * 0.15,
                    base,
                    tip,
                    &mut noise,
                );
            }
            let roll = noise.rand();
            if roll < 0.045 && !rocky {
                let petals = [
                    hex("#ffd45c"),
                    hex("#ff8a9c"),
                    hex("#c4b2ff"),
                    hex("#ffffff"),
                    hex("#7cc7ff"),
                ][(noise.rand() * 5.0) as usize % 5];
                flowers(&mut m, at, petals, &mut noise);
            } else if roll < 0.06 {
                m.add(
                    &mossy_rock(noise.range(0.1, 0.28), hex("#8a95a5")),
                    Place::at(at).rot([0.0, noise.range(0.0, 360.0), 0.0]),
                );
            }
        }
        x += step;
    }
    m
}

/// The sky: a big sphere, its colour from the horizon to the top, glowing.
pub(crate) fn sky(look: &Look) -> Mesh {
    let (top, horizon) = (glow(hex(look.sky_top)), glow(hex(look.sky_horizon)));
    Mesh::sphere(90.0, top, 24).paint(move |p, _| {
        let t = (p[1] / 90.0).clamp(0.0, 1.0).powf(0.6);
        mix(horizon, top, t)
    })
}

/// A fern frond: a koru tube with a few leaflets.
fn fern(size: f32, color: Rgba) -> Mesh {
    let path = koru_path(size, 1.7, 36);
    let lighter = mix(color, hex("#ffffff"), 0.25);
    let mut m = Mesh::tube(
        &path,
        |t| size * 0.12 * (1.0 - t * 0.7),
        |t| mix(color, lighter, t),
        5,
    );
    for (i, p) in path.iter().enumerate().skip(4).step_by(5).take(5) {
        for side in [-1.0, 1.0] {
            m.add(
                &Mesh::ellipsoid([size * 0.22, size * 0.06, size * 0.03], color, 6),
                Place::at([p[0] + side * size * 0.2, p[1], 0.0]).rot([
                    0.0,
                    0.0,
                    side * (30.0 + i as f32),
                ]),
            );
        }
    }
    let mut out = Mesh::default();
    out.add(&m, Place::at([0.0, size * 1.6, 0.0]));
    out
}

fn tree(height: f32, leaves: Rgba, noise: &mut Noise) -> Mesh {
    crate::nature::tree(height, leaves, noise)
}

fn rock(size: f32, color: Rgba) -> Mesh {
    crate::nature::mossy_rock(size, color)
}

fn crystal(height: f32, color: Rgba) -> Mesh {
    Mesh::cone(
        height * 0.2,
        height,
        glow(color),
        glow(mix(color, hex("#ffffff"), 0.6)),
        5,
    )
    .faceted()
}

fn cloud(noise: &mut Noise) -> Mesh {
    let white = hex("#f4f8ff");
    let mut m = Mesh::default();
    for i in 0..5 {
        let r = noise.range(0.6, 1.1);
        m.add(
            &Mesh::sphere(r, white, 8),
            Place::at([
                i as f32 * 0.7 - 1.4,
                noise.range(-0.1, 0.3),
                noise.range(-0.2, 0.2),
            ])
            .scale([1.0, 0.7, 1.0]),
        );
    }
    m.faceted()
}

/// Places a prop at `(x, z)` on the ground, away from the clearing.
fn spot(noise: &mut Noise, ground: &dyn Fn(f32, f32) -> f32, min: f32, max: f32) -> V3 {
    loop {
        let angle = noise.range(-1.3, 1.3) + std::f32::consts::FRAC_PI_2;
        let d = noise.range(min, max);
        let (x, z) = (angle.cos() * d * 1.3, angle.sin() * d + 1.0);
        if z > -3.0 {
            return [x, ground(x, z) - 0.05, z];
        }
    }
}

/// The model of a place, with its environment (sky, light, camera).
/// The props of a place around its clearing (at `(0, 1)`), standing on `ground`: still
/// ones merged in one mesh, moving ones as parts.
pub(crate) fn decorate(
    id: PlaceId,
    look: &Look,
    ground: &dyn Fn(f32, f32) -> f32,
    noise: &mut Noise,
) -> (Mesh, Vec<Part>) {
    let _ = look;
    let mut statics = Mesh::default();
    let mut parts: Vec<Part> = Vec::new();
    let fern_c = hex("#4fcf8a");

    let count = |n: usize| 0..n;
    match id {
        PlaceId::Camp => {
            let tent_at = [-2.4, ground(-2.4, 3.4) - 0.03, 3.4];
            statics.add(
                &crate::nature::tent(),
                Place::at(tent_at).rot([0.0, 25.0, 0.0]),
            );
            statics.add(
                &crate::nature::barrel_and_crate(),
                Place::at([-0.9, ground(-0.9, 4.9), 4.9]).rot([0.0, -15.0, 0.0]),
            );
            let fire_at = [1.8, ground(1.8, 2.4) + 0.02, 2.4];
            let (ring, flames) = crate::nature::campfire(noise);
            statics.add(&ring, Place::at(fire_at));
            statics.add(
                &crate::nature::kettle(),
                Place::at(fire_at).rot([0.0, 90.0, 0.0]),
            );
            statics.add(
                &crate::nature::log_seat(),
                Place::at([fire_at[0] + 0.95, ground(2.75, 2.6), 2.6]).rot([0.0, 70.0, 0.0]),
            );
            let fire = Mesh::default().with(&flames, Place::at(fire_at));
            parts.push(Part::moving("fire", fire_at, fire, Anim::Flicker, 0.0, 1.0));
            for _ in count(5) {
                let at = spot(noise, ground, 4.0, 9.0);
                let t = tree(noise.range(1.4, 2.4), hex("#3f8a5a"), noise);
                // Room for the Great Koru (the clearing is a metre south of the centre).
                // And for the garden: no tree over its bed.
                if !crate::open::near_great_koru(at[0], at[2] - 1.0, 6.5)
                    && !crate::open::near_garden(at[0], at[2] - 1.0, 2.0)
                {
                    statics.add(&t, Place::at(at));
                }
            }
        }
        PlaceId::Meadow | PlaceId::Grove => {
            let (trees, ferns) = if id == PlaceId::Grove {
                (9, 16)
            } else {
                (4, 8)
            };
            for _ in count(trees) {
                let at = spot(noise, ground, 4.0, 11.0);
                let leaves = if id == PlaceId::Grove {
                    hex("#2f9d63")
                } else {
                    hex("#5fbf6a")
                };
                statics.add(&tree(noise.range(1.6, 3.0), leaves, noise), Place::at(at));
            }
            for i in count(ferns) {
                let at = spot(noise, ground, 2.8, 8.0);
                let f = fern(noise.range(0.3, 0.6), fern_c);
                let mesh = Mesh::default()
                    .with(&f, Place::at(at).rot([0.0, noise.range(0.0, 360.0), 0.0]));
                parts.push(Part::moving(
                    "fern",
                    at,
                    mesh,
                    Anim::Sway,
                    i as f32 * 0.13,
                    0.6,
                ));
            }
            if id == PlaceId::Meadow {
                for _ in count(40) {
                    let at = spot(noise, ground, 1.5, 9.0);
                    let petals = [
                        hex("#ffd45c"),
                        hex("#ff8a9c"),
                        hex("#c4b2ff"),
                        hex("#ffffff"),
                    ][(noise.rand() * 4.0) as usize % 4];
                    statics.add(
                        &Mesh::frustum(0.01, 0.01, 0.22, hex("#3f8f4a"), hex("#3f8f4a"), 4),
                        Place::at(at),
                    );
                    statics.add(
                        &Mesh::sphere(0.06, petals, 6).faceted(),
                        Place::at([at[0], at[1] + 0.24, at[2]]),
                    );
                }
            }
        }
        PlaceId::River => {
            let water = Mesh::default().with(
                &Mesh::ellipsoid([1.6, 0.05, 16.0], hex("#4aa8e0"), 24)
                    .paint(|p, c| mix(c, hex("#bfe8ff"), ((p[0] * 3.0).sin() * 0.5 + 0.5) * 0.3)),
                Place::at([1.4, 0.16, 7.0]).rot([0.0, 38.0, 0.0]),
            );
            parts.push(Part::moving(
                "water",
                [1.4, 0.16, 7.0],
                water,
                Anim::Ripple,
                0.0,
                1.0,
            ));
            for _ in count(10) {
                let along = noise.range(-4.0, 12.0);
                let at = [
                    1.4 + (along - 7.0) * 0.62 + noise.range(-1.4, 1.4),
                    0.05,
                    7.0 + (along - 7.0) * 0.79,
                ];
                statics.add(
                    &rock(noise.range(0.15, 0.45), hex("#8a95a5")),
                    Place::at(at),
                );
            }
            for _ in count(5) {
                let at = spot(noise, ground, 5.0, 11.0);
                statics.add(
                    &tree(noise.range(1.5, 2.6), hex("#3f9a63"), noise),
                    Place::at([at[0] - 2.0, at[1], at[2]]),
                );
            }
        }
        PlaceId::Cave => {
            for _ in count(16) {
                let at = spot(noise, ground, 3.5, 8.0);
                statics.add(&rock(noise.range(0.6, 1.6), hex("#4a4f63")), Place::at(at));
            }
            for i in count(9) {
                let at = spot(noise, ground, 2.6, 6.0);
                let color = [hex("#7cc7ff"), hex("#c4b2ff"), hex("#6fe09a")][i % 3];
                let mesh = Mesh::default().with(
                    &crystal(noise.range(0.4, 1.0), color),
                    Place::at(at).rot([noise.range(-15.0, 15.0), 0.0, noise.range(-15.0, 15.0)]),
                );
                parts.push(Part::moving(
                    "crystal",
                    at,
                    mesh,
                    Anim::Twinkle,
                    i as f32 * 0.17,
                    0.4,
                ));
            }
        }
        PlaceId::Cliffs => {
            for _ in count(10) {
                let at = spot(noise, ground, 7.0, 13.0);
                let h = noise.range(2.0, 5.0);
                statics.add(
                    &Mesh::frustum(
                        noise.range(0.8, 1.4),
                        noise.range(0.3, 0.7),
                        h,
                        hex("#9a9a92"),
                        hex("#c8c8c0"),
                        6,
                    )
                    .faceted(),
                    Place::at(at),
                );
            }
            for i in count(4) {
                let at = [
                    noise.range(-8.0, 8.0),
                    noise.range(4.0, 7.0),
                    noise.range(10.0, 18.0),
                ];
                let mesh = Mesh::default().with(&cloud(noise), Place::at(at));
                parts.push(Part::moving(
                    "cloud",
                    at,
                    mesh,
                    Anim::Float,
                    i as f32 * 0.3,
                    2.0,
                ));
            }
        }
        PlaceId::Lake => {
            let water = Mesh::default().with(
                &Mesh::disc(6.5, hex("#2a4f8a"), 32).paint(|p, c| {
                    mix(
                        c,
                        hex("#6a8fd0"),
                        ((p[0] * 2.0 + p[2]).sin() * 0.5 + 0.5) * 0.25,
                    )
                }),
                Place::at([0.0, LAKE_WATER, 9.5]),
            );
            parts.push(Part::moving(
                "water",
                [0.0, 0.0, 9.0],
                water,
                Anim::Ripple,
                0.0,
                1.0,
            ));
            for i in count(24) {
                let at = [
                    noise.range(-5.0, 5.0),
                    noise.range(0.4, 2.2),
                    noise.range(1.0, 12.0),
                ];
                let mesh = Mesh::default()
                    .with(&Mesh::sphere(0.05, glow(hex("#fff3a8")), 6), Place::at(at));
                parts.push(Part::moving(
                    "firefly",
                    at,
                    mesh,
                    Anim::Float,
                    i as f32 * 0.21,
                    1.5,
                ));
            }
            for _ in count(14) {
                let at = spot(noise, ground, 2.8, 6.0);
                statics.add(
                    &Mesh::cone(
                        0.03,
                        noise.range(0.5, 0.9),
                        hex("#3f7a5a"),
                        hex("#8fbf7a"),
                        4,
                    ),
                    Place::at(at),
                );
            }
            statics.add(
                &Mesh::cone(0.9, 1.3, hex("#c8b8e8"), hex("#e8dcff"), 4).faceted(),
                Place::at([-2.6, 0.0, 3.0]),
            );
        }
        PlaceId::Summit => {
            statics.add(
                &Mesh::frustum(0.05, 0.05, 1.6, hex("#6b4a3a"), hex("#6b4a3a"), 5),
                Place::at([1.6, 0.0, 2.6]),
            );
            statics.add(
                &Mesh::ellipsoid([0.35, 0.22, 0.02], hex("#ff8a72"), 8),
                Place::at([1.95, 1.4, 2.6]),
            );
            for i in count(8) {
                let at = [
                    noise.range(-12.0, 12.0),
                    noise.range(-1.5, 0.5),
                    noise.range(6.0, 20.0),
                ];
                let mesh = Mesh::default().with(&cloud(noise), Place::at(at).uniform(1.5));
                parts.push(Part::moving(
                    "cloud",
                    at,
                    mesh,
                    Anim::Float,
                    i as f32 * 0.25,
                    2.0,
                ));
            }
        }
    }
    (statics, parts)
}

pub fn place(id: PlaceId) -> Model {
    let look = look(id);
    let ground_noise = Noise(look.seed * 7919);
    let mut noise = Noise(look.seed * 104_729);
    let mut statics = ground(id, &look, &ground_noise);
    let height_here = |x: f32, z: f32| height(&ground_noise, look.hills, x, z);
    let (props, mut parts) = decorate(id, &look, &height_here, &mut noise);
    statics.add(&props, Place::at([0.0; 3]));
    statics.add(&cover(id, &look, &height_here), Place::at([0.0; 3]));
    parts.insert(0, Part::fixed("ground", statics));
    parts.insert(0, Part::fixed("sky", sky(&look)));
    let fog = mix(hex(look.sky_horizon), hex(look.sky_top), 0.25);
    let environment = Environment {
        sky_top: hex(look.sky_top),
        sky_horizon: hex(look.sky_horizon),
        fog,
        fog_start: 9.0,
        fog_end: if id == PlaceId::Cave { 22.0 } else { 34.0 },
        sun_direction: crate::mesh::normalize(look.sun_direction),
        sun: hex(look.sun),
        ambient: hex(look.ambient),
        camera: [0.0, 2.1, -5.2],
        target: [0.0, 0.65, 1.2],
        fov: 50.0,
    };
    Model {
        parts,
        environment: Some(environment),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_is_built_with_its_environment() {
        for id in [
            PlaceId::Camp,
            PlaceId::Meadow,
            PlaceId::River,
            PlaceId::Grove,
            PlaceId::Cave,
            PlaceId::Cliffs,
            PlaceId::Lake,
            PlaceId::Summit,
        ] {
            let m = place(id);
            assert!(m.environment.is_some());
            let v = m.vertex_count();
            assert!((5_000..200_000).contains(&v), "{id:?}: {v} vertices");
            // The clearing is flat, for the creatures to stand on.
            let n = Noise(look(id).seed * 7919);
            assert!(height(&n, look(id).hills, 0.0, 1.0).abs() < 0.2, "{id:?}");
        }
    }
}
