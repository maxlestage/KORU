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
    /// Scanning (switch access): the buttons light up one after the other, and one big
    /// button chooses the lit one. Nothing needs aiming.
    pub scan: bool,
    /// How long each button stays lit while scanning, in milliseconds.
    pub scan_ms: u16,
}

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
            scan: false,
            scan_ms: 1500,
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
}

impl SettingKey {
    pub const ALL: [SettingKey; 9] = [
        SettingKey::Hand,
        SettingKey::Scan,
        SettingKey::ScanSpeed,
        SettingKey::TargetScale,
        SettingKey::TextSpeed,
        SettingKey::Haptics,
        SettingKey::ReduceMotion,
        SettingKey::HighContrast,
        SettingKey::Gentle,
    ];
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
            SettingKey::Gentle => [false, true]
                .iter()
                .map(|v| with(&|s| s.gentle = *v))
                .collect(),
            SettingKey::Scan => [false, true]
                .iter()
                .map(|v| with(&|s| s.scan = *v))
                .collect(),
            SettingKey::ScanSpeed => [2500u16, 1500, 1000]
                .iter()
                .map(|v| with(&|s| s.scan_ms = *v))
                .collect(),
        }
    }

    /// The same settings, with values kept in their range.
    pub fn sanitized(mut self) -> Settings {
        self.target_scale = self.target_scale.clamp(100, 200);
        self.scan_ms = self.scan_ms.clamp(600, 5000);
        self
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
}
