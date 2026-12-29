//! The native bridge of KORU's game logic: a small C ABI that the phone apps call, the
//! iOS layer (Swift) and Android. Everything crosses as UTF-8 JSON, so
//! the interface stays at seven functions while the game grows.
//!
//! Strings returned by the library belong to it: give them back with
//! [`koru_string_free`]. A game is freed with [`koru_game_free`].

use std::ffi::{CStr, CString, c_char};
use std::ptr;

use koru_core::text::{self, Lang};
use koru_core::{Command, Game};

/// The header of this library, for Swift (module map) and C consumers.
pub const HEADER: &str = include_str!("../include/koru.h");

pub mod director;
pub mod view;

/// An opaque game.
pub struct KoruGame {
    pub(crate) game: Game,
    lang: Lang,
    /// The effects of the last command, until the director shows them.
    pub(crate) effects: Vec<koru_view::stage::Effect>,
}

pub(crate) fn to_c(s: String) -> *mut c_char {
    CString::new(s).map_or(ptr::null_mut(), CString::into_raw)
}

/// # Safety
/// `s` is null or a valid NUL-terminated string.
pub(crate) unsafe fn from_c<'a>(s: *const c_char) -> Option<&'a str> {
    if s.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(s) }.to_str().ok()
}

fn error(message: &str) -> String {
    serde_json::json!({ "ok": false, "error": message }).to_string()
}

/// Buttons: the localized label and the command, also as a ready-made string; with
/// `has_spot`, `east` and `north`, where the thing it is about stands (metres from the
/// player), to say on which side of the screen it is (`koru_view_bearing`, `bearings`).
fn button_list(g: &KoruGame, commands: Vec<Command>) -> Vec<serde_json::Value> {
    let me = g.game.position;
    commands
        .into_iter()
        .map(|a| {
            let command_json = serde_json::to_string(&a).expect("commands serialize");
            let label = text::action(&a, &g.game, g.lang);
            // The label as the voice reads it (scanning with "read aloud").
            let spoken = text::button_spoken(&label, g.lang);
            let spot = g.game.spot(&a);
            let [east, north] = spot.map_or([0.0, 0.0], |p| {
                [(p[0] - me[0]) as f32 / 10.0, (p[1] - me[1]) as f32 / 10.0]
            });
            serde_json::json!({
                "label": label, "spoken": spoken, "command": a, "command_json": command_json,
                "has_spot": spot.is_some(), "east": east, "north": north,
            })
        })
        .collect()
}

/// Male, female or both, in words.
fn sex_name(sex: koru_core::creature::Sex, lang: Lang) -> &'static str {
    text::ui(
        match sex {
            koru_core::creature::Sex::Male => "male",
            koru_core::creature::Sex::Female => "female",
            koru_core::creature::Sex::Both => "both",
        },
        lang,
    )
}

/// A creature of the team or the refuge, with what can be done with it.
fn creature(
    g: &KoruGame,
    c: &koru_core::Creature,
    actions: Vec<serde_json::Value>,
) -> serde_json::Value {
    serde_json::json!({
        "species": c.species, "key": c.species.key(), "name": text::species(c.species, c.stage),
        "element": text::kind(c.species, g.lang),
        "stage": c.stage, "level": c.level, "hp": c.hp, "max_hp": c.max_hp(), "bond": c.bond,
        "can_evolve": c.can_evolve(), "actions": actions,
        "xp": c.xp, "xp_next": c.xp_to_next(), "sex": c.sex(), "sex_symbol": c.sex().symbol(),
        "sex_name": sex_name(c.sex(), g.lang),
        "stowed": c.stowed,
        // Its gauges in words, for « 🔊 Écouter » (`labels.listen`).
        "spoken": text::creature_spoken(c, g.lang),
    })
}

