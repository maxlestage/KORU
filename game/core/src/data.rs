//! The data of the game: elements, species, moves, items and places. Everything is a
//! plain Rust value, checked at compile time; the engine only receives identifiers.

use serde::{Deserialize, Serialize};

use crate::quest::QuestId;

/// The eight elements. Each one is strong against some others (see [`effectiveness`]);
/// a species can have two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Element {
    Plant,
    Stone,
    Light,
    Water,
    Fire,
    Air,
    Fairy,
    Ice,
}

impl Element {
    pub const ALL: [Element; 8] = [
        Element::Plant,
        Element::Stone,
        Element::Light,
        Element::Water,
        Element::Fire,
        Element::Air,
        Element::Fairy,
        Element::Ice,
    ];
}

/// How well a move works against a creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Strong,
    Normal,
    Weak,
}

impl Effect {
    pub fn multiplier(self) -> f64 {
        match self {
            Effect::Strong => 1.5,
            Effect::Normal => 1.0,
            Effect::Weak => 0.67,
        }
    }
}

/// Who beats whom: a circle (plant → water → fire → plant) and a second one
/// (stone → fire, air → plant, light → air, stone → light…). A pair that is strong one
/// way is weak the other way.
const STRONG: [(Element, Element); 16] = [
    (Element::Fairy, Element::Stone),
    (Element::Fairy, Element::Fire),
    (Element::Light, Element::Fairy),
    (Element::Ice, Element::Plant),
    (Element::Ice, Element::Air),
    (Element::Fire, Element::Ice),
    (Element::Stone, Element::Ice),
    (Element::Plant, Element::Water),
    (Element::Water, Element::Fire),
    (Element::Fire, Element::Plant),
    (Element::Plant, Element::Stone),
    (Element::Stone, Element::Fire),
    (Element::Stone, Element::Light),
    (Element::Light, Element::Air),
    (Element::Air, Element::Plant),
    (Element::Fire, Element::Air),
];

/// How well a move works against a creature of one or two elements: both count (strong
/// against both stays strong, strong against one and weak against the other is normal).
pub fn effectiveness_both(
    attack: Option<Element>,
    defense: Element,
    second: Option<Element>,
) -> Effect {
    let score = |e: Effect| match e {
        Effect::Strong => 1,
        Effect::Normal => 0,
        Effect::Weak => -1,
    };
    let total = score(effectiveness(attack, defense))
        + second.map_or(0, |s| score(effectiveness(attack, s)));
    match total {
        t if t > 0 => Effect::Strong,
        t if t < 0 => Effect::Weak,
        _ => Effect::Normal,
    }
}

pub fn effectiveness(attack: Option<Element>, defense: Element) -> Effect {
    let Some(attack) = attack else {
        return Effect::Normal;
    };
    if STRONG.contains(&(attack, defense)) {
        Effect::Strong
    } else if STRONG.contains(&(defense, attack)) {
        Effect::Weak
    } else {
        Effect::Normal
    }
}

/// The four statistics of a creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    pub hp: u16,
    pub attack: u16,
    pub defense: u16,
    pub speed: u16,
}

// ----- Moves ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MoveId {
    Bump,
    Guard,
    Cheer,
    LeafGust,
    Pebble,
    Glow,
    Splash,
    Spark,
    Breeze,
    FernStorm,
    Landslide,
    Prism,
    Wave,
    Blaze,
    Gale,
    Twinkle,
    Starfall,
    Frost,
    Blizzard,
}

/// What a move does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MoveKind {
    /// Lowers the other creature's energy.
    Damage { power: u16 },
    /// Gives back a share (in %) of the user's energy.
    Heal { percent: u16 },
    /// Halves the next hit taken this turn. Always acts first.
    Guard,
}

pub struct MoveDef {
    pub id: MoveId,
    pub element: Option<Element>,
    pub kind: MoveKind,
}

