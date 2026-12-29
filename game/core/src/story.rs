//! The story of KORU, "The Chronicles of the Awakening", and the people of the world.
//!
//! The ground shakes, and the player finds Koruval wounded at the foot of the Great Koru,
//! by an ancient symbol (the prologue, see [`Prologue`]). Its mark leads to the Weave,
//! which ties the creatures, the water and the land together, and which people once lit
//! with creatures: the Great Rupture. Five acts, twenty-one chapters ([`CHAPTERS`]), with
//! Maël the rival, Séréna who studies the archives, Oran the old guide, and the Curator,
//! who would hold the whole Weave alone so that nobody trembles again. Each chapter asks
//! for something the player does anyway (a friend, a place, a level, an evolution), for a
//! battle, or for a choice.
//!
//! The choices lean towards three paths ([`Path`]): what the player did along the way
//! opens the endings, and the last choice picks among those open. Nothing can be missed
//! or lost, and no answer is wrong. The words are in `script.rs` and [`crate::tales`].
//!
//! The world is lived in: a town, villages, and houses alone in the wild lands (more and
//! more of them, found far away), each with its people. Everything here is fixed or
//! derived from positions: the same world for every player, and nothing to save but where
//! the story is and what was chosen.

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
pub const SERENA_HOUSE: u32 = 1;
pub const PORT_KORU: u32 = 2;
pub const PIERREFEU: u32 = 3;
pub const ORAN_HUT: u32 = 4;
/// The first arena, just east of the valley.
pub const FIRST_ARENA: u32 = 5;
/// The villages and the city of the other great lands (see [`crate::lands`]).
pub const HAUTEPIERRE: u32 = 6;
pub const LICHENELLE: u32 = 7;
pub const FORGEVAL: u32 = 8;
pub const NEVEA: u32 = 9;
pub const TESSALINE: u32 = 10;
pub const AZUREA: u32 = 11;
pub const LUMEROCHE: u32 = 12;
pub const AUBETOILE: u32 = 13;
/// Settlements numbered from here on are houses alone in the wild lands.
pub const FIRST_HOUSE: u32 = 16;

