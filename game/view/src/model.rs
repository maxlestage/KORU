//! Models: a few parts, each a mesh around its pivot with its own motion. The creatures
//! here, the places in [`crate::world`].

use koru_core::SpeciesId;
use serde::Serialize;

use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, glow, hex, koru_path, mix, normalize, rotate};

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

/// A point on the head (an ellipsoid of radii `r` around `c`), `lift` above its surface:
/// `theta` from the top, `phi` from the front (−Z) towards the right (+X).
fn on_head(c: V3, r: V3, theta: f32, phi: f32, lift: f32) -> V3 {
    let d = [
        theta.sin() * phi.sin(),
        theta.cos(),
        -theta.sin() * phi.cos(),
    ];
    [
        c[0] + d[0] * (r[0] + lift),
        c[1] + d[1] * (r[1] + lift),
        c[2] + d[2] * (r[2] + lift),
    ]
}

/// A lock of hair lying on the head, from near the crown to a soft point, then falling
/// `fall` straight down (long hair).
#[allow(clippy::too_many_arguments)]
fn lock(
    c: V3,
    r: V3,
    from: (f32, f32),
    to: (f32, f32),
    width: f32,
    fall: f32,
    hair: Rgba,
    mesh: &mut Mesh,
) {
    let steps = 12;
    let mut path: Vec<V3> = (0..=steps)
        .map(|k| {
            let t = k as f32 / steps as f32;
            let w = width * (1.0 - t * 0.85);
            on_head(
                c,
                r,
                from.0 + (to.0 - from.0) * t,
                from.1 + (to.1 - from.1) * t,
                w * 0.55,
            )
        })
        .collect();
    if fall > 0.0 {
        let last = path[steps];
        let out = normalize([last[0] - c[0], 0.0, last[2] - c[2]]);
        for k in 1..=6 {
            let f = k as f32 / 6.0;
            path.push([
                last[0] + out[0] * 0.03 * f,
                last[1] - fall * f,
                last[2] + out[2] * 0.03 * f,
            ]);
        }
    }
    let n = path.len() as f32;
    let head = (steps as f32 + 1.0) / n;
    mesh.add(
        &Mesh::tube(
            &path,
            |t| {
                if t < 0.05 {
                    width * 0.6
                } else if fall > 0.0 {
                    width * (1.0 - t).powf(0.35).max(0.08)
                } else {
                    width * (1.0 - t).powf(0.7).max(0.06)
                }
            },
            |t| {
                mix(
                    mix(hair, hex("#000000"), 0.08 * (1.0 - t / head).max(0.0)),
                    hex("#ffffff"),
                    0.06 * t,
                )
            },
            8,
        ),
        Place::at([0.0; 3]),
    );
}

