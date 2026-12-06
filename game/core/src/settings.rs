//! Accessibility settings. They live in the save, and some of them change the rules
//! themselves (the gentle mode), not only the look of the game.

use serde::{Deserialize, Serialize};

/// The hand that plays: the engine puts every control on that side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hand {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSpeed {
    Slow,
    Normal,
    Fast,
    Instant,
}

/// How much scenery the 3D world shows: rich for strong phones, light for modest ones or
/// for players whom a busy screen tires.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Detail {
    Light,
    Medium,
    Rich,
}

impl Detail {
    /// How far the world is drawn, in metres (the fog closes in at that distance).
    pub fn reach(self) -> f32 {
        match self {
            Detail::Light => 60.0,
            Detail::Medium => 85.0,
            Detail::Rich => 110.0,
        }
    }

    /// The radius of the thick grass around the player, in metres (0: none).
    pub fn grass(self) -> f32 {
        match self {
            Detail::Light => 0.0,
            Detail::Medium => 10.0,
            Detail::Rich => 15.0,
        }
    }

    /// How far animals are shown, in metres.
    pub fn life(self) -> f32 {
        match self {
            Detail::Light => 30.0,
            Detail::Medium => 50.0,
            Detail::Rich => 70.0,
        }
    }
}

/// How the game plays: gently, normally, or hard (stronger opponents, better rewards).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Gentle,
    Normal,
    Hard,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Gentle, Mode::Normal, Mode::Hard];
}

/// A bright band along one edge of the screen: after a stroke, one side is often
/// overlooked (spatial neglect), and a mark on that edge helps to look there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeMark {
    #[default]
    Off,
    Left,
    Right,
}

/// How the joystick reads the hand: as it is, or steadier for a hand that trembles or
/// stiffens (small moves ignored, turns smoothed), or on eight directions only (to walk
/// straight without holding the stick exactly).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stick {
    #[default]
    Free,
    Steady,
    Eight,
}

impl Stick {
    /// How far the joystick must be pushed before the character walks (0 to 1).
    pub fn dead_zone(self) -> f32 {
        match self {
            Stick::Free => 0.15,
            Stick::Steady | Stick::Eight => 0.35,
        }
    }

    /// The joystick as the game reads it: `(x, y)` from −1 to 1 (right, up), `(0, 0)`
    /// inside the dead zone; on eight directions, the nearest one, keeping how far it is
    /// pushed.
    pub fn shape(self, x: f32, y: f32) -> (f32, f32) {
        let push = x.hypot(y);
        if push < self.dead_zone() {
            return (0.0, 0.0);
        }
        match self {
            Stick::Eight => {
                let step = std::f32::consts::FRAC_PI_4;
                let a = (y.atan2(x) / step).round() * step;
                let push = push.min(1.0);
                (a.cos() * push, a.sin() * push)
            }
            _ => (x, y),
        }
    }

    /// How quickly the character turns toward where the joystick points (per second):
    /// slower when steady, so a trembling hand does not make it zigzag.
    pub fn turn_rate(self) -> f32 {
        match self {
            Stick::Free => 8.0,
            Stick::Steady | Stick::Eight => 3.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hand: Hand,
    pub text_speed: TextSpeed,
    /// Size of the touch targets, in % (100 to 200).
    pub target_scale: u16,
    pub haptics: bool,
    pub reduce_motion: bool,
    pub high_contrast: bool,
    /// Gentle mode: wild creatures hit softly. Nothing is ever lost anyway.
    pub gentle: bool,
    /// Hard mode: opponents a few levels higher who hit harder, and more coins.
    pub hard: bool,
    /// Scanning (switch access): the buttons light up one after the other, and one big
    /// button chooses the lit one. Nothing needs aiming.
    pub scan: bool,
    /// How long each button stays lit while scanning, in milliseconds, or
    /// [`SCAN_STEP`]: step by step, the light only moves on with "Next" (two switches,
    /// no timing at all).
    pub scan_ms: u16,
    /// How much scenery the 3D world shows.
    pub detail: Detail,
    /// The player's character: one of the [`CHARACTERS`] young explorers.
    pub character: u8,
    /// What happens is read aloud by the device's voice (see [`crate::text::spoken`]).
    pub read_aloud: bool,
    /// A gentle reminder to take a break after this many minutes of play (0: never). The
    /// engines count the time; the words come from [`crate::text::ui`] ("break_time").
    pub break_min: u8,
    /// "Ignore repeated taps": a second tap on a button of the game sooner than this
    /// (milliseconds, 0: never) is not played, for tremors or stiffness that tap twice.
    pub repeat_ms: u16,
    /// "Hold duration": a button of the game only plays when held this long (milliseconds,
    /// 0: a simple tap), so that a brush of the hand or a spasm does not play.
    pub hold_ms: u16,
    /// A bright band along the left or right edge of the screen (or none).
    pub edge_mark: EdgeMark,
    /// How the joystick reads the hand (see [`Stick`]).
    pub stick: Stick,
}

/// How many characters there are to choose from.
pub const CHARACTERS: u8 = 250;

/// How long each button stays lit while scanning (milliseconds): slow, usual, fast.
pub const SCAN_SPEEDS: [u16; 3] = [2500, 1500, 1000];

/// Scanning step by step: the light stays on a button until "Next" moves it on, and
/// "Choose" takes it. Nothing to do in time.
pub const SCAN_STEP: u16 = 0;

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            hand: Hand::Right,
            text_speed: TextSpeed::Normal,
            target_scale: 125,
            haptics: true,
            reduce_motion: false,
            high_contrast: false,
            gentle: false,
            hard: false,
            scan: false,
            scan_ms: 1500,
            detail: Detail::Rich,
            character: 0,
            read_aloud: false,
            break_min: 0,
            repeat_ms: 0,
            hold_ms: 0,
            edge_mark: EdgeMark::Off,
            stick: Stick::Free,
        }
    }
}

