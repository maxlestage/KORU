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
    /// The journal goes on, for players who want to befriend every species: 12, 25,
    /// 50, 100, 200, 300 and all 493, each with a bigger gift.
    Journal12,
    Journal25,
    Journal50,
    Journal100,
    Journal200,
    Journal300,
    EveryFriend,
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
}

pub struct QuestDef {
    pub id: QuestId,
    pub goal: Goal,
    pub reward: &'static [(ItemId, u16)],
}

pub const QUESTS: [QuestDef; 15] = [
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
        goal: Goal::Befriend(Some(SpeciesId::Ondo)),
        reward: &[(ItemId::SourBerry, 3)],
    },
    QuestDef {
        id: QuestId::GrowTogether,
        goal: Goal::Evolve,
        reward: &[(ItemId::GreatTea, 1)],
    },
    QuestDef {
        id: QuestId::DeepCave,
        goal: Goal::Calm(10),
        reward: &[(ItemId::GreatTea, 2), (ItemId::SpicyBerry, 3)],
    },
    QuestDef {
        id: QuestId::NightLights,
        goal: Goal::Befriend(Some(SpeciesId::Lumi)),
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
        id: QuestId::Journal12,
        goal: Goal::Journal(12),
        reward: &[(ItemId::AwakeningSeed, 1), (ItemId::Tea, 3)],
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
        id: QuestId::Journal100,
        goal: Goal::Journal(100),
        reward: &[(ItemId::AwakeningSeed, 4), (ItemId::GreatTea, 4)],
    },
    QuestDef {
        id: QuestId::Journal200,
        goal: Goal::Journal(200),
        reward: &[(ItemId::AwakeningSeed, 5), (ItemId::GreatTea, 5)],
    },
    QuestDef {
        id: QuestId::Journal300,
        goal: Goal::Journal(300),
        reward: &[(ItemId::AwakeningSeed, 6), (ItemId::GreatTea, 6)],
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

/// Where the player is in the quests.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Quests {
    /// How many quests are completed (the next one is the active one).
    pub done: usize,
}

impl Quests {
    pub fn active(&self) -> Option<QuestId> {
        QUESTS.get(self.done).map(|q| q.id)
    }

    pub fn completed(&self) -> impl Iterator<Item = QuestId> + '_ {
        QUESTS[..self.done.min(QUESTS.len())].iter().map(|q| q.id)
    }
}
