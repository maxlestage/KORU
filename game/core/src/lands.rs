//! The ten great lands of the world. The valley of the eight places and the country around
//! it are the first, the Vale of Origins; the nine others lie all around, each with its own
//! land, light, sub-zones, creatures, village, story and guardian. The world has no edge:
//! every point of it belongs to the nearest land (its border wavers a little), so that the
//! outer ones go on for ever.
//!
//! A land has its investigation, always the same way: its warden, in its village, says what
//! is wrong; two traces are to be observed; they lead to the guardian at its heart, which
//! the broken Weave torments; once calmed, the land breathes again and its legendary
//! creatures come out. Everything can be done in any order but the guardian, who waits for
//! the two traces. Nothing can be missed or lost. The words are in [`crate::atlas`].

use serde::{Deserialize, Serialize};

use crate::data::{Element, SpeciesId};
use crate::story;
use crate::world::{self, Biome, Point};

/// One of the ten great lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Land {
    /// Temperate valleys, meadows and rivers: where everything begins.
    Origins,
    /// Mountains, pines and thick mist.
    Mists,
    /// Islands, reefs and a sea that glows.
    Nereids,
    /// An ancient forest, spores and giant trees.
    DarkWood,
    /// A volcano, lava that cooled, plains of ash.
    RedAsh,
    /// Glaciers and frozen lakes.
    WhiteRealm,
    /// Dark dunes, canyons and glass.
    Obsidian,
    /// A city of canals and hanging gardens.
    Azure,
    /// Caverns, crystals and black lakes.
    Abyss,
    /// Where all the lands meet and bend: the heart of the Weave.
    Awakening,
}

/// What a land is made of.
pub struct LandDef {
    pub land: Land,
    /// Where it lies: the points nearest to it are its own (decimetres).
    pub center: Point,
    /// Where its guardian stands.
    pub heart: Point,
    /// The two traces to observe, before the guardian.
    pub traces: [Point; 2],
    /// The settlement where its warden lives.
    pub village: u32,
    /// Which of the 250 characters its warden looks like.
    pub warden: u16,
    /// Its guardian, and the forms it goes through in the battle.
    pub guardian: SpeciesId,
    pub forms: &'static [u8],
    /// The elements its ground favours in a battle: the first one everywhere, the second
    /// when its guardian changes form.
    pub terrain: [Element; 2],
}

/// The ten lands, the way they are told.
pub const LANDS: [LandDef; 10] = [
    LandDef {
        land: Land::Origins,
        center: [0, 650],
        heart: [1650, -650],
        traces: [[-1450, 300], [450, -1250]],
        village: story::BRUMEVAL,
        warden: 61,
        guardian: SpeciesId::AURALION,
        forms: &[0, 1],
        terrain: [Element::Plant, Element::Light],
    },
    LandDef {
        land: Land::Mists,
        center: [1200, 6400],
        heart: [1200, 6900],
        traces: [[350, 6250], [2150, 6300]],
        village: story::HAUTEPIERRE,
        warden: 140,
        guardian: SpeciesId::ALTERIAN,
        forms: &[0, 1],
        terrain: [Element::Air, Element::Lightning],
    },
    LandDef {
        land: Land::Nereids,
        center: [-5000, 2300],
        heart: [-5600, 2500],
        traces: [[-4400, 1500], [-4600, 3300]],
        village: story::PORT_KORU,
        warden: 97,
        guardian: SpeciesId::THALASSOR,
        forms: &[0, 1],
        terrain: [Element::Water, Element::Ice],
    },
    LandDef {
        land: Land::DarkWood,
        center: [-4200, -3800],
        heart: [-4700, -4300],
        traces: [[-3500, -4400], [-4600, -3200]],
        village: story::LICHENELLE,
        warden: 23,
        guardian: SpeciesId::SYLVARQUE,
        forms: &[0, 1],
        terrain: [Element::Plant, Element::Darkness],
    },
    LandDef {
        land: Land::RedAsh,
        center: [5800, 1500],
        heart: [6300, 1500],
        traces: [[5400, 2300], [5500, 700]],
        village: story::FORGEVAL,
        warden: 176,
        guardian: SpeciesId::CENDRAK,
        forms: &[0, 1, 2],
        terrain: [Element::Fire, Element::Stone],
    },
    LandDef {
        land: Land::WhiteRealm,
        center: [-3300, 9000],
        heart: [-3700, 9600],
        traces: [[-2500, 9300], [-4100, 8700]],
        village: story::NEVEA,
        warden: 205,
        guardian: SpeciesId::NIVELOR,
        forms: &[0, 1],
        terrain: [Element::Ice, Element::Light],
    },
    LandDef {
        land: Land::Obsidian,
        center: [5200, -3700],
        heart: [5800, -4200],
        traces: [[4500, -4300], [5700, -3100]],
        village: story::TESSALINE,
        warden: 68,
        guardian: SpeciesId::OBSIDRAKE,
        forms: &[0, 1],
        terrain: [Element::Stone, Element::Fire],
    },
    LandDef {
        land: Land::Azure,
        center: [600, -6000],
        heart: [600, -6900],
        traces: [[-300, -6300], [1500, -6300]],
        village: story::AZUREA,
        warden: 112,
        guardian: SpeciesId::MAGNOR,
        forms: &[1, 2],
        terrain: [Element::Lightning, Element::Stone],
    },
    LandDef {
        land: Land::Abyss,
        center: [6400, 7200],
        heart: [6900, 7700],
        traces: [[5700, 7700], [7000, 6700]],
        village: story::LUMEROCHE,
        warden: 158,
        guardian: SpeciesId::UMBRYSS,
        forms: &[0, 1, 2],
        terrain: [Element::Darkness, Element::Water],
    },
    LandDef {
        land: Land::Awakening,
        center: [2500, 14_000],
        heart: [2500, 14_900],
        traces: [[1600, 14_200], [3400, 14_200]],
        village: story::AUBETOILE,
        warden: 239,
        guardian: SpeciesId::ORIGINEA,
        forms: &[0, 1, 2],
        terrain: [Element::Fairy, Element::Light],
    },
];

