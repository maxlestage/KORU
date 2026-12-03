//! The 483 species of the world beyond the ten drawn by hand: 493 in all. Each one is
//! built from its number, always the same: its element, its shape and features, its
//! colours, its names at the three stages, where it lives, its statistics and moves.
//! The engines draw it from its [`Look`]; the texts describe it in three languages.

use std::sync::OnceLock;

use crate::data::{Element, ItemId, MoveId, PlaceId, Rarity, Species, SpeciesId, Stats};

/// How many species are built here (the others are drawn by hand).
pub const COUNT: u16 = 483;

/// The shape of a species, for the engines to draw it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    /// 0 round, 1 egg, 2 rock, 3 floating, 4 puff, 5 low, 6 bird, 7 long.
    pub body: u8,
    /// 0 none, 1 leaves, 2 round, 3 pointed.
    pub ears: u8,
    /// 0 none, 1 koru, 2 fluffy, 3 flame, 4 fin.
    pub tail: u8,
    /// On the head: 0 none, 1 horn, 2 leaf, 3 flame, 4 crystal, 5 antennae.
    pub crest: u8,
    /// 0 none, 1 small, 2 big.
    pub wings: u8,
    /// On the back: 0 none, 1 spikes, 2 shell, 3 moss.
    pub back: u8,
    /// 0 plain, 1 spots, 2 stripes.
    pub pattern: u8,
    /// Body, belly and accent, as `#rrggbb`.
    pub colors: [&'static str; 3],
    /// The plan of its body, what tells it apart at a glance (see [`Plan`]).
    pub plan: Plan,
    /// Its proportions, read two bits at a time: the size of the head, the length of the
    /// legs, how long the body is, how long the snout is.
    pub form: u8,
}

/// The plan of a body: a blob, a beast on four legs, a fish…
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plan {
    Blob,
    Beast,
    Biped,
    Bird,
    Fish,
    Serpent,
    Bug,
    Crab,
    Jelly,
    Golem,
    Sprout,
    Frog,
    Wisp,
    Dragon,
    Turtle,
    Moth,
}

impl Plan {
    pub const ALL: [Plan; 16] = [
        Plan::Blob,
        Plan::Beast,
        Plan::Biped,
        Plan::Bird,
        Plan::Fish,
        Plan::Serpent,
        Plan::Bug,
        Plan::Crab,
        Plan::Jelly,
        Plan::Golem,
        Plan::Sprout,
        Plan::Frog,
        Plan::Wisp,
        Plan::Dragon,
        Plan::Turtle,
        Plan::Moth,
    ];

    /// Whether it floats above the ground (and the water) rather than standing.
    pub fn floats(self) -> bool {
        matches!(self, Plan::Fish | Plan::Jelly | Plan::Wisp | Plan::Moth)
    }

    /// The plans that suit a shape of body (`Look::body`).
    fn of_body(body: u8) -> &'static [Plan] {
        use Plan::*;
        match body {
            1 => &[Biped, Sprout, Bird, Blob, Golem, Frog],
            2 => &[Golem, Crab, Turtle, Bug],
            3 => &[Jelly, Wisp, Moth, Fish],
            4 => &[Blob, Beast, Sprout, Moth, Bird],
            5 => &[Beast, Frog, Turtle, Bug, Crab, Serpent],
            6 => &[Bird, Moth, Dragon],
            7 => &[Serpent, Biped, Fish, Dragon, Beast],
            _ => &[Blob, Beast, Biped, Frog, Bug, Sprout, Bird],
        }
    }

    /// The plans that suit an element.
    fn of_element(element: Element) -> &'static [Plan] {
        use Plan::*;
        match element {
            Element::Plant => &[Sprout, Bug, Frog, Beast, Turtle, Blob, Moth],
            Element::Stone => &[Golem, Crab, Turtle, Beast, Bug, Serpent],
            Element::Light => &[Wisp, Jelly, Bird, Moth, Golem, Biped],
            Element::Water => &[Fish, Frog, Crab, Turtle, Jelly, Serpent],
            Element::Fire => &[Beast, Dragon, Biped, Serpent, Bird, Wisp],
            Element::Air => &[Bird, Moth, Wisp, Dragon, Beast],
            Element::Fairy => &[Wisp, Moth, Biped, Jelly, Blob, Beast, Sprout],
            Element::Ice => &[Beast, Golem, Bird, Serpent, Crab, Fish, Blob],
        }
    }
}

