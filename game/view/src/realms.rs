//! The scenery of the ten great lands (`koru_core::lands`): the shape of each, the colours
//! of its ground, its light, what grows and stands on it, and what falls in its air. The
//! lands blend at their borders. Everything is made here, from simple shapes.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use koru_core::PlaceId;
use koru_core::lands::{Land, Site, weights};
use koru_core::world::{self, Biome, noise};
use serde::Serialize;

use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix};
use crate::model::{Model, Part};
use crate::open::WATER;
use crate::village::cuboid;
use crate::world::{Look, Noise};

/// Whose sky and light: a place of the valley, or a great land.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Scene {
    Place(PlaceId),
    Land(Land),
}

impl From<PlaceId> for Scene {
    fn from(p: PlaceId) -> Scene {
        Scene::Place(p)
    }
}

impl From<Land> for Scene {
    fn from(l: Land) -> Scene {
        Scene::Land(l)
    }
}

impl Scene {
    /// Its name in the keys of the models (`sky:Meadow:dome`, `sky:redash:dome`).
    pub fn key(self) -> String {
        match self {
            Scene::Place(p) => format!("{p:?}"),
            Scene::Land(l) => l.key().to_owned(),
        }
    }

    pub fn from_key(key: &str) -> Option<Scene> {
        Land::from_key(key)
            .map(Scene::Land)
            .or_else(|| crate::place_id(key).map(Scene::Place))
    }

    /// Under the ground: no evening, no rain, few clouds.
    pub fn underground(self) -> bool {
        matches!(self, Scene::Place(PlaceId::Cave) | Scene::Land(Land::Abyss))
    }

    pub(crate) fn look(self) -> Look {
        match self {
            Scene::Place(p) => crate::world::look(p),
            Scene::Land(l) => light(l),
        }
    }

    /// Where the fog begins and where it hides everything (metres).
    pub(crate) fn fog(self) -> (f32, f32) {
        match self {
            Scene::Place(PlaceId::Cave) => (32.0, 60.0),
            Scene::Land(Land::Mists) => (16.0, 84.0),
            Scene::Land(Land::Abyss) => (22.0, 82.0),
            Scene::Land(Land::DarkWood) => (24.0, 104.0),
            _ => (32.0, 130.0),
        }
    }
}

