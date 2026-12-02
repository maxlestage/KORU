//! Models: a few parts, each a mesh around its pivot with its own motion. The creatures
//! here, the places in [`crate::world`].

use koru_core::SpeciesId;
use serde::Serialize;

use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix, rotate};

/// A part of a model: its mesh is placed around `pivot`, which the animation moves.
#[derive(Clone, Debug)]
pub struct Part {
    pub name: &'static str,
    pub pivot: V3,
    pub mesh: Mesh,
    pub anim: Anim,
    pub phase: f32,
    pub amount: f32,
}

impl Part {
    pub fn fixed(name: &'static str, mesh: Mesh) -> Part {
        Part {
            name,
            pivot: [0.0; 3],
            mesh,
            anim: Anim::None,
            phase: 0.0,
            amount: 1.0,
        }
    }

    /// A moving part. `mesh` is given in model space and moved around `pivot`.
    pub fn moving(
        name: &'static str,
        pivot: V3,
        mesh: Mesh,
        anim: Anim,
        phase: f32,
        amount: f32,
    ) -> Part {
        let mut local = Mesh::default();
        local.add(&mesh, Place::at([-pivot[0], -pivot[1], -pivot[2]]));
        Part {
            name,
            pivot,
            mesh: local,
            anim,
            phase,
            amount,
        }
    }
}

/// Where the camera looks from, and the light of a place.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Environment {
    pub sky_top: Rgba,
    pub sky_horizon: Rgba,
    pub fog: Rgba,
    pub fog_start: f32,
    pub fog_end: f32,
    /// The direction the sunlight travels.
    pub sun_direction: V3,
    pub sun: Rgba,
    pub ambient: Rgba,
    pub camera: V3,
    pub target: V3,
    /// Vertical field of view, in degrees.
    pub fov: f32,
}

#[derive(Clone, Debug)]
pub struct Model {
    pub parts: Vec<Part>,
    pub environment: Option<Environment>,
}

impl Model {
    pub fn vertex_count(&self) -> usize {
        self.parts.iter().map(|p| p.mesh.vertex_count()).sum()
    }
}

/// The colours of a species: body, belly, accent.
pub fn palette(species: SpeciesId) -> (Rgba, Rgba, Rgba) {
    if let SpeciesId::Kin(i) = species {
        let c = koru_core::kin::kin(i).look.colors;
        return (hex(c[0]), hex(c[1]), hex(c[2]));
    }
    let c = koru_art::CREATURES
        .iter()
        .find(|c| c.key == species.key())
        .expect("every species is drawn");
    (hex(c.colors.0), hex(c.colors.1), hex(c.colors.2))
}

const DARK: &str = "#1b2430";
const SEG: u32 = 28;

/// Two big eyes that blink: dark, with a coloured iris in the lower half, a pupil and two
/// glints (a big one high up, a small one low down), like a drawn character. `y` and
/// `spread` place them on the face, at depth `z` (the face looks toward −Z); `iris` is
/// the colour of the iris. Sleepy eyes are two closed lines.
fn eyes(parts: &mut Vec<Part>, y: f32, spread: f32, z: f32, size: f32, sleepy: bool, iris: Rgba) {
    for (side, name) in [(-1.0, "eye_l"), (1.0, "eye_r")] {
        let at = [side * spread, y, z];
        let mut eye = Mesh::default();
        if sleepy {
            eye.add(
                &Mesh::ellipsoid([size * 1.1, size * 0.22, size * 0.4], hex(DARK), 10),
                Place::at([0.0; 3]),
            );
        } else {
            let (w, h, d) = (size * 1.05, size * 1.3, size * 0.55);
            eye.add(
                &Mesh::ellipsoid([w, h, d], hex(DARK), 14),
                Place::at([0.0; 3]),
            );
            // The iris, brighter at its bottom.
            let ring = Mesh::ellipsoid([w * 0.8, h * 0.62, d * 0.4], iris, 12).paint(|p, c| {
                let t = ((-p[1]) / (h * 0.62)).clamp(0.0, 1.0);
                mix(c, hex("#ffffff"), t * 0.35)
            });
            eye.add(&ring, Place::at([0.0, -h * 0.3, -d * 0.72]));
            eye.add(
                &Mesh::ellipsoid([w * 0.42, h * 0.42, d * 0.3], hex("#0a0e16"), 10),
                Place::at([0.0, -h * 0.12, -d * 0.86]),
            );
            eye.add(
                &Mesh::sphere(size * 0.36, glow(hex("#ffffff")), 8),
                Place::at([side * -w * 0.32 + w * 0.05, h * 0.38, -d * 0.9]),
            );
            eye.add(
                &Mesh::sphere(size * 0.16, glow(hex("#ffffff")), 6),
                Place::at([side * w * 0.3, -h * 0.42, -d * 0.95]),
            );
        }
        let mut placed = Mesh::default();
        placed.add(&eye, Place::at(at));
        parts.push(Part::moving(
            name,
            at,
            placed,
            if sleepy { Anim::None } else { Anim::Blink },
            0.0,
            1.0,
        ));
    }
}

/// The colour of the iris for a body colour: a deep, warm version of it.
fn iris_of(body: Rgba) -> Rgba {
    mix(mix(body, hex("#3a2a5a"), 0.45), hex("#000000"), 0.1)
}

/// Cheeks and a smile.
fn face(body: &mut Mesh, y: f32, spread: f32, z: f32, smile: bool) {
    let pink = mix(hex("#ff7f9c"), hex("#ffffff"), 0.15);
    for side in [-1.0, 1.0] {
        body.add(
            &Mesh::ellipsoid([0.06, 0.035, 0.02], pink, 10),
            Place::at([side * spread, y, z]).rot([0.0, side * -25.0, 0.0]),
        );
    }
    if smile {
        let arc: Vec<V3> = (0..=8)
            .map(|i| {
                let a = std::f32::consts::PI * (0.15 + 0.7 * i as f32 / 8.0);
                [a.cos() * 0.045, y + 0.02 - a.sin() * 0.03, z + 0.01]
            })
            .collect();
        body.add(
            &Mesh::tube(&arc, |_| 0.008, |_| hex(DARK), 5),
            Place::at([0.0; 3]),
        );
    }
}

/// A leaf: a thin flattened ellipsoid, its base at the origin, pointing up.
fn leaf(length: f32, width: f32, color: Rgba) -> Mesh {
    Mesh::default().with(
        &Mesh::ellipsoid([width, length * 0.5, width * 0.25], color, 12),
        Place::at([0.0, length * 0.5, 0.0]),
    )
}

