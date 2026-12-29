//! # KORU — the game logic
//!
//! Everything that decides what happens in KORU, in Rust: creatures, battles, bonds
//! (befriending instead of capturing), evolution, quests, inventory, progression, saving,
//! accessibility settings, rewards and events. The engine (WebGL, in the browser) only draws, plays
//! sounds and sends the player's taps; the iOS layer (Swift) and Android use the same
//! core through `koru-ffi`.
//!
//! ```
//! use koru_core::{Command, Game, text::{self, Lang}};
//!
//! let mut game = Game::new(42);
//! for action in game.actions() {
//!     println!("[{}]", text::action(&action, &game, Lang::Fr));
//! }
//! let events = game.apply(Command::Explore).unwrap_or_default();
//! for event in &events {
//!     println!("{}", text::describe(event, Lang::Fr));
//! }
//! let save = game.save();
//! assert_eq!(Game::load(&save).unwrap(), game);
//! ```
//!
//! Design rules, from the accessibility goals of the game:
//! - one command per tap, never more than a handful of buttons at once;
//! - no timers anywhere: battles are turn-based and wait for the player;
//! - nothing is ever lost: tired creatures rest, leaving a battle always works;
//! - befriending is deterministic: the same gesture always earns the same trust;
//! - evolution is never automatic: the player chooses the moment.

pub mod atlas;
pub mod content;
pub mod creature;
pub mod data;
pub mod game;
pub mod kin;
pub mod lands;
pub mod quest;
pub mod rng;
mod script;
pub mod settings;
pub mod sign;
pub mod story;
pub mod tales;
pub mod text;
pub mod tidings;
pub mod world;

pub use creature::Creature;
pub use data::{Element, ItemId, MoveId, PlaceId, Pocket, SpeciesId};
pub use game::{BagEntry, Command, Event, Game, GameError, LoadError, RestSpot, Sale, Shelf, Side};
pub use settings::{
    Detail, EdgeMark, Hand, Mode, SettingGroup, SettingKey, Settings, Stick, TextSpeed,
};