/// What the screen shows: the state, the localized buttons and the current quest.
fn snapshot(g: &KoruGame) -> serde_json::Value {
    let game = &g.game;
    // The command twice: as JSON, and as a ready-made string for engines that only send
    // it back.
    let actions = button_list(g, game.actions());
    let quest = game.quests.active().map(|q| {
        serde_json::json!({ "id": q, "title": text::quest_title(q, g.lang), "goal": text::quest_goal_now(game, q, g.lang) })
    });
    serde_json::json!({
        "place": game.place,
        "place_name": text::whereabouts(game, g.lang).1,
        "zone_name": text::whereabouts(game, g.lang).0,
        "raining": game.raining(),
        "rainbow": game.rainbow(),
        "in_battle": game.battle.is_some(),
        "team": game.team.iter().enumerate().map(|(i, c)| creature(g, c, button_list(g, game.team_actions(i)))).collect::<Vec<_>>(),
        "refuge": game.refuge.iter().enumerate().map(|(i, c)| creature(g, c, button_list(g, game.refuge_actions(i)))).collect::<Vec<_>>(),
        "team_size": koru_core::game::TEAM_SIZE,
        "text_delay_ms": game.settings.text_delay_ms(),
        // The voice of "read aloud": its language and pace (1: the voice's usual pace).
        "speech_lang": text::speech_lang(g.lang),
        "speech_rate": game.settings.speech_rate(),
        "settings_screen": koru_core::SettingKey::ALL.iter().map(|key| {
            let choices: Vec<serde_json::Value> = game.settings.choices(*key).into_iter().map(|c| {
                let label = text::setting_value(*key, &c.settings, g.lang);
                let command = Command::Settings { settings: c.settings };
                serde_json::json!({
                    "label": label,
                    "selected": c.selected,
                    "command_json": serde_json::to_string(&command).expect("commands serialize"),
                })
            }).collect();
            serde_json::json!({
                "key": key, "name": text::setting(*key, g.lang), "help": text::setting_help(*key, g.lang),
                // The section the setting belongs to, to title it once.
                "group": key.group(), "group_name": text::setting_group(key.group(), g.lang),
                "choices": choices,
                // Its name, its value and what it does, for « 🔊 Écouter » (`labels.listen`).
                "spoken": text::setting_spoken(*key, &game.settings, g.lang),
            })
        }).collect::<Vec<_>>(),
        // The sides of the screen in words, in the order of `koru_view_bearing`.
        "bearings": text::Bearing::ALL.iter().map(|b| text::bearing(*b, g.lang)).collect::<Vec<_>>(),
        "labels": text::UI_KEYS.iter().map(|k| (k.to_string(), serde_json::Value::from(text::ui(k, g.lang)))).collect::<serde_json::Map<_, _>>(),
        "bestiary": game.bestiary().into_iter().map(|e| serde_json::json!({
            "key": e.species.key(),
            "name": if e.seen { text::species(e.species, e.best_stage).to_owned() } else { text::unknown_numbered(e.species, g.lang) },
            "element": if e.seen { text::kind(e.species, g.lang) } else { "?".into() },
            "story": if e.seen { text::species_story(e.species, g.lang) } else { "" },
            "habitat": text::habitat(e.species, g.lang),
            // Not a friend yet: one tap walks to where it lives (`labels.seek`).
            "seek_json": (!e.befriended).then(|| serde_json::to_string(&Command::Seek { species: e.species }).expect("commands serialize")),
            "seen": e.seen, "befriended": e.befriended, "owned": e.owned, "stage": e.best_stage,
            // Its shelf besides "all" (`friends`, `seen`, `unknown`), to list only those.
            // What the voice reads with « 🔊 Écouter » (`labels.listen`).
            "spoken": text::beast_spoken(&e, g.lang),
            "shelf": koru_core::Shelf::ALL[1..].iter().find(|s| s.keeps(&e)).copied().unwrap_or_default(),
        })).collect::<Vec<_>>(),
        // The shelves of the bestiary, in order: their key and their word.
        "shelves": koru_core::Shelf::ALL.iter().map(|s| serde_json::json!({ "key": s, "label": text::ui(s.key(), g.lang) })).collect::<Vec<_>>(),
        "battle": game.battle.as_ref().map(|b| serde_json::json!({
            "species": b.wild.species, "key": b.wild.species.key(),
            "name": text::species(b.wild.species, b.wild.stage), "level": b.wild.level,
            "hp": b.wild.hp, "max_hp": b.wild.max_hp(), "trust": b.trust, "resting": b.resting,
            "sex": b.wild.sex(), "sex_symbol": b.wild.sex().symbol(), "sex_name": sex_name(b.wild.sex(), g.lang),
            // Against Maël: his team, instead of the trust to win.
            "rival_team": text::rival_team(b, g.lang).unwrap_or_default(),
        })),
        // The bag, pocket by pocket, with what can be done with each thing now.
        "bag": game.bag().into_iter().map(|e| serde_json::json!({
            "item": e.item, "name": text::item(e.item, g.lang), "help": text::item_help(e.item, g.lang),
            "pocket": text::pocket(e.pocket, g.lang), "count": e.count,
            // For « 🔊 Écouter » (`labels.listen`).
            "spoken": text::item_spoken(e.item, e.count, g.lang),
            "actions": button_list(g, e.actions),
        })).collect::<Vec<_>>(),
        "coins": game.coins,
        "badges": game.badges.len(),
        "badge_list": text::badges(game, g.lang),
        "adventure": text::adventure(game, g.lang),
        // What happens in the world now (`labels.news`), the nearest first.
        "news": text::news(game, g.lang).into_iter().map(|c| serde_json::json!({
            "land": c.land.key(), "title": c.title, "story": c.story, "spoken": c.spoken,
            "go_label": c.go.as_ref().map(|(_, l)| l),
            "go_json": c.go.as_ref().map(|(c, _)| serde_json::to_string(c).expect("commands serialize")),
        })).collect::<Vec<_>>(),
        // The notebook of the ten great lands (`labels.lands`): one tap walks to each.
        "lands": text::land_cards(game, g.lang).into_iter().map(|c| serde_json::json!({
            "key": c.land.key(), "name": c.name, "seen": c.seen, "calmed": c.calmed,
            "state": c.state, "story": c.story, "spoken": c.spoken,
            "tint": koru_view::realms::tint(c.land),
            "go_label": c.go.as_ref().map(|(_, l)| l),
            "go_json": c.go.as_ref().map(|(c, _)| serde_json::to_string(c).expect("commands serialize")),
        })).collect::<Vec<_>>(),
        "favor_list": text::favors(game, g.lang),
        "inventory": game.inventory.iter().map(|(i, n)| serde_json::json!({
            "item": i, "name": text::item(*i, g.lang), "count": n,
        })).collect::<Vec<_>>(),
        "quest": quest,
        // The story: its title, and what to do next.
        "story": serde_json::json!({
            "title": format!(
                "{} · {}",
                koru_core::tales::title(g.lang),
                koru_core::tales::chapter_label(&game.story, g.lang)
            ),
            "goal": koru_core::tales::goal(&game.story, g.lang),
            // What everyone said so far, to read again.
            "recap": koru_core::tales::recap(game, g.lang),
            // The endings, and what opens each (from the third act on).
            "paths": koru_core::tales::paths(game, g.lang),
        }),
        "story_done": game.story.done(),
        // What to do now (story, quest, favours), for « 🔊 Écouter » by the banner.
        "goals_spoken": text::goals_spoken(game, g.lang),
        "settings": game.settings,
        "actions": actions,
    })
}

