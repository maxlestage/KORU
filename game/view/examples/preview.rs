//! `cargo run --release -p koru-view --example preview -- <dir>`: draws previews of the
//! presentation without Unity: every place with the team, a battle, and every creature at
//! every stage. Portrait images, as on a phone.

use std::path::{Path, PathBuf};

use koru_core::{Command, Game, PlaceId, SpeciesId};
use koru_view::anim::Anim;
use koru_view::mesh::Place;
use koru_view::render::{Instance, render};
use koru_view::stage::{Camera, stage};
use koru_view::{model, world};

fn shot(game: &Game, dir: &Path, name: &str, effect: Option<(Anim, f32)>) {
    let s = stage(game);
    let place = world::place(s.place);
    let models: Vec<_> = s
        .actors
        .iter()
        .map(|a| model::creature(koru_view::species(a.species).unwrap(), a.stage))
        .collect();
    let mut instances = vec![Instance {
        model: &place,
        place: Place::at([0.0; 3]),
        effect: None,
    }];
    for (a, m) in s.actors.iter().zip(&models) {
        instances.push(Instance {
            model: m,
            place: Place::at(a.position)
                .rot([0.0, a.yaw, if a.resting { 12.0 } else { 0.0 }])
                .uniform(a.scale),
            effect: if a.role == koru_view::stage::Role::Wild {
                effect
            } else {
                None
            },
        });
    }
    let img = render(
        place.environment.as_ref().unwrap(),
        &s.camera,
        &instances,
        540,
        960,
        1.3,
    );
    std::fs::write(dir.join(format!("{name}.png")), img.to_png()).unwrap();
    println!("{name}.png");
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "previews".into()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut game = Game::new(11);
    // A full team of three, then every place.
    game.team.push(koru_core::Creature::new(SpeciesId::Ondo, 5));
    game.team
        .push(koru_core::Creature::new(SpeciesId::Braiso, 5));
    // A full team of seven, in the meadow.
    let mut seven = game.clone();
    for species in [
        SpeciesId::Lumi,
        SpeciesId::Plumo,
        SpeciesId::Pebbo,
        SpeciesId::Fernu,
    ] {
        seven.team.push(koru_core::Creature::new(species, 6));
    }
    seven.place = PlaceId::Meadow;
    shot(&seven, &dir, "team-of-seven", None);
    game.quests.done = 4;
    for place in [
        PlaceId::Camp,
        PlaceId::Meadow,
        PlaceId::River,
        PlaceId::Grove,
        PlaceId::Cave,
        PlaceId::Cliffs,
        PlaceId::Lake,
        PlaceId::Summit,
    ] {
        game.place = place;
        shot(
            &game,
            &dir,
            &format!("place-{place:?}").to_lowercase(),
            None,
        );
    }
    game.place = PlaceId::River;
    while game.battle.is_none() {
        game.apply(Command::Explore).unwrap();
    }
    shot(&game, &dir, "battle", Some((Anim::Shake, 0.1)));

    // Every creature at every stage, on a plain stage.
    let env = world::place(PlaceId::Meadow).environment.unwrap();
    let camera = Camera {
        position: [0.0, 0.9, -3.2],
        target: [0.0, 0.55, 0.0],
        fov: 38.0,
    };
    for species in SpeciesId::ALL {
        let models: Vec<_> = (0..3)
            .map(|stage| model::creature(species, stage))
            .collect();
        let instances: Vec<_> = models
            .iter()
            .enumerate()
            .map(|(i, m)| Instance {
                model: m,
                place: Place::at([(i as f32 - 1.0) * 1.15, 0.0, 0.0]).rot([0.0, 15.0, 0.0]),
                effect: None,
            })
            .collect();
        let img = render(&env, &camera, &instances, 900, 420, 0.7);
        std::fs::write(
            dir.join(format!("creature-{}.png", species.key())),
            img.to_png(),
        )
        .unwrap();
        println!("creature-{}.png", species.key());
    }
}
