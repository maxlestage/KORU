//! The open world: one continuous land where the eight places are regions. Positions are
//! in decimetres (`[x, z]`, x towards the east, z towards the north), whole numbers so
//! that the same taps always give the same game.

use serde::{Deserialize, Serialize};

use crate::data::{ItemId, PlaceId, SpeciesId};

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

/// The edges of the world.
pub const MIN: Point = [-560, -180];
pub const MAX: Point = [560, 1480];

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

pub fn inside(p: Point) -> bool {
    p[0] >= MIN[0] && p[0] <= MAX[0] && p[1] >= MIN[1] && p[1] <= MAX[1]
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
    pub level: u8,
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
