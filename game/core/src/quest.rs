//! Quests: short stories with one goal each, unlocked one after the other, each with a
//! reward. They can never fail.

use serde::{Deserialize, Serialize};

use crate::data::{ItemId, PlaceId, SpeciesId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuestId {
    FirstSteps,
    NewFriend,
    RiverSong,
    GrowTogether,
    DeepCave,
    NightLights,
    WindRider,
    FullJournal,
    /// What there is to do around the camp and by the water: fish, grow berries, steep
    /// a tea (each shown once, in between the others).
    FirstCatch,
    GreenThumb,
    WarmCup,
    /// The people of the villages: a favour, a duel, a favour in every village, a badge.
    HelpingHand,
    FirstDuel,
    FirstBadge,
    GoodNeighbour,
    /// The arenas go on: three badges, then eight, between the journal quests.
    ArenaTrio,
    ArenaTour,
    /// The journal goes on, for players who want to befriend every species: 12, 25,
    /// 50, 75, 100, 125 and all 151, each with a bigger gift.
    Journal12,
    Journal25,
    Journal50,
    Journal75,
    Journal100,
    Journal125,
    EveryFriend,
    /// The great lands: three seen, then all ten; a guardian calmed, then five, then ten.
    BeyondTheValley,
    FirstGuardian,
    TenLands,
    FiveGuardians,
    TenGuardians,
}

/// What a quest asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Visit(PlaceId),
    Befriend(Option<SpeciesId>),
    Evolve,
    Calm(u32),
    /// Befriend this many different species.
    Journal(usize),
    /// Do this many favours for people of the villages.
    Favors(usize),
    /// Win this many duels (arena challengers and champions count).
    Duels(usize),
    /// Win this many arena badges.
    Badges(usize),
    /// Set foot in this many great lands.
    Lands(usize),
    /// Calm the guardians of this many great lands.
    Guardians(usize),
    /// Fish once.
    Fish,
    /// Pick berries grown in the garden.
    Harvest,
    /// Steep a tea by the fire.
    Brew,
}

pub struct QuestDef {
    pub id: QuestId,
    pub goal: Goal,
    pub reward: &'static [(ItemId, u16)],
}