/// Everything about one built species.
pub struct Kin {
    pub species: Species,
    pub look: Look,
    pub names: [&'static str; 3],
    /// The places where it lives.
    pub homes: [PlaceId; 2],
    /// Which sentence tells its habits (0 to 3).
    pub habit: u8,
}

/// A small, stable mix of the bits of `x`.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// The `n`-th random choice among `k` for species `i`.
fn roll(i: u16, n: u64, k: usize) -> usize {
    (mix(u64::from(i) * 1000 + n) % k as u64) as usize
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

const fn stats(hp: u16, attack: u16, defense: u16, speed: u16) -> Stats {
    Stats {
        hp,
        attack,
        defense,
        speed,
    }
}

/// The moves of each element: a calm version and a sturdy one.
fn learnset(element: Element, sturdy: bool) -> &'static [(u8, MoveId)] {
    use MoveId::*;
    match (element, sturdy) {
        (Element::Plant, false) => &[(1, Bump), (1, LeafGust), (5, Cheer), (12, FernStorm)],
        (Element::Plant, true) => &[(1, Bump), (1, LeafGust), (5, Guard), (12, FernStorm)],
        (Element::Stone, false) => &[(1, Bump), (1, Pebble), (5, Cheer), (12, Landslide)],
        (Element::Stone, true) => &[(1, Bump), (1, Pebble), (5, Guard), (12, Landslide)],
        (Element::Light, false) => &[(1, Bump), (1, Glow), (5, Cheer), (12, Prism)],
        (Element::Light, true) => &[(1, Bump), (1, Glow), (5, Guard), (12, Prism)],
        (Element::Water, false) => &[(1, Bump), (1, Splash), (5, Cheer), (12, Wave)],
        (Element::Water, true) => &[(1, Bump), (1, Splash), (5, Guard), (12, Wave)],
        (Element::Fire, false) => &[(1, Bump), (1, Spark), (5, Cheer), (12, Blaze)],
        (Element::Fire, true) => &[(1, Bump), (1, Spark), (5, Guard), (12, Blaze)],
        (Element::Air, false) => &[(1, Bump), (1, Breeze), (5, Cheer), (12, Gale)],
        (Element::Air, true) => &[(1, Bump), (1, Breeze), (5, Guard), (12, Gale)],
        (Element::Fairy, false) => &[(1, Bump), (1, Twinkle), (5, Cheer), (12, Starfall)],
        (Element::Fairy, true) => &[(1, Bump), (1, Twinkle), (5, Guard), (12, Starfall)],
        (Element::Ice, false) => &[(1, Bump), (1, Frost), (5, Cheer), (12, Blizzard)],
        (Element::Ice, true) => &[(1, Bump), (1, Frost), (5, Guard), (12, Blizzard)],
    }
}

/// Colours of each element: bodies, and the accents that go with them.
fn colors(element: Element) -> (&'static [&'static str], &'static [&'static str]) {
    match element {
        Element::Plant => (
            &[
                "#5fd38d", "#7cc860", "#3fae7a", "#9ad06a", "#4fbf9a", "#b8d86a",
            ],
            &["#2f9d63", "#ffd45c", "#ff8a9c", "#8a5a38"],
        ),
        Element::Stone => (
            &[
                "#9aa7b8", "#b0a08a", "#8a8f9a", "#c2b8a8", "#7f8ea0", "#a89a90",
            ],
            &["#5fae5a", "#bfe8ff", "#e8584a", "#6b7a8f"],
        ),
        Element::Light => (
            &[
                "#ffd45c", "#fff08a", "#ffc86b", "#e8f0ff", "#ffe0a0", "#f8d0ff",
            ],
            &["#f5a524", "#8fb4ff", "#ff8a9c", "#ffffff"],
        ),
        Element::Water => (
            &[
                "#5cb8ff", "#6fd0e8", "#4f8fe0", "#7fe0d0", "#8fb4ff", "#5fc8c0",
            ],
            &["#2f7fd6", "#ffffff", "#ffb347", "#c4b2ff"],
        ),
        Element::Fire => (
            &[
                "#ff8a4c", "#ff6b5a", "#f0a040", "#e8584a", "#ff9a6b", "#d8604a",
            ],
            &["#ffd27a", "#e5482e", "#5a3a28", "#fff2c0"],
        ),
        Element::Air => (
            &[
                "#c4b2ff", "#d8e8ff", "#a8c8ff", "#f0d8ff", "#b8f0ff", "#e8f4ff",
            ],
            &["#8f74f0", "#ffb347", "#5cb8ff", "#ff8a9c"],
        ),
        Element::Fairy => (
            &[
                "#ffb8e0", "#f8c8ff", "#ffd0e8", "#e8b8ff", "#ffc0d8", "#fde0ff",
            ],
            &["#ff6fb5", "#b98cff", "#ffe08a", "#7fe0d0"],
        ),
        Element::Ice => (
            &[
                "#cdeffd", "#b8e4f5", "#e0f6ff", "#a8d8f0", "#d8f0f8", "#c0e8ff",
            ],
            &["#4f9fd8", "#ffffff", "#8fb4ff", "#5fc8c0"],
        ),
    }
}

