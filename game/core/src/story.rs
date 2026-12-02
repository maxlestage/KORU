//! The story of KORU, and the people of the world.
//!
//! The Great Koru, the old fern at the heart of the valley, is wilting: its fronds no
//! longer unfurl and the creatures grow restless. Mamie Aroha, who keeps the camp, sends
//! the player out to meet the people of the land — Tama the miller in the village of
//! Brumeval, Lila the map-maker in her house on the hill, Captain Rongo in the town of
//! Port-Koru, Hine the healer in the village of Pierrefeu and the Keeper in his hut above
//! the summit — to learn how to wake it again. Seven chapters, each one asking for
//! something the player does anyway (a friend, a place, a level, an evolution), each with
//! a reward. Nothing can be missed or lost.
//!
//! The world is lived in: a town, villages, and houses alone in the wild lands (more and
//! more of them, found far away), each with its people. Everything here is fixed or
//! derived from positions: the same world for every player, and nothing to save but the
//! chapter reached.

use serde::{Deserialize, Serialize};

use crate::data::{ItemId, PlaceId};
use crate::world::{self, Point};

/// What kind of place people live in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettlementKind {
    Town,
    Village,
    House,
}

/// A place where people live: its number (its name), what it is, where, how big.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Settlement {
    pub index: u32,
    pub kind: SettlementKind,
    pub at: Point,
    /// Decimetres around `at` that it takes up (the land is flat there).
    pub radius: i32,
}

/// The settlements of the story; houses alone in the wild lands come after them.
pub const BRUMEVAL: u32 = 0;
pub const LILA_HOUSE: u32 = 1;
pub const PORT_KORU: u32 = 2;
pub const PIERREFEU: u32 = 3;
pub const KEEPER_HUT: u32 = 4;
/// Settlements numbered from here on are houses alone in the wild lands.
pub const FIRST_HOUSE: u32 = 16;

const FIXED: [Settlement; 5] = [
    Settlement {
        index: BRUMEVAL,
        kind: SettlementKind::Village,
        at: [-1500, -700],
        radius: 260,
    },
    Settlement {
        index: LILA_HOUSE,
        kind: SettlementKind::House,
        at: [1300, 650],
        radius: 110,
    },
    Settlement {
        index: PORT_KORU,
        kind: SettlementKind::Town,
        at: [-2800, 2100],
        radius: 520,
    },
    Settlement {
        index: PIERREFEU,
        kind: SettlementKind::Village,
        at: [700, 2800],
        radius: 260,
    },
    Settlement {
        index: KEEPER_HUT,
        kind: SettlementKind::House,
        at: [150, 1820],
        radius: 110,
    },
];

/// The size of the cells of the wild lands that may hold a house alone.
const CELL: i32 = 5200;

fn hash(a: i64, b: i64, seed: u64) -> u64 {
    let mut x = (a as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (b as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
        ^ seed.wrapping_mul(0x1656_67b1_9e37_79f9);
    x ^= x >> 31;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 29;
    x
}

/// The house alone in a cell of the wild lands, if there is one: about one cell in three.
fn cell_house(cx: i32, cz: i32) -> Option<Settlement> {
    let h = hash(i64::from(cx), i64::from(cz), 77);
    if !h.is_multiple_of(3) {
        return None;
    }
    let off = |s: u32| ((h >> s) % (CELL as u64 - 1600)) as i32 + 800;
    let at = [cx * CELL + off(8), cz * CELL + off(24)];
    // Not in the valley, nor next to the places of the story.
    if world::in_valley(at) || !world::inside(at) {
        return None;
    }
    if FIXED
        .iter()
        .any(|s| world::distance(s.at, at) < s.radius + 900)
    {
        return None;
    }
    if world::distance(at, world::region(PlaceId::Camp).center) < 2600 {
        return None;
    }
    // One number per cell: no two houses share one.
    let index = FIRST_HOUSE + ((cx + 2048) as u32 & 4095) * 4096 + ((cz + 2048) as u32 & 4095);
    Some(Settlement {
        index,
        kind: SettlementKind::House,
        at,
        radius: 110,
    })
}

/// Every settlement within `range` decimetres of `p`.
pub fn settlements_near(p: Point, range: i32) -> Vec<Settlement> {
    let mut out: Vec<Settlement> = FIXED
        .iter()
        .filter(|s| world::distance(s.at, p) <= range + s.radius)
        .copied()
        .collect();
    let (x0, x1) = (
        (p[0] - range).div_euclid(CELL),
        (p[0] + range).div_euclid(CELL),
    );
    let (z0, z1) = (
        (p[1] - range).div_euclid(CELL),
        (p[1] + range).div_euclid(CELL),
    );
    for cx in x0..=x1 {
        for cz in z0..=z1 {
            if let Some(s) = cell_house(cx, cz)
                && world::distance(s.at, p) <= range + s.radius
            {
                out.push(s);
            }
        }
    }
    out
}

/// The settlement `p` stands in, if any.
pub fn settlement_at(p: Point) -> Option<Settlement> {
    settlements_near(p, 0).into_iter().next()
}

/// A settlement of the story by its number.
pub fn settlement(index: u32) -> Option<Settlement> {
    FIXED.iter().find(|s| s.index == index).copied()
}

/// What a building is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum BuildingKind {
    /// A house; its style (walls, roof) from 0 to 7.
    House(u8),
    /// A bigger house: the town hall, the inn.
    Hall,
    Well,
    Fountain,
    /// A market stall; its awning colour from 0 to 3.
    Stall(u8),
    /// The lighthouse of the port.
    Tower,
}

/// A building: what, where (decimetres), and which way its door looks (degrees, 0 is −Z).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Building {
    pub kind: BuildingKind,
    pub at: Point,
    pub yaw: i32,
}

