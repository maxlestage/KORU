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
}

/// What a quest asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Visit(PlaceId),
    Befriend(Option<SpeciesId>),
    Evolve,
    Calm(u32),
}

pub struct QuestDef {
    pub id: QuestId,
    pub goal: Goal,
    pub reward: &'static [(ItemId, u16)],
}

pub const QUESTS: [QuestDef; 5] = [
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