pub const QUESTS: [QuestDef; 29] = [
    QuestDef {
        id: QuestId::FirstSteps,
        goal: Goal::Visit(PlaceId::Meadow),
        reward: &[(ItemId::SweetBerry, 2)],
    },
    QuestDef {
        id: QuestId::NewFriend,
        goal: Goal::Befriend(None),
        reward: &[(ItemId::Tea, 2)],
    },
    QuestDef {
        id: QuestId::RiverSong,
        goal: Goal::Befriend(Some(SpeciesId::NERION)),
        reward: &[(ItemId::SourBerry, 3)],
    },
    QuestDef {
        id: QuestId::FirstCatch,
        goal: Goal::Fish,
        reward: &[(ItemId::SpicyBerry, 2)],
    },
    QuestDef {
        id: QuestId::GrowTogether,
        goal: Goal::Evolve,
        reward: &[(ItemId::GreatTea, 1)],
    },
    QuestDef {
        id: QuestId::GreenThumb,
        goal: Goal::Harvest,
        reward: &[(ItemId::SweetBerry, 2), (ItemId::SourBerry, 2)],
    },
    QuestDef {
        id: QuestId::DeepCave,
        goal: Goal::Calm(10),
        reward: &[(ItemId::GreatTea, 2), (ItemId::SpicyBerry, 3)],
    },
    QuestDef {
        id: QuestId::NightLights,
        goal: Goal::Befriend(Some(SpeciesId::LUMINELLE)),
        reward: &[(ItemId::SweetBerry, 3), (ItemId::Tea, 2)],
    },
    QuestDef {
        id: QuestId::WindRider,
        goal: Goal::Visit(PlaceId::Summit),
        reward: &[(ItemId::GreatTea, 2)],
    },
    QuestDef {
        id: QuestId::FullJournal,
        goal: Goal::Journal(6),
        reward: &[(ItemId::GreatTea, 3), (ItemId::SweetBerry, 5)],
    },
    QuestDef {
        id: QuestId::HelpingHand,
        goal: Goal::Favors(1),
        reward: &[(ItemId::Tea, 3)],
    },
    QuestDef {
        id: QuestId::WarmCup,
        goal: Goal::Brew,
        reward: &[(ItemId::GreatTea, 1), (ItemId::SpicyBerry, 2)],
    },
    QuestDef {
        id: QuestId::FirstDuel,
        goal: Goal::Duels(1),
        reward: &[(ItemId::SpicyBerry, 3), (ItemId::Tea, 2)],
    },
    QuestDef {
        id: QuestId::BeyondTheValley,
        goal: Goal::Lands(3),
        reward: &[(ItemId::AwakeningSeed, 1), (ItemId::GreatTea, 1)],
    },
    QuestDef {
        id: QuestId::Journal12,
        goal: Goal::Journal(12),
        reward: &[(ItemId::AwakeningSeed, 1), (ItemId::Tea, 3)],
    },
    QuestDef {
        id: QuestId::FirstGuardian,
        goal: Goal::Guardians(1),
        reward: &[(ItemId::AwakeningSeed, 2), (ItemId::Tea, 3)],
    },
    QuestDef {
        id: QuestId::Journal25,
        goal: Goal::Journal(25),
        reward: &[(ItemId::AwakeningSeed, 2), (ItemId::GreatTea, 2)],
    },
    QuestDef {
        id: QuestId::Journal50,
        goal: Goal::Journal(50),
        reward: &[(ItemId::AwakeningSeed, 3), (ItemId::GreatTea, 3)],
    },
    QuestDef {
        id: QuestId::TenLands,
        goal: Goal::Lands(10),
        reward: &[(ItemId::AwakeningSeed, 3), (ItemId::GreatTea, 3)],
    },
    QuestDef {
        id: QuestId::GoodNeighbour,
        goal: Goal::Favors(3),
        reward: &[(ItemId::AwakeningSeed, 1), (ItemId::GreatTea, 3)],
    },
    QuestDef {
        id: QuestId::Journal75,
        goal: Goal::Journal(75),
        reward: &[(ItemId::AwakeningSeed, 4), (ItemId::GreatTea, 4)],
    },
    QuestDef {
        id: QuestId::FirstBadge,
        goal: Goal::Badges(1),
        reward: &[(ItemId::AwakeningSeed, 1), (ItemId::GreatTea, 2)],
    },
    QuestDef {
        id: QuestId::FiveGuardians,
        goal: Goal::Guardians(5),
        reward: &[(ItemId::AwakeningSeed, 5), (ItemId::GreatTea, 4)],
    },
    QuestDef {
        id: QuestId::Journal100,
        goal: Goal::Journal(100),
        reward: &[(ItemId::AwakeningSeed, 5), (ItemId::GreatTea, 5)],
    },
    QuestDef {
        id: QuestId::ArenaTrio,
        goal: Goal::Badges(3),
        reward: &[(ItemId::AwakeningSeed, 3), (ItemId::GreatTea, 3)],
    },
    QuestDef {
        id: QuestId::Journal125,
        goal: Goal::Journal(125),
        reward: &[(ItemId::AwakeningSeed, 6), (ItemId::GreatTea, 6)],
    },
    QuestDef {
        id: QuestId::ArenaTour,
        goal: Goal::Badges(8),
        reward: &[(ItemId::AwakeningSeed, 6), (ItemId::GreatTea, 6)],
    },
    QuestDef {
        id: QuestId::TenGuardians,
        goal: Goal::Guardians(10),
        reward: &[(ItemId::AwakeningSeed, 10), (ItemId::GreatTea, 8)],
    },
    QuestDef {
        id: QuestId::EveryFriend,
        goal: Goal::Journal(crate::data::SpeciesId::ALL.len()),
        reward: &[(ItemId::AwakeningSeed, 10), (ItemId::GreatTea, 10)],
    },
];

impl QuestId {
    pub fn def(self) -> &'static QuestDef {
        QUESTS
            .iter()
            .find(|q| q.id == self)
            .expect("every quest is defined")
    }
}

/// The quests before those of the villages, in their order: what `done` counted in the
/// saves made then.
const FIRST_LIST: [QuestId; 15] = [
    QuestId::FirstSteps,
    QuestId::NewFriend,
    QuestId::RiverSong,
    QuestId::GrowTogether,
    QuestId::DeepCave,
    QuestId::NightLights,
    QuestId::WindRider,
    QuestId::FullJournal,
    QuestId::Journal12,
    QuestId::Journal25,
    QuestId::Journal50,
    QuestId::Journal75,
    QuestId::Journal100,
    QuestId::Journal125,
    QuestId::EveryFriend,
];