pub const MOVES: [MoveDef; 19] = [
    MoveDef {
        id: MoveId::Twinkle,
        element: Some(Element::Fairy),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::Starfall,
        element: Some(Element::Fairy),
        kind: MoveKind::Damage { power: 75 },
    },
    MoveDef {
        id: MoveId::Frost,
        element: Some(Element::Ice),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::Blizzard,
        element: Some(Element::Ice),
        kind: MoveKind::Damage { power: 75 },
    },
    MoveDef {
        id: MoveId::Bump,
        element: None,
        kind: MoveKind::Damage { power: 35 },
    },
    MoveDef {
        id: MoveId::Guard,
        element: None,
        kind: MoveKind::Guard,
    },
    MoveDef {
        id: MoveId::Cheer,
        element: None,
        kind: MoveKind::Heal { percent: 30 },
    },
    MoveDef {
        id: MoveId::LeafGust,
        element: Some(Element::Plant),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::Pebble,
        element: Some(Element::Stone),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::Glow,
        element: Some(Element::Light),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::Splash,
        element: Some(Element::Water),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::Spark,
        element: Some(Element::Fire),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::Breeze,
        element: Some(Element::Air),
        kind: MoveKind::Damage { power: 45 },
    },
    MoveDef {
        id: MoveId::FernStorm,
        element: Some(Element::Plant),
        kind: MoveKind::Damage { power: 75 },
    },
    MoveDef {
        id: MoveId::Landslide,
        element: Some(Element::Stone),
        kind: MoveKind::Damage { power: 75 },
    },
    MoveDef {
        id: MoveId::Prism,
        element: Some(Element::Light),
        kind: MoveKind::Damage { power: 75 },
    },
    MoveDef {
        id: MoveId::Wave,
        element: Some(Element::Water),
        kind: MoveKind::Damage { power: 75 },
    },
    MoveDef {
        id: MoveId::Blaze,
        element: Some(Element::Fire),
        kind: MoveKind::Damage { power: 75 },
    },
    MoveDef {
        id: MoveId::Gale,
        element: Some(Element::Air),
        kind: MoveKind::Damage { power: 75 },
    },
];

pub fn move_def(id: MoveId) -> &'static MoveDef {
    MOVES
        .iter()
        .find(|m| m.id == id)
        .expect("every move is defined")
}

// ----- Items ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ItemId {
    SweetBerry,
    SourBerry,
    SpicyBerry,
    Tea,
    GreatTea,
    /// An awakening seed: the creature that eats it grows one level. Found here and there,
    /// several times.
    AwakeningSeed,
}

impl ItemId {
    pub const ALL: [ItemId; 6] = [
        ItemId::SweetBerry,
        ItemId::SourBerry,
        ItemId::SpicyBerry,
        ItemId::Tea,
        ItemId::GreatTea,
        ItemId::AwakeningSeed,
    ];

    /// What a merchant asks for it, in coins; they buy it back for half.
    pub fn price(self) -> u32 {
        match self {
            ItemId::SweetBerry => 10,
            ItemId::SourBerry | ItemId::SpicyBerry => 15,
            ItemId::Tea => 20,
            ItemId::GreatTea => 50,
            ItemId::AwakeningSeed => 300,
        }
    }

    /// What a merchant gives for it.
    pub fn resale(self) -> u32 {
        self.price() / 2
    }

    /// What merchants sell: every berry a favour can ask for, the teas, and the seed
    /// that wakes a creature up to evolve.
    pub const FOR_SALE: [ItemId; 6] = [
        ItemId::SweetBerry,
        ItemId::SourBerry,
        ItemId::SpicyBerry,
        ItemId::Tea,
        ItemId::GreatTea,
        ItemId::AwakeningSeed,
    ];

    /// The pocket of the bag it goes in.
    pub fn pocket(self) -> Pocket {
        match self {
            ItemId::SweetBerry | ItemId::SourBerry | ItemId::SpicyBerry => Pocket::Berries,
            ItemId::Tea | ItemId::GreatTea => Pocket::Teas,
            ItemId::AwakeningSeed => Pocket::Seeds,
        }
    }

    /// Berries are offered to wild creatures to earn their trust.
    pub fn is_berry(self) -> bool {
        matches!(
            self,
            ItemId::SweetBerry | ItemId::SourBerry | ItemId::SpicyBerry
        )
    }