/// The player's character: a young explorer drawn like the creatures, round and soft: a
/// big head with large shining eyes, lashes and brows, rosy cheeks and a small smile;
/// hair made of tapered locks (short with a curl on top, long to the shoulders, or a
/// bun), a fern sprout; a short jacket with a scarf, stubby arms and legs, round boots,
/// and on the back (what the camera sees most) a backpack with a flap, pockets and a
/// rolled blanket. About 1.25 m tall, facing −Z. `walking`: legs and arms swing.
pub fn avatar(look: Look, walking: bool) -> Model {
    let skins = ["#ffe6d5", "#f7cfae", "#dfa57a", "#a96d45", "#6f4329"];
    let hairs = ["#8a5232", "#2e2638", "#f4cf6e", "#e0703e", "#5d9cf0"];
    let irises = ["#2fa89a", "#a8682a", "#3f8fe0", "#4aa04a", "#8a6ae0"];
    let outfits = [
        ("#4fb878", "#2c5e48", "#f2d36b"),
        ("#4f8fe0", "#2c4478", "#f59a4a"),
        ("#f3954a", "#7a4a30", "#5fc0d8"),
        ("#9c84e6", "#3e3470", "#ffd45c"),
    ];
    let skin = hex(skins[usize::from(look.skin.min(4))]);
    let hair = hex(hairs[usize::from(look.hair.min(4))]);
    let iris = hex(irises[usize::from(look.hair.min(4))]);
    let (jacket, pants, trim) = outfits[usize::from(look.outfit.min(3))];
    let (jacket, pants, trim) = (hex(jacket), hex(pants), hex(trim));
    let boots = hex("#7a4a2c");
    let scarf = hex("#e8585a");
    let pack = hex("#c98a4e");
    let dark = hex("#2b1d2e");
    let swing = if walking { Anim::Walk } else { Anim::None };
    let mut parts = Vec::new();

    // Short legs and round boots with a light cuff, swinging from the hips.
    for side in [-1.0f32, 1.0] {
        let x = side * 0.085;
        let mut leg = Mesh::default();
        leg.add(
            &Mesh::ellipsoid([0.07, 0.12, 0.07], pants, 14),
            Place::at([x, 0.2, 0.0]),
        );
        leg.add(
            &Mesh::ellipsoid([0.08, 0.065, 0.11], boots, 16),
            Place::at([x, 0.065, -0.025]),
        );
        leg.add(
            &Mesh::ellipsoid([0.082, 0.022, 0.112], mix(boots, dark, 0.5), 16),
            Place::at([x, 0.018, -0.025]),
        );
        leg.add(
            &Mesh::ellipsoid([0.08, 0.026, 0.08], mix(boots, hex("#fff3dc"), 0.7), 14),
            Place::at([x, 0.12, 0.0]),
        );
        parts.push(Part::moving(
            if side < 0.0 { "leg_l" } else { "leg_r" },
            [x, 0.3, 0.0],
            leg,
            swing,
            0.0,
            side,
        ));
    }

    // The body: a short jacket with a trimmed hem and buttons, a scarf knotted aside.
    let mut body = Mesh::default();
    body.add(
        &Mesh::ellipsoid([0.175, 0.19, 0.145], jacket, 22),
        Place::at([0.0, 0.46, 0.0]),
    );
    body.add(
        &Mesh::ellipsoid([0.19, 0.055, 0.158], mix(jacket, pants, 0.2), 20),
        Place::at([0.0, 0.32, 0.0]),
    );
    body.add(
        &Mesh::ellipsoid([0.192, 0.02, 0.16], trim, 20),
        Place::at([0.0, 0.29, 0.0]),
    );
    for y in [0.47f32, 0.39] {
        body.add(
            &Mesh::sphere(0.016, trim, 8),
            Place::at([0.0, y, -0.148 + (0.47 - y) * 0.06]),
        );
    }
    let ring: Vec<V3> = (0..=20)
        .map(|k| {
            let a = std::f32::consts::TAU * k as f32 / 20.0;
            [a.sin() * 0.115, 0.625, -a.cos() * 0.1]
        })
        .collect();
    body.add(
        &Mesh::tube(&ring, |_| 0.042, |_| scarf, 10),
        Place::at([0.0; 3]),
    );
    body.add(
        &Mesh::sphere(0.04, mix(scarf, dark, 0.1), 10),
        Place::at([0.075, 0.6, -0.1]),
    );
    for (dx, tilt) in [(0.06f32, 10.0f32), (0.095, -16.0)] {
        body.add(
            &Mesh::ellipsoid([0.026, 0.055, 0.016], scarf, 10),
            Place::at([dx, 0.55, -0.125]).rot([12.0, 0.0, tilt]),
        );
    }
    // The backpack: a body, a flap with a buckle, side pockets, a blanket rolled on top.
    body.add(
        &Mesh::ellipsoid([0.155, 0.17, 0.095], pack, 20),
        Place::at([0.0, 0.46, 0.17]),
    );
    body.add(
        &Mesh::ellipsoid([0.158, 0.085, 0.1], mix(pack, dark, 0.22), 18),
        Place::at([0.0, 0.565, 0.175]),
    );
    body.add(
        &Mesh::ellipsoid([0.03, 0.025, 0.012], hex("#ffd45c"), 8),
        Place::at([0.0, 0.5, 0.272]),
    );
    body.add(
        &Mesh::ellipsoid([0.1, 0.06, 0.03], mix(pack, hex("#ffffff"), 0.12), 14),
        Place::at([0.0, 0.38, 0.255]),
    );
    for side in [-1.0f32, 1.0] {
        body.add(
            &Mesh::ellipsoid([0.04, 0.075, 0.06], mix(pack, dark, 0.12), 12),
            Place::at([side * 0.155, 0.42, 0.18]),
        );
        body.add(
            &Mesh::ellipsoid([0.032, 0.03, 0.15], mix(pack, dark, 0.3), 8),
            Place::at([side * 0.11, 0.61, 0.04]),
        );
    }
    body.add(
        &Mesh::frustum(0.055, 0.055, 0.36, hex("#4f8fd0"), hex("#7ab0e6"), 14),
        Place::at([-0.18, 0.68, 0.17]).rot([0.0, 0.0, -90.0]),
    );
    for x in [-0.1f32, 0.1] {
        body.add(
            &Mesh::ellipsoid([0.012, 0.06, 0.06], mix(pack, dark, 0.35), 8),
            Place::at([x, 0.68, 0.17]),
        );
    }
    parts.push(Part::moving(
        "body",
        [0.0, 0.0, 0.0],
        body,
        Anim::Breathe,
        0.0,
        0.6,
    ));

    // The head, steady so that the eyes stay on it.
    let c = [0.0f32, 0.93, 0.0];
    let r = [0.29f32, 0.27, 0.27];
    let mut head = Mesh::default();
    head.add(&Mesh::ellipsoid(r, skin, 28), Place::at(c));
    // Cheeks, a small smile and brows.
    for side in [-1.0f32, 1.0] {
        head.add(
            &Mesh::ellipsoid([0.045, 0.024, 0.012], mix(hex("#ff7f9c"), skin, 0.35), 10),
            Place::at(on_head(c, r, 1.83, side * 0.6, -0.003)).rot([0.0, side * -34.0, 0.0]),
        );
        let brow: Vec<V3> = (0..=6)
            .map(|k| {
                let t = k as f32 / 6.0;
                on_head(
                    c,
                    r,
                    1.2 - (t - 0.5).abs() * -0.0 - (0.25 - (t - 0.5).powi(2)) * 0.12,
                    side * (0.2 + t * 0.26),
                    0.004,
                )
            })
            .collect();
        head.add(
            &Mesh::tube(
                &brow,
                |t| 0.009 * (1.0 - t * 0.5),
                |_| mix(hair, dark, 0.45),
                5,
            ),
            Place::at([0.0; 3]),
        );
    }
    let smile: Vec<V3> = (0..=8)
        .map(|k| {
            let t = k as f32 / 8.0;
            let dip = (std::f32::consts::PI * t).sin() * 0.05;
            on_head(c, r, 1.98 + dip, (t - 0.5) * 0.2, 0.002)
        })
        .collect();
    head.add(
        &Mesh::tube(&smile, |_| 0.0075, |_| hex("#8a2f44"), 5),
        Place::at([0.0; 3]),
    );
    // Hair: a cap over the top and back, then locks: a fringe, the sides, the back.
    head.add(
        &Mesh::ellipsoid([0.302, 0.262, 0.288], mul_rgb(hair, 0.96), 24),
        Place::at([0.0, c[1] + 0.06, 0.05]),
    );
    let long = look.hair_style == 1;
    for (k, phi) in [-0.78f32, -0.52, -0.26, 0.0, 0.26, 0.52, 0.78]
        .iter()
        .enumerate()
    {
        let end = [1.12f32, 1.24, 1.18, 1.3, 1.2, 1.26, 1.1][k];
        lock(
            c,
            r,
            (0.25, phi * 0.3),
            (end, phi + 0.12),
            0.07,
            0.0,
            hair,
            &mut head,
        );
    }
    for side in [-1.0f32, 1.0] {
        for (phi, end) in [(1.0f32, 1.88f32), (1.25, 1.98), (1.5, 1.93), (1.75, 2.0)] {
            let fall = if long { 0.24 } else { 0.0 };
            lock(
                c,
                r,
                (0.35, side * phi * 0.6),
                (end, side * phi),
                0.085,
                fall,
                hair,
                &mut head,
            );
        }
        for (phi, end) in [(2.0f32, 2.3f32), (2.28, 2.42), (2.56, 2.36), (2.84, 2.45)] {
            let fall = if long { 0.12 } else { 0.0 };
            lock(
                c,
                r,
                (0.4, side * phi * 0.7),
                (end, side * phi),
                0.095,
                fall,
                hair,
                &mut head,
            );
        }
    }
    lock(
        c,
        r,
        (0.4, std::f32::consts::PI),
        (2.48, std::f32::consts::PI),
        0.1,
        if long { 0.12 } else { 0.0 },
        hair,
        &mut head,
    );
    if long {
        // Long hair: a soft curtain down the back, under the locks.
        head.add(
            &Mesh::ellipsoid([0.25, 0.2, 0.1], mul_rgb(hair, 0.94), 18),
            Place::at([0.0, c[1] - 0.2, 0.19]),
        );
    }
    match look.hair_style {
        2 => {
            // A bun tied with a ribbon.
            head.add(
                &Mesh::sphere(0.115, hair, 16),
                Place::at([0.0, c[1] + 0.3, 0.12]),
            );
            for side in [-1.0f32, 1.0] {
                head.add(
                    &Mesh::ellipsoid([0.06, 0.035, 0.02], scarf, 10),
                    Place::at([side * 0.06, c[1] + 0.23, 0.14]).rot([0.0, 0.0, side * 25.0]),
                );
            }
        }
        1 => {}
        _ => {
            // A curl standing up on top.
            let curl: Vec<V3> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    let a = t * 4.2;
                    [
                        0.02 + a.sin() * 0.05 * t,
                        c[1] + 0.27 + t * 0.12 - (1.0 - a.cos()) * 0.02 * t,
                        0.0 - a.cos() * 0.02 * t,
                    ]
                })
                .collect();
            head.add(
                &Mesh::tube(&curl, |t| 0.03 * (1.0 - t * 0.8), |_| hair, 7),
                Place::at([0.0; 3]),
            );
        }
    }
    // A fern sprout: the koru, in the hair.
    head.add(
        &Mesh::ellipsoid([0.04, 0.075, 0.014], hex("#5fd38d"), 10),
        Place::at([0.17, c[1] + 0.29, -0.04]).rot([0.0, 0.0, -28.0]),
    );
    head.add(
        &Mesh::ellipsoid([0.032, 0.058, 0.014], hex("#2f9d63"), 10),
        Place::at([0.23, c[1] + 0.25, -0.04]).rot([0.0, 0.0, -62.0]),
    );
    parts.push(Part::fixed("head", head));

    // Large eyes drawn on the face: dark, a bright iris, a pupil, two glints, lashes.
    for (side, name) in [(-1.0f32, "eye_l"), (1.0, "eye_r")] {
        let at = on_head(c, r, 1.64, side * 0.36, -0.006);
        let mut eye = Mesh::default();
        eye.add(
            &Mesh::ellipsoid([0.05, 0.066, 0.018], dark, 16),
            Place::at([0.0; 3]),
        );
        let ring = Mesh::ellipsoid([0.04, 0.046, 0.01], iris, 14).paint(|p, c| {
            let t = ((-p[1]) / 0.046).clamp(0.0, 1.0);
            mix(c, hex("#ffffff"), t * 0.4)
        });
        eye.add(&ring, Place::at([0.0, -0.014, -0.011]));
        eye.add(
            &Mesh::ellipsoid([0.019, 0.026, 0.008], hex("#120c18"), 10),
            Place::at([0.0, -0.006, -0.017]),
        );
        eye.add(
            &Mesh::ellipsoid([0.019, 0.021, 0.008], glow(hex("#ffffff")), 10),
            Place::at([-side * 0.016, 0.022, -0.021]),
        );
        eye.add(
            &Mesh::sphere(0.008, glow(hex("#ffffff")), 6),
            Place::at([side * 0.016, -0.03, -0.02]),
        );
        let lash: Vec<V3> = (0..=8)
            .map(|k| {
                let a = std::f32::consts::PI * (0.08 + 0.84 * k as f32 / 8.0);
                let x = -a.cos() * 0.054 * side;
                let flick = if side * x > 0.035 {
                    (side * x - 0.035) * 0.9
                } else {
                    0.0
                };
                [x, a.sin() * 0.066 + 0.004 + flick, -0.006]
            })
            .collect();
        eye.add(
            &Mesh::tube(
                &lash,
                |t| 0.006 + 0.005 * if side < 0.0 { 1.0 - t } else { t },
                |_| dark,
                5,
            ),
            Place::at([0.0; 3]),
        );
        let mut placed = Mesh::default();
        placed.add(&eye, Place::at(at).rot([-8.0, side * -21.0, 0.0]));
        parts.push(Part::moving(name, at, placed, Anim::Blink, 0.0, 1.0));
    }

    // Stubby arms in sleeves, with round hands, swinging against the legs.
    for side in [-1.0f32, 1.0] {
        let shoulder = [side * 0.16, 0.58, 0.0];
        let sleeve: Vec<V3> = (0..=6)
            .map(|k| {
                let t = k as f32 / 6.0;
                [side * (0.16 + t * 0.075), 0.58 - t * 0.17, -t * 0.01]
            })
            .collect();
        let mut arm = Mesh::default();
        arm.add(
            &Mesh::tube(&sleeve, |t| 0.058 - t * 0.008, |_| jacket, 12),
            Place::at([0.0; 3]),
        );
        arm.add(
            &Mesh::ellipsoid([0.054, 0.02, 0.054], trim, 12),
            Place::at([side * 0.235, 0.41, -0.01]),
        );
        arm.add(
            &Mesh::sphere(0.05, skin, 12),
            Place::at([side * 0.24, 0.37, -0.012]),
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
    // Soft volume, as for the creatures: a touch darker towards the feet.
    let parts = parts
        .into_iter()
        .map(|mut p| {
            for i in 0..p.mesh.positions.len() {
                let y = p.mesh.positions[i][1] + p.pivot[1];
                let k = 0.86 + 0.2 * (y / 1.2).clamp(0.0, 1.0);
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

/// A colour a little darker (or lighter, above 1).
fn mul_rgb(c: Rgba, k: f32) -> Rgba {
    [
        (c[0] * k).min(1.0),
        (c[1] * k).min(1.0),
        (c[2] * k).min(1.0),
        c[3],
    ]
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