/// The model of a creature at a stage of evolution (0, 1 or 2), about one unit tall,
/// standing on the origin and facing the camera (−Z).
pub fn creature(species: SpeciesId, stage: u8) -> Model {
    let (body_c, belly_c, accent) = palette(species);
    let stage = stage.min(2);
    let mut parts = Vec::new();
    let mut body = Mesh::default();
    match species {
        SpeciesId::Kin(i) => {
            if kin(&koru_core::kin::kin(i).look, stage, &mut body, &mut parts) {
                return finish(parts, stage, species);
            }
        }
        SpeciesId::Fernu => {
            body.add(
                &Mesh::ellipsoid([0.42, 0.40, 0.38], body_c, SEG),
                Place::at([0.0, 0.45, 0.0]),
            );
            body.add(
                &Mesh::ellipsoid([0.27, 0.22, 0.12], belly_c, SEG),
                Place::at([0.0, 0.36, -0.29]),
            );
            for side in [-1.0, 1.0] {
                body.add(
                    &Mesh::ellipsoid([0.11, 0.06, 0.13], accent, 10),
                    Place::at([side * 0.19, 0.05, -0.08]),
                );
            }
            face(&mut body, 0.43, 0.25, -0.33, true);
            eyes(&mut parts, 0.53, 0.15, -0.34, 0.06, false, iris_of(body_c));
            for (side, name) in [(-1.0, "ear_l"), (1.0, "ear_r")] {
                let base = [side * 0.27, 0.74, 0.0];
                let mesh = Mesh::default().with(
                    &leaf(0.38, 0.09, accent),
                    Place::at(base).rot([0.0, 0.0, side * -38.0]),
                );
                parts.push(Part::moving(
                    name,
                    base,
                    mesh,
                    Anim::Sway,
                    if side < 0.0 { 0.0 } else { 0.5 },
                    side,
                ));
            }
            // The tail: a small koru, which grows with each stage.
            let size = 0.18 + 0.04 * f32::from(stage);
            let path: Vec<V3> = koru_path(size, 1.6, 40)
                .into_iter()
                .map(|p| rotate([p[0], p[1], p[2]], [0.0, 90.0, 0.0]))
                .collect();
            let base = [0.0, 0.3, 0.33];
            let tail = Mesh::tube(&path, |t| 0.045 * (1.0 - t * 0.6), |_| accent, 6);
            let mesh =
                Mesh::default().with(&tail, Place::at([0.0, 0.3 + size * 1.6, 0.33 + size * 0.2]));
            parts.push(Part::moving("tail", base, mesh, Anim::Wag, 0.2, 1.0));
            if stage >= 1 {
                let crown = Mesh::default().with(
                    &leaf(0.3, 0.07, accent),
                    Place::at([0.0, 0.82, 0.0]).rot([0.0, 0.0, 8.0]),
                );
                parts.push(Part::moving(
                    "crown",
                    [0.0, 0.82, 0.0],
                    crown,
                    Anim::Sway,
                    0.7,
                    1.0,
                ));
            }
            if stage >= 2 {
                let mut crown = Mesh::default();
                for side in [-1.0, 1.0] {
                    crown.add(
                        &leaf(0.26, 0.06, body_c),
                        Place::at([side * 0.08, 0.8, 0.0]).rot([0.0, 0.0, side * -35.0]),
                    );
                }
                crown.add(
                    &Mesh::sphere(0.05, glow(hex("#ffd27a")), 10),
                    Place::at([0.0, 1.13, 0.0]),
                );
                parts.push(Part::moving(
                    "crown2",
                    [0.0, 0.8, 0.0],
                    crown,
                    Anim::Sway,
                    0.2,
                    1.0,
                ));
            }
        }
        SpeciesId::Pebbo => {
            let rock = Mesh::ellipsoid([0.5, 0.36, 0.42], body_c, 9).faceted();
            body.add(&rock, Place::at([0.0, 0.36, 0.0]));
            body.add(
                &Mesh::ellipsoid([0.3, 0.16, 0.12], belly_c, 12),
                Place::at([0.0, 0.26, -0.33]),
            );
            for (x, z, h) in [(-0.12, -0.05, 0.16), (0.0, 0.0, 0.22), (0.1, 0.05, 0.14)] {
                body.add(
                    &Mesh::cone(0.06, h, hex("#3fa874"), hex("#7fe0a4"), 6),
                    Place::at([x, 0.68, z]),
                );
            }
            if stage >= 1 {
                for side in [-1.0, 1.0] {
                    body.add(
                        &Mesh::sphere(0.1, mix(body_c, accent, 0.5), 5).faceted(),
                        Place::at([side * 0.42, 0.55, 0.1]),
                    );
                }
            }
            if stage >= 2 {
                body.add(
                    &Mesh::cone(0.08, 0.3, glow(hex("#bfe8ff")), glow(hex("#ffffff")), 6),
                    Place::at([0.0, 0.75, 0.15]),
                );
            }
            face(&mut body, 0.33, 0.28, -0.38, false);
            eyes(&mut parts, 0.42, 0.15, -0.39, 0.07, true, iris_of(body_c));
        }
        SpeciesId::Lumi => {
            let lift = 0.35;
            let mut floating = Mesh::default();
            floating.add(
                &Mesh::sphere(0.3, body_c, SEG),
                Place::at([0.0, lift + 0.3, 0.0]),
            );
            floating.add(
                &Mesh::ellipsoid([0.18, 0.15, 0.1], belly_c, SEG),
                Place::at([0.0, lift + 0.24, -0.22]),
            );
            face(&mut floating, lift + 0.27, 0.19, -0.26, true);
            for side in [-1.0, 1.0] {
                let path: Vec<V3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        [side * (0.08 + 0.12 * t), lift + 0.55 + 0.2 * t, -0.02 * t]
                    })
                    .collect();
                floating.add(
                    &Mesh::tube(&path, |_| 0.012, |_| accent, 5),
                    Place::at([0.0; 3]),
                );
                floating.add(
                    &Mesh::sphere(0.04, glow(body_c), 8),
                    Place::at([side * 0.2, lift + 0.75, -0.02]),
                );
            }
            parts.push(Part::moving(
                "body",
                [0.0, lift, 0.0],
                floating,
                Anim::Float,
                0.0,
                1.0,
            ));
            eyes(
                &mut parts,
                lift + 0.35,
                0.1,
                -0.26,
                0.05,
                false,
                iris_of(body_c),
            );
            for (side, name) in [(-1.0, "wing_l"), (1.0, "wing_r")] {
                let base = [side * 0.2, lift + 0.4, 0.08];
                let wing = Mesh::default().with(
                    &Mesh::ellipsoid([0.24, 0.13, 0.02], [0.95, 0.97, 1.0, 1.0], 12),
                    Place::at([side * 0.42, lift + 0.48, 0.08]).rot([0.0, 0.0, side * 20.0]),
                );
                parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side));
            }
            let mut shadow = Mesh::default();
            shadow.add(
                &Mesh::disc(0.22, glow(hex("#0d2a22")), 16),
                Place::at([0.0, 0.01, 0.0]),
            );
            parts.push(Part::fixed("shadow", shadow));
            return finish(parts, stage, species);
        }
        SpeciesId::Ondo => {
            body.add(
                &Mesh::ellipsoid([0.38, 0.47, 0.36], body_c, SEG),
                Place::at([0.0, 0.47, 0.0]),
            );
            body.add(
                &Mesh::ellipsoid([0.25, 0.26, 0.12], belly_c, SEG),
                Place::at([0.0, 0.36, -0.27]),
            );
            face(&mut body, 0.48, 0.24, -0.32, true);
            eyes(&mut parts, 0.58, 0.14, -0.31, 0.06, false, iris_of(body_c));
            let crest = Mesh::default().with(
                &Mesh::cone(0.12, 0.32, accent, mix(accent, hex("#ffffff"), 0.4), 10),
                Place::at([0.0, 0.88, 0.05]).rot([-35.0, 0.0, 0.0]),
            );
            parts.push(Part::moving(
                "crest",
                [0.0, 0.88, 0.05],
                crest,
                Anim::Sway,
                0.3,
                1.0,
            ));
            for (side, name) in [(-1.0, "fin_l"), (1.0, "fin_r")] {
                let base = [side * 0.34, 0.25, 0.0];
                let fin = Mesh::default().with(
                    &Mesh::ellipsoid([0.16, 0.05, 0.1], accent, 10),
                    Place::at([side * 0.46, 0.18, -0.02]).rot([0.0, 0.0, side * -25.0]),
                );
                parts.push(Part::moving(name, base, fin, Anim::Flap, 0.5, side * 0.4));
            }
            if stage >= 1 {
                body.add(
                    &Mesh::cone(0.08, 0.22, accent, accent, 8),
                    Place::at([0.0, 0.5, 0.33]).rot([70.0, 0.0, 0.0]),
                );
            }
            if stage >= 2 {
                body.add(
                    &Mesh::sphere(0.06, glow(hex("#d4ecff")), 10),
                    Place::at([0.0, 1.12, -0.12]),
                );
            }
        }
        SpeciesId::Braiso => {
            body.add(
                &Mesh::ellipsoid([0.38, 0.36, 0.34], body_c, SEG),
                Place::at([0.0, 0.4, 0.0]),
            );
            body.add(
                &Mesh::ellipsoid([0.24, 0.2, 0.11], belly_c, SEG),
                Place::at([0.0, 0.33, -0.26]),
            );
            for side in [-1.0, 1.0] {
                body.add(
                    &Mesh::ellipsoid([0.14, 0.07, 0.08], body_c, 10),
                    Place::at([side * 0.4, 0.42, -0.02]).rot([0.0, 0.0, side * 30.0]),
                );
                body.add(
                    &Mesh::ellipsoid([0.1, 0.055, 0.12], accent, 10),
                    Place::at([side * 0.17, 0.05, -0.06]),
                );
            }
            face(&mut body, 0.4, 0.24, -0.31, true);
            eyes(&mut parts, 0.5, 0.14, -0.31, 0.06, false, iris_of(body_c));
            let grow = 1.0 + 0.2 * f32::from(stage);
            let mut flame = Mesh::default();
            flame.add(
                &Mesh::cone(0.24, 0.5 * grow, glow(accent), glow(hex("#ff9f5a")), 10),
                Place::at([0.0, 0.66, 0.02]),
            );
            flame.add(
                &Mesh::cone(
                    0.15,
                    0.4 * grow,
                    glow(hex("#ffb347")),
                    glow(hex("#ffe08a")),
                    10,
                ),
                Place::at([0.06, 0.68, -0.03]),
            );
            flame.add(
                &Mesh::cone(
                    0.08,
                    0.28 * grow,
                    glow(hex("#fff3bf")),
                    glow(hex("#ffffff")),
                    8,
                ),
                Place::at([-0.02, 0.7, -0.06]),
            );
            parts.push(Part::moving(
                "flame",
                [0.0, 0.66, 0.0],
                flame,
                Anim::Flicker,
                0.0,
                1.0,
            ));
        }
        SpeciesId::Plumo => {
            body.add(&Mesh::sphere(0.38, body_c, SEG), Place::at([0.0, 0.5, 0.0]));
            body.add(
                &Mesh::ellipsoid([0.25, 0.22, 0.12], belly_c, SEG),
                Place::at([0.0, 0.4, -0.27]),
            );
            body.add(
                &Mesh::cone(0.06, 0.14, hex("#ffb347"), hex("#ffcf6e"), 8),
                Place::at([0.0, 0.47, -0.36]).rot([-90.0, 0.0, 0.0]),
            );
            for side in [-1.0, 1.0] {
                body.add(
                    &Mesh::frustum(0.018, 0.018, 0.14, hex("#ffb347"), hex("#ffb347"), 6),
                    Place::at([side * 0.12, 0.0, 0.0]),
                );
            }
            face(&mut body, 0.45, 0.24, -0.31, false);
            eyes(&mut parts, 0.57, 0.14, -0.32, 0.055, false, iris_of(body_c));
            let mut tuft = Mesh::default();
            for (i, angle) in [-20.0f32, 0.0, 22.0].iter().enumerate() {
                let h = 0.22 + 0.06 * (i % 2) as f32 + 0.05 * f32::from(stage);
                tuft.add(
                    &Mesh::cone(0.045, h, accent, mix(accent, hex("#ffffff"), 0.3), 6),
                    Place::at([0.0, 0.84, 0.0]).rot([0.0, 0.0, *angle]),
                );
            }
            parts.push(Part::moving(
                "tuft",
                [0.0, 0.84, 0.0],
                tuft,
                Anim::Sway,
                0.1,
                1.0,
            ));
            for (side, name) in [(-1.0, "wing_l"), (1.0, "wing_r")] {
                let base = [side * 0.34, 0.55, 0.0];
                let span = 0.26 + 0.06 * f32::from(stage);
                let wing = Mesh::default().with(
                    &Mesh::ellipsoid([span, 0.08, 0.16], belly_c, 12),
                    Place::at([side * (0.34 + span * 0.8), 0.52, 0.02]).rot([
                        0.0,
                        0.0,
                        side * 15.0,
                    ]),
                );
                parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.6));
            }
        }
        SpeciesId::Glimmi => {
            // A moth with lantern wings, hovering.
            let lift = 0.3;
            let tau = std::f32::consts::TAU;
            let mut floating = Mesh::default();
            floating.add(
                &Mesh::ellipsoid([0.24, 0.32, 0.24], body_c, SEG),
                Place::at([0.0, lift + 0.32, 0.0]),
            );
            floating.add(
                &Mesh::ellipsoid([0.15, 0.18, 0.08], belly_c, SEG),
                Place::at([0.0, lift + 0.24, -0.18]),
            );
            for i in 0..10 {
                let a = i as f32 / 10.0 * tau;
                floating.add(
                    &Mesh::sphere(0.075, belly_c, 8),
                    Place::at([a.cos() * 0.19, lift + 0.5, a.sin() * 0.19]),
                );
            }
            face(&mut floating, lift + 0.33, 0.15, -0.22, true);
            for side in [-1.0, 1.0] {
                let path: Vec<V3> = (0..=10)
                    .map(|i| {
                        let t = i as f32 / 10.0;
                        [
                            side * (0.06 + 0.16 * t),
                            lift + 0.6 + 0.22 * t,
                            -0.08 - 0.06 * t,
                        ]
                    })
                    .collect();
                floating.add(
                    &Mesh::tube(&path, |_| 0.012, |_| accent, 5),
                    Place::at([0.0; 3]),
                );
                floating.add(
                    &Mesh::sphere(0.045, glow(accent), 8),
                    Place::at([side * 0.22, lift + 0.82, -0.14]),
                );
            }
            parts.push(Part::moving(
                "body",
                [0.0, lift, 0.0],
                floating,
                Anim::Float,
                0.0,
                1.0,
            ));
            eyes(
                &mut parts,
                lift + 0.43,
                0.09,
                -0.22,
                0.05,
                false,
                iris_of(body_c),
            );
            for (side, name) in [(-1.0, "wing_l"), (1.0, "wing_r")] {
                let base = [side * 0.16, lift + 0.4, 0.1];
                let mut wing = Mesh::default();
                wing.add(
                    &Mesh::ellipsoid([0.3, 0.22, 0.02], body_c, 14),
                    Place::at([side * 0.42, lift + 0.5, 0.1]).rot([0.0, 0.0, side * 15.0]),
                );
                wing.add(
                    &Mesh::sphere(0.06, glow(accent), 8),
                    Place::at([side * 0.52, lift + 0.56, 0.08]),
                );
                wing.add(
                    &Mesh::ellipsoid([0.18, 0.14, 0.02], belly_c, 12),
                    Place::at([side * 0.3, lift + 0.22, 0.12]).rot([0.0, 0.0, side * -25.0]),
                );
                if stage >= 1 {
                    wing.add(
                        &Mesh::sphere(0.04, glow(hex("#ffffff")), 6),
                        Place::at([side * 0.36, lift + 0.62, 0.08]),
                    );
                }
                parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.7));
            }
            let mut shadow = Mesh::default();
            shadow.add(
                &Mesh::disc(0.24, glow(hex("#0d2a22")), 16),
                Place::at([0.0, 0.01, 0.0]),
            );
            parts.push(Part::fixed("shadow", shadow));
            return finish(parts, stage, species);
        }
        SpeciesId::Ruisso => {
            // A little otter sitting up, a pebble in its paws.
            body.add(
                &Mesh::ellipsoid([0.34, 0.42, 0.3], body_c, SEG),
                Place::at([0.0, 0.44, 0.0]),
            );
            body.add(
                &Mesh::ellipsoid([0.24, 0.3, 0.12], belly_c, SEG),
                Place::at([0.0, 0.4, -0.22]),
            );
            body.add(
                &Mesh::ellipsoid([0.15, 0.09, 0.09], belly_c, 14),
                Place::at([0.0, 0.58, -0.27]),
            );
            body.add(
                &Mesh::ellipsoid([0.045, 0.03, 0.03], hex("#3a2a22"), 8),
                Place::at([0.0, 0.62, -0.35]),
            );
            for side in [-1.0, 1.0] {
                body.add(
                    &Mesh::sphere(0.075, body_c, 10),
                    Place::at([side * 0.21, 0.82, 0.0]),
                );
                body.add(
                    &Mesh::sphere(0.04, belly_c, 8),
                    Place::at([side * 0.21, 0.82, -0.05]),
                );
                body.add(
                    &Mesh::ellipsoid([0.11, 0.06, 0.13], body_c, 10),
                    Place::at([side * 0.17, 0.05, -0.1]),
                );
                body.add(
                    &Mesh::ellipsoid([0.07, 0.1, 0.07], body_c, 10),
                    Place::at([side * 0.12, 0.34, -0.3]),
                );
                for k in 0..2 {
                    let y = 0.57 + k as f32 * 0.03;
                    let whisker: Vec<V3> = (0..=4)
                        .map(|i| {
                            let t = i as f32 / 4.0;
                            [side * (0.1 + 0.14 * t), y - 0.02 * t, -0.3 + 0.03 * t]
                        })
                        .collect();
                    body.add(
                        &Mesh::tube(&whisker, |_| 0.004, |_| hex("#3a2a22"), 4),
                        Place::at([0.0; 3]),
                    );
                }
            }
            body.add(
                &Mesh::sphere(0.08, hex("#c8ccd4"), 9).faceted(),
                Place::at([0.0, 0.3, -0.36]),
            );
            face(&mut body, 0.5, 0.21, -0.27, false);
            eyes(&mut parts, 0.69, 0.12, -0.26, 0.05, false, iris_of(body_c));
            let path: Vec<V3> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    [0.12 * (t * 3.0).sin(), 0.08 + 0.1 * t, 0.28 + 0.32 * t]
                })
                .collect();
            let tail = Mesh::tube(&path, |t| 0.08 * (1.0 - t * 0.6), |_| body_c, 8);
            parts.push(Part::moving(
                "tail",
                [0.0, 0.1, 0.28],
                tail,
                Anim::Wag,
                0.3,
                1.0,
            ));
            if stage >= 1 {
                body.add(
                    &Mesh::sphere(0.05, glow(accent), 8),
                    Place::at([0.18, 0.92, 0.05]),
                );
            }
            if stage >= 2 {
                body.add(
                    &Mesh::ellipsoid([0.3, 0.04, 0.12], accent, 12),
                    Place::at([0.0, 0.66, 0.05]),
                );
            }
        }
        SpeciesId::Mousso => {
            // A round hedgehog wearing a coat of moss, a mushroom on its back.
            body.add(
                &Mesh::ellipsoid([0.44, 0.3, 0.42], body_c, SEG),
                Place::at([0.0, 0.3, 0.0]),
            );
            body.add(
                &Mesh::ellipsoid([0.46, 0.3, 0.42], accent, SEG),
                Place::at([0.0, 0.4, 0.07]),
            );
            let tau = std::f32::consts::TAU;
            for i in 0..14 {
                let a = i as f32 / 14.0 * tau;
                let (c, sn) = (a.cos(), a.sin());
                if sn < -0.3 {
                    continue;
                }
                body.add(
                    &Mesh::cone(0.06, 0.16, hex("#3f8f4a"), hex("#7fd07a"), 5),
                    Place::at([c * 0.34, 0.5, sn * 0.3 + 0.05]).rot([sn * 40.0, 0.0, -c * 40.0]),
                );
            }
            body.add(
                &Mesh::ellipsoid([0.2, 0.14, 0.12], belly_c, 14),
                Place::at([0.0, 0.26, -0.36]),
            );
            body.add(
                &Mesh::ellipsoid([0.05, 0.035, 0.035], hex("#3a2a22"), 8),
                Place::at([0.0, 0.28, -0.48]),
            );
            for side in [-1.0, 1.0] {
                body.add(
                    &Mesh::ellipsoid([0.1, 0.05, 0.12], body_c, 10),
                    Place::at([side * 0.2, 0.04, -0.12]),
                );
            }
            let mut cap = Mesh::frustum(0.05, 0.04, 0.16, hex("#f4ead8"), hex("#fff8ec"), 8);
            cap.add(
                &Mesh::ellipsoid([0.15, 0.09, 0.15], hex("#e8584a"), 12),
                Place::at([0.0, 0.17, 0.0]),
            );
            for (x, z) in [(0.06, -0.04), (-0.05, 0.05), (0.0, 0.1)] {
                cap.add(
                    &Mesh::sphere(0.022, hex("#ffffff"), 5),
                    Place::at([x, 0.24, z]),
                );
            }
            body.add(&cap, Place::at([0.12, 0.62, 0.12]));
            if stage >= 1 {
                body.add(&cap, Place::at([-0.18, 0.56, 0.18]).uniform(0.7));
            }
            if stage >= 2 {
                body.add(
                    &Mesh::sphere(0.06, glow(hex("#9fffcf")), 8),
                    Place::at([0.0, 0.72, 0.0]),
                );
            }
            face(&mut body, 0.33, 0.23, -0.37, false);
            eyes(&mut parts, 0.42, 0.13, -0.36, 0.05, false, iris_of(body_c));
        }
        SpeciesId::Ventou => {
            // A ball of fluff with dandelion seeds all around, on two leaf feet.
            body.add(
                &Mesh::sphere(0.34, body_c, SEG),
                Place::at([0.0, 0.46, 0.0]),
            );
            let tau = std::f32::consts::TAU;
            for i in 0..16 {
                let a = i as f32 / 16.0 * tau;
                let up = ((i * 7) % 5) as f32 / 5.0 - 0.3;
                body.add(
                    &Mesh::sphere(0.11, belly_c, 9),
                    Place::at([a.cos() * 0.27, 0.46 + up * 0.3, a.sin() * 0.27]),
                );
            }
            body.add(
                &Mesh::ellipsoid([0.2, 0.17, 0.1], belly_c, SEG),
                Place::at([0.0, 0.42, -0.26]),
            );
            for side in [-1.0, 1.0] {
                body.add(
                    &leaf(0.2, 0.08, hex("#5fae5a")),
                    Place::at([side * 0.14, 0.0, -0.08]).rot([-80.0, side * 20.0, 0.0]),
                );
            }
            let mut seeds = Mesh::default();
            for i in 0..12 {
                let a = i as f32 / 12.0 * tau;
                let tilt = if i % 2 == 0 { 0.5 } else { 0.85 };
                let dir = [a.cos() * tilt, 1.0 - tilt * 0.6, a.sin() * tilt];
                let path: Vec<V3> = (0..=4)
                    .map(|k| {
                        let t = 0.3 + 0.2 * k as f32 / 4.0;
                        [dir[0] * t, 0.46 + dir[1] * t + 0.1, dir[2] * t]
                    })
                    .collect();
                seeds.add(
                    &Mesh::tube(&path, |_| 0.008, |_| accent, 4),
                    Place::at([0.0; 3]),
                );
                seeds.add(
                    &Mesh::sphere(0.035, glow(hex("#ffffff")), 6),
                    Place::at([dir[0] * 0.5, 0.56 + dir[1] * 0.5, dir[2] * 0.5]),
                );
            }
            if stage >= 1 {
                seeds.add(
                    &Mesh::sphere(0.05, glow(accent), 8),
                    Place::at([0.0, 0.95, 0.0]),
                );
            }
            parts.push(Part::moving(
                "seeds",
                [0.0, 0.46, 0.0],
                seeds,
                Anim::Sway,
                0.4,
                1.0,
            ));
            face(&mut body, 0.42, 0.2, -0.33, true);
            eyes(&mut parts, 0.53, 0.12, -0.33, 0.055, false, iris_of(body_c));
        }
    }
    parts.insert(
        0,
        Part::moving("body", [0.0, 0.0, 0.0], body, Anim::Breathe, 0.0, 1.0),
    );
    let mut shadow = Mesh::default();
    shadow.add(
        &Mesh::disc(0.42, glow(hex("#0d2a22")), 20),
        Place::at([0.0, 0.01, 0.0]),
    );
    parts.push(Part::fixed("shadow", shadow));
    finish(parts, stage, species)
}