/// A setting of the settings screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingKey {
    Hand,
    TextSpeed,
    TargetScale,
    Haptics,
    ReduceMotion,
    HighContrast,
    Gentle,
    Scan,
    ScanSpeed,
    Detail,
    Character,
    ReadAloud,
    Breaks,
    Repeat,
    Hold,
    EdgeMark,
    Stick,
}

impl SettingKey {
    pub const ALL: [SettingKey; 17] = [
        SettingKey::Hand,
        SettingKey::Scan,
        SettingKey::ScanSpeed,
        SettingKey::TargetScale,
        SettingKey::Repeat,
        SettingKey::Hold,
        SettingKey::Stick,
        SettingKey::TextSpeed,
        SettingKey::ReadAloud,
        SettingKey::Breaks,
        SettingKey::Haptics,
        SettingKey::ReduceMotion,
        SettingKey::Detail,
        SettingKey::HighContrast,
        SettingKey::EdgeMark,
        SettingKey::Gentle,
        SettingKey::Character,
    ];
}

/// The sections of the settings screen, in their order: the settings are long to read
/// on a phone, a title per section helps find one (and lets a screen reader jump to it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettingGroup {
    /// How the game is played: the hand, scanning, the size of the buttons, the taps.
    Controls,
    /// Reading and comfort: the text, the voice, the breaks, the vibrations.
    Comfort,
    /// What the screen shows: the motion, the scenery, the contrast, the edge marker.
    Display,
    /// The game itself: its mode and the player's character.
    Game,
}

impl SettingGroup {
    pub const ALL: [SettingGroup; 4] = [
        SettingGroup::Controls,
        SettingGroup::Comfort,
        SettingGroup::Display,
        SettingGroup::Game,
    ];
}

impl SettingKey {
    /// The section the setting is shown in (the settings of a section follow each other
    /// in `ALL`).
    pub fn group(self) -> SettingGroup {
        use SettingKey as K;
        match self {
            K::Hand | K::Scan | K::ScanSpeed | K::TargetScale | K::Repeat | K::Hold | K::Stick => {
                SettingGroup::Controls
            }
            K::TextSpeed | K::ReadAloud | K::Breaks | K::Haptics => SettingGroup::Comfort,
            K::ReduceMotion | K::Detail | K::HighContrast | K::EdgeMark => SettingGroup::Display,
            K::Gentle | K::Character => SettingGroup::Game,
        }
    }
}

/// One choice of a setting: the settings it leads to, and whether it is the current one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub settings: Settings,
    pub selected: bool,
}

