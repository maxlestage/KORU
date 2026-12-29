//! Plays many games with a simple, patient strategy and prints how they go:
//! `cargo run --example balance`. A tool to tune the difficulty.

use koru_core::quest::QuestId;
use koru_core::{Command, Event, Game, ItemId, PlaceId};

fn choose(game: &Game, tap: usize) -> Command {
    let mut actions = game.actions();
    // The places to walk to wait behind "Travel": the strategy sees them all.
    actions.extend(game.go_actions());
    actions.extend(game.around_actions());
    let has = |c: &Command| actions.contains(c);
    let tired = game.team.iter().any(|c| c.hp * 2 < c.max_hp());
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
        // Someone's creatures are not to befriend: fight to the end.
        if b.rival.is_none() && (b.resting || b.wild.hp * 2 < b.wild.max_hp()) {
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
    // The people of the villages, when in good shape: a favour asked (or brought), a duel.
    if !tired {
        for a in &actions {
            let ready = |id: &u32| {
                game.favors_asked()
                    .iter()
                    .any(|(n, _, count, have)| n.id == *id && have >= count)
            };
            let talk = match a {
                Command::Bring { .. } | Command::Meet { .. } => true,
                Command::Talk { id } if id % 16 == 3 => {
                    game.favor_open(*id) && (!game.asked.contains(id) || ready(id))
                }
                // Someone of a village or of an arena with a duel still to win.
                Command::Talk { id } if id % 16 == 4 || (9..=12).contains(&(id % 16)) => game
                    .nearby_people()
                    .iter()
                    .any(|n| n.id == *id && game.has_a_task(n)),
                _ => false,
            };
            if talk {
                return a.clone();
            }
        }
        // Outside a shop, only what a favour still needs is offered: buy it right here.
        if let Some(buy) = actions.iter().find(|a| matches!(a, Command::Buy { .. })) {
            return buy.clone();
        }
        // A quest of the villages: one tap to the nearest village, or arena.
        let arena = matches!(
            game.quests.active(),
            Some(QuestId::FirstBadge | QuestId::ArenaTrio | QuestId::ArenaTour)
        );
        let village = matches!(
            game.quests.active(),
            Some(QuestId::HelpingHand | QuestId::FirstDuel | QuestId::GoodNeighbour)
        );
        for (i, s) in game.heading().iter().enumerate() {
            if (village && i == 0 && s.kind != koru_core::story::SettlementKind::Arena)
                || (arena && s.kind == koru_core::story::SettlementKind::Arena)
            {
                return Command::Head { to: s.index };
            }
        }
    }
    // The great lands: what is done right here, then the next step of the quest.
    if !tired && game.battle.is_none() {
        let lands = matches!(
            game.quests.active(),
            Some(
                QuestId::BeyondTheValley
                    | QuestId::FirstGuardian
                    | QuestId::TenLands
                    | QuestId::FiveGuardians
                    | QuestId::TenGuardians
            )
        );
        let warden = |c: &Command| {
            matches!(c, Command::Talk { id }
                if game.nearby_people().iter().any(|n| n.id == *id && game.warden_waits(n)))
        };
        let step = actions
            .iter()
            .find(|c| matches!(c, Command::Observe { .. } | Command::Calm { .. }) || warden(c))
            .or_else(|| actions.iter().find(|c| matches!(c, Command::Land { .. })));
        if let Some(c) = step.filter(|_| lands) {
            return c.clone();
        }
    }
    // What there is to do by the water, at the garden and by the fire, as a player
    // would once a quest shows it.
    let quest = game.quests.active();
    // The garden and the tea need berries: fishing brings some.
    let berries: u16 = [ItemId::SweetBerry, ItemId::SourBerry, ItemId::SpicyBerry]
        .map(|i| game.count(i))
        .iter()
        .sum();
    let camp = matches!(quest, Some(QuestId::GreenThumb | QuestId::WarmCup));
    for a in &actions {
        let wanted = match a {
            Command::Fish => quest == Some(QuestId::FirstCatch) || (camp && berries < 2),
            Command::Harvest | Command::ToGarden | Command::Plant { .. } => {
                quest == Some(QuestId::GreenThumb)
            }
            Command::Brew { .. } => quest == Some(QuestId::WarmCup),
            // One tap to where the quest is done, or to where its species lives.
            Command::ToQuest | Command::Seek { .. } => true,
            Command::Go { to } => game.quest_way() == Some(*to),
            _ => false,
        };
        if wanted {
            return a.clone();
        }
    }
    let to = match quest {
        Some(QuestId::FirstCatch) => Some(PlaceId::River),
        Some(QuestId::GreenThumb | QuestId::WarmCup) if berries < 2 => Some(PlaceId::River),
        Some(QuestId::GreenThumb | QuestId::WarmCup) if game.place != PlaceId::Camp => {
            Some(PlaceId::Camp)
        }
        _ => None,
    };
    if let Some(to) = to
        && has(&Command::Go { to })
        && tap.is_multiple_of(2)
    {
        return Command::Go { to };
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
    let mut journal = 0usize;
    let mut kinds: std::collections::BTreeMap<String, u32> = Default::default();
    let mut places: std::collections::BTreeMap<String, u32> = Default::default();
    // The quest each game stopped at: where players would wait longest.
    let mut stops: std::collections::BTreeMap<String, u32> = Default::default();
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
        journal += game.journal.befriended.len();
        quests += game.quests.done;
        *stops
            .entry(format!("{:?}", game.quests.active()))
            .or_default() += 1;
        friends += game.team.len() + game.refuge.len() - 1;
        levels += u32::from(game.team[0].level);
        evolved += game.team.iter().filter(|c| c.stage > 0).count();
    }
    let n = games as f64;
    println!("{kinds:?}\n{places:?}\nstopped at {stops:?}");
    println!("after 900 taps, on average:");
    println!(
        "  quests done      {:.1} / {}",
        quests as f64 / n,
        koru_core::quest::QUESTS.len()
    );
    println!("  new friends      {:.1}", friends as f64 / n);
    println!("  journal          {:.1}", journal as f64 / n);
    println!("  lead level       {:.1}", f64::from(levels) / n);
    println!("  evolved          {:.1}", evolved as f64 / n);
    println!("  whole team tired {:.2} times", tired as f64 / n);
}