/// The quests of the villages, before those of the arenas: what `done` counted in the
/// saves of list 1.
const VILLAGE_LIST: [QuestId; 19] = [
    QuestId::FirstSteps,
    QuestId::NewFriend,
    QuestId::RiverSong,
    QuestId::GrowTogether,
    QuestId::DeepCave,
    QuestId::NightLights,
    QuestId::WindRider,
    QuestId::FullJournal,
    QuestId::HelpingHand,
    QuestId::FirstDuel,
    QuestId::Journal12,
    QuestId::Journal25,
    QuestId::Journal50,
    QuestId::GoodNeighbour,
    QuestId::Journal75,
    QuestId::FirstBadge,
    QuestId::Journal100,
    QuestId::Journal125,
    QuestId::EveryFriend,
];

/// The quests of the arenas, before those of the camp and the water: what `done`
/// counted in the saves of list 2.
const ARENA_LIST: [QuestId; 21] = [
    QuestId::FirstSteps,
    QuestId::NewFriend,
    QuestId::RiverSong,
    QuestId::GrowTogether,
    QuestId::DeepCave,
    QuestId::NightLights,
    QuestId::WindRider,
    QuestId::FullJournal,
    QuestId::HelpingHand,
    QuestId::FirstDuel,
    QuestId::Journal12,
    QuestId::Journal25,
    QuestId::Journal50,
    QuestId::GoodNeighbour,
    QuestId::Journal75,
    QuestId::FirstBadge,
    QuestId::Journal100,
    QuestId::ArenaTrio,
    QuestId::Journal125,
    QuestId::ArenaTour,
    QuestId::EveryFriend,
];

/// The quests of the camp and the water, before those of the great lands: what `done`
/// counted in the saves of list 3.
const WATER_LIST: [QuestId; 24] = [
    QuestId::FirstSteps,
    QuestId::NewFriend,
    QuestId::RiverSong,
    QuestId::FirstCatch,
    QuestId::GrowTogether,
    QuestId::GreenThumb,
    QuestId::DeepCave,
    QuestId::NightLights,
    QuestId::WindRider,
    QuestId::FullJournal,
    QuestId::HelpingHand,
    QuestId::WarmCup,
    QuestId::FirstDuel,
    QuestId::Journal12,
    QuestId::Journal25,
    QuestId::Journal50,
    QuestId::GoodNeighbour,
    QuestId::Journal75,
    QuestId::FirstBadge,
    QuestId::Journal100,
    QuestId::ArenaTrio,
    QuestId::Journal125,
    QuestId::ArenaTour,
    QuestId::EveryFriend,
];

/// The list of quests `done` counts in: 1 since the quests of the villages, 2 since
/// those of the arenas, 3 since those of the camp and the water, 4 since those of the
/// great lands.
const LIST: u8 = 4;

/// Where the player is in the quests.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "QuestsSave")]
pub struct Quests {
    /// How many quests are completed (the next one is the active one).
    pub done: usize,
    /// The list `done` counts in (older saves: 0, read again in the list of today).
    pub list: u8,
}

impl Default for Quests {
    fn default() -> Self {
        Quests {
            done: 0,
            list: LIST,
        }
    }
}

#[derive(Deserialize)]
struct QuestsSave {
    done: usize,
    #[serde(default)]
    list: u8,
}

impl From<QuestsSave> for Quests {
    /// An older save goes on right after its last quest done: the new quests before it
    /// count as done, the next ones come in turn.
    fn from(save: QuestsSave) -> Self {
        let done = if save.list >= LIST || save.done == 0 {
            save.done
        } else {
            let old: &[QuestId] = match save.list {
                0 => &FIRST_LIST,
                1 => &VILLAGE_LIST,
                2 => &ARENA_LIST,
                _ => &WATER_LIST,
            };
            let last = old[save.done.min(old.len()) - 1];
            QUESTS
                .iter()
                .position(|q| q.id == last)
                .map_or(0, |i| i + 1)
        };
        Quests { done, list: LIST }
    }
}

impl Quests {
    pub fn active(&self) -> Option<QuestId> {
        QUESTS.get(self.done).map(|q| q.id)
    }

    /// Whether the player got as far as `quest` (it is the active one, or done).
    pub fn reached(&self, quest: QuestId) -> bool {
        QUESTS
            .iter()
            .position(|q| q.id == quest)
            .is_some_and(|i| self.done >= i)
    }

    pub fn completed(&self) -> impl Iterator<Item = QuestId> + '_ {
        QUESTS[..self.done.min(QUESTS.len())].iter().map(|q| q.id)
    }
}