/// The light of a land.
fn light(land: Land) -> Look {
    let (sky_top, sky_horizon, sun, ambient, sun_direction): (_, _, _, _, V3) = match land {
        Land::Origins => (
            "#4a9ad8",
            "#cfeaff",
            "#fff4d6",
            "#7a9ab0",
            [-0.4, -0.8, 0.5],
        ),
        Land::Mists => ("#8fa9c4", "#e6eef3", "#f4f6ff", "#9fb0c0", [0.5, -0.7, 0.5]),
        Land::Nereids => (
            "#2f8fd0",
            "#c4f3f0",
            "#fff6dc",
            "#7fb0c0",
            [-0.5, -0.7, 0.4],
        ),
        Land::DarkWood => (
            "#1f4a4a",
            "#8fb08a",
            "#e6ffc8",
            "#567a6a",
            [-0.3, -0.9, 0.3],
        ),
        Land::RedAsh => ("#6a3a44", "#f0a070", "#ffd0a0", "#8f6a66", [0.6, -0.5, 0.5]),
        Land::WhiteRealm => ("#5f8fd0", "#f0f6ff", "#fff8f0", "#9ab0d0", [0.5, -0.5, 0.6]),
        Land::Obsidian => ("#4f4a8a", "#f6c08a", "#ffe2b0", "#8f7f8f", [0.7, -0.6, 0.3]),
        Land::Azure => (
            "#2f7fe0",
            "#d8f0ff",
            "#fffaf0",
            "#8fa8c8",
            [-0.5, -0.7, 0.5],
        ),
        Land::Abyss => ("#0b1024", "#26305c", "#9fc8ff", "#4a5688", [0.2, -0.9, 0.4]),
        Land::Awakening => (
            "#6a5fd0",
            "#ffd6e8",
            "#fff0d0",
            "#9a90c0",
            [-0.6, -0.6, 0.5],
        ),
    };
    Look {
        seed: 20 + land as u64,
        low: hex("#4fa860"),
        high: hex("#9ad06a"),
        hills: 1.0,
        sky_top,
        sky_horizon,
        sun,
        ambient,
        sun_direction,
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn n2(x: f32, z: f32, size: f32, seed: u64) -> f32 {
    noise(f64::from(x / size), f64::from(z / size), seed) as f32
}

/// A ridge where the noise crosses its middle: 1 on its crest, 0 away from it.
fn ridge(x: f32, z: f32, size: f32, seed: u64) -> f32 {
    1.0 - (2.0 * n2(x, z, size, seed) - 1.0).abs()
}

/// The middle of the volcano of the Red Ash (metres), its foot and its height.
const VOLCANO: ([f32; 2], f32, f32) = ([735.0, 175.0], 105.0, 46.0);

/// The shape of a land before its water: metres above the sea.
fn shape(land: Land, x: f32, z: f32, field: [f64; 3]) -> f32 {
    let e = field[0] as f32;
    let n1 = n2(x, z, 20.0, 4243);
    let n3 = n2(x, z, 6.0, 4244);
    let base = 1.3 + (n1 - 0.5) * 2.6 + (n3 - 0.5) * 0.8;
    match land {
        Land::Origins => {
            let peaks = smoothstep(0.55, 0.85, e);
            base + smoothstep(0.42, 0.62, e) * 5.0 * (0.6 + n1)
                + peaks * peaks * 9.0 * (0.7 + n3 * 0.6)
        }
        Land::Mists => {
            let crest = ridge(x, z, 95.0, 71).powi(3);
            base + 2.0
                + smoothstep(0.4, 0.6, e) * 9.0
                + crest * smoothstep(0.42, 0.62, e) * 24.0 * (0.8 + n3 * 0.4)
        }
        Land::Nereids => 0.9 + n1 * 2.4 + n3 * 0.5 + smoothstep(0.5, 0.75, e) * 4.0,
        Land::DarkWood => base + 0.6 + ridge(x, z, 34.0, 73).powi(4) * 2.6,
        Land::RedAsh => {
            let ([vx, vz], foot, top) = VOLCANO;
            let d = (x - vx).hypot(z - vz);
            // A cone, its crater hollow.
            let cone = (1.0 - d / foot).clamp(0.0, 1.0).powf(1.35) * top;
            let crater = 1.0 - smoothstep(6.0, 15.0, d);
            base + 0.4 + smoothstep(0.5, 0.66, e) * 4.5 + cone
                - crater * 9.0
                - world::lava(f64::from(x), f64::from(z)) as f32 * 0.35
        }
        Land::WhiteRealm => {
            let w = field[1] as f32;
            let ice = smoothstep(0.6, 0.65, w);
            let h = base
                + 1.0
                + n2(x, z, 60.0, 75) * 4.0
                + smoothstep(0.51, 0.545, e) * 5.5
                + smoothstep(0.6, 0.63, e) * 6.5;
            // The lakes are frozen flat.
            h + (0.8 - h) * ice
        }
        Land::Obsidian => {
            // Dunes: long, steep on one side; canyons: walls in steps.
            let d = (x * 0.05 + z * 0.022 + n2(x, z, 45.0, 77) * 2.4).rem_euclid(1.0);
            let dune = if d < 0.72 {
                smoothstep(0.0, 0.72, d)
            } else {
                1.0 - smoothstep(0.72, 1.0, d)
            };
            let rock = smoothstep(0.5, 0.56, e);
            let k = n2(x, z, 42.0, 79) * 5.0;
            let step = k.floor() + smoothstep(0.62, 0.86, k.fract());
            base * 0.6 + 0.9 + dune * 3.0 * (1.0 - rock) + rock * step * 3.1
        }
        Land::Azure => 1.15 + (n3 - 0.5) * 0.08,
        Land::Abyss => {
            let walls = smoothstep(0.62, 0.74, n2(x, z, 44.0, 81));
            base * 0.7 + 0.9 + walls * (13.0 + n3 * 6.0)
        }
        Land::Awakening => {
            // Rings around its heart, like water where a stone fell.
            let h = Land::Awakening.def().heart;
            let d = (x - h[0] as f32 / 10.0).hypot(z - h[1] as f32 / 10.0);
            base * 0.6 + 1.6 + (d / 11.0).sin() * 1.3 + smoothstep(0.52, 0.7, e) * 6.0
        }
    }
}

/// The height of the lands at `(x, z)` (metres), the water dug in, before the villages and
/// the sites flatten it.
pub(crate) fn height(x: f32, z: f32) -> f32 {
    let (dx, dz) = (f64::from(x), f64::from(z));
    let w = weights(dx, dz);
    let field = world::field(dx, dz);
    let h: f32 = w
        .iter()
        .zip(Land::ALL)
        .filter(|(w, _)| **w > 0.0)
        .map(|(w, land)| w * shape(land, x, z, field))
        .sum();
    let lake = world::lake_in(&w, dx, dz) as f32;
    // Lakes: wading at the shore, swimming in the middle.
    h + (-2.4 - h) * lake
}

/// The colours of the water of a land: deep, and at its edge.
pub(crate) fn water(land: Land) -> (Rgba, Rgba) {
    let (deep, edge) = match land {
        Land::Nereids => ("#1f8fc8", "#7ff0e4"),
        Land::DarkWood => ("#24605a", "#5fa890"),
        Land::Obsidian => ("#2f9aa8", "#8fe8d8"),
        Land::Azure => ("#2f7fd0", "#7fc8f0"),
        Land::Abyss => ("#182a58", "#4f7ac0"),
        Land::Awakening => ("#8a70d8", "#ffc8ec"),
        _ => ("#2f86c8", "#7fd0ec"),
    };
    (hex(deep), hex(edge))
}

/// How the ground of a sub-zone is coloured: low, high.
pub(crate) fn ground(b: Biome) -> (Rgba, Rgba) {
    let (low, high) = match b {
        Biome::Plains => ("#4fae58", "#a8d86a"),
        Biome::Forest => ("#2f7a4a", "#5fae5a"),
        Biome::Hills => ("#6a9a4a", "#b8b878"),
        Biome::Lakes => ("#3f9a5a", "#8fd07a"),
        Biome::Pines => ("#46705a", "#7f9f7a"),
        Biome::Moor => ("#7a6a8a", "#a89ab0"),
        Biome::Ridges => ("#7f8a8a", "#aab4b0"),
        Biome::Reef => ("#f0e2b8", "#fff4d8"),
        Biome::Isles => ("#5fb868", "#c8e08a"),
        Biome::Depths => ("#e4d4a8", "#f6e8c4"),
        Biome::Canopy => ("#234a38", "#3f6e48"),
        Biome::Spores => ("#33425c", "#4f6a78"),
        Biome::Glade => ("#4a8a4a", "#93c46a"),
        Biome::Ashes => ("#5a4a4c", "#857072"),
        Biome::Lava => ("#352a30", "#4a3a3e"),
        Biome::Vents => ("#7a4f44", "#a8705a"),
        Biome::Snow => ("#dfe8f2", "#ffffff"),
        Biome::Glacier => ("#8ec4e8", "#d4eefc"),
        Biome::FrozenLake => ("#6fb8e0", "#a8dcf2"),
        Biome::Dunes => ("#463850", "#8a6e7c"),
        Biome::Canyon => ("#a8603f", "#d08a58"),
        Biome::Oasis => ("#6a9a4a", "#b4c46a"),
        Biome::Quays => ("#a89f90", "#c4baa6"),
        Biome::Gardens => ("#5fb060", "#a4d878"),
        Biome::Works => ("#8f8580", "#aca094"),
        Biome::Galleries => ("#3a3f58", "#565c7a"),
        Biome::Crystals => ("#3f3a6a", "#6a5f98"),
        Biome::BlackLake => ("#28324a", "#3f506a"),
        Biome::Drift => ("#7fc8b0", "#c8f0c4"),
        Biome::Bloom => ("#d89ac4", "#ffd0dc"),
        Biome::Rift => ("#7a6ac0", "#b0a0e0"),
    };
    (hex(low), hex(high))
}

/// The blades of grass of a sub-zone: how many (0 to 1), their foot and their tip.
pub(crate) fn blades(b: Biome) -> Option<(f32, Rgba, Rgba)> {
    let (low, high) = ground(b);
    let green = |k: f32| {
        Some((
            k,
            mix(low, hex("#1d5a2a"), 0.45),
            mix(high, hex("#b8e86a"), 0.3),
        ))
    };
    let own = |k: f32, foot: &str, tip: &str| Some((k, hex(foot), hex(tip)));
    match b {
        Biome::Plains => green(0.75),
        Biome::Forest => green(0.45),
        Biome::Hills => green(0.5),
        Biome::Lakes => green(0.65),
        Biome::Pines => own(0.4, "#335a48", "#8fb08a"),
        Biome::Moor => own(0.7, "#5a4a72", "#c49ac8"),
        Biome::Ridges => own(0.12, "#5a6a62", "#a8b8a8"),
        Biome::Isles => green(0.5),
        Biome::Canopy => own(0.35, "#16382c", "#4f8a58"),
        Biome::Spores => own(0.35, "#1f3a4a", "#6fd0c8"),
        Biome::Glade => green(0.8),
        Biome::Ashes => own(0.05, "#4a3a3c", "#a88a80"),
        Biome::Oasis => green(0.6),
        Biome::Gardens => green(0.55),
        Biome::Galleries => own(0.06, "#2a3050", "#6a80b0"),
        Biome::BlackLake => own(0.2, "#1f3048", "#5fb0c8"),
        Biome::Drift => own(0.6, "#4fa890", "#d8ffc8"),
        Biome::Bloom => own(0.5, "#a86a9a", "#ffe0ec"),
        Biome::Rift => own(0.2, "#5a4aa0", "#d0c0ff"),
        Biome::Reef
        | Biome::Depths
        | Biome::Lava
        | Biome::Vents
        | Biome::Snow
        | Biome::Glacier
        | Biome::FrozenLake
        | Biome::Dunes
        | Biome::Canyon
        | Biome::Quays
        | Biome::Works
        | Biome::Crystals => None,
    }
}

/// The colour of the ground of the wild lands: those that meet there, blended.
pub(crate) fn soil(x: f32, z: f32, h: f32, slope: f32) -> Rgba {
    let w = weights(f64::from(x), f64::from(z));
    let mut c = [0.0f32; 4];
    for (w, land) in w.into_iter().zip(Land::ALL).filter(|(w, _)| *w > 0.0) {
        let own = soil_of(land, x, z, h, slope);
        for k in 0..4 {
            c[k] += own[k] * w;
        }
    }
    // Lit through and through: never the alpha of a tip of grass.
    if c[3] > 0.97 {
        c[3] = 1.0;
    }
    c
}

fn soil_of(land: Land, x: f32, z: f32, h: f32, slope: f32) -> Rgba {
    let b = world::biome_of(land, f64::from(x), f64::from(z));
    let patches = Noise(8);
    let p = patches.at(x * 0.15, z * 0.15) * 0.65 + patches.at(x * 0.55, z * 0.55) * 0.35;
    let (low, high) = ground(b);
    let mut c = mix(low, high, p * 0.7);
    if matches!(land, Land::Origins) || matches!(b, Biome::Isles | Biome::Glade | Biome::Gardens) {
        c = mix(c, mix(c, hex("#e8ff9a"), 0.3), smoothstep(0.65, 0.82, p));
    }
    // The shore, then the bottom of the water.
    let (shore, bottom) = match land {
        Land::Nereids => ("#fff0c8", "#4fb0b0"),
        Land::Obsidian => ("#c8a878", "#6a7a70"),
        Land::Azure => ("#c8c0b0", "#4a7a88"),
        Land::Abyss => ("#3a4260", "#1c2438"),
        Land::DarkWood => ("#5a5a44", "#2f4a44"),
        Land::Awakening => ("#ffe8d0", "#8a7ac8"),
        _ => ("#d0bc8c", "#4a726e"),
    };
    c = mix(
        c,
        mix(hex(shore), c, p * 0.25),
        1.0 - smoothstep(WATER + 0.2, WATER + 0.7, h),
    );
    c = mix(
        c,
        hex(bottom),
        1.0 - smoothstep(WATER - 0.9, WATER - 0.2, h),
    );
    // The rock of the slopes, in the colour of the land.
    let rock = match land {
        Land::Origins | Land::Nereids => ("#8a8a8e", "#b4b0aa"),
        Land::Mists => ("#6a747e", "#a0a8ac"),
        Land::DarkWood => ("#3a4440", "#5a6458"),
        Land::RedAsh => ("#3f3036", "#6a4a48"),
        Land::WhiteRealm => ("#7fb4d8", "#d0ecfa"),
        Land::Obsidian => ("#8a4a38", "#d89860"),
        Land::Azure => ("#9a9286", "#c8c0b0"),
        Land::Abyss => ("#2c3048", "#4c5274"),
        Land::Awakening => ("#7a68b8", "#c0b0e8"),
    };
    let steep = match land {
        // The dunes stay sand; the canyon shows its layers.
        Land::Obsidian if b == Biome::Dunes => smoothstep(0.55, 0.8, slope),
        Land::Obsidian => smoothstep(0.1, 0.3, slope),
        _ => smoothstep(0.3, 0.55, slope),
    };
    let layers = if land == Land::Obsidian {
        ((h * 1.9 + p).sin() * 0.5 + 0.5).round()
    } else {
        p
    };
    c = mix(c, mix(hex(rock.0), hex(rock.1), layers), steep);
    match land {
        // The crests of the dunes catch the sun.
        Land::Obsidian if b == Biome::Dunes => {
            c = mix(c, hex("#d8a890"), smoothstep(2.6, 4.6, h) * 0.55);
        }
        // Snow on the highest crests.
        Land::Mists => {
            c = mix(c, hex("#f6f9ff"), smoothstep(23.0, 29.0, h + p * 4.0) * 0.9);
        }
        Land::RedAsh => {
            // The flows: a black crust, red in its cracks; the crater, all lit.
            let flow = world::lava(f64::from(x), f64::from(z)) as f32;
            let ([vx, vz], ..) = VOLCANO;
            let crater = 1.0 - smoothstep(9.0, 13.0, (x - vx).hypot(z - vz));
            let hot = (flow * smoothstep(0.35, 0.75, n2(x, z, 2.6, 83))).max(crater);
            if hot > 0.02 {
                let ember = mix(hex("#e8401f"), hex("#ffc04a"), hot * p * 1.3);
                c = mix(c, ember, hot);
                c[3] = 1.0 - hot * 0.9;
            }
        }
        Land::WhiteRealm if b == Biome::FrozenLake => {
            // Long pale cracks in the ice.
            let crack = smoothstep(0.93, 0.99, ridge(x, z, 9.0, 85));
            c = mix(c, hex("#ffffff"), crack);
        }
        Land::Azure if b != Biome::Gardens => {
            // Paving, darker at the edge of the canals.
            let tile = (x.floor() as i64 + z.floor() as i64).rem_euclid(2) as f32;
            c = mix(c, hex("#6f6a68"), tile * 0.2);
            let [a, d] = world::canals(f64::from(x), f64::from(z));
            let edge = 1.0 - smoothstep(4.2, 5.6, a.min(d) as f32);
            c = mix(c, hex("#8f96a4"), edge * 0.7);
        }
        Land::Abyss => {
            // Veins of light in the rock.
            let vein = smoothstep(0.965, 0.995, ridge(x, z, 17.0, 87));
            if vein > 0.02 {
                c = mix(c, hex("#5fe0e8"), vein * 0.8);
                c[3] = 1.0 - vein * 0.8;
            }
        }
        Land::Awakening => {
            // The threads of the Weave run in the ground.
            let thread = smoothstep(0.96, 0.995, ridge(x, z, 23.0, 89));
            if thread > 0.02 {
                c = mix(c, hex("#fff0a8"), thread);
                c[3] = 1.0 - thread * 0.85;
            }
        }
        _ => {}
    }
    c
}

// ----- What grows and stands there --------------------------------------------------------

/// The plants and stones of the lands, made once in a few variants, then copied.
#[derive(Clone, Copy)]
pub(crate) enum Kit {
    Palm,
    Coral,
    Shell,
    Giant,
    Glowcap,
    Thorns,
    Charred,
    Basalt,
    Vent,
    IceSpike,
    Drifted,
    Cactus,
    Shard,
    Pillar,
    Crystal,
    Stalagmite,
    Heather,
    Cairn,
    Lamp,
    Planter,
    Dream,
    Islet,
    Threads,
}

fn palm(n: &mut Noise) -> Mesh {
    let height = n.range(3.0, 4.6);
    let lean = n.range(0.3, 0.9);
    let trunk: Vec<V3> = (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0;
            [lean * t * t, height * t, 0.0]
        })
        .collect();
    let mut m = Mesh::tube(
        &trunk,
        |t| 0.16 - 0.07 * t,
        |t| mix(hex("#8a6a48"), hex("#b8935f"), t),
        6,
    );
    for k in 0..7 {
        let a = k as f32 / 7.0 * TAU + n.range(-0.2, 0.2);
        let long = n.range(1.3, 1.8);
        let frond: Vec<V3> = (0..=4)
            .map(|i| {
                let t = i as f32 / 4.0;
                [
                    lean + a.cos() * long * t,
                    height + 0.35 * (t * 3.0).sin() - t * t * 0.9,
                    a.sin() * long * t,
                ]
            })
            .collect();
        let green = mix(hex("#3f9a50"), hex("#8fd068"), n.rand());
        m.add(
            &Mesh::tube(&frond, |t| 0.17 * (1.0 - t).max(0.08), move |_| green, 4),
            Place::at([0.0; 3]),
        );
    }
    m
}

fn coral(n: &mut Noise) -> Mesh {
    let c = hex(["#ff7a8a", "#ffb05a", "#c48af0", "#ff9ac8"][(n.rand() * 4.0) as usize % 4]);
    let mut m = Mesh::default();
    for _ in 0..5 {
        let (a, r, h) = (n.range(0.0, TAU), n.range(0.1, 0.4), n.range(0.5, 1.2));
        let path = [
            [0.0, 0.0, 0.0],
            [a.cos() * r * 0.6, h * 0.5, a.sin() * r * 0.6],
            [a.cos() * r, h, a.sin() * r],
        ];
        m.add(
            &Mesh::tube(
                &path,
                |t| 0.09 - 0.03 * t,
                move |t| mix(c, hex("#fff0e8"), t * 0.5),
                5,
            ),
            Place::at([0.0; 3]),
        );
        m.add(
            &Mesh::sphere(0.09, mix(c, hex("#fff0e8"), 0.5), 6),
            Place::at(path[2]),
        );
    }
    m
}

/// A tree wide as a house, its crown far above.
fn giant(n: &mut Noise) -> Mesh {
    let height = n.range(7.0, 10.0);
    let (bark, light) = (hex("#4a3a34"), hex("#6f5a48"));
    let mut m = Mesh::frustum(0.95, 0.5, height, bark, light, 9);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU + n.range(-0.25, 0.25);
        let root = [
            [a.cos() * 0.6, 1.3, a.sin() * 0.6],
            [a.cos() * 1.2, 0.45, a.sin() * 1.2],
            [a.cos() * 2.1, -0.15, a.sin() * 2.1],
        ];
        m.add(
            &Mesh::tube(&root, |t| 0.34 - 0.2 * t, move |_| bark, 5),
            Place::at([0.0; 3]),
        );
    }
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let r = if k == 0 { 0.0 } else { n.range(1.4, 2.1) };
        let leaf = mix(hex("#1f5a40"), hex("#4f9a58"), n.rand());
        m.add(
            &crate::nature::leafy(
                Mesh::sphere(n.range(1.6, 2.2), leaf, 8),
                n.range(0.0, 50.0),
                0.4,
            ),
            Place::at([a.cos() * r, height + n.range(-0.5, 0.9), a.sin() * r])
                .scale([1.0, 0.72, 1.0]),
        );
    }
    m
}