/// A new game (`save` null or empty) or a saved one. `lang` is `fr`, `en` or `es`.
/// Returns null when the save cannot be read.
///
/// # Safety
/// `save` and `lang` are null or valid NUL-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_new(
    seed: u64,
    save: *const c_char,
    lang: *const c_char,
) -> *mut KoruGame {
    let lang = unsafe { from_c(lang) }
        .and_then(Lang::parse)
        .unwrap_or(Lang::En);
    let game = match unsafe { from_c(save) }.filter(|s| !s.trim().is_empty()) {
        Some(json) => match Game::load(json) {
            Ok(game) => game,
            Err(_) => return ptr::null_mut(),
        },
        None => Game::begin(seed),
    };
    Box::into_raw(Box::new(KoruGame {
        game,
        lang,
        effects: Vec::new(),
    }))
}

/// Plays one command (JSON, as listed in the `actions` of the state). Returns
/// `{"ok":true,"events":[{"event":…,"text":"…"}],"speak":…,"state":…}` or
/// `{"ok":false,"error":…}`. `speak` is `{"text","lang","rate"}` for the device's voice
/// when the player chose "read aloud" (null otherwise, or when there is nothing to say).
///
/// # Safety
/// `game` comes from [`koru_game_new`]; `command` is a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_apply(
    game: *mut KoruGame,
    command: *const c_char,
) -> *mut c_char {
    let Some(g) = (unsafe { game.as_mut() }) else {
        return to_c(error("null game"));
    };
    let Some(json) = (unsafe { from_c(command) }) else {
        return to_c(error("invalid command string"));
    };
    let command: Command = match serde_json::from_str(json) {
        Ok(c) => c,
        Err(e) => return to_c(error(&e.to_string())),
    };
    match g.game.apply(command) {
        Ok(raw) => {
            let events: Vec<serde_json::Value> = raw
                .iter()
                .map(|e| {
                    let kind = serde_json::to_value(e)
                        .ok()
                        .and_then(|v| v.get("type").and_then(|t| t.as_str().map(str::to_owned)))
                        .unwrap_or_default();
                    serde_json::json!({ "event": e, "kind": kind, "text": text::describe(e, g.lang) })
                })
                .collect();
            let effects = koru_view::stage::effects(&raw);
            g.effects = effects.clone();
            // "Read aloud": what the device's voice says, cleaned of pictures.
            let said = text::spoken(&raw, g.lang);
            let speak = (g.game.settings.read_aloud && !said.is_empty()).then(|| {
                serde_json::json!({
                    "text": said,
                    "lang": text::speech_lang(g.lang),
                    "rate": g.game.settings.speech_rate(),
                })
            });
            to_c(
                serde_json::json!({ "ok": true, "events": events, "effects": effects, "speak": speak, "state": snapshot(g) })
                    .to_string(),
            )
        }
        Err(e) => to_c(error(&e.to_string())),
    }
}

