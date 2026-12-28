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
    /// An arena: three challengers, and a champion to beat last.
    Arena,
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
/// The first arena, just east of the valley.
pub const FIRST_ARENA: u32 = 5;
/// Settlements numbered from here on are houses alone in the wild lands.
pub const FIRST_HOUSE: u32 = 16;

const FIXED: [Settlement; 6] = [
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
    Settlement {
        index: FIRST_ARENA,
        kind: SettlementKind::Arena,
        at: [950, 150],
        radius: 180,
    },
];

/// Arenas of the wild lands are numbered from here on.
pub const WILD_ARENAS: u32 = FIRST_HOUSE + 4096 * 4096;

/// The arena in a cell of the wild lands, if there is one: about one cell in four, where
/// no house stands.
fn cell_arena(cx: i32, cz: i32) -> Option<Settlement> {
    let h = hash(i64::from(cx), i64::from(cz), 91);
    if h % 4 != 1 || cell_house(cx, cz).is_some() {
        return None;
    }
    let off = |s: u32| ((h >> s) % (CELL as u64 - 1600)) as i32 + 800;
    let at = [cx * CELL + off(8), cz * CELL + off(24)];
    if world::in_valley(at) || !world::inside(at) {
        return None;
    }
    if !matches!(
        world::biome(at),
        Some(world::Biome::Plains | world::Biome::Forest | world::Biome::Hills)
    ) {
        return None;
    }
    if FIXED
        .iter()
        .any(|s| world::distance(s.at, at) < s.radius + 900)
    {
        return None;
    }
    let index = WILD_ARENAS + ((cx + 2048) as u32 & 4095) * 4096 + ((cz + 2048) as u32 & 4095);
    Some(Settlement {
        index,
        kind: SettlementKind::Arena,
        at,
        radius: 180,
    })
}

/// The element of an arena: its challengers and its champion are of it.
pub fn arena_element(index: u32) -> crate::data::Element {
    use crate::data::Element;
    if index == FIRST_ARENA {
        return Element::Fire;
    }
    Element::ALL[(hash(i64::from(index), 0, 13) % Element::ALL.len() as u64) as usize]
}

/// The rank of someone of an arena: 0 to 2 for the challengers, [`ARENA_CHAMPION`] for
/// the champion. None for everyone else.
pub fn arena_rank(npc: &Npc) -> Option<u8> {
    let r = npc.id % 16;
    (npc.home.is_some() && (9..=12).contains(&r)).then(|| (r - 9) as u8)
}

/// The rank of the champion of an arena.
pub const ARENA_CHAMPION: u8 = 3;

/// The numbers of the three challengers of the arena of the champion `id`.
pub fn arena_challengers(champion: u32) -> [u32; 3] {
    let base = champion - u32::from(ARENA_CHAMPION);
    [base, base + 1, base + 2]
}

/// The creatures of someone of an arena: of its element, a little stronger at each rank,
/// the champion's four with a rare one last. Never weaker than the arena's own level
/// (higher far from the camp), and close to the player's.
pub fn arena_team(npc: &Npc, lead_level: u16) -> Vec<crate::Creature> {
    use crate::data::{Rarity, SpeciesId};
    let rank = arena_rank(npc).unwrap_or(0);
    let home = npc.home.unwrap_or(FIRST_ARENA);
    let element = arena_element(home);
    let from_camp = f64::from(world::distance(npc.at, world::region(PlaceId::Camp).center)) / 10.0;
    let floor = (4.0 + from_camp / 40.0).min(f64::from(crate::data::MAX_LEVEL)) as u16;
    let base = floor.max(lead_level.saturating_sub(1));
    let of = |rarities: &[Rarity]| -> Vec<SpeciesId> {
        SpeciesId::ALL
            .into_iter()
            .filter(|s| {
                let d = s.def();
                (d.element == element || d.second == Some(element)) && rarities.contains(&d.rarity)
            })
            .collect()
    };
    let common = of(&[Rarity::Common, Rarity::Uncommon]);
    let rare = of(&[Rarity::Rare]);
    let count = if rank == ARENA_CHAMPION {
        4
    } else {
        2 + usize::from(rank.min(1))
    };
    (0..count)
        .map(|k| {
            let ace = rank == ARENA_CHAMPION && k + 1 == count && !rare.is_empty();
            let list = if ace || common.is_empty() {
                &rare
            } else {
                &common
            };
            let list = if list.is_empty() { &common } else { list };
            let pick = hash(i64::from(npc.id), k as i64, 31) % list.len().max(1) as u64;
            let species = list
                .get(pick as usize)
                .copied()
                .unwrap_or(SpeciesId::CENDRIL);
            let level =
                (base + u16::from(rank) + k as u16 + if rank == ARENA_CHAMPION { 2 } else { 0 })
                    .clamp(2, crate::data::MAX_LEVEL);
            let mut c = crate::Creature::new(species, level);
            c.stage = u8::from(level >= 18) + u8::from(level >= 36);
            c.restore();
            c
        })
        .collect()
}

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
            for s in [cell_house(cx, cz), cell_arena(cx, cz)]
                .into_iter()
                .flatten()
            {
                if world::distance(s.at, p) <= range + s.radius {
                    out.push(s);
                }
            }
        }
    }
    out
}

