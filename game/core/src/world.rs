//! The open world: one continuous land where the eight places are regions. Positions are
//! in decimetres (`[x, z]`, x towards the east, z towards the north), whole numbers so
//! that the same taps always give the same game.

use serde::{Deserialize, Serialize};

use crate::data::{ItemId, PlaceId, SpeciesId};
use crate::lands::{self, Land};

/// A point of the world, in decimetres.
pub type Point = [i32; 2];

/// A region: the place it is, its centre and its size.
pub struct Region {
    pub place: PlaceId,
    pub center: Point,
    pub radius: i32,
}

/// The map: the camp in the south, the Windy Heights in the north.
pub const REGIONS: [Region; 8] = [
    Region {
        place: PlaceId::Camp,
        center: [0, 0],
        radius: 140,
    },
    Region {
        place: PlaceId::Meadow,
        center: [0, 330],
        radius: 180,
    },
    Region {
        place: PlaceId::River,
        center: [300, 560],
        radius: 160,
    },
    Region {
        place: PlaceId::Grove,
        center: [-260, 560],
        radius: 170,
    },
    Region {
        place: PlaceId::Cave,
        center: [0, 800],
        radius: 150,
    },
    Region {
        place: PlaceId::Cliffs,
        center: [220, 1040],
        radius: 170,
    },
    Region {
        place: PlaceId::Lake,
        center: [-150, 960],
        radius: 180,
    },
    Region {
        place: PlaceId::Summit,
        center: [140, 1290],
        radius: 140,
    },
];

/// The edges of the valley, where the eight places are. Beyond them, the wild lands go
/// on in every direction.
pub const MIN: Point = [-560, -180];
pub const MAX: Point = [560, 1480];

/// How far the world goes (decimetres): far enough never to be reached on foot.
pub const LIMIT: i32 = 2_000_000;

/// How close the player must be to reach something without walking first.
pub const REACH: i32 = 450;

pub fn region(place: PlaceId) -> &'static Region {
    REGIONS
        .iter()
        .find(|r| r.place == place)
        .expect("every place is a region")
}

/// The distance between two points, in decimetres.
pub fn distance(a: Point, b: Point) -> i32 {
    let (dx, dz) = (f64::from(a[0] - b[0]), f64::from(a[1] - b[1]));
    (dx * dx + dz * dz).sqrt().round() as i32
}

/// Whether a point is somewhere in the world (it goes on almost endlessly).
pub fn inside(p: Point) -> bool {
    p[0].abs() <= LIMIT && p[1].abs() <= LIMIT
}

/// Whether a point is in the valley of the eight places; beyond, the wild lands.
pub fn in_valley(p: Point) -> bool {
    p[0] >= MIN[0] && p[0] <= MAX[0] && p[1] >= MIN[1] && p[1] <= MAX[1]
}

/// The sub-zones of the ten lands (see [`crate::lands::Land`]), each with its ground, its
/// vegetation and its creatures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Biome {
    // Origins
    Plains,
    Forest,
    Hills,
    Lakes,
    // Mists
    Pines,
    Moor,
    Ridges,
    // Nereids
    Reef,
    Isles,
    Depths,
    // DarkWood
    Canopy,
    Spores,
    Glade,
    // RedAsh
    Ashes,
    Lava,
    Vents,
    // WhiteRealm
    Snow,
    Glacier,
    FrozenLake,
    // Obsidian
    Dunes,
    Canyon,
    Oasis,
    // Azure
    Quays,
    Gardens,
    Works,
    // Abyss
    Galleries,
    Crystals,
    BlackLake,
    // Awakening
    Drift,
    Bloom,
    Rift,
}

impl Biome {
    pub const ALL: [Biome; 31] = [
        Biome::Plains,
        Biome::Forest,
        Biome::Hills,
        Biome::Lakes,
        Biome::Pines,
        Biome::Moor,
        Biome::Ridges,
        Biome::Reef,
        Biome::Isles,
        Biome::Depths,
        Biome::Canopy,
        Biome::Spores,
        Biome::Glade,
        Biome::Ashes,
        Biome::Lava,
        Biome::Vents,
        Biome::Snow,
        Biome::Glacier,
        Biome::FrozenLake,
        Biome::Dunes,
        Biome::Canyon,
        Biome::Oasis,
        Biome::Quays,
        Biome::Gardens,
        Biome::Works,
        Biome::Galleries,
        Biome::Crystals,
        Biome::BlackLake,
        Biome::Drift,
        Biome::Bloom,
        Biome::Rift,
    ];