const FIXED: [Settlement; 14] = [
    Settlement {
        index: BRUMEVAL,
        kind: SettlementKind::Village,
        at: [-1500, -700],
        radius: 260,
    },
    Settlement {
        index: SERENA_HOUSE,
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
        index: ORAN_HUT,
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
    Settlement {
        index: HAUTEPIERRE,
        kind: SettlementKind::Village,
        at: [1300, 5600],
        radius: 260,
    },
    Settlement {
        index: LICHENELLE,
        kind: SettlementKind::Village,
        at: [-3400, -3300],
        radius: 260,
    },
    Settlement {
        index: FORGEVAL,
        kind: SettlementKind::Village,
        at: [4900, 1500],
        radius: 260,
    },
    Settlement {
        index: NEVEA,
        kind: SettlementKind::Village,
        at: [-2900, 8300],
        radius: 260,
    },
    Settlement {
        index: TESSALINE,
        kind: SettlementKind::Village,
        at: [4500, -3200],
        radius: 260,
    },
    Settlement {
        index: AZUREA,
        kind: SettlementKind::Town,
        at: [600, -5500],
        radius: 520,
    },
    Settlement {
        index: LUMEROCHE,
        kind: SettlementKind::Village,
        at: [5900, 6600],
        radius: 260,
    },
    Settlement {
        index: AUBETOILE,
        kind: SettlementKind::Village,
        at: [2500, 13300],
        radius: 260,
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
    // Neither high up nor in the wettest land (the land is flat around it anyway).
    let [high, wet, _] = world::field(f64::from(at[0]) / 10.0, f64::from(at[1]) / 10.0);
    if high > 0.6 || wet > 0.62 {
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
    // The first eight elements; since the two last came, one arena of light in two is of
    // lightning, and one of the fairies in two is of darkness.
    let e = Element::ALL[(hash(i64::from(index), 0, 13) % 8) as usize];
    let turned = hash(i64::from(index), 1, 17).is_multiple_of(2);
    match e {
        Element::Light if turned => Element::Lightning,
        Element::Fairy if turned => Element::Darkness,
        e => e,
    }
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
    /// Séréna, who studies the Great Rupture, in her house on the hill.
    Serena,
    /// Captain Rongo, at the port of Port-Koru.
    Rongo,
    /// Hine, the healer of Pierrefeu.
    Hine,
    /// Oran, the old guide, in his hut on the road to the summit.
    Oran,
    /// Maël, Mamie Aroha's grandson: the rival, who would rather act than wait.
    Mael,
    /// The Curator, who wants to hold the whole Weave so that it never breaks again.
    Curator,
}

impl Speaker {
    pub const ALL: [Speaker; 8] = [
        Speaker::Aroha,
        Speaker::Tama,
        Speaker::Serena,
        Speaker::Rongo,
        Speaker::Hine,
        Speaker::Oran,
        Speaker::Mael,
        Speaker::Curator,
    ];

    /// Which of the 250 characters each one looks like.
    pub fn person(self) -> u16 {
        match self {
            Speaker::Aroha => 34,
            Speaker::Tama => 17,
            Speaker::Serena => 52,
            Speaker::Rongo => 3,
            Speaker::Hine => 88,
            Speaker::Oran => 129,
            Speaker::Mael => 121,
            Speaker::Curator => 55,
        }
    }
}

/// What someone is to the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Story(Speaker),
    /// The warden of a great land.
    Warden(crate::lands::Land),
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
        SERENA_HOUSE => Some(Speaker::Serena),
        PORT_KORU => Some(Speaker::Rongo),
        PIERREFEU => Some(Speaker::Hine),
        ORAN_HUT => Some(Speaker::Oran),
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
                Role::Warden(land) => land.def().warden,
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
        .chain(
            crate::lands::LANDS
                .iter()
                .filter(|d| d.village == s.index)
                .map(|d| crate::lands::warden(d.land)),
        )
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
        Role::Story(_) | Role::Warden(_) => false,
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
        Role::Story(_) | Role::Warden(_) => 0,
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

/// The people within `range` of `p` at this point of the story, nearest first: those of
/// the story who are out ([`Story::cast`]) stand where it has them, not at home.
pub fn people_near(p: Point, range: i32, story: &Story) -> Vec<Npc> {
    let cast = story.cast();
    let out = |n: &Npc| match n.role {
        // Mamie Aroha comes running at the end of the prologue.
        Role::Story(Speaker::Aroha) => story.prologue != Prologue::Done,
        role => cast
            .iter()
            .any(|c| c.role == role && matches!(role, Role::Story(_))),
    };
    let mut near = npcs_near(p, range);
    near.retain(|n| !out(n));
    near.extend(
        cast.iter()
            .filter(|n| world::distance(n.at, p) <= range)
            .copied(),
    );
    near.sort_by_key(|n| world::distance(n.at, p));
    near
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
    /// Koruval has evolved.
    Companion,
    /// Beat the rival, or the Curator, in battle (the `n`-th team of [`rival_team`]).
    Rival(u8),
    /// Calm a creature torn by the Weave (the `n`-th of [`boss_forms`]).
    Boss(u8),
    /// Answer a question (the `n`-th choice, see [`Story::choices`]).
    Choice(u8),
}

pub struct Chapter {
    pub speaker: Speaker,
    pub need: Need,
    pub reward: &'static [(ItemId, u16)],
}

/// Where the Great Koru grows: by the camp, ahead on the right of the path to the meadow.
pub const GREAT_KORU: Point = [50, 100];

/// Where Koruval lies wounded at the start: at the foot of the Great Koru.
pub const WOUNDED: Point = [24, 82];
/// Where the player stops to help: beside it, so that it stays in sight.
pub const BESIDE: Point = [5, 68];

/// How near Koruval the player has to come (decimetres).
pub const WOUNDED_REACH: i32 = 45;

const fn chapter(speaker: Speaker, need: Need, reward: &'static [(ItemId, u16)]) -> Chapter {
    Chapter {
        speaker,
        need,
        reward,
    }
}

/// The chapters, in order.
pub const CHAPTERS: [Chapter; 21] = {
    use ItemId::*;
    use Speaker::*;
    [
        // Act I, the Awakening.
        chapter(Aroha, Need::Nothing, &[(Tea, 2)]),
        chapter(Mael, Need::Rival(0), &[(SweetBerry, 2)]),
        chapter(Tama, Need::WaterFriend, &[(SweetBerry, 3)]),
        chapter(Serena, Need::Visited(PlaceId::Lake), &[(AwakeningSeed, 1)]),
        chapter(Serena, Need::Boss(0), &[(Tea, 2)]),
        // Act II, the Broken Lands.
        chapter(Mael, Need::Rival(1), &[(Tea, 2)]),
        chapter(Rongo, Need::LeadLevel(12), &[(GreatTea, 1)]),
        chapter(Hine, Need::Species(8), &[(SpicyBerry, 3)]),
        chapter(Hine, Need::Choice(1), &[(Tea, 2)]),
        chapter(Mael, Need::Rival(2), &[(AwakeningSeed, 1)]),
        // Act III, the Buried Truth.
        chapter(Oran, Need::Companion, &[(AwakeningSeed, 2)]),
        chapter(Serena, Need::Boss(1), &[(GreatTea, 1)]),
        chapter(Curator, Need::Choice(2), &[(GreatTea, 1)]),
        // Act IV, the Last Balance.
        chapter(Mael, Need::Rival(3), &[(GreatTea, 2)]),
        chapter(Aroha, Need::Choice(VILLAGE), &[(Tea, 3)]),
        chapter(Mael, Need::Boss(2), &[(GreatTea, 1)]),
        chapter(Serena, Need::Choice(4), &[(AwakeningSeed, 1)]),
        chapter(Oran, Need::Nothing, &[(GreatTea, 1)]),
        // Act V, the Awakening of the Weave.
        chapter(Curator, Need::Rival(4), &[(GreatTea, 2)]),
        chapter(Mael, Need::Boss(3), &[(GreatTea, 2)]),
        chapter(
            Aroha,
            Need::Choice(ENDING),
            &[(GreatTea, 2), (AwakeningSeed, 2)],
        ),
    ]
};

/// The first chapter of each act.
pub const ACTS: [u8; 5] = [0, 5, 10, 13, 17];

/// The act a chapter is in, from 0.
pub fn act(chapter: u8) -> usize {
    ACTS.iter()
        .rposition(|first| chapter >= *first)
        .unwrap_or(0)
}

/// How many choices the story has: how Koruval is helped, the herd, the archives, the
/// village helped first, the beacon, and what the Weave becomes.
pub const CHOICES: usize = 6;
/// The choice of the village to help first (it leans towards no path).
pub const VILLAGE: u8 = 3;
/// The last choice.
pub const ENDING: u8 = 5;

/// The villages of the choice [`VILLAGE`], and who speaks for each.
pub const VILLAGES: [(u32, Speaker); 3] = [
    (BRUMEVAL, Speaker::Tama),
    (PORT_KORU, Speaker::Rongo),
    (PIERREFEU, Speaker::Hine),
];

/// The three paths the choices lean towards, and the endings they lead to: the first,
/// second and third answer of every choice (but [`VILLAGE`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Path {
    /// The Weave restored, carried by all and held by no one.
    Resonance,
    /// A light control remains, to prevent disasters, at a price.
    Guardianship,
    /// The Weave given back to its own cycles.
    Release,
}

impl Path {
    pub const ALL: [Path; 3] = [Path::Resonance, Path::Guardianship, Path::Release];

    pub fn of(option: u8) -> Option<Path> {
        Path::ALL.get(usize::from(option)).copied()
    }
}

/// How many choices towards a path open its ending.
pub const PATH_CHOICES: u8 = 2;
/// Or a single one, with a deed: this many people helped (resonance)...
pub const PATH_HELPED: usize = 3;
/// ... badges won (guardianship)...
pub const PATH_BADGES: usize = 2;
/// ... or friendly species (release).
pub const PATH_SPECIES: usize = 20;

/// The prologue, played before Mamie Aroha's first words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Prologue {
    /// A glow at the foot of the Great Koru: go and see.
    Glow,
    /// Koruval is wounded: how to help it (the first choice).
    Care,
    /// Koruval stands: touch the symbol.
    Sign,
    /// Over (and for every game saved before it existed).
    #[default]
    Done,
}

/// The chapters of the first version of the story, and where each one was in the second.
const OLD_CHAPTERS: [u8; 8] = [0, 2, 3, 5, 6, 8, 10, 11];

/// The chapters of the second version (Kaï and the waking of the Great Koru), and where
/// each one is now. A story that was over goes on at the ruins of the summit: what was
/// told until then is known, what follows is new.
const SECOND_CHAPTERS: [u8; 12] = [0, 1, 2, 3, 4, 6, 7, 8, 10, 11, 11, 11];

/// The creature a boss is, form after form: it changes shape in the middle of the battle.
/// `village` is the one helped first (the third boss is the beast of its beacon).
pub fn boss_forms(n: u8, village: u8) -> Vec<crate::Creature> {
    use crate::data::SpeciesId;
    let (species, level, stages): (SpeciesId, u8, &[u8]) = match n {
        0 => (SpeciesId::LITHOR, 8, &[0, 1]),
        1 => (SpeciesId::ARKHEON, 18, &[0, 1]),
        2 => (
            [SpeciesId::ONDRAKE, SpeciesId::FULGURE, SpeciesId::GLACERON]
                [usize::from(village).min(2)],
            23,
            &[1, 2],
        ),
        _ => (SpeciesId::RUPTEOR, 25, &[0, 1, 2]),
    };
    stages
        .iter()
        .zip(0u16..)
        .map(|(stage, i)| {
            let mut c = crate::Creature::new(species, u16::from(level) + i);
            c.stage = *stage;
            c.sex = Some(crate::creature::Sex::of(species, 0.37));
            c.restore();
            c
        })
        .collect()
}

/// Maël's teams, one per battle: species and level, stronger every time; then the
/// Curator's (the fifth), ancient creatures he holds by the Weave.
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
            (pick(Element::Fairy, None, Rarity::Common, 0), 10),
        ],
        2 => vec![
            (pick(Element::Ice, None, Rarity::Uncommon, 0), 15),
            (SpeciesId::CENDRIL, 16),
            (
                pick(Element::Fairy, Some(Element::Plant), Rarity::Common, 0),
                16,
            ),
        ],
        3 => vec![
            (pick(Element::Air, None, Rarity::Rare, 0), 21),
            (pick(Element::Fairy, None, Rarity::Rare, 0), 22),
            (SpeciesId::CENDRIL, 23),
        ],
        _ => vec![
            (pick(Element::Stone, None, Rarity::Rare, 0), 25),
            (pick(Element::Light, None, Rarity::Rare, 0), 26),
            (pick(Element::Ice, None, Rarity::Rare, 0), 27),
        ],
    };
    list.into_iter()
        .map(|(s, level)| {
            let mut c = crate::Creature::new(s, u16::from(level));
            // Cendril has grown with him; the Curator's are in their last forms.
            if s == SpeciesId::CENDRIL && level >= 9 {
                c.stage = if level >= 16 { 2 } else { 1 };
            } else if n >= 4 {
                c.stage = if level >= 27 { 2 } else { 1 };
            }
            c.sex = Some(crate::creature::Sex::of(s, 0.37));
            c
        })
        .collect()
}

