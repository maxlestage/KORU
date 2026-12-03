//! The little map at the top of the screen: what lies around the player, within a few
//! tens of metres, as marks placed from the player (metres east and south of them). The
//! engines draw it, turned so that the way the camera looks is up.

use koru_core::Game;
use koru_core::data::Mount;
use koru_core::world::{self, Point};
use serde::Serialize;

/// How far the map shows, in metres.
pub const RADIUS: f32 = 60.0;

/// The size of a cell of water on the map, in metres.
pub const WATER_CELL: f32 = 6.0;

/// What a mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Mark {
    /// A wild creature.
    Wild,
    /// A wild creature of a species already befriended.
    Friend,
    /// Someone to talk to.
    Person,
    /// The one the story asks to see now (also at the edge, when further away).
    Story,
    /// A bike, a motorbike or a quad waiting to be found.
    Mount(Mount),
    /// Something on the ground.
    Item,
    /// A house, a village, a town.
    Home,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Spot {
    pub mark: Mark,
    /// Metres east (x) and south (z) of the player.
    pub at: [f32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MiniMap {
    pub radius: f32,
    /// The deep water around: the centres of cells of [`WATER_CELL`] metres.
    pub water: Vec<[f32; 2]>,
    pub spots: Vec<Spot>,
}

/// The map around the player now.
pub fn minimap(game: &Game) -> MiniMap {
    let me = game.position;
    let rel = |p: Point| [(p[0] - me[0]) as f32 / 10.0, (p[1] - me[1]) as f32 / 10.0];
    let inside = |a: [f32; 2]| a[0].hypot(a[1]) <= RADIUS;
    let reach = (RADIUS * 10.0) as i32 + 60;
    let mut spots = Vec::new();
    for s in koru_core::story::settlements_near(me, reach) {
        let at = rel(s.at);
        if inside(at) {
            spots.push(Spot {
                mark: Mark::Home,
                at,
            });
        }
    }
    for l in &game.loot {
        let at = rel(l.at);
        if inside(at) {
            spots.push(Spot {
                mark: Mark::Item,
                at,
            });
        }
    }
    for p in koru_core::story::people_near(me, reach, game.story.chapter) {
        let at = rel(p.at);
        if inside(at) {
            spots.push(Spot {
                mark: Mark::Person,
                at,
            });
        }
    }
    for w in &game.wilds {
        let at = rel(w.at);
        if inside(at) {
            let mark = if game.journal.befriended.contains(&w.species) {
                Mark::Friend
            } else {
                Mark::Wild
            };
            spots.push(Spot { mark, at });
        }
    }
    for m in Mount::ALL {
        if game.mounts.contains(&m) {
            continue;
        }
        if let Some(p) = koru_core::story::parked(m) {
            let at = rel(p);
            if inside(at) {
                spots.push(Spot {
                    mark: Mark::Mount(m),
                    at,
                });
            }
        }
    }
    // The story: where to go next, at the edge of the map when further away.
    if let Some((p, _)) = game.story_target() {
        let mut at = rel(p);
        let d = at[0].hypot(at[1]);
        if d > RADIUS * 0.92 {
            at = [at[0] / d * RADIUS * 0.92, at[1] / d * RADIUS * 0.92];
        }
        spots.push(Spot {
            mark: Mark::Story,
            at,
        });
    }
    // The deep water around, cell by cell.
    let mut water = Vec::new();
    let n = (RADIUS / WATER_CELL).ceil() as i32;
    let cell = (WATER_CELL * 10.0) as i32;
    let (ox, oz) = (me[0].div_euclid(cell), me[1].div_euclid(cell));
    for i in -n..=n {
        for j in -n..=n {
            let p = [(ox + i) * cell + cell / 2, (oz + j) * cell + cell / 2];
            let at = rel(p);
            if at[0].hypot(at[1]) <= RADIUS + WATER_CELL && world::deep_water(p) {
                water.push(at);
            }
        }
    }
    MiniMap {
        radius: RADIUS,
        water,
        spots,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_shows_what_is_around() {
        let mut game = Game::new(21);
        // At the camp: Mamie Aroha, who starts the story, and the bike to find nearby.
        let map = minimap(&game);
        assert!(map.spots.iter().any(|s| s.mark == Mark::Story));
        assert!(map.spots.iter().any(|s| s.mark == Mark::Mount(Mount::Bike)));
        assert!(map.spots.iter().any(|s| s.mark == Mark::Person));
        for s in &map.spots {
            assert!(s.at[0].hypot(s.at[1]) <= RADIUS + 0.01, "{s:?}");
        }
        // In the meadow, creatures.
        let meadow = world::region(koru_core::PlaceId::Meadow).center;
        game.position = meadow;
        let map = minimap(&game);
        assert!(map.spots.iter().any(|s| s.mark == Mark::Wild));
        // A creature 20 m east of the player is 20 m east on the map.
        let w = game.wilds[0].clone();
        game.position = [w.at[0] - 200, w.at[1]];
        let map = minimap(&game);
        assert!(
            map.spots
                .iter()
                .any(|s| matches!(s.mark, Mark::Wild | Mark::Friend)
                    && (s.at[0] - 20.0).abs() < 0.01
                    && s.at[1].abs() < 0.01)
        );
        // By a lake: the water.
        let lake = (0..400)
            .flat_map(|i| (0..400).map(move |j| [-20_000 + i * 100, -20_000 + j * 100]))
            .find(|p| world::deep_water(*p))
            .expect("a lake");
        game.position = lake;
        assert!(!minimap(&game).water.is_empty());
    }
}