    /// The land it is in.
    pub fn land(self) -> Land {
        use Biome::*;
        match self {
            Plains | Forest | Hills | Lakes => Land::Origins,
            Pines | Moor | Ridges => Land::Mists,
            Reef | Isles | Depths => Land::Nereids,
            Canopy | Spores | Glade => Land::DarkWood,
            Ashes | Lava | Vents => Land::RedAsh,
            Snow | Glacier | FrozenLake => Land::WhiteRealm,
            Dunes | Canyon | Oasis => Land::Obsidian,
            Quays | Gardens | Works => Land::Azure,
            Galleries | Crystals | BlackLake => Land::Abyss,
            Drift | Bloom | Rift => Land::Awakening,
        }
    }

    /// The elements of the creatures that come out most there.
    pub fn elements(self) -> [crate::data::Element; 2] {
        use crate::data::Element::*;
        match self {
            Biome::Plains => [Plant, Air],
            Biome::Forest => [Plant, Fairy],
            Biome::Hills => [Stone, Fire],
            Biome::Lakes => [Water, Light],
            Biome::Pines => [Plant, Air],
            Biome::Moor => [Air, Fairy],
            Biome::Ridges => [Lightning, Air],
            Biome::Reef => [Water, Fairy],
            Biome::Isles => [Water, Plant],
            Biome::Depths => [Water, Darkness],
            Biome::Canopy => [Plant, Darkness],
            Biome::Spores => [Plant, Light],
            Biome::Glade => [Plant, Fairy],
            Biome::Ashes => [Fire, Stone],
            Biome::Lava => [Fire, Stone],
            Biome::Vents => [Fire, Air],
            Biome::Snow => [Ice, Light],
            Biome::Glacier => [Ice, Stone],
            Biome::FrozenLake => [Ice, Water],
            Biome::Dunes => [Lightning, Fire],
            Biome::Canyon => [Stone, Fire],
            Biome::Oasis => [Plant, Water],
            Biome::Quays => [Water, Light],
            Biome::Gardens => [Plant, Air],
            Biome::Works => [Stone, Lightning],
            Biome::Galleries => [Stone, Darkness],
            Biome::Crystals => [Stone, Light],
            Biome::BlackLake => [Water, Darkness],
            Biome::Drift => [Fairy, Air],
            Biome::Bloom => [Fairy, Plant],
            Biome::Rift => [Light, Lightning],
        }
    }
}

/// A smooth value noise in 0 to 1, the same everywhere for the same point and seed.
pub fn noise(x: f64, z: f64, seed: u64) -> f64 {
    let hash = |i: i64, j: i64| {
        let mut h = seed
            ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        h ^= h >> 31;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 29;
        (h >> 11) as f64 / (1u64 << 53) as f64
    };
    let (i, j) = (x.floor(), z.floor());
    let (fx, fz) = (x - i, z - j);
    let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
    let (i, j) = (i as i64, j as i64);
    let a = hash(i, j) + (hash(i + 1, j) - hash(i, j)) * sx;
    let b = hash(i, j + 1) + (hash(i + 1, j + 1) - hash(i, j + 1)) * sx;
    a + (b - a) * sz
}

