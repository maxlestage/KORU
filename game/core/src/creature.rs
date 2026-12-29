//! A creature: its species, stage of evolution, level, energy, moves and its bond with
//! the player.

use serde::{Deserialize, Serialize};

use crate::data::{EVOLUTION, Element, MAX_LEVEL, MoveId, SpeciesId, Stats};

/// At most four moves: four big buttons, within reach of one thumb.
pub const MAX_MOVES: usize = 4;

/// A creature is male, female, or both: every one has its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    Male,
    Female,
    Both,
}

impl Sex {
    pub const ALL: [Sex; 3] = [Sex::Male, Sex::Female, Sex::Both];

    /// One sex for a creature of this species, from `roll` (0 to 1).
    pub fn of(species: SpeciesId, roll: f64) -> Sex {
        let w = species.def().sexes;
        let total = f64::from(w.iter().map(|x| u32::from(*x)).sum::<u32>().max(1));
        let mut at = roll.clamp(0.0, 0.999_999) * total;
        for (sex, weight) in Sex::ALL.iter().zip(w) {
            if at < f64::from(weight) {
                return *sex;
            }
            at -= f64::from(weight);
        }
        Sex::Both
    }

    /// The usual sign: ♂, ♀, or ⚥ for both.
    pub fn symbol(self) -> &'static str {
        match self {
            Sex::Male => "♂",
            Sex::Female => "♀",
            Sex::Both => "⚥",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Creature {
    pub species: SpeciesId,
    /// 0, 1 or 2.
    pub stage: u8,
    pub level: u16,
    /// Experience gathered toward the next level.
    pub xp: u32,
    /// Current energy; 0 means tired (never "defeated").
    pub hp: u16,
    pub moves: Vec<MoveId>,
    /// The bond with the player, 0 to 100.
    pub bond: u8,
    /// Male, female or both (older saves get one when they are loaded).
    #[serde(default)]
    pub sex: Option<Sex>,
    /// Put away: it stays in the team and comes out to fight, but does not follow the
    /// player through the world.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stowed: bool,
}

/// What happened when a creature gained experience.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Growth {
    pub levels: Vec<u16>,
    pub learned: Vec<MoveId>,
}

impl Creature {
    /// Gives it the moves of its species again, when it knows one that is not of it: its
    /// species took another element since the game was saved (lightning, darkness).
    pub fn refit(&mut self) {
        let own = self.species.def().learnset;
        if self.moves.iter().any(|m| own.iter().all(|(_, o)| o != m)) {
            self.moves = Creature::new(self.species, self.level).moves;
        }
    }

    pub fn new(species: SpeciesId, level: u16) -> Creature {
        let level = level.clamp(1, MAX_LEVEL);
        let mut moves: Vec<MoveId> = species
            .def()
            .learnset
            .iter()
            .filter(|(at, _)| u16::from(*at) <= level)
            .map(|(_, m)| *m)
            .collect();
        // The most recent moves are kept.
        let extra = moves.len().saturating_sub(MAX_MOVES);
        moves.drain(..extra);
        let mut creature = Creature {
            species,
            stage: 0,
            level,
            xp: 0,
            hp: 0,
            moves,
            bond: 0,
            sex: Some(Sex::of(species, 0.3)),
            stowed: false,
        };
        creature.hp = creature.stats().hp;
        creature
    }

    /// Male, female or both.
    pub fn sex(&self) -> Sex {
        self.sex.unwrap_or(Sex::Both)
    }

    /// Experience still needed for the next level (0 at the highest level).
    pub fn xp_left(&self) -> u32 {
        if self.level >= MAX_LEVEL {
            0
        } else {
            self.xp_to_next().saturating_sub(self.xp)
        }
    }

    pub fn element(&self) -> Element {
        self.species.def().element
    }

    /// Its second element, for the species that have two.
    pub fn second(&self) -> Option<Element> {
        self.species.def().second
    }

    /// Whether it is of this element (first or second).
    pub fn is(&self, e: Element) -> bool {
        self.element() == e || self.second() == Some(e)
    }

    /// The statistics at this level and stage (each stage adds 15 %).
    pub fn stats(&self) -> Stats {
        let def = self.species.def();
        let lv = u32::from(self.level.saturating_sub(1));
        let stage = 100 + 15 * u32::from(self.stage);
        // In u32: at level 500 the sums go past what u16 holds before the division.
        let calc = |base: u16, growth: u16| {
            let v = (u32::from(base) + u32::from(growth) * lv) * stage / 100;
            u16::try_from(v).unwrap_or(u16::MAX)
        };
        Stats {
            hp: calc(def.base.hp, def.growth.hp),
            attack: calc(def.base.attack, def.growth.attack),
            defense: calc(def.base.defense, def.growth.defense),
            speed: calc(def.base.speed, def.growth.speed),
        }
    }