/// The buildings of a settlement: always the same ones. Doors face the middle.
pub fn buildings(s: &Settlement) -> Vec<Building> {
    let h = |k: u64| hash(i64::from(s.index), k as i64, 5);
    let facing = |at: Point| {
        let (dx, dz) = (s.at[0] - at[0], s.at[1] - at[1]);
        if dx == 0 && dz == 0 {
            0
        } else {
            ((-f64::from(dx)).atan2(-f64::from(dz)).to_degrees().round() as i32).rem_euclid(360)
        }
    };
    let ring = |count: usize, radius: i32, from: f64, k: u64| -> Vec<Point> {
        (0..count)
            .map(|i| {
                let jitter = (h(k + i as u64) % 100) as f64 / 100.0 - 0.5;
                let a = from + (i as f64 + jitter * 0.35) / count as f64 * std::f64::consts::TAU;
                let r = f64::from(radius) * (0.92 + (h(k + 50 + i as u64) % 16) as f64 / 100.0);
                [
                    s.at[0] + (a.sin() * r).round() as i32,
                    s.at[1] + (a.cos() * r).round() as i32,
                ]
            })
            .collect()
    };
    let style = |k: u64| (h(k) % 8) as u8;
    let mut out = Vec::new();
    match s.kind {
        SettlementKind::House => {
            out.push(Building {
                kind: BuildingKind::House(style(1)),
                at: s.at,
                yaw: (h(2) % 360) as i32,
            });
        }
        SettlementKind::Village => {
            out.push(Building {
                kind: BuildingKind::Well,
                at: s.at,
                yaw: 0,
            });
            for (i, at) in ring(7, 170, 0.3, 10).into_iter().enumerate() {
                out.push(Building {
                    kind: BuildingKind::House(style(20 + i as u64)),
                    at,
                    yaw: facing(at),
                });
            }
        }
        SettlementKind::Town => {
            out.push(Building {
                kind: BuildingKind::Fountain,
                at: s.at,
                yaw: 0,
            });
            for (i, at) in ring(4, 95, 0.4, 30).into_iter().enumerate() {
                out.push(Building {
                    kind: BuildingKind::Stall(i as u8 % 4),
                    at,
                    yaw: facing(at),
                });
            }
            for (i, at) in ring(8, 230, 0.0, 40).into_iter().enumerate() {
                out.push(Building {
                    kind: if i % 4 == 0 {
                        BuildingKind::Hall
                    } else {
                        BuildingKind::House(style(60 + i as u64))
                    },
                    at,
                    yaw: facing(at),
                });
            }
            for (i, at) in ring(13, 390, 0.2, 80).into_iter().enumerate() {
                out.push(Building {
                    kind: BuildingKind::House(style(120 + i as u64)),
                    at,
                    yaw: facing(at),
                });
            }
            out.push(Building {
                kind: BuildingKind::Tower,
                at: [s.at[0] - 470, s.at[1] + 120],
                yaw: 0,
            });
        }
    }
    out
}

