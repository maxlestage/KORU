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
pub mod map;
pub mod mesh;
pub mod model;
pub mod mount;
pub mod nature;
pub mod open;
pub mod people;
pub mod render;
pub mod stage;
pub mod texture;
pub mod textures;
pub mod village;
pub mod world;

use koru_core::{PlaceId, SpeciesId};

/// A species by its key (`fernu`…).
pub fn species(key: &str) -> Option<SpeciesId> {
    SpeciesId::ALL.into_iter().find(|s| s.key() == key)
}

/// The 2D drawing of any of the 150 species at a stage: the hand-drawn ones, or the
/// shape of a built one; `class` is added to the `<svg>`.
pub fn creature_svg(species: SpeciesId, stage: u8, class: &str) -> String {
    match species {
        _ if let Some(look) = koru_core::kin::look(species, stage) => {
            koru_art::shape(&shape_of(species, look), usize::from(stage), class)
        }
        _ => {
            let c = koru_art::CREATURES
                .iter()
                .find(|c| c.key == species.key())
                .unwrap_or(&koru_art::CREATURES[0]);
            koru_art::creature(c, usize::from(stage), class)
        }
    }
}

/// The same drawing without its `<svg>`, in a 120 × 120 box.
pub fn creature_svg_body(species: SpeciesId, stage: u8) -> String {
    match species {
        _ if let Some(look) = koru_core::kin::look(species, stage) => {
            koru_art::shape_body(&shape_of(species, look), usize::from(stage))
        }
        _ => {
            let c = koru_art::CREATURES
                .iter()
                .find(|c| c.key == species.key())
                .unwrap_or(&koru_art::CREATURES[0]);
            koru_art::creature_body(c, usize::from(stage))
        }
    }
}

/// The colours of a species: body, belly, accent.
pub fn creature_colors(species: SpeciesId) -> (&'static str, &'static str, &'static str) {
    match species {
        SpeciesId::Kin(i) => {
            let c = koru_core::kin::kin(i).look.colors;
            (c[0], c[1], c[2])
        }
        _ => koru_art::CREATURES
            .iter()
            .find(|c| c.key == species.key())
            .map_or(koru_art::CREATURES[0].colors, |c| c.colors),
    }
}

fn shape_of(species: SpeciesId, l: koru_core::kin::Look) -> koru_art::Shape<'static> {
    koru_art::Shape {
        body: l.body,
        ears: l.ears,
        tail: l.tail,
        crest: l.crest,
        wings: l.wings,
        back: l.back,
        pattern: l.pattern,
        plan: l.plan as u8,
        form: l.form,
        colors: (l.colors[0], l.colors[1], l.colors[2]),
        marks: l.marks,
        element: l.element as u8,
        key: species.key(),
    }
}

/// A place by its name (`Meadow`…), as the game writes it.
pub fn place_id(name: &str) -> Option<PlaceId> {
    serde_json::from_value(serde_json::Value::String(name.to_owned())).ok()
}
