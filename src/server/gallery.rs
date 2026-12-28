//! « The world of KORU in 3D »: pictures of the open world drawn on the server by the same
//! Rust presentation as the game itself (koru-view), so they always show the real thing.
//! They are drawn once, in the background when the server starts.

use std::sync::OnceLock;

use koru_core::{Command, Creature, Game, PlaceId, SpeciesId};

/// What a picture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    /// The open world at the heart of a place, the team on the path.
    Place(PlaceId),
    /// Along the stream, south of the river's heart.
    Stream,
    /// A battle, over the ally's shoulder, its attack in flight.
    Battle,
    /// The whole world from the sky.
    World,
}

/// The pictures: their file name and what they show.
pub const SHOTS: [(&str, Shot); 6] = [
    ("camp", Shot::Place(PlaceId::Camp)),
    ("battle", Shot::Battle),
    ("meadow", Shot::Place(PlaceId::Meadow)),
    ("stream", Shot::Stream),
    ("lake", Shot::Place(PlaceId::Lake)),
    ("world", Shot::World),
];

pub const WIDTH: u32 = 432;
pub const HEIGHT: u32 = 768;

static IMAGES: OnceLock<Vec<(&'static str, Vec<u8>)>> = OnceLock::new();

/// A game with a team, where the picture is taken.
fn game(shot: Shot) -> Game {
    let mut game = Game::new(11);
    game.quests.done = 4;
    for (species, level) in [(SpeciesId::NERION, 5), (SpeciesId::CENDRIL, 5)] {
        game.team.push(Creature::new(species, level));
    }
    let heart = |p: PlaceId| koru_core::world::region(p).center;
    match shot {
        Shot::Place(place) => {
            if place == PlaceId::Meadow {
                for species in [SpeciesId::LUMINELLE, SpeciesId::AERION] {
                    game.team.push(Creature::new(species, 6));
                }
            }
            game.place = place;
            game.position = heart(place);
        }
        Shot::Stream => {
            game.place = PlaceId::River;
            game.position = [330, 500];
        }
        Shot::Battle => {
            // Cendril in front: its sparks glow in flight.
            game.team.swap(0, 2);
            let _ = game.apply(Command::Go {
                to: PlaceId::Meadow,
            });
            for _ in 0..50 {
                if game.battle.is_some() {
                    break;
                }
                let _ = game.apply(Command::Explore);
            }
        }
        Shot::World => {}
    }
    game
}

fn draw() -> Vec<(&'static str, Vec<u8>)> {
    // One picture after the other: each builds the land around it, and a small server
    // (512 MB) could not hold them all at once.
    let world = koru_view::chunk::valley();
    SHOTS
        .iter()
        .map(|(name, shot)| {
            let img = match shot {
                Shot::World => {
                    koru_view::render::aerial_image(&koru_view::open::open_world(), WIDTH, HEIGHT)
                }
                _ => koru_view::render::open_image(&game(*shot), &world, WIDTH, HEIGHT, 2.0),
            };
            (*name, img.to_png())
        })
        .collect()
}

/// Draws the pictures (and the characters' portraits) now, in the background, so that the
/// first visitor does not wait.
pub fn prepare() {
    std::thread::spawn(|| {
        IMAGES.get_or_init(draw);
        // Then the sheet of the characters' portraits, one after the other.
        let _ = super::everyone();
    });
}

/// A short fingerprint of the pictures, added to their addresses: a new gallery is never
/// hidden by a picture the browser kept.
pub fn version() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION.get_or_init(|| {
        let all: Vec<u8> = IMAGES
            .get_or_init(draw)
            .iter()
            .flat_map(|(_, png)| png.iter().copied())
            .collect();
        super::version(&all)
    })
}

/// The portrait of a creature by its file name (`koruval-0.webp`), drawn when it is first
/// asked for.
pub fn portrait(file: &str) -> Option<&'static [u8]> {
    static PORTRAITS: [[OnceLock<Vec<u8>>; 3]; SpeciesId::ALL.len()] =
        [const { [const { OnceLock::new() }; 3] }; SpeciesId::ALL.len()];
    let (key, stage) = file.strip_suffix(".webp")?.rsplit_once('-')?;
    let n = SpeciesId::ALL.iter().position(|s| s.key() == key)?;
    let stage: usize = stage.parse().ok().filter(|s| *s < 3)?;
    Some(PORTRAITS[n][stage].get_or_init(|| {
        koru_view::render::creature(SpeciesId::ALL[n], stage as u8, crate::art::PORTRAIT).to_webp()
    }))
}

/// A picture by its name (`meadow`…), as PNG.
pub fn image(name: &str) -> Option<&'static [u8]> {
    IMAGES
        .get_or_init(draw)
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, png)| png.as_slice())
}