fn glowcap(n: &mut Noise) -> Mesh {
    let size = n.range(0.7, 2.6);
    let c = hex(["#6ff0d8", "#8ab4ff", "#d08aff", "#b8ff8a"][(n.rand() * 4.0) as usize % 4]);
    let mut m = Mesh::frustum(
        0.12 * size,
        0.08 * size,
        size * 0.8,
        hex("#d8e0e8"),
        hex("#f4f8ff"),
        7,
    );
    m.add(
        &Mesh::ellipsoid(
            [0.42 * size, 0.2 * size, 0.42 * size],
            mix(c, hex("#28405a"), 0.35),
            10,
        ),
        Place::at([0.0, size * 0.82, 0.0]),
    );
    for k in 0..5 {
        let a = k as f32 * 1.26;
        m.add(
            &Mesh::sphere(0.055 * size, glow(c), 5),
            Place::at([a.cos() * 0.25 * size, size * 0.95, a.sin() * 0.25 * size]),
        );
    }
    m.add(
        &Mesh::disc(0.36 * size, glow(mix(c, hex("#ffffff"), 0.3)), 10),
        Place::at([0.0, size * 0.77, 0.0]).rot([180.0, 0.0, 0.0]),
    );
    m
}

/// The nameless plant that chokes the forest.
fn thorns(n: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    for _ in 0..3 {
        let a = n.range(0.0, TAU);
        let (long, high) = (n.range(0.9, 1.7), n.range(0.6, 1.3));
        let path: Vec<V3> = (0..=6)
            .map(|k| {
                let t = k as f32 / 6.0;
                [
                    a.cos() * long * (t - 0.5),
                    (t * std::f32::consts::PI).sin() * high,
                    a.sin() * long * (t - 0.5),
                ]
            })
            .collect();
        m.add(
            &Mesh::tube(&path, |_| 0.07, |_| hex("#5a3a6a"), 5),
            Place::at([0.0; 3]),
        );
        for p in &path[1..6] {
            m.add(
                &Mesh::cone(0.045, 0.2, hex("#8a5a9a"), hex("#e0a0e8"), 4),
                Place::at(*p).rot([n.range(-60.0, 60.0), 0.0, n.range(-60.0, 60.0)]),
            );
        }
    }
    m
}

fn charred(n: &mut Noise) -> Mesh {
    let height = n.range(1.8, 3.2);
    let (dark, grey) = (hex("#2c2428"), hex("#5a4c4e"));
    let mut m = Mesh::frustum(0.17, 0.06, height, dark, grey, 6);
    for k in 0..4 {
        m.add(
            &Mesh::frustum(0.05, 0.015, n.range(0.6, 1.1), dark, grey, 4),
            Place::at([0.0, height * (0.45 + 0.13 * k as f32), 0.0]).rot([
                0.0,
                n.range(0.0, 360.0),
                n.range(38.0, 62.0),
            ]),
        );
    }
    m
}

/// Six-sided columns, side by side.
fn basalt(n: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    for (x, z) in [
        (0.0, 0.0),
        (0.62, 0.1),
        (0.3, 0.55),
        (-0.34, 0.5),
        (-0.6, -0.05),
        (0.2, -0.55),
    ] {
        let h = n.range(0.5, 2.4);
        let c = mix(hex("#3a3238"), hex("#6a5a5c"), n.rand());
        m.add(
            &Mesh::frustum(0.35, 0.34, h, c, mix(c, hex("#a89090"), 0.35), 6).faceted(),
            Place::at([x, -0.1, z]),
        );
        m.add(
            &Mesh::disc(0.34, mix(c, hex("#a89090"), 0.5), 6),
            Place::at([x, h - 0.1, z]),
        );
    }
    m
}

/// A mound the steam comes out of.
fn vent(n: &mut Noise) -> Mesh {
    let mut m = Mesh::frustum(0.7, 0.25, 0.5, hex("#8a5a48"), hex("#d89a6a"), 9);
    m.add(
        &Mesh::disc(0.24, glow(hex("#ffb05a")), 9),
        Place::at([0.0, 0.49, 0.0]),
    );
    for k in 0..3 {
        let r = 0.13 + k as f32 * 0.03;
        m.add(
            &Mesh::sphere(r, glow(hex("#e8c8b8")), 6),
            Place::at([
                n.range(-0.12, 0.12),
                0.7 + k as f32 * 0.34,
                n.range(-0.12, 0.12),
            ]),
        );
    }
    m
}

fn spikes(n: &mut Noise, low: &str, tip: &str, lit: bool, sides: u32) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..5 {
        let h = n.range(0.6, 1.3) * if k == 0 { 1.9 } else { 1.0 };
        let (a, b) = (hex(low), hex(tip));
        let (a, b) = if lit { (glow(a), glow(b)) } else { (a, b) };
        let turn = k as f32 * 1.3 + n.range(-0.3, 0.3);
        let away = if k == 0 { 0.0 } else { 0.3 };
        m.add(
            &Mesh::cone(h * 0.17, h, a, b, sides).faceted(),
            Place::at([turn.cos() * away, -0.08, turn.sin() * away]).rot([
                turn.sin() * 22.0 * away * 3.0,
                0.0,
                -turn.cos() * 22.0 * away * 3.0,
            ]),
        );
    }
    m
}

fn cactus(n: &mut Noise) -> Mesh {
    let green = mix(hex("#3f7a58"), hex("#6aa86a"), n.rand());
    let h = n.range(1.2, 2.4);
    let mut m = Mesh::ellipsoid([0.24, h * 0.55, 0.24], green, 8);
    for p in &mut m.positions {
        p[1] += h * 0.5;
    }
    for side in [-1.0f32, 1.0] {
        let y = h * n.range(0.4, 0.62);
        let path = [
            [0.0, y, 0.0],
            [side * 0.45, y + 0.02, 0.0],
            [side * 0.5, y + 0.55, 0.0],
        ];
        m.add(
            &Mesh::tube(&path, |_| 0.13, move |_| green, 6),
            Place::at([0.0; 3]),
        );
        m.add(&Mesh::sphere(0.13, green, 6), Place::at(path[2]));
    }
    m.add(
        &Mesh::sphere(0.12, hex("#ff7ab0"), 6),
        Place::at([0.0, h * 1.07, 0.0]),
    );
    m
}

/// A pillar of rock in layers, a wider stone on its head.
fn pillar(n: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    let mut y = -0.2;
    for k in 0..5 {
        let (r, h) = (n.range(0.45, 0.85), n.range(0.5, 0.9));
        let c = hex(["#a8583a", "#d8965a", "#8a4636", "#e0b078", "#b86a44"][k]);
        m.add(
            &Mesh::frustum(r, r * 0.92, h, c, c, 8).faceted(),
            Place::at([0.0, y, 0.0]),
        );
        y += h;
    }
    m.add(
        &Mesh::ellipsoid([1.0, 0.36, 0.9], hex("#c87a4c"), 8).faceted(),
        Place::at([0.0, y + 0.15, 0.0]),
    );
    m
}

fn heather(n: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    for _ in 0..4 {
        let c = mix(hex("#9a5ab0"), hex("#e0a0d8"), n.rand());
        m.add(
            &crate::nature::leafy(
                Mesh::sphere(n.range(0.2, 0.36), c, 6),
                n.range(0.0, 50.0),
                0.08,
            ),
            Place::at([n.range(-0.35, 0.35), 0.14, n.range(-0.35, 0.35)]).scale([1.0, 0.8, 1.0]),
        );
    }
    m
}

/// Stones piled by travellers, to find their way in the mist.
fn cairn(n: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    let mut y = 0.1;
    for k in 0..5 {
        let r = 0.5 - k as f32 * 0.085;
        m.add(
            &Mesh::ellipsoid(
                [r, r * 0.42, r * 0.9],
                mix(hex("#7a8488"), hex("#b8c0c0"), n.rand()),
                7,
            )
            .faceted(),
            Place::at([n.range(-0.05, 0.05), y, n.range(-0.05, 0.05)]).rot([
                0.0,
                n.range(0.0, 360.0),
                0.0,
            ]),
        );
        y += r * 0.72;
    }
    m
}

fn lamp() -> Mesh {
    let iron = hex("#2f4a72");
    let mut m = Mesh::frustum(0.09, 0.05, 2.5, iron, iron, 6);
    m.add(
        &Mesh::frustum(0.2, 0.14, 0.18, iron, iron, 8),
        Place::at([0.0; 3]),
    );
    m.add(
        &Mesh::sphere(0.19, glow(hex("#fff0b8")), 8),
        Place::at([0.0, 2.65, 0.0]),
    );
    m.add(
        &Mesh::cone(0.24, 0.18, iron, hex("#e8c86a"), 8),
        Place::at([0.0, 2.78, 0.0]),
    );
    m
}