/// Maël's team for a rematch once the story is over: his last team, at the level of the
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

/// Where Maël waits for the player: in his chapters, on the way to what comes next (at the
/// village chosen, in the fifteenth); by his grandmother otherwise.
pub fn rival_at(chapter: u8, village: u8) -> Point {
    let near = |p: Point, dx: i32, dz: i32| [p[0] + dx, p[1] + dz];
    let home = |index: u32| settlement(index).map_or([0, 0], |s| s.at);
    match chapter {
        1 => near(world::region(PlaceId::Meadow).center, -60, -40),
        5 => near(home(SERENA_HOUSE), -180, -60),
        9 => near(home(PIERREFEU), -200, -400),
        13 => near(home(ORAN_HUT), -120, -140),
        15 => {
            // On the side of the valley, just outside the village.
            let index = VILLAGES[usize::from(village).min(2)].0;
            let radius = settlement(index).map_or(0, |s| s.radius);
            let at = home(index);
            let d = world::distance(at, [0, 0]).max(1);
            near(at, -at[0] * (radius + 60) / d, -at[1] * (radius + 60) / d)
        }
        19 => near(GREAT_KORU, 30, 60),
        _ => near(aroha().at, 60, 0),
    }
}

/// The number of someone of the story who stands out in the world (those at home have the
/// number of their house).
fn cast_id(sp: Speaker) -> u32 {
    match sp {
        Speaker::Mael => 1_000_000_000,
        other => 1_000_000_001 + other as u32,
    }
}

