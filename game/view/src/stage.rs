//! Staging: who stands where, where the camera looks, and which effect each event of the
//! game plays. The engine places the models and plays the effects; it decides nothing.

use koru_core::game::{Event, Side};
use koru_core::{Game, PlaceId};
use serde::Serialize;

use crate::anim::Anim;
use crate::mesh::V3;

/// Who an actor is on stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The creature in front during a battle, or the first of the team.
    Ally,
    /// The wild creature of a battle.
    Wild,
    /// Another creature of the team, while exploring.
    Team,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Actor {
    pub role: Role,
    /// The species key (`koruval`…), as in `koru_view_creature`.
    pub species: &'static str,
    pub stage: u8,
    pub position: V3,
    /// Rotation around the vertical axis, in degrees (0 faces the camera).
    pub yaw: f32,
    pub scale: f32,
    /// Resting (a calmed wild creature): leaning and still.
    pub resting: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Camera {
    pub position: V3,
    pub target: V3,
    pub fov: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Stage {
    /// The place to show (`Meadow`…), as in `koru_view_place`.
    pub place: PlaceId,
    pub battle: bool,
    pub actors: Vec<Actor>,
    pub camera: Camera,
}

/// The stage for the game as it is now.
pub fn stage(game: &Game) -> Stage {
    let mut actors = Vec::new();
    let actor = |role, c: &koru_core::Creature, position, yaw| Actor {
        role,
        species: c.species.key(),
        stage: c.stage,
        position,
        yaw,
        scale: 1.0,
        resting: false,
    };
    let camera;
    if let Some(battle) = &game.battle {
        if let Some(ally) = game.lead().and_then(|i| game.team.get(i)) {
            // Seen from behind, a little to the side: the player's companion.
            actors.push(actor(Role::Ally, ally, [-0.55, 0.0, 0.2], 150.0));
        }
        let mut wild = actor(Role::Wild, &battle.wild, [0.55, 0.0, 2.4], -20.0);
        wild.resting = battle.resting;
        actors.push(wild);
        camera = Camera {
            position: [-0.4, 1.7, -3.6],
            target: [0.25, 0.6, 1.6],
            fov: 50.0,
        };
    } else {
        // The first one in front, the others behind it in rows, like a small family
        // walking: up to seven.
        const SLOTS: [V3; 7] = [
            [0.0, 0.0, 0.4],
            [-0.72, 0.0, 1.4],
            [0.72, 0.0, 1.4],
            [-1.15, 0.0, 2.45],
            [0.0, 0.0, 2.35],
            [1.15, 0.0, 2.45],
            [0.0, 0.0, 3.4],
        ];
        const YAWS: [f32; 7] = [0.0, 18.0, -18.0, 25.0, 0.0, -25.0, 0.0];
        for (i, c) in game.team.iter().enumerate().take(SLOTS.len()) {
            let role = if i == 0 { Role::Ally } else { Role::Team };
            actors.push(actor(role, c, SLOTS[i], YAWS[i]));
        }
        let far = if game.team.len() > 3 { 1.25 } else { 1.0 };
        camera = Camera {
            position: [0.0, 1.6 * far, -3.9 * far],
            target: [0.0, 0.55, 1.4 + (far - 1.0) * 2.0],
            fov: 50.0,
        };
    }
    Stage {
        place: game.place,
        battle: game.battle.is_some(),
        actors,
        camera,
    }
}

/// Which actor an effect plays on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Ally,
    Wild,
    /// Every creature of the team on stage.
    Team,
}

/// An effect: a motion of an actor, or particles around it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Effect {
    pub target: Target,
    /// A motion of the actor (`Shake`, `Hop`, `Pop`), as a number for `koru_view_pose`.
    pub anim: Option<u32>,
    /// Particles: `heart` or `sparkle` (models of `koru_view_particle`), and how many.
    pub particles: Option<&'static str>,
    pub count: u32,
    /// Seconds after the tap.
    pub delay: f32,
    pub duration: f32,
    /// Vibrate the phone (when the player allows it).
    pub haptic: bool,
    /// An attack's projectiles (`leaf`, `drop`, `spark`, `pebble`, `orb`, `gust`,
    /// `star`): `count` of them fly from `source` to `target` in `duration` seconds.
    pub projectile: Option<&'static str>,
    pub source: Option<Target>,
    /// Which creature of the team, when the effect is on (or comes from) the ally: the
    /// whole team fights, the wild creature aims at one of them.
    pub slot: u8,
}