/// Where each element likes to live.
fn places(element: Element) -> &'static [PlaceId] {
    use PlaceId::*;
    match element {
        Element::Plant => &[Meadow, Grove, River, Lake],
        Element::Stone => &[Cave, Cliffs, Meadow, Summit],
        Element::Light => &[Lake, Cave, Summit, Meadow],
        Element::Water => &[River, Lake, Grove, Cave],
        Element::Fire => &[Grove, Cave, Summit, Cliffs],
        Element::Air => &[Meadow, Cliffs, Summit, River],
        Element::Fairy => &[Grove, Meadow, Lake, River],
        Element::Ice => &[Summit, Cliffs, Cave, Lake],
    }
}

/// The levels of the creatures of a place.
pub fn levels(place: PlaceId) -> (u8, u8) {
    match place {
        PlaceId::Camp => (1, 2),
        PlaceId::Meadow => (2, 4),
        PlaceId::River => (3, 5),
        PlaceId::Grove => (4, 6),
        PlaceId::Cave => (6, 9),
        PlaceId::Cliffs => (8, 11),
        PlaceId::Lake => (7, 10),
        PlaceId::Summit => (11, 15),
    }
}

/// The wild creatures of a place, with how often each is met: the species drawn by hand
/// that live there (more often), and the built species whose home it is. The camp stays
/// quiet.
pub fn wild_table(place: PlaceId) -> Vec<(SpeciesId, u8, u8, u32)> {
    let here = crate::data::place(place);
    if here.wild.is_empty() {
        return Vec::new();
    }
    let (min, max) = levels(place);
    let mut table: Vec<(SpeciesId, u8, u8, u32)> =
        here.wild.iter().map(|(s, a, b)| (*s, *a, *b, 6)).collect();
    table.extend(
        all()
            .iter()
            .filter(|k| k.homes.contains(&place))
            .map(|k| (k.species.id, min, max, 1)),
    );
    table
}

/// The names of the hand-drawn species, never taken again.
const TAKEN: [&str; 10] = [
    "fernu", "pebbo", "lumi", "ondo", "braiso", "plumo", "glimmi", "ruisso", "mousso", "ventou",
];

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// Every built species, in order (`SpeciesId::Kin(0)`…).
pub fn all() -> &'static [Kin] {
    static ALL: OnceLock<Vec<Kin>> = OnceLock::new();
    ALL.get_or_init(build)
}

/// Whether a species lives in the water: of the water, or a fish, a jellyfish, a crab, a
/// turtle or a frog. In the wild lands they are met in the lakes.
pub fn aquatic(species: SpeciesId) -> bool {
    let def = species.def();
    def.element == Element::Water
        || def.second == Some(Element::Water)
        || matches!(species, SpeciesId::Kin(i) if matches!(
            kin(i).look.plan,
            Plan::Fish | Plan::Jelly | Plan::Crab | Plan::Turtle | Plan::Frog
        ))
}

/// One built species.
pub fn kin(i: u16) -> &'static Kin {
    &all()[usize::from(i.min(COUNT - 1))]
}

