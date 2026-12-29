//! The interface, built in Rust with Godot's controls: the game's buttons on the side of
//! the playing hand, the story, what just happened, the little map, the joystick, and
//! the sheets (team, bag, big map, settings, story, bestiary). Every word comes from the
//! game (`koru_core::text`); the buttons go through the accessibility settings (ignore
//! repeated taps, hold to press, scanning with a switch).

use godot::classes::control::{LayoutPreset, MouseFilter, SizeFlags};
use godot::classes::text_server::AutowrapMode;
use godot::classes::{
    BoxContainer, Button, CanvasLayer, ColorRect, Control, HBoxContainer, Image, ImageTexture,
    InputEvent, InputEventMouseButton, InputEventMouseMotion, InputEventScreenDrag,
    InputEventScreenTouch, Label, PanelContainer, ScrollContainer, StyleBoxFlat, TextureRect,
    VBoxContainer, image, texture_rect,
};
use godot::global::HorizontalAlignment;
use godot::prelude::*;
use koru_core::settings::{EdgeMark, Hand, SettingKey};
use koru_core::text::{self, Lang};
use koru_core::{Command, Game, Shelf, tales};
use koru_view::map;

use crate::{Koru, now, theme};

/// What a button does.
#[derive(Clone, Debug)]
pub enum Act {
    Play(Command),
    Open(Sheet),
    Close,
    /// The next page of the game's buttons.
    Page,
    Turn(f32),
    Zoom(f32),
    Cruise,
    /// Walk on its own to a place of the big map (metres east, north).
    HeadFor(f32, f32),
    BreakOk,
    ScanChoose,
    ScanNext,
    Shelf(Shelf),
    /// 24 more cards in the bestiary.
    More,
}

/// The sheets over the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Team,
    Bag,
    Map,
    Settings,
    Story,
    Bestiary,
}