/// The current state, with the localized buttons (JSON).
///
/// # Safety
/// `game` comes from [`koru_game_new`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_state(game: *const KoruGame) -> *mut c_char {
    match unsafe { game.as_ref() } {
        Some(g) => to_c(snapshot(g).to_string()),
        None => to_c(error("null game")),
    }
}

/// The save (JSON), to keep on the device.
///
/// # Safety
/// `game` comes from [`koru_game_new`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_save(game: *const KoruGame) -> *mut c_char {
    match unsafe { game.as_ref() } {
        Some(g) => to_c(g.game.save()),
        None => ptr::null_mut(),
    }
}

/// Changes the language of texts (`fr`, `en`, `es`). Returns false for an unknown code.
///
/// # Safety
/// `game` comes from [`koru_game_new`]; `lang` is a valid NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_set_lang(game: *mut KoruGame, lang: *const c_char) -> bool {
    let (Some(g), Some(lang)) = (
        unsafe { game.as_mut() },
        unsafe { from_c(lang) }.and_then(Lang::parse),
    ) else {
        return false;
    };
    g.lang = lang;
    true
}

/// # Safety
/// `game` comes from [`koru_game_new`] and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_game_free(game: *mut KoruGame) {
    if !game.is_null() {
        drop(unsafe { Box::from_raw(game) });
    }
}