fn build() -> Vec<Kin> {
    let mut used: Vec<String> = TAKEN.iter().map(|s| s.to_string()).collect();
    (0..COUNT)
        .map(|i| {
            // The elements turn, so that each has as many species.
            let element = Element::ALL[usize::from(i % 8)];
            let r = |n: u64, k: usize| roll(i, n, k);
            let body = match element {
                Element::Plant => [0, 5, 4, 7, 1][r(1, 5)],
                Element::Stone => [2, 5, 2, 0, 1][r(1, 5)],
                Element::Light => [3, 3, 4, 0, 6][r(1, 5)],
                Element::Water => [1, 7, 0, 7, 5][r(1, 5)],
                Element::Fire => [0, 1, 7, 5, 6][r(1, 5)],
                Element::Air => [6, 4, 3, 6, 0][r(1, 5)],
                Element::Fairy => [3, 4, 0, 6, 3][r(1, 5)],
                Element::Ice => [2, 0, 7, 5, 1][r(1, 5)],
            };
            let crest = match element {
                Element::Plant => [2, 2, 0, 5][r(2, 4)],
                Element::Stone => [4, 1, 0, 4][r(2, 4)],
                Element::Light => [5, 4, 0, 5][r(2, 4)],
                Element::Water => [0, 1, 0, 2][r(2, 4)],
                Element::Fire => [3, 3, 1, 0][r(2, 4)],
                Element::Air => [0, 2, 5, 1][r(2, 4)],
                Element::Fairy => [5, 4, 2, 5][r(2, 4)],
                Element::Ice => [4, 1, 4, 0][r(2, 4)],
            };
            let tail = match element {
                Element::Water => [4, 4, 1, 2][r(3, 4)],
                Element::Fire => [3, 3, 2, 0][r(3, 4)],
                Element::Plant => [1, 1, 2, 0][r(3, 4)],
                _ => [0, 1, 2, 0][r(3, 4)],
            };
            let wings = match (body, element) {
                (3 | 6, _) => 1 + r(4, 2) as u8,
                (_, Element::Air) => r(4, 3) as u8,
                _ => [0, 0, 0, 1][r(4, 4)],
            };
            let back = match element {
                Element::Stone => [1, 2, 3, 0][r(5, 4)],
                Element::Plant => [3, 0, 1, 0][r(5, 4)],
                _ => [0, 0, 1, 2, 0, 0][r(5, 6)],
            };
            let (bodies, accents) = colors(element);
            // The plan of its body: one that suits both its shape and its element.
            let plans: Vec<Plan> = Plan::of_body(body)
                .iter()
                .copied()
                .filter(|p| Plan::of_element(element).contains(p))
                .collect();
            let plans = if plans.is_empty() {
                Plan::of_body(body).to_vec()
            } else {
                plans
            };
            let look = Look {
                body,
                ears: r(6, 4) as u8,
                tail,
                crest,
                wings,
                back,
                pattern: r(7, 3) as u8,
                colors: [
                    bodies[r(8, bodies.len())],
                    ["#ffffff", "#fff4e0", "#f0fff0", "#eef6ff"][r(9, 4)],
                    accents[r(10, accents.len())],
                ],
                plan: plans[r(90, plans.len())],
                form: r(91, 256) as u8,
            };
            // Names: a first sound of its element, a middle one, and an ending per stage.
            let starts: [&str; 8] = match element {
                Element::Plant => ["fe", "mo", "li", "ver", "bou", "fo", "sy", "ra"],
                Element::Stone => ["pe", "gra", "ro", "ka", "bo", "du", "ter", "ma"],
                Element::Light => ["lu", "so", "ga", "ki", "be", "sel", "ti", "na"],
                Element::Water => ["on", "ru", "ma", "ne", "pla", "bu", "va", "ri"],
                Element::Fire => ["bra", "fla", "pi", "ca", "fu", "ro", "che", "ta"],
                Element::Air => ["plu", "ve", "ze", "ai", "no", "pa", "fi", "su"],
                Element::Fairy => ["fay", "lu", "pi", "mi", "ela", "ly", "fae", "ni"],
                Element::Ice => ["gi", "cri", "ne", "glo", "fri", "bli", "ki", "sno"],
            };
            let middles = [
                "", "ba", "li", "mo", "ri", "ta", "no", "su", "ki", "po", "ne", "lo",
            ];
            let ends = [
                ("o", "el", "aro"),
                ("i", "ia", "ira"),
                ("u", "ix", "ulon"),
                ("a", "ar", "aris"),
                ("ou", "ouk", "oukan"),
                ("y", "yn", "ynth"),
                ("en", "ena", "enor"),
                ("ok", "oka", "okar"),
            ];
            let mut n = 11;
            let (root, end) = loop {
                let root = format!("{}{}", starts[r(n, 8)], middles[r(n + 1, middles.len())]);
                let end = ends[r(n + 2, ends.len())];
                let key = format!("{root}{}", end.0);
                if !used.contains(&key) && key.len() >= 3 {
                    used.push(key);
                    break (root, end);
                }
                n += 3;
            };
            let names = [
                leak(capital(&format!("{root}{}", end.0))),
                leak(capital(&format!("{root}{}", end.1))),
                leak(capital(&format!("{root}{}", end.2))),
            ];
            let key = leak(format!("{root}{}", end.0));
            // Statistics from its shape, a little different for each.
            let (base, growth) = match body {
                2 | 5 => (stats(28, 10, 14, 6), stats(5, 2, 3, 1)),
                3 | 6 => (stats(20, 12, 9, 14), stats(3, 3, 2, 3)),
                4 => (stats(21, 11, 10, 13), stats(3, 2, 2, 3)),
                7 => (stats(23, 13, 9, 12), stats(3, 3, 2, 2)),
                _ => (stats(25, 11, 11, 10), stats(4, 2, 2, 2)),
            };
            let d = |n: u64| r(n, 5) as u16;
            let base = stats(
                base.hp + d(20) - 2,
                base.attack + d(21) / 2,
                base.defense + d(22) / 2,
                base.speed + d(23) / 2,
            );
            let homes = {
                let list = places(element);
                let a = r(30, list.len());
                let b = (a + 1 + r(31, list.len() - 1)) % list.len();
                [list[a], list[b]]
            };
            let sexes = match body {
                2 => [25, 25, 50],
                4 => [35, 35, 30],
                _ => [45, 45, 10],
            };
            // Almost one in two has a second element (plant and fairy, water and ice…).
            let second = (r(60, 20) < 9).then(|| {
                let others: Vec<Element> = Element::ALL
                    .iter()
                    .copied()
                    .filter(|e| *e != element)
                    .collect();
                others[r(61, others.len())]
            });
            // Most are common; a few are rare; one in forty is legendary, and stronger.
            let rarity = match r(62, 40) {
                0 => Rarity::Legendary,
                1..=5 => Rarity::Rare,
                6..=15 => Rarity::Uncommon,
                _ => Rarity::Common,
            };
            let boost = match rarity {
                Rarity::Legendary => 8,
                Rarity::Rare => 4,
                Rarity::Uncommon => 1,
                Rarity::Common => 0,
            };
            let base = stats(
                base.hp + boost * 2,
                base.attack + boost,
                base.defense + boost,
                base.speed + boost,
            );
            Kin {
                species: Species {
                    id: SpeciesId::Kin(i),
                    key,
                    element,
                    second,
                    rarity,
                    base,
                    growth,
                    learnset: learnset(element, matches!(body, 2 | 5) || r(40, 2) == 0),
                    favorite: [ItemId::SweetBerry, ItemId::SourBerry, ItemId::SpicyBerry][r(41, 3)],
                    sexes,
                },
                look,
                names,
                homes,
                habit: r(50, 4) as u8,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_hundred_and_eighty_three_species_all_different() {
        let all = all();
        assert_eq!(all.len(), usize::from(COUNT));
        let mut keys: Vec<&str> = all.iter().map(|k| k.species.key).collect();
        keys.extend(TAKEN);
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 493);
        for k in all {
            assert!(k.species.key.chars().all(|c| c.is_ascii_lowercase()));
            assert!(k.names.iter().all(|n| n.len() >= 3));
            assert_ne!(k.homes[0], k.homes[1]);
        }
        // Each element has its share.
        for e in Element::ALL {
            let n = all.iter().filter(|k| k.species.element == e).count();
            assert!(n >= 55, "{e:?}: {n}");
        }
        // Each element has bodies of many plans, and every plan is met many times.
        for e in Element::ALL {
            let mut plans: Vec<Plan> = all
                .iter()
                .filter(|k| k.species.element == e)
                .map(|k| k.look.plan)
                .collect();
            plans.sort_by_key(|p| *p as u8);
            plans.dedup();
            assert!(plans.len() >= 5, "{e:?}: {plans:?}");
        }
        for p in Plan::ALL {
            let n = all.iter().filter(|k| k.look.plan == p).count();
            assert!(n >= 10, "{p:?}: {n}");
        }
        // Many have two elements (plant and fairy…), a few are rare or legendary.
        let duals = all.iter().filter(|k| k.species.second.is_some()).count();
        assert!(duals > 150, "{duals}");
        assert!(all.iter().any(
            |k| k.species.element == Element::Plant && k.species.second == Some(Element::Fairy)
        ));
        let legend = all
            .iter()
            .filter(|k| k.species.rarity == Rarity::Legendary)
            .count();
        assert!((5..30).contains(&legend), "{legend}");
        // The same every time.
        assert_eq!(kin(17).names, all[17].names);
        // They live in the world, beside the species drawn by hand.
        let meadow = wild_table(PlaceId::Meadow);
        assert!(meadow.iter().any(|t| matches!(t.0, SpeciesId::Kin(_))));
        assert!(meadow.iter().any(|t| t.0 == SpeciesId::Pebbo));
        assert!(wild_table(PlaceId::Camp).is_empty());
    }
}