    /// The energy a tea gives back: `None` for berries, `Some(u16::MAX)` for all of it.
    pub fn heal(self) -> Option<u16> {
        match self {
            ItemId::Tea => Some(30),
            ItemId::GreatTea => Some(u16::MAX),
            _ => None,
        }
    }
}

/// The pockets of the bag: the berries (to make friends), the teas (to give energy back)
/// and the seeds (to grow).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Pocket {
    Berries,
    Teas,
    Seeds,
}

impl Pocket {
    pub const ALL: [Pocket; 3] = [Pocket::Berries, Pocket::Teas, Pocket::Seeds];
}

// ----- Species -------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SpeciesId {
    Fernu,
    Pebbo,
    Lumi,
    Ondo,
    Braiso,
    Plumo,
    Glimmi,
    Ruisso,
    Mousso,
    Ventou,
    /// One of the 140 species built from their number (see [`crate::kin`]).
    Kin(u16),
}

impl SpeciesId {
    /// The 493 species of the game: the ten drawn by hand, then the 483 others.
    pub const ALL: [SpeciesId; 493] = {
        let mut all = [SpeciesId::Fernu; 493];
        let named = [
            SpeciesId::Fernu,
            SpeciesId::Pebbo,
            SpeciesId::Lumi,
            SpeciesId::Ondo,
            SpeciesId::Braiso,
            SpeciesId::Plumo,
            SpeciesId::Glimmi,
            SpeciesId::Ruisso,
            SpeciesId::Mousso,
            SpeciesId::Ventou,
        ];
        let mut i = 0;
        while i < named.len() {
            all[i] = named[i];
            i += 1;
        }
        let mut k = 0;
        while k < crate::kin::COUNT as usize {
            all[named.len() + k] = SpeciesId::Kin(k as u16);
            k += 1;
        }
        all
    };

    /// Its number in the bestiary, from 1: the ten drawn by hand, then the others.
    pub fn number(self) -> u16 {
        match self {
            SpeciesId::Kin(k) => 11 + k,
            named => SpeciesId::ALL[..10]
                .iter()
                .position(|s| *s == named)
                .map_or(0, |i| i as u16 + 1),
        }
    }

    pub fn def(self) -> &'static Species {
        match self {
            SpeciesId::Kin(i) => &crate::kin::kin(i).species,
            _ => SPECIES
                .iter()
                .find(|s| s.id == self)
                .expect("every species is defined"),
        }
    }

    /// One of the ten drawn by hand.
    pub fn is_named(self) -> bool {
        !matches!(self, SpeciesId::Kin(_))
    }

    /// A stable key for the engine's assets (`fernu`, `ondo`…).
    pub fn key(self) -> &'static str {
        self.def().key
    }
}

/// How often a species is met in the wild.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    /// One of a kind: met only very far away, or deep under the water.
    Legendary,
}

impl Rarity {
    /// How often it comes up, against the others.
    pub fn weight(self, deep: bool) -> u32 {
        match (self, deep) {
            (Rarity::Common, false) => 40,
            (Rarity::Uncommon, false) => 14,
            (Rarity::Rare, false) => 3,
            (Rarity::Legendary, false) => 0,
            (Rarity::Common, true) => 20,
            (Rarity::Uncommon, true) => 14,
            (Rarity::Rare, true) => 8,
            (Rarity::Legendary, true) => 1,
        }
    }

    /// Stars, for the bestiary.
    pub fn stars(self) -> &'static str {
        match self {
            Rarity::Common => "",
            Rarity::Uncommon => "★",
            Rarity::Rare => "★★",
            Rarity::Legendary => "★★★",
        }
    }
}

pub struct Species {
    pub id: SpeciesId,
    pub key: &'static str,
    pub element: Element,
    /// A second element, for some.
    pub second: Option<Element>,
    /// How often it is met.
    pub rarity: Rarity,
    /// At level 1.
    pub base: Stats,
    /// Added at each level.
    pub growth: Stats,
    /// The moves learned, and at which level.
    pub learnset: &'static [(u8, MoveId)],
    /// The berry it likes best: worth more trust.
    pub favorite: ItemId,
    /// How often a creature of this species is male, female or both (weights).
    pub sexes: [u8; 3],
}