fn planter(n: &mut Noise) -> Mesh {
    let mut m = Mesh::frustum(0.42, 0.5, 0.45, hex("#f4efe4"), hex("#ffffff"), 8);
    let c = hex(["#ff8aa8", "#ffd45c", "#c4a0ff", "#ffffff"][(n.rand() * 4.0) as usize % 4]);
    m.add(
        &crate::nature::leafy(
            Mesh::sphere(0.46, hex("#4fa858"), 7),
            n.range(0.0, 50.0),
            0.1,
        ),
        Place::at([0.0, 0.62, 0.0]),
    );
    for k in 0..6 {
        let a = k as f32 * 1.05;
        m.add(
            &Mesh::sphere(0.09, c, 5),
            Place::at([
                a.cos() * 0.33,
                0.86 + 0.08 * (a * 2.0).sin(),
                a.sin() * 0.33,
            ]),
        );
    }
    m
}

/// A tree of the Awakening: a pale trunk that unrolls like a fern, its leaves of light.
fn dream(n: &mut Noise) -> Mesh {
    let h = n.range(2.4, 3.8);
    let c = hex(["#ffa8d0", "#a8e0ff", "#ffe08a", "#c0a8ff"][(n.rand() * 4.0) as usize % 4]);
    let mut path = vec![[0.0, 0.0, 0.0], [0.0, h * 0.5, 0.0]];
    path.extend(
        koru_path(0.9, 1.3, 14)
            .into_iter()
            .map(|p| [p[0], p[1] + h * 0.8, p[2]]),
    );
    let mut m = Mesh::tube(
        &path,
        |t| 0.15 - 0.09 * t,
        |t| mix(hex("#e8dcf4"), hex("#ffffff"), t),
        6,
    );
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU;
        m.add(
            &Mesh::sphere(n.range(0.16, 0.34), if k % 3 == 0 { glow(c) } else { c }, 7),
            Place::at([
                a.cos() * 0.95,
                h * 0.95 + a.sin() * 0.95,
                n.range(-0.35, 0.35),
            ]),
        );
    }
    m
}

/// A piece of meadow that floats, its earth hanging under it.
fn islet(n: &mut Noise) -> Mesh {
    let y = n.range(3.5, 7.5);
    let r = n.range(1.0, 2.0);
    let mut m = Mesh::default();
    m.add(
        &Mesh::cone(r, r * 1.5, hex("#8a7ab0"), hex("#5f5290"), 8).faceted(),
        Place::at([0.0, y, 0.0]).rot([180.0, 0.0, 0.0]),
    );
    m.add(
        &Mesh::ellipsoid([r * 1.04, 0.28, r * 1.04], hex("#8fe0b0"), 10),
        Place::at([0.0, y, 0.0]),
    );
    m.add(
        &crate::nature::leafy(
            Mesh::sphere(r * 0.4, hex("#ffb0d8"), 7),
            n.range(0.0, 50.0),
            0.1,
        ),
        Place::at([r * 0.25, y + 0.55, 0.0]),
    );
    m
}

/// Threads of the Weave, from the ground to the sky.
fn threads(n: &mut Noise) -> Mesh {
    let mut m = Mesh::default();
    for _ in 0..2 {
        let (a, r) = (n.range(0.0, TAU), n.range(0.3, 0.8));
        let path: Vec<V3> = (0..=8)
            .map(|k| {
                let t = k as f32 / 8.0;
                let s = a + t * 3.4;
                [s.cos() * r, t * 6.5, s.sin() * r]
            })
            .collect();
        m.add(
            &Mesh::tube(&path, |t| 0.035 * (1.1 - t), |_| glow(hex("#fff0b0")), 3),
            Place::at([0.0; 3]),
        );
    }
    m
}

fn shell(n: &mut Noise) -> Mesh {
    let c = hex(["#ffd8d0", "#fff0d8", "#e8d8ff"][(n.rand() * 3.0) as usize % 3]);
    let mut m = Mesh::default();
    for k in 0..6 {
        let a = (k as f32 - 2.5) * 0.32;
        m.add(
            &Mesh::ellipsoid(
                [0.05, 0.03, 0.17],
                if k % 2 == 0 {
                    c
                } else {
                    mix(c, hex("#ffffff"), 0.5)
                },
                6,
            ),
            Place::at([a.sin() * 0.14, 0.05, a.cos() * 0.14]).rot([0.0, a.to_degrees(), 0.0]),
        );
    }
    m
}

fn made(k: Kit, n: &mut Noise) -> Mesh {
    match k {
        Kit::Palm => palm(n),
        Kit::Coral => coral(n),
        Kit::Shell => shell(n),
        Kit::Giant => giant(n),
        Kit::Glowcap => glowcap(n),
        Kit::Thorns => thorns(n),
        Kit::Charred => charred(n),
        Kit::Basalt => basalt(n),
        Kit::Vent => vent(n),
        Kit::IceSpike => spikes(n, "#7fc4ec", "#f4fcff", false, 5),
        Kit::Drifted => {
            let r = n.range(0.6, 1.3);
            Mesh::ellipsoid([r, r * 0.35, r * 0.8], hex("#ffffff"), 9)
        }
        Kit::Cactus => cactus(n),
        Kit::Shard => spikes(n, "#241c34", "#9a86d0", false, 4),
        Kit::Pillar => pillar(n),
        Kit::Crystal => {
            let (a, b) = [
                ("#5f8aff", "#d8f0ff"),
                ("#a45fff", "#f4d8ff"),
                ("#3fe0c0", "#e0fff4"),
            ][(n.rand() * 3.0) as usize % 3];
            spikes(n, a, b, true, 5)
        }
        Kit::Stalagmite => {
            let h = n.range(1.6, 5.5);
            Mesh::cone(h * 0.2, h, hex("#3a4060"), hex("#8a94b8"), 7).faceted()
        }
        Kit::Heather => heather(n),
        Kit::Cairn => cairn(n),
        Kit::Lamp => lamp(),
        Kit::Planter => planter(n),
        Kit::Dream => dream(n),
        Kit::Islet => islet(n),
        Kit::Threads => threads(n),
    }
}

/// How many kinds of [`Kit`] there are, the last one included.
const KITS: usize = Kit::Threads as usize + 1;

pub(crate) fn kit(k: Kit, roll: f32) -> &'static Mesh {
    static MADE: OnceLock<[[OnceLock<Mesh>; 4]; KITS]> = OnceLock::new();
    let all =
        MADE.get_or_init(|| std::array::from_fn(|_| std::array::from_fn(|_| OnceLock::new())));
    let i = ((roll * 4.0) as usize).min(3);
    all[k as usize][i].get_or_init(|| made(k, &mut Noise(7717 + k as u64 * 37 + i as u64)))
}

/// What stands on one cell (a square metre) of a sub-zone of the nine far lands, by a roll
/// of its luck: a kit, and its size.
pub(crate) fn growth(b: Biome, n: &mut Noise) -> Option<(Kit, f32)> {
    let roll = n.rand();
    let size = n.range(0.8, 1.2);
    // Each line: how many cells in a thousand, what, how big.
    let table: &[(f32, Kit, f32)] = match b {
        Biome::Moor => &[(70.0, Kit::Heather, 1.0), (5.0, Kit::Cairn, 1.0)],
        Biome::Ridges => &[(4.0, Kit::Cairn, 1.2)],
        Biome::Pines => &[(12.0, Kit::Heather, 0.8), (2.0, Kit::Cairn, 0.9)],
        Biome::Isles => &[(16.0, Kit::Palm, 1.0), (8.0, Kit::Shell, 1.4)],
        Biome::Reef => &[(60.0, Kit::Coral, 1.0), (12.0, Kit::Shell, 1.6)],
        Biome::Depths => &[(14.0, Kit::Coral, 1.3)],
        Biome::Canopy => &[
            (9.0, Kit::Giant, 1.0),
            (9.0, Kit::Thorns, 1.0),
            (8.0, Kit::Glowcap, 0.5),
        ],
        Biome::Spores => &[
            (42.0, Kit::Glowcap, 0.9),
            (4.0, Kit::Giant, 0.8),
            (6.0, Kit::Thorns, 0.9),
        ],
        Biome::Glade => &[(5.0, Kit::Glowcap, 0.45)],
        Biome::Ashes => &[(13.0, Kit::Charred, 1.0), (5.0, Kit::Basalt, 0.7)],
        Biome::Lava => &[(9.0, Kit::Basalt, 1.0), (4.0, Kit::Charred, 0.8)],
        Biome::Vents => &[(12.0, Kit::Vent, 1.0), (12.0, Kit::Basalt, 0.9)],
        Biome::Snow => &[(14.0, Kit::Drifted, 1.2), (3.0, Kit::IceSpike, 1.0)],
        Biome::Glacier => &[(24.0, Kit::IceSpike, 1.9), (8.0, Kit::Drifted, 1.0)],
        Biome::FrozenLake => &[(6.0, Kit::IceSpike, 0.8), (6.0, Kit::Drifted, 0.8)],
        Biome::Dunes => &[(5.0, Kit::Shard, 1.0), (4.0, Kit::Cactus, 0.8)],
        Biome::Canyon => &[
            (9.0, Kit::Pillar, 1.0),
            (8.0, Kit::Cactus, 1.0),
            (4.0, Kit::Shard, 1.2),
        ],
        Biome::Oasis => &[(26.0, Kit::Palm, 0.95), (6.0, Kit::Cactus, 0.7)],
        Biome::Galleries => &[(16.0, Kit::Stalagmite, 1.0), (5.0, Kit::Crystal, 0.7)],
        Biome::Crystals => &[(34.0, Kit::Crystal, 1.2), (8.0, Kit::Stalagmite, 0.9)],
        Biome::BlackLake => &[(12.0, Kit::Glowcap, 0.6), (7.0, Kit::Stalagmite, 0.7)],
        Biome::Drift => &[(3.0, Kit::Islet, 1.0), (8.0, Kit::Dream, 0.9)],
        Biome::Bloom => &[(24.0, Kit::Dream, 1.0), (1.5, Kit::Islet, 0.9)],
        Biome::Rift => &[
            (7.0, Kit::Threads, 1.0),
            (12.0, Kit::Crystal, 0.9),
            (2.5, Kit::Islet, 1.1),
        ],
        // (The streets of the city are set by its blocks; the first land is drawn apart.)
        _ => &[],
    };
    let mut at = roll * 1000.0;
    for (many, kit, big) in table {
        if at < *many {
            return Some((*kit, size * big));
        }
        at -= many;
    }
    None
}

// ----- The city ---------------------------------------------------------------------------

