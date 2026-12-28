//! KORU in Godot, all in Rust: the game (koru-core) and its presentation (koru-view)
//! drive Godot through godot-rust. Godot draws, speaks, vibrates and runs on the phone;
//! it decides nothing. No GDScript, no C#.

use std::path::PathBuf;

use godot::classes::notify::NodeNotification;
use godot::classes::{
    DisplayServer, INode, Input, InputEvent, InputEventKey, InputEventScreenDrag,
    InputEventScreenTouch, Node, Os, ProjectSettings, Time,
};
use godot::global::Key;
use godot::prelude::*;
use koru_core::text::{self, Lang};
use koru_core::{Command, Event, Game};

mod gfx;
mod save;
mod theme;
mod ui;
mod world;

use ui::{Act, Sheet, Ui};
use world::World;

struct KoruExtension;

#[gdextension]
unsafe impl ExtensionLibrary for KoruExtension {}

/// Seconds since the start.
pub fn now() -> f64 {
    Time::singleton().get_ticks_usec() as f64 / 1_000_000.0
}

/// The language of the phone, when the game speaks it; English otherwise.
fn device_lang() -> Lang {
    let code = Os::singleton().get_locale_language().to_string();
    Lang::parse(&code).unwrap_or(Lang::En)
}

/// How many lines of what happened stay on screen.
const LOG: usize = 3;
/// A walk is kept every few seconds; anything else at once.
const WALK_SAVE: f64 = 3.0;

/// The game: the root of `main.tscn`.
#[derive(GodotClass)]
#[class(base = Node)]
pub struct Koru {
    base: Base<Node>,
    game: Game,
    lang: Lang,
    world: Option<World>,
    ui: Option<Ui>,
    save_path: PathBuf,
    last: f64,
    last_save: f64,
    unsaved: bool,
    /// What happened lately, in words.
    log: Vec<String>,
    /// What each button of the interface does, by its number.
    acts: Vec<Act>,
    sheet: Option<Sheet>,
    /// The page of the game's buttons when there are more than fit.
    page: usize,
    /// The joystick as held (x, y from −1 to 1), and when it last took a step.
    stick: Option<(f32, f32)>,
    stepped: f64,
    /// « Avancer tout seul »: straight ahead without holding the joystick.
    cruise: bool,
    /// The button pressed and since when; when a button last played.
    down: Option<(usize, f64)>,
    last_play: f64,
    /// Scanning: the lit button (its place in the order) and when the light moved.
    lit: usize,
    lit_at: f64,
    /// Fingers on the world: where each is, where the first went down, whether it
    /// became a drag.
    fingers: Vec<(i32, Vector2)>,
    touch_from: Option<Vector2>,
    dragged: bool,
    /// Since when the player plays without a break, and whether the reminder shows.
    playing_since: f64,
    break_due: bool,
    /// The interface to build again before the next picture.
    dirty: bool,
    /// Tried from the command line: nothing is saved.
    trying: bool,
    /// `--check`: says so and quits after a few pictures (for the CI).
    check: Option<u32>,
    /// The way the camera looks (degrees, as the little map turns).
    pub heading: f32,
}

#[godot_api]
impl INode for Koru {
    fn init(base: Base<Node>) -> Self {
        let dir = ProjectSettings::singleton()
            .globalize_path("user://")
            .to_string();
        let save_path = PathBuf::from(dir).join(save::FILE);
        let stamp = Time::singleton()
            .get_datetime_string_from_system()
            .to_string()
            .replace(['-', ':'], "")
            .replace('T', "-");
        let seed = Time::singleton().get_unix_time_from_system() as u64;
        let (game, kept) = save::open(&save_path, seed, &stamp);
        let lang = device_lang();
        let mut log = Vec::new();
        if let Some(kept) = kept {
            godot_warn!("KORU: unreadable save kept aside as {}", kept.display());
            log.push(
                ui::tr(
                    lang,
                    [
                        "La sauvegarde illisible a été mise de côté ; une nouvelle partie commence.",
                        "The unreadable save was put aside; a new game starts.",
                        "La partida ilegible se guardó aparte; empieza una nueva.",
                    ],
                )
                .to_owned(),
            );
        }
        Koru {
            base,
            game,
            lang,
            world: None,
            ui: None,
            save_path,
            last: 0.0,
            last_save: 0.0,
            unsaved: false,
            log,
            acts: Vec::new(),
            sheet: None,
            page: 0,
            stick: None,
            stepped: 0.0,
            cruise: false,
            down: None,
            last_play: -10.0,
            lit: 0,
            lit_at: 0.0,
            fingers: Vec::new(),
            touch_from: None,
            dragged: false,
            playing_since: 0.0,
            break_due: false,
            dirty: true,
            heading: 0.0,
            trying: false,
            check: None,
        }
    }

