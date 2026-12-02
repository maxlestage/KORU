//! The playable prototype: an island that runs the real game logic (`koru-core`, the
//! same Rust code the iOS and Android builds will use) in the browser, one tap at a time,
//! with every control on the side of the hand that plays. The game saves itself in the
//! browser after each tap.

use koru_core::text::{self, Lang as GameLang};
use koru_core::{Command, Event, Game, Hand, ItemId};
use paquets::prelude::*;

use crate::art::{CREATURES, creature, icon};
use crate::i18n::Lang;

/// The browser key of the save.
pub const SAVE_KEY: &str = "koru-save";

/// How many lines of the story stay on screen.
const LOG: usize = 5;

fn game_lang(lang: Lang) -> GameLang {
    match lang {
        Lang::Fr => GameLang::Fr,
        Lang::En => GameLang::En,
        Lang::Es => GameLang::Es,
    }
}

/// The drawing of a species of the game.
fn art(species: koru_core::SpeciesId, stage: u8, class: &str) -> String {
    let c = CREATURES
        .iter()
        .find(|c| c.key == species.key())
        .unwrap_or(&CREATURES[0]);
    creature(c, usize::from(stage), class)
}

fn bar(class: &str, value: u32, max: u32, label: &str) -> String {
    let pct = (value * 100).checked_div(max).unwrap_or(0);
    format!(
        r#"<div class="gbar {class}" role="meter" aria-label="{label}" aria-valuemin="0" aria-valuemax="{max}" aria-valuenow="{value}"><span style="width:{pct}%"></span></div>"#
    )
}

/// The animation that follows the last tap, from its events.
fn effect(events: &[Event]) -> &'static str {
    let has = |f: fn(&Event) -> bool| events.iter().any(f);
    if has(|e| matches!(e, Event::Evolved { .. })) {
        "fx-evolve"
    } else if has(|e| matches!(e, Event::Befriended { .. })) {
        "fx-friend"
    } else if has(|e| matches!(e, Event::Encounter { .. })) {
        "fx-meet"
    } else if has(|e| matches!(e, Event::Trust { .. } | Event::Petted { .. })) {
        "fx-love"
    } else if has(|e| {
        matches!(
            e,
            Event::Moved {
                side: koru_core::Side::Ally,
                ..
            }
        )
    }) {
        "fx-hit"
    } else if has(|e| matches!(e, Event::Arrived { .. } | Event::Rested)) {
        "fx-arrive"
    } else {
        "fx-none"
    }
}