/// The villages and towns, where people ask for favours and challenge to duels.
pub fn villages() -> impl Iterator<Item = Settlement> {
    FIXED
        .into_iter()
        .filter(|s| matches!(s.kind, SettlementKind::Town | SettlementKind::Village))
}

/// The settlement `p` stands in, if any.
pub fn settlement_at(p: Point) -> Option<Settlement> {
    settlements_near(p, 0).into_iter().next()
}

/// A settlement of the story by its number.
pub fn settlement(index: u32) -> Option<Settlement> {
    if (FIRST_HOUSE..WILD_ARENAS).contains(&index) {
        // A house alone: its cell, from its number.
        let k = index - FIRST_HOUSE;
        let (cx, cz) = ((k / 4096) as i32 - 2048, (k % 4096) as i32 - 2048);
        return cell_house(cx, cz).filter(|s| s.index == index);
    }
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
    /// An arena: a round floor, a low wall, pillars and flags; its colour from its element.
    Arena(u8),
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
        SettlementKind::Arena => {
            let element = arena_element(s.index);
            let colour = crate::data::Element::ALL
                .iter()
                .position(|e| *e == element)
                .unwrap_or(0) as u8;
            out.push(Building {
                kind: BuildingKind::Arena(colour),
                at: s.at,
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
    /// Kaï, Mamie Aroha's grandson: the rival, who wants to wake the Great Koru first.
    Kai,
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
            Speaker::Kai => 121,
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
    if s.kind == SettlementKind::Arena {
        // Three challengers around the floor, the champion at the back, all facing the
        // way in (the south).
        let spots = [[-70, -40], [70, -40], [0, 20], [0, 90]];
        return spots
            .iter()
            .enumerate()
            .map(|(i, d)| Npc {
                id: s.index * 16 + 9 + i as u32,
                at: [s.at[0] + d[0], s.at[1] + d[1]],
                person: (h(400 + i as u64) % 250) as u16,
                // Four different names.
                role: Role::Villager {
                    name: ((h(200) + i as u64 * 5) % 16) as u8,
                    seed: (h(300 + i as u64) % 251) as u8,
                },
                home: Some(s.index),
            })
            .collect();
    }
    let houses: Vec<Building> = buildings(s)
        .into_iter()
        .filter(|b| matches!(b.kind, BuildingKind::House(_) | BuildingKind::Hall))
        .collect();
    let count = match s.kind {
        SettlementKind::Town => 8,
        SettlementKind::Village => 4,
        SettlementKind::House | SettlementKind::Arena => 1,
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

/// Whether someone sells and buys things: in every village and town, the second person
/// in front of the houses.
pub fn is_merchant(npc: &Npc) -> bool {
    npc.home.is_some() && npc.id % 16 == 2 && matches!(npc.role, Role::Villager { .. })
}

/// Whether someone asks the player for a favour: the third person in front of the
/// houses of every village and town, and someone in one house alone in two.
pub fn gives_favor(npc: &Npc) -> bool {
    match npc.role {
        // One house alone in two: far from the merchants, they need a hand too.
        Role::Villager { seed, .. } if lives_alone(npc) => seed % 2 == 0,
        Role::Villager { .. } => npc.home.is_some() && npc.id % 16 == 3,
        Role::Story(_) => false,
    }
}

/// Whether someone lives in a house alone in the wild lands, far from the villages.
pub fn lives_alone(npc: &Npc) -> bool {
    npc.home
        .is_some_and(|h| (FIRST_HOUSE..WILD_ARENAS).contains(&h))
}

/// Whether someone challenges the player to a duel: the fourth person.
/// Which words someone uses, among a few: the same person always says it the same way.
pub fn voice(npc: &Npc) -> u8 {
    (npc.id >> 4) as u8
}

pub fn is_duelist(npc: &Npc) -> bool {
    npc.home.is_some() && npc.id % 16 == 4 && matches!(npc.role, Role::Villager { .. })
}

/// What someone who asks a favour needs: two or three of something.
pub fn favor(npc: &Npc) -> (crate::data::ItemId, u16) {
    favor_round(npc, 0)
}

/// What someone needs for their favour after `done` favours already: something else each
/// time, two or three of it.
pub fn favor_round(npc: &Npc, done: u16) -> (crate::data::ItemId, u16) {
    use crate::data::ItemId;
    let seed = match npc.role {
        Role::Villager { seed, .. } => seed,
        Role::Story(_) => 0,
    };
    let items = [
        ItemId::SweetBerry,
        ItemId::SourBerry,
        ItemId::SpicyBerry,
        ItemId::Tea,
    ];
    let k = usize::from(seed) + usize::from(done);
    (
        items[k % 4],
        2 + ((u16::from(seed) / 4 + done.wrapping_mul(3)) % 2),
    )
}

/// The creatures of someone who challenges the player: two or three, common ones, of
/// about the player's level.
pub fn duel_team(npc: &Npc, level: u16) -> Vec<crate::Creature> {
    use crate::data::{Rarity, SpeciesId};
    let common: Vec<SpeciesId> = SpeciesId::ALL
        .into_iter()
        .filter(|s| matches!(s.def().rarity, Rarity::Common | Rarity::Uncommon))
        .collect();
    let count = 2 + (npc.id / 16 % 2) as usize;
    (0..count)
        .map(|k| {
            let pick = hash(i64::from(npc.id), k as i64, 23) % common.len() as u64;
            let level = (level + k as u16)
                .saturating_sub(2)
                .clamp(2, crate::data::MAX_LEVEL);
            let mut c = crate::Creature::new(common[pick as usize], level);
            c.stage = u8::from(level >= 20) + u8::from(level >= 40);
            c.restore();
            c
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

/// Where the bike, the motorbike and the quad wait to be found: by the path to the
/// meadow, at the entrance of Brumeval, and on the way into Pierrefeu.
pub fn parked(mount: crate::data::Mount) -> Option<Point> {
    use crate::data::Mount;
    let before = |index: u32, towards: Point| {
        let s = settlement(index)?;
        let (dx, dz) = (
            f64::from(towards[0] - s.at[0]),
            f64::from(towards[1] - s.at[1]),
        );
        let len = dx.hypot(dz).max(1.0);
        let r = f64::from(s.radius + 60);
        Some([
            s.at[0] + (dx / len * r).round() as i32,
            s.at[1] + (dz / len * r).round() as i32,
        ])
    };
    match mount {
        Mount::Horse => None,
        Mount::Bike => Some([45, 290]),
        Mount::Motorbike => before(BRUMEVAL, [0, 0]),
        Mount::Quad => before(PIERREFEU, [0, 1300]),
    }
}

/// Travellers walk the whole world, about one every [`TRAVEL_CELL`] decimetres.
pub const TRAVEL_CELL: i32 = 450;

/// The numbers of travellers start here (those of the settlements are far smaller).
pub const TRAVELLERS: u32 = 1 << 30;

/// The traveller of a cell of the world, if any: one cell in two has one, never in deep
/// water, in a settlement or right by the camp.
fn traveller(cx: i32, cz: i32) -> Option<Npc> {
    let h = hash(i64::from(cx), i64::from(cz), 131);
    if !h.is_multiple_of(2) {
        return None;
    }
    let off = |s: u32| ((h >> s) % (TRAVEL_CELL as u64 - 100)) as i32 + 50;
    let at = [cx * TRAVEL_CELL + off(8), cz * TRAVEL_CELL + off(24)];
    let camp = world::region(PlaceId::Camp).center;
    if world::deep_water(at)
        || world::distance(at, camp) < 600
        || !world::inside(at)
        || settlement_at(at).is_some()
    {
        return None;
    }
    let id =
        TRAVELLERS + ((cx + 16_384) as u32 & 0x7fff) * 0x8000 + ((cz + 16_384) as u32 & 0x7fff);
    Some(Npc {
        id,
        at,
        person: ((h >> 40) % 250) as u16,
        role: Role::Villager {
            name: ((h >> 48) % 16) as u8,
            seed: ((h >> 52) % 251) as u8,
        },
        home: None,
    })
}

/// Everyone within `range` decimetres of `p`, nearest first.
pub fn npcs_near(p: Point, range: i32) -> Vec<Npc> {
    let cells = |a: i32| (a - range).div_euclid(TRAVEL_CELL)..=(a + range).div_euclid(TRAVEL_CELL);
    let travellers = cells(p[0]).flat_map(|cx| cells(p[1]).filter_map(move |cz| traveller(cx, cz)));
    let mut out: Vec<Npc> = settlements_near(p, range)
        .iter()
        .flat_map(residents)
        .chain(std::iter::once(aroha()))
        .chain(travellers)
        .filter(|n| world::distance(n.at, p) <= range)
        .collect();
    out.sort_by_key(|n| world::distance(n.at, p));
    out
}

/// The people within `range` of `p` at this point of the story, Kaï included, nearest first.
pub fn people_near(p: Point, range: i32, chapter: u8) -> Vec<Npc> {
    let mut out = npcs_near(p, range);
    if let Some(kai) = rival(chapter).filter(|k| world::distance(k.at, p) <= range) {
        out.push(kai);
        out.sort_by_key(|n| world::distance(n.at, p));
    }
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
    /// Beat the rival in battle (his `n`-th team).
    Rival(u8),
}

pub struct Chapter {
    pub speaker: Speaker,
    pub need: Need,
    pub reward: &'static [(ItemId, u16)],
}

/// Where the Great Koru grows: by the camp, ahead on the right of the path to the meadow.
pub const GREAT_KORU: Point = [50, 100];

/// The chapters, in order.
pub const CHAPTERS: [Chapter; 11] = [
    Chapter {
        speaker: Speaker::Aroha,
        need: Need::Nothing,
        reward: &[(ItemId::Tea, 2)],
    },
    Chapter {
        speaker: Speaker::Kai,
        need: Need::Rival(0),
        reward: &[(ItemId::SweetBerry, 2)],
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
        speaker: Speaker::Kai,
        need: Need::Rival(1),
        reward: &[(ItemId::Tea, 2)],
    },
    Chapter {
        speaker: Speaker::Rongo,
        need: Need::LeadLevel(12),
        reward: &[(ItemId::GreatTea, 1)],
    },
    Chapter {
        speaker: Speaker::Hine,
        need: Need::Species(8),
        reward: &[(ItemId::SpicyBerry, 3)],
    },
    Chapter {
        speaker: Speaker::Kai,
        need: Need::Rival(2),
        reward: &[(ItemId::AwakeningSeed, 1)],
    },
    Chapter {
        speaker: Speaker::Keeper,
        need: Need::Evolved,
        reward: &[(ItemId::AwakeningSeed, 2)],
    },
    Chapter {
        speaker: Speaker::Kai,
        need: Need::Rival(3),
        reward: &[(ItemId::GreatTea, 2)],
    },
    Chapter {
        speaker: Speaker::Aroha,
        need: Need::Nothing,
        reward: &[(ItemId::GreatTea, 2), (ItemId::AwakeningSeed, 2)],
    },
];

/// The chapters of the first version of the story, and where each one is now.
const OLD_CHAPTERS: [u8; 8] = [0, 2, 3, 5, 6, 8, 10, 11];

/// Kaï's teams, one per battle: species and level, stronger every time.
///
/// The first time, he picks a creature that `lead` (the element of the player's creature
/// in front) is strong against: a first battle is to be won.
pub fn rival_team(n: u8, lead: crate::data::Element) -> Vec<crate::Creature> {
    use crate::data::{Effect, Element, Rarity, SpeciesId, effectiveness};
    let pick = |e: Element, second: Option<Element>, rarity: Rarity, skip: usize| {
        SpeciesId::ALL
            .into_iter()
            .filter(|s| {
                let d = s.def();
                d.element == e && (second.is_none() || d.second == second) && d.rarity == rarity
            })
            .nth(skip)
            .or_else(|| SpeciesId::ALL.into_iter().find(|s| s.def().element == e))
            .unwrap_or(SpeciesId::CENDRIL)
    };
    let list: Vec<(SpeciesId, u8)> = match n {
        0 => {
            let easy = SpeciesId::ALL
                .into_iter()
                .filter(|s| {
                    let d = s.def();
                    d.second.is_none()
                        && d.rarity == Rarity::Common
                        && effectiveness(Some(lead), d.element) == Effect::Strong
                })
                // The least tough of them: a battle to be won, in every mode.
                .min_by_key(|s| {
                    let base = s.def().base;
                    base.hp + base.defense
                })
                .unwrap_or(SpeciesId::CENDRIL);
            vec![(easy, 4)]
        }
        1 => vec![
            (SpeciesId::CENDRIL, 9),
            (pick(Element::Fairy, None, Rarity::Common, 1), 10),
        ],
        2 => vec![
            (pick(Element::Ice, None, Rarity::Uncommon, 0), 15),
            (SpeciesId::CENDRIL, 16),
            (
                pick(Element::Fairy, Some(Element::Plant), Rarity::Common, 0),
                16,
            ),
        ],
        _ => vec![
            (pick(Element::Air, None, Rarity::Rare, 0), 21),
            (pick(Element::Fairy, None, Rarity::Rare, 0), 22),
            (SpeciesId::CENDRIL, 23),
        ],
    };
    list.into_iter()
        .map(|(s, level)| {
            let mut c = crate::Creature::new(s, u16::from(level));
            // Cendril has grown with him.
            if s == SpeciesId::CENDRIL && level >= 9 {
                c.stage = if level >= 16 { 2 } else { 1 };
            }
            c.sex = Some(crate::creature::Sex::of(s, 0.37));
            c
        })
        .collect()
}

/// Kaï's team for a rematch once the story is over: his last team, at the level of the
/// player's creature in front (one below, the same, one above).
pub fn rematch_team(level: u16, lead: crate::data::Element) -> Vec<crate::Creature> {
    rival_team(3, lead)
        .into_iter()
        .zip([0u16, 1, 2])
        .map(|(c, i)| {
            let level = (level + i)
                .saturating_sub(1)
                .clamp(2, crate::data::MAX_LEVEL);
            let mut r = crate::Creature::new(c.species, level);
            r.stage = c.stage;
            r.sex = c.sex;
            r
        })
        .collect()
}

/// Where Kaï waits for the player in a chapter of his: on the way to what comes next.
pub fn rival_at(chapter: u8) -> Point {
    let near = |p: Point, dx: i32, dz: i32| [p[0] + dx, p[1] + dz];
    match chapter {
        1 => near(world::region(PlaceId::Meadow).center, -60, -40),
        4 => near(settlement(LILA_HOUSE).map_or([0, 0], |s| s.at), -180, -60),
        7 => near(settlement(PIERREFEU).map_or([0, 0], |s| s.at), -200, -400),
        9 => near(settlement(KEEPER_HUT).map_or([0, 0], |s| s.at), -120, -140),
        _ => near(aroha().at, 60, 0),
    }
}

/// Kaï, where the story has him: at his place in his chapters, by his grandmother at the
/// end, nowhere in between.
pub fn rival(chapter: u8) -> Option<Npc> {
    let here = match CHAPTERS.get(usize::from(chapter)) {
        Some(c) if c.speaker == Speaker::Kai => true,
        None => true,
        Some(_) => usize::from(chapter) == CHAPTERS.len() - 1,
    };
    here.then(|| Npc {
        id: 1_000_000_000,
        at: rival_at(chapter),
        person: Speaker::Kai.person(),
        role: Role::Story(Speaker::Kai),
        home: None,
    })
}

/// Where the player is in the story.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Story {
    /// The chapter to play (all done at [`CHAPTERS`]`.len()`).
    pub chapter: u8,
    /// Which version of the story the chapter counts in (saves of the first one are
    /// brought to this one).
    #[serde(default = "first_version")]
    pub version: u8,
    /// How many times the player has chatted with people: what they say changes.
    pub chats: u32,
}

/// The version of the story saves of this game count chapters in.
pub const STORY_VERSION: u8 = 2;

fn first_version() -> u8 {
    1
}

impl Default for Story {
    fn default() -> Story {
        Story {
            chapter: 0,
            version: STORY_VERSION,
            chats: 0,
        }
    }
}

impl Story {
    /// The chapter to play, if the story is not over.
    pub fn current(&self) -> Option<&'static Chapter> {
        CHAPTERS.get(usize::from(self.chapter))
    }

    pub fn done(&self) -> bool {
        usize::from(self.chapter) >= CHAPTERS.len()
    }

    /// A story saved by an older version, brought to this one.
    pub fn upgraded(mut self) -> Story {
        if self.version < STORY_VERSION {
            self.chapter = OLD_CHAPTERS[usize::from(self.chapter).min(OLD_CHAPTERS.len() - 1)];
            self.version = STORY_VERSION;
        }
        self
    }
}

/// What someone says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Line {
    /// The speaker of a chapter: what they need first.
    Ask(u8),
    /// The speaker of a chapter, once it is there: thanks, and what comes next.
    Thanks(u8),
    /// A person of the story, outside their chapter: one of their sayings, in turn.
    Chat(Speaker, u8),
    /// Someone who lives there: one of their sayings.
    Villager(u8),
    /// Kaï, once the story is over, asking for a friendly rematch.
    RematchAsk,
    /// Kaï, beaten again.
    RematchWon,
    /// A merchant: what they sell and buy.
    Shop,
    /// Someone who needs a few things.
    FavorAsk {
        item: crate::data::ItemId,
        count: u16,
    },
    /// They got them: thanks.
    FavorThanks {
        item: crate::data::ItemId,
        count: u16,
    },
    /// Helped already.
    FavorDone,
    /// Someone in a house alone, far from everything, who needs a few things.
    FavorAskFar {
        item: crate::data::ItemId,
        count: u16,
    },
    /// Someone in a house alone, helped already.
    FavorDoneFar,
    /// Someone who wants a duel, in their own words (see [`voice`]).
    DuelAsk(u8),
    /// Beaten in a duel.
    DuelWon(u8),
    /// The champion of an arena, before the challengers are beaten: how many are left.
    ArenaLocked(u8),
    /// The champion, ready.
    ArenaChampionAsk,
    /// The champion, beaten: the badge.
    ArenaChampionWon,
}

/// Where someone of the story waits for the player.
pub fn speaker_at(sp: Speaker) -> Point {
    if sp == Speaker::Aroha {
        return aroha().at;
    }
    if sp == Speaker::Kai {
        return rival_at(1);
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
    fn kai_the_rival_fights_four_times_and_grows_stronger() {
        let teams: Vec<Vec<crate::Creature>> = (0..4)
            .map(|n| rival_team(n, crate::data::Element::Plant))
            .collect();
        assert_eq!(
            crate::data::effectiveness(Some(crate::data::Element::Plant), teams[0][0].element()),
            crate::data::Effect::Strong
        );
        assert_eq!(teams.iter().map(Vec::len).collect::<Vec<_>>(), [1, 2, 3, 3]);
        let best = |t: &Vec<crate::Creature>| t.iter().map(|c| c.level).max().unwrap();
        assert!(teams.windows(2).all(|w| best(&w[0]) < best(&w[1])));
        let chapters: Vec<u8> = (0..CHAPTERS.len() as u8)
            .filter(|&c| CHAPTERS[usize::from(c)].speaker == Speaker::Kai)
            .collect();
        assert_eq!(chapters, [1, 4, 7, 9]);
        for (n, &c) in chapters.iter().enumerate() {
            assert_eq!(CHAPTERS[usize::from(c)].need, Need::Rival(n as u8));
            let at = rival_at(c);
            assert!(
                !world::deep_water(at),
                "Kaï stands on dry land in chapter {c}"
            );
            assert!(rival(c).is_some());
            for lang in [
                crate::text::Lang::Fr,
                crate::text::Lang::En,
                crate::text::Lang::Es,
            ] {
                let ask = crate::tales::line(Role::Story(Speaker::Kai), Line::Ask(c), lang);
                assert!(ask.contains("Kaï") && !ask.ends_with("…»") && ask.len() > 30);
            }
        }
        // Away between his chapters, by his grandmother at the end.
        assert!(rival(2).is_none() && rival(0).is_none());
        assert!(rival(10).is_some() && rival(11).is_some());
    }

    #[test]
    fn the_story_so_far_can_be_read_again() {
        use crate::tales::{chapter_label, recap};
        use crate::text::Lang;
        assert!(recap(0, Lang::Fr).is_empty());
        assert_eq!(chapter_label(0, Lang::Fr), "Chapitre 1 / 11");
        assert_eq!(chapter_label(2, Lang::Es), "Capítulo 3 / 11");
        assert_eq!(chapter_label(11, Lang::En), "Epilogue");
        let all = recap(11, Lang::En);
        assert_eq!(all.len(), CHAPTERS.len());
        assert!(all[0].starts_with("Grandma Aroha") && all[1].starts_with("Kaï"));
        assert!(all.iter().all(|l| l.len() > 60));
    }

    #[test]
    fn a_story_saved_before_kai_goes_on_where_it_was() {
        let old = |chapter: u8| -> Story {
            serde_json::from_str(&format!("{{\"chapter\":{chapter},\"chats\":3}}")).unwrap()
        };
        // Tama, Lila, Rongo, Hine, the Keeper, Mamie Aroha's finale, the end.
        let now: Vec<u8> = (0..8).map(|c| old(c).upgraded().chapter).collect();
        assert_eq!(now, [0, 2, 3, 5, 6, 8, 10, 11]);
        for (c, &n) in now.iter().enumerate().skip(1).take(6) {
            let before = [
                Speaker::Tama,
                Speaker::Lila,
                Speaker::Rongo,
                Speaker::Hine,
                Speaker::Keeper,
                Speaker::Aroha,
            ][c - 1];
            assert_eq!(CHAPTERS[usize::from(n)].speaker, before);
        }
        // A new story is already in this version, and stays as it is.
        let new = Story::default();
        assert_eq!(new.clone().upgraded(), new);
        let later = Story {
            chapter: 4,
            ..Story::default()
        };
        let back: Story = serde_json::from_str(&serde_json::to_string(&later).unwrap()).unwrap();
        assert_eq!(back.upgraded().chapter, 4);
    }

    #[test]
    fn travellers_walk_the_whole_world() {
        // Wherever one goes, someone is never far.
        for p in [
            [0, 2000],
            [-9000, -4000],
            [15_000, 30_000],
            [-40_000, 12_000],
        ] {
            let near: Vec<Npc> = npcs_near(p, 1500)
                .into_iter()
                .filter(|n| n.id >= TRAVELLERS)
                .collect();
            assert!(near.len() >= 3, "{p:?}: {}", near.len());
            for n in &near {
                assert!(!world::deep_water(n.at) && n.home.is_none());
                // The same traveller, from wherever one looks.
                assert!(npcs_near(n.at, 10).iter().any(|o| o == n));
            }
        }
        // Not right by the camp: Mamie Aroha welcomes the player alone.
        let camp = world::region(PlaceId::Camp).center;
        assert!(npcs_near(camp, 500).iter().all(|n| n.id < TRAVELLERS));
    }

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
