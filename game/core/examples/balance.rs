//! Plays many games with a simple, patient strategy and prints how they go:
//! `cargo run --example balance`. A tool to tune the difficulty.

use koru_core::{Command, Event, Game, ItemId, PlaceId};

fn choose(game: &Game, tap: usize) -> Command {
    let mut actions = game.actions();
    // The places to walk to wait behind "Travel": the strategy sees them all.
    actions.extend(game.go_actions());
    actions.extend(game.around_actions());
    let has = |c: &Command| actions.contains(c);
    if let Some(b) = &game.battle {
        let lead = &game.team[game.lead().unwrap()];
        if lead.hp * 3 < lead.max_hp()
            && has(&Command::UseItem {
                item: ItemId::Tea,
                slot: game.lead().unwrap(),
            })
        {
            return Command::UseItem {
                item: ItemId::Tea,
                slot: game.lead().unwrap(),
            };
        }
        if b.resting || b.wild.hp * 2 < b.wild.max_hp() {
            let fav = b.wild.species.def().favorite;
            if has(&Command::Befriend { item: Some(fav) }) {
                return Command::Befriend { item: Some(fav) };
            }
            return Command::Befriend { item: None };
        }
        let best = (0..lead.moves.len())
            .max_by_key(|i| match koru_core::data::move_def(lead.moves[*i]).kind {
                koru_core::data::MoveKind::Damage { power } => power,
                _ => 0,
            })
            .unwrap();
        return Command::Fight { slot: best };
    }
    for a in &actions {
        if matches!(a, Command::Evolve { .. } | Command::Pet { .. }) {
            return a.clone();
        }
    }
    let tired = game.team.iter().any(|c| c.hp * 2 < c.max_hp());
    if tired && has(&Command::Rest) {
        return Command::Rest;
    }
    if tired {
        // Walk back toward the camp.
        let back = actions.iter().find(|a| {
            matches!(
                a,
                Command::Go {
                    to: PlaceId::Camp | PlaceId::Meadow
                }
            )
        });
        if let Some(a) = back {
            return a.clone();
        }
    }
    if has(&Command::Explore) && tap % 4 != 3 {
        return Command::Explore;
    }
    let goes: Vec<_> = actions
        .iter()
        .filter(|a| matches!(a, Command::Go { .. }))
        .collect();
    goes[(tap / 4) % goes.len()].clone()
}

fn main() {
    let (mut tired, mut quests, mut friends, mut levels, mut evolved) = (0, 0, 0, 0u32, 0);
    let games = 300;
    let mut kinds: std::collections::BTreeMap<String, u32> = Default::default();
    let mut places: std::collections::BTreeMap<String, u32> = Default::default();
    for seed in 0..games {
        let mut game = Game::new(seed);
        for tap in 0..900 {
            let command = choose(&game, tap);
            *places.entry(format!("{:?}", game.place)).or_default() += 1;
            for e in game.apply(command).expect("valid") {
                let k = format!("{e:?}");
                *kinds
                    .entry(k.split([' ', '{']).next().unwrap().to_owned())
                    .or_default() += 1;
                if e == Event::AllTired {
                    tired += 1;
                }
            }
        }
        quests += game.quests.done;
        friends += game.team.len() + game.refuge.len() - 1;
        levels += u32::from(game.team[0].level);
        evolved += game.team.iter().filter(|c| c.stage > 0).count();
    }
    let n = games as f64;
    println!("{kinds:?}\n{places:?}");
    println!("after 900 taps, on average:");
    println!(
        "  quests done      {:.1} / {}",
        quests as f64 / n,
        koru_core::quest::QUESTS.len()
    );
    println!("  new friends      {:.1}", friends as f64 / n);
    println!("  lead level       {:.1}", f64::from(levels) / n);
    println!("  evolved          {:.1}", evolved as f64 / n);
    println!("  whole team tired {:.2} times", tired as f64 / n);
}