/// What the wild lands are like at `(x, z)` (metres): how high (0 to 1), how wet (0 to
/// 1), and how wooded (0 to 1). The engines shape the land from it.
pub fn field(x: f64, z: f64) -> [f64; 3] {
    let elevation = noise(x / 260.0, z / 260.0, 11) * 0.7 + noise(x / 90.0, z / 90.0, 12) * 0.3;
    let wet = noise(x / 170.0, z / 170.0, 13) * 0.75 + noise(x / 55.0, z / 55.0, 14) * 0.25;
    let woods = noise(x / 120.0, z / 120.0, 15) * 0.7 + noise(x / 35.0, z / 35.0, 16) * 0.3;
    [elevation, wet, woods]
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far apart the canals of the city are, and how wide they are (metres).
pub const CANAL: (f64, f64) = (64.0, 8.0);

/// How far `(x, z)` (metres) is from the middle of the nearest canal of the city that runs
/// north, and of the nearest one that runs east.
pub fn canals(x: f64, z: f64) -> [f64; 2] {
    [x, z].map(|v| ((v + CANAL.0 / 2.0).rem_euclid(CANAL.0) - CANAL.0 / 2.0).abs())
}

/// How much `(x, z)` (metres) is under water in a land: 0 on dry land, 1 in the middle of
/// a lake.
fn lake_of(land: Land, x: f64, z: f64) -> f64 {
    let blobs = |size: f64, seed: u64| {
        noise(x / size, z / size, seed) * 0.72
            + noise(x / size * 3.1, z / size * 3.1, seed + 1) * 0.28
    };
    match land {
        Land::Origins => {
            let [e, w, _] = field(x, z);
            smooth(0.58, 0.68, w) * (1.0 - smooth(0.55, 0.65, e))
        }
        Land::Mists => {
            let [e, w, _] = field(x, z);
            smooth(0.66, 0.74, w) * (1.0 - smooth(0.45, 0.55, e))
        }
        // The sea, and its islands.
        Land::Nereids => 1.0 - smooth(0.47, 0.58, blobs(70.0, 51)),
        Land::DarkWood => smooth(0.7, 0.77, blobs(48.0, 53)),
        // No water there, or under the ice.
        Land::RedAsh | Land::WhiteRealm => 0.0,
        Land::Obsidian => smooth(0.76, 0.82, blobs(60.0, 55)),
        // Straight canals, crossed by bridges in the middle of every block.
        Land::Azure => {
            let [a, b] = canals(x, z);
            let half = CANAL.1 / 2.0;
            let bridge = |along: f64| 1.0 - smooth(2.2, 3.2, (along - CANAL.0 / 2.0).abs());
            let canal = |d: f64, along: f64| {
                (1.0 - smooth(half - 1.0, half + 0.4, d)) * (1.0 - bridge(along))
            };
            canal(a, b).max(canal(b, a))
        }
        Land::Abyss => smooth(0.64, 0.71, blobs(62.0, 57)),
        Land::Awakening => smooth(0.68, 0.75, blobs(55.0, 59)),
    }
}

/// How much `(x, z)` (metres) is under water: 0 on dry land, 1 in the middle of a lake or
/// of the sea. The lands blend at their borders; the sites of the investigations stay dry.
pub fn lake(x: f64, z: f64) -> f64 {
    lake_in(&lands::weights(x, z), x, z)
}

/// The same, the weights of the lands known already ([`lands::weights`]).
pub fn lake_in(weights: &[f32; 10], x: f64, z: f64) -> f64 {
    let wet: f64 = weights
        .iter()
        .copied()
        .zip(Land::ALL)
        .filter(|(w, _)| *w > 0.0)
        .map(|(w, land)| f64::from(w) * lake_of(land, x, z))
        .sum();
    if wet <= 0.0 {
        return 0.0;
    }
    let p = [(x * 10.0).round() as i32, (z * 10.0).round() as i32];
    let dry = lands::sites_near(p, 400)
        .map(|s| {
            let d = f64::from(distance(p, s.at()));
            1.0 - smooth(f64::from(lands::SITE_RADIUS), 380.0, d)
        })
        .fold(0.0, f64::max);
    wet * (1.0 - dry)
}

/// Whether `p` is in the deep water of the wild lands (a lake, the sea, a canal): where one
/// swims, and can dive.
pub fn deep_water(p: Point) -> bool {
    // Away from the valley (its land blends in over 20 m) and from the villages (flat).
    let outside = (MIN[0] - p[0])
        .max(p[0] - MAX[0])
        .max(MIN[1] - p[1])
        .max(p[1] - MAX[1]);
    if outside < 250 {
        return false;
    }
    lake(f64::from(p[0]) / 10.0, f64::from(p[1]) / 10.0) > 0.68
        && crate::story::settlements_near(p, 320).is_empty()
}

/// The stream of the east, from upstream to downstream (metres): from a spring under the
/// cliffs, past the river's heart (never across a path), down to a pond in the south. The
/// engines draw it; one fishes on its banks.
pub const STREAM: [[f32; 2]; 8] = [
    [46.0, 100.0],
    [44.0, 86.0],
    [39.5, 72.0],
    [37.0, 60.0],
    [38.0, 46.0],
    [42.0, 32.0],
    [46.5, 19.0],
    [48.0, 11.0],
];

/// The stream as a smooth line through [`STREAM`] (metres, eight points between two).
pub fn stream_line() -> &'static [[f32; 2]] {
    static LINE: std::sync::OnceLock<Vec<[f32; 2]>> = std::sync::OnceLock::new();
    LINE.get_or_init(|| {
        let mut points = Vec::new();
        let n = STREAM.len();
        for i in 0..n - 1 {
            let p0 = STREAM[i.saturating_sub(1)];
            let (p1, p2) = (STREAM[i], STREAM[i + 1]);
            let p3 = STREAM[(i + 2).min(n - 1)];
            for k in 0..8 {
                let t = k as f32 / 8.0;
                let (t2, t3) = (t * t, t * t * t);
                let f = |a: f32, b: f32, c: f32, d: f32| {
                    0.5 * (2.0 * b
                        + (c - a) * t
                        + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                        + (3.0 * b - a - 3.0 * c + d) * t3)
                };
                points.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
            }
        }
        points.push(STREAM[n - 1]);
        points
    })
}

