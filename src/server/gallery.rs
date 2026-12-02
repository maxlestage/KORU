//! « The world of KORU in 3D »: pictures of the game drawn on the server by the same Rust
//! presentation as the game itself (koru-view), so they always show the real thing. They
//! are drawn once, the first time they are asked for.

use std::sync::OnceLock;

use koru_core::{Command, Creature, Game, PlaceId, SpeciesId};
use koru_view::anim::Anim;

/// The pictures: their file name and the place they show (`None`: a battle).
pub const SHOTS: [(&str, Option<PlaceId>); 6] = [
    ("meadow", Some(PlaceId::Meadow)),
    ("battle", None),
    ("lake", Some(PlaceId::Lake)),
    ("cave", Some(PlaceId::Cave)),
    ("summit", Some(PlaceId::Summit)),
    ("camp", Some(PlaceId::Camp)),
];

pub const WIDTH: u32 = 432;
pub const HEIGHT: u32 = 768;

static IMAGES: OnceLock<Vec<(&'static str, Vec<u8>)>> = OnceLock::new();

/// A game with a team, at a place.
fn game(place: Option<PlaceId>) -> Game {
    let mut game = Game::new(11);
    game.quests.done = 4;
    for (species, level) in [(SpeciesId::Ondo, 5), (SpeciesId::Braiso, 5)] {
        game.team.push(Creature::new(species, level));
    }
    match place {
        Some(PlaceId::Meadow) => {
            for species in [
                SpeciesId::Lumi,
                SpeciesId::Plumo,
                SpeciesId::Pebbo,
                SpeciesId::Fernu,
            ] {
                game.team.push(Creature::new(species, 6));
            }
            game.place = PlaceId::Meadow;
        }
        Some(p) => game.place = p,
        None => {
            game.place = PlaceId::River;
            for _ in 0..50 {
                if game.battle.is_some() {
                    break;
                }
                let _ = game.apply(Command::Explore);
            }
        }
    }
    game
}

fn draw() -> Vec<(&'static str, Vec<u8>)> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = SHOTS
            .iter()
            .map(|(name, place)| {
                scope.spawn(move || {
                    let effect = place.is_none().then_some((Anim::Hop, 0.2));
                    let img =
                        koru_view::render::stage_image(&game(*place), WIDTH, HEIGHT, 1.3, effect);
                    (*name, img.to_png())
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a picture is drawn"))
            .collect()
    })
}

/// A picture by its name (`meadow`…), as PNG.
pub fn image(name: &str) -> Option<&'static [u8]> {
    IMAGES
        .get_or_init(draw)
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, png)| png.as_slice())
}