/// The scene, as HTML: rebuilt after every tap so its animations play again.
fn scene(game: &Game, fx: &str, n: u32, lang: GameLang, t: &crate::i18n::Texts) -> String {
    let mut html = format!(r#"<div class="gscene {fx}" data-n="{n}">"#);
    if let Some(battle) = &game.battle {
        let wild = &battle.wild;
        html.push_str(&format!(
            r#"<div class="gfoe"><p class="gname"><strong>{}</strong> <span>{} {}</span></p>{}{}<p class="gsmall">{} {}/100</p>{}</div>"#,
            text::species(wild.species, wild.stage),
            t.play_level,
            wild.level,
            bar("gbar--hp", u32::from(wild.hp), u32::from(wild.max_hp()), t.play_energy),
            bar("gbar--trust", u32::from(battle.trust), 100, t.play_trust),
            t.play_trust,
            battle.trust,
            art(wild.species, wild.stage, if battle.resting { "gfoe__art is-resting" } else { "gfoe__art" }),
        ));
        if let Some(c) = game.lead().and_then(|l| game.team.get(l)) {
            html.push_str(&format!(
                r#"<div class="gally">{}<div><p class="gname"><strong>{}</strong> <span>{} {}</span></p>{}<p class="gsmall">{} {}/{}</p></div></div>"#,
                art(c.species, c.stage, "gally__art"),
                text::species(c.species, c.stage),
                t.play_level,
                c.level,
                bar("gbar--hp", u32::from(c.hp), u32::from(c.max_hp()), t.play_energy),
                t.play_energy,
                c.hp,
                c.max_hp()
            ));
        }
    } else {
        html.push_str(&format!(
            r#"<div class="gplace gplace--{:?}"><p class="gplace__zone">{}</p><p class="gplace__name">{}</p><p class="gplace__story">{}</p></div><ul class="gteam" aria-label="{}">"#,
            game.place,
            text::zone(koru_core::data::place(game.place).zone, lang),
            text::place(game.place, lang),
            text::place_story(game.place, lang),
            t.play_team
        ));
        for c in &game.team {
            html.push_str(&format!(
                r#"<li class="{}">{}<p class="gname"><strong>{}</strong> <span>{} {}</span></p>{}{}</li>"#,
                if c.can_evolve() { "gmate is-ready" } else { "gmate" },
                art(c.species, c.stage, "gmate__art"),
                text::species(c.species, c.stage),
                t.play_level,
                c.level,
                bar("gbar--hp", u32::from(c.hp), u32::from(c.max_hp()), t.play_energy),
                bar("gbar--bond", u32::from(c.bond), 100, t.bond),
            ));
        }
        html.push_str("</ul>");
    }
    html.push_str("</div>");
    html
}

/// Which buttons are the main ones (big), the others are smaller.
fn primary(command: &Command) -> bool {
    matches!(
        command,
        Command::Fight { .. }
            | Command::Explore
            | Command::Befriend { item: None }
            | Command::Evolve { .. }
            | Command::Rest
    )
}

fn command_icon(command: &Command) -> &'static str {
    match command {
        Command::Go { .. } => "right",
        Command::Explore => "compass",
        Command::Rest => "home",
        Command::Pet { .. } => "heart",
        Command::Evolve { .. } => "sparkles",
        Command::UseItem { .. } => "leaf",
        Command::Fight { .. } => "star",
        Command::Befriend { item: None } => "hand",
        Command::Befriend { .. } => "heart",
        Command::Switch { .. } => "mirror",
        Command::Leave => "down",
        _ => "pointer",
    }
}