/// A built species (`koru_core::kin`), from its look: a body of its shape, then its
/// ears, crest, wings, back, tail and pattern. Returns true when it floats (its body is a
/// moving part and its shadow is added).
fn kin(look: &koru_core::kin::Look, stage: u8, body: &mut Mesh, parts: &mut Vec<Part>) -> bool {
    let (body_c, belly_c, accent) = (
        hex(look.colors[0]),
        hex(look.colors[1]),
        hex(look.colors[2]),
    );
    let tau = std::f32::consts::TAU;
    let floating = look.body == 3;
    let lift = if floating { 0.32 } else { 0.0 };
    // The shape: its centre and radii, then where the eyes and the top of the head are.
    let (centre, radii, eye_y, eye_z, top) = match look.body {
        1 => (0.48, [0.36, 0.48, 0.34], 0.62, -0.3, 0.94),
        2 => (0.34, [0.48, 0.34, 0.42], 0.42, -0.38, 0.66),
        3 => (0.3, [0.3, 0.3, 0.3], 0.38, -0.27, 0.6),
        4 => (0.46, [0.34, 0.34, 0.34], 0.53, -0.32, 0.8),
        5 => (0.28, [0.46, 0.28, 0.42], 0.4, -0.37, 0.56),
        6 => (0.42, [0.32, 0.32, 0.3], 0.5, -0.28, 0.74),
        7 => (0.44, [0.32, 0.44, 0.28], 0.66, -0.26, 0.88),
        _ => (0.42, [0.4, 0.38, 0.37], 0.47, -0.34, 0.8),
    };
    let mut shape = Mesh::default();
    let core = if look.body == 2 {
        Mesh::ellipsoid(radii, body_c, 9).faceted()
    } else {
        Mesh::ellipsoid(radii, body_c, SEG)
    };
    shape.add(&core, Place::at([0.0, lift + centre, 0.0]));
    shape.add(
        &Mesh::ellipsoid([radii[0] * 0.62, radii[1] * 0.55, 0.12], belly_c, SEG),
        Place::at([0.0, lift + centre - radii[1] * 0.18, -radii[2] * 0.72]),
    );
    match look.body {
        4 => {
            for i in 0..16 {
                let a = i as f32 / 16.0 * tau;
                let up = ((i * 7) % 5) as f32 / 5.0 - 0.3;
                shape.add(
                    &Mesh::sphere(0.11, mix(body_c, belly_c, 0.5), 9),
                    Place::at([a.cos() * 0.27, centre + up * 0.3, a.sin() * 0.27]),
                );
            }
        }
        5 | 7 => {
            shape.add(
                &Mesh::ellipsoid([0.14, 0.09, 0.09], belly_c, 14),
                Place::at([0.0, eye_y - 0.1, eye_z - 0.03]),
            );
            shape.add(
                &Mesh::ellipsoid([0.045, 0.03, 0.03], hex(DARK), 8),
                Place::at([0.0, eye_y - 0.07, eye_z - 0.11]),
            );
        }
        6 => {
            shape.add(
                &Mesh::cone(0.05, 0.13, hex("#ffb347"), hex("#ffd27a"), 8),
                Place::at([0.0, eye_y - 0.08, eye_z - 0.02]).rot([-90.0, 0.0, 0.0]),
            );
        }
        _ => {}
    }
    // Feet with soft pads, but for the floating ones.
    if !floating {
        for side in [-1.0, 1.0] {
            shape.add(
                &Mesh::ellipsoid([0.1, 0.055, 0.12], mix(body_c, accent, 0.35), 10),
                Place::at([side * radii[0] * 0.45, 0.05, -0.08]),
            );
            shape.add(
                &Mesh::ellipsoid([0.05, 0.03, 0.02], mix(belly_c, hex("#ffb3c8"), 0.5), 8),
                Place::at([side * radii[0] * 0.45, 0.05, -0.19]),
            );
        }
    }
    // A little tuft on the head of the ones with nothing there.
    if look.crest == 0 && look.ears != 2 {
        for (k, tilt) in [(-1.0f32, -28.0f32), (0.0, 0.0), (1.0, 28.0)] {
            shape.add(
                &Mesh::ellipsoid(
                    [0.035, 0.09 - k.abs() * 0.02, 0.03],
                    mix(body_c, belly_c, 0.15),
                    8,
                ),
                Place::at([k * 0.045, lift + top + 0.04, -0.04]).rot([-15.0, 0.0, tilt]),
            );
        }
    }
    // Spots or stripes, on the back and the sides.
    match look.pattern {
        1 => {
            for (a, b) in [
                (0.4f32, 0.4f32),
                (1.2, 0.1),
                (2.0, 0.5),
                (2.6, -0.1),
                (1.6, 0.8),
            ] {
                let (ca, sa, cb, sb) = (a.cos(), a.sin(), b.cos(), b.sin());
                shape.add(
                    &Mesh::sphere(0.055, mix(accent, belly_c, 0.2), 8),
                    Place::at([
                        radii[0] * ca * cb * 0.98,
                        lift + centre + radii[1] * sb * 0.98,
                        radii[2] * sa * cb * 0.98,
                    ])
                    .scale([1.0, 1.0, 0.5]),
                );
            }
        }
        2 => {
            for k in 0..3 {
                let y = centre + radii[1] * (0.45 - 0.3 * k as f32);
                let w = (1.0 - ((y - centre) / radii[1]).powi(2)).max(0.1).sqrt();
                shape.add(
                    &Mesh::ellipsoid([radii[0] * w * 1.02, 0.03, radii[2] * w * 1.02], accent, 18),
                    Place::at([0.0, lift + y, 0.03]),
                );
            }
        }
        _ => {}
    }
    // On the back: spikes, a shell or a coat of moss.
    match look.back {
        1 => {
            for i in 0..9 {
                let a = std::f32::consts::PI * (0.15 + 0.7 * i as f32 / 8.0);
                shape.add(
                    &Mesh::cone(0.06, 0.18, mix(accent, body_c, 0.3), accent, 6),
                    Place::at([
                        a.cos() * radii[0] * 0.8,
                        lift + centre + a.sin() * radii[1] * 0.9,
                        radii[2] * 0.4,
                    ])
                    .rot([25.0, 0.0, -a.cos() * 50.0]),
                );
            }
        }
        2 => {
            shape.add(
                &Mesh::ellipsoid([radii[0] * 0.9, radii[1] * 0.8, radii[2] * 0.6], accent, 14)
                    .faceted(),
                Place::at([0.0, lift + centre + 0.03, radii[2] * 0.45]),
            );
        }
        3 => {
            shape.add(
                &crate::nature::leafy(
                    Mesh::ellipsoid(
                        [radii[0] * 1.02, radii[1] * 0.6, radii[2] * 1.0],
                        hex("#5fae5a"),
                        16,
                    ),
                    3.0,
                    0.03,
                ),
                Place::at([0.0, lift + centre + radii[1] * 0.35, 0.06]),
            );
        }
        _ => {}
    }
    face(
        &mut shape,
        lift + eye_y - 0.1,
        radii[0] * 0.55,
        eye_z - 0.01,
        look.body != 5,
    );
    // Ears: leaves, round or pointed, on top of the head.
    for (side, name) in [(-1.0f32, "ear_l"), (1.0, "ear_r")] {
        let base = [side * radii[0] * 0.55, lift + top - 0.06, 0.0];
        let ear = match look.ears {
            1 => Some(Mesh::default().with(
                &leaf(0.3, 0.08, accent),
                Place::at(base).rot([0.0, 0.0, side * -35.0]),
            )),
            2 => Some(Mesh::default().with(
                &Mesh::sphere(0.08, body_c, 10),
                Place::at([base[0], base[1] + 0.04, base[2]]),
            )),
            3 => Some(Mesh::default().with(
                &Mesh::cone(0.07, 0.2, body_c, accent, 8),
                Place::at(base).rot([0.0, 0.0, side * -20.0]),
            )),
            _ => None,
        };
        if let Some(ear) = ear {
            let phase = if side < 0.0 { 0.0 } else { 0.5 };
            parts.push(Part::moving(name, base, ear, Anim::Sway, phase, side));
        }
    }
    // The crest on the head.
    let crown = [0.0, lift + top, -0.02];
    let grow = f32::from(stage);
    let crest = match look.crest {
        1 => Some(Mesh::cone(
            0.06,
            0.18 + 0.05 * grow,
            hex("#fff4e0"),
            accent,
            8,
        )),
        2 => Some(leaf(0.26 + 0.04 * grow, 0.07, accent)),
        3 => Some(Mesh::cone(
            0.1,
            0.26,
            glow(hex("#ff7a3a")),
            glow(hex("#ffd27a")),
            8,
        )),
        4 => Some(Mesh::cone(0.07, 0.24, glow(hex("#bfe8ff")), glow(hex("#ffffff")), 6).faceted()),
        5 => {
            let mut m = Mesh::default();
            for side in [-1.0f32, 1.0] {
                let path: Vec<V3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        [side * (0.04 + 0.12 * t), 0.2 * t, -0.04 * t]
                    })
                    .collect();
                m.add(
                    &Mesh::tube(&path, |_| 0.012, |_| accent, 5),
                    Place::at([0.0; 3]),
                );
                m.add(
                    &Mesh::sphere(0.04, glow(accent), 8),
                    Place::at([side * 0.16, 0.2, -0.04]),
                );
            }
            Some(m)
        }
        _ => None,
    };
    if let Some(crest) = crest {
        let anim = if look.crest == 3 {
            Anim::Flicker
        } else {
            Anim::Sway
        };
        let mesh = Mesh::default().with(&crest, Place::at(crown));
        parts.push(Part::moving("crest", crown, mesh, anim, 0.3, 1.0));
    }
    if stage >= 2 {
        shape.add(
            &Mesh::sphere(0.05, glow(hex("#ffd27a")), 8),
            Place::at([0.0, lift + top + 0.3, 0.05]),
        );
    }
    // Wings at the sides.
    if look.wings > 0 {
        let span = if look.wings == 2 { 0.3 } else { 0.2 } + 0.04 * grow;
        let color = if look.wings == 2 { belly_c } else { accent };
        for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
            let base = [side * radii[0] * 0.8, lift + centre + 0.08, 0.06];
            let wing = Mesh::default().with(
                &Mesh::ellipsoid([span, 0.13, 0.025], color, 12),
                Place::at([
                    side * (radii[0] * 0.8 + span * 0.8),
                    lift + centre + 0.14,
                    0.06,
                ])
                .rot([0.0, 0.0, side * 18.0]),
            );
            parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.8));
        }
    }
    // The tail.
    let back = [0.0, lift + centre - radii[1] * 0.3, radii[2] * 0.9];
    let tail = match look.tail {
        1 => {
            let size = 0.16 + 0.03 * grow;
            let path: Vec<V3> = koru_path(size, 1.6, 36)
                .into_iter()
                .map(|p| rotate([p[0], p[1], p[2]], [0.0, 90.0, 0.0]))
                .collect();
            Some(Mesh::default().with(
                &Mesh::tube(&path, |t| 0.04 * (1.0 - t * 0.6), |_| accent, 6),
                Place::at([0.0, back[1] + size * 1.6, back[2] + size * 0.2]),
            ))
        }
        2 => Some(Mesh::default().with(
            &Mesh::sphere(0.13, belly_c, 12),
            Place::at([back[0], back[1] + 0.05, back[2] + 0.06]),
        )),
        3 => Some(Mesh::default().with(
            &Mesh::cone(0.09, 0.28, glow(hex("#ff7a3a")), glow(hex("#ffd27a")), 8),
            Place::at([back[0], back[1], back[2] + 0.05]).rot([60.0, 0.0, 0.0]),
        )),
        4 => Some(Mesh::default().with(
            &Mesh::ellipsoid([0.2, 0.12, 0.03], accent, 12),
            Place::at([back[0], back[1] + 0.05, back[2] + 0.12]).rot([0.0, 90.0, 30.0]),
        )),
        _ => None,
    };
    if let Some(tail) = tail {
        let anim = if look.tail == 3 {
            Anim::Flicker
        } else {
            Anim::Wag
        };
        parts.push(Part::moving("tail", back, tail, anim, 0.2, 1.0));
    }
    if floating {
        parts.push(Part::moving(
            "body",
            [0.0, lift, 0.0],
            shape,
            Anim::Float,
            0.0,
            1.0,
        ));
        eyes(
            parts,
            lift + eye_y,
            radii[0] * 0.3,
            eye_z,
            0.05,
            false,
            iris_of(body_c),
        );
        parts.push(Part::fixed(
            "shadow",
            Mesh::default().with(
                &Mesh::disc(0.24, glow(hex("#0d2a22")), 16),
                Place::at([0.0, 0.01, 0.0]),
            ),
        ));
        return true;
    }
    body.add(&shape, Place::at([0.0; 3]));
    eyes(
        parts,
        eye_y,
        radii[0] * 0.3,
        eye_z,
        0.055,
        false,
        iris_of(body_c),
    );
    false
}