/// # Safety
/// `s` was returned by this library and is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn koru_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(s: *mut c_char) -> serde_json::Value {
        assert!(!s.is_null());
        let text = unsafe { CStr::from_ptr(s) }.to_str().unwrap().to_owned();
        unsafe { koru_string_free(s) };
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn plays_through_the_c_interface() {
        unsafe {
            let lang = CString::new("fr").unwrap();
            let game = koru_game_new(7, ptr::null(), lang.as_ptr());
            let mut state = take(koru_game_state(game));
            assert_eq!(state["place_name"], "Le campement");
            // The prologue: one button after the other, up to Mamie Aroha.
            assert!(
                state["story"]["title"]
                    .as_str()
                    .unwrap()
                    .ends_with("Prologue")
            );
            assert_eq!(state["story"]["recap"], serde_json::json!([]));
            for kind in ["follow", "choose", "decide", "touch_sign"] {
                assert_eq!(state["actions"][0]["command"]["type"], kind);
                let first = state["actions"][0]["command"].to_string();
                let first = CString::new(first).unwrap();
                state = take(koru_game_apply(game, first.as_ptr()))["state"].take();
            }
            // What the iOS kit reads (`KoruStory`, `storyDone`, `inBattle`, `textDelayMs`).
            assert!(
                state["story"]["title"]
                    .as_str()
                    .unwrap()
                    .ends_with("Chapitre 1 / 21")
            );
            assert!(
                state["story"]["goal"]
                    .as_str()
                    .unwrap()
                    .contains("Mamie Aroha")
            );
            assert_eq!(state["story"]["recap"].as_array().unwrap().len(), 2);
            assert_eq!(state["story"]["paths"], serde_json::json!([]));
            assert_eq!(state["story_done"], false);
            // Each setting as the voice reads it (`KoruSettingRow.spoken`).
            let edge = state["settings_screen"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["key"] == "edge_mark")
                .unwrap();
            assert!(
                edge["spoken"]
                    .as_str()
                    .unwrap()
                    .starts_with("Repère sur le bord : Aucun. ")
            );
            assert_eq!(state["in_battle"], false);
            assert_eq!(state["zone_name"], "La Clairière des fougères");
            assert!(state["text_delay_ms"].as_u64().unwrap() > 0);
            assert_eq!(state["team"][0]["xp"], 0);
            assert!(!state["team"][0]["sex_name"].as_str().unwrap().is_empty());
            let go = state["actions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["command"]["type"] == "go")
                .unwrap()["command"]
                .to_string();
            let go = CString::new(go).unwrap();
            let result = take(koru_game_apply(game, go.as_ptr()));
            assert_eq!(result["ok"], true);
            assert_eq!(result["events"][0]["kind"], "walked");
            assert_eq!(result["events"][1]["kind"], "arrived");
            assert!(
                result["events"][1]["text"]
                    .as_str()
                    .unwrap()
                    .starts_with("✨ La prairie")
            );
            let state = &result["state"];
            assert_eq!(state["zone_name"], "La Clairière des fougères");
            assert_eq!(state["raining"], false);
            assert_eq!(state["rainbow"], false);
            assert_eq!(state["team_size"], 7);
            assert_eq!(state["bestiary"].as_array().unwrap().len(), 151);
            assert!(state["team"][0]["xp_next"].as_u64().unwrap() > 0);
            assert!(
                state["team"][0]["spoken"]
                    .as_str()
                    .unwrap()
                    .starts_with("Koruval, niveau ")
            );
            assert!(["♂", "♀", "⚥"].contains(&state["team"][0]["sex_symbol"].as_str().unwrap()));
            assert_eq!(state["bestiary"][1]["name"], "Créature inconnue n°\u{a0}2");
            // The shelves: unknown, friend; and their words, « Toutes » first.
            assert_eq!(state["bestiary"][1]["shelf"], "unknown");
            // The companion is a friend from the start, at its own number.
            assert_eq!(state["bestiary"][149]["shelf"], "friends");
            assert_eq!(state["shelves"][0]["key"], "all");
            assert_eq!(state["shelves"][3]["label"], "À trouver");
            assert!(
                state["bestiary"][149]["spoken"]
                    .as_str()
                    .unwrap()
                    .starts_with("Koruval.")
            );
            assert_eq!(state["labels"]["listen"], "🔊 Écouter");
            assert!(
                state["goals_spoken"]
                    .as_str()
                    .unwrap()
                    .contains("Parle à Mamie Aroha")
            );
            // Where to find it, even unseen, and one tap to go there.
            assert_eq!(state["labels"]["seek"], "🧭 Chercher");
            assert!(
                state["bestiary"][1]["seek_json"]
                    .as_str()
                    .unwrap()
                    .contains("\"seek\"")
            );
            assert!(
                state["bestiary"][1]["habitat"]
                    .as_str()
                    .unwrap()
                    .starts_with("🔎 Où la trouver")
            );
            // The story: its chapter, and the prologue to read again.
            assert!(
                state["story"]["title"]
                    .as_str()
                    .unwrap()
                    .ends_with("Chapitre 1 / 21")
            );
            assert_eq!(state["story"]["recap"].as_array().unwrap().len(), 2);
            assert_eq!(state["labels"]["story_recap"], "Relire l'histoire");
            let screen = state["settings_screen"].as_array().unwrap();
            assert_eq!(screen.len(), 17);
            let edge = screen.iter().find(|r| r["key"] == "edge_mark").unwrap();
            assert_eq!(edge["choices"][2]["label"], "À droite");
            // Titled section by section.
            assert_eq!(screen[0]["group"], "controls");
            assert_eq!(screen[0]["group_name"], "Commandes");
            assert_eq!(edge["group_name"], "Affichage");
            assert_eq!(state["settings"]["edge_mark"], "off");
            let stick = screen.iter().find(|r| r["key"] == "stick").unwrap();
            assert_eq!(stick["choices"][2]["label"], "8 directions");
            assert_eq!(stick["group_name"], "Commandes");
            assert_eq!(state["settings"]["stick"], "free");
            let repeat = screen.iter().find(|r| r["key"] == "repeat").unwrap();
            assert_eq!(repeat["choices"][1]["label"], "Pendant 0,5\u{a0}s");
            let hold = screen.iter().find(|r| r["key"] == "hold").unwrap();
            assert_eq!(hold["name"], "Durée d'appui");
            assert_eq!(hold["choices"][2]["label"], "Tenir 0,6\u{a0}s");
            assert_eq!(hold["group_name"], "Commandes");
            assert_eq!(state["settings"]["hold_ms"], 0);
            let breaks = screen.iter().find(|r| r["key"] == "breaks").unwrap();
            assert_eq!(breaks["choices"][1]["label"], "Toutes les 20\u{a0}min");
            assert!(
                state["labels"]["break_time"]
                    .as_str()
                    .unwrap()
                    .contains("pause")
            );
            // The character picker: 250 choices, and its key.
            let character = screen.iter().find(|r| r["key"] == "character").unwrap();
            assert_eq!(character["choices"].as_array().unwrap().len(), 250);
            assert_eq!(screen[0]["name"], "Main qui joue");
            assert_eq!(screen[1]["name"], "Balayage");
            assert_eq!(screen[0]["choices"][1]["selected"], true);
            let first = &state["actions"][0];
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(first["command_json"].as_str().unwrap())
                    .unwrap(),
                first["command"]
            );

            // Silent by default; with "read aloud", the voice confirms the new setting.
            assert!(result["speak"].is_null());
            let read = screen
                .iter()
                .find(|r| r["key"] == "read_aloud")
                .unwrap()["choices"][1]["command_json"]
                .as_str()
                .unwrap()
                .to_owned();
            let read = CString::new(read).unwrap();
            let result = take(koru_game_apply(game, read.as_ptr()));
            assert_eq!(result["speak"]["text"], "Réglages enregistrés.");
            assert_eq!(result["speak"]["lang"], "fr-FR");
            assert_eq!(result["speak"]["rate"], 1.0);
            // Every button, as the voice announces it while scanning: no pictures.
            let state = &result["state"];
            assert_eq!(state["speech_lang"], "fr-FR");
            assert_eq!(state["labels"]["listen_again"], "Réécouter");
            assert_eq!(state["labels"]["auto_walk"], "Avancer tout seul");
            // The bag: pocket by pocket, with what each thing is for.
            assert_eq!(state["labels"]["bag"], "Sac");
            assert_eq!(state["labels"]["coins"], "Pièces");
            assert!(
                state["coins"].as_u64().is_some_and(|c| c >= 30),
                "a quest done pays"
            );
            // No badge yet: an empty list, one line per badge later.
            assert_eq!(state["badge_list"].as_array().map(Vec::len), Some(0));
            assert_eq!(state["favor_list"].as_array().map(Vec::len), Some(0));
            // The adventure at a glance: seven lines, the story first.
            let adventure = state["adventure"].as_array().unwrap();
            assert_eq!(adventure.len(), 9);
            assert_eq!(adventure[0], "📖 Histoire\u{a0}: Acte I · Chapitre 1 / 21");
            assert!(
                adventure[1]
                    .as_str()
                    .unwrap()
                    .starts_with("🤝 Espèces amies\u{a0}: ")
            );
            assert_eq!(state["labels"]["adventure"], "Ton aventure");
            let bag = state["bag"].as_array().unwrap();
            assert!(!bag.is_empty());
            assert_eq!(bag[0]["pocket"], "Baies");
            assert!(bag[0]["help"].as_str().unwrap().contains("confiance"));
            assert!(bag[0]["actions"].is_array());
            let said = bag[0]["spoken"].as_str().unwrap();
            assert!(
                said.starts_with(bag[0]["name"].as_str().unwrap()) && said.contains("confiance"),
                "{said}"
            );
            for a in state["actions"].as_array().unwrap() {
                let spoken = a["spoken"].as_str().unwrap();
                assert!(
                    !spoken.is_empty() && spoken.chars().all(|c| !matches!(c, '⚔' | '➜' | '🌿')),
                    "{spoken}"
                );
            }

            let bad = CString::new("{\"type\":\"fight\",\"slot\":0}").unwrap();
            assert_eq!(take(koru_game_apply(game, bad.as_ptr()))["ok"], false);

            let save = koru_game_save(game);
            let again = koru_game_new(0, save, lang.as_ptr());
            koru_string_free(save);
            assert_eq!(take(koru_game_state(again))["place"], "Meadow");
            let es = CString::new("es").unwrap();
            assert!(koru_game_set_lang(again, es.as_ptr()));
            assert_eq!(take(koru_game_state(again))["place_name"], "La pradera");
            koru_game_free(again);
            koru_game_free(game);

            let broken = CString::new("{oops").unwrap();
            assert!(koru_game_new(0, broken.as_ptr(), lang.as_ptr()).is_null());
        }
    }

    #[test]
    fn the_header_declares_every_function() {
        for f in [
            "koru_game_new",
            "koru_game_apply",
            "koru_game_state",
            "koru_game_save",
            "koru_game_set_lang",
            "koru_game_free",
            "koru_string_free",
        ] {
            assert!(HEADER.contains(&format!("{f}(")), "{f} missing from koru.h");
        }
    }
}