/// A tall house of the city: white walls, rows of windows, a roof of blue tiles or a dome.
fn town_house(style: usize) -> Mesh {
    let (w, d, floors) = [(5.0, 5.0, 3), (4.4, 5.4, 4), (6.0, 5.0, 2), (4.6, 4.6, 5)][style % 4];
    let wall = hex(["#fbf6ec", "#f0e4d4", "#e4eef6", "#fdf0dc"][(style / 4) % 4]);
    let roof = hex(["#2f78c8", "#3f94d8", "#2a5fa8", "#4fb0d0"][(style / 2) % 4]);
    let h = floors as f32 * 2.3 + 0.4;
    let mut m = cuboid(w, h, d, wall);
    m.add(
        &cuboid(w + 0.24, 0.35, d + 0.24, hex("#b8b0a4")),
        Place::at([0.0; 3]),
    );
    let glass = hex("#7fc4e8");
    for f in 0..floors {
        let y = 0.95 + f as f32 * 2.3;
        for i in -1..=1 {
            let x = i as f32 * w * 0.3;
            for side in [-1.0f32, 1.0] {
                // The door, in the middle of the front.
                if f == 0 && i == 0 && side < 0.0 {
                    m.add(
                        &cuboid(0.95, 1.95, 0.1, hex("#8a5a3a")),
                        Place::at([0.0, 0.3, -d / 2.0 - 0.03]),
                    );
                    continue;
                }
                m.add(
                    &cuboid(0.72, 1.05, 0.08, glass),
                    Place::at([x, y, side * (d / 2.0 + 0.02)]),
                );
                m.add(
                    &cuboid(0.9, 0.12, 0.2, hex("#e8c86a")),
                    Place::at([x, y - 0.14, side * (d / 2.0 + 0.06)]),
                );
            }
        }
    }
    if style.is_multiple_of(3) {
        // A dome, a golden ball on it.
        m.add(
            &cuboid(w + 0.4, 0.3, d + 0.4, hex("#ffffff")),
            Place::at([0.0, h, 0.0]),
        );
        m.add(
            &Mesh::ellipsoid([w * 0.42, w * 0.46, d * 0.42], roof, 12),
            Place::at([0.0, h + 0.25, 0.0]),
        );
        m.add(
            &Mesh::sphere(0.24, hex("#ffd45c"), 7),
            Place::at([0.0, h + 0.3 + w * 0.46, 0.0]),
        );
    } else {
        m.add(
            &Mesh::frustum(w * 0.78, 0.35, 2.0, roof, mix(roof, hex("#ffffff"), 0.2), 4).faceted(),
            Place::at([0.0, h, 0.0]).rot([0.0, 45.0, 0.0]),
        );
    }
    m
}

/// A workshop: brick, a saw-toothed roof, a tall chimney.
fn workshop(style: usize) -> Mesh {
    let brick = hex(["#b8684e", "#a87058", "#c07a58"][style % 3]);
    let mut m = cuboid(8.0, 3.6, 6.0, brick);
    for k in 0..3 {
        let x = -2.7 + k as f32 * 2.7;
        m.add(
            &Mesh::frustum(1.9, 0.2, 1.3, hex("#5a6a80"), hex("#8aa0b8"), 4).faceted(),
            Place::at([x, 3.6, 0.0]).rot([0.0, 45.0, 0.0]),
        );
        for side in [-1.0f32, 1.0] {
            m.add(
                &cuboid(1.5, 1.3, 0.1, glow(hex("#ffd08a"))),
                Place::at([x, 1.3, side * 3.04]),
            );
            m.add(
                &cuboid(1.8, 0.16, 0.22, hex("#5a6a80")),
                Place::at([x, 1.14, side * 3.06]),
            );
        }
    }
    m.add(
        &Mesh::frustum(0.62, 0.42, 7.5, hex("#8a4f40"), hex("#a86a54"), 9),
        Place::at([3.1, 0.0, 1.9]),
    );
    m.add(
        &Mesh::frustum(0.5, 0.5, 0.4, hex("#e8c86a"), hex("#e8c86a"), 9),
        Place::at([3.1, 7.3, 1.9]),
    );
    m
}

/// A terrace of the hanging gardens: arches, flowers falling over them, a tree on top.
fn terrace() -> Mesh {
    let stone = hex("#f2ece0");
    let mut m = Mesh::default();
    for k in 0..3 {
        let (w, y) = (9.0 - k as f32 * 2.8, k as f32 * 2.2);
        m.add(&cuboid(w, 2.2, w, stone), Place::at([0.0, y, 0.0]));
        // Arches on its four sides, dark and cool inside.
        let arches = (w / 1.7) as i32;
        for i in 0..arches {
            let along = (i as f32 - (arches - 1) as f32 / 2.0) * 1.6;
            for turn in 0..4 {
                let a = turn as f32 * 90.0;
                let at = crate::mesh::rotate([along, y + 0.85, w / 2.0 + 0.01], [0.0, a, 0.0]);
                m.add(
                    &Mesh::ellipsoid([0.52, 0.86, 0.05], hex("#5a86a0"), 10),
                    Place::at(at).rot([0.0, a, 0.0]),
                );
            }
        }
        m.add(
            &cuboid(w + 0.3, 0.22, w + 0.3, hex("#6ab860")),
            Place::at([0.0, y + 2.2, 0.0]),
        );
        for (i, c) in ["#ff8aa8", "#ffd45c", "#c4a0ff", "#ffffff"]
            .into_iter()
            .enumerate()
        {
            for j in 0..4 {
                let a = (i as f32 + j as f32 * 0.25) / 4.0 * TAU;
                let edge = w * 0.52 / a.cos().abs().max(a.sin().abs());
                m.add(
                    &Mesh::sphere(0.3, if j % 2 == 0 { hex(c) } else { hex("#5fae58") }, 5),
                    Place::at([a.cos() * edge, y + 2.0, a.sin() * edge]),
                );
            }
        }
    }
    m.add(
        &crate::nature::blossom(2.6, &mut Noise(5), false),
        Place::at([0.0, 6.7, 0.0]),
    );
    m
}

/// A bridge over a canal: a deck, its arch and its rails.
fn bridge() -> Mesh {
    let stone = hex("#e8e0d0");
    let mut m = Mesh::default();
    for side in [-1.0f32, 1.0] {
        m.add(
            &cuboid(11.0, 0.55, 0.3, stone),
            Place::at([0.0, 0.1, side * 2.3]),
        );
        for k in 0..5 {
            m.add(
                &Mesh::sphere(0.2, hex("#e8c86a"), 6),
                Place::at([-5.0 + k as f32 * 2.5, 0.78, side * 2.3]),
            );
        }
    }
    m
}

/// A thing of the city: where (metres), which way it looks, what.
pub(crate) type Built = ([f32; 2], f32, Mesh);