/// The look of the player's character, as chosen in the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub skin: u8,
    pub hair: u8,
    pub hair_style: u8,
    pub outfit: u8,
}

impl Look {
    pub fn of(s: &koru_core::Settings) -> Look {
        Look {
            skin: s.skin,
            hair: s.hair,
            hair_style: s.hair_style,
            outfit: s.outfit,
        }
    }
}

/// The player's character: a young explorer drawn like the creatures, round and soft: a
/// big head with the same drawn eyes, rosy cheeks and a smile, full hair (short, long or
/// in a bun) with a fern sprout, a short body with a red scarf, stubby arms and legs,
/// mittens and round boots, a backpack with a rolled blanket. About 1.2 m tall, facing
/// −Z. `walking`: legs and arms swing.
pub fn avatar(look: Look, walking: bool) -> Model {
    let skins = ["#ffe4d0", "#f5c9a6", "#dca577", "#a8693e", "#6e4226"];
    let hairs = ["#7a4a2a", "#2a2230", "#f2c86a", "#d8683a", "#5a9ae8"];
    let outfits = [
        ("#5fbf7a", "#2f6a4a"),
        ("#5a9ae8", "#2f4f8a"),
        ("#f59a4a", "#8a4a2a"),
        ("#a88ae8", "#4a3a7a"),
    ];
    let skin = hex(skins[usize::from(look.skin.min(4))]);
    let hair = hex(hairs[usize::from(look.hair.min(4))]);
    let (shirt, pants) = outfits[usize::from(look.outfit.min(3))];
    let (shirt, pants) = (hex(shirt), hex(pants));
    let boots = hex("#6b4226");
    let scarf = hex("#e85a5a");
    let swing = if walking { Anim::Walk } else { Anim::None };
    let mut parts = Vec::new();

    // Short round legs and boots, swinging from the hips.
    for side in [-1.0f32, 1.0] {
        let hip = [side * 0.09, 0.32, 0.0];
        let mut leg = Mesh::default();
        leg.add(
            &Mesh::ellipsoid([0.075, 0.13, 0.075], pants, 14),
            Place::at([side * 0.09, 0.2, 0.0]),
        );
        leg.add(
            &Mesh::ellipsoid([0.085, 0.07, 0.12], boots, 14),
            Place::at([side * 0.09, 0.06, -0.03]),
        );
        leg.add(
            &Mesh::ellipsoid([0.088, 0.02, 0.1], mix(boots, hex("#ffffff"), 0.35), 10),
            Place::at([side * 0.09, 0.11, -0.02]),
        );
        parts.push(Part::moving(
            if side < 0.0 { "leg_l" } else { "leg_r" },
            hip,
            leg,
            swing,
            0.0,
            side,
        ));
    }
    // The body: a soft tunic flaring at the hem, a belt, a red scarf with its end.
    let mut body = Mesh::default();
    body.add(
        &Mesh::ellipsoid([0.19, 0.2, 0.15], shirt, 20),
        Place::at([0.0, 0.47, 0.0]),
    );
    body.add(
        &Mesh::ellipsoid([0.21, 0.07, 0.17], mix(shirt, pants, 0.25), 18),
        Place::at([0.0, 0.33, 0.0]),
    );
    body.add(
        &Mesh::ellipsoid([0.195, 0.03, 0.155], hex("#7a5236"), 16),
        Place::at([0.0, 0.4, 0.0]),
    );
    body.add(
        &Mesh::ellipsoid([0.035, 0.03, 0.02], hex("#ffd45c"), 8),
        Place::at([0.0, 0.4, -0.155]),
    );
    body.add(
        &Mesh::ellipsoid([0.15, 0.055, 0.13], scarf, 16),
        Place::at([0.0, 0.64, 0.0]),
    );
    body.add(
        &Mesh::ellipsoid([0.05, 0.12, 0.03], scarf, 10),
        Place::at([0.08, 0.55, -0.13]).rot([10.0, 0.0, -12.0]),
    );
    // The backpack, its straps and the rolled blanket.
    body.add(
        &Mesh::ellipsoid([0.16, 0.18, 0.1], hex("#b07a4a"), 16),
        Place::at([0.0, 0.5, 0.17]),
    );
    body.add(
        &Mesh::ellipsoid([0.12, 0.06, 0.05], hex("#8a5a3a"), 12),
        Place::at([0.0, 0.42, 0.25]),
    );
    body.add(
        &Mesh::frustum(0.06, 0.06, 0.34, hex("#4f8fd0"), hex("#6fa8e0"), 12),
        Place::at([-0.17, 0.66, 0.18]).rot([0.0, 0.0, -90.0]),
    );
    for side in [-1.0f32, 1.0] {
        body.add(
            &Mesh::ellipsoid([0.025, 0.16, 0.02], hex("#7a5236"), 8),
            Place::at([side * 0.1, 0.5, -0.13]),
        );
    }
    // The head: big and round, with ears, cheeks, a little nose and a smile.
    let head_y = 0.95;
    let mut head = Mesh::default();
    head.add(
        &Mesh::ellipsoid([0.3, 0.28, 0.28], skin, 26),
        Place::at([0.0, head_y, 0.0]),
    );
    for side in [-1.0f32, 1.0] {
        head.add(
            &Mesh::sphere(0.06, skin, 10),
            Place::at([side * 0.29, head_y - 0.02, 0.02]),
        );
        head.add(
            &Mesh::ellipsoid([0.055, 0.03, 0.015], mix(hex("#ff8aa8"), skin, 0.3), 10),
            Place::at([side * 0.15, head_y - 0.07, -0.245]).rot([0.0, side * -25.0, 0.0]),
        );
    }
    head.add(
        &Mesh::ellipsoid([0.02, 0.015, 0.012], mix(skin, hex("#c0705a"), 0.4), 8),
        Place::at([0.0, head_y - 0.05, -0.282]),
    );
    let arc: Vec<V3> = (0..=8)
        .map(|i| {
            let a = std::f32::consts::PI * (0.2 + 0.6 * i as f32 / 8.0);
            [a.cos() * 0.035, head_y - 0.1 - a.sin() * 0.02, -0.268]
        })
        .collect();
    head.add(
        &Mesh::tube(&arc, |_| 0.007, |_| hex("#8a3a4a"), 5),
        Place::at([0.0; 3]),
    );
    // Hair: a full cap, a fringe of locks, then the style.
    head.add(
        &Mesh::ellipsoid([0.315, 0.24, 0.31], hair, 22),
        Place::at([0.0, head_y + 0.1, 0.03]),
    );
    for k in 0..5 {
        let x = -0.18 + k as f32 * 0.09;
        head.add(
            &Mesh::ellipsoid([0.075, 0.1, 0.05], hair, 12),
            Place::at([x, head_y + 0.12, -0.22]).rot([25.0, 0.0, x * 60.0]),
        );
    }
    for side in [-1.0f32, 1.0] {
        head.add(
            &Mesh::ellipsoid([0.06, 0.12, 0.08], hair, 12),
            Place::at([side * 0.27, head_y + 0.02, -0.08]),
        );
    }
    match look.hair_style {
        1 => {
            head.add(
                &Mesh::ellipsoid([0.3, 0.32, 0.14], hair, 18),
                Place::at([0.0, head_y - 0.12, 0.16]),
            );
            for side in [-1.0f32, 1.0] {
                head.add(
                    &Mesh::ellipsoid([0.07, 0.2, 0.08], hair, 12),
                    Place::at([side * 0.25, head_y - 0.15, 0.02]),
                );
            }
        }
        2 => {
            head.add(
                &Mesh::sphere(0.12, hair, 14),
                Place::at([0.0, head_y + 0.33, 0.1]),
            );
            head.add(
                &Mesh::ellipsoid([0.1, 0.03, 0.1], scarf, 12),
                Place::at([0.0, head_y + 0.25, 0.08]),
            );
        }
        _ => {
            for (x, tilt) in [(-0.08f32, -20.0f32), (0.05, 15.0)] {
                head.add(
                    &Mesh::cone(0.06, 0.14, hair, hair, 8),
                    Place::at([x, head_y + 0.3, 0.02]).rot([0.0, 0.0, tilt]),
                );
            }
        }
    }
    // A fern sprout: the koru, in the hair.
    head.add(
        &Mesh::ellipsoid([0.04, 0.08, 0.014], hex("#5fd38d"), 10),
        Place::at([0.16, head_y + 0.32, -0.02]).rot([0.0, 0.0, -25.0]),
    );
    head.add(
        &Mesh::ellipsoid([0.034, 0.06, 0.014], hex("#2f9d63"), 10),
        Place::at([0.22, head_y + 0.29, -0.02]).rot([0.0, 0.0, -60.0]),
    );
    body.add(&head, Place::at([0.0; 3]));
    parts.insert(
        0,
        Part::moving("body", [0.0, 0.0, 0.0], body, Anim::Breathe, 0.0, 1.0),
    );
    // The same drawn eyes as the creatures, their iris the colour of the hair.
    eyes(
        &mut parts,
        head_y - 0.005,
        0.11,
        -0.255,
        0.062,
        false,
        iris_of(mix(hair, hex("#4a6fa8"), 0.3)),
    );
    // Stubby arms with mittens, swinging against the legs.
    for side in [-1.0f32, 1.0] {
        let shoulder = [side * 0.19, 0.6, 0.0];
        let mut arm = Mesh::default();
        arm.add(
            &Mesh::ellipsoid([0.06, 0.13, 0.06], shirt, 12),
            Place::at([side * 0.22, 0.5, 0.0]).rot([0.0, 0.0, side * 12.0]),
        );
        arm.add(
            &Mesh::sphere(0.06, mix(skin, hex("#ffffff"), 0.1), 12),
            Place::at([side * 0.245, 0.38, -0.01]),
        );
        parts.push(Part::moving(
            if side < 0.0 { "arm_l" } else { "arm_r" },
            shoulder,
            arm,
            swing,
            0.0,
            -side * 0.8,
        ));
    }
    parts.push(Part::fixed(
        "shadow",
        Mesh::default().with(
            &Mesh::disc(0.3, glow(hex("#0d2a22")), 16),
            Place::at([0.0, 0.01, 0.0]),
        ),
    ));
    // Soft volume, as for the creatures.
    let parts = parts
        .into_iter()
        .map(|mut p| {
            for i in 0..p.mesh.positions.len() {
                let y = p.mesh.positions[i][1] + p.pivot[1];
                let k = 0.8 + 0.3 * (y / 1.3).clamp(0.0, 1.0);
                let c = &mut p.mesh.colors[i];
                if c[3] > 0.0 {
                    c[0] = (c[0] * k).min(1.0);
                    c[1] = (c[1] * k).min(1.0);
                    c[2] = (c[2] * k).min(1.0);
                }
            }
            p
        })
        .collect();
    Model {
        parts,
        environment: None,
    }
}