const fn stats(hp: u16, attack: u16, defense: u16, speed: u16) -> Stats {
    Stats {
        hp,
        attack,
        defense,
        speed,
    }
}

/// Most species: as many males as females, and a few that are both.
const SEXES: [u8; 3] = [45, 45, 10];

pub const SPECIES: [Species; 10] = [
    Species {
        id: SpeciesId::Fernu,
        key: "fernu",
        element: Element::Plant,
        second: None,
        rarity: Rarity::Common,
        base: stats(24, 11, 11, 10),
        growth: stats(4, 2, 2, 2),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::LeafGust),
            (5, MoveId::Cheer),
            (12, MoveId::FernStorm),
        ],
        favorite: ItemId::SweetBerry,
        sexes: SEXES,
    },
    Species {
        id: SpeciesId::Pebbo,
        key: "pebbo",
        element: Element::Stone,
        second: None,
        rarity: Rarity::Common,
        base: stats(28, 10, 14, 6),
        growth: stats(5, 2, 3, 1),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Pebble),
            (5, MoveId::Guard),
            (12, MoveId::Landslide),
        ],
        favorite: ItemId::SourBerry,
        sexes: [25, 25, 50],
    },
    Species {
        id: SpeciesId::Lumi,
        key: "lumi",
        element: Element::Light,
        second: Some(Element::Fairy),
        rarity: Rarity::Uncommon,
        base: stats(20, 12, 9, 13),
        growth: stats(3, 3, 2, 3),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Glow),
            (5, MoveId::Cheer),
            (12, MoveId::Prism),
        ],
        favorite: ItemId::SweetBerry,
        sexes: SEXES,
    },
    Species {
        id: SpeciesId::Ondo,
        key: "ondo",
        element: Element::Water,
        second: None,
        rarity: Rarity::Common,
        base: stats(26, 11, 12, 8),
        growth: stats(4, 2, 2, 2),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Splash),
            (5, MoveId::Guard),
            (12, MoveId::Wave),
        ],
        favorite: ItemId::SourBerry,
        sexes: SEXES,
    },
    Species {
        id: SpeciesId::Braiso,
        key: "braiso",
        element: Element::Fire,
        second: None,
        rarity: Rarity::Common,
        base: stats(22, 13, 9, 11),
        growth: stats(3, 3, 2, 2),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Spark),
            (5, MoveId::Cheer),
            (12, MoveId::Blaze),
        ],
        favorite: ItemId::SpicyBerry,
        sexes: SEXES,
    },
    Species {
        id: SpeciesId::Plumo,
        key: "plumo",
        element: Element::Air,
        second: None,
        rarity: Rarity::Common,
        base: stats(21, 11, 10, 14),
        growth: stats(3, 2, 2, 3),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Breeze),
            (5, MoveId::Guard),
            (12, MoveId::Gale),
        ],
        favorite: ItemId::SweetBerry,
        sexes: SEXES,
    },
    Species {
        id: SpeciesId::Glimmi,
        key: "glimmi",
        element: Element::Light,
        second: Some(Element::Ice),
        rarity: Rarity::Uncommon,
        base: stats(19, 13, 8, 14),
        growth: stats(3, 3, 2, 3),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Glow),
            (5, MoveId::Guard),
            (12, MoveId::Prism),
        ],
        favorite: ItemId::SweetBerry,
        sexes: [40, 40, 20],
    },
    Species {
        id: SpeciesId::Ruisso,
        key: "ruisso",
        element: Element::Water,
        second: None,
        rarity: Rarity::Common,
        base: stats(25, 12, 10, 11),
        growth: stats(4, 2, 2, 2),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Splash),
            (5, MoveId::Cheer),
            (12, MoveId::Wave),
        ],
        favorite: ItemId::SpicyBerry,
        sexes: SEXES,
    },
    Species {
        id: SpeciesId::Mousso,
        key: "mousso",
        element: Element::Stone,
        second: Some(Element::Plant),
        rarity: Rarity::Uncommon,
        base: stats(30, 9, 15, 5),
        growth: stats(5, 2, 3, 1),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Pebble),
            (5, MoveId::Guard),
            (12, MoveId::Landslide),
        ],
        favorite: ItemId::SweetBerry,
        sexes: [30, 30, 40],
    },
    Species {
        id: SpeciesId::Ventou,
        key: "ventou",
        element: Element::Air,
        second: None,
        rarity: Rarity::Common,
        base: stats(20, 11, 9, 15),
        growth: stats(3, 2, 2, 3),
        learnset: &[
            (1, MoveId::Bump),
            (1, MoveId::Breeze),
            (5, MoveId::Cheer),
            (12, MoveId::Gale),
        ],
        favorite: ItemId::SourBerry,
        sexes: SEXES,
    },
];