/// Where the player is in the story, and what they chose.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Story {
    /// The chapter to play (all done at [`CHAPTERS`]`.len()`).
    pub chapter: u8,
    /// Which version of the story the chapter counts in (saves of the older ones are
    /// brought to this one).
    #[serde(default = "first_version")]
    pub version: u8,
    /// How many times the player has chatted with people: what they say changes.
    pub chats: u32,
    /// The prologue (over in the games saved before it existed).
    #[serde(default)]
    pub prologue: Prologue,
    /// The answer to each choice (0 to 2), once given.
    #[serde(default)]
    pub choices: [Option<u8>; CHOICES],
    /// The question asked right now, if any: only its answers are offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choosing: Option<Choosing>,
}

/// A question waiting for its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choosing {
    /// Which choice.
    pub choice: u8,
    /// The answer weighed: said, then confirmed or thought over.
    pub weighed: Option<u8>,
}

/// The version of the story saves of this game count chapters in.
pub const STORY_VERSION: u8 = 3;

fn first_version() -> u8 {
    1
}

impl Default for Story {
    fn default() -> Story {
        Story {
            chapter: 0,
            version: STORY_VERSION,
            chats: 0,
            prologue: Prologue::Done,
            choices: [None; CHOICES],
            choosing: None,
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
        let at = |list: &[u8], chapter: u8| list[usize::from(chapter).min(list.len() - 1)];
        if self.version < 2 {
            self.chapter = at(&OLD_CHAPTERS, self.chapter);
        }
        if self.version < 3 {
            self.chapter = at(&SECOND_CHAPTERS, self.chapter);
        }
        self.version = self.version.max(STORY_VERSION);
        self
    }

    /// The village helped first (the first one until it is chosen).
    pub fn village(&self) -> u8 {
        self.choices[usize::from(VILLAGE)].unwrap_or(0)
    }

    /// The ending chosen, once the story is over.
    pub fn ending(&self) -> Option<Path> {
        Path::of(self.choices[usize::from(ENDING)]?)
    }

    /// How many choices along the way leaned towards a path.
    pub fn leaning(&self, path: Path) -> u8 {
        (0u8..)
            .zip(&self.choices)
            .filter(|(i, c)| *i != VILLAGE && *i != ENDING && c.and_then(Path::of) == Some(path))
            .count() as u8
    }

    /// Where the speaker of the chapter stands when not at home.
    fn out(&self) -> Option<(Speaker, Point)> {
        let near = |p: Point, dx: i32, dz: i32| [p[0] + dx, p[1] + dz];
        let sp = self.current()?.speaker;
        Some((
            sp,
            match self.chapter {
                4 => near(world::region(PlaceId::Cave).center, 30, -110),
                11 => near(world::region(PlaceId::Summit).center, -40, -50),
                12 => near(world::region(PlaceId::Cliffs).center, -50, -40),
                17 => near(GREAT_KORU, -45, 45),
                18 => near(GREAT_KORU, 5, 60),
                _ if sp == Speaker::Mael => rival_at(self.chapter, self.village()),
                _ => return None,
            },
        ))
    }

    /// The people of the story who are out in the world now, not at home: whoever the
    /// chapter is about, Maël at the camp once he is back on the player's side, and the
    /// Curator by the Great Koru in the end.
    pub fn cast(&self) -> Vec<Npc> {
        if self.prologue != Prologue::Done {
            return Vec::new();
        }
        let mut cast: Vec<(Speaker, Point)> = self.out().into_iter().collect();
        let waits = matches!(self.chapter, 14 | 17 | 18 | 20..);
        if waits {
            cast.push((Speaker::Mael, rival_at(self.chapter, 0)));
        }
        if self.done() {
            cast.push((Speaker::Curator, [GREAT_KORU[0], GREAT_KORU[1] + 60]));
        }
        cast.into_iter()
            .map(|(sp, at)| Npc {
                id: cast_id(sp),
                at,
                person: sp.person(),
                role: Role::Story(sp),
                home: None,
            })
            .collect()
    }

    /// Where someone of the story is now.
    pub fn whereabouts(&self, sp: Speaker) -> Point {
        self.cast()
            .into_iter()
            .find(|n| n.role == Role::Story(sp))
            .map_or_else(|| speaker_at(sp), |n| n.at)
    }
}

/// Something that happens in the story, told (not said by anyone).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    /// The prologue: the ground shakes.
    Wake,
    /// Koruval, wounded.
    Found,
    /// Koruval helped, one way or another.
    Helped(u8),
    /// The symbol lights up.
    Sign,
    /// The answer weighed: what it would mean.
    Weighed(u8, u8),
    /// What Koruval does as a chapter begins.
    Companion(u8),
    /// Someone comes to help.
    Ally(Speaker),
    /// The epilogue: the village helped first,
    Village(u8),
    /// Maël, by the ending,
    Rival(Path),
    /// the Curator, by the ending,
    Curator(Path),
    /// the archives, true at last,
    Archives,
    /// and the bonds made along the way.
    Bonds { species: u16, helped: u16 },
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
    /// A choice made: the speaker of its chapter, and what comes of it.
    Chosen(u8, u8),
    /// A person of the story once it is over, by its ending.
    After(Speaker, Path),
    /// Maël, once the story is over, asking for a friendly rematch.
    RematchAsk,
    /// Maël, beaten again.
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
    /// The warden of a land: what is wrong, then thanks, then when all is well; or, told
    /// already, what is left to do.
    LandAsk(crate::lands::Land),
    LandThanks(crate::lands::Land),
    LandAfter(crate::lands::Land),
    LandNext(crate::lands::Land, crate::lands::Step),
    /// The warden of the last land: how many guardians its own still waits for.
    LandAsleep(u8),
    /// The warden of a land whose village runs short: what is needed, then thanks.
    ShortageAsk {
        item: crate::data::ItemId,
        count: u16,
    },
    ShortageThanks {
        item: crate::data::ItemId,
        count: u16,
    },
    /// The champion of an arena, before the challengers are beaten: how many are left.
    ArenaLocked(u8),
    /// The champion, ready.
    ArenaChampionAsk,
    /// The champion, beaten: the badge.
    ArenaChampionWon,
}

