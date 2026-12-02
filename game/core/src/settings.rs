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
    /// How much scenery the 3D world shows.
    pub detail: Detail,
    /// The look of the player's character: skin, hair colour, hair style, outfit.
    pub skin: u8,
    pub hair: u8,
    pub hair_style: u8,
    pub outfit: u8,
}

/// How many choices each part of the character's look offers.
pub const SKINS: u8 = 5;
pub const HAIRS: u8 = 5;
pub const HAIR_STYLES: u8 = 3;
pub const OUTFITS: u8 = 4;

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
            detail: Detail::Rich,
            skin: 1,
            hair: 0,
            hair_style: 0,
            outfit: 0,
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
    Skin,
    Hair,
    HairStyle,
    Outfit,
}

impl SettingKey {
    pub const ALL: [SettingKey; 14] = [
        SettingKey::Hand,
        SettingKey::Scan,
        SettingKey::ScanSpeed,
        SettingKey::TargetScale,
        SettingKey::TextSpeed,
        SettingKey::Haptics,
        SettingKey::ReduceMotion,
        SettingKey::Detail,
        SettingKey::HighContrast,
        SettingKey::Gentle,
        SettingKey::Skin,
        SettingKey::Hair,
        SettingKey::HairStyle,
        SettingKey::Outfit,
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
            SettingKey::Detail => [Detail::Light, Detail::Medium, Detail::Rich]
                .iter()
                .map(|v| with(&|s| s.detail = *v))
                .collect(),
            SettingKey::Skin => (0..SKINS).map(|v| with(&|s| s.skin = v)).collect(),
            SettingKey::Hair => (0..HAIRS).map(|v| with(&|s| s.hair = v)).collect(),
            SettingKey::HairStyle => (0..HAIR_STYLES)
                .map(|v| with(&|s| s.hair_style = v))
                .collect(),
            SettingKey::Outfit => (0..OUTFITS).map(|v| with(&|s| s.outfit = v)).collect(),
        }
    }

    /// The same settings, with values kept in their range.
    pub fn sanitized(mut self) -> Settings {
        self.target_scale = self.target_scale.clamp(100, 200);
        self.scan_ms = self.scan_ms.clamp(600, 5000);
        self.skin = self.skin.min(SKINS - 1);
        self.hair = self.hair.min(HAIRS - 1);
        self.hair_style = self.hair_style.min(HAIR_STYLES - 1);
        self.outfit = self.outfit.min(OUTFITS - 1);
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