/// The level and the bond needed to reach stage 1, then stage 2.
pub const EVOLUTION: [(u8, u8); 2] = [(6, 25), (14, 60)];

/// The highest level.
pub const MAX_LEVEL: u16 = 500;

// ----- Mounts --------------------------------------------------------------------------

/// What the player can ride to go faster: the team waits out of sight meanwhile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Mount {
    #[default]
    Horse,
    Bike,
    Motorbike,
    Quad,
}

impl Mount {
    pub const ALL: [Mount; 4] = [Mount::Horse, Mount::Bike, Mount::Motorbike, Mount::Quad];

    /// The one after it, to change without getting off.
    pub fn next(self) -> Mount {
        Mount::ALL[(self as usize + 1) % Mount::ALL.len()]
    }

    /// The horse is the player's from the start; the others wait somewhere to be found.
    pub fn found_at_start(self) -> bool {
        self == Mount::Horse
    }

    /// How many times faster than walking.
    pub fn speed(self) -> f32 {
        match self {
            Mount::Horse => 2.4,
            Mount::Bike => 2.0,
            Mount::Motorbike => 3.2,
            Mount::Quad => 2.8,
        }
    }

    /// Its name in model keys (`mount:horse`).
    pub fn key(self) -> &'static str {
        match self {
            Mount::Horse => "horse",
            Mount::Bike => "bike",
            Mount::Motorbike => "motorbike",
            Mount::Quad => "quad",
        }
    }
}

// ----- Places --------------------------------------------------------------------------

/// The places of the first zone, the Fern Glade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PlaceId {
    Camp,
    Meadow,
    River,
    Grove,
    Cave,
    Cliffs,
    Lake,
    Summit,
}

/// The zones of the world: each one a small group of places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Zone {
    /// The Fern Glade, where everything begins.
    FernGlade,
    /// The Windy Heights, opened once a creature has evolved.
    WindyHeights,
}

pub struct Place {
    pub id: PlaceId,
    pub neighbors: &'static [PlaceId],
    /// The creatures met here, with their levels.
    pub wild: &'static [(SpeciesId, u8, u8)],
    /// What can be found here.
    pub items: &'static [ItemId],
    /// Where the team can rest and be fully restored.
    pub camp: bool,
    pub zone: Zone,
    /// The quest to complete before the path opens.
    pub requires: Option<QuestId>,
}

