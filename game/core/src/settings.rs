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
        }
    }
}

impl Settings {
    /// The same settings, with values kept in their range.
    pub fn sanitized(mut self) -> Settings {
        self.target_scale = self.target_scale.clamp(100, 200);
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