impl Land {
    pub const ALL: [Land; 10] = [
        Land::Origins,
        Land::Mists,
        Land::Nereids,
        Land::DarkWood,
        Land::RedAsh,
        Land::WhiteRealm,
        Land::Obsidian,
        Land::Azure,
        Land::Abyss,
        Land::Awakening,
    ];

    pub fn def(self) -> &'static LandDef {
        &LANDS[self as usize]
    }

    /// The name the engines and the register know it by.
    pub fn key(self) -> &'static str {
        match self {
            Land::Origins => "origins",
            Land::Mists => "mists",
            Land::Nereids => "nereids",
            Land::DarkWood => "darkwood",
            Land::RedAsh => "redash",
            Land::WhiteRealm => "white",
            Land::Obsidian => "obsidian",
            Land::Azure => "azure",
            Land::Abyss => "abyss",
            Land::Awakening => "awakening",
        }
    }

    pub fn from_key(key: &str) -> Option<Land> {
        Land::ALL.into_iter().find(|l| l.key() == key)
    }

    /// The sub-zones of the land.
    pub fn biomes(self) -> impl Iterator<Item = Biome> {
        Biome::ALL.into_iter().filter(move |b| b.land() == self)
    }

    /// Whether a species lives there.
    pub fn is_home_of(self, species: SpeciesId) -> bool {
        crate::kin::kin(species).lands.contains(&self)
    }
}

/// How wide the lands blend into each other (decimetres).
const BLEND: f64 = 600.0;

/// How far a point (metres) is from each land, in decimetres, the borders wavering.
fn distances(x: f64, z: f64) -> [f64; 10] {
    let warp = |seed| (world::noise(x / 70.0, z / 70.0, seed) - 0.5) * 500.0;
    let (px, pz) = (x * 10.0 + warp(41), z * 10.0 + warp(42));
    std::array::from_fn(|i| {
        let c = LANDS[i].center;
        (px - f64::from(c[0])).hypot(pz - f64::from(c[1]))
    })
}

/// How much each land shapes the point `(x, z)` (metres): one of them everywhere but near
/// the borders, where they blend. They add up to 1.
pub fn weights(x: f64, z: f64) -> [f32; 10] {
    let d = distances(x, z);
    let near = d.iter().copied().fold(f64::MAX, f64::min);
    let w = d.map(|d| (1.0 - (d - near) / BLEND).max(0.0).powi(2));
    let total: f64 = w.iter().sum();
    w.map(|w| (w / total) as f32)
}

/// The land a point belongs to.
pub fn land_at(p: Point) -> Land {
    if world::in_valley(p) {
        return Land::Origins;
    }
    let d = distances(f64::from(p[0]) / 10.0, f64::from(p[1]) / 10.0);
    let i = (0..10)
        .min_by(|a, b| d[*a].total_cmp(&d[*b]))
        .expect("ten lands");
    Land::ALL[i]
}