/// How far `p` is from the middle of the stream, in metres.
pub fn stream_distance(p: Point) -> f32 {
    let (x, z) = (p[0] as f32 / 10.0, p[1] as f32 / 10.0);
    stream_line()
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let len = dx * dx + dz * dz;
            let t = if len > 0.0 {
                (((x - a[0]) * dx + (z - a[1]) * dz) / len).clamp(0.0, 1.0)
            } else {
                0.0
            };
            ((x - a[0] - dx * t).powi(2) + (z - a[1] - dz * t).powi(2)).sqrt()
        })
        .fold(f32::MAX, f32::min)
}

/// How close to the middle of the stream one stands to fish in it (metres): on its bank.
pub const BANK: f32 = 6.0;

/// The pond of the lake of the valley (metres): its middle, a little north of the heart of
/// the place, its radius, and the height of its water. The engines draw it; one fishes on
/// its banks.
pub const POND: ([f32; 2], f32, f32) = ([-15.0, 104.5], 6.5, 0.05);

/// How far `p` is from the middle of the pond of the valley, in metres.
pub fn pond_distance(p: Point) -> f32 {
    let (x, z) = (p[0] as f32 / 10.0, p[1] as f32 / 10.0);
    ((x - POND.0[0]).powi(2) + (z - POND.0[1]).powi(2)).sqrt()
}

/// Whether one can fish at `p`: on the bank of the stream or of the pond of the valley, or
/// on the shore of a lake of the wild lands (deep water a few metres away, not underfoot).
pub fn by_water(p: Point) -> bool {
    if in_valley(p) {
        return stream_distance(p) <= BANK || pond_distance(p) <= POND.1 + 4.0;
    }
    if deep_water(p) {
        return false;
    }
    (1..=3).any(|k| {
        (0..8).any(|a| {
            let (sin, cos) = (f64::from(a) * std::f64::consts::FRAC_PI_4).sin_cos();
            let d = f64::from(30 * k);
            deep_water([
                p[0] + (cos * d).round() as i32,
                p[1] + (sin * d).round() as i32,
            ])
        })
    })
}

/// The sub-zone of a point of the wild lands (none in the valley).
pub fn biome(p: Point) -> Option<Biome> {
    if in_valley(p) {
        return None;
    }
    Some(biome_of(
        lands::land_at(p),
        f64::from(p[0]) / 10.0,
        f64::from(p[1]) / 10.0,
    ))
}