/// What the city has built between `(x0, z0)` and `side` metres further.
pub(crate) fn city(x0: f32, z0: f32, side: f32) -> Vec<Built> {
    const B: f32 = world::CANAL.0 as f32;
    let mut out: Vec<Built> = Vec::new();
    let middle = [x0 + side / 2.0, z0 + side / 2.0];
    let azure = |x: f32, z: f32| weights(f64::from(x), f64::from(z))[Land::Azure as usize];
    // Not a chunk of the city: nothing to look for.
    if [0.0, side]
        .iter()
        .all(|a| [0.0, side].iter().all(|b| azure(x0 + a, z0 + b) < 0.5))
    {
        return out;
    }
    let clear = |x: f32, z: f32, r: f32| {
        let p = crate::open::decimetres(x, z);
        azure(x, z) > 0.97
            && koru_core::story::settlements_near(p, (r * 10.0) as i32 + 30).is_empty()
            && koru_core::lands::sites_near(p, 160 + (r * 10.0) as i32)
                .next()
                .is_none()
    };
    let inside = |x: f32, z: f32| x >= x0 && x < x0 + side && z >= z0 && z < z0 + side;
    let (i0, j0) = (
        (middle[0] / B).floor() as i32,
        (middle[1] / B).floor() as i32,
    );
    for i in i0 - 1..=i0 + 1 {
        for j in j0 - 1..=j0 + 1 {
            let (bx, bz) = (i as f32 * B, j as f32 * B);
            let mut n = Noise(
                (i as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ (j as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
                    ^ 311,
            );
            // Four lots around the crossing of the block's two streets.
            for (qx, qz) in [(17.0, 17.0), (47.0, 17.0), (17.0, 47.0), (47.0, 47.0)] {
                let (lx, lz) = (bx + qx, bz + qz);
                let b = world::biome_of(Land::Azure, f64::from(lx), f64::from(lz));
                match b {
                    Biome::Gardens => {
                        if inside(lx, lz) && clear(lx, lz, 8.0) {
                            out.push(([lx, lz], 0.0, terrace()));
                        }
                    }
                    Biome::Works => {
                        let style = (n.rand() * 3.0) as usize;
                        let yaw = if qz < 32.0 { 180.0 } else { 0.0 };
                        for dz in [-6.0f32, 6.0] {
                            if inside(lx, lz + dz) && clear(lx, lz + dz, 6.0) {
                                out.push(([lx, lz + dz], yaw, workshop(style)));
                            }
                        }
                    }
                    _ => {
                        // Houses in a row, looking at the canal or at the street.
                        for (k, (dx, dz)) in [
                            (-6.5, -6.5),
                            (0.0, -6.5),
                            (6.5, -6.5),
                            (-6.5, 6.5),
                            (0.0, 6.5),
                            (6.5, 6.5),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let style = (n.rand() * 16.0) as usize;
                            let (x, z) = (lx + dx, lz + dz);
                            if n.rand() < 0.9 && inside(x, z) && clear(x, z, 4.0) {
                                out.push((
                                    [x, z],
                                    if k < 3 { 0.0 } else { 180.0 },
                                    town_house(style),
                                ));
                            }
                        }
                    }
                }
            }
            // Bridges in the middle of the two canals of the block, lamps and flowers.
            for (x, z, yaw) in [(bx, bz + 32.0, 0.0), (bx + 32.0, bz, 90.0)] {
                if inside(x, z) && clear(x, z, 6.0) {
                    out.push(([x, z], yaw, bridge()));
                }
            }
            for k in 0..8 {
                let along = 8.0 + k as f32 * 7.0;
                for (x, z) in [(bx + 5.6, bz + along), (bx + along, bz + 5.6)] {
                    if inside(x, z) && (along - 32.0).abs() > 4.0 && clear(x, z, 1.0) {
                        let mesh = if k % 2 == 0 { Kit::Lamp } else { Kit::Planter };
                        out.push(([x, z], 0.0, kit(mesh, n.rand()).clone()));
                    }
                }
            }
        }
    }
    out
}

// ----- The sites of the investigations ----------------------------------------------------

/// The colour that tells a land from the others: its light, its mark on the map.
pub fn tint(land: Land) -> &'static str {
    match land {
        Land::Origins => "#a8e05a",
        Land::Mists => "#b8d0e8",
        Land::Nereids => "#4fd8e0",
        Land::DarkWood => "#58c88a",
        Land::RedAsh => "#ff7a4a",
        Land::WhiteRealm => "#a8e4ff",
        Land::Obsidian => "#e8a85a",
        Land::Azure => "#5a9cff",
        Land::Abyss => "#9a7aff",
        Land::Awakening => "#ffb0dc",
    }
}

fn stone(w: f32, h: f32, d: f32, c: Rgba) -> Mesh {
    cuboid(w, h, d, c)
}

/// What stands at a trace, still.
fn trace(land: Land, second: bool) -> Mesh {
    let mut m = Mesh::default();
    let mut n = Noise(900 + land as u64 * 2 + u64::from(second));
    let put = |m: &mut Mesh, mesh: &Mesh, at: V3, euler: V3| m.add(mesh, Place::at(at).rot(euler));
    match (land, second) {
        // The old marker, split in two.
        (Land::Origins, false) => {
            let c = hex("#9aa098");
            put(
                &mut m,
                &stone(0.75, 3.2, 0.7, c),
                [-0.5, -0.1, 0.0],
                [0.0, 0.0, 7.0],
            );
            put(
                &mut m,
                &stone(0.7, 2.5, 0.7, c),
                [0.5, -0.1, 0.1],
                [0.0, 12.0, -13.0],
            );
            let koru: Vec<V3> = koru_path(0.42, 1.4, 14);
            let mark = Mesh::tube(&koru, |_| 0.05, |_| glow(hex("#d8ff9a")), 4);
            put(&mut m, &mark, [-0.55, 2.0, -0.42], [0.0; 3]);
            for k in 0..7 {
                let a = k as f32 / 7.0 * TAU;
                let r = crate::nature::mossy_rock(0.35, c);
                put(
                    &mut m,
                    &r,
                    [a.cos() * 3.2, 0.1, a.sin() * 3.2],
                    [0.0, k as f32 * 50.0, 0.0],
                );
            }
        }
        // The empty farm: a barn, its door open, a fence.
        (Land::Origins, true) => {
            put(
                &mut m,
                &stone(5.0, 3.0, 4.0, hex("#b8583f")),
                [0.0, 0.0, 2.0],
                [0.0; 3],
            );
            let roof = Mesh::frustum(3.9, 0.5, 2.0, hex("#7a4a3a"), hex("#9a6a4a"), 4).faceted();
            put(&mut m, &roof, [0.0, 3.0, 2.0], [0.0, 45.0, 0.0]);
            put(
                &mut m,
                &stone(1.7, 2.3, 0.1, hex("#2c2024")),
                [0.0, 0.0, -0.03],
                [0.0; 3],
            );
            put(
                &mut m,
                &stone(0.9, 2.3, 0.1, hex("#f4e8d0")),
                [1.6, 0.0, -0.4],
                [0.0, 55.0, 0.0],
            );
            for k in 0..4 {
                let f = crate::nature::fence(3.0, &mut n);
                put(&mut m, &f, [-6.0 + k as f32 * 3.4, 0.0, -4.0], [0.0; 3]);
            }
        }
        // The observatory: a tower, a dome, its long glass.
        (Land::Mists, false) => {
            let t = Mesh::frustum(2.1, 1.7, 4.4, hex("#8a949c"), hex("#c0c8cc"), 12);
            put(&mut m, &t, [0.0; 3], [0.0; 3]);
            let dome = Mesh::ellipsoid([1.85, 1.7, 1.85], hex("#4f7fa8"), 14);
            put(&mut m, &dome, [0.0, 4.4, 0.0], [0.0; 3]);
            let tube = Mesh::frustum(0.24, 0.4, 3.2, hex("#c8a050"), hex("#f0d080"), 9);
            put(&mut m, &tube, [0.0, 5.3, 0.0], [-52.0, 0.0, 0.0]);
            put(
                &mut m,
                &stone(1.1, 1.9, 0.12, hex("#6a4a38")),
                [0.0, 0.0, -2.05],
                [0.0; 3],
            );
        }
        // The natural bridge: an arch of rock.
        (Land::Mists, true) => {
            let path: Vec<V3> = (0..=12)
                .map(|k| {
                    let a = k as f32 / 12.0 * std::f32::consts::PI;
                    [a.cos() * 6.0, a.sin() * 5.2 - 0.6, 0.0]
                })
                .collect();
            let arch = Mesh::tube(
                &path,
                |t| 1.5 - 0.7 * (t * std::f32::consts::PI).sin(),
                |t| mix(hex("#78828a"), hex("#a8b4b4"), (t * 9.0).sin().abs()),
                8,
            );
            put(&mut m, &arch.faceted(), [0.0, 0.0, 1.0], [0.0; 3]);
        }
        // The wreck, set down upright.
        (Land::Nereids, false) => {
            let hull = Mesh::ellipsoid([1.7, 1.5, 4.6], hex("#8a5f42"), 12)
                .paint(|p, c| if p[1] > 0.55 { hex("#c89a68") } else { c });
            put(&mut m, &hull, [0.0, 0.9, 0.0], [0.0, 25.0, 6.0]);
            let mast = Mesh::frustum(0.16, 0.1, 5.4, hex("#7a5238"), hex("#9a7250"), 7);
            put(&mut m, &mast, [0.0, 1.6, 0.3], [4.0, 0.0, 8.0]);
            let sail = Mesh::plate(
                &[[-1.4, 0.0], [1.4, 0.2], [1.0, 2.2], [-1.0, 2.4]],
                0.05,
                hex("#f0e6d4"),
                hex("#d0c0a8"),
            );
            put(&mut m, &sail, [-0.3, 3.4, 0.0], [0.0, 25.0, 8.0]);
        }
        // The shrine of the tides: columns around a great shell.
        (Land::Nereids, true) => {
            let c = hex("#e8f0ea");
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU + 0.5;
                let col =
                    Mesh::frustum(0.34, 0.28, 2.0 + (k % 3) as f32 * 0.8, c, hex("#ffffff"), 9);
                put(&mut m, &col, [a.cos() * 3.0, 0.0, a.sin() * 3.0], [0.0; 3]);
            }
            for k in 0..7 {
                let a = (k as f32 - 3.0) * 0.3;
                let rib = Mesh::ellipsoid(
                    [0.2, 0.95, 0.12],
                    if k % 2 == 0 {
                        hex("#ffb8a8")
                    } else {
                        hex("#fff0e0")
                    },
                    8,
                );
                put(
                    &mut m,
                    &rib,
                    [a.sin() * 0.9, 0.85 + (a.cos() - 1.0), 0.0],
                    [0.0, 0.0, -a.to_degrees()],
                );
            }
        }
        // The ring of spores, a vine in the middle.
        (Land::DarkWood, false) => {
            for k in 0..9 {
                let a = k as f32 / 9.0 * TAU;
                m.add(
                    kit(Kit::Glowcap, n.rand()),
                    Place::at([a.cos() * 3.4, 0.0, a.sin() * 3.4]).uniform(0.7),
                );
            }
            m.add(kit(Kit::Thorns, 0.1), Place::at([0.0; 3]).uniform(1.7));
        }
        // The hollow tree, its bark carved all over.
        (Land::DarkWood, true) => {
            m.add(
                kit(Kit::Giant, 0.4),
                Place::at([0.0, 0.0, 1.6]).uniform(1.25),
            );
            let door = Mesh::ellipsoid([0.75, 1.5, 0.2], hex("#171018"), 12);
            put(&mut m, &door, [0.0, 1.1, 0.5], [0.0; 3]);
            put(
                &mut m,
                &Mesh::sphere(0.2, glow(hex("#b8ffb0")), 7),
                [0.0, 1.2, 0.35],
                [0.0; 3],
            );
        }
        // The great furnace, burning alone.
        (Land::RedAsh, false) => {
            let f = Mesh::frustum(2.3, 1.2, 5.2, hex("#4a3a40"), hex("#7a5a54"), 10).faceted();
            put(&mut m, &f, [0.0; 3], [0.0; 3]);
            let mouth = Mesh::ellipsoid([0.95, 0.95, 0.35], glow(hex("#ff9a3a")), 12);
            put(&mut m, &mouth, [0.0, 1.35, -1.95], [0.0; 3]);
            for k in 0..3 {
                let ring = Mesh::frustum(
                    2.15 - k as f32 * 0.4,
                    2.1 - k as f32 * 0.4,
                    0.25,
                    hex("#c89050"),
                    hex("#e8b870"),
                    10,
                );
                put(&mut m, &ring, [0.0, 0.7 + k as f32 * 1.7, 0.0], [0.0; 3]);
            }
        }
        // The tunnel, fallen in.
        (Land::RedAsh, true) => {
            for k in 0..3 {
                let z = k as f32 * 1.4;
                for side in [-1.0f32, 1.0] {
                    put(
                        &mut m,
                        &stone(0.4, 3.0, 0.4, hex("#6a4636")),
                        [side * 1.6, 0.0, z],
                        [0.0, 0.0, side * 4.0],
                    );
                }
                put(
                    &mut m,
                    &stone(4.0, 0.42, 0.45, hex("#7a5642")),
                    [0.0, 2.9 - k as f32 * 0.25, z],
                    [0.0, 0.0, k as f32 * 5.0],
                );
            }
            for _ in 0..12 {
                let r = Mesh::ellipsoid([0.8, 0.6, 0.7], hex("#5a464a"), 7).faceted();
                m.add(
                    &r,
                    Place::at([n.range(-1.7, 1.7), n.range(0.1, 1.7), n.range(1.6, 4.4)]).rot([
                        0.0,
                        n.range(0.0, 360.0),
                        0.0,
                    ]),
                );
            }
        }
        // The archives: slabs of ice, pages inside.
        (Land::WhiteRealm, false) => {
            for k in 0..5 {
                let a = (k as f32 - 2.0) * 0.55;
                let (x, z) = (a.sin() * 3.4, a.cos() * 3.4 - 1.4);
                put(
                    &mut m,
                    &stone(1.4, 2.7, 0.5, hex("#b8e4f8")),
                    [x, 0.0, z],
                    [0.0, a.to_degrees(), 0.0],
                );
                put(
                    &mut m,
                    &stone(0.85, 1.1, 0.56, hex("#fff4dc")),
                    [x, 0.9, z],
                    [0.0, a.to_degrees(), 6.0],
                );
            }
        }
        // The warm spring, steaming.
        (Land::WhiteRealm, true) => {
            put(
                &mut m,
                &Mesh::disc(2.2, glow(hex("#5fd0e0")), 20),
                [0.0, 0.1, 0.0],
                [0.0; 3],
            );
            for k in 0..11 {
                let a = k as f32 / 11.0 * TAU;
                let r = Mesh::ellipsoid([0.6, 0.42, 0.5], hex("#c8d4dc"), 7).faceted();
                put(
                    &mut m,
                    &r,
                    [a.cos() * 2.4, 0.1, a.sin() * 2.4],
                    [0.0, k as f32 * 40.0, 0.0],
                );
            }
            for k in 0..6 {
                let puff = Mesh::sphere(0.3 + k as f32 * 0.07, glow(hex("#f0fbff")), 7);
                put(
                    &mut m,
                    &puff,
                    [n.range(-1.0, 1.0), 0.7 + k as f32 * 0.5, n.range(-1.0, 1.0)],
                    [0.0; 3],
                );
            }
        }
        // Roofs of the buried city.
        (Land::Obsidian, false) => {
            for (x, z, w, h) in [
                (-2.6, 1.0, 2.6, 1.0),
                (1.4, 2.4, 3.2, 1.7),
                (3.8, -0.6, 2.0, 0.7),
                (-0.6, 4.6, 2.2, 2.3),
            ] {
                put(
                    &mut m,
                    &stone(w, h, w, hex("#e0b888")),
                    [x, -0.1, z],
                    [0.0, x * 9.0, 2.0],
                );
                let dome = Mesh::ellipsoid([w * 0.4, w * 0.4, w * 0.4], hex("#4f8a9a"), 10);
                put(&mut m, &dome, [x, h - 0.1, z], [0.0; 3]);
            }
        }
        // The dial of glass.
        (Land::Obsidian, true) => {
            put(
                &mut m,
                &Mesh::frustum(3.2, 3.0, 0.3, hex("#3a2c4c"), hex("#8a78c0"), 28),
                [0.0; 3],
                [0.0; 3],
            );
            put(
                &mut m,
                &Mesh::disc(2.7, hex("#b8a8f0"), 28),
                [0.0, 0.31, 0.0],
                [0.0; 3],
            );
            let hand = Mesh::plate(
                &[[-0.1, 0.0], [2.0, 0.0], [-0.1, 2.6]],
                0.14,
                hex("#e8a85a"),
                hex("#ffd890"),
            );
            put(&mut m, &hand, [0.0, 0.3, 0.0], [0.0, 30.0, 0.0]);
            for k in 0..12 {
                let a = k as f32 / 12.0 * TAU;
                put(
                    &mut m,
                    &Mesh::sphere(0.13, glow(hex("#ffe0a0")), 6),
                    [a.cos() * 2.45, 0.36, a.sin() * 2.45],
                    [0.0; 3],
                );
            }
        }
        // The laboratory: glass tubes on a quay.
        (Land::Azure, false) => {
            put(
                &mut m,
                &stone(6.0, 3.4, 3.4, hex("#e8eef4")),
                [0.0, 0.0, 2.0],
                [0.0; 3],
            );
            put(
                &mut m,
                &stone(6.3, 0.3, 3.7, hex("#2f78c8")),
                [0.0, 3.4, 2.0],
                [0.0; 3],
            );
            for k in 0..3 {
                let x = -1.9 + k as f32 * 1.9;
                put(
                    &mut m,
                    &Mesh::frustum(
                        0.5,
                        0.5,
                        2.1,
                        glow(hex("#8af0d8")),
                        glow(hex("#c8fff0")),
                        10,
                    ),
                    [x, 0.2, -0.3],
                    [0.0; 3],
                );
                put(
                    &mut m,
                    &Mesh::frustum(0.6, 0.6, 0.24, hex("#c88a50"), hex("#e8b070"), 10),
                    [x, 2.25, -0.3],
                    [0.0; 3],
                );
            }
        }
        // The closed market: stalls, their awnings down.
        (Land::Azure, true) => {
            for k in 0..4 {
                let (x, z) = ((k % 2) as f32 * 4.4 - 2.2, (k / 2) as f32 * 3.6);
                put(
                    &mut m,
                    &stone(3.0, 1.0, 1.4, hex("#a8784e")),
                    [x, 0.0, z],
                    [0.0; 3],
                );
                let cloth = hex(["#d8584a", "#4a8ad8", "#58a868", "#e0b04a"][k]);
                put(
                    &mut m,
                    &stone(3.3, 0.14, 2.1, cloth),
                    [x, 1.9, z - 0.2],
                    [24.0, 0.0, 0.0],
                );
                for s in [-1.0f32, 1.0] {
                    put(
                        &mut m,
                        &stone(0.12, 2.3, 0.12, hex("#7a5236")),
                        [x + s * 1.5, 0.0, z + 0.6],
                        [0.0; 3],
                    );
                }
            }
            put(
                &mut m,
                &stone(1.3, 1.7, 0.12, hex("#2c343c")),
                [0.0, 0.0, -2.2],
                [-8.0, 0.0, 0.0],
            );
        }
        // The mechanism: three great wheels.
        (Land::Abyss, false) => {
            for (x, y, r, c) in [
                (-1.7, 1.9, 1.8, "#6a708e"),
                (1.5, 1.4, 1.25, "#8a80a8"),
                (0.5, 3.7, 1.0, "#a89ac0"),
            ] {
                let teeth: Vec<[f32; 2]> = (0..32)
                    .map(|k| {
                        let a = k as f32 / 32.0 * TAU;
                        let q = if k % 4 < 2 { r } else { r * 0.83 };
                        [a.cos() * q, a.sin() * q]
                    })
                    .collect();
                put(
                    &mut m,
                    &Mesh::plate(&teeth, 0.4, hex(c), hex("#3f4460")),
                    [x, y, 0.0],
                    [0.0; 3],
                );
                put(
                    &mut m,
                    &Mesh::sphere(r * 0.24, glow(hex("#9fe8ff")), 8),
                    [x, y, -0.2],
                    [0.0; 3],
                );
            }
        }
        // The hall of names: steles, lit by their letters.
        (Land::Abyss, true) => {
            for k in 0..7 {
                let a = (k as f32 - 3.0) * 0.5;
                let (x, z) = (a.sin() * 4.0, a.cos() * 4.0 - 1.6);
                let turn = [0.0, a.to_degrees(), 0.0];
                put(
                    &mut m,
                    &stone(1.0, 2.9, 0.35, hex("#4f5678")),
                    [x, 0.0, z],
                    turn,
                );
                for l in 0..5 {
                    let y = 0.8 + l as f32 * 0.38;
                    let off = 0.2;
                    put(
                        &mut m,
                        &stone(0.62, 0.09, 0.04, glow(hex("#b8d8ff"))),
                        [x - a.sin() * off, y, z - a.cos() * off],
                        turn,
                    );
                }
            }
        }
        // The two thresholds: doors without walls.
        (Land::Awakening, evening) => {
            let (frame, light) = if evening {
                ("#6a58a8", "#c8a0ff")
            } else {
                ("#e8c070", "#fff4c0")
            };
            for side in [-1.0f32, 1.0] {
                put(
                    &mut m,
                    &stone(0.5, 4.2, 0.6, hex(frame)),
                    [side * 1.5, 0.0, 0.0],
                    [0.0; 3],
                );
            }
            let arc = Mesh::arc(1.25, 1.85, hex(frame), 18);
            put(&mut m, &arc, [0.0, 4.1, 0.0], [0.0; 3]);
            let veil = Mesh::plate(
                &[[-1.2, 0.0], [1.2, 0.0], [1.2, 4.1], [0.0, 5.2], [-1.2, 4.1]],
                0.04,
                glow(hex(light)),
                glow(hex(light)),
            );
            put(&mut m, &veil, [0.0, 0.05, 0.0], [0.0; 3]);
            for k in 0..3 {
                put(
                    &mut m,
                    &stone(3.6 + k as f32, 0.16, 1.2 + k as f32 * 0.8, hex("#e8e0f4")),
                    [0.0, -0.05 - k as f32 * 0.03, 0.0],
                    [0.0; 3],
                );
            }
        }
    }
    m
}