pub const PLACES: [Place; 8] = [
    Place {
        id: PlaceId::Camp,
        neighbors: &[PlaceId::Meadow],
        // The camp stays a quiet place to rest.
        wild: &[],
        items: &[],
        camp: true,
        zone: Zone::FernGlade,
        requires: None,
    },
    Place {
        id: PlaceId::Meadow,
        neighbors: &[PlaceId::Camp, PlaceId::River, PlaceId::Grove],
        wild: &[
            (SpeciesId::Pebbo, 2, 3),
            (SpeciesId::Lumi, 2, 3),
            (SpeciesId::Ventou, 2, 4),
        ],
        items: &[
            ItemId::SweetBerry,
            ItemId::SpicyBerry,
            ItemId::AwakeningSeed,
        ],
        camp: false,
        zone: Zone::FernGlade,
        requires: None,
    },
    Place {
        id: PlaceId::River,
        neighbors: &[PlaceId::Meadow, PlaceId::Cave],
        wild: &[(SpeciesId::Ondo, 3, 5), (SpeciesId::Ruisso, 3, 5)],
        items: &[ItemId::SourBerry, ItemId::Tea, ItemId::AwakeningSeed],
        camp: false,
        zone: Zone::FernGlade,
        requires: None,
    },
    Place {
        id: PlaceId::Grove,
        neighbors: &[PlaceId::Meadow, PlaceId::Cave, PlaceId::Lake],
        wild: &[
            (SpeciesId::Braiso, 4, 6),
            (SpeciesId::Plumo, 4, 6),
            (SpeciesId::Mousso, 4, 6),
        ],
        items: &[ItemId::SweetBerry, ItemId::Tea, ItemId::AwakeningSeed],
        camp: false,
        zone: Zone::FernGlade,
        requires: None,
    },
    Place {
        id: PlaceId::Cave,
        neighbors: &[PlaceId::River, PlaceId::Grove, PlaceId::Cliffs],
        wild: &[
            (SpeciesId::Ondo, 6, 9),
            (SpeciesId::Braiso, 6, 9),
            (SpeciesId::Pebbo, 6, 9),
            (SpeciesId::Mousso, 6, 9),
            (SpeciesId::Glimmi, 6, 9),
        ],
        items: &[ItemId::Tea, ItemId::GreatTea, ItemId::SpicyBerry],
        camp: false,
        zone: Zone::FernGlade,
        requires: None,
    },
    Place {
        id: PlaceId::Cliffs,
        neighbors: &[PlaceId::Cave, PlaceId::Lake, PlaceId::Summit],
        wild: &[
            (SpeciesId::Plumo, 8, 11),
            (SpeciesId::Pebbo, 8, 11),
            (SpeciesId::Ventou, 8, 11),
        ],
        items: &[ItemId::SourBerry, ItemId::Tea],
        camp: false,
        zone: Zone::WindyHeights,
        requires: None,
    },
    Place {
        id: PlaceId::Lake,
        neighbors: &[PlaceId::Grove, PlaceId::Cliffs],
        wild: &[
            (SpeciesId::Lumi, 7, 10),
            (SpeciesId::Ondo, 8, 11),
            (SpeciesId::Glimmi, 7, 10),
            (SpeciesId::Ruisso, 8, 11),
        ],
        items: &[ItemId::SweetBerry, ItemId::Tea, ItemId::AwakeningSeed],
        // A second camp: never a long walk back to rest.
        camp: true,
        zone: Zone::WindyHeights,
        requires: None,
    },
    Place {
        id: PlaceId::Summit,
        neighbors: &[PlaceId::Cliffs],
        wild: &[
            (SpeciesId::Plumo, 11, 15),
            (SpeciesId::Lumi, 11, 15),
            (SpeciesId::Braiso, 11, 15),
            (SpeciesId::Ventou, 11, 15),
        ],
        items: &[ItemId::GreatTea, ItemId::SpicyBerry, ItemId::AwakeningSeed],
        camp: false,
        zone: Zone::WindyHeights,
        requires: None,
    },
];

pub fn place(id: PlaceId) -> &'static Place {
    PLACES
        .iter()
        .find(|p| p.id == id)
        .expect("every place is defined")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_element_has_strengths_and_weaknesses() {
        for e in Element::ALL {
            assert!(
                Element::ALL
                    .iter()
                    .any(|d| effectiveness(Some(e), *d) == Effect::Strong)
            );
            assert!(
                Element::ALL
                    .iter()
                    .any(|d| effectiveness(Some(*d), e) == Effect::Strong)
            );
        }
        assert_eq!(
            effectiveness(Some(Element::Water), Element::Fire),
            Effect::Strong
        );
        assert_eq!(
            effectiveness(Some(Element::Fire), Element::Water),
            Effect::Weak
        );
        assert_eq!(effectiveness(None, Element::Fire), Effect::Normal);
    }

    #[test]
    fn places_are_connected_both_ways() {
        for p in &PLACES {
            for n in p.neighbors {
                assert!(place(*n).neighbors.contains(&p.id), "{:?} ↔ {:?}", p.id, n);
            }
        }
        for s in SpeciesId::ALL {
            assert_eq!(s.def().learnset[0].0, 1);
        }
    }
}