/// The island: the whole prototype.
pub fn play(props: &str) -> Node {
    let lang = Lang::parse(props).unwrap_or(Lang::Fr);
    let t = lang.texts();
    let gl = game_lang(lang);
    let game = use_state(Game::new(2026));
    let log = use_state(vec![text::describe(
        &Event::QuestStarted {
            quest: koru_core::quest::QuestId::FirstSteps,
        },
        gl,
    )]);
    let fx = use_state(("fx-none", 0u32));
    let confirm = use_state(false);

    let play = move |command: Command| {
        let mut events = Vec::new();
        game.update(|g| events = g.apply(command).unwrap_or_default());
        if events.is_empty() {
            return;
        }
        fx.update(|f| *f = (effect(&events), f.1 + 1));
        log.update(|l| {
            l.extend(events.iter().map(|e| text::describe(e, gl)));
            let extra = l.len().saturating_sub(LOG);
            l.drain(..extra);
        });
        confirm.set(false);
        #[cfg(target_arch = "wasm32")]
        game.with(|g| crate::client::store(SAVE_KEY, Some(&g.save())));
    };

    let set_hand = move |hand: Hand| {
        let mut settings = game.with(|g| g.settings.clone());
        settings.hand = hand;
        game.update(|g| {
            let _ = g.apply(Command::Settings { settings });
        });
        #[cfg(target_arch = "wasm32")]
        game.with(|g| crate::client::store(SAVE_KEY, Some(&g.save())));
    };

    div()
        .class("game")
        .attr_dyn("data-hand", move || {
            game.with(|g| if g.settings.hand == Hand::Left { "left" } else { "right" }.to_owned())
        })
        .on_mount(move |_el| {
            #[cfg(target_arch = "wasm32")]
            if let Some(save) = crate::client::stored(SAVE_KEY)
                && let Ok(saved) = Game::load(&save)
            {
                game.set(saved);
                log.set(vec![t.play_welcome_back.to_owned()]);
            }
        })
        .child(div().class("gquest").attr("aria-live", "polite").html_dyn(move || {
            game.with(|g| match g.quests.active() {
                Some(q) => format!(
                    r#"<span class="gquest__icon" aria-hidden="true">📜</span><span><strong>{}</strong><br>{}</span>"#,
                    text::quest_title(q, gl),
                    text::quest_goal(q, gl)
                ),
                None => format!(r#"<span class="gquest__icon" aria-hidden="true">🏆</span><span><strong>{}</strong></span>"#, t.play_all_done),
            })
        }))
        .child(div().class("gstage").html_dyn(move || {
            let (class, n) = fx.get();
            game.with(|g| scene(g, class, n, gl, t))
        }))
        .child(ol().class("glog").attr("aria-live", "polite").attr("aria-label", t.play_story).children_dyn(move || {
            log.with(|l| {
                let last = l.len().saturating_sub(1);
                l.iter()
                    .enumerate()
                    .map(|(i, line)| li().class(if i == last { "is-new" } else { "" }).text(line.clone()).into())
                    .collect()
            })
        }))
        .child(div().class("gpad").children_dyn(move || {
            let (actions, labels) = game.with(|g| {
                let actions = g.actions();
                let labels: Vec<String> = actions.iter().map(|a| text::action(a, g, gl)).collect();
                (actions, labels)
            });
            actions
                .into_iter()
                .zip(labels)
                .map(|(command, label)| {
                    let class = if primary(&command) { "gbtn gbtn--main" } else { "gbtn" };
                    let ic = command_icon(&command);
                    button()
                        .class(class)
                        .attr("type", "button")
                        .on_click(move |_e| play(command.clone()))
                        .child(span().attr("aria-hidden", "true").html(icon(ic)))
                        .child(span().text(label))
                        .into()
                })
                .collect()
        }))
        .child(div().class("gbag").html_dyn(move || {
            game.with(|g| {
                let mut html = format!(r#"<strong>{}</strong> "#, t.play_bag);
                if g.inventory.is_empty() {
                    html.push_str(t.play_empty_bag);
                }
                for item in ItemId::ALL {
                    let n = g.count(item);
                    if n > 0 {
                        html.push_str(&format!(r#"<span class="gchip">{} × {n}</span>"#, text::item(item, gl)));
                    }
                }
                html
            })
        }))
        .child(
            div()
                .class("gsettings")
                .child(
                    div()
                        .class("gseg")
                        .attr("role", "group")
                        .attr("aria-label", t.play_hand)
                        .child(
                            button()
                                .attr("type", "button")
                                .attr_dyn("aria-pressed", move || game.with(|g| (g.settings.hand == Hand::Left).to_string()))
                                .on_click(move |_e| set_hand(Hand::Left))
                                .text(t.hand_left),
                        )
                        .child(
                            button()
                                .attr("type", "button")
                                .attr_dyn("aria-pressed", move || game.with(|g| (g.settings.hand == Hand::Right).to_string()))
                                .on_click(move |_e| set_hand(Hand::Right))
                                .text(t.hand_right),
                        ),
                )
                .child(
                    button()
                        .class("gtoggle")
                        .attr("type", "button")
                        .attr_dyn("aria-pressed", move || game.with(|g| g.settings.gentle.to_string()))
                        .on_click(move |_e| {
                            let mut settings = game.with(|g| g.settings.clone());
                            settings.gentle = !settings.gentle;
                            play(Command::Settings { settings });
                        })
                        .text(t.play_gentle),
                )
                .child(
                    button()
                        .class("gtoggle gtoggle--reset")
                        .attr("type", "button")
                        .on_click(move |_e| {
                            if confirm.get() {
                                game.set(Game::new(js_seed()));
                                log.set(vec![t.play_new_game.to_owned()]);
                                fx.update(|f| *f = ("fx-arrive", f.1 + 1));
                                confirm.set(false);
                                #[cfg(target_arch = "wasm32")]
                                crate::client::store(SAVE_KEY, None);
                            } else {
                                confirm.set(true);
                            }
                        })
                        .text_dyn(move || if confirm.get() { t.play_confirm } else { t.play_new }.to_owned()),
                ),
        )
        .into()
}

/// A seed for a new game: the clock in the browser, fixed on the server.
fn js_seed() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        2026
    }
}