/// The domain of a guardian: a floor of stone, standing stones in the colour of the land,
/// and in the middle the koru of the Weave, dull until the guardian is calm.
fn heart(land: Land, calm: bool) -> [Mesh; 3] {
    let c = hex(tint(land));
    let rock = match land {
        Land::RedAsh => hex("#5a464a"),
        Land::WhiteRealm => hex("#cfe8f6"),
        Land::Obsidian => hex("#4a3a5e"),
        Land::Abyss => hex("#4c5274"),
        Land::Azure => hex("#f0ebe0"),
        Land::Awakening => hex("#d8c8f4"),
        Land::DarkWood => hex("#4f5a4c"),
        _ => hex("#a0a49c"),
    };
    // Its floor apart: it never fades in front of the camera, as walls and stones do.
    let mut floor = Mesh::default();
    floor.add(
        &Mesh::frustum(9.2, 8.8, 0.3, rock, mix(rock, hex("#ffffff"), 0.18), 32),
        Place::at([0.0, -0.18, 0.0]),
    );
    floor.add(
        &Mesh::disc(8.8, mix(rock, hex("#ffffff"), 0.18), 32),
        Place::at([0.0, 0.12, 0.0]),
    );
    let line = if calm {
        glow(c)
    } else {
        mix(rock, hex("#2a2430"), 0.55)
    };
    for r in [8.0f32, 4.4] {
        let ring: Vec<V3> = (0..=40)
            .map(|k| {
                let a = k as f32 / 40.0 * TAU;
                [a.cos() * r, 0.14, a.sin() * r]
            })
            .collect();
        floor.add(
            &Mesh::tube(&ring, |_| 0.09, |_| line, 4),
            Place::at([0.0; 3]),
        );
    }
    let mut still = Mesh::default();
    for k in 0..9 {
        let a = (k as f32 + 0.5) / 9.0 * TAU;
        let h = 2.6 + ((k * 5) % 4) as f32 * 0.55;
        let lean = if calm {
            0.0
        } else {
            ((k * 7) % 5) as f32 * 4.0 - 8.0
        };
        let place =
            Place::at([a.cos() * 9.6, -0.3, a.sin() * 9.6]).rot([0.0, 90.0 - a.to_degrees(), lean]);
        still.add(&stone(1.0, h, 0.7, rock), place);
        still.add(&stone(0.42, h * 0.5, 0.74, line), place);
    }
    // What the land adds of its own.
    let own = match land {
        Land::Origins | Land::Mists => Kit::Cairn,
        Land::Nereids => Kit::Coral,
        Land::DarkWood => Kit::Glowcap,
        Land::RedAsh => Kit::Basalt,
        Land::WhiteRealm => Kit::IceSpike,
        Land::Obsidian => Kit::Shard,
        Land::Azure => Kit::Planter,
        Land::Abyss => Kit::Crystal,
        Land::Awakening => Kit::Dream,
    };
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU + 0.2;
        still.add(
            kit(own, k as f32 / 6.0),
            Place::at([a.cos() * 11.4, -0.1, a.sin() * 11.4]),
        );
    }
    let mut koru = Mesh::default();
    let path = koru_path(1.5, 1.7, 26);
    koru.add(
        &Mesh::tube(&path, |t| 0.24 - 0.1 * t, |_| line, 6),
        Place::at([0.0, 2.2, 0.0]),
    );
    [floor, still, koru]
}

/// A mesh moved to where its part turns or floats (a moving part is given in place).
fn lifted(m: Mesh, at: V3) -> Mesh {
    Mesh::default().with(&m, Place::at(at))
}

