//! `cargo run --release -p koru-view --example preview -- <dir>`: draws previews of the
//! presentation without a browser: every place with the team, a battle, and every creature at
//! every stage. Portrait images, as on a phone.

use std::path::{Path, PathBuf};

use koru_core::{Command, Game, PlaceId, SpeciesId};
use koru_view::anim::Anim;
use koru_view::mesh::Place;
use koru_view::render::{Instance, render, stage_image};
use koru_view::stage::Camera;
use koru_view::{model, world};

fn shot(game: &Game, dir: &Path, name: &str, effect: Option<(Anim, f32)>) {
    let img = stage_image(game, 540, 960, 1.3, effect);
    std::fs::write(dir.join(format!("{name}.png")), img.to_png()).unwrap();
    println!("{name}.png");
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| "previews".into()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut game = Game::new(11);
    // A full team of three, then every place.
    game.team
        .push(koru_core::Creature::new(SpeciesId::NERION, 5));
    game.team
        .push(koru_core::Creature::new(SpeciesId::CENDRIL, 5));
    // A full team of seven, in the meadow.
    let mut seven = game.clone();
    for species in [
        SpeciesId::LUMINELLE,
        SpeciesId::PLUMAL,
        SpeciesId::LITHOR,
        SpeciesId::KORUVAL,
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

    // The open world, from the camp and from the meadow.
    let world = koru_view::chunk::valley();
    let mut walker = Game::new(5);
    std::fs::write(
        dir.join("open-camp.png"),
        koru_view::render::open_image(&walker, &world, 540, 960, 1.0).to_png(),
    )
    .unwrap();
    let meadow = koru_core::world::region(PlaceId::Meadow).center;
    walker
        .apply(Command::Walk {
            x: meadow[0],
            z: meadow[1] - 60,
        })
        .unwrap();
    std::fs::write(
        dir.join("open-meadow.png"),
        koru_view::render::open_image(&walker, &world, 540, 960, 1.0).to_png(),
    )
    .unwrap();
    // Along the stream, south of the river's heart.
    walker.position = [330, 500];
    std::fs::write(
        dir.join("open-stream.png"),
        koru_view::render::open_image(&walker, &world, 540, 960, 1.0).to_png(),
    )
    .unwrap();
    // The same stream, under a shower.
    walker.walked = koru_core::game::RAIN_FROM + 10;
    std::fs::write(
        dir.join("open-rain.png"),
        koru_view::render::open_image(&walker, &world, 540, 960, 1.0).to_png(),
    )
    .unwrap();
    // Then the rainbow, once the shower is over.
    walker.walked = koru_core::game::RAIN_TO + 10;
    std::fs::write(
        dir.join("open-rainbow.png"),
        koru_view::render::open_image(&walker, &world, 540, 960, 1.0).to_png(),
    )
    .unwrap();
    // The garden of the camp: a sprout, a young bush, and one ripe.
    let mut gardener = Game::new(5);
    gardener.walked = 3_000;
    for (item, planted) in [
        (koru_core::ItemId::SweetBerry, 3_000),
        (koru_core::ItemId::SourBerry, 2_000),
        (koru_core::ItemId::SpicyBerry, 0),
    ] {
        gardener
            .garden
            .push(koru_core::game::Plot { item, planted });
    }
    let g = koru_core::game::GARDEN;
    gardener.position = [g[0] - 20, g[1] - 50];
    std::fs::write(
        dir.join("open-garden.png"),
        koru_view::render::open_image(&gardener, &world, 540, 960, 1.0).to_png(),
    )
    .unwrap();
    println!(
        "open-camp.png\nopen-meadow.png\nopen-stream.png\nopen-rain.png\nopen-rainbow.png\nopen-garden.png"
    );

    // The ten great lands, two of their faces each: their heart, and a trace.
    let empty = model::Model {
        parts: Vec::new(),
        environment: None,
    };
    let (w, h) = (360u32, 300u32);
    let mut lands = vec![0u8; (w * 5 * h * 4 * 4) as usize];
    for (n, d) in koru_core::lands::LANDS.iter().enumerate() {
        for (k, at) in [
            [d.heart[0], d.heart[1] - 230],
            [d.traces[0][0], d.traces[0][1] - 160],
        ]
        .into_iter()
        .enumerate()
        {
            let mut game = Game::new(5);
            game.wilds.clear();
            game.loot.clear();
            game.position = at;
            let img = koru_view::render::open_image(&game, &empty, w, h, 1.0);
            let (cx, cy) = ((n % 5) as u32, (n / 5 * 2 + k) as u32);
            for y in 0..h {
                let from = (y * w * 4) as usize;
                let to = (((cy * h + y) * w * 5 + cx * w) * 4) as usize;
                let row = (w * 4) as usize;
                lands[to..to + row].copy_from_slice(&img.rgba[from..from + row]);
            }
        }
    }
    let lands = koru_view::texture::Image {
        width: w * 5,
        height: h * 4,
        rgba: lands,
    };
    std::fs::write(dir.join("lands.png"), lands.to_png()).unwrap();
    println!("lands.png");

    // Every creature at every stage, on a plain stage.
    let env = world::place(PlaceId::Meadow).environment.unwrap();
    // A little far back: the last forms stand tall.
    let camera = Camera {
        position: [0.0, 1.25, -4.2],
        target: [0.0, 0.8, 0.0],
        fov: 38.0,
    };
    // The built species: three of each of the thirty-two bodies, at their second stage.
    let (cell, cols, rows) = (180u32, 12u32, 8u32);
    let picks: Vec<SpeciesId> = koru_core::kin::Plan::ALL
        .iter()
        .flat_map(|plan| {
            koru_core::kin::all()
                .iter()
                .filter(move |k| k.stages[1].plan == *plan)
                .take(3)
                .map(|k| k.species.id)
        })
        .collect();
    let mut sheet = vec![0u8; (cell * cols * cell * rows * 4) as usize];
    let close = Camera {
        position: [0.0, 1.05, -3.3],
        target: [0.0, 0.76, 0.0],
        fov: 40.0,
    };
    for (n, species) in picks.into_iter().take((cols * rows) as usize).enumerate() {
        let m = model::creature(species, 1);
        let one = [Instance {
            model: &m,
            place: Place::at([0.0; 3]).rot([0.0, 20.0, 0.0]),
            effect: None,
        }];
        let img = render(&env, &close, &one, cell, cell, 0.7);
        let (cx, cy) = (n as u32 % cols, n as u32 / cols);
        for y in 0..cell {
            for x in 0..cell {
                let from = ((y * cell + x) * 4) as usize;
                let to = (((cy * cell + y) * cell * cols + cx * cell + x) * 4) as usize;
                sheet[to..to + 4].copy_from_slice(&img.rgba[from..from + 4]);
            }
        }
    }
    let sheet = koru_view::texture::Image {
        width: cell * cols,
        height: cell * rows,
        rgba: sheet,
    };
    std::fs::write(dir.join("kin-sheet.png"), sheet.to_png()).unwrap();
    println!("kin-sheet.png");

    // How the 151 species evolve, each its own way: the three forms of every line, four
    // lines to a row, in the order of the register (numbers 1 to 76, then the others).
    let everyone: Vec<SpeciesId> = SpeciesId::ALL.to_vec();
    for (part, lines) in everyone.chunks(76).enumerate() {
        let (cell, per_row) = (110u32, 4u32);
        let (cols, rows) = (per_row * 3, (lines.len() as u32).div_ceil(per_row));
        let mut sheet = vec![0u8; (cell * cols * cell * rows * 4) as usize];
        for (n, species) in lines.iter().enumerate() {
            for stage in 0..3u8 {
                let m = model::creature(*species, stage);
                let one = [Instance {
                    model: &m,
                    place: Place::at([0.0, 0.0, 0.0]).rot([0.0, 20.0, 0.0]),
                    effect: None,
                }];
                let far = Camera {
                    position: [0.0, 1.25, -3.9],
                    target: [0.0, 0.76, 0.0],
                    fov: 40.0,
                };
                let img = render(&env, &far, &one, cell, cell, 0.7);
                let cx = (n as u32 % per_row) * 3 + u32::from(stage);
                let cy = n as u32 / per_row;
                for y in 0..cell {
                    for x in 0..cell {
                        let from = ((y * cell + x) * 4) as usize;
                        let to = (((cy * cell + y) * cell * cols + cx * cell + x) * 4) as usize;
                        sheet[to..to + 4].copy_from_slice(&img.rgba[from..from + 4]);
                    }
                }
            }
        }
        let sheet = koru_view::texture::Image {
            width: cell * cols,
            height: cell * rows,
            rgba: sheet,
        };
        let name = format!("evolutions-{}.png", part + 1);
        std::fs::write(dir.join(&name), sheet.to_png()).unwrap();
        println!("{name}");
    }

    for species in [SpeciesId::KORUVAL, SpeciesId::CENDRIL, SpeciesId::NERION] {
        let models: Vec<_> = (0..3)
            .map(|stage| model::creature(species, stage))
            .collect();
        let instances: Vec<_> = models
            .iter()
            .enumerate()
            .map(|(i, m)| Instance {
                model: m,
                place: Place::at([(i as f32 - 1.0) * 1.45 - 0.15 + 0.15 * i as f32, 0.0, 0.0])
                    .rot([0.0, 15.0, 0.0]),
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