    fn ready(&mut self) {
        self.trial();
        let scenario = self
            .base()
            .get_viewport()
            .and_then(|v| v.find_world_3d())
            .map(|w| w.get_scenario())
            .unwrap_or(Rid::Invalid);
        // The world and the interface hang from a node of their own, added through
        // `base_mut` (Godot tells `Koru` about new children while it is busy here).
        let mut node = Node::new_alloc();
        node.set_name("Stage");
        self.base_mut().add_child(&node);
        let mut world = World::new(&mut node, scenario);
        world.show(&self.game, Vec::new(), now());
        self.world = Some(world);
        self.ui = Some(Ui::new(&mut node));
        self.connect_controls();
        self.last = now();
        self.playing_since = now();
        // The screen stays on while playing.
        DisplayServer::singleton().screen_set_keep_on(true);
    }

    fn process(&mut self, _delta: f64) {
        let t = now();
        let dt = ((t - self.last) as f32).clamp(0.0, 0.1);
        self.last = t;
        self.walk(t);
        self.scan(t);
        self.remind(t);
        if self.unsaved && t - self.last_save > WALK_SAVE {
            self.keep();
        }
        let size = self
            .base()
            .get_viewport()
            .map_or(Vector2::new(720.0, 1280.0), |v| v.get_visible_rect().size);
        let aspect = size.x / size.y.max(1.0);
        if let Some(world) = self.world.as_mut() {
            world.frame(t, dt, aspect);
            let (eye, target, _) = world.director.camera();
            let (fx, fz) = (target[0] - eye[0], target[2] - eye[2]);
            if fx.hypot(fz) > 1e-3 {
                let angle = -90.0 - (-fz).atan2(fx).to_degrees();
                let turned = (angle - self.heading + 540.0).rem_euclid(360.0) - 180.0;
                if turned.abs() >= 2.0 {
                    self.heading = angle;
                    self.turn_map();
                }
            }
        }
        if self.dirty {
            self.dirty = false;
            self.rebuild();
        }
        if let Some(n) = self.check.as_mut() {
            *n += 1;
            if *n == 30 {
                godot_print!(
                    "KORU: ok, {} buttons, chapter {}",
                    self.acts.len(),
                    self.game.story.chapter
                );
                self.base().get_tree().quit();
            }
        }
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        // A switch (or a keyboard): Space or Enter chooses, Tab moves the light.
        if let Ok(key) = event.clone().try_cast::<InputEventKey>() {
            if key.is_pressed() && !key.is_echo() {
                match key.get_keycode() {
                    Key::SPACE | Key::ENTER if self.game.settings.scan => {
                        self.press(Act::ScanChoose)
                    }
                    Key::TAB if self.game.settings.scan => self.press(Act::ScanNext),
                    Key::ESCAPE | Key::BACK if self.sheet.is_some() => self.press(Act::Close),
                    _ => {}
                }
            }
            return;
        }
        // The world: a tap walks there, meets a creature or picks something up; a drag
        // turns the camera; two fingers bring it closer or further.
        if let Ok(touch) = event.clone().try_cast::<InputEventScreenTouch>() {
            let (id, at) = (touch.get_index(), touch.get_position());
            if touch.is_pressed() {
                self.fingers.retain(|f| f.0 != id);
                self.fingers.push((id, at));
                if self.fingers.len() == 1 {
                    self.touch_from = Some(at);
                    self.dragged = false;
                } else {
                    self.touch_from = None;
                }
            } else {
                let alone = self.fingers.len() == 1;
                self.fingers.retain(|f| f.0 != id);
                if alone
                    && !self.dragged
                    && let Some(from) = self.touch_from.take()
                    && from.distance_to(at) < 14.0
                {
                    self.tap_world(at);
                }
            }
            return;
        }
        if let Ok(drag) = event.try_cast::<InputEventScreenDrag>() {
            let (id, at) = (drag.get_index(), drag.get_position());
            if self.fingers.len() >= 2 {
                let apart = |f: &[(i32, Vector2)]| f[0].1.distance_to(f[1].1);
                let before = apart(&self.fingers);
                if let Some(f) = self.fingers.iter_mut().find(|f| f.0 == id) {
                    f.1 = at;
                }
                let after = apart(&self.fingers);
                if before > 10.0
                    && after > 10.0
                    && let Some(w) = self.world.as_mut()
                {
                    w.director.zoom(before / after);
                }
                return;
            }
            if let Some(from) = self.touch_from
                && (self.dragged || from.distance_to(at) >= 14.0)
            {
                self.dragged = true;
                if let Some(w) = self.world.as_mut() {
                    w.director.orbit(drag.get_relative().x * 0.45);
                }
            }
        }
    }