/// The people of the story.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Speaker {
    /// Mamie Aroha keeps the camp.
    Aroha,
    /// Tama, the miller of Brumeval.
    Tama,
    /// Lila, the map-maker, in her house on the hill.
    Lila,
    /// Captain Rongo, at the port of Port-Koru.
    Rongo,
    /// Hine, the healer of Pierrefeu.
    Hine,
    /// The Keeper, in his hut above the summit.
    Keeper,
}

impl Speaker {
    /// Which of the 250 characters each one looks like.
    pub fn person(self) -> u16 {
        match self {
            Speaker::Aroha => 34,
            Speaker::Tama => 17,
            Speaker::Lila => 52,
            Speaker::Rongo => 3,
            Speaker::Hine => 88,
            Speaker::Keeper => 129,
        }
    }
}

/// What someone is to the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Story(Speaker),
    /// Someone who lives there: a name (0 to 15) and something to say.
    Villager {
        name: u8,
        seed: u8,
    },
}

/// Someone of the world: a number, where they stand, which of the 250 characters they
/// look like, and who they are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Npc {
    pub id: u32,
    pub at: Point,
    pub person: u16,
    pub role: Role,
    /// The settlement they live in (`None`: the camp).
    pub home: Option<u32>,
}

fn speaker_of(index: u32) -> Option<Speaker> {
    match index {
        BRUMEVAL => Some(Speaker::Tama),
        LILA_HOUSE => Some(Speaker::Lila),
        PORT_KORU => Some(Speaker::Rongo),
        PIERREFEU => Some(Speaker::Hine),
        KEEPER_HUT => Some(Speaker::Keeper),
        _ => None,
    }
}

/// The people of a settlement, standing in front of the buildings.
pub fn residents(s: &Settlement) -> Vec<Npc> {
    let h = |k: u64| hash(i64::from(s.index), k as i64, 9);
    let houses: Vec<Building> = buildings(s)
        .into_iter()
        .filter(|b| matches!(b.kind, BuildingKind::House(_) | BuildingKind::Hall))
        .collect();
    let count = match s.kind {
        SettlementKind::Town => 8,
        SettlementKind::Village => 4,
        SettlementKind::House => 1,
    };
    let story = speaker_of(s.index);
    (0..count)
        .map(|i| {
            let b = houses[i % houses.len()];
            // A few steps in front of the door.
            let a = f64::from(b.yaw).to_radians();
            let step = 55.0 + (h(i as u64) % 30) as f64;
            let at = [
                b.at[0] - (a.sin() * step).round() as i32 + (h(100 + i as u64) % 30) as i32 - 15,
                b.at[1] - (a.cos() * step).round() as i32,
            ];
            let role = match (i, story) {
                (0, Some(sp)) => Role::Story(sp),
                _ => Role::Villager {
                    name: (h(200 + i as u64) % 16) as u8,
                    seed: (h(300 + i as u64) % 251) as u8,
                },
            };
            let person = match role {
                Role::Story(sp) => sp.person(),
                Role::Villager { .. } => (h(400 + i as u64) % 250) as u16,
            };
            Npc {
                id: s.index * 16 + i as u32 + 1,
                at,
                person,
                role,
                home: Some(s.index),
            }
        })
        .collect()
}

/// Mamie Aroha, at the camp.
pub fn aroha() -> Npc {
    let c = world::region(PlaceId::Camp).center;
    Npc {
        id: 0,
        at: [c[0] - 45, c[1] + 25],
        person: Speaker::Aroha.person(),
        role: Role::Story(Speaker::Aroha),
        home: None,
    }
}

/// Everyone within `range` decimetres of `p`, nearest first.
pub fn npcs_near(p: Point, range: i32) -> Vec<Npc> {
    let mut out: Vec<Npc> = settlements_near(p, range)
        .iter()
        .flat_map(residents)
        .chain(std::iter::once(aroha()))
        .filter(|n| world::distance(n.at, p) <= range)
        .collect();
    out.sort_by_key(|n| world::distance(n.at, p));
    out
}