/// Each stage is a little bigger. Every part gets volume: lighter on top, darker
/// underneath, like a painted figure.
fn finish(parts: Vec<Part>, stage: u8, _species: SpeciesId) -> Model {
    let s = 1.0 + 0.12 * f32::from(stage);
    let parts: Vec<Part> = parts
        .into_iter()
        .map(|mut p| {
            for i in 0..p.mesh.positions.len() {
                let y = p.mesh.positions[i][1] + p.pivot[1];
                let k = 0.72 + 0.4 * (y / 1.05).clamp(0.0, 1.0);
                let c = &mut p.mesh.colors[i];
                if c[3] > 0.0 {
                    c[0] = (c[0] * k).min(1.0);
                    c[1] = (c[1] * k).min(1.0);
                    c[2] = (c[2] * k).min(1.0);
                }
            }
            p
        })
        .collect();
    let parts = parts
        .into_iter()
        .map(|mut p| {
            let mut mesh = Mesh::default();
            mesh.add(&p.mesh, Place::at([0.0; 3]).uniform(s));
            p.mesh = mesh;
            p.pivot = [p.pivot[0] * s, p.pivot[1] * s, p.pivot[2] * s];
            p
        })
        .collect();
    Model {
        parts,
        environment: None,
    }
}

/// The small models of effects: a heart and a sparkle.
pub fn particle(name: &str) -> Option<Model> {
    let mesh = match name {
        "heart" => {
            let red = glow(hex("#ff6b8b"));
            Mesh::default()
                .with(&Mesh::sphere(0.06, red, 10), Place::at([-0.045, 0.03, 0.0]))
                .with(&Mesh::sphere(0.06, red, 10), Place::at([0.045, 0.03, 0.0]))
                .with(
                    &Mesh::cone(0.085, 0.12, red, red, 10),
                    Place::at([0.0, 0.03, 0.0]).rot([180.0, 0.0, 0.0]),
                )
        }
        "sparkle" => {
            let gold = glow(hex("#ffe08a"));
            let mut m = Mesh::default();
            for e in [
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 90.0],
                [0.0, 0.0, 180.0],
                [0.0, 0.0, 270.0],
            ] {
                m.add(
                    &Mesh::cone(0.025, 0.12, gold, glow(hex("#ffffff")), 5),
                    Place::at([0.0; 3]).rot(e),
                );
            }
            m
        }
        _ => {
            // The projectiles of attacks: `leaf`, `drop`, `spark`, `pebble`, `orb`, `gust`,
            // `star`, which spin while they fly; with `:burst`, the same rising and fading.
            let (kind, burst) = match name.split_once(':') {
                Some((k, "burst")) => (k, true),
                Some(_) => return None,
                None => (name, false),
            };
            let mesh = projectile(kind)?;
            let (anim, amount) = if burst {
                (Anim::Rise, 0.7)
            } else {
                (Anim::Spin, 30.0)
            };
            return Some(Model {
                parts: vec![Part::moving(
                    "projectile",
                    [0.0; 3],
                    mesh,
                    anim,
                    0.0,
                    amount,
                )],
                environment: None,
            });
        }
    };
    Some(Model {
        parts: vec![Part::moving(
            if name == "heart" { "heart" } else { "sparkle" },
            [0.0; 3],
            mesh,
            Anim::Rise,
            0.0,
            1.0,
        )],
        environment: None,
    })
}

