//! # KORU — the presentation
//!
//! Everything the player sees, written in Rust and handed to the engine (Unity) as plain
//! data: low-poly 3D models of the creatures ([`model`]) and places ([`world`]), their
//! animations ([`anim`]), the staging of each moment and the effects of each event
//! ([`stage`]), and the 2D interface images ([`texture`]). [`render`] draws previews
//! without a GPU, to check it all without Unity.

pub mod anim;
pub mod director;
pub mod life;
pub mod mesh;
pub mod model;
pub mod nature;
pub mod open;
pub mod render;
pub mod stage;
pub mod texture;
pub mod world;

use koru_core::{PlaceId, SpeciesId};

/// A species by its key (`fernu`…).
pub fn species(key: &str) -> Option<SpeciesId> {
    SpeciesId::ALL.into_iter().find(|s| s.key() == key)
}

/// A place by its name (`Meadow`…), as the game writes it.
pub fn place_id(name: &str) -> Option<PlaceId> {
    serde_json::from_value(serde_json::Value::String(name.to_owned())).ok()
}