/// What a chapter asks before its speaker can help.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Nothing,
    /// A creature of water in the team.
    WaterFriend,
    Visited(PlaceId),
    /// The creature in front at this level or more.
    LeadLevel(u8),
    /// This many species befriended.
    Species(usize),
    /// A creature of the team has evolved.
    Evolved,
}

pub struct Chapter {
    pub speaker: Speaker,
    pub need: Need,
    pub reward: &'static [(ItemId, u16)],
}

/// The chapters, in order.
pub const CHAPTERS: [Chapter; 7] = [
    Chapter {
        speaker: Speaker::Aroha,
        need: Need::Nothing,
        reward: &[(ItemId::Tea, 2)],
    },
    Chapter {
        speaker: Speaker::Tama,
        need: Need::WaterFriend,
        reward: &[(ItemId::SweetBerry, 3)],
    },
    Chapter {
        speaker: Speaker::Lila,
        need: Need::Visited(PlaceId::Lake),
        reward: &[(ItemId::AwakeningSeed, 1)],
    },
    Chapter {
        speaker: Speaker::Rongo,
        need: Need::LeadLevel(8),
        reward: &[(ItemId::GreatTea, 1)],
    },
    Chapter {
        speaker: Speaker::Hine,
        need: Need::Species(6),
        reward: &[(ItemId::SpicyBerry, 3)],
    },
    Chapter {
        speaker: Speaker::Keeper,
        need: Need::Evolved,
        reward: &[(ItemId::AwakeningSeed, 2)],
    },
    Chapter {
        speaker: Speaker::Aroha,
        need: Need::Nothing,
        reward: &[(ItemId::GreatTea, 2), (ItemId::AwakeningSeed, 1)],
    },
];

/// Where the player is in the story.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Story {
    /// The chapter to play (all done at [`CHAPTERS`]`.len()`).
    pub chapter: u8,
    /// How many times the player has chatted with people: what they say changes.
    pub chats: u32,
}

impl Story {
    /// The chapter to play, if the story is not over.
    pub fn current(&self) -> Option<&'static Chapter> {
        CHAPTERS.get(usize::from(self.chapter))
    }

    pub fn done(&self) -> bool {
        usize::from(self.chapter) >= CHAPTERS.len()
    }
}

/// What someone says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Line {
    /// The speaker of a chapter: what they need first.
    Ask(u8),
    /// The speaker of a chapter, once it is there: thanks, and what comes next.
    Thanks(u8),
    /// A person of the story, outside their chapter.
    Chat(Speaker),
    /// Someone who lives there: one of their sayings.
    Villager(u8),
}

/// Where someone of the story waits for the player.
pub fn speaker_at(sp: Speaker) -> Point {
    if sp == Speaker::Aroha {
        return aroha().at;
    }
    FIXED
        .iter()
        .flat_map(residents)
        .find(|n| n.role == Role::Story(sp))
        .map_or([0, 0], |n| n.at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_world_is_lived_in_and_everyone_of_the_story_has_a_home() {
        // A town, villages, houses alone: and people in each.
        let port = settlement(PORT_KORU).unwrap();
        assert!(buildings(&port).len() > 20);
        assert_eq!(residents(&port).len(), 8);
        let village = settlement(BRUMEVAL).unwrap();
        assert!(buildings(&village).len() >= 8);
        for sp in [
            Speaker::Tama,
            Speaker::Lila,
            Speaker::Rongo,
            Speaker::Hine,
            Speaker::Keeper,
        ] {
            let at = speaker_at(sp);
            let near = npcs_near(at, 50);
            assert!(near.iter().any(|n| n.role == Role::Story(sp)), "{sp:?}");
        }
        // Far in the wild lands, houses alone: always the same ones.
        let far = settlements_near([40_000, -30_000], 30_000);
        assert!(far.iter().filter(|s| s.index >= FIRST_HOUSE).count() >= 3);
        assert_eq!(far, settlements_near([40_000, -30_000], 30_000));
        // Nobody lives in the valley but Mamie Aroha.
        for s in settlements_near([0, 600], 3000) {
            assert!(!world::in_valley(s.at), "{s:?}");
        }
        // Every one of them has a number of their own.
        let mut ids: Vec<u32> = npcs_near([0, 0], 60_000).iter().map(|n| n.id).collect();
        let all = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all);
    }
}