impl Settings {
    /// Every value a setting can take, as the whole settings it leads to: the engine
    /// shows one button per choice and sends the one tapped.
    pub fn choices(&self, key: SettingKey) -> Vec<Choice> {
        let with = |f: &dyn Fn(&mut Settings)| {
            let mut s = self.clone();
            f(&mut s);
            Choice {
                selected: s == *self,
                settings: s,
            }
        };
        match key {
            SettingKey::Hand => [Hand::Left, Hand::Right]
                .iter()
                .map(|h| with(&|s| s.hand = *h))
                .collect(),
            SettingKey::TextSpeed => [
                TextSpeed::Slow,
                TextSpeed::Normal,
                TextSpeed::Fast,
                TextSpeed::Instant,
            ]
            .iter()
            .map(|t| with(&|s| s.text_speed = *t))
            .collect(),
            SettingKey::TargetScale => [100u16, 125, 150, 175, 200]
                .iter()
                .map(|v| with(&|s| s.target_scale = *v))
                .collect(),
            SettingKey::Haptics => [true, false]
                .iter()
                .map(|v| with(&|s| s.haptics = *v))
                .collect(),
            SettingKey::ReduceMotion => [false, true]
                .iter()
                .map(|v| with(&|s| s.reduce_motion = *v))
                .collect(),
            SettingKey::HighContrast => [false, true]
                .iter()
                .map(|v| with(&|s| s.high_contrast = *v))
                .collect(),
            SettingKey::Gentle => Mode::ALL
                .iter()
                .map(|m| with(&|s| s.set_mode(*m)))
                .collect(),
            SettingKey::Scan => [false, true]
                .iter()
                .map(|v| with(&|s| s.scan = *v))
                .collect(),
            SettingKey::ScanSpeed => [SCAN_STEP]
                .iter()
                .chain(&SCAN_SPEEDS)
                .map(|v| with(&|s| s.scan_ms = *v))
                .collect(),
            SettingKey::Detail => [Detail::Light, Detail::Medium, Detail::Rich]
                .iter()
                .map(|v| with(&|s| s.detail = *v))
                .collect(),
            SettingKey::ReadAloud => [false, true]
                .iter()
                .map(|v| with(&|s| s.read_aloud = *v))
                .collect(),
            SettingKey::Breaks => [0u8, 20, 40]
                .iter()
                .map(|v| with(&|s| s.break_min = *v))
                .collect(),
            SettingKey::Repeat => [0u16, 500, 1000]
                .iter()
                .map(|v| with(&|s| s.repeat_ms = *v))
                .collect(),
            SettingKey::Hold => [0u16, 300, 600]
                .iter()
                .map(|v| with(&|s| s.hold_ms = *v))
                .collect(),
            SettingKey::EdgeMark => [EdgeMark::Off, EdgeMark::Left, EdgeMark::Right]
                .iter()
                .map(|v| with(&|s| s.edge_mark = *v))
                .collect(),
            SettingKey::Stick => [Stick::Free, Stick::Steady, Stick::Eight]
                .iter()
                .map(|v| with(&|s| s.stick = *v))
                .collect(),
            SettingKey::Character => (0..CHARACTERS)
                .map(|v| with(&|s| s.character = v))
                .collect(),
        }
    }

