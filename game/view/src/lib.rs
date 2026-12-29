//! # KORU — the presentation
//!
//! Everything the player sees, written in Rust and handed to the engine (WebGL in the browser) as plain
//! data: low-poly 3D models of the creatures ([`model`]) and places ([`world`]), their
//! animations ([`anim`]), the staging of each moment and the effects of each event
//! ([`stage`]), and the 2D interface images ([`texture`]). [`render`] draws previews
//! without a GPU, to check it all without a browser.

pub mod anim;
pub mod chunk;
pub mod director;
pub mod great;
pub mod life;
pub mod likeness;
pub mod map;
pub mod mesh;
pub mod model;
pub mod mount;
pub mod nature;
pub mod open;
pub mod people;
pub mod realms;
pub mod render;
pub mod stage;
pub mod texture;
pub mod textures;
pub mod village;
pub mod world;

use koru_core::{PlaceId, SpeciesId};

/// A species by its key (`koruval`…).
pub fn species(key: &str) -> Option<SpeciesId> {
    SpeciesId::ALL.into_iter().find(|s| s.key() == key)
}

/// A fingerprint of what draws the creatures (their register, their looks, their models):
/// the website adds it to the addresses of their portraits, so that a browser never keeps
/// an old one.
pub const CREATURES_VERSION: u32 = {
    let sources: [&[u8]; 11] = [
        include_bytes!("../../core/content/especes.csv"),
        include_bytes!("../../core/src/kin.rs"),
        include_bytes!("model.rs"),
        include_bytes!("kin_model.rs"),
        include_bytes!("charm.rs"),
        include_bytes!("bodies.rs"),
        include_bytes!("heads.rs"),
        include_bytes!("signs.rs"),
        include_bytes!("magic.rs"),
        include_bytes!("../../core/src/sign.rs"),
        include_bytes!("render.rs"),
    ];
    let mut h: u32 = 0x811c_9dc5;
    let mut s = 0;
    while s < sources.len() {
        let mut i = 0;
        while i < sources[s].len() {
            h = (h ^ sources[s][i] as u32).wrapping_mul(0x0100_0193);
            i += 1;
        }
        s += 1;
    }
    h
};

/// The colours of a species: body, belly, accent.
pub fn creature_colors(species: SpeciesId) -> (&'static str, &'static str, &'static str) {
    let c = koru_core::kin::look(species, 0).colors;
    (c[0], c[1], c[2])
}

/// A place by its name (`Meadow`…), as the game writes it.
pub fn place_id(name: &str) -> Option<PlaceId> {
    serde_json::from_value(serde_json::Value::String(name.to_owned())).ok()
}