/// Where someone of the story lives (Maël and the Curator, always out, by the camp; see
/// [`Story::whereabouts`]).
pub fn speaker_at(sp: Speaker) -> Point {
    match sp {
        Speaker::Aroha => aroha().at,
        Speaker::Mael | Speaker::Curator => rival_at(0, 0),
        _ => FIXED
            .iter()
            .flat_map(residents)
            .find(|n| n.role == Role::Story(sp))
            .map_or([0, 0], |n| n.at),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A story at this chapter.
    fn at(chapter: u8) -> Story {
        Story {
            chapter,
            ..Story::default()
        }
    }

    #[test]
    fn mael_the_rival_fights_four_times_and_grows_stronger() {
        let teams: Vec<Vec<crate::Creature>> = (0..5)
            .map(|n| rival_team(n, crate::data::Element::Plant))
            .collect();
        assert_eq!(
            crate::data::effectiveness(Some(crate::data::Element::Plant), teams[0][0].element()),
            crate::data::Effect::Strong
        );
        // (The fifth is the Curator's.)
        assert_eq!(
            teams.iter().map(Vec::len).collect::<Vec<_>>(),
            [1, 2, 3, 3, 3]
        );
        let best = |t: &Vec<crate::Creature>| t.iter().map(|c| c.level).max().unwrap();
        assert!(teams.windows(2).all(|w| best(&w[0]) < best(&w[1])));
        let of = |sp: Speaker| -> Vec<Need> {
            CHAPTERS
                .iter()
                .filter(|c| c.speaker == sp && matches!(c.need, Need::Rival(_)))
                .map(|c| c.need)
                .collect()
        };
        assert_eq!(of(Speaker::Mael), [0, 1, 2, 3].map(Need::Rival));
        assert_eq!(of(Speaker::Curator), [Need::Rival(4)]);
        // The creatures to calm change form in the middle of the battle, stronger each time.
        for n in 0..4 {
            let forms = boss_forms(n, 1);
            assert!(forms.len() >= 2);
            assert!(forms.windows(2).all(|w| {
                w[0].species == w[1].species && w[0].stage < w[1].stage && w[0].level < w[1].level
            }));
        }
        // Each village has its own beast.
        let beasts: std::collections::BTreeSet<_> =
            (0..3).map(|v| boss_forms(2, v)[0].species).collect();
        assert_eq!(beasts.len(), 3);
    }

    #[test]
    fn everyone_stands_on_dry_land_once_and_where_the_story_has_them() {
        for chapter in 0..=CHAPTERS.len() as u8 {
            for village in 0..3 {
                let mut story = at(chapter);
                story.choices[usize::from(VILLAGE)] = Some(village);
                let cast = story.cast();
                for (i, n) in cast.iter().enumerate() {
                    assert!(!world::deep_water(n.at), "{chapter}: {n:?}");
                    // Not on top of each other.
                    assert!(
                        cast[i + 1..]
                            .iter()
                            .all(|o| world::distance(o.at, n.at) >= 20 && o.id != n.id),
                        "{chapter}: {cast:?}"
                    );
                }
                // The one the chapter is about is there, once.
                if let Some(ch) = story.current() {
                    let p = story.whereabouts(ch.speaker);
                    let there = people_near(p, 200, &story)
                        .iter()
                        .filter(|n| n.role == Role::Story(ch.speaker))
                        .count();
                    assert_eq!(there, 1, "chapter {chapter}");
                    // Away from home, nobody is at home.
                    let home = speaker_at(ch.speaker);
                    if world::distance(home, p) > 400 {
                        assert!(
                            people_near(home, 200, &story)
                                .iter()
                                .all(|n| n.role != Role::Story(ch.speaker)),
                            "chapter {chapter}"
                        );
                    }
                }
            }
        }
        // Nobody at the camp during the prologue.
        let story = Story {
            prologue: Prologue::Glow,
            ..Story::default()
        };
        assert!(people_near([0, 0], 300, &story).is_empty());
    }

    #[test]
    fn the_whole_script_is_written_in_every_language() {
        use crate::tales::{choice_label, goal, line, scene};
        use crate::text::Lang;
        let good = |s: &str, lang: Lang| {
            assert!(
                s.chars().count() > 12 && !s.contains('…') || s.len() > 30,
                "{s}"
            );
            assert!(s.chars().count() < 460, "too long to follow: {s}");
            // In French, a space that does not break before « : ; ! ? ».
            if lang == Lang::Fr {
                for c in [" :", " ;", " !", " ?", "« ", " »"] {
                    assert!(!s.contains(c), "{s}");
                }
            }
        };
        for lang in Lang::ALL {
            for (c, ch) in (0u8..).zip(&CHAPTERS) {
                let role = Role::Story(ch.speaker);
                good(goal(&at(c), lang), lang);
                if ch.need != Need::Nothing {
                    good(&line(role, Line::Ask(c), lang), lang);
                }
                match ch.need {
                    Need::Choice(k) => {
                        for option in 0..3 {
                            good(&line(role, Line::Chosen(k, option), lang), lang);
                        }
                    }
                    _ => good(&line(role, Line::Thanks(c), lang), lang),
                }
            }
            for k in 0..CHOICES as u8 {
                for option in 0..3 {
                    // Short enough for a button, one thumb, large text.
                    let label = choice_label(k, option, lang);
                    assert!((5..=32).contains(&label.chars().count()), "{label}");
                    good(&scene(Scene::Weighed(k, option), lang), lang);
                }
            }
            for sp in [Speaker::Tama, Speaker::Rongo, Speaker::Hine] {
                good(&scene(Scene::Ally(sp), lang), lang);
            }
            for p in Path::ALL {
                good(&scene(Scene::Rival(p), lang), lang);
                good(&scene(Scene::Curator(p), lang), lang);
            }
            for helped in 0..3 {
                good(&scene(Scene::Bonds { species: 9, helped }, lang), lang);
            }
        }
    }

    #[test]
    fn the_story_so_far_can_be_read_again() {
        use crate::tales::{chapter_label, recap};
        use crate::text::Lang;
        assert_eq!(chapter_label(&at(0), Lang::Fr), "Acte I · Chapitre 1 / 21");
        assert_eq!(chapter_label(&at(5), Lang::Es), "Acto II · Capítulo 6 / 21");
        assert_eq!(chapter_label(&at(20), Lang::En), "Act V · Chapter 21 / 21");
        assert_eq!(chapter_label(&at(21), Lang::En), "Epilogue");
        let mut game = crate::Game::new(1);
        assert!(recap(&game, Lang::Fr).is_empty());
        game.story = at(21);
        // A game that skipped the choices tells what it knows.
        assert_eq!(recap(&game, Lang::En).len(), CHAPTERS.len() - 5);
        game.story.choices = [Some(1); CHOICES];
        let all = recap(&game, Lang::En);
        assert_eq!(all.len(), 2 + CHAPTERS.len() + game.epilogue().len());
        assert!(all[2].starts_with("Grandma Aroha") && all[3].starts_with("Maël"));
        assert!(all.iter().all(|l| l.len() > 50));
    }

    #[test]
    fn a_story_saved_by_an_older_version_goes_on_where_it_was() {
        let old = |chapter: u8, version: &str| -> Story {
            let s: Story =
                serde_json::from_str(&format!("{{\"chapter\":{chapter},\"chats\":3{version}}}"))
                    .unwrap();
            s.upgraded()
        };
        // The first version: Tama, Lila, Rongo, Hine, the Keeper, the end.
        let now: Vec<u8> = (0..8).map(|c| old(c, "").chapter).collect();
        assert_eq!(now, [0, 2, 3, 6, 7, 10, 11, 11]);
        // The second, with its rival: the same people, in the same order.
        let now: Vec<u8> = (0..12).map(|c| old(c, ",\"version\":2").chapter).collect();
        assert_eq!(now, [0, 1, 2, 3, 4, 6, 7, 8, 10, 11, 11, 11]);
        // The prologue is behind them, and no chapter is played twice for its reward.
        assert_eq!(old(3, "").prologue, Prologue::Done);
        // A new story is already in this version, and stays as it is.
        let new = Story::default();
        assert_eq!(new.clone().upgraded(), new);
        let back: Story = serde_json::from_str(&serde_json::to_string(&at(4)).unwrap()).unwrap();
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
        // (Eight, and the warden of the Nereids.)
        assert_eq!(residents(&port).len(), 9);
        let village = settlement(BRUMEVAL).unwrap();
        assert!(buildings(&village).len() >= 8);
        for sp in [
            Speaker::Tama,
            Speaker::Serena,
            Speaker::Rongo,
            Speaker::Hine,
            Speaker::Oran,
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
