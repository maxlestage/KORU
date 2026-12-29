//! The playable prototype: an island that runs the real game logic (`koru-core`, the
//! same Rust code the iOS and Android builds will use) in the browser, one tap at a time,
//! with every control on the side of the hand that plays. The game saves itself in the
//! browser after each tap.

use koru_core::text::{self, Lang as GameLang};
use koru_core::{Command, EdgeMark, Event, Game, Hand, ItemId};
use paquets::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

use crate::art::icon;
use crate::i18n::Lang;

/// The browser key of the save.
pub const SAVE_KEY: &str = "koru-save";
/// The last lines of the story, kept with the game.
pub const LOG_KEY: &str = "koru-log";
/// A save this version cannot read: kept aside, never written over.
pub const KEPT_KEY: &str = "koru-save-kept";

/// How many lines of the story stay on screen.
const LOG: usize = 5;
/// The bestiary, a page at a time: 151 cards were some 60 000 pixels to scroll through
/// with one hand before the settings, and 24 000 elements for the phone to hold.
const BEAST_PAGE: usize = 24;

fn game_lang(lang: Lang) -> GameLang {
    match lang {
        Lang::Fr => GameLang::Fr,
        Lang::En => GameLang::En,
        Lang::Es => GameLang::Es,
    }
}

/// The portrait of a species of the game.
fn art(species: koru_core::SpeciesId, stage: u8, class: &str) -> String {
    crate::art::creature_now(species, usize::from(stage), class)
}

fn bar(class: &str, value: u32, max: u32, label: &str) -> String {
    let pct = (value * 100).checked_div(max).unwrap_or(0);
    format!(
        r#"<div class="gbar {class}" role="meter" aria-label="{label}" aria-valuemin="0" aria-valuemax="{max}" aria-valuenow="{value}"><span style="width:{pct}%"></span></div>"#
    )
}

/// Male ♂, female ♀ or both ⚥: the sign, with its name for screen readers.
fn sex(c: &koru_core::Creature, lang: GameLang) -> String {
    let s = c.sex();
    let name = text::ui(
        match s {
            koru_core::creature::Sex::Male => "male",
            koru_core::creature::Sex::Female => "female",
            koru_core::creature::Sex::Both => "both",
        },
        lang,
    );
    format!(
        r#"<span class="gsex gsex--{s:?}" title="{name}" aria-label="{name}">{}</span>"#,
        s.symbol()
    )
}

/// Experience toward the next level.
fn xp(c: &koru_core::Creature, lang: GameLang) -> String {
    bar(
        "gbar--xp",
        c.xp,
        c.xp_to_next().max(1),
        text::ui("xp", lang),
    )
}

/// The close button of the bag, and of the big map.
const BAG_CLOSE: &str = ".gbagpanel:not(.gbigmap) .gbagpanel__head .gmini";
const BIG_MAP_CLOSE: &str = ".gbigmap .gbagpanel__head .gmini";
/// "Hold duration": a click this soon (ms) after the finger went up comes from that touch.
#[cfg(target_arch = "wasm32")]
const HOLD_CLICK: f64 = 500.0;
/// "Hold duration": the buttons of the game that are held (the same as in the style).
#[cfg(target_arch = "wasm32")]
const HOLDABLE: &str = ".gpad .gbtn, .gbagitem .gmini, .gcard__actions .gmini, .gbeast__seek, .gbeast__listen, .gmore__btn, .gsetting__listen, .gchoose:not(.gchoose--next)";

/// Gives the focus to an element at the next frame (in the browser only).
/// With "hold duration", the browser's own click just after a touch: not a choice (the
/// click of a long enough touch was made when the finger came up; a short one does not
/// count). The buttons that only speak or show more ask it too: they spoke twice.
fn after_a_touch() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        !HELD.with(std::cell::Cell::get)
            && crate::client::now_ms() - PRESS.with(std::cell::Cell::get).1 < HOLD_CLICK
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}