/// The projectile of an element's attacks.
fn projectile(kind: &str) -> Option<Mesh> {
    let mut m = Mesh::default();
    match kind {
        "leaf" => {
            for (i, a) in [0.0f32, 120.0, 240.0].iter().enumerate() {
                let c = if i == 1 {
                    hex("#9af5ba")
                } else {
                    hex("#4fcf8a")
                };
                m.add(
                    &Mesh::ellipsoid([0.12, 0.045, 0.02], c, 8),
                    Place::at([0.0; 3]).rot([0.0, *a, 30.0]),
                );
            }
        }
        "drop" => {
            let c = glow(hex("#7cc7ff"));
            m.add(&Mesh::sphere(0.09, c, 10), Place::at([0.0; 3]));
            m.add(
                &Mesh::cone(0.075, 0.14, c, glow(hex("#d4ecff")), 8),
                Place::at([0.0, 0.04, 0.0]),
            );
            m.add(
                &Mesh::sphere(0.04, glow(hex("#ffffff")), 6),
                Place::at([0.03, 0.03, -0.06]),
            );
        }
        "spark" => {
            for e in [[0.0, 0.0, 0.0], [90.0, 0.0, 0.0], [0.0, 0.0, 90.0]] {
                m.add(
                    &Mesh::cone(0.05, 0.2, glow(hex("#ff7a3a")), glow(hex("#ffe08a")), 6),
                    Place::at([0.0, -0.1, 0.0]).rot(e),
                );
            }
            m.add(
                &Mesh::sphere(0.07, glow(hex("#fff3bf")), 8),
                Place::at([0.0; 3]),
            );
        }
        "pebble" => {
            m.add(
                &Mesh::ellipsoid([0.11, 0.08, 0.1], hex("#8a95a5"), 5).faceted(),
                Place::at([0.0; 3]),
            );
            m.add(
                &Mesh::ellipsoid([0.06, 0.05, 0.06], hex("#b8c2cf"), 4).faceted(),
                Place::at([0.1, 0.05, 0.0]),
            );
        }
        "orb" => {
            m.add(
                &Mesh::sphere(0.1, glow(hex("#fff3a8")), 12),
                Place::at([0.0; 3]),
            );
            for a in [0.0f32, 90.0] {
                m.add(
                    &Mesh::ellipsoid([0.2, 0.015, 0.015], glow(hex("#ffffff")), 6),
                    Place::at([0.0; 3]).rot([0.0, a, 45.0]),
                );
            }
        }
        "gust" => {
            let path: Vec<V3> = (0..=24)
                .map(|i| {
                    let t = i as f32 / 24.0;
                    let a = t * std::f32::consts::TAU * 1.3;
                    [
                        a.cos() * 0.15 * (1.0 - t * 0.5),
                        t * 0.12 - 0.06,
                        a.sin() * 0.15 * (1.0 - t * 0.5),
                    ]
                })
                .collect();
            m.add(
                &Mesh::tube(
                    &path,
                    |t| 0.025 * (1.0 - t * 0.5),
                    |_| glow(hex("#f4f8ff")),
                    5,
                ),
                Place::at([0.0; 3]),
            );
        }
        "star" => {
            for z in [0.0f32, 72.0, 144.0, 216.0, 288.0] {
                m.add(
                    &Mesh::cone(0.035, 0.14, glow(hex("#ffffff")), glow(hex("#ffe08a")), 5),
                    Place::at([0.0; 3]).rot([0.0, 0.0, z]),
                );
            }
        }
        _ => return None,
    }
    Some(m)
}