/// A few words the game itself has no use for: the app's own.
pub fn tr(lang: Lang, t: [&'static str; 3]) -> &'static str {
    match lang {
        Lang::Fr => t[0],
        Lang::En => t[1],
        Lang::Es => t[2],
    }
}

/// How many cards of the bestiary show at once.
const BEAST_PAGE: usize = 24;
/// The little map: its size (pixels, before the scale) and what it shows (metres).
const MAP_SIZE: f32 = 176.0;

/// The parts of the interface that stay: the layer, the joystick and the little map
/// (rebuilt, they would drop a finger), and what is rebuilt when the game changes.
pub struct Ui {
    layer: Gd<CanvasLayer>,
    root: Option<Gd<Control>>,
    stick: Gd<Control>,
    knob: Gd<PanelContainer>,
    map: Gd<TextureRect>,
    /// The buttons, by number, with their look when not lit.
    buttons: Vec<(Gd<Button>, &'static str)>,
    /// The shelf of the bestiary and how many cards show.
    shelf: Shelf,
    shown: usize,
}

fn round(color: Color, radius: i32) -> Gd<StyleBoxFlat> {
    let mut b = StyleBoxFlat::new_gd();
    b.set_bg_color(color);
    b.set_corner_radius_all(radius);
    b.set_border_width_all(2);
    b.set_border_color(Color::from_rgba(1.0, 1.0, 1.0, 0.35));
    b
}

impl Ui {
    pub fn new(parent: &mut Gd<Node>) -> Ui {
        let mut layer = CanvasLayer::new_alloc();
        parent.add_child(&layer);
        let mut stick = Control::new_alloc();
        stick.set_mouse_filter(MouseFilter::STOP);
        let mut ring = PanelContainer::new_alloc();
        ring.add_theme_stylebox_override(
            "panel",
            &round(Color::from_rgba(0.02, 0.1, 0.1, 0.55), 999),
        );
        ring.set_anchors_preset(LayoutPreset::FULL_RECT);
        ring.set_mouse_filter(MouseFilter::IGNORE);
        stick.add_child(&ring);
        let mut knob = PanelContainer::new_alloc();
        knob.add_theme_stylebox_override(
            "panel",
            &round(Color::from_rgba(0.55, 0.94, 0.68, 0.9), 999),
        );
        knob.set_mouse_filter(MouseFilter::IGNORE);
        stick.add_child(&knob);
        layer.add_child(&stick);
        let mut map = TextureRect::new_alloc();
        map.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
        map.set_stretch_mode(texture_rect::StretchMode::KEEP_ASPECT_CENTERED);
        map.set_mouse_filter(MouseFilter::STOP);
        layer.add_child(&map);
        Ui {
            layer,
            root: None,
            stick,
            knob,
            map,
            buttons: Vec::new(),
            shelf: Shelf::All,
            shown: BEAST_PAGE,
        }
    }
}

fn label(text: &str, variation: &str) -> Gd<Label> {
    let mut l = Label::new_alloc();
    l.set_text(text);
    l.set_autowrap_mode(AutowrapMode::WORD_SMART);
    if !variation.is_empty() {
        l.set_theme_type_variation(variation);
    }
    l.set_mouse_filter(MouseFilter::IGNORE);
    l
}

fn vbox(gap: i32) -> Gd<VBoxContainer> {
    let mut b = VBoxContainer::new_alloc();
    b.add_theme_constant_override("separation", gap);
    b.set_mouse_filter(MouseFilter::IGNORE);
    b
}

fn hbox(gap: i32) -> Gd<HBoxContainer> {
    let mut b = HBoxContainer::new_alloc();
    b.add_theme_constant_override("separation", gap);
    b.set_mouse_filter(MouseFilter::IGNORE);
    b
}

/// Places `c` at `x`, `y` (pixels from the top left), `w` × `h`.
fn place(c: &mut Gd<impl Inherits<Control>>, x: f32, y: f32, w: f32, h: f32) {
    let mut c = c.clone().upcast::<Control>();
    c.set_position(Vector2::new(x, y));
    c.set_size(Vector2::new(w, h));
}

/// A map of `radius` metres around the player, turned by `turn`, `size` pixels wide.
fn map_texture(
    game: &Game,
    lang: Lang,
    turn: f32,
    radius: f32,
    size: u32,
) -> Option<Gd<ImageTexture>> {
    let m = map::map_around(game, radius);
    let picture = koru_view::texture::rasterise(&map::svg(&m, turn, lang), size);
    let bytes = PackedByteArray::from(picture.rgba.as_slice());
    let img = Image::create_from_data(
        picture.width as i32,
        picture.height as i32,
        false,
        image::Format::RGBA8,
        &bytes,
    )?;
    ImageTexture::create_from_image(&img)
}

impl Koru {
    fn scale(&self) -> f32 {
        f32::from(self.game.settings.target_scale) / 100.0
    }

    /// A button numbered for `act`, its words, and how it looks.
    fn button(&mut self, words: &str, act: Act, main: bool) -> Gd<Button> {
        let id = self.acts.len();
        self.acts.push(act);
        let mut b = Button::new_alloc();
        b.set_text(words);
        b.set_autowrap_mode(AutowrapMode::WORD_SMART);
        b.set_text_alignment(HorizontalAlignment::LEFT);
        b.set_custom_minimum_size(Vector2::new(0.0, 64.0 * self.scale()));
        b.set_h_size_flags(SizeFlags::EXPAND_FILL);
        let look = if main { "MainButton" } else { "" };
        b.set_theme_type_variation(look);
        if self.game.settings.scan {
            // The light chooses, not the focus.
            b.set_focus_mode(godot::classes::control::FocusMode::NONE);
        }
        let me = self.to_gd();
        b.signals()
            .button_down()
            .connect_other(&me, move |this: &mut Koru| this.down = Some((id, now())));
        b.signals()
            .pressed()
            .connect_other(&me, move |this: &mut Koru| this.pressed(id));
        if let Some(ui) = self.ui.as_mut() {
            ui.buttons.push((b.clone(), look));
        }
        b
    }

    /// A button let go: it plays if the settings count it (not a repeat too quick, held
    /// long enough).
    fn pressed(&mut self, id: usize) {
        let t = now();
        let held = match self.down.take() {
            Some((d, since)) if d == id => (t - since) * 1000.0,
            _ => 0.0,
        };
        let s = &self.game.settings;
        if !s.counts_tap((t - self.last_play) * 1000.0) || !s.counts_hold(held) {
            return;
        }
        self.last_play = t;
        if let Some(act) = self.acts.get(id).cloned() {
            self.press(act);
        }
    }

    pub fn press(&mut self, act: Act) {
        match act {
            Act::Play(c) => {
                self.cruise = false;
                self.play(vec![c]);
                self.dirty = true;
            }
            Act::Open(s) => {
                self.sheet = Some(s);
                self.lit = 0;
                self.dirty = true;
            }
            Act::Close => {
                self.sheet = None;
                self.lit = 0;
                self.dirty = true;
            }
            Act::Page => {
                self.page += 1;
                self.lit = 0;
                self.dirty = true;
            }
            Act::Turn(d) => {
                if let Some(w) = self.world.as_mut() {
                    w.director.orbit(d);
                }
            }
            Act::Zoom(f) => {
                if let Some(w) = self.world.as_mut() {
                    w.director.zoom(f);
                }
            }
            Act::Cruise => {
                self.cruise = !self.cruise;
                if !self.cruise {
                    self.let_go();
                }
                self.dirty = true;
            }
            Act::HeadFor(east, north) => {
                if let Some(w) = self.world.as_mut() {
                    w.director.head_for(east, north);
                }
                self.cruise = false;
                self.sheet = None;
                self.dirty = true;
            }
            Act::BreakOk => {
                self.break_due = false;
                self.playing_since = now();
                self.dirty = true;
            }
            Act::ScanChoose => {
                let order = self.order();
                if let Some(id) = order.get(self.lit.min(order.len().saturating_sub(1)))
                    && let Some(act) = self.acts.get(*id).cloned()
                {
                    self.press(act);
                }
            }
            Act::ScanNext => {
                let n = self.order().len().max(1);
                self.light((self.lit + 1) % n);
            }
            Act::Shelf(s) => {
                if let Some(ui) = self.ui.as_mut() {
                    ui.shelf = s;
                    ui.shown = BEAST_PAGE;
                }
                self.dirty = true;
            }
            Act::More => {
                if let Some(ui) = self.ui.as_mut() {
                    ui.shown += BEAST_PAGE;
                }
                self.dirty = true;
            }
        }
    }

    /// The buttons the scanning light goes through, in order: all but its own.
    pub fn order(&self) -> Vec<usize> {
        (0..self.acts.len())
            .filter(|&i| !matches!(self.acts[i], Act::ScanChoose | Act::ScanNext))
            .collect()
    }

    /// Lights the `n`-th button of the order, and says it with « Lire à voix haute ».
    fn light(&mut self, n: usize) {
        let order = self.order();
        let Some(ui) = self.ui.as_mut() else {
            return;
        };
        if let Some((b, look)) = order.get(self.lit).and_then(|i| ui.buttons.get_mut(*i)) {
            b.set_theme_type_variation(*look);
        }
        self.lit = n;
        self.lit_at = now();
        let Some(id) = order.get(n).copied() else {
            return;
        };
        if let Some((b, _)) = ui.buttons.get_mut(id) {
            b.set_theme_type_variation("LitButton");
        }
        if self.game.settings.read_aloud {
            let words = ui.buttons[id].0.get_text().to_string();
            let mut said = text::button_spoken(&words, self.lang);
            // Where the thing is, for whom does not look at one side.
            if let Act::Play(c) = &self.acts[id]
                && let Some(p) = self.game.spot(c)
            {
                let me = self.game.position;
                let (e, n) = ((p[0] - me[0]) as f32 / 10.0, (p[1] - me[1]) as f32 / 10.0);
                if let Some(b) = map::bearing(e, n, self.heading) {
                    said = format!("{said}, {}", text::bearing(b, self.lang));
                }
            }
            self.speak(&said);
        }
    }

    /// The little map, turned with the camera.
    pub fn turn_map(&mut self) {
        let size = (MAP_SIZE * self.scale()).round() as u32;
        let texture = map_texture(&self.game, self.lang, self.heading, map::RADIUS, size);
        if let (Some(ui), Some(t)) = (self.ui.as_mut(), texture) {
            ui.map.set_texture(&t);
        }
    }

    /// The joystick: a finger on it walks the character that way.
    fn stick_input(&mut self, event: Gd<InputEvent>) {
        let Some(ui) = self.ui.as_ref() else {
            return;
        };
        let size = ui.stick.get_size();
        let at = if let Ok(e) = event.clone().try_cast::<InputEventMouseButton>() {
            if !e.is_pressed() {
                self.let_go();
                self.place_knob(0.0, 0.0);
                return;
            }
            e.get_position()
        } else if let Ok(e) = event.clone().try_cast::<InputEventMouseMotion>() {
            if self.stick.is_none() {
                return;
            }
            e.get_position()
        } else if let Ok(e) = event.clone().try_cast::<InputEventScreenTouch>() {
            if !e.is_pressed() {
                self.let_go();
                self.place_knob(0.0, 0.0);
                return;
            }
            e.get_position()
        } else if let Ok(e) = event.try_cast::<InputEventScreenDrag>() {
            e.get_position()
        } else {
            return;
        };
        let r = (size.x / 2.0).max(1.0);
        let (mut x, mut y) = ((at.x - r) / r, -(at.y - r) / r);
        let len = x.hypot(y);
        if len > 1.0 {
            x /= len;
            y /= len;
        }
        self.cruise = false;
        if self.stick.is_none() {
            // A first step at once.
            let first = self.world.as_ref().and_then(|w| w.director.steer(x, y));
            if let Some(c) = first {
                self.play(vec![c]);
            }
        }
        self.stick = Some((x, y));
        self.place_knob(x, y);
    }

    fn place_knob(&mut self, x: f32, y: f32) {
        if let Some(ui) = self.ui.as_mut() {
            let size = ui.stick.get_size();
            let k = size.x * 0.42;
            let c = size / 2.0;
            ui.knob.set_size(Vector2::new(k, k));
            ui.knob.set_position(Vector2::new(
                c.x - k / 2.0 + x * size.x * 0.3,
                c.y - k / 2.0 - y * size.y * 0.3,
            ));
        }
    }

    /// A touch on the little map: the character walks there on its own.
    fn map_input(&mut self, event: Gd<InputEvent>) {
        let Ok(e) = event.try_cast::<InputEventMouseButton>() else {
            return;
        };
        if e.is_pressed() {
            return;
        }
        let Some(ui) = self.ui.as_ref() else {
            return;
        };
        let size = ui.map.get_size();
        let at = e.get_position();
        let (u, v) = (at.x / size.x * 2.0 - 1.0, at.y / size.y * 2.0 - 1.0);
        if u.hypot(v) > 1.0 {
            return;
        }
        let [east, north] = map::from_map(u, v, self.heading, map::RADIUS);
        self.cruise = false;
        if let Some(w) = self.world.as_mut() {
            w.director.head_for(east, north);
        }
    }

    /// Builds the interface again, as the game is now.
    pub fn rebuild(&mut self) {
        let lang = self.lang;
        let s = self.game.settings.clone();
        let scale = self.scale();
        let size = self
            .base()
            .get_viewport()
            .map_or(Vector2::new(720.0, 1280.0), |v| v.get_visible_rect().size);
        let (w, h) = (size.x, size.y);
        let right = s.hand == Hand::Right;
        if let Some(ui) = self.ui.as_mut() {
            if let Some(mut old) = ui.root.take() {
                old.queue_free();
            }
            ui.buttons.clear();
        }
        self.acts.clear();
        let mut root = Control::new_alloc();
        root.set_anchors_preset(LayoutPreset::FULL_RECT);
        root.set_mouse_filter(MouseFilter::IGNORE);
        root.set_theme(&theme::theme(scale, s.high_contrast));
        let pad = 14.0 * scale;
        let gap = (10.0 * scale) as i32;
        if let Some(sheet) = self.sheet {
            let mut panel = PanelContainer::new_alloc();
            panel.set_theme_type_variation("Sheet");
            panel.set_anchors_preset(LayoutPreset::FULL_RECT);
            let mut scroll = ScrollContainer::new_alloc();
            scroll
                .set_horizontal_scroll_mode(godot::classes::scroll_container::ScrollMode::DISABLED);
            let mut list = vbox(gap);
            list.set_h_size_flags(SizeFlags::EXPAND_FILL);
            // « Fermer » first, on the side of the hand.
            let mut top = hbox(gap);
            let mut title = label(&self.sheet_title(sheet), "Title");
            title.set_h_size_flags(SizeFlags::EXPAND_FILL);
            let mut close = self.button(text::ui("close", lang), Act::Close, false);
            close.set_h_size_flags(SizeFlags::SHRINK_END);
            close.set_autowrap_mode(AutowrapMode::OFF);
            close.set_text_alignment(HorizontalAlignment::CENTER);
            if right {
                top.add_child(&title);
                top.add_child(&close);
            } else {
                top.add_child(&close);
                top.add_child(&title);
            }
            list.add_child(&top);
            self.sheet_content(sheet, &mut list);
            scroll.add_child(&list);
            panel.add_child(&scroll);
            root.add_child(&panel);
        } else {
            self.screen(&mut root, w, h, pad, gap, right);
        }
        if self.break_due {
            let mut card = PanelContainer::new_alloc();
            let mut b = vbox(gap);
            b.add_child(&label(text::ui("break_time", lang), ""));
            let ok = self.button(text::ui("break_ok", lang), Act::BreakOk, true);
            b.add_child(&ok);
            card.add_child(&b);
            place(&mut card, pad * 2.0, h * 0.3, w - pad * 4.0, 0.0);
            root.add_child(&card);
        }
        // Scanning: one big button chooses what is lit (and one moves the light, step by
        // step); the light goes through every other button.
        if s.scan {
            let mut row = hbox(gap);
            if s.scan_step() {
                let next = self.button(text::ui("scan_next", lang), Act::ScanNext, false);
                row.add_child(&next);
            }
            let mut choose = self.button(text::ui("scan_choose", lang), Act::ScanChoose, true);
            choose.set_custom_minimum_size(Vector2::new(0.0, 110.0 * scale));
            choose.set_text_alignment(HorizontalAlignment::CENTER);
            // « Choisir » at the edge on the side of the hand.
            row.add_child(&choose);
            if !right {
                row.move_child(&choose, 0);
            }
            place(
                &mut row,
                pad,
                h - 130.0 * scale - pad,
                w - pad * 2.0,
                120.0 * scale,
            );
            root.add_child(&row);
        }
        // « Repère sur le bord »: a bright band along the forgotten side.
        if s.edge_mark != EdgeMark::Off {
            let mut band = ColorRect::new_alloc();
            band.set_color(theme::palette(s.high_contrast).lit);
            band.set_mouse_filter(MouseFilter::IGNORE);
            let x = if s.edge_mark == EdgeMark::Left {
                0.0
            } else {
                w - 10.0
            };
            place(&mut band, x, 0.0, 10.0, h);
            root.add_child(&band);
        }
        if let Some(ui) = self.ui.as_mut() {
            ui.layer.add_child(&root);
            ui.root = Some(root);
        }
        let n = self.order().len();
        if n > 0 && s.scan {
            self.lit = self.lit.min(n - 1);
            self.light(self.lit);
        }
    }

    /// The screen of play: story, what happened, map, the side buttons, the joystick and
    /// the game's buttons, all on the side of the playing hand.
    fn screen(&mut self, root: &mut Gd<Control>, w: f32, h: f32, pad: f32, gap: i32, right: bool) {
        let lang = self.lang;
        let scale = self.scale();
        let scan = self.game.settings.scan;
        let map_size = MAP_SIZE * scale;
        let side = |x: f32, width: f32| if right { w - x - width } else { x };
        // The little map, top corner on the side of the hand.
        let in_battle = self.game.battle.is_some();
        if let Some(ui) = self.ui.as_mut() {
            let mut m = ui.map.clone();
            place(&mut m, side(pad, map_size), pad, map_size, map_size);
            ui.map.set_visible(!in_battle);
        }
        self.turn_map();
        // The story, beside the little map: where, what to do. It keeps the map's height.
        let mut banner = PanelContainer::new_alloc();
        banner.set_clip_contents(true);
        let mut b = vbox((4.0 * scale) as i32);
        let (zone, place_name, _) = text::whereabouts(&self.game, lang);
        let mut whereabouts = format!("{zone} · {place_name}");
        if self.game.raining() {
            whereabouts = format!("{whereabouts} · {}", text::ui("raining", lang));
        }
        b.add_child(&label(&whereabouts, "Accent"));
        b.add_child(&label(tales::goal(&self.game.story, lang), ""));
        if let Some(q) = self.game.quests.active() {
            b.add_child(&label(
                &format!("📜 {}", text::quest_goal_now(&self.game, q, lang)),
                "Small",
            ));
        }
        banner.add_child(&b);
        let mut top = Control::new_alloc();
        top.set_clip_contents(true);
        top.set_mouse_filter(MouseFilter::IGNORE);
        top.add_child(&banner);
        banner.set_anchors_preset(LayoutPreset::TOP_WIDE);
        let banner_w = w - map_size - pad * 3.0;
        place(
            &mut top,
            side(map_size + pad * 2.0, banner_w),
            pad,
            banner_w,
            map_size,
        );
        root.add_child(&top);
        // What just happened, and the battle, right above the game's buttons.
        let mut news_lines: Vec<(String, &str)> =
            self.log.iter().map(|l| (l.clone(), "Small")).collect();
        if let Some(battle) = &self.game.battle {
            let wild = &battle.wild;
            let mut info = format!(
                "{} · {} {} · {} {}/{}",
                text::species(wild.species, wild.stage),
                tr(lang, ["Niveau", "Level", "Nivel"]),
                wild.level,
                tr(lang, ["Énergie", "Energy", "Energía"]),
                wild.hp,
                wild.max_hp()
            );
            match text::rival_team(battle, lang) {
                Some(team) => info = format!("{info} · {team}"),
                None => {
                    info = format!(
                        "{info} · {} {}/100",
                        tr(lang, ["Confiance", "Trust", "Confianza"]),
                        battle.trust
                    )
                }
            }
            news_lines.push((info, "Accent"));
        }
        // The side buttons, in a row under the little map (the bag on the side of the
        // hand): bag, big map, team, settings, story.
        let mut tools = hbox(gap);
        let bag = self
            .game
            .bag()
            .iter()
            .map(|e| u32::from(e.count))
            .sum::<u32>();
        let mut entries = vec![
            (format!("🎒 {bag}"), Act::Open(Sheet::Bag)),
            ("🗺️".to_owned(), Act::Open(Sheet::Map)),
            (
                format!("{}/{}", self.game.team.len(), koru_core::game::TEAM_SIZE),
                Act::Open(Sheet::Team),
            ),
            ("⚙".to_owned(), Act::Open(Sheet::Settings)),
            ("📖".to_owned(), Act::Open(Sheet::Story)),
        ];
        if right {
            entries.reverse();
        }
        for (words, act) in entries {
            let mut t = self.button(&words, act, false);
            t.set_text_alignment(HorizontalAlignment::CENTER);
            t.set_custom_minimum_size(Vector2::new(0.0, 60.0 * scale));
            tools.add_child(&t);
        }
        let tools_y = pad * 2.0 + map_size;
        place(&mut tools, pad, tools_y, w - pad * 2.0, 60.0 * scale);
        root.add_child(&tools);
        // The joystick, the view and « Avancer tout seul », at the bottom on the side
        // of the hand (not while scanning: the big button is there).
        let stick_size = 190.0 * scale;
        let bottom = h - pad;
        let mut low = bottom;
        if !scan {
            if let Some(ui) = self.ui.as_mut() {
                let mut stick = ui.stick.clone();
                place(
                    &mut stick,
                    side(pad, stick_size),
                    bottom - stick_size,
                    stick_size,
                    stick_size,
                );
                ui.stick.set_visible(!in_battle);
            }
            self.place_knob(0.0, 0.0);
            if !in_battle {
                // The view: turn, closer, further, on one row; « Avancer tout seul » under it.
                let mut view = vbox(gap);
                let mut row = hbox(gap);
                let views = [
                    ("⟲", Act::Turn(-30.0)),
                    ("⟳", Act::Turn(30.0)),
                    ("＋", Act::Zoom(0.8)),
                    ("－", Act::Zoom(1.25)),
                ];
                for (glyph, act) in views {
                    let mut v = self.button(glyph, act, false);
                    v.set_text_alignment(HorizontalAlignment::CENTER);
                    v.set_custom_minimum_size(Vector2::new(64.0 * scale, 64.0 * scale));
                    row.add_child(&v);
                }
                view.add_child(&row);
                let cruise = format!(
                    "{}{}",
                    if self.cruise { "⏸ " } else { "⏩ " },
                    text::ui("auto_walk", lang)
                );
                let mut c = self.button(&cruise, Act::Cruise, false);
                c.set_custom_minimum_size(Vector2::new(0.0, 64.0 * scale));
                view.add_child(&c);
                let view_w =
                    (w - stick_size - pad * 3.0).min(4.0 * 64.0 * scale + 3.0 * gap as f32 + 40.0);
                let view_h = 128.0 * scale + gap as f32;
                place(
                    &mut view,
                    side(pad * 2.0 + stick_size, view_w),
                    bottom - view_h,
                    view_w,
                    view_h,
                );
                root.add_child(&view);
            }
            if !in_battle {
                low = bottom - stick_size - pad;
            }
        } else if let Some(ui) = self.ui.as_mut() {
            ui.stick.set_visible(false);
            low = bottom - 130.0 * scale - pad;
        }
        // The game's buttons, from the bottom up, on the side of the hand: as many as fit,
        // then « Autres actions (1/3) ».
        let actions = self.game.actions();
        let button_h = 72.0 * scale;
        let tools_end = tools_y + 60.0 * scale + gap as f32 * 2.0;
        // Each line of news takes up to two lines of small text.
        let news_h = if news_lines.is_empty() {
            0.0
        } else {
            news_lines.len() as f32 * 38.0 * scale + 32.0 * scale + gap as f32
        };
        let room = ((low - tools_end - news_h) / (button_h + gap as f32))
            .floor()
            .max(2.0) as usize;
        let per_page = if actions.len() > room { room - 1 } else { room };
        let pages = actions.len().div_ceil(per_page.max(1)).max(1);
        if self.page >= pages {
            self.page = 0;
        }
        let mut list = vbox(gap);
        list.set_alignment(godot::classes::box_container::AlignmentMode::END);
        if !news_lines.is_empty() {
            let mut news = PanelContainer::new_alloc();
            let mut n = vbox((2.0 * scale) as i32);
            for (line, look) in &news_lines {
                n.add_child(&label(line, look));
            }
            news.add_child(&n);
            news.set_mouse_filter(MouseFilter::IGNORE);
            list.add_child(&news);
        }
        for (i, c) in actions
            .iter()
            .enumerate()
            .skip(self.page * per_page)
            .take(per_page)
        {
            let words = text::action(c, &self.game, lang);
            let b = self.button(&words, Act::Play(c.clone()), i == 0);
            list.add_child(&b);
        }
        if pages > 1 {
            let more = format!(
                "{} ({}/{pages})",
                text::ui("more_actions", lang),
                self.page + 1
            );
            let b = self.button(&more, Act::Page, false);
            list.add_child(&b);
        }
        let list_w = (w * 0.62).min(560.0 * scale);
        let list_h = low - tools_end;
        place(&mut list, side(pad, list_w), low - list_h, list_w, list_h);
        let mut holder = list.upcast::<BoxContainer>();
        holder.set_mouse_filter(MouseFilter::IGNORE);
        root.add_child(&holder);
    }

    fn sheet_title(&self, sheet: Sheet) -> String {
        let lang = self.lang;
        match sheet {
            Sheet::Team => text::ui("creatures", lang).to_owned(),
            Sheet::Bag => format!(
                "{} · {} {} · {} {}",
                text::ui("bag", lang),
                text::ui("coins", lang),
                self.game.coins,
                text::ui("badges", lang),
                self.game.badges.len()
            ),
            Sheet::Map => text::ui("big_map", lang).to_owned(),
            Sheet::Settings => text::ui("settings", lang).to_owned(),
            Sheet::Story => format!(
                "{} · {}",
                tales::title(lang),
                tales::chapter_label(&self.game.story, lang)
            ),
            Sheet::Bestiary => text::ui("bestiary", lang).to_owned(),
        }
    }

    fn sheet_content(&mut self, sheet: Sheet, list: &mut Gd<VBoxContainer>) {
        let lang = self.lang;
        let scale = self.scale();
        match sheet {
            Sheet::Team => {
                list.add_child(&label(text::ui("team", lang), "Accent"));
                for i in 0..self.game.team.len() {
                    let c = self.game.team[i].clone();
                    self.creature_card(list, &c, self.game.team_actions(i));
                }
                list.add_child(&label(text::ui("refuge", lang), "Accent"));
                if self.game.refuge.is_empty() {
                    list.add_child(&label(text::ui("refuge_empty", lang), "Small"));
                }
                for i in 0..self.game.refuge.len() {
                    let c = self.game.refuge[i].clone();
                    self.creature_card(list, &c, self.game.refuge_actions(i));
                }
                let b = self.button(
                    text::ui("bestiary", lang),
                    Act::Open(Sheet::Bestiary),
                    false,
                );
                list.add_child(&b);
            }
            Sheet::Bag => {
                let bag = self.game.bag();
                if bag.is_empty() {
                    list.add_child(&label(text::ui("bag_empty", lang), ""));
                }
                for e in bag {
                    let mut card = vbox((4.0 * scale) as i32);
                    card.add_child(&label(
                        &format!(
                            "{} ×{} · {}",
                            text::item(e.item, lang),
                            e.count,
                            text::pocket(e.pocket, lang)
                        ),
                        "Accent",
                    ));
                    card.add_child(&label(text::item_help(e.item, lang), "Small"));
                    for c in e.actions {
                        let words = text::action(&c, &self.game, lang);
                        let b = self.button(&words, Act::Play(c), false);
                        card.add_child(&b);
                    }
                    list.add_child(&card);
                }
                list.add_child(&label(text::ui("adventure", lang), "Accent"));
                for line in text::adventure(&self.game, lang)
                    .into_iter()
                    .chain(text::badges(&self.game, lang))
                    .chain(text::favors(&self.game, lang))
                {
                    list.add_child(&label(&line, "Small"));
                }
            }
            Sheet::Map => {
                let size = (560.0 * scale).min(900.0) as u32;
                let m = map::map_around(&self.game, map::BIG_RADIUS);
                if let Some(t) = map_texture(&self.game, lang, self.heading, map::BIG_RADIUS, size)
                {
                    let mut picture = TextureRect::new_alloc();
                    picture.set_texture(&t);
                    picture.set_expand_mode(texture_rect::ExpandMode::IGNORE_SIZE);
                    picture.set_stretch_mode(texture_rect::StretchMode::KEEP_ASPECT_CENTERED);
                    picture.set_custom_minimum_size(Vector2::new(0.0, size as f32 * 0.8));
                    picture.set_mouse_filter(MouseFilter::IGNORE);
                    list.add_child(&picture);
                }
                list.add_child(&label(text::ui("big_map_help", lang), "Small"));
                for p in map::places(&m, lang) {
                    let b = self.button(&p.label, Act::HeadFor(p.east, p.north), false);
                    list.add_child(&b);
                }
                // What happens in the world, then the notebook of the ten lands: one tap
                // walks to each.
                list.add_child(&label(text::ui("news", lang), "Title"));
                let news = text::news(&self.game, lang);
                if news.is_empty() {
                    list.add_child(&label(text::ui("no_news", lang), "Small"));
                }
                for c in news {
                    let mut card = vbox((4.0 * scale) as i32);
                    card.add_child(&label(&c.title, "Accent"));
                    card.add_child(&label(&c.story, "Small"));
                    if let Some((command, words)) = c.go {
                        let b = self.button(&words, Act::Play(command), false);
                        card.add_child(&b);
                    }
                    list.add_child(&card);
                }
                list.add_child(&label(text::ui("lands", lang), "Title"));
                for c in text::land_cards(&self.game, lang) {
                    let mut card = vbox((4.0 * scale) as i32);
                    card.add_child(&label(&format!("{} · {}", c.name, c.state), "Accent"));
                    card.add_child(&label(c.story, "Small"));
                    if let Some((command, words)) = c.go {
                        let b = self.button(&words, Act::Play(command), false);
                        card.add_child(&b);
                    }
                    list.add_child(&card);
                }
            }
            Sheet::Settings => {
                let mut group = None;
                for key in SettingKey::ALL {
                    if group != Some(key.group()) {
                        group = Some(key.group());
                        list.add_child(&label(text::setting_group(key.group(), lang), "Title"));
                    }
                    list.add_child(&label(text::setting(key, lang), "Accent"));
                    list.add_child(&label(text::setting_help(key, lang), "Small"));
                    let mut row = vbox((6.0 * scale) as i32);
                    for choice in self.game.settings.choices(key) {
                        let words = text::setting_value(key, &choice.settings, lang);
                        let command = Command::Settings {
                            settings: choice.settings,
                        };
                        let mut b = self.button(&words, Act::Play(command), false);
                        if choice.selected {
                            b.set_theme_type_variation("ChosenButton");
                            if let Some(ui) = self.ui.as_mut()
                                && let Some(last) = ui.buttons.last_mut()
                            {
                                last.1 = "ChosenButton";
                            }
                        }
                        row.add_child(&b);
                    }
                    list.add_child(&row);
                }
            }
            Sheet::Story => {
                list.add_child(&label(tales::goal(&self.game.story, lang), "Accent"));
                // The endings, and what opens each.
                for line in tales::paths(&self.game, lang) {
                    list.add_child(&label(&line, "Accent"));
                }
                for line in tales::recap(&self.game, lang) {
                    list.add_child(&label(&line, ""));
                }
            }
            Sheet::Bestiary => {
                let entries = self.game.bestiary();
                let (shelf, shown) = self
                    .ui
                    .as_ref()
                    .map_or((Shelf::All, BEAST_PAGE), |u| (u.shelf, u.shown));
                let mut shelves = hbox((6.0 * scale) as i32);
                for s in Shelf::ALL {
                    let count = entries.iter().filter(|e| s.keeps(e)).count();
                    let words = format!("{} ({count})", text::ui(s.key(), lang));
                    let mut b = self.button(&words, Act::Shelf(s), false);
                    b.set_text_alignment(HorizontalAlignment::CENTER);
                    if s == shelf {
                        b.set_theme_type_variation("ChosenButton");
                    }
                    shelves.add_child(&b);
                }
                list.add_child(&shelves);
                let kept: Vec<_> = entries.into_iter().filter(|e| shelf.keeps(e)).collect();
                for e in kept.iter().take(shown) {
                    let name = if e.seen {
                        text::species(e.species, e.best_stage).to_owned()
                    } else {
                        text::unknown_numbered(e.species, lang)
                    };
                    let mut card = vbox((4.0 * scale) as i32);
                    card.add_child(&label(&name, "Accent"));
                    card.add_child(&label(&text::habitat(e.species, lang), "Small"));
                    if !e.befriended {
                        let b = self.button(
                            text::ui("seek", lang),
                            Act::Play(Command::Seek { species: e.species }),
                            false,
                        );
                        card.add_child(&b);
                    }
                    list.add_child(&card);
                }
                if kept.len() > shown {
                    let words = format!(
                        "{} ({})",
                        tr(lang, ["Voir la suite", "Show more", "Ver más"]),
                        kept.len() - shown
                    );
                    let b = self.button(&words, Act::More, false);
                    list.add_child(&b);
                }
            }
        }
    }

    fn creature_card(
        &mut self,
        list: &mut Gd<VBoxContainer>,
        c: &koru_core::Creature,
        actions: Vec<Command>,
    ) {
        let lang = self.lang;
        let scale = self.scale();
        let mut card = vbox((4.0 * scale) as i32);
        let mut title = format!(
            "{} {} · {} {}",
            text::species(c.species, c.stage),
            c.sex().symbol(),
            tr(lang, ["Niveau", "Level", "Nivel"]),
            c.level
        );
        if c.stowed {
            title = format!("{title} · {}", text::ui("stowed", lang));
        }
        card.add_child(&label(&title, "Accent"));
        card.add_child(&label(&text::creature_spoken(c, lang), "Small"));
        for a in actions {
            let words = text::action(&a, &self.game, lang);
            let b = self.button(&words, Act::Play(a), false);
            card.add_child(&b);
        }
        list.add_child(&card);
    }

    /// Connects the joystick and the little map to the game, once.
    pub fn connect_controls(&mut self) {
        let me = self.to_gd();
        if let Some(ui) = self.ui.as_mut() {
            ui.stick
                .signals()
                .gui_input()
                .connect_other(&me, |this: &mut Koru, e: Gd<InputEvent>| {
                    this.stick_input(e)
                });
            ui.map
                .signals()
                .gui_input()
                .connect_other(&me, |this: &mut Koru, e: Gd<InputEvent>| this.map_input(e));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_speaks_three_languages() {
        for lang in [Lang::Fr, Lang::En, Lang::Es] {
            assert!(!tr(lang, ["a", "b", "c"]).is_empty());
        }
    }

    #[test]
    fn every_label_the_screen_asks_for_exists() {
        for lang in [Lang::Fr, Lang::En, Lang::Es] {
            for key in [
                "close",
                "raining",
                "auto_walk",
                "more_actions",
                "creatures",
                "team",
                "refuge",
                "refuge_empty",
                "bestiary",
                "bag",
                "coins",
                "badges",
                "bag_empty",
                "adventure",
                "big_map",
                "big_map_help",
                "settings",
                "seek",
                "stowed",
                "scan_choose",
                "scan_next",
                "break_time",
                "break_ok",
                "shelf_all",
                "shelf_friends",
                "shelf_seen",
                "shelf_unknown",
            ] {
                assert!(!text::ui(key, lang).is_empty(), "{key} in {lang:?}");
            }
        }
    }
}