    fn on_notification(&mut self, what: NodeNotification) {
        // Kept when the app goes to the background or closes.
        if matches!(
            what,
            NodeNotification::WM_CLOSE_REQUEST | NodeNotification::APPLICATION_PAUSED
        ) && self.unsaved
        {
            self.keep();
        }
    }
}

impl Koru {
    /// Plays commands until the game accepts one; shows, says and keeps what happened.
    pub fn play(&mut self, commands: Vec<Command>) {
        for command in commands {
            let Ok(events) = self.game.apply(command) else {
                continue;
            };
            self.happened(events);
            return;
        }
    }

    fn happened(&mut self, events: Vec<Event>) {
        let t = now();
        let lang = self.lang;
        let before = self.log.len();
        self.log.extend(
            events
                .iter()
                .map(|e| text::describe(e, lang))
                .filter(|l| !l.is_empty()),
        );
        // All of a scene stays, however long (the epilogue tells more than a few lines).
        let told = if events.iter().any(|e| matches!(e, Event::Scene { .. })) {
            self.log.len() - before
        } else {
            0
        };
        let extra = self.log.len().saturating_sub(LOG.max(told));
        self.log.drain(..extra);
        let effects = koru_view::stage::effects(&events);
        if self.game.settings.haptics && effects.iter().any(|e| e.haptic) {
            Input::singleton()
                .vibrate_handheld_ex()
                .duration_ms(45)
                .done();
        }
        if let Some(w) = self.world.as_mut() {
            w.show(&self.game, effects, t);
        }
        // "Read aloud": the phone's voice says what happened (nothing while walking).
        let said = text::spoken(&events, lang);
        if self.game.settings.read_aloud && !said.is_empty() {
            self.speak(&said);
        }
        let walking = events.iter().all(|e| matches!(e, Event::Walked { .. }));
        if walking && t - self.last_save < WALK_SAVE {
            self.unsaved = true;
        } else {
            self.keep();
        }
        if self.break_due {
            self.break_due = false;
            self.playing_since = t;
        }
        // Walking only moves the world: the buttons change when something happens.
        if !walking || self.game.actions().len() != self.acts.len() {
            self.lit = 0;
            self.lit_at = t;
            self.dirty = true;
        }
    }

    /// For trying the game from the command line (`godot -- --play=3 --sheet=team`):
    /// the first button played a few times, a sheet opened. Nothing is saved then.
    fn trial(&mut self) {
        for arg in Os::singleton().get_cmdline_user_args().as_slice() {
            let arg = arg.to_string();
            if let Some(n) = arg.strip_prefix("--play=") {
                self.trying = true;
                for _ in 0..n.parse::<usize>().unwrap_or(0) {
                    let first = self.game.actions().into_iter().next();
                    if let Some(c) = first {
                        self.play(vec![c]);
                    }
                }
            } else if let Some(name) = arg.strip_prefix("--sheet=") {
                self.trying = true;
                self.sheet = match name {
                    "team" => Some(Sheet::Team),
                    "bag" => Some(Sheet::Bag),
                    "map" => Some(Sheet::Map),
                    "settings" => Some(Sheet::Settings),
                    "story" => Some(Sheet::Story),
                    "bestiary" => Some(Sheet::Bestiary),
                    _ => None,
                };
            } else if arg == "--check" {
                self.trying = true;
                self.check = Some(0);
            } else if arg == "--scan" {
                self.trying = true;
                self.game.settings.scan = true;
            } else if arg == "--left" {
                self.trying = true;
                self.game.settings.hand = koru_core::settings::Hand::Left;
            } else if arg == "--new" {
                self.trying = true;
                self.game = Game::begin(1);
            }
        }
    }