/// The projectile of a move: by its element; `star` for moves without one.
pub fn projectile_of(element: Option<koru_core::Element>) -> &'static str {
    use koru_core::Element::*;
    match element {
        Some(Plant) => "leaf",
        Some(Water) => "drop",
        Some(Fire) => "spark",
        Some(Stone) => "pebble",
        Some(Light) => "orb",
        Some(Air) => "gust",
        None => "star",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_creature_has_a_body_eyes_and_a_reasonable_size() {
        for species in SpeciesId::ALL {
            for stage in 0..3 {
                let m = creature(species, stage);
                assert!(m.parts.iter().any(|p| p.name == "body"), "{species:?}");
                assert!(
                    m.parts.iter().any(|p| p.name.starts_with("eye")),
                    "{species:?}"
                );
                let v = m.vertex_count();
                assert!(
                    (300..20_000).contains(&v),
                    "{species:?} {stage}: {v} vertices"
                );
                for p in &m.parts {
                    assert_eq!(p.mesh.positions.len(), p.mesh.normals.len());
                    assert_eq!(p.mesh.indices.len() % 3, 0);
                    assert!(
                        p.mesh
                            .indices
                            .iter()
                            .all(|i| (*i as usize) < p.mesh.positions.len())
                    );
                    assert!(p.mesh.positions.iter().flatten().all(|v| v.is_finite()));
                }
            }
        }
        assert!(particle("heart").is_some() && particle("nope").is_none());
        for kind in ["leaf", "drop", "spark", "pebble", "orb", "gust", "star"] {
            assert!(particle(kind).is_some(), "{kind}");
            assert!(particle(&format!("{kind}:burst")).is_some(), "{kind}");
        }
        assert!(particle("leaf:nope").is_none());
    }
}