/// A site of an investigation, as it is now: `done` once the trace is observed, or the
/// guardian calm. Until then a light floats over it, to be seen from afar.
pub fn site(s: Site, done: bool) -> Model {
    let c = hex(tint(s.land()));
    let mut parts = Vec::new();
    let mut beacon = |y: f32| {
        parts.push(Part::moving(
            "beacon",
            [0.0, y, 0.0],
            lifted(
                Mesh::sphere(0.3, glow(mix(c, hex("#ffffff"), 0.45)), 10),
                [0.0, y, 0.0],
            ),
            Anim::Float,
            0.0,
            4.0,
        ));
        parts.push(Part::moving(
            "beacon_ring",
            [0.0, y, 0.0],
            lifted(
                Mesh::tube(
                    &(0..=20)
                        .map(|k| {
                            let a = k as f32 / 20.0 * TAU;
                            [a.cos() * 0.62, 0.0, a.sin() * 0.62]
                        })
                        .collect::<Vec<_>>(),
                    |_| 0.05,
                    |_| glow(c),
                    4,
                ),
                [0.0, y, 0.0],
            ),
            Anim::Spin,
            0.0,
            2.0,
        ));
    };
    match s {
        Site::Trace(land, n) => {
            if !done {
                beacon(7.6);
            }
            parts.push(Part::fixed("buildings", trace(land, n % 2 == 1)));
        }
        Site::Heart(land) => {
            if !done {
                beacon(6.4);
            }
            let [floor, still, koru] = heart(land, done);
            parts.push(Part::fixed("floor", floor));
            parts.push(Part::fixed("buildings", still));
            parts.push(Part::moving("koru", [0.0; 3], koru, Anim::Spin, 0.0, 0.5));
            if done {
                parts.push(Part::fixed(
                    "pillar_of_light",
                    Mesh::frustum(
                        0.12,
                        0.02,
                        26.0,
                        glow(mix(c, hex("#ffffff"), 0.5)),
                        glow(c),
                        8,
                    ),
                ));
            }
        }
    }
    Model {
        parts,
        environment: None,
    }
}

// ----- What floats in the air -------------------------------------------------------------

/// What falls or floats in the air of a land, around the player: ash, snow, spores, sand,
/// petals. Slow, sparse, and stopped in calm mode.
pub fn air(land: Land) -> Option<Model> {
    let falls = matches!(land, Land::WhiteRealm | Land::RedAsh);
    let lit = |k: usize| !matches!(land, Land::RedAsh) || k % 3 == 1;
    // Colours, size, how many.
    let (colors, size, count): (&[&str], f32, usize) = match land {
        Land::Origins => return None,
        Land::Mists => (&["#f4f8fc"], 0.035, 26),
        Land::Nereids => (&["#d8ffff", "#a0f0ff"], 0.03, 22),
        Land::DarkWood => (&["#b8ffb0", "#8affe0"], 0.035, 34),
        Land::RedAsh => (&["#8a7a7a", "#ffa050", "#6a5a5c"], 0.035, 40),
        Land::WhiteRealm => (&["#ffffff"], 0.04, 48),
        Land::Obsidian => (&["#e8c08a", "#c8a0e0"], 0.028, 34),
        Land::Azure => (&["#fff4c0"], 0.028, 14),
        Land::Abyss => (&["#8ad8ff", "#b8a0ff"], 0.035, 34),
        Land::Awakening => (&["#ffc0e0", "#fff0a8", "#b8e8ff"], 0.045, 44),
    };
    Some(floating(
        colors,
        size,
        count,
        1200 + land as u64,
        falls,
        &lit,
    ))
}

/// What happens in the land shows in its air: petals, confetti, sparks of the Weave.
pub fn news_air(kind: koru_core::tidings::Kind) -> Option<Model> {
    use koru_core::tidings::Kind;
    let (colors, size, count): (&[&str], f32, usize) = match kind {
        Kind::Bloom | Kind::Renewal => (&["#ffb0d0", "#fff0f6", "#ffd45c"], 0.05, 60),
        Kind::Surge => (&["#fff0a8", "#c8a0ff", "#a0f0ff"], 0.055, 70),
        Kind::Festival => (&["#ff6a7a", "#ffd45c", "#5fc8ff", "#7fe08a"], 0.045, 50),
        _ => return None,
    };
    let lit = |k: usize| kind == Kind::Surge || k % 2 == 0;
    Some(floating(
        colors,
        size,
        count,
        1300 + kind as u64,
        true,
        &lit,
    ))
}

/// Small things afloat around the player.
fn floating(
    colors: &[&str],
    size: f32,
    count: usize,
    seed: u64,
    falls: bool,
    lit: &dyn Fn(usize) -> bool,
) -> Model {
    let mut n = Noise(seed);
    let parts = (0..count)
        .map(|k| {
            let c = hex(colors[k % colors.len()]);
            let lit = lit(k);
            let a = n.range(0.0, TAU);
            let r = n.range(1.5, 13.0);
            let at = [a.cos() * r, n.range(0.4, 6.5), a.sin() * r];
            Part::moving(
                "air",
                at,
                lifted(
                    Mesh::sphere(size * n.range(0.7, 1.4), if lit { glow(c) } else { c }, 4),
                    at,
                ),
                Anim::Float,
                n.rand(),
                if falls { 14.0 } else { 9.0 },
            )
        })
        .collect();
    Model {
        parts,
        environment: None,
    }
}

/// What stands where something happens: the lanterns of a festival over the square, the
/// jar of the ancients in the ground.
pub fn news_site(kind: koru_core::tidings::Kind) -> Option<Model> {
    use koru_core::tidings::Kind;
    let mut still = Mesh::default();
    let mut parts = Vec::new();
    match kind {
        Kind::Festival => {
            let colors = ["#ff6a7a", "#ffd45c", "#5fc8ff", "#7fe08a", "#c89aff"];
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU;
                let (x, z) = (a.cos() * 8.5, a.sin() * 8.5);
                still.add(
                    &Mesh::frustum(0.1, 0.07, 4.2, hex("#8a5a3a"), hex("#b88a5a"), 6),
                    Place::at([x, 0.0, z]),
                );
                // A string of lanterns from post to post, sagging.
                let b = (k + 1) as f32 / 6.0 * TAU;
                let (x2, z2) = (b.cos() * 8.5, b.sin() * 8.5);
                let rope: Vec<V3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        let sag = (t * std::f32::consts::PI).sin() * 0.9;
                        [x + (x2 - x) * t, 4.1 - sag, z + (z2 - z) * t]
                    })
                    .collect();
                still.add(
                    &Mesh::tube(&rope, |_| 0.025, |_| hex("#6a4a3a"), 3),
                    Place::at([0.0; 3]),
                );
                for i in [1usize, 3, 5, 7] {
                    let c = hex(colors[(k + i) % colors.len()]);
                    let p = rope[i];
                    still.add(
                        &Mesh::ellipsoid([0.2, 0.26, 0.2], glow(c), 8),
                        Place::at([p[0], p[1] - 0.28, p[2]]),
                    );
                }
            }
            for k in 0..3 {
                let a = k as f32 * 2.1 + 0.5;
                let at = [a.cos() * 5.2, 0.0, a.sin() * 5.2];
                still.add(
                    &cuboid(2.2, 0.75, 1.0, hex("#f4e8d4")),
                    Place::at(at).rot([0.0, a.to_degrees(), 0.0]),
                );
                for (i, c) in ["#ffb05a", "#ff7a9a", "#9adf7a"].into_iter().enumerate() {
                    still.add(
                        &Mesh::sphere(0.17, hex(c), 7),
                        Place::at([at[0] - 0.5 + i as f32 * 0.5, 0.9, at[2]]),
                    );
                }
            }
        }
        Kind::Cache => {
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU;
                still.add(
                    &crate::nature::mossy_rock(0.3, hex("#a89a80")),
                    Place::at([a.cos() * 1.2, 0.02, a.sin() * 1.2]),
                );
            }
            let clay = hex("#c87a50");
            still.add(
                &Mesh::ellipsoid([0.55, 0.62, 0.55], clay, 12),
                Place::at([0.0, 0.45, 0.0]).rot([14.0, 0.0, 10.0]),
            );
            still.add(
                &Mesh::frustum(0.26, 0.34, 0.34, clay, hex("#e8a878"), 10),
                Place::at([0.0, 0.95, 0.0]).rot([14.0, 0.0, 10.0]),
            );
            parts.push(Part::moving(
                "beacon",
                [0.0, 2.4, 0.0],
                lifted(Mesh::sphere(0.2, glow(hex("#fff0a8")), 9), [0.0, 2.4, 0.0]),
                Anim::Float,
                0.0,
                3.0,
            ));
        }
        _ => return None,
    }
    parts.push(Part::fixed("buildings", still));
    Some(Model {
        parts,
        environment: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_land_has_its_own_light_ground_and_air() {
        let mut skies = std::collections::HashSet::new();
        let mut tints = std::collections::HashSet::new();
        for land in Land::ALL {
            let l = light(land);
            assert!(skies.insert((l.sky_top, l.sky_horizon)), "{land:?}");
            assert!(tints.insert(tint(land)));
            assert_eq!(
                Scene::from_key(&Scene::from(land).key()),
                Some(Scene::Land(land))
            );
            assert_eq!(air(land).is_some(), land != Land::Origins);
        }
        assert_eq!(
            Scene::from_key("Meadow"),
            Some(Scene::Place(PlaceId::Meadow))
        );
        let mut grounds = std::collections::HashSet::new();
        for b in Biome::ALL {
            let (low, high) = ground(b);
            assert!(grounds.insert(format!("{low:?}{high:?}")), "{b:?}");
        }
    }

    #[test]
    fn every_site_is_built_and_changes_once_done() {
        for s in koru_core::lands::sites() {
            let (before, after) = (site(s, false), site(s, true));
            for m in [&before, &after] {
                let count = m.vertex_count();
                assert!((60..26_000).contains(&count), "{s:?}: {count}");
            }
            assert_ne!(before.parts.len(), after.parts.len(), "{s:?}");
        }
    }

    #[test]
    fn what_happens_shows_in_the_air_and_on_the_ground() {
        use koru_core::tidings::{Kind, TIDINGS};
        let shown = |f: &dyn Fn(Kind) -> bool| TIDINGS.iter().filter(|d| f(d.kind)).count();
        assert_eq!(shown(&|k| news_air(k).is_some()), 4);
        assert_eq!(shown(&|k| news_site(k).is_some()), 2);
        for d in &TIDINGS {
            for m in news_air(d.kind).into_iter().chain(news_site(d.kind)) {
                assert!((60..16_000).contains(&m.vertex_count()), "{:?}", d.kind);
            }
        }
    }

    #[test]
    fn the_city_stands_between_its_canals() {
        let mut built = 0;
        for i in 0..8 {
            for j in 0..8 {
                let (x, z) = (-30.0 + i as f32 * 32.0, -770.0 + j as f32 * 32.0);
                for ([bx, bz], _, mesh) in city(x, z, 32.0) {
                    built += 1;
                    assert!(mesh.positions.len() > 8);
                    assert!((x..x + 32.0).contains(&bx) && (z..z + 32.0).contains(&bz));
                }
            }
        }
        assert!(built > 200, "{built}");
        // Nothing of it elsewhere.
        assert!(city(0.0, 640.0, 32.0).is_empty());
    }

    #[test]
    fn the_land_has_no_step_at_its_borders() {
        // Along lines that cross several lands, two points 20 cm apart are never far.
        for z in [-300.0f32, 380.0, 900.0] {
            let mut last = height(-900.0, z);
            for k in 1..9000 {
                let x = -900.0 + k as f32 * 0.2;
                let h = height(x, z);
                assert!((h - last).abs() < 1.6, "{x} {z}: {last} → {h}");
                last = h;
            }
        }
    }
}