fn motion(target: Target, anim: Anim, delay: f32, duration: f32) -> Effect {
    Effect {
        target,
        anim: Some(anim as u32),
        particles: None,
        count: 0,
        delay,
        duration,
        haptic: false,
        projectile: None,
        source: None,
        slot: 0,
    }
}

fn particles(target: Target, name: &'static str, count: u32, delay: f32) -> Effect {
    Effect {
        target,
        anim: None,
        particles: Some(name),
        count,
        delay,
        duration: 1.3,
        haptic: false,
        projectile: None,
        source: None,
        slot: 0,
    }
}

/// The effects of the events of one tap, in order.
pub fn effects(events: &[Event]) -> Vec<Effect> {
    let mut out = Vec::new();
    let mut delay = 0.0;
    for event in events {
        let side = |s: &Side| {
            if *s == Side::Ally {
                Target::Ally
            } else {
                Target::Wild
            }
        };
        let other = |s: &Side| {
            if *s == Side::Ally {
                Target::Wild
            } else {
                Target::Ally
            }
        };
        match event {
            Event::Encounter { .. } | Event::RivalSends { .. } => {
                out.push(motion(Target::Wild, Anim::Hop, delay, 0.5))
            }
            Event::Moved {
                side: s,
                damage,
                mv,
                effect,
                slot,
                ..
            } => {
                // The attacker springs forward, its element flies to the target, and bursts.
                let kind = crate::model::projectile_of(koru_core::data::move_def(*mv).element);
                let strong = *effect == koru_core::data::Effect::Strong;
                let mut lunge = motion(side(s), Anim::Lunge, delay, 0.5);
                lunge.slot = *slot;
                out.push(lunge);
                out.push(Effect {
                    target: other(s),
                    anim: None,
                    particles: None,
                    count: if strong { 6 } else { 4 },
                    delay: delay + 0.15,
                    duration: 0.45,
                    haptic: false,
                    projectile: Some(kind),
                    source: Some(side(s)),
                    slot: *slot,
                });
                if *damage > 0 {
                    let mut hit = motion(other(s), Anim::Shake, delay + 0.6, 0.45);
                    hit.haptic = *s != Side::Ally;
                    hit.slot = *slot;
                    out.push(hit);
                    let burst: &'static str = match kind {
                        "leaf" => "leaf:burst",
                        "drop" => "drop:burst",
                        "spark" => "spark:burst",
                        "pebble" => "pebble:burst",
                        "orb" => "orb:burst",
                        "gust" => "gust:burst",
                        _ => "star:burst",
                    };
                    let mut burst =
                        particles(other(s), burst, if strong { 8 } else { 5 }, delay + 0.6);
                    burst.slot = *slot;
                    out.push(burst);
                }
                // The helpers of the team follow each other quickly.
                delay += if *s == Side::Ally && *slot > 0 {
                    0.55
                } else {
                    1.0
                };
            }
            Event::Healed { side: s, .. } => {
                out.push(particles(side(s), "sparkle", 4, delay));
                delay += 0.5;
            }
            Event::Guarding { side: s, .. } => {
                out.push(motion(side(s), Anim::Hop, delay, 0.5));
                delay += 0.4;
            }
            Event::Trust { favorite, .. } => {
                out.push(particles(
                    Target::Wild,
                    "heart",
                    if *favorite { 6 } else { 3 },
                    delay,
                ));
                delay += 0.4;
            }
            Event::Befriended { .. } => {
                let mut hearts = particles(Target::Wild, "heart", 10, delay);
                hearts.haptic = true;
                out.push(hearts);
                out.push(motion(Target::Wild, Anim::Hop, delay, 0.5));
                delay += 0.8;
            }
            Event::Petted { .. } => {
                out.push(motion(Target::Ally, Anim::Hop, delay, 0.5));
                out.push(particles(Target::Ally, "heart", 4, delay));
            }
            Event::LevelUp { .. } => {
                out.push(particles(Target::Ally, "sparkle", 6, delay));
                delay += 0.4;
            }
            // The evolution: the creature glows and changes for a while (see the director),
            // then the new form pops out in a burst of sparkles.
            Event::Evolved { slot, .. } => {
                let flash = delay + crate::director::EVOLVE_FLASH as f32;
                let mut pop = motion(Target::Ally, Anim::Pop, flash, 1.0);
                pop.haptic = true;
                pop.slot = *slot;
                out.push(pop);
                let mut shine = particles(Target::Ally, "sparkle", 12, flash + 0.05);
                shine.slot = *slot;
                out.push(shine);
                delay = flash + 0.9;
            }
            // Fishing: the water splashes by the companion; a catch shines, a bite comes
            // out of the water (its encounter follows).
            Event::Fished { catch } => {
                out.push(particles(Target::Ally, "drop:burst", 7, delay));
                if *catch == koru_core::game::Catch::Bite {
                    let mut splash = motion(Target::Ally, Anim::Shake, delay, 0.4);
                    splash.haptic = true;
                    out.push(splash);
                    delay += 0.5;
                } else {
                    out.push(motion(Target::Ally, Anim::Hop, delay + 0.3, 0.5));
                    out.push(particles(Target::Ally, "sparkle", 5, delay + 0.35));
                }
            }
            Event::Dived => {
                out.push(particles(Target::Ally, "drop:burst", 9, delay));
                delay += 0.4;
            }
            Event::Rested | Event::QuestCompleted { .. } => {
                out.push(motion(Target::Team, Anim::Hop, delay, 0.5));
                out.push(particles(Target::Team, "sparkle", 3, delay));
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use koru_core::{Command, ItemId};

    #[test]
    fn stages_the_camp_and_a_battle() {
        let mut game = Game::new(5);
        let s = stage(&game);
        assert_eq!(s.place, PlaceId::Camp);
        assert_eq!(s.actors.len(), 1);
        assert_eq!(s.actors[0].species, "koruval");
        for species in [
            koru_core::SpeciesId::NERION,
            koru_core::SpeciesId::LUMINELLE,
            koru_core::SpeciesId::PLUMAL,
            koru_core::SpeciesId::LITHOR,
            koru_core::SpeciesId::CENDRIL,
            koru_core::SpeciesId::NERION,
        ] {
            game.team.push(koru_core::Creature::new(species, 3));
        }
        assert_eq!(stage(&game).actors.len(), 7);
        game.team.truncate(1);

        game.apply(Command::Go {
            to: PlaceId::Meadow,
        })
        .unwrap();
        while game.battle.is_none() {
            game.apply(Command::Explore).unwrap();
        }
        let s = stage(&game);
        assert!(s.battle);
        assert_eq!(s.actors.iter().filter(|a| a.role == Role::Wild).count(), 1);
        let events = game
            .apply(Command::Befriend {
                item: Some(ItemId::SweetBerry),
            })
            .unwrap();
        let fx = effects(&events);
        assert!(fx.iter().any(|e| e.particles == Some("heart")));
        // An attack: a spring forward, its element flying, a burst on the target.
        let mut game = Game::new(9);
        game.apply(Command::Go {
            to: PlaceId::Meadow,
        })
        .unwrap();
        while game.battle.is_none() {
            game.apply(Command::Explore).unwrap();
        }
        let events = game.apply(Command::Fight { slot: 1 }).unwrap();
        let fx = effects(&events);
        assert!(fx.iter().any(|e| e.anim == Some(Anim::Lunge as u32)));
        assert!(
            fx.iter()
                .any(|e| e.projectile == Some("leaf") && e.source == Some(Target::Ally))
        );
        assert!(fx.iter().any(|e| e.particles == Some("leaf:burst")));
    }

    #[test]
    fn fishing_splashes_and_a_catch_shines() {
        use koru_core::game::Catch;
        let caught = effects(&[Event::Fished {
            catch: Catch::Item {
                item: ItemId::SweetBerry,
            },
        }]);
        assert!(caught.iter().any(|e| e.particles == Some("drop:burst")));
        assert!(caught.iter().any(|e| e.particles == Some("sparkle")));
        assert!(caught.iter().all(|e| e.target == Target::Ally));
        // A bite: a splash and a jolt, then the creature that bit hops out.
        let bite = effects(&[
            Event::Fished { catch: Catch::Bite },
            Event::Encounter {
                species: koru_core::SpeciesId::NERION,
                level: 3,
            },
        ]);
        assert!(bite.iter().any(|e| e.haptic));
        let hop = bite.iter().find(|e| e.target == Target::Wild).unwrap();
        assert!(hop.delay > 0.0);
        // Every particle named here has its model.
        for e in caught.iter().chain(&bite) {
            if let Some(name) = e.particles {
                assert!(crate::model::particle(name).is_some(), "{name}");
            }
        }
    }
}