/// The sub-zone `(x, z)` (metres) is in, seen from a land: at a border, each of the lands
/// that blend there has its own.
pub fn biome_of(land: Land, x: f64, z: f64) -> Biome {
    let [e, w, t] = field(x, z);
    match land {
        Land::Origins => {
            if w > 0.62 {
                Biome::Lakes
            } else if t > 0.55 {
                Biome::Forest
            } else if e > 0.5 {
                Biome::Hills
            } else {
                Biome::Plains
            }
        }
        Land::Mists => {
            if e > 0.54 {
                Biome::Ridges
            } else if t > 0.47 {
                Biome::Pines
            } else {
                Biome::Moor
            }
        }
        Land::Nereids => {
            if lake_of(land, x, z) < 0.5 {
                Biome::Isles
            } else if e > 0.5 {
                Biome::Reef
            } else {
                Biome::Depths
            }
        }
        Land::DarkWood => {
            if w > 0.56 {
                Biome::Spores
            } else if t < 0.42 {
                Biome::Glade
            } else {
                Biome::Canopy
            }
        }
        Land::RedAsh => {
            if lava(x, z) > 0.0 || w > 0.58 {
                Biome::Lava
            } else if e > 0.52 {
                Biome::Vents
            } else {
                Biome::Ashes
            }
        }
        Land::WhiteRealm => {
            if w > 0.61 {
                Biome::FrozenLake
            } else if e > 0.52 {
                Biome::Glacier
            } else {
                Biome::Snow
            }
        }
        Land::Obsidian => {
            if lake_of(Land::Obsidian, x + 7.0, z).max(lake_of(Land::Obsidian, x - 7.0, z)) > 0.0
                || w > 0.66
            {
                Biome::Oasis
            } else if e > 0.52 {
                Biome::Canyon
            } else {
                Biome::Dunes
            }
        }
        Land::Azure => {
            // District by district.
            let block = |v: f64| (v / CANAL.0).floor() * CANAL.0;
            match (noise(block(x) / 97.0, block(z) / 97.0, 61) * 100.0) as i32 {
                0..=42 => Biome::Quays,
                43..=58 => Biome::Gardens,
                _ => Biome::Works,
            }
        }
        Land::Abyss => {
            if lake_of(land, x, z) > 0.2 || w > 0.6 {
                Biome::BlackLake
            } else if t > 0.52 {
                Biome::Crystals
            } else {
                Biome::Galleries
            }
        }
        Land::Awakening => {
            if e > 0.55 {
                Biome::Rift
            } else if t > 0.5 {
                Biome::Bloom
            } else {
                Biome::Drift
            }
        }
    }
}

/// How much `(x, z)` (metres) is on a flow of lava of the Red Ash: 0 off it, 1 in its
/// middle. It is crusted over: warm to walk on, nothing worse.
pub fn lava(x: f64, z: f64) -> f64 {
    let n = noise(x / 46.0, z / 46.0, 63) * 0.75 + noise(x / 15.0, z / 15.0, 64) * 0.25;
    1.0 - smooth(0.012, 0.045, (n - 0.5).abs())
}

/// The region a point belongs to: the nearest one, measured against its size.
pub fn region_at(p: Point) -> PlaceId {
    REGIONS
        .iter()
        .min_by_key(|r| distance(p, r.center) * 1000 / r.radius.max(1))
        .map(|r| r.place)
        .expect("regions")
}

/// A wild creature, roaming in its region.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wild {
    pub id: u32,
    pub species: SpeciesId,
    pub level: u16,
    pub at: Point,
    pub place: PlaceId,
    /// Male, female or both: it keeps it when it is met.
    #[serde(default)]
    pub sex: Option<crate::creature::Sex>,
}

/// Something lying on the ground.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loot {
    pub id: u32,
    pub item: ItemId,
    pub count: u16,
    pub at: Point,
    pub place: PlaceId,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wild_lands_go_on_with_every_biome() {
        assert!(inside([150_000, -90_000]) && !in_valley([150_000, -90_000]));
        assert_eq!(biome(REGIONS[0].center), None);
        let mut seen = std::collections::BTreeSet::new();
        for i in -90..90 {
            for j in -90..140 {
                if let Some(b) = biome([i * 130, j * 130]) {
                    seen.insert(format!("{b:?}"));
                }
            }
        }
        assert_eq!(seen.len(), Biome::ALL.len(), "{seen:?}");
        assert_eq!(noise(3.3, 4.4, 1), noise(3.3, 4.4, 1));
    }

    #[test]
    fn every_region_is_inside_and_its_own_nearest() {
        for r in &REGIONS {
            assert!(inside(r.center));
            assert_eq!(region_at(r.center), r.place);
        }
        // Neighbouring places are near each other on the map.
        for p in &crate::data::PLACES {
            for n in p.neighbors {
                let d = distance(region(p.id).center, region(*n).center);
                assert!(d < 450, "{:?} → {n:?}: {d}", p.id);
            }
        }
    }
}