    /// Writes the game on the phone.
    fn keep(&mut self) {
        if self.trying {
            return;
        }
        if let Some(dir) = self.save_path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = save::write(&self.game, &self.save_path) {
            godot_warn!("KORU: the game could not be kept: {e}");
        }
        self.last_save = now();
        self.unsaved = false;
    }

    /// The phone's voice, in the game's language and at the pace of the settings.
    pub fn speak(&self, words: &str) {
        let mut ds = DisplayServer::singleton();
        let voices = ds.tts_get_voices_for_language(text::speech_lang(self.lang));
        let Some(voice) = voices.as_slice().first().cloned() else {
            return;
        };
        ds.tts_speak_ex(&text::speakable(words), &voice)
            .rate(self.game.settings.speech_rate())
            .interrupt(true)
            .done();
    }

    fn tap_world(&mut self, at: Vector2) {
        if self.sheet.is_some() {
            return;
        }
        let size = self
            .base()
            .get_viewport()
            .map_or(Vector2::new(720.0, 1280.0), |v| v.get_visible_rect().size);
        let commands = self
            .world
            .as_ref()
            .and_then(|w| w.tap(at.x, at.y, size.x, size.y));
        if let Some(commands) = commands {
            self.cruise = false;
            self.play(commands);
        }
    }

    /// The joystick held, the walk on its own or the place of the map: the character
    /// walks every picture, and the game learns the steps a few times a second.
    fn walk(&mut self, t: f64) {
        let Some(world) = self.world.as_mut() else {
            return;
        };
        let held = self.stick.filter(|s| *s != (0.0, 0.0));
        let (x, y) = match held {
            Some(s) => {
                world.director.stop_heading();
                s
            }
            None if self.cruise => (0.0, 1.0),
            None => match world.director.guide() {
                Some([0.0, 0.0]) => {
                    world.director.drive(0.0, 0.0);
                    let settle = world.director.settle();
                    if let Some(c) = settle {
                        self.play(vec![c]);
                    }
                    return;
                }
                Some([gx, gy]) => (gx, gy),
                None => return,
            },
        };
        world.director.drive(x, y);
        if t - self.stepped < 0.25 {
            return;
        }
        self.stepped = t;
        match world.director.steer(x, y) {
            Some(c) => self.play(vec![c]),
            None => {
                // A battle (or the end of the game): no more walking on its own.
                if self.cruise {
                    self.cruise = false;
                    self.dirty = true;
                }
                if held.is_none() {
                    world.director.stop_heading();
                    world.director.drive(0.0, 0.0);
                }
            }
        }
    }

    /// The joystick let go: a few steps to stop, and the game learns where.
    pub fn let_go(&mut self) {
        self.stick = None;
        if self.cruise {
            return;
        }
        let settle = self.world.as_mut().and_then(|w| {
            w.director.drive(0.0, 0.0);
            w.director.settle()
        });
        if let Some(c) = settle {
            self.play(vec![c]);
        }
    }

    /// The scanning light moves on by itself (unless step by step).
    fn scan(&mut self, t: f64) {
        let s = &self.game.settings;
        if !s.scan || s.scan_step() || self.order().is_empty() {
            return;
        }
        if (t - self.lit_at) * 1000.0 >= f64::from(s.scan_ms) {
            self.press(Act::ScanNext);
        }
    }

    /// « Fais une pause »: after the minutes chosen, a gentle reminder.
    fn remind(&mut self, t: f64) {
        let minutes = self.game.settings.break_min;
        if minutes == 0 || self.break_due {
            return;
        }
        if t - self.playing_since >= f64::from(minutes) * 60.0 {
            self.break_due = true;
            self.dirty = true;
            if self.game.settings.read_aloud {
                self.speak(text::ui("break_time", self.lang));
            }
            if self.game.settings.haptics {
                Input::singleton()
                    .vibrate_handheld_ex()
                    .duration_ms(80)
                    .done();
            }
        }
    }
}