    pub fn max_hp(&self) -> u16 {
        self.stats().hp
    }

    pub fn is_tired(&self) -> bool {
        self.hp == 0
    }

    pub fn restore(&mut self) {
        self.hp = self.max_hp();
    }

    /// Gives back `amount` energy (all of it with `u16::MAX`); returns what was healed.
    pub fn heal(&mut self, amount: u16) -> u16 {
        let before = self.hp;
        self.hp = self.hp.saturating_add(amount).min(self.max_hp());
        self.hp - before
    }

    pub fn add_bond(&mut self, amount: u8) {
        self.bond = self.bond.saturating_add(amount).min(100);
    }

    /// Experience needed to reach the next level.
    pub fn xp_to_next(&self) -> u32 {
        let l = u32::from(self.level);
        6 + 4 * l + l * l / 2
    }

    pub fn gain_xp(&mut self, amount: u32) -> Growth {
        let mut growth = Growth::default();
        if self.level >= MAX_LEVEL {
            return growth;
        }
        self.xp = self.xp.saturating_add(amount);
        while self.level < MAX_LEVEL && self.xp >= self.xp_to_next() {
            self.xp -= self.xp_to_next();
            let before = self.max_hp();
            self.level += 1;
            // Growing up restores what the new level adds.
            self.hp += self.max_hp() - before;
            growth.levels.push(self.level);
            for (at, mv) in self.species.def().learnset {
                if u16::from(*at) == self.level && !self.moves.contains(mv) {
                    if self.moves.len() >= MAX_MOVES {
                        self.moves.remove(0);
                    }
                    self.moves.push(*mv);
                    growth.learned.push(*mv);
                }
            }
        }
        if self.level >= MAX_LEVEL {
            self.xp = 0;
        }
        growth
    }

    /// Whether the creature can evolve now. Evolution is never automatic: the player
    /// chooses the moment.
    pub fn can_evolve(&self) -> bool {
        let Some((level, bond)) = EVOLUTION.get(usize::from(self.stage)) else {
            return false;
        };
        self.level >= u16::from(*level) && self.bond >= *bond
    }

    pub fn evolve(&mut self) -> bool {
        if !self.can_evolve() {
            return false;
        }
        let before = self.max_hp();
        self.stage += 1;
        self.hp += self.max_hp() - before;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_go_past_thirty_up_to_five_hundred() {
        let mut c = Creature::new(SpeciesId::KORUVAL, 30);
        assert!(c.xp_left() > 0, "level 30 is no longer the top");
        c.gain_xp(10_000);
        assert!(c.level > 30, "{}", c.level);
        // Every species, every stage, at the top: no overflow, and stronger than before.
        for species in SpeciesId::ALL {
            for stage in 0..=2 {
                let mut top = Creature::new(species, MAX_LEVEL);
                top.stage = stage;
                let mut low = Creature::new(species, 30);
                low.stage = stage;
                assert!(top.stats().hp > low.stats().hp, "{species:?}");
                assert!(top.stats().attack >= low.stats().attack, "{species:?}");
            }
        }
        let mut top = Creature::new(SpeciesId::KORUVAL, MAX_LEVEL - 1);
        top.gain_xp(u32::MAX / 2);
        assert_eq!(top.level, MAX_LEVEL);
        assert_eq!(top.xp_left(), 0);
    }

    #[test]
    fn grows_learns_and_evolves() {
        let mut c = Creature::new(SpeciesId::KORUVAL, 1);
        assert_eq!(c.moves, vec![MoveId::Bump, MoveId::LeafGust]);
        assert_eq!(c.hp, c.max_hp());
        let growth = c.gain_xp(500);
        assert!(c.level > 5);
        assert!(growth.learned.contains(&MoveId::Cheer));
        assert!(!c.can_evolve(), "the bond is still too weak");
        c.add_bond(30);
        assert!(c.evolve());
        assert_eq!(c.stage, 1);
        assert!(!c.evolve(), "stage 2 needs a higher level and bond");
        let high = Creature::new(SpeciesId::NERION, 20);
        assert_eq!(high.moves.len(), MAX_MOVES);
        assert!(high.moves.contains(&MoveId::Wave));
    }
}