    /// The mode of play.
    pub fn mode(&self) -> Mode {
        if self.hard {
            Mode::Hard
        } else if self.gentle {
            Mode::Gentle
        } else {
            Mode::Normal
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.gentle = mode == Mode::Gentle;
        self.hard = mode == Mode::Hard;
    }

    /// Scanning step by step: the light only moves on with "Next".
    pub fn scan_step(&self) -> bool {
        self.scan_ms == SCAN_STEP
    }

    /// The same settings, with values kept in their range.
    pub fn sanitized(mut self) -> Settings {
        // One mode at a time.
        self.set_mode(self.mode());
        self.target_scale = self.target_scale.clamp(100, 200);
        if self.scan_ms != SCAN_STEP {
            self.scan_ms = self.scan_ms.clamp(600, 5000);
        }
        self.character = self.character.min(CHARACTERS - 1);
        self.break_min = self.break_min.min(120);
        self.repeat_ms = self.repeat_ms.min(2000);
        self.hold_ms = self.hold_ms.min(2000);
        self
    }

    /// Whether a tap on a button of the game plays, `since_ms` after the last one that
    /// played: always, unless "ignore repeated taps" is on and it came too soon.
    pub fn counts_tap(&self, since_ms: f64) -> bool {
        self.repeat_ms == 0 || !(0.0..f64::from(self.repeat_ms)).contains(&since_ms)
    }

    /// Whether a touch on a button of the game plays, held `held_ms` from finger down to
    /// finger up: always, unless "hold duration" is on and it was let go too soon. Keys
    /// and switches are not touches: they always play.
    pub fn counts_hold(&self, held_ms: f64) -> bool {
        self.hold_ms == 0 || held_ms >= f64::from(self.hold_ms)
    }

    /// How fast the voice reads, when reading aloud: 1 is the voice's usual pace. It
    /// follows the speed of the texts, a little slower for "slow".
    pub fn speech_rate(&self) -> f32 {
        match self.text_speed {
            TextSpeed::Slow => 0.8,
            TextSpeed::Normal => 1.0,
            TextSpeed::Fast | TextSpeed::Instant => 1.15,
        }
    }

    /// Milliseconds per character for dialogue, 0 for instant text.
    pub fn text_delay_ms(&self) -> u32 {
        match self.text_speed {
            TextSpeed::Slow => 60,
            TextSpeed::Normal => 30,
            TextSpeed::Fast => 12,
            TextSpeed::Instant => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_offers_its_choices_with_one_selected() {
        let s = Settings::default();
        for key in SettingKey::ALL {
            let choices = s.choices(key);
            assert!(choices.len() >= 2, "{key:?}");
            assert_eq!(choices.iter().filter(|c| c.selected).count(), 1, "{key:?}");
            assert!(
                choices
                    .iter()
                    .all(|c| c.settings.clone().sanitized() == c.settings)
            );
        }
    }

    #[test]
    fn the_joystick_can_be_steady_or_on_eight_directions() {
        // Free by default, as before; old saves without it too.
        assert_eq!(Settings::default().stick, Stick::Free);
        let old: Settings = serde_json::from_str(r#"{"hand":"Left"}"#).unwrap();
        assert_eq!(old.stick, Stick::Free);
        assert_eq!(SettingKey::Stick.group(), SettingGroup::Controls);
        let choices = Settings::default().choices(SettingKey::Stick);
        let sticks: Vec<Stick> = choices.iter().map(|c| c.settings.stick).collect();
        assert_eq!(sticks, [Stick::Free, Stick::Steady, Stick::Eight]);
        let json = serde_json::to_string(&choices[2].settings).unwrap();
        assert!(json.contains(r#""stick":"eight""#), "{json}");
        let fr = crate::text::Lang::Fr;
        assert_eq!(
            crate::text::setting_value(SettingKey::Stick, &choices[1].settings, fr),
            "Stable"
        );
        // Free: a small push walks. Steady: a trembling hand does not move.
        assert_eq!(Stick::Free.shape(0.2, 0.1), (0.2, 0.1));
        assert_eq!(Stick::Steady.shape(0.2, 0.1), (0.0, 0.0));
        assert_eq!(Stick::Steady.shape(0.5, 0.3), (0.5, 0.3));
        assert!(Stick::Steady.turn_rate() < Stick::Free.turn_rate());
        // Eight directions: the nearest one, as far as it is pushed (at most 1).
        let (x, y) = Stick::Eight.shape(0.9, 0.3);
        assert!(
            y.abs() < 1e-6 && (x - 0.9f32.hypot(0.3)).abs() < 1e-5,
            "{x} {y}"
        );
        let (x, y) = Stick::Eight.shape(0.6, 0.5);
        assert!((x - y).abs() < 1e-5 && x > 0.5, "a diagonal: {x} {y}");
        let (x, y) = Stick::Eight.shape(-2.0, 0.1);
        assert!((x + 1.0).abs() < 1e-5 && y.abs() < 1e-5, "{x} {y}");
        assert_eq!(Stick::Eight.shape(0.1, 0.1), (0.0, 0.0));
    }

    #[test]
    fn the_settings_come_section_by_section() {
        // Each section once, in order, its settings side by side.
        let mut seen: Vec<SettingGroup> = Vec::new();
        for key in SettingKey::ALL {
            if seen.last() != Some(&key.group()) {
                assert!(!seen.contains(&key.group()), "{key:?}");
                seen.push(key.group());
            }
        }
        assert_eq!(seen, SettingGroup::ALL);
        assert_eq!(SettingKey::Hand.group(), SettingGroup::Controls);
        assert_eq!(SettingKey::EdgeMark.group(), SettingGroup::Display);
    }

    #[test]
    fn a_band_marks_the_edge_that_is_overlooked() {
        // Off at first, and in older saves; next to the high contrast in the settings.
        assert_eq!(Settings::default().edge_mark, EdgeMark::Off);
        let old: Settings = serde_json::from_str(r#"{"break_min":20}"#).unwrap();
        assert_eq!(old.edge_mark, EdgeMark::Off);
        let at = SettingKey::ALL
            .iter()
            .position(|k| *k == SettingKey::EdgeMark);
        assert_eq!(at, Some(14));
        assert_eq!(SettingKey::ALL[13], SettingKey::HighContrast);
        let choices = Settings::default().choices(SettingKey::EdgeMark);
        let marks: Vec<EdgeMark> = choices.iter().map(|c| c.settings.edge_mark).collect();
        assert_eq!(marks, [EdgeMark::Off, EdgeMark::Left, EdgeMark::Right]);
        let json = serde_json::to_string(&choices[1].settings).unwrap();
        assert!(json.contains(r#""edge_mark":"left""#), "{json}");
        let fr = crate::text::Lang::Fr;
        assert_eq!(
            crate::text::setting_value(SettingKey::EdgeMark, &choices[1].settings, fr),
            "À gauche"
        );
        assert_eq!(
            crate::text::setting(SettingKey::EdgeMark, fr),
            "Repère sur le bord"
        );
    }

    #[test]
    fn a_hold_duration_keeps_a_brush_of_the_hand_from_playing() {
        use crate::text::{Lang, setting, setting_help, setting_value};
        // Off: a simple tap plays, however short; older saves too.
        let mut s = Settings::default();
        assert!(s.counts_hold(0.0) && s.counts_hold(40.0));
        let old: Settings = serde_json::from_str(r#"{"repeat_ms":500}"#).unwrap();
        assert_eq!(old.hold_ms, 0);
        // On: only a touch held long enough plays.
        s.hold_ms = 300;
        assert!(!s.counts_hold(0.0) && !s.counts_hold(299.0));
        assert!(s.counts_hold(300.0) && s.counts_hold(5_000.0));
        s.hold_ms = 60_000;
        assert_eq!(s.sanitized().hold_ms, 2000);
        // With the controls, right after the repeated taps.
        assert_eq!(SettingKey::Hold.group(), SettingGroup::Controls);
        let at = SettingKey::ALL.iter().position(|k| *k == SettingKey::Hold);
        assert_eq!(at, Some(5));
        assert_eq!(SettingKey::ALL[4], SettingKey::Repeat);
        let choices = Settings::default().choices(SettingKey::Hold);
        let holds: Vec<u16> = choices.iter().map(|c| c.settings.hold_ms).collect();
        assert_eq!(holds, [0, 300, 600]);
        let labels = |lang| {
            choices
                .iter()
                .map(|c| setting_value(SettingKey::Hold, &c.settings, lang))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            labels(Lang::Fr),
            ["Appui simple", "Tenir 0,3\u{a0}s", "Tenir 0,6\u{a0}s"]
        );
        assert_eq!(labels(Lang::En)[2], "Hold 0.6\u{a0}s");
        assert_eq!(labels(Lang::Es)[1], "Mantener 0,3\u{a0}s");
        assert_eq!(setting(SettingKey::Hold, Lang::Fr), "Durée d'appui");
        assert!(setting_help(SettingKey::Hold, Lang::Fr).contains("effleurement"));
        let json = serde_json::to_string(&choices[1].settings).unwrap();
        assert!(json.contains(r#""hold_ms":300"#), "{json}");
    }

    #[test]
    fn repeated_taps_are_ignored_only_when_asked() {
        let mut s = Settings::default();
        // Off: every tap plays, even two at once.
        assert!(s.counts_tap(0.0) && s.counts_tap(30.0));
        s.repeat_ms = 500;
        assert!(!s.counts_tap(0.0) && !s.counts_tap(499.0));
        assert!(s.counts_tap(500.0) && s.counts_tap(10_000.0));
        // A clock that went back (a new page): the tap plays.
        assert!(s.counts_tap(-5.0));
        // Older saves have none; out of range, it stays short.
        let old: Settings = serde_json::from_str(r#"{"break_min":20}"#).unwrap();
        assert_eq!(old.repeat_ms, 0);
        s.repeat_ms = 60_000;
        assert_eq!(s.sanitized().repeat_ms, 2000);
        let fr = |ms| {
            let s = Settings {
                repeat_ms: ms,
                ..Settings::default()
            };
            crate::text::setting_value(SettingKey::Repeat, &s, crate::text::Lang::Fr)
        };
        assert_eq!(fr(0), "Non");
        assert_eq!(fr(500), "Pendant 0,5\u{a0}s");
        assert_eq!(fr(1000), "Pendant 1\u{a0}s");
    }
}