/// A place of an investigation: the heart of a land, or one of its two traces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Site {
    Heart(Land),
    Trace(Land, u8),
}

impl Site {
    pub fn at(self) -> Point {
        match self {
            Site::Heart(l) => l.def().heart,
            Site::Trace(l, n) => l.def().traces[usize::from(n) % 2],
        }
    }

    pub fn land(self) -> Land {
        match self {
            Site::Heart(l) | Site::Trace(l, _) => l,
        }
    }
}

/// How far around a site the land is flat and dry (decimetres).
pub const SITE_RADIUS: i32 = 140;

/// Every site, land after land.
pub fn sites() -> impl Iterator<Item = Site> {
    Land::ALL
        .into_iter()
        .flat_map(|l| [Site::Heart(l), Site::Trace(l, 0), Site::Trace(l, 1)])
}

/// The sites within `range` decimetres of `p`.
pub fn sites_near(p: Point, range: i32) -> impl Iterator<Item = Site> {
    sites().filter(move |s| {
        let at = s.at();
        (at[0] - p[0]).abs() <= range
            && (at[1] - p[1]).abs() <= range
            && world::distance(at, p) <= range
    })
}

/// Where the player is in the investigation of a land they have set foot in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    /// Its warden told what is wrong.
    #[serde(default)]
    pub told: bool,
    /// The two traces observed.
    #[serde(default)]
    pub traces: [bool; 2],
    /// Its guardian is calm.
    #[serde(default)]
    pub calmed: bool,
    /// Its warden thanked the player: nothing left to do.
    #[serde(default)]
    pub thanked: bool,
}

impl Progress {
    /// The next thing to do there (`None`: all done).
    pub fn next(&self) -> Option<Step> {
        if !self.told && !self.calmed {
            Some(Step::Warden)
        } else if let Some(n) = self.traces.iter().position(|t| !t).filter(|_| !self.calmed) {
            Some(Step::Trace(n as u8))
        } else if !self.calmed {
            Some(Step::Guardian)
        } else if !self.thanked {
            Some(Step::Thanks)
        } else {
            None
        }
    }

    /// How many of the five steps are done.
    pub fn done(&self) -> u8 {
        [
            self.told || self.calmed,
            self.traces[0] || self.calmed,
            self.traces[1] || self.calmed,
            self.calmed,
            self.thanked,
        ]
        .into_iter()
        .map(u8::from)
        .sum()
    }
}

/// How many steps an investigation has.
pub const STEPS: u8 = 5;

/// A step of the investigation of a land.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Step {
    /// Listen to its warden.
    Warden,
    /// Observe a trace.
    Trace(u8),
    /// Calm its guardian.
    Guardian,
    /// Tell its warden.
    Thanks,
}

/// Where a step is done.
pub fn step_at(land: Land, step: Step) -> Point {
    match step {
        Step::Warden | Step::Thanks => warden(land).at,
        Step::Trace(n) => Site::Trace(land, n).at(),
        Step::Guardian => Site::Heart(land).at(),
    }
}

/// The warden of a land, in its village: apart from the doors, on the way in.
pub fn warden(land: Land) -> story::Npc {
    let d = land.def();
    let s = story::settlement(d.village).expect("every land has its village");
    // Facing the valley, a little off the middle: clear of the houses all around.
    let r = match s.kind {
        story::SettlementKind::Town => 160,
        _ => 75,
    };
    story::Npc {
        id: d.village * 16 + 13,
        at: [s.at[0] + r * 6 / 10, s.at[1] - r * 8 / 10],
        person: d.warden,
        role: story::Role::Warden(land),
        home: Some(d.village),
    }
}

/// The level of the wild creatures at `p`: higher the farther from the camp.
pub fn level_at(p: Point) -> u16 {
    let home = world::distance(p, world::REGIONS[0].center);
    (3.0 + f64::from(home) / 400.0).min(f64::from(crate::data::MAX_LEVEL) - 2.0) as u16
}

/// The guardian of a land, form after form: a little stronger than the creatures around,
/// and never far below the player's.
pub fn guardian_forms(land: Land, lead_level: u16) -> Vec<crate::Creature> {
    let d = land.def();
    let base = (level_at(d.heart) + 3).max(lead_level.saturating_sub(1));
    d.forms
        .iter()
        .zip(0u16..)
        .map(|(stage, i)| {
            let level = (base + i).min(crate::data::MAX_LEVEL);
            let mut c = crate::Creature::new(d.guardian, level);
            c.stage = *stage;
            c.sex = Some(crate::creature::Sex::of(d.guardian, 0.61));
            c.restore();
            c
        })
        .collect()
}