/// Scrolls to `to` and puts the focus on `focus` (for a keyboard or a screen reader).
fn jump_to(to: &'static str, focus: &'static str) {
    // At once, not smoothly: the bestiary's cards take their height as they pass, and
    // moved the end of a smooth scroll (a long one, too, for those who feel motion).
    #[cfg(target_arch = "wasm32")]
    if let Some(el) = crate::client::document().query_selector(to).ok().flatten() {
        let root = crate::client::document()
            .document_element()
            .and_then(|r| r.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(r) = &root {
            let _ = r.style().set_property("scroll-behavior", "auto");
        }
        el.scroll_into_view();
        if let Some(r) = &root {
            let _ = r.style().remove_property("scroll-behavior");
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = to;
    focus_soon(focus);
}

fn focus_soon(selector: &'static str) {
    #[cfg(target_arch = "wasm32")]
    crate::client::focus_soon(selector);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = selector;
}

thread_local! {
    /// The last evolution: the species, from and to which form (for its banner).
    static EVOLVED: std::cell::Cell<Option<(koru_core::SpeciesId, u8, u8)>> = const { std::cell::Cell::new(None) };
}

/// The animation that follows the last tap, from its events.
fn effect(events: &[Event]) -> &'static str {
    let has = |f: fn(&Event) -> bool| events.iter().any(f);
    if has(|e| matches!(e, Event::Evolved { .. })) {
        "fx-evolve"
    } else if has(|e| matches!(e, Event::Befriended { .. })) {
        "fx-friend"
    } else if has(|e| matches!(e, Event::Encounter { .. } | Event::RivalSends { .. })) {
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
    // An evolution: a flash of light, and the old name becoming the new one.
    if fx == "fx-evolve"
        && let Some((species, from, to)) = EVOLVED.with(std::cell::Cell::get)
    {
        html.push_str(&format!(
            r#"<div class="gevolve" aria-hidden="true"><span class="gevolve__from">{}</span><b>✨</b><span class="gevolve__to">{}</span></div>"#,
            text::species(species, from),
            text::species(species, to),
        ));
    }
    if let Some(battle) = &game.battle {
        let wild = &battle.wild;
        // The opening of the battle: the two names meet in the middle.
        if fx == "fx-meet"
            && let Some(c) = game.lead().and_then(|l| game.team.get(l))
        {
            html.push_str(&format!(
                r#"<div class="gversus" aria-hidden="true"><span class="gversus__ally">{}</span><b>⚔</b><span class="gversus__foe">{}</span></div>"#,
                text::species(c.species, c.stage),
                text::species(wild.species, wild.stage),
            ));
        }
        // Against Maël: no trust to win, his team instead.
        let under = match text::rival_team(battle, lang) {
            Some(team) => format!(r#"<p class="gsmall grival">{team}</p>"#),
            None => format!(
                r#"{}<p class="gsmall">{} {}/100</p>"#,
                bar("gbar--trust", u32::from(battle.trust), 100, t.play_trust),
                t.play_trust,
                battle.trust
            ),
        };
        html.push_str(&format!(
            r#"<div class="gfoe"><p class="gname"><strong>{}</strong> {} <span>{} {}</span></p>{}{}{}</div>"#,
            text::species(wild.species, wild.stage),
            sex(wild, lang),
            t.play_level,
            wild.level,
            bar("gbar--hp", u32::from(wild.hp), u32::from(wild.max_hp()), t.play_energy),
            under,
            art(wild.species, wild.stage, if battle.resting { "gfoe__art is-resting" } else { "gfoe__art" }),
        ));
        if let Some(c) = game.lead().and_then(|l| game.team.get(l)) {
            html.push_str(&format!(
                r#"<div class="gally">{}<div><p class="gname"><strong>{}</strong> {} <span>{} {}</span></p>{}<p class="gsmall">{} {}/{}</p>{}<p class="gsmall">{} {}/{}</p></div></div>"#,
                art(c.species, c.stage, "gally__art"),
                text::species(c.species, c.stage),
                sex(c, lang),
                t.play_level,
                c.level,
                bar("gbar--hp", u32::from(c.hp), u32::from(c.max_hp()), t.play_energy),
                t.play_energy,
                c.hp,
                c.max_hp(),
                xp(c, lang),
                text::ui("xp", lang),
                c.xp,
                c.xp_to_next()
            ));
        }
    } else {
        html.push_str(&format!(
            r#"<div class="gplace gplace--{:?}"><p class="gplace__zone">{}</p><p class="gplace__name">{}</p>{}<p class="gplace__story">{}</p></div><ul class="gteam" aria-label="{}">"#,
            game.place,
            text::whereabouts(game, lang).0,
            text::whereabouts(game, lang).1,
            // The weather in words too: the rain is not only something to see.
            if game.raining() {
                format!(r#"<p class="gplace__weather">{}</p>"#, text::ui("raining", lang))
            } else if game.rainbow() {
                format!(r#"<p class="gplace__weather">{}</p>"#, text::ui("rainbow", lang))
            } else {
                String::new()
            },
            text::whereabouts(game, lang).2,
            t.play_team
        ));
        for c in &game.team {
            html.push_str(&format!(
                r#"<li class="{}">{}<p class="gname"><strong>{}</strong> {} <span>{} {}</span></p>{}{}{}</li>"#,
                if c.can_evolve() { "gmate is-ready" } else { "gmate" },
                art(c.species, c.stage, "gmate__art"),
                text::species(c.species, c.stage),
                sex(c, lang),
                t.play_level,
                c.level,
                bar("gbar--hp", u32::from(c.hp), u32::from(c.max_hp()), t.play_energy),
                bar("gbar--bond", u32::from(c.bond), 100, t.bond),
                xp(c, lang),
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
            | Command::BackToBattle
            | Command::Shelter
            | Command::TouchSign
            | Command::Choose { .. }
            | Command::Decide
    )
}

/// The picture a label starts with, and the rest: « ⚔ Défier Sacha » → (⚔, Défier Sacha).
/// None when the first word is a word.
fn lead_emoji(label: &str) -> Option<(&str, &str)> {
    let (first, rest) = label.split_once(' ')?;
    let picture = !first.is_empty() && first.chars().all(|c| !c.is_alphanumeric() && !c.is_ascii());
    (picture && !rest.trim().is_empty()).then_some((first, rest.trim_start()))
}

fn command_icon(command: &Command) -> &'static str {
    match command {
        Command::Go { .. }
        | Command::Follow
        | Command::Bring { .. }
        | Command::Head { .. }
        | Command::Land { .. }
        | Command::News { .. }
        | Command::Meet { .. }
        | Command::ToQuest => "right",
        Command::Explore => "compass",
        Command::Rest | Command::Shelter => "home",
        Command::Pet { .. } => "heart",
        Command::Observe { .. } => "compass",
        Command::Evolve { .. } | Command::Calm { .. } => "sparkles",
        Command::UseItem { .. } => "leaf",
        Command::Fish => "fish",
        Command::Plant { .. } | Command::Harvest | Command::ToGarden | Command::Brew { .. } => {
            "leaf"
        }
        Command::Fight { .. } | Command::BackToBattle => "star",
        Command::Befriend { item: None } | Command::BefriendOn => "hand",
        Command::Befriend { .. } => "heart",
        Command::Switch { .. } => "mirror",
        Command::Leave | Command::GetOff | Command::CloseShop => "down",
        Command::Ride { .. } | Command::FightOn => "speed",
        Command::Buy { .. }
        | Command::Sell { .. }
        | Command::BuyBack { .. }
        | Command::Refund { .. } => "bag",
        Command::ScanMenu { open: true } => "menu",
        Command::ScanSpeed { .. } => "speed",
        Command::ScanStop => "pause",
        Command::ScanVoice { .. } => "sound",
        Command::ScanSettings { key: None } => "layers",
        Command::ScanSettings { .. } => "access",
        _ => "pointer",
    }
}

/// The island: the whole prototype.
pub fn play(props: &str) -> Node {
    let lang = Lang::parse(props).unwrap_or(Lang::Fr);
    let t = lang.texts();
    let gl = game_lang(lang);
    let game = use_state(Game::begin(2026));
    let wake = move || {
        text::describe(
            &Event::Scene {
                scene: koru_core::story::Scene::Wake,
            },
            gl,
        )
    };
    let log = use_state(vec![wake()]);
    let fx = use_state(("fx-none", 0u32));
    let confirm = use_state(false);
    // « Ta partie dans un fichier »: a game read from a file, waiting for a yes (its JSON),
    // or why it could not be read.
    let from_file = use_state(None::<Result<String, &'static str>>);
    // The bag, open over the world, and what is in it (it changes with the game, not at
    // every step).
    let bag_open = use_state(false);
    let big_map = use_state(false);
    // Which way the camera looks (degrees, in steps of 5, as the little map turns): the
    // buttons say on which side of the screen their creature or person is, and turn with it.
    let facing = use_state(0i32);
    // "Break reminder": shown after the chosen minutes of play.
    let break_due = use_state(false);
    let bag = memo(move || game.with(|g| g.bag()));
    let coins = memo(move || game.with(|g| (g.coins, g.badges.len())));
    // Scanning: the time now, and when the buttons started lighting up in turn.
    let now = use_state(0.0f64);
    let scan_start = use_state(0.0f64);
    // Scanning step by step: how many times "Next" moved the light on.
    let scan_steps = use_state(0usize);
    // "Read aloud": the last thing said (to hear it again), and the lit button already
    // announced while scanning (its place, and the start of that round of scanning).
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    let said = use_state(String::new());
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    let announced = use_state(None::<(usize, u64)>);
    // The button lit now, when scanning: from the time, the speed and how many there are.
    let lit = move |count: usize| -> Option<usize> {
        let (scan, ms) = game.with(|g| (g.settings.scan, g.settings.scan_ms));
        if !scan || count == 0 {
            return None;
        }
        // Step by step: the light only moves on with "Next".
        if ms == koru_core::settings::SCAN_STEP {
            return Some(scan_steps.get() % count);
        }
        let steps = ((now.get() - scan_start.get()).max(0.0) / f64::from(ms)) as usize;
        Some(steps % count)
    };

    // What scanning lights up in turn: the buttons of the game, then "listen again".
    let scan_count = move || game.with(|g| g.actions().len() + usize::from(g.settings.read_aloud));
    // "Listen again": the last thing said, or the last line of the story.
    let replay = move || {
        #[cfg(target_arch = "wasm32")]
        {
            let rate = game.with(|g| g.settings.speech_rate());
            let again = said.get();
            let again = if again.is_empty() {
                log.with(|l| {
                    l.last()
                        .map(|s| text::speakable_in(s, gl))
                        .unwrap_or_default()
                })
            } else {
                again
            };
            crate::client::speak(&again, text::speech_lang(gl), rate);
        }
    };

    // "Read aloud": a message of the settings (a game found in a file, what « Nouvelle
    // partie » would erase) is said too, and « Réécouter » says it again.
    let say = move |line: String| {
        #[cfg(target_arch = "wasm32")]
        {
            let (read, rate) = game.with(|g| (g.settings.read_aloud, g.settings.speech_rate()));
            if read {
                // « · » makes no pause in a voice: a comma does.
                let spoken = text::speakable_in(&line.replace(" · ", ", "), gl);
                crate::client::speak(&spoken, text::speech_lang(gl), rate);
                said.set(spoken);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = line;
    };

    let play = move |command: Command| {
        let mut events = Vec::new();
        game.update(|g| events = g.apply(command).unwrap_or_default());
        if events.is_empty() {
            return;
        }
        if let Some(Event::Evolved {
            species, from, to, ..
        }) = events.iter().find(|e| matches!(e, Event::Evolved { .. }))
        {
            EVOLVED.with(|c| c.set(Some((*species, *from, *to))));
        }
        fx.update(|f| *f = (effect(&events), f.1 + 1));
        log.update(|l| {
            let before = l.len();
            l.extend(
                events
                    .iter()
                    .map(|e| text::describe(e, gl))
                    .filter(|line| !line.is_empty()),
            );
            // All of a scene stays, however long (the epilogue tells more than five lines).
            // And little else: a scene is a paragraph, and the buttons stay near.
            let kept = if events.iter().any(|e| matches!(e, Event::Scene { .. })) {
                (l.len() - before).max(2)
            } else {
                LOG
            };
            let extra = l.len().saturating_sub(kept);
            l.drain(..extra);
        });
        confirm.set(false);
        scan_start.set(now.get());
        scan_steps.set(0);
        // Playing on after the break reminder: it closes, the count starts again.
        if break_due.get() {
            break_due.set(false);
            #[cfg(target_arch = "wasm32")]
            PLAY_SINCE.with(|c| c.set(crate::client::now_ms()));
        }
        #[cfg(target_arch = "wasm32")]
        {
            let effects = koru_view::stage::effects(&events);
            game.with(|g| crate::client::world3d::show(g, effects));
            // Kept in the browser at once, except the steps of a walk: those every few
            // seconds (and when the page hides), so that walking does not heat the phone.
            let walking = events.iter().all(|e| matches!(e, Event::Walked { .. }));
            let t = crate::client::now_ms();
            if !walking || t - LAST_SAVE.with(std::cell::Cell::get) > 3000.0 {
                LAST_SAVE.with(|c| c.set(t));
                UNSAVED.with(|c| c.set(false));
                game.with(|g| crate::client::store(SAVE_KEY, Some(&g.save())));
                log.with(|l| {
                    crate::client::store(LOG_KEY, serde_json::to_string(l).ok().as_deref())
                });
            } else {
                UNSAVED.with(|c| c.set(true));
            }
            // "Read aloud": the device's voice says what happened (nothing while walking).
            let (read, rate) = game.with(|g| (g.settings.read_aloud, g.settings.speech_rate()));
            let spoken = text::spoken(&events, gl);
            if read && !spoken.is_empty() {
                crate::client::speak(&spoken, text::speech_lang(gl), rate);
                said.set(spoken);
            }
            if game.with(|g| g.settings.haptics) {
                let pattern = haptic(&events);
                if pattern > 0 {
                    crate::client::vibrate(pattern);
                }
            }
        }
    };

    // A tap on a button of the game: played, unless "ignore repeated taps" is on and it
    // comes too soon after the last one (a tremor, a stiff hand tapping twice). With "hold
    // duration", a touch plays when the finger is let go on its button, held long enough
    // (a brush, a spasm does not): the click is made then, and the browser's own click
    // after a touch does not play (after a long press, it may not even come). Keys and
    // switches are not touches: they always play. True when it played.
    let tap = move |command: Command| -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            let t = crate::client::now_ms();
            if after_a_touch() {
                return false;
            }
            let since = t - LAST_TAP.with(std::cell::Cell::get);
            if !game.with(|g| g.settings.counts_tap(since)) {
                return false;
            }
            LAST_TAP.with(|c| c.set(t));
        }
        play(command);
        true
    };

    // Scanning: play the lit button ("listen again" when it is the one lit).
    let choose_lit = move || {
        let actions = game.with(|g| g.actions());
        match lit(scan_count()) {
            Some(i) if i < actions.len() => {
                tap(actions[i].clone());
            }
            Some(_) => replay(),
            None => {}
        }
    };

    // A tap in the 3D world: the first of its commands the game accepts.
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    let play_first = move |commands: Vec<Command>| {
        for c in commands {
            if game.with(|g| g.clone().apply(c.clone()).is_ok()) {
                play(c);
                return;
            }
        }
    };

    // The steps of a walk not yet kept: kept a few seconds later, or when the page hides.
    #[cfg(target_arch = "wasm32")]
    {
        let flush = move |force: bool| {
            let t = crate::client::now_ms();
            if UNSAVED.with(std::cell::Cell::get)
                && (force || t - LAST_SAVE.with(std::cell::Cell::get) > 3000.0)
            {
                LAST_SAVE.with(|c| c.set(t));
                UNSAVED.with(|c| c.set(false));
                game.with(|g| crate::client::store(SAVE_KEY, Some(&g.save())));
                log.with(|l| {
                    crate::client::store(LOG_KEY, serde_json::to_string(l).ok().as_deref())
                });
            }
        };
        crate::client::every(1000, move || flush(false));
        // The sides said on the buttons follow the camera.
        crate::client::every(250, move || {
            let turn = (crate::client::world3d::heading() / 5.0).round() as i32;
            if facing.get() != turn {
                facing.set(turn);
            }
        });
        // "Break reminder": checked every half minute.
        PLAY_SINCE.with(|c| c.set(crate::client::now_ms()));
        crate::client::every(30_000, move || {
            let t = crate::client::now_ms();
            // Five minutes without a check: the page slept, a break was taken.
            if t - LAST_TICK.with(std::cell::Cell::get) > 300_000.0 {
                PLAY_SINCE.with(|c| c.set(t));
            }
            LAST_TICK.with(|c| c.set(t));
            let (minutes, read, rate) = game.with(|g| {
                (
                    g.settings.break_min,
                    g.settings.read_aloud,
                    g.settings.speech_rate(),
                )
            });
            if minutes == 0 || break_due.get() {
                return;
            }
            if t - PLAY_SINCE.with(std::cell::Cell::get) >= f64::from(minutes) * 60_000.0 {
                break_due.set(true);
                if read {
                    crate::client::speak(
                        &text::speakable(text::ui("break_time", gl)),
                        text::speech_lang(gl),
                        rate,
                    );
                }
                if game.with(|g| g.settings.haptics) {
                    crate::client::vibrate(200);
                }
            }
        });
        let doc: web_sys::EventTarget = crate::client::document().into();
        crate::client::on::<web_sys::Event>(&doc, "visibilitychange", true, move |_| flush(true));
        let win: web_sys::EventTarget = web_sys::window().expect("window").into();
        crate::client::on::<web_sys::Event>(&win, "pagehide", true, move |_| flush(true));
    }

    // The bestiary changes only when a species is met or befriended: not at every step.
    // With 150 species, redrawing it at each step of the joystick would be costly.
    let beasts = memo(move || game.with(|g| g.bestiary()));
    // The shelf of the bestiary shown: all, the friends, those met, those still to find.
    let shelf = use_state(koru_core::Shelf::All);
    // How many cards of that shelf are shown; « Voir la suite » adds a page.
    let shown = use_state(BEAST_PAGE);
    // "Read aloud" on: each species of the bestiary can be heard.
    let reading = memo(move || game.with(|g| g.settings.read_aloud));
    // The settings screen changes with the settings only, not at every step.
    let settings = memo(move || game.with(|g| g.settings.clone()));

    div()
        .class("game")
        .class_if("is-calm", move || game.with(|g| g.settings.reduce_motion))
        .class_if("is-contrast", move || game.with(|g| g.settings.high_contrast))
        .attr_dyn("data-speed", move || {
            game.with(|g| format!("{:?}", g.settings.text_speed).to_lowercase())
        })
        .style_dyn("--gscale", move || {
            game.with(|g| format!("{:.2}", f32::from(g.settings.target_scale) / 100.0))
        })
        // "Hold duration": a bar fills along the button while the finger stays on it.
        .attr_dyn("data-hold", move || {
            game.with(|g| if g.settings.hold_ms > 0 { "on" } else { "" }.to_owned())
        })
        .style_dyn("--ghold", move || game.with(|g| format!("{}ms", g.settings.hold_ms)))
        .attr_dyn("data-hand", move || {
            game.with(|g| if g.settings.hand == Hand::Left { "left" } else { "right" }.to_owned())
        })
        // "Edge marker": a bright band along the side that tends to be overlooked.
        .attr_dyn("data-edge", move || {
            game.with(|g| match g.settings.edge_mark {
                EdgeMark::Off => "",
                EdgeMark::Left => "left",
                EdgeMark::Right => "right",
            })
            .to_owned()
        })
        .on_mount(move |_el| {
            #[cfg(target_arch = "wasm32")]
            {
                // Nothing is lost: the browser is asked to keep the save for good.
                crate::client::persist();
                if let Some(save) = crate::client::stored(SAVE_KEY) {
                    match Game::load(&save) {
                        Ok(saved) => {
                            game.set(saved);
                            let mut lines: Vec<String> = crate::client::stored(LOG_KEY)
                                .and_then(|l| serde_json::from_str(&l).ok())
                                .unwrap_or_default();
                            lines.push(t.play_welcome_back.to_owned());
                            let extra = lines.len().saturating_sub(LOG);
                            lines.drain(..extra);
                            log.set(lines);
                            game.with(|g| crate::client::world3d::show(g, Vec::new()));
                        }
                        // Unreadable here (a newer game?): kept aside, not written over.
                        Err(_) => crate::client::store(KEPT_KEY, Some(&save)),
                    }
                }
                // Switches: a switch interface types Space or Enter. While scanning, Enter
                // chooses the lit button, and Space too, or moves the light on step by step.
                // Only when nothing else has the focus (the keyboard keeps its own use), and
                // a switch held down plays once.
                let switch_key = move |e: &web_sys::KeyboardEvent| {
                    let focused = crate::client::document()
                        .active_element()
                        .filter(|el| el.tag_name() != "BODY")
                        .is_some_and(|el| el.closest(".gscan").ok().flatten().is_none());
                    let key = e.key();
                    let space = key == " ";
                    (game.with(|g| g.settings.scan) && !focused && (space || key == "Enter")).then_some(space)
                };
                let window: web_sys::EventTarget = crate::client::window().into();
                // "Hold duration": the finger down on a button of the game, then let go on
                // the same button, held long enough: its click is made then.
                {
                    use wasm_bindgen::JsCast;
                    let holdable = |el: Option<web_sys::Element>| {
                        el.and_then(|el| el.closest(HOLDABLE).ok().flatten())
                    };
                    crate::client::on::<web_sys::PointerEvent>(&window, "pointerdown", true, move |e| {
                        if e.is_primary() {
                            PRESS.with(|p| p.set((crate::client::now_ms(), -1e12)));
                            let on = holdable(e.target().and_then(|t| t.dyn_into().ok()));
                            PRESSED.with(|p| *p.borrow_mut() = on);
                        }
                    });
                    crate::client::on::<web_sys::PointerEvent>(&window, "pointerup", true, move |e| {
                        if !e.is_primary() {
                            return;
                        }
                        let now = crate::client::now_ms();
                        let down = PRESS.with(|p| p.get().0);
                        // The time it came up only matters with "hold duration" (see
                        // `after_a_touch`).
                        let hold = game.with(|g| g.settings.hold_ms > 0);
                        PRESS.with(|p| p.set((down, if hold { now } else { -1e12 })));
                        let Some(pressed) = PRESSED.with(|p| p.borrow_mut().take()) else {
                            return;
                        };
                        if !game.with(|g| g.settings.hold_ms > 0 && g.settings.counts_hold(now - down)) {
                            return;
                        }
                        // Where the finger is now (a touch keeps its first target).
                        let under = crate::client::document()
                            .element_from_point(e.client_x() as f32, e.client_y() as f32);
                        if holdable(under).is_some_and(|el| el.is_same_node(Some(&pressed)))
                            && let Ok(button) = pressed.dyn_into::<web_sys::HtmlElement>()
                        {
                            HELD.with(|h| h.set(true));
                            button.click();
                            HELD.with(|h| h.set(false));
                        }
                    });
                    // No menu nor selection on a held button.
                    crate::client::on::<web_sys::Event>(&window, "contextmenu", false, move |e| {
                        let on = holdable(e.target().and_then(|t| t.dyn_into().ok()));
                        if on.is_some() && game.with(|g| g.settings.hold_ms > 0) {
                            e.prevent_default();
                        }
                    });
                }
                // Escape closes the bag or the big map, and the focus goes back to its button.
                crate::client::on::<web_sys::KeyboardEvent>(&window, "keydown", false, move |e| {
                    if e.key() != "Escape" {
                        return;
                    }
                    if bag_open.get() {
                        bag_open.set(false);
                        focus_soon(".gbagbtn");
                    } else if big_map.get() {
                        big_map.set(false);
                        focus_soon(".gbigmapbtn");
                    }
                });
                crate::client::on::<web_sys::KeyboardEvent>(&window, "keydown", false, move |e| {
                    let Some(space) = switch_key(&e) else { return };
                    e.prevent_default();
                    if e.repeat() {
                        return;
                    }
                    if space && game.with(|g| g.settings.scan_step()) {
                        scan_steps.update(|n| *n += 1);
                    } else {
                        choose_lit();
                    }
                });
                crate::client::on::<web_sys::KeyboardEvent>(&window, "keyup", false, move |e| {
                    if switch_key(&e).is_some() {
                        e.prevent_default();
                    }
                });
                // The clock of scanning: only ticks while scanning is on.
                crate::client::every(200, move || {
                    if game.with(|g| g.settings.scan) {
                        now.set(crate::client::now_ms());
                        // Scanning with "read aloud": the voice names each button as it
                        // lights up, so nothing needs to be read on screen.
                        let (read, rate, labels) = game.with(|g| {
                            // With the side of the screen its thing is on, as the button
                            // shows it: « Parler à Mamie Aroha, devant à gauche ».
                            let turn = facing.get() as f32 * 5.0;
                            let mut labels: Vec<String> = g
                                .actions()
                                .iter()
                                .map(|a| {
                                    let label = text::action(a, g, gl);
                                    match bearing(g, a, turn) {
                                        Some(b) => format!("{label}, {}", text::bearing(b, gl)),
                                        None => label,
                                    }
                                })
                                .collect();
                            // "Listen again" lights up last.
                            if g.settings.read_aloud {
                                labels.push(text::ui("listen_again", gl).to_owned());
                            }
                            (g.settings.read_aloud, g.settings.speech_rate(), labels)
                        });
                        let round = scan_start.get() as u64;
                        if let (true, Some(i)) = (read, lit(labels.len()))
                            && announced.get() != Some((i, round))
                            && crate::client::announce(&text::button_spoken(&labels[i], gl), text::speech_lang(gl), rate)
                        {
                            announced.set(Some((i, round)));
                        }
                    }
                });
            }
        })
        // "Break reminder": a gentle message, and one button (any command closes it too).
        .child(
            div()
                .class("gpause")
                .class_if("is-open", move || break_due.get())
                .attr("role", "status")
                .attr("aria-live", "polite")
                .child(p().class("gpause__text").text_dyn(move || {
                    if break_due.get() { text::ui("break_time", gl).to_owned() } else { String::new() }
                }))
                .child(
                    button()
                        .class("gtoggle")
                        .attr("type", "button")
                        .on_click(move |_e| {
                            break_due.set(false);
                            #[cfg(target_arch = "wasm32")]
                            PLAY_SINCE.with(|c| c.set(crate::client::now_ms()));
                        })
                        .text(text::ui("break_ok", gl)),
                ),
        )
        // The story, while it goes on: who to see next.
        .child(div().class("gquest gquest--story").attr("aria-live", "polite").html_dyn(move || {
            game.with(|g| {
                format!(
                    r#"<span class="gquest__icon" aria-hidden="true">📖</span><span><strong>{}</strong> <small class="gquest__chapter">{}</small><br>{}</span>"#,
                    koru_core::tales::title(gl),
                    koru_core::tales::chapter_label(&g.story, gl),
                    koru_core::tales::goal(&g.story, gl)
                )
            })
        }))
        // The story so far, to read again at one's own pace.
        .child(details().class("grecap").html_dyn(move || {
            game.with(|g| {
                let lines = koru_core::tales::recap(g, gl);
                let list = |lines: &[String]| -> String {
                    lines
                        .iter()
                        .map(|l| format!("<li>{}</li>", escape(l)))
                        .collect()
                };
                let items = list(&lines);
                // The endings, and what opens each: nothing is decided in secret.
                let paths = koru_core::tales::paths(g, gl);
                let paths = if paths.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<p class="grecap__paths"><strong>{}</strong></p><ul class="grecap__list">{}</ul>"#,
                        text::ui("story_paths", gl),
                        list(&paths)
                    )
                };
                format!(
                    r#"<summary>{} ({})</summary>{paths}<ol class="grecap__list">{items}</ol>"#,
                    koru_core::tales::recap_title(gl),
                    lines.len()
                )
            })
        }))
        // Not during the prologue: one thing at a time.
        .child(div().class("gquest").class_if("is-later", move || {
            game.with(|g| g.story.prologue != koru_core::story::Prologue::Done)
        }).attr("aria-live", "polite").html_dyn(move || {
            game.with(|g| match g.quests.active() {
                Some(q) => format!(
                    r#"<span class="gquest__icon" aria-hidden="true">📜</span><span><strong>{}</strong><br>{}</span>"#,
                    text::quest_title(q, gl),
                    text::quest_goal_now(g, q, gl)
                ),
                None => format!(r#"<span class="gquest__icon" aria-hidden="true">🏆</span><span><strong>{}</strong></span>"#, t.play_all_done),
            })
        }))
        // "Read aloud": hear what to do now (the story, the quest, the favours).
        .child(div().class("glisten glisten--goals").children_dyn(move || {
            // The settings, one tap away: below the team and the bestiary, they were a long
            // scroll for one hand.
            let jump: Node = button()
                .class("gtoggle gjump")
                .attr("type", "button")
                .attr("aria-label", t.play_settings)
                .on_click(move |_e| jump_to(".gsettings", ".gsettings__title"))
                .child(span().attr("aria-hidden", "true").html(icon("access")))
                .child(span().text(text::ui("settings", gl)))
                .into();
            let Some(rate) = game.with(|g| g.settings.read_aloud.then(|| g.settings.speech_rate())) else {
                return vec![jump];
            };
            let word = text::ui("listen", gl);
            let word = word.split_once(' ').map_or(word, |(_, w)| w);
            vec![jump, button()
                .class("gtoggle")
                .attr("type", "button")
                .on_click(move |_e| {
                    let said = game.with(|g| text::goals_spoken(g, gl));
                    #[cfg(target_arch = "wasm32")]
                    crate::client::speak(&said, text::speech_lang(gl), rate);
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = (said, rate);
                })
                .child(span().attr("aria-hidden", "true").html(icon("sound")))
                .child(span().text(word))
                .into()]
        }))
        // The favours asked by the people met: who, where, and what to bring them.
        .child(div().class("gquest gquest--favors").attr("aria-live", "polite").html_dyn(move || {
            game.with(|g| {
                let lines = text::favors(g, gl);
                if lines.is_empty() {
                    return String::new();
                }
                let items: String = lines.iter().map(|l| format!("<li>{}</li>", escape(l))).collect();
                format!(
                    r#"<span class="gquest__icon" aria-hidden="true">🤝</span><span><strong>{}</strong><ul class="gquest__list">{items}</ul></span>"#,
                    text::ui("favors", gl)
                )
            })
        }))
        .child(
            div()
                .class("gstage")
                // The open world in 3D (WebGL 2); without it, the 2D scene below stays.
                .child(
                    canvas()
                        .class("gworld")
                        .attr("aria-label", t.play_world)
                        .on_mount(move |_el| {
                            #[cfg(target_arch = "wasm32")]
                            if let Ok(canvas) = _el.clone().dyn_into::<web_sys::HtmlCanvasElement>()
                                && crate::client::world3d::start(canvas, play_first)
                            {
                                game.with(|g| crate::client::world3d::show(g, Vec::new()));
                            }
                        }),
                )
                .child(div().class("goverlay").html_dyn(move || {
                    let (class, n) = fx.get();
                    game.with(|g| scene(g, class, n, gl, t))
                }))
                .child(p().class("ghint").text(t.play_hint))
                // Free movement: a joystick on the side of the hand that plays (and the
                // arrow keys). Hidden in battles.
                .child(
                    div()
                        .class("gstick")
                        .attr("role", "application")
                        .attr("aria-label", t.play_move)
                        .child(div().class("gstick__knob"))
                        .on_mount(move |_el| {
                            #[cfg(target_arch = "wasm32")]
                            stick(_el.clone(), play_first);
                        }),
                )
                // Walking on its own, straight ahead of the view, without holding the
                // joystick: one hand is free, and the view buttons steer. The joystick
                // still takes over while touched; a battle stops it.
                .child({
                    let label = text::ui("auto_walk", gl);
                    button()
                        .class("gcruise")
                        .attr("type", "button")
                        .attr("aria-pressed", "false")
                        .attr("aria-label", label)
                        .attr("title", label)
                        .on_click(move |_e| {
                            #[cfg(target_arch = "wasm32")]
                            cruise(!CRUISE.with(std::cell::Cell::get), play_first);
                        })
                        .child(span().attr("aria-hidden", "true").html(icon("forward")))
                })
                // The bag: a button under the little map; open, the bag over the world.
                .child(
                    button()
                        .class("gbagbtn")
                        .attr("type", "button")
                        .attr("aria-label", text::ui("bag", gl))
                        .attr("title", text::ui("bag", gl))
                        .attr_dyn("aria-expanded", move || bag_open.get().to_string())
                        .on_click(move |_e| {
                            bag_open.update(|o| *o = !*o);
                            // A screen reader or a keyboard goes into the bag (not while
                            // scanning: the switches keep the light).
                            if bag_open.get() && !game.with(|g| g.settings.scan) {
                                focus_soon(BAG_CLOSE);
                            }
                        })
                        .child(span().attr("aria-hidden", "true").text("🎒"))
                        .child(span().class("gbagbtn__n").text_dyn(move || {
                            bag.with(|b| b.iter().map(|e| u32::from(e.count)).sum::<u32>().to_string())
                        })),
                )
                .child(
                    div()
                        .class("gbagpanel")
                        .class_if("is-open", move || bag_open.get())
                        .attr("role", "dialog")
                        .attr("aria-label", text::ui("bag", gl))
                        .child(
                            div()
                                .class("gbagpanel__head")
                                .child(h2().text(format!("🎒 {}", text::ui("bag", gl))))
                                .child(span().class("gcoins").attr("aria-label", text::ui("coins", gl)).text_dyn(move || {
                                    let (c, b) = coins.get();
                                    if b > 0 { format!("🪙 {c} · 🏅 {b}") } else { format!("🪙 {c}") }
                                }))
                                .child(
                                    button()
                                        .class("gmini")
                                        .attr("type", "button")
                                        .on_click(move |_e| {
                                            bag_open.set(false);
                                            focus_soon(".gbagbtn");
                                        })
                                        .text(text::ui("close", gl)),
                                ),
                        )
                        .child(div().class("gbagpanel__list").children_dyn(move || {
                            let entries = bag.with(Clone::clone);
                            // The arena badges won, under the things of the bag.
                            let badges = game.with(|g| text::badges(g, gl));
                            let mut out: Vec<Node> = Vec::new();
                            if !badges.is_empty() {
                                out.push(h3().class("gbagpanel__pocket").text(text::ui("badges", gl)).into());
                                let mut list = ul().class("gbadges");
                                for b in badges {
                                    list = list.child(li().class("gchip").text(b));
                                }
                                out.push(list.into());
                            }
                            let push_adventure = |out: &mut Vec<Node>| {
                                out.push(h3().class("gbagpanel__pocket").text(text::ui("adventure", gl)).into());
                                let mut list = ul().class("gadventure");
                                for line in game.with(|g| text::adventure(g, gl)) {
                                    list = list.child(li().text(line));
                                }
                                out.push(list.into());
                            };
                            if entries.is_empty() {
                                out.insert(0, p().class("gsmall").text(text::ui("bag_empty", gl)).into());
                                push_adventure(&mut out);
                                return out;
                            }
                            let badges_at = out.len();
                            for pocket in koru_core::Pocket::ALL {
                                let here: Vec<_> = entries.iter().filter(|e| e.pocket == pocket).collect();
                                if here.is_empty() {
                                    continue;
                                }
                                out.push(h3().class("gbagpanel__pocket").text(text::pocket(pocket, gl)).into());
                                for e in here {
                                    let buttons: Vec<(Command, String)> = game.with(|g| {
                                        e.actions.iter().map(|a| (a.clone(), text::action(a, g, gl))).collect()
                                    });
                                    let mut actions = div().class("gbagitem__actions");
                                    // « 🔊 Écouter »: its name, how many and what it is for.
                                    if let Some(_rate) = game.with(|g| g.settings.read_aloud.then(|| g.settings.speech_rate())) {
                                        let said = text::item_spoken(e.item, e.count, gl);
                                        let word = text::ui("listen", gl);
                                        actions = actions.child(
                                            button()
                                                .class("gmini gbagitem__listen")
                                                .attr("type", "button")
                                                .attr("aria-label", format!("{word} · {}", text::item(e.item, gl)))
                                                .on_click(move |_e| {
                                                    if after_a_touch() {
                                                        return;
                                                    }
                                                    #[cfg(target_arch = "wasm32")]
                                                    crate::client::speak(&said, text::speech_lang(gl), _rate);
                                                    #[cfg(not(target_arch = "wasm32"))]
                                                    let _ = &said;
                                                })
                                                .text(word),
                                        );
                                    }
                                    if buttons.is_empty() {
                                        actions = actions.child(span().class("gsmall").text(text::ui("bag_nothing_now", gl)));
                                    }
                                    for (command, label) in buttons {
                                        actions = actions.child(
                                            button()
                                                .class("gmini")
                                                .attr("type", "button")
                                                .on_click(move |_e| {
                                                    // Selling (or buying back) keeps the bag open: one thing after another.
                                                    if tap(command.clone()) && !matches!(command, Command::Sell { .. } | Command::BuyBack { .. }) {
                                                        bag_open.set(false);
                                                    }
                                                })
                                                .text(label),
                                        );
                                    }
                                    out.push(
                                        div()
                                            .class("gbagitem")
                                            .child(span().class("gbagitem__icon").attr("aria-hidden", "true").text(item_emoji(e.item)))
                                            .child(
                                                div()
                                                    .class("gbagitem__info")
                                                    .child(p().class("gname").child(strong().text(text::item(e.item, gl))).child(span().text(format!(" × {}", e.count))))
                                                    .child(p().class("gsmall").text(text::item_help(e.item, gl)))
                                                    .child(actions),
                                            )
                                            .into(),
                                    );
                                }
                            }
                            // The badges last, then the adventure at a glance.
                            out.rotate_left(badges_at);
                            push_adventure(&mut out);
                            out
                        })),
                )
                // The little map, at the top: what is around, the way the camera looks up.
                .child(
                    div()
                        .class("gmap")
                        .attr("role", "img")
                        .attr("aria-label", text::ui("map", gl))
                        .html_dyn(move || game.with(|g| map_svg(g, gl, koru_view::map::RADIUS))),
                )
                // The big map: a button under the bag; open, 160 m around over the world,
                // big enough to touch where to go with a hand that is not precise.
                .child(
                    button()
                        .class("gbigmapbtn")
                        .attr("type", "button")
                        .attr("aria-label", text::ui("big_map", gl))
                        .attr("title", text::ui("big_map", gl))
                        .attr_dyn("aria-expanded", move || big_map.get().to_string())
                        .on_click(move |_e| {
                            big_map.update(|o| *o = !*o);
                            if big_map.get() && !game.with(|g| g.settings.scan) {
                                focus_soon(BIG_MAP_CLOSE);
                            }
                        })
                        .child(span().attr("aria-hidden", "true").text("🗺️")),
                )
                .child(
                    div()
                        .class("gbagpanel gbigmap")
                        .class_if("is-open", move || big_map.get())
                        .attr("role", "dialog")
                        .attr("aria-label", text::ui("big_map", gl))
                        .child(
                            div()
                                .class("gbagpanel__head")
                                .child(h2().text(format!("🗺️ {}", text::ui("big_map", gl))))
                                .child(
                                    button()
                                        .class("gmini")
                                        .attr("type", "button")
                                        .on_click(move |_e| {
                                            big_map.set(false);
                                            focus_soon(".gbigmapbtn");
                                        })
                                        .text(text::ui("close", gl)),
                                ),
                        )
                        .child(p().class("gsmall").text(text::ui("big_map_help", gl)))
                        .child(
                            div()
                                .class("gbigmap__map")
                                .attr("role", "img")
                                .attr("aria-label", text::ui("big_map_help", gl))
                                .html_dyn(move || {
                                    if big_map.get() {
                                        game.with(|g| map_svg(g, gl, koru_view::map::BIG_RADIUS))
                                    } else {
                                        String::new()
                                    }
                                })
                                .on_mount(move |_el| {
                                    #[cfg(target_arch = "wasm32")]
                                    map_touch(_el, koru_view::map::BIG_RADIUS, play_first, move || big_map.set(false));
                                }),
                        )
                        // A button for each place to go: one press, for the switch, the
                        // keyboard and screen readers.
                        .child(div().class("gbigmap__go").children_dyn(move || {
                            if !big_map.get() {
                                return Vec::new();
                            }
                            let places = game.with(|g| {
                                koru_view::map::places(&koru_view::map::map_around(g, koru_view::map::BIG_RADIUS), gl)
                            });
                            places
                                .into_iter()
                                .map(|place| {
                                    let (_east, _north) = (place.east, place.north);
                                    button()
                                        .class("gmini")
                                        .attr("type", "button")
                                        .on_click(move |_e| {
                                            #[cfg(target_arch = "wasm32")]
                                            {
                                                if CRUISE.with(std::cell::Cell::get) {
                                                    cruise(false, play_first);
                                                }
                                                crate::client::world3d::head_for(_east, _north);
                                            }
                                            big_map.set(false);
                                        })
                                        .text(place.label)
                                        .into()
                                })
                                .collect()
                        }))
                        // What happens in the world now.
                        .child(h3().class("gbagpanel__pocket").text(text::ui("news", gl)))
                        .child(ul().class("glands").children_dyn(move || {
                            if !big_map.get() {
                                return Vec::new();
                            }
                            let news = game.with(|g| text::news(g, gl));
                            if news.is_empty() {
                                return vec![li().class("gsmall").text(text::ui("no_news", gl)).into()];
                            }
                            news.into_iter()
                                .map(|c| {
                                    let mut card = li()
                                        .class("gland is-seen")
                                        .attr("style", format!("--tint:{}", koru_view::realms::tint(c.land)))
                                        .child(p().class("gname").child(strong().text(c.title)))
                                        .child(p().class("gsmall").text(c.story));
                                    if let Some((command, label)) = c.go {
                                        card = card.child(
                                            button()
                                                .class("gmini")
                                                .attr("type", "button")
                                                .on_click(move |_e| {
                                                    if tap(command.clone()) {
                                                        big_map.set(false);
                                                    }
                                                })
                                                .text(label),
                                        );
                                    }
                                    card.into()
                                })
                                .collect()
                        }))
                        // The notebook of the ten great lands: how far each is, one tap to go.
                        .child(h3().class("gbagpanel__pocket").text(text::ui("lands", gl)))
                        .child(ul().class("glands").children_dyn(move || {
                            if !big_map.get() {
                                return Vec::new();
                            }
                            game.with(|g| text::land_cards(g, gl))
                                .into_iter()
                                .map(|c| {
                                    let mut card = li()
                                        .class(if c.seen { "gland is-seen" } else { "gland" })
                                        .attr("style", format!("--tint:{}", koru_view::realms::tint(c.land)))
                                        .child(p().class("gname").child(strong().text(c.name)).child(span().class("gland__state").text(c.state)))
                                        .child(p().class("gsmall").text(c.story));
                                    if let Some((command, label)) = c.go {
                                        card = card.child(
                                            button()
                                                .class("gmini")
                                                .attr("type", "button")
                                                .on_click(move |_e| {
                                                    if tap(command.clone()) {
                                                        big_map.set(false);
                                                    }
                                                })
                                                .text(label),
                                        );
                                    }
                                    card.into()
                                })
                                .collect()
                        })),
                )
                // The view, beside the joystick, for one hand: turn it, bring it closer or
                // further (a drag and a pinch on the world do the same).
                .child(div().class("gview").children(
                    [
                        ("camera_left", "turn-left", -45.0f32, 1.0f32),
                        ("camera_right", "turn-right", 45.0, 1.0),
                        ("camera_closer", "zoom-in", 0.0, 0.8),
                        ("camera_further", "zoom-out", 0.0, 1.25),
                    ]
                    .into_iter()
                    .map(|(key, ic, _turn, _zoom)| {
                        let label = text::ui(key, gl);
                        button()
                            .class("gview__btn")
                            .attr("type", "button")
                            .attr("aria-label", label)
                            .attr("title", label)
                            .on_click(move |_e| {
                                #[cfg(target_arch = "wasm32")]
                                if _turn != 0.0 {
                                    crate::client::world3d::turn(_turn);
                                } else {
                                    crate::client::world3d::zoom(_zoom);
                                }
                            })
                            .child(span().attr("aria-hidden", "true").html(icon(ic)))
                    })
                    .collect::<Vec<_>>(),
                )),
        )
        .child(ol().class("glog").attr("aria-live", "polite").attr("aria-label", t.play_story).children_dyn(move || {
            log.with(|l| {
                let last = l.len().saturating_sub(1);
                l.iter()
                    .enumerate()
                    .map(|(i, line)| li().class(if i == last { "is-new" } else { "" }).text(line.clone()).into())
                    .collect()
            })
        }))
        // "Read aloud": hear the last sentences again. While scanning, it lights up after
        // the buttons of the game, so a switch reaches it too.
        .child(div().class("glisten").children_dyn(move || {
            if !game.with(|g| g.settings.read_aloud) {
                return Vec::new();
            }
            // The light moves on its own: the button itself stays (a slow tap still counts).
            let here = move || lit(scan_count()) == Some(game.with(|g| g.actions().len()));
            vec![button()
                .class("gtoggle")
                .class_if("is-lit", here)
                .attr("type", "button")
                .attr_dyn("aria-current", move || here().to_string())
                .on_click(move |_e| replay())
                .child(span().attr("aria-hidden", "true").html(icon("sound")))
                .child(span().text(text::ui("listen_again", gl)))
                .into()]
        }))
        .child(div().class("gpad").children_dyn(move || {
            let (actions, labels, spots) = game.with(|g| {
                let actions = g.actions();
                let labels: Vec<String> = actions.iter().map(|a| text::action(a, g, gl)).collect();
                // Where the creature, the item or the person of each button stands (metres
                // east and north of the player).
                let me = g.position;
                let spots: Vec<Option<[f32; 2]>> = actions
                    .iter()
                    .map(|a| g.spot(a).map(|p| [(p[0] - me[0]) as f32 / 10.0, (p[1] - me[1]) as f32 / 10.0]))
                    .collect();
                (actions, labels, spots)
            });
            actions
                .into_iter()
                .zip(labels)
                .zip(spots)
                .enumerate()
                .map(|(i, ((command, label), spot))| {
                    // The first button, under the thumb and lit first, always stands out
                    // (as in the phone apps): the story's, when it leads, too.
                    // The answers of a choice of the story: one per line, the whole width.
                    let class = match command {
                        Command::Choose { .. } => "gbtn gbtn--main gbtn--wide",
                        _ if i == 0 || primary(&command) => "gbtn gbtn--main",
                        _ => "gbtn",
                    };
                    // Only the light moves while scanning: the buttons stay the same ones,
                    // so a slow tap on one of them (pressed, then let go) still counts.
                    let here = move || lit(scan_count()) == Some(i);
                    let ic = command_icon(&command);
                    // A label that starts with its own picture (« 🤝 Jusqu'à l'amitié ») shows
                    // it in place of the drawn icon: one picture, not two.
                    let (emoji, label) = match lead_emoji(&label) {
                        Some((e, rest)) => (Some(e.to_owned()), rest.to_owned()),
                        None => (None, label),
                    };
                    let picture = match emoji {
                        Some(e) => span().attr("aria-hidden", "true").class("gbtn__emoji").text(e),
                        None => span().attr("aria-hidden", "true").html(icon(ic)),
                    };
                    // A move says how well it works on a small line of its own, under its
                    // name: the button stays short and easy to read. Resting too, when it
                    // comes first because energy is low (« énergie basse »), and undoing an
                    // evolution (the creature's name) or a thing given (its name).
                    let text = match (&command, label.rsplit_once(" · ")) {
                        (Command::Fight { .. } | Command::Rest | Command::Unevolve { .. } | Command::UndoItem { .. }, Some((name, hint))) => span()
                            .text(name.to_owned())
                            .child(span().class("gbtn__hint").text(hint.to_owned())),
                        // On which side of the screen it is (« ⬅️ à gauche »), on its own small
                        // line, turning with the camera: for a player who tends to overlook
                        // one side.
                        _ if spot.is_some() => {
                            let side = move || {
                                spot.and_then(|[e, n]| koru_view::map::bearing(e, n, facing.get() as f32 * 5.0))
                                    .map_or("", |b| text::bearing(b, gl))
                            };
                            let part = move |first: bool| {
                                let s = side();
                                let (arrow, words) = s.split_once(' ').unwrap_or(("", s));
                                if first { arrow.to_owned() } else { words.to_owned() }
                            };
                            // Left or right (ahead, beside or behind): with "edge marker" on that
                            // side, the button gets the same bright band.
                            let lr = move || {
                                use text::Bearing::*;
                                match spot.and_then(|[e, n]| koru_view::map::bearing(e, n, facing.get() as f32 * 5.0)) {
                                    Some(AheadLeft | Left | BehindLeft) => "left",
                                    Some(AheadRight | Right | BehindRight) => "right",
                                    _ => "",
                                }
                                .to_owned()
                            };
                            span().text(label).child(
                                span()
                                    .class("gbtn__hint gbtn__side")
                                    .attr_dyn("data-side", lr)
                                    .class_if("is-none", move || side().is_empty())
                                    .child(span().attr("aria-hidden", "true").text_dyn(move || part(true)))
                                    .child(span().text_dyn(move || part(false))),
                            )
                        }
                        _ => span().text(label),
                    };
                    button()
                        .class(class)
                        .attr("type", "button")
                        .class_if("is-lit", here)
                        .attr_dyn("aria-current", move || here().to_string())
                        .on_click(move |_e| {
                            tap(command.clone());
                        })
                        .child(picture)
                        .child(text)
                        .into()
                })
                .collect()
        }))
        // Scanning: one big button, always on screen, chooses the lit one.
        .child(div().class("gscan").children_dyn(move || {
            if !game.with(|g| g.settings.scan) {
                return Vec::new();
            }
            let label = text::ui("scan_choose", gl);
            // Step by step: "Next" beside "Choose", two big buttons for two switches.
            let next = game.with(|g| g.settings.scan_step()).then(|| {
                button()
                    .class("gchoose gchoose--next")
                    .attr("type", "button")
                    .on_click(move |_e| scan_steps.update(|n| *n += 1))
                    .child(span().attr("aria-hidden", "true").html(icon("right")))
                    .child(span().text(text::ui("scan_next", gl)))
                    .into()
            });
            let choose = button()
                .class("gchoose")
                .attr("type", "button")
                .on_click(move |_e| choose_lit())
                .child(span().attr("aria-hidden", "true").html(icon("tap")))
                .child(span().text(label))
                .into();
            next.into_iter().chain([choose]).collect()
        }))
        .child(
            section()
                .class("groster")
                .attr("aria-label", t.play_creatures)
                .child(h2().class("groster__title").text_dyn(move || {
                    game.with(|g| format!("{} · {}/{}", t.play_creatures, g.team.len(), koru_core::game::TEAM_SIZE))
                }))
                .child(ol().class("groster__team").children_dyn(move || {
                    let cards: Vec<(usize, koru_core::Creature, Buttons)> = game.with(|g| {
                        g.team
                            .iter()
                            .enumerate()
                            .map(|(i, c)| {
                                let buttons = g.team_actions(i).into_iter().map(|a| {
                                    let label = text::action(&a, g, gl);
                                    (a, label)
                                });
                                (i, c.clone(), buttons.collect())
                            })
                            .collect()
                    });
                    let hear = game.with(|g| g.settings.read_aloud.then(|| g.settings.speech_rate()));
                    cards
                        .into_iter()
                        .map(|(i, c, buttons)| card(&c, Some(i), buttons, hear, tap, t, gl).into())
                        .collect()
                }))
                .child(h3().class("groster__sub").text_dyn(move || {
                    game.with(|g| format!("{} ({})", t.play_refuge, g.refuge.len()))
                }))
                .child(ul().class("groster__refuge").children_dyn(move || {
                    let cards: Vec<(koru_core::Creature, Buttons)> = game.with(|g| {
                        g.refuge
                            .iter()
                            .enumerate()
                            .map(|(i, c)| {
                                let buttons = g.refuge_actions(i).into_iter().map(|a| {
                                    let label = text::action(&a, g, gl);
                                    (a, label)
                                });
                                (c.clone(), buttons.collect())
                            })
                            .collect()
                    });
                    if cards.is_empty() {
                        return vec![li().class("gempty").text(t.play_refuge_empty).into()];
                    }
                    let hear = game.with(|g| g.settings.read_aloud.then(|| g.settings.speech_rate()));
                    cards
                        .into_iter()
                        .map(|(c, buttons)| card(&c, None, buttons, hear, tap, t, gl).into())
                        .collect()
                }))
                .child(h3().class("groster__sub").text_dyn(move || {
                    beasts.with(|b| {
                        let known = b.iter().filter(|e| e.befriended).count();
                        format!("{} ({known}/{})", t.play_bestiary, koru_core::SpeciesId::ALL.len())
                    })
                }))
                // The shelves: 151 species are not all to scroll through with one hand.
                .child(
                    div().class("gshelves").attr("role", "group").attr("aria-label", t.play_bestiary).children(
                        koru_core::Shelf::ALL
                            .into_iter()
                            .map(|s| {
                                let on = move || shelf.get() == s;
                                button()
                                    .class("gmini gshelf")
                                    .attr("type", "button")
                                    .class_if("is-on", on)
                                    .attr_dyn("aria-pressed", move || on().to_string())
                                    .on_click(move |_e| {
                                        shelf.set(s);
                                        shown.set(BEAST_PAGE);
                                    })
                                    .child(span().text(text::ui(s.key(), gl)))
                                    .child(span().class("gshelf__n").text_dyn(move || {
                                        beasts.with(|b| b.iter().filter(|e| s.keeps(e)).count().to_string())
                                    }))
                            })
                            .collect::<Vec<_>>(),
                    ),
                )
                // "Look for it": one tap walks to where a species lives, then the world shows.
                .child(ul().class("gbest").html_dyn(move || beasts.with(|b| bestiary(b, shelf.get(), shown.get(), reading.get(), t, gl))).on_click(move |_e| {
                    #[cfg(target_arch = "wasm32")]
                    {
                        let seek = _e
                            .raw()
                            .target()
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            .and_then(|el| el.closest("[data-seek]").ok().flatten())
                            .and_then(|el| el.get_attribute("data-seek"))
                            .and_then(|i| i.parse::<usize>().ok())
                            .and_then(|i| koru_core::SpeciesId::ALL.get(i).copied());
                        // « 🔊 Écouter »: who it is and where it lives, in the voice of the game.
                        let hear = _e
                            .raw()
                            .target()
                            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            .and_then(|el| el.closest("[data-listen]").ok().flatten())
                            .and_then(|el| el.get_attribute("data-listen"))
                            .and_then(|i| i.parse::<usize>().ok());
                        if let Some(i) = hear
                            && !after_a_touch()
                        {
                            let said = beasts.with(|b| b.get(i).map(|e| text::beast_spoken(e, gl)));
                            let rate = game.with(|g| g.settings.speech_rate());
                            if let Some(said) = said {
                                crate::client::speak(&said, text::speech_lang(gl), rate);
                            }
                        }
                        if let Some(species) = seek
                            && tap(Command::Seek { species })
                            && let Some(stage) = crate::client::document().query_selector(".gstage").ok().flatten()
                        {
                            stage.scroll_into_view();
                        }
                    }
                }))
                // The next page of the shelf, while some cards are left.
                .child(div().class("gmore").html_dyn(move || {
                    let left = beasts.with(|b| b.iter().filter(|e| shelf.get().keeps(e)).count()).saturating_sub(shown.get());
                    if left == 0 {
                        String::new()
                    } else {
                        format!(r#"<button type="button" class="gmini gmore__btn">{} ({left})</button>"#, t.play_more)
                    }
                }).on_click(move |_e| {
                    if !after_a_touch() {
                        shown.set(shown.get() + BEAST_PAGE);
                    }
                })),
        )
        .child(
            section()
                .class("gsettings")
                .attr("aria-label", t.play_settings)
                .child(h2().class("groster__title gsettings__title").attr("tabindex", "-1").text(t.play_settings))
                // Back to the world in one tap, the hand's first button in focus.
                .child(
                    div().class("glisten").child(
                        button()
                            .class("gtoggle gjump")
                            .attr("type", "button")
                            .on_click(move |_e| jump_to(".gstage", ".gpad .gbtn"))
                            .child(span().attr("aria-hidden", "true").html(icon("up")))
                            .child(span().text(t.play_back_to_game)),
                    ),
                )
                .child(div().class("gsettings__list").children_dyn(move || {
                    let current = settings.get();
                    let picker = people(&current, play, gl);
                    // A title before each section, so a long list reads (and jumps) by parts.
                    let mut last_group = None;
                    let rows: Vec<SettingRow> = {
                        koru_core::SettingKey::ALL
                            .iter()
                            .filter(|key| **key != koru_core::SettingKey::Character)
                            .map(|key| {
                                let choices = current
                                    .choices(*key)
                                    .into_iter()
                                    .map(|c| {
                                        let label = text::setting_value(*key, &c.settings, gl);
                                        (Command::Settings { settings: c.settings }, label, c.selected)
                                    })
                                    .collect();
                                let group = key.group();
                                let head = (last_group != Some(group)).then(|| text::setting_group(group, gl));
                                last_group = Some(group);
                                // « 🔊 Écouter »: its name, its value now and what it does.
                                let spoken = current.read_aloud.then(|| text::setting_spoken(*key, &current, gl));
                                (head, text::setting(*key, gl).to_owned(), text::setting_help(*key, gl).to_owned(), choices, spoken)
                            })
                            .collect()
                    };
                    std::iter::once(picker).chain(rows.into_iter()
                        .flat_map(|(head, name, help, choices, spoken)| {
                            let rate = current.speech_rate();
                            let hear = spoken.map(|said| {
                                let word = text::ui("listen", gl);
                                button()
                                    .class("gmini gsetting__listen")
                                    .attr("type", "button")
                                    .attr("aria-label", format!("{word} · {name}"))
                                    .on_click(move |_e| {
                                        if after_a_touch() {
                                            return;
                                        }
                                        #[cfg(target_arch = "wasm32")]
                                        crate::client::speak(&said, text::speech_lang(gl), rate);
                                        #[cfg(not(target_arch = "wasm32"))]
                                        let _ = (&said, rate);
                                    })
                                    .child(span().text(word))
                            });
                            let head = head.map(|h| -> Node { h3().class("gsettings__group").text(h).into() });
                            // The choices say which setting they set: « Oui » alone tells nothing
                            // to a screen reader.
                            let group_name = name.clone();
                            let row: Node = div()
                                .class("gsetting")
                                .child(p().class("gsetting__name").child(strong().text(name)).child(span().text(help)))
                                .children(hear)
                                .child(div().class("gseg").attr("role", "group").attr("aria-label", group_name).children(choices.into_iter().map(
                                    |(command, label, selected)| {
                                        button()
                                            .attr("type", "button")
                                            .attr("aria-pressed", selected.to_string())
                                            .on_click(move |_e| play(command.clone()))
                                            .text(label)
                                    },
                                )))
                                .into();
                            head.into_iter().chain(std::iter::once(row))
                        }))
                        .collect()
                }))
                // The game in a file: to take it to another phone or computer, or to keep
                // it safe before the browser is cleared. Nothing leaves the device.
                .child(
                    div()
                        .class("gsetting gfile")
                        .attr("role", "group")
                        .attr("aria-label", t.play_file_title)
                        .child(
                            p().class("gsetting__name")
                                .child(strong().text(t.play_file_title))
                                .child(span().text(t.play_file_help)),
                        )
                        .child(
                            button()
                                .class("gtoggle gfile__btn gfile__save")
                                .attr("type", "button")
                                .on_click(move |_e| {
                                    #[cfg(target_arch = "wasm32")]
                                    game.with(|g| crate::client::download(&file_name(lang), &g.save()));
                                })
                                .child(span().attr("aria-hidden", "true").html(icon("download")))
                                .child(span().text(t.play_file_save)),
                        )
                        .child(
                            button()
                                .class("gtoggle gfile__btn gfile__open")
                                .attr("type", "button")
                                .on_click(move |_e| {
                                    from_file.set(None);
                                    #[cfg(target_arch = "wasm32")]
                                    crate::client::pick_file(".gfile__input");
                                })
                                .child(span().attr("aria-hidden", "true").html(icon("save")))
                                .child(span().text(t.play_file_open)),
                        )
                        .child(
                            input()
                                .class("gfile__input")
                                .attr("type", "file")
                                .attr("accept", ".json,application/json,text/plain")
                                .attr("hidden", "")
                                .attr("tabindex", "-1")
                                .attr("aria-hidden", "true")
                                .on_mount(move |_el| {
                                    #[cfg(target_arch = "wasm32")]
                                    crate::client::on_file_text(_el, move |json| {
                                        say(match Game::load(&json) {
                                            Ok(found) => format!("{} {}", t.play_file_found, text::save_summary(&found, gl)),
                                            Err(koru_core::LoadError::TooNew(_)) => t.play_file_newer.to_owned(),
                                            Err(_) => t.play_file_bad.to_owned(),
                                        });
                                        from_file.set(Some(match Game::load(&json) {
                                            Ok(_) => Ok(json),
                                            Err(koru_core::LoadError::TooNew(_)) => Err(t.play_file_newer),
                                            Err(_) => Err(t.play_file_bad),
                                        }));
                                        focus_soon(".gfile__said");
                                    });
                                }),
                        )
                        .child(div().class("gfile__answer").children_dyn(move || {
                            match from_file.get() {
                                None => Vec::new(),
                                Some(Err(why)) => vec![
                                    p().class("gfile__said gfile__said--bad")
                                        .attr("role", "alert")
                                        .attr("tabindex", "-1")
                                        .text(why)
                                        .into(),
                                ],
                                Some(Ok(json)) => {
                                    let Ok(found) = Game::load(&json) else {
                                        return Vec::new();
                                    };
                                    vec![
                                        p().class("gfile__said")
                                            .attr("role", "status")
                                            .attr("tabindex", "-1")
                                            .child(strong().text(t.play_file_found))
                                            .child(span().text(text::save_summary(&found, gl)))
                                            .into(),
                                        // « Non » first: a late press of a switch, or a slip
                                        // of the finger, keeps the game being played.
                                        button()
                                            .class("gtoggle gfile__btn gfile__keep")
                                            .attr("type", "button")
                                            .on_click(move |_e| {
                                                from_file.set(None);
                                                focus_soon(".gfile__open");
                                            })
                                            .text(t.play_file_keep)
                                            .into(),
                                        button()
                                            .class("gtoggle gfile__btn gfile__take")
                                            .attr("type", "button")
                                            .on_click(move |_e| {
                                                if after_a_touch() {
                                                    return;
                                                }
                                                let Ok(found) = Game::load(&json) else {
                                                    return;
                                                };
                                                game.set(found);
                                                log.set(vec![t.play_file_taken.to_owned()]);
                                                fx.update(|f| *f = ("fx-arrive", f.1 + 1));
                                                from_file.set(None);
                                                confirm.set(false);
                                                #[cfg(target_arch = "wasm32")]
                                                {
                                                    game.with(|g| {
                                                        crate::client::store(SAVE_KEY, Some(&g.save()));
                                                        crate::client::world3d::show(g, Vec::new());
                                                    });
                                                    log.with(|l| {
                                                        crate::client::store(LOG_KEY, serde_json::to_string(l).ok().as_deref())
                                                    });
                                                }
                                                jump_to(".gstage", ".gpad .gbtn");
                                            })
                                            .text(t.play_file_take)
                                            .into(),
                                    ]
                                }
                            }
                        })),
                )
                // « Nouvelle partie » asks first, on other buttons: a second tap on the same
                // place (a tremor, a spasm) used to erase the whole game. What would be
                // erased is told, and « Non » comes first.
                .child(div().class("gnew").children_dyn(move || {
                    if !confirm.get() {
                        return vec![
                            button()
                                .class("gtoggle gtoggle--reset")
                                .attr("type", "button")
                                .on_click(move |_e| {
                                    confirm.set(true);
                                    let summary = game.with(|g| text::save_summary(g, gl));
                                    say(format!("{} {summary}. {}", t.play_new_warn, t.play_new_tip));
                                    focus_soon(".gnew__said");
                                })
                                .text(t.play_new)
                                .into(),
                        ];
                    }
                    let summary = game.with(|g| text::save_summary(g, gl));
                    vec![
                        p().class("gfile__said gfile__said--bad gnew__said")
                            .attr("role", "status")
                            .attr("tabindex", "-1")
                            .child(strong().text(t.play_new_warn))
                            .child(span().text(summary))
                            .child(span().class("gnew__tip").text(t.play_new_tip))
                            .into(),
                        button()
                            .class("gtoggle gnew__keep")
                            .attr("type", "button")
                            .on_click(move |_e| {
                                confirm.set(false);
                                focus_soon(".gtoggle--reset");
                            })
                            .text(t.play_file_keep)
                            .into(),
                        button()
                            .class("gtoggle gnew__erase")
                            .attr("type", "button")
                            .on_click(move |_e| {
                                if after_a_touch() {
                                    return;
                                }
                                game.set(Game::begin(js_seed()));
                                log.set(vec![t.play_new_game.to_owned(), wake()]);
                                fx.update(|f| *f = ("fx-arrive", f.1 + 1));
                                confirm.set(false);
                                from_file.set(None);
                                #[cfg(target_arch = "wasm32")]
                                {
                                    crate::client::store(SAVE_KEY, None);
                                    crate::client::store(LOG_KEY, None);
                                    // The world shows the new game at once, not at the next tap.
                                    game.with(|g| crate::client::world3d::show(g, Vec::new()));
                                }
                                jump_to(".gstage", ".gpad .gbtn");
                            })
                            .text(t.play_confirm)
                            .into(),
                    ]
                })),
        )
        .into()
}

/// The name of the file a game is kept in: « koru-partie-2026-12-09.json ».
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn file_name(lang: Lang) -> String {
    let word = match lang {
        Lang::Fr => "partie",
        Lang::En => "game",
        Lang::Es => "partida",
    };
    #[cfg(target_arch = "wasm32")]
    let day: String = String::from(js_sys::Date::new_0().to_iso_string())
        .chars()
        .take(10)
        .collect();
    #[cfg(not(target_arch = "wasm32"))]
    let day = String::from("day");
    format!("koru-{word}-{day}.json")
}

/// How long the phone vibrates after a tap (0: not at all), from its events.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn haptic(events: &[Event]) -> u32 {
    let has = |f: fn(&Event) -> bool| events.iter().any(f);
    if has(|e| {
        matches!(
            e,
            Event::Befriended { .. } | Event::Evolved { .. } | Event::QuestCompleted { .. }
        )
    }) {
        120
    } else if has(|e| {
        matches!(
            e,
            Event::Moved {
                side: koru_core::Side::Wild
                    | koru_core::Side::Foe(_)
                    | koru_core::Side::Boss
                    | koru_core::Side::Duel,
                ..
            } | Event::Encounter { .. }
                | Event::RivalSends { .. }
        )
    }) {
        40
    } else if has(|e| matches!(e, Event::Trust { .. } | Event::Petted { .. })) {
        20
    } else {
        0
    }
}

/// The character picker: the current character, and the 250 to choose from (their
/// portraits come from the server as they scroll into view).
fn people<F: Fn(Command) + Copy + 'static>(
    current: &koru_core::Settings,
    play: F,
    gl: GameLang,
) -> Node {
    let key = koru_core::SettingKey::Character;
    let name = |n: u8| {
        let mut s = current.clone();
        s.character = n;
        text::setting_value(key, &s, gl)
    };
    // Each portrait is a window on the sheet of all of them (10 columns, 25 rows).
    let picture = |n: u8| {
        let (col, row) = (u32::from(n) % 10, u32::from(n) / 10);
        span()
            .class("gpeople__face")
            .attr("role", "img")
            .attr("aria-label", name(n))
            .attr(
                "style",
                format!(
                    "background-position:{:.4}% {:.4}%",
                    col as f32 * 100.0 / 9.0,
                    row as f32 * 100.0 / 24.0
                ),
            )
    };
    details()
        .class("gsetting gpeople")
        .child(
            summary()
                .class("gpeople__now")
                .child(picture(current.character))
                .child(
                    p().class("gsetting__name")
                        .child(strong().text(name(current.character)))
                        .child(span().text(text::setting_help(key, gl))),
                ),
        )
        // Who to show: everyone, women or men (radio buttons; the page's style hides the
        // others, nothing is redrawn).
        .child(
            div()
                .class("gpeople__who")
                .attr("role", "radiogroup")
                .attr(
                    "aria-label",
                    match gl {
                        GameLang::Fr => "Qui montrer",
                        GameLang::En => "Who to show",
                        GameLang::Es => "A quién mostrar",
                    },
                )
                .children(
                    [
                        ("all", ["Tous", "All", "Todos"]),
                        ("f", ["Femmes", "Women", "Mujeres"]),
                        ("m", ["Hommes", "Men", "Hombres"]),
                    ]
                    .into_iter()
                    .map(|(id, words)| {
                        let word = match gl {
                            GameLang::Fr => words[0],
                            GameLang::En => words[1],
                            GameLang::Es => words[2],
                        };
                        let input = input()
                            .attr("type", "radio")
                            .attr("name", "gpeople-who")
                            .attr("value", id)
                            .attr("id", format!("gpeople-{id}"));
                        let input = if id == "all" {
                            input.attr("checked", "")
                        } else {
                            input
                        };
                        Node::from(
                            label()
                                .attr("for", format!("gpeople-{id}"))
                                .child(input)
                                .child(span().text(word)),
                        )
                    }),
                ),
        )
        .child(
            div()
                .class("gpeople__grid")
                .attr("role", "group")
                .attr("aria-label", text::setting(key, gl))
                .children(current.choices(key).into_iter().map(|c| {
                    let n = c.settings.character;
                    let female = koru_view::people::everyone()
                        .get(usize::from(n))
                        .is_some_and(|p| p.female);
                    let command = Command::Settings {
                        settings: c.settings,
                    };
                    button()
                        .attr("type", "button")
                        .attr("data-who", if female { "f" } else { "m" })
                        .attr("aria-pressed", c.selected.to_string())
                        .on_click(move |_e| play(command.clone()))
                        .child(picture(n))
                        .child(span().text(format!("{}", u16::from(n) + 1)))
                })),
        )
        .into()
}

/// A row of the settings screen: the title of its section when it starts one, name,
/// help, its choices (command, label, selected), and what the voice says of it with
/// "read aloud".
type SettingRow = (
    Option<&'static str>,
    String,
    String,
    Vec<(Command, String, bool)>,
    Option<String>,
);

/// Buttons: a command and its label.
type Buttons = Vec<(Command, String)>;

/// A creature of the team (`slot`) or of the refuge, with its buttons.
fn card<F: Fn(Command) -> bool + Copy + 'static>(
    c: &koru_core::Creature,
    slot: Option<usize>,
    buttons: Buttons,
    // "Read aloud" on: the pace of the voice, for « 🔊 Écouter ».
    hear: Option<f32>,
    play: F,
    t: &'static crate::i18n::Texts,
    gl: GameLang,
) -> Element {
    let mut li = li().class(if slot == Some(0) {
        "gcard is-lead"
    } else {
        "gcard"
    });
    if let Some(slot) = slot {
        li = li.child(span().class("gcard__pos").text((slot + 1).to_string()));
    }
    li.child(
        span()
            .class("gcard__art")
            .attr("aria-hidden", "true")
            .html(art(c.species, c.stage, "")),
    )
    .child(
        div()
            .class("gcard__info")
            .child(
                p().class("gname")
                    .child(strong().text(text::species(c.species, c.stage)))
                    .child(span().class("gsexwrap").html(sex(c, gl)))
                    .child(span().text(format!(
                        "{} {} · {}",
                        t.play_level,
                        c.level,
                        text::kind(c.species, gl)
                    )))
                    // Put away: it does not follow through the world.
                    .child(span().class("gtag").text(if c.stowed {
                        text::ui("stowed", gl)
                    } else {
                        ""
                    })),
            )
            .child(div().class("gcard__bars").html(format!(
                "{}{}{}",
                bar(
                    "gbar--hp",
                    u32::from(c.hp),
                    u32::from(c.max_hp()),
                    t.play_energy
                ),
                bar("gbar--bond", u32::from(c.bond), 100, t.bond),
                xp(c, gl)
            ))),
    )
    .child(
        div()
            .class("gcard__actions")
            .children(buttons.into_iter().map(|(command, label)| {
                let short = label.split(" · ").next().unwrap_or(&label).to_owned();
                let ic = match &command {
                    Command::Reorder { to: 0, .. } => "up",
                    Command::Reorder { from, to } if to < from => "up",
                    Command::Reorder { .. } => "down",
                    Command::ToRefuge { .. } => "home",
                    Command::Stow { stowed: true, .. } => "pause",
                    Command::Stow { stowed: false, .. } => "paw",
                    Command::UseItem { .. } => "leaf",
                    _ => "right",
                };
                button()
                    .class("gmini")
                    .attr("type", "button")
                    .attr("aria-label", label)
                    .on_click(move |_e| {
                        play(command.clone());
                    })
                    .child(span().attr("aria-hidden", "true").html(icon(ic)))
                    .child(span().text(short))
            }))
            // « 🔊 Écouter »: its gauges in words.
            .children(hear.map(|_rate| {
                let said = text::creature_spoken(c, gl);
                let word = text::ui("listen", gl);
                button()
                    .class("gmini gcard__listen")
                    .attr("type", "button")
                    .attr(
                        "aria-label",
                        format!("{word} · {}", text::species(c.species, c.stage)),
                    )
                    .on_click(move |_e| {
                        if after_a_touch() {
                            return;
                        }
                        #[cfg(target_arch = "wasm32")]
                        crate::client::speak(&said, text::speech_lang(gl), _rate);
                        #[cfg(not(target_arch = "wasm32"))]
                        let _ = &said;
                    })
                    .child(span().text(word))
            })),
    )
}

/// Every species: drawn when met, a silhouette otherwise.
fn bestiary(
    entries: &[koru_core::game::BestiaryEntry],
    shelf: koru_core::Shelf,
    shown: usize,
    listen: bool,
    t: &crate::i18n::Texts,
    gl: GameLang,
) -> String {
    let mut html = String::new();
    if !entries.iter().any(|e| shelf.keeps(e)) {
        return format!(r#"<li class="gempty">{}</li>"#, text::ui("shelf_empty", gl));
    }
    let seek = text::ui("seek", gl);
    // The place in the whole list stays the species' number (`data-seek`).
    for (i, e) in entries
        .iter()
        .enumerate()
        .filter(|(_, e)| shelf.keeps(e))
        .take(shown)
    {
        let class = match (e.seen, e.befriended) {
            (_, true) => "gbeast is-friend",
            (true, false) => "gbeast is-seen",
            _ => "gbeast is-unknown",
        };
        let name = if e.seen {
            text::species(e.species, e.best_stage).to_owned()
        } else {
            text::unknown_numbered(e.species, gl)
        };
        let mut badges = String::new();
        if e.seen {
            badges.push_str(&format!(
                r#"<span class="gchip">{}</span>"#,
                text::kind(e.species, gl)
            ));
        }
        if e.befriended {
            badges.push_str(&format!(
                r#"<span class="gchip gchip--friend">{}</span>"#,
                t.play_friend
            ));
        } else if e.seen {
            badges.push_str(&format!(r#"<span class="gchip">{}</span>"#, t.play_seen));
        }
        if e.owned > 0 {
            badges.push_str(&format!(
                r#"<span class="gchip">{} {}</span>"#,
                e.owned, t.play_owned
            ));
        }
        let story = if e.seen {
            text::species_story(e.species, gl)
        } else {
            ""
        };
        // Where to find it, the silhouettes too: a reason to go and look, and one tap to
        // go there.
        let mut habitat = text::habitat(e.species, gl);
        let mut buttons = String::new();
        if !e.befriended {
            buttons.push_str(&format!(
                r#"<button type="button" class="gmini gbeast__seek" data-seek="{i}" aria-label="{seek} · {name}">{seek}</button>"#
            ));
        }
        // "Read aloud": hear who it is and where it lives.
        if listen {
            let hear = text::ui("listen", gl);
            buttons.push_str(&format!(
                r#"<button type="button" class="gmini gbeast__listen" data-listen="{i}" aria-label="{hear} · {name}">{hear}</button>"#
            ));
        }
        if !buttons.is_empty() {
            habitat = format!(r#"{habitat}</p><p class="gbeast__go">{buttons}"#);
        }
        html.push_str(&format!(
            r#"<li class="{class}"><span class="gbeast__art" aria-hidden="true">{}</span><p class="gname"><strong>{name}</strong></p><p class="gbeast__badges">{badges}</p><p class="gbeast__story">{story}</p><p class="gbeast__where">{habitat}</p></li>"#,
            art(e.species, e.best_stage, "")
        ));
    }
    html
}

/// The picture of a thing of the bag.
fn item_emoji(item: ItemId) -> &'static str {
    match item {
        ItemId::SweetBerry => "🍓",
        ItemId::SourBerry => "🍋",
        ItemId::SpicyBerry => "🌶️",
        ItemId::Tea => "🍵",
        ItemId::GreatTea => "🫖",
        ItemId::AwakeningSeed => "🌱",
    }
}

/// On which side of the screen the thing of `command` is (the creature to meet, the
/// person to talk to), the camera turned by `turn` degrees as the little map is.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn bearing(game: &Game, command: &Command, turn: f32) -> Option<text::Bearing> {
    let p = game.spot(command)?;
    let me = game.position;
    koru_view::map::bearing(
        (p[0] - me[0]) as f32 / 10.0,
        (p[1] - me[1]) as f32 / 10.0,
        turn,
    )
}

/// The little map around the player, as SVG (drawn by `koru_view::map`), the way the
/// camera looks up.
fn map_svg(game: &Game, lang: GameLang, radius: f32) -> String {
    #[cfg(target_arch = "wasm32")]
    let (map, turn) = {
        let mut map = koru_view::map::map_around(game, radius);
        map.goal = crate::client::world3d::goal();
        (map, crate::client::world3d::heading())
    };
    #[cfg(not(target_arch = "wasm32"))]
    let (map, turn) = (koru_view::map::map_around(game, radius), 0.0f32);
    koru_view::map::svg(&map, turn, lang)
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

#[cfg(target_arch = "wasm32")]
thread_local! {
    /// When the game was last kept in the browser (ms), and whether steps came since.
    static LAST_SAVE: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    static UNSAVED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// "Break reminder": when the play started again (after the last break), and the last
    /// check (a long gap means the page slept: a break too).
    static PLAY_SINCE: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    static LAST_TICK: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    /// "Ignore repeated taps": when a button of the game last played (ms).
    static LAST_TAP: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    /// "Hold duration": when the finger last went down and came up (ms), the button it
    /// went down on, and whether the click now is the one made when it was let go.
    static PRESS: std::cell::Cell<(f64, f64)> = const { std::cell::Cell::new((0.0, -1e12)) };
    static PRESSED: std::cell::RefCell<Option<web_sys::Element>> = const { std::cell::RefCell::new(None) };
    static HELD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Walking on its own (the « Avancer tout seul » button).
    static CRUISE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Starts or stops walking on its own, and shows it on the button.
#[cfg(target_arch = "wasm32")]
fn cruise(on: bool, play: impl Fn(Vec<Command>)) {
    CRUISE.with(|c| c.set(on));
    if let Ok(Some(b)) = crate::client::document().query_selector(".gcruise") {
        let _ = b.set_attribute("aria-pressed", if on { "true" } else { "false" });
    }
    if on {
        crate::client::world3d::drive(0.0, 1.0);
    } else {
        crate::client::world3d::drive(0.0, 0.0);
        if let Some(c) = crate::client::world3d::settle() {
            play(vec![c]);
        }
    }
}

/// The joystick and the arrow keys: while one is held, the character keeps walking that
/// way, a step every quarter of a second. Let go while walking on its own, it goes on
/// straight ahead of the view.
/// A touch on a map of `radius` metres (the little one, the big one): the character walks
/// there on its own; then `done`.
#[cfg(target_arch = "wasm32")]
fn map_touch(
    map: &web_sys::Element,
    radius: f32,
    play: impl Fn(Vec<Command>) + Copy + 'static,
    done: impl Fn() + 'static,
) {
    let target = map.clone();
    crate::client::on::<web_sys::PointerEvent>(map, "pointerdown", false, move |e| {
        e.prevent_default();
        let r = target.get_bounding_client_rect();
        let half = (r.width().min(r.height()) / 2.0).max(1.0);
        let u = ((f64::from(e.client_x()) - r.left() - r.width() / 2.0) / half) as f32;
        let v = ((f64::from(e.client_y()) - r.top() - r.height() / 2.0) / half) as f32;
        if u.hypot(v) > 1.0 {
            return;
        }
        if CRUISE.with(std::cell::Cell::get) {
            cruise(false, play);
        }
        let turn = crate::client::world3d::heading();
        let [east, north] = koru_view::map::from_map(u, v, turn, radius);
        crate::client::world3d::head_for(east, north);
        done();
    });
}

#[cfg(target_arch = "wasm32")]
fn stick(el: web_sys::Element, play: impl Fn(Vec<Command>) + Copy + 'static) {
    use std::cell::Cell;
    use std::rc::Rc;
    use wasm_bindgen::JsCast;
    let push = Rc::new(Cell::new((0.0f32, 0.0f32)));
    let keys = Rc::new(Cell::new((0.0f32, 0.0f32)));
    let held = Rc::new(Cell::new(false));
    let knob = el
        .query_selector(".gstick__knob")
        .ok()
        .flatten()
        .and_then(|k| k.dyn_into::<web_sys::HtmlElement>().ok());
    let place = {
        let knob = knob.clone();
        move |x: f32, y: f32| {
            if let Some(k) = &knob {
                let _ = k.style().set_property(
                    "transform",
                    &format!("translate({:.0}%, {:.0}%)", x * 60.0, -y * 60.0),
                );
            }
        }
    };
    let aim = {
        let el = el.clone();
        let push = push.clone();
        let place = place.clone();
        move |e: &web_sys::PointerEvent| {
            let r = el.get_bounding_client_rect();
            let radius = (r.width() / 2.0).max(1.0);
            let mut x = ((f64::from(e.client_x()) - r.left() - radius) / radius) as f32;
            let mut y = -((f64::from(e.client_y()) - r.top() - radius) / radius) as f32;
            let len = (x * x + y * y).sqrt();
            if len > 1.0 {
                x /= len;
                y /= len;
            }
            push.set((x, y));
            place(x, y);
            crate::client::world3d::drive(x, y);
        }
    };
    {
        let (held, aim, el2) = (held.clone(), aim.clone(), el.clone());
        crate::client::on::<web_sys::PointerEvent>(&el, "pointerdown", false, move |e| {
            e.prevent_default();
            let _ = el2.set_pointer_capture(e.pointer_id());
            held.set(true);
            aim(&e);
        });
    }
    {
        let (held, aim) = (held.clone(), aim.clone());
        crate::client::on::<web_sys::PointerEvent>(&el, "pointermove", true, move |e| {
            if held.get() {
                aim(&e);
            }
        });
    }
    for event in ["pointerup", "pointercancel", "lostpointercapture"] {
        let (held, push, place) = (held.clone(), push.clone(), place.clone());
        crate::client::on::<web_sys::PointerEvent>(&el, event, true, move |_| {
            if !held.get() {
                return;
            }
            held.set(false);
            push.set((0.0, 0.0));
            place(0.0, 0.0);
            if CRUISE.with(Cell::get) {
                crate::client::world3d::drive(0.0, 1.0);
                return;
            }
            // Let go: a few steps to stop, and the game learns where.
            crate::client::world3d::drive(0.0, 0.0);
            if let Some(c) = crate::client::world3d::settle() {
                play(vec![c]);
            }
        });
    }
    // The arrow keys (and W A S D / Z Q S D), on a keyboard.
    let key = |k: &str| -> Option<(f32, f32)> {
        match k {
            "ArrowUp" | "w" | "z" | "W" | "Z" => Some((0.0, 1.0)),
            "ArrowDown" | "s" | "S" => Some((0.0, -1.0)),
            "ArrowLeft" | "a" | "q" | "A" | "Q" => Some((-1.0, 0.0)),
            "ArrowRight" | "d" | "D" => Some((1.0, 0.0)),
            _ => None,
        }
    };
    let window: web_sys::EventTarget = crate::client::window().into();
    {
        let keys = keys.clone();
        crate::client::on::<web_sys::KeyboardEvent>(&window, "keydown", true, move |e| {
            let typing = e
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|t| matches!(t.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT"));
            if let (Some((x, y)), false) = (key(&e.key()), typing) {
                let (kx, ky) = keys.get();
                let held = ((kx + x).clamp(-1.0, 1.0), (ky + y).clamp(-1.0, 1.0));
                keys.set(held);
                crate::client::world3d::drive(held.0, held.1);
                // A first step at once.
                if let Some(c) = crate::client::world3d::steer(x, y) {
                    play(vec![c]);
                }
            }
        });
    }
    {
        let keys = keys.clone();
        crate::client::on::<web_sys::KeyboardEvent>(&window, "keyup", true, move |e| {
            if let Some((x, y)) = key(&e.key()) {
                let (kx, ky) = keys.get();
                let (nx, ny) = (
                    if x != 0.0 { 0.0 } else { kx },
                    if y != 0.0 { 0.0 } else { ky },
                );
                keys.set((nx, ny));
                if (nx, ny) == (0.0, 0.0) && CRUISE.with(Cell::get) {
                    crate::client::world3d::drive(0.0, 1.0);
                    return;
                }
                crate::client::world3d::drive(nx, ny);
                if (nx, ny) == (0.0, 0.0)
                    && let Some(c) = crate::client::world3d::settle()
                {
                    play(vec![c]);
                }
            }
        });
    }
    // A touch on the little map: the character walks there on its own.
    if let Ok(Some(map)) = crate::client::document().query_selector(".gmap") {
        map_touch(&map, koru_view::map::RADIUS, play, || {});
    }
    crate::client::every(250, move || {
        let (mut x, mut y) = if held.get() { push.get() } else { keys.get() };
        // The joystick or the keys take over from the little map.
        if (x, y) != (0.0, 0.0) {
            crate::client::world3d::stop_heading();
        } else if !CRUISE.with(Cell::get)
            && let Some([gx, gy]) = crate::client::world3d::guide()
        {
            if (gx, gy) == (0.0, 0.0) {
                // There: a few steps to stop, and the game learns where.
                crate::client::world3d::drive(0.0, 0.0);
                if let Some(c) = crate::client::world3d::settle() {
                    play(vec![c]);
                }
                return;
            }
            crate::client::world3d::drive(gx, gy);
            match crate::client::world3d::steer(gx, gy) {
                Some(c) => play(vec![c]),
                None => {
                    crate::client::world3d::stop_heading();
                    crate::client::world3d::drive(0.0, 0.0);
                }
            }
            return;
        }
        let cruising = CRUISE.with(Cell::get) && (x, y) == (0.0, 0.0);
        if cruising {
            (x, y) = (0.0, 1.0);
            // The view may have turned: straight ahead of it again.
            crate::client::world3d::drive(x, y);
        }
        match crate::client::world3d::steer(x, y) {
            Some(c) => play(vec![c]),
            // A battle (or the end of the game): no more walking on its own.
            None if cruising => cruise(false, play),
            None => {}
        }
    });
}

/// Text made safe to put in HTML.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::lead_emoji;

    #[test]
    fn the_bestiary_shows_a_page_at_a_time() {
        let game = koru_core::Game::new(7);
        let entries = game.bestiary();
        let t = crate::i18n::Lang::Fr.texts();
        let gl = koru_core::text::Lang::Fr;
        let cards = |shelf, shown| {
            super::bestiary(&entries, shelf, shown, false, t, gl)
                .matches("<li class=\"gbeast")
                .count()
        };
        assert_eq!(
            cards(koru_core::Shelf::All, super::BEAST_PAGE),
            super::BEAST_PAGE
        );
        assert_eq!(cards(koru_core::Shelf::All, 2 * super::BEAST_PAGE), 48);
        assert_eq!(cards(koru_core::Shelf::All, 1000), entries.len());
        // The first friend alone on its shelf: no page to turn.
        assert_eq!(cards(koru_core::Shelf::Friends, super::BEAST_PAGE), 1);
    }

    #[test]
    fn a_label_s_own_picture_takes_the_place_of_the_icon() {
        assert_eq!(lead_emoji("⚔ Défier Sacha"), Some(("⚔", "Défier Sacha")));
        assert_eq!(
            lead_emoji("🤝 Jusqu'à l'amitié"),
            Some(("🤝", "Jusqu'à l'amitié"))
        );
        assert_eq!(
            lead_emoji("🪙 Boutique de Morgan"),
            Some(("🪙", "Boutique de Morgan"))
        );
        assert_eq!(
            lead_emoji("➜ Vers Mamie Aroha (270 m)"),
            Some(("➜", "Vers Mamie Aroha (270 m)"))
        );
        // Words stay words.
        assert_eq!(lead_emoji("Explorer"), None);
        assert_eq!(lead_emoji("Tisane → Koruval"), None);
        assert_eq!(lead_emoji("Acheter : baie douce · 10 🪙"), None);
        assert_eq!(lead_emoji("🪙"), None);
    }
}