/// How much stronger the attacks of the element the ground favours are, on both sides.
pub const TERRAIN: f64 = 1.15;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ten_lands_are_told_in_order_each_with_three_sub_zones_or_more() {
        for (i, d) in LANDS.iter().enumerate() {
            assert_eq!(d.land, Land::ALL[i]);
            assert_eq!(Land::from_key(d.land.key()), Some(d.land));
            assert!(d.land.biomes().count() >= 3, "{:?}", d.land);
            assert_ne!(d.terrain[0], d.terrain[1]);
        }
    }

    #[test]
    fn everything_of_a_land_is_in_it_dry_and_apart_from_the_rest() {
        for d in &LANDS {
            assert_eq!(land_at(d.center), d.land);
            let village = story::settlement(d.village).unwrap();
            assert_eq!(land_at(village.at), d.land, "{:?}", d.land);
            let w = warden(d.land);
            assert!(!world::deep_water(w.at), "{:?}", d.land);
            assert!(
                story::buildings(&village)
                    .iter()
                    .all(|b| world::distance(b.at, w.at) > 25),
                "{:?}: the warden stands in a wall",
                d.land
            );
            for p in [d.heart, d.traces[0], d.traces[1]] {
                assert_eq!(land_at(p), d.land, "{:?} {p:?}", d.land);
                assert!(!world::deep_water(p) && !world::in_valley(p));
                assert!(
                    story::settlements_near(p, SITE_RADIUS + 60).is_empty(),
                    "{:?} {p:?}: {:?}",
                    d.land,
                    story::settlements_near(p, SITE_RADIUS + 60)
                );
            }
        }
        // Apart from each other, so that one button is never two things.
        let all: Vec<Site> = sites().collect();
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert!(
                    world::distance(a.at(), b.at()) > world::REACH * 2,
                    "{a:?} {b:?}"
                );
            }
        }
    }

    #[test]
    fn the_lands_share_the_whole_world_and_blend_at_their_borders() {
        let mut seen = std::collections::BTreeSet::new();
        for i in -30..=30 {
            for j in -30..=30 {
                let p = [i * 900, j * 900];
                seen.insert(land_at(p));
                let w = weights(f64::from(p[0]) / 10.0, f64::from(p[1]) / 10.0);
                assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-4);
            }
        }
        assert_eq!(seen.len(), 10);
        // Very far away too.
        assert!(
            world::inside([1_900_000, 0]) && land_at([1_900_000, 0]) == land_at([1_900_000, 0])
        );
        // No step at a border: two points next to each other are shaped nearly the same.
        for k in 0..4000 {
            let x = f64::from(k) * 0.5 - 1000.0;
            let (a, b) = (weights(x, 380.0), weights(x + 0.1, 380.0));
            for i in 0..10 {
                assert!((a[i] - b[i]).abs() < 0.02, "{x}");
            }
        }
    }

    #[test]
    fn every_land_has_its_own_creatures_and_every_species_a_land() {
        for land in Land::ALL {
            let natives: Vec<_> = SpeciesId::ALL
                .into_iter()
                .filter(|s| land.is_home_of(*s))
                .collect();
            let legends = natives
                .iter()
                .filter(|s| s.def().rarity == crate::data::Rarity::Legendary)
                .count();
            assert!(natives.len() - legends >= 14, "{land:?}: {}", natives.len());
            assert!(legends >= 1, "{land:?}");
        }
        for s in SpeciesId::ALL {
            assert_eq!(
                Land::ALL.into_iter().any(|l| l.is_home_of(s)),
                s != SpeciesId::COMPANION,
                "{s:?}"
            );
        }
    }

    #[test]
    fn an_investigation_goes_step_by_step() {
        let mut p = Progress::default();
        let mut steps = Vec::new();
        while let Some(s) = p.next() {
            assert_eq!(usize::from(p.done()), steps.len());
            steps.push(s);
            match s {
                Step::Warden => p.told = true,
                Step::Trace(n) => p.traces[usize::from(n)] = true,
                Step::Guardian => p.calmed = true,
                Step::Thanks => p.thanked = true,
            }
        }
        assert_eq!(steps.len(), usize::from(STEPS));
        assert_eq!(p.done(), STEPS);
    }
}
