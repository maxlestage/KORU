//! What the player rides: a horse, a bike, a motorbike, a quad. Each stands on the
//! origin facing −Z, its seat where the character sits (see [`seat`]), its handlebars or
//! reins where the hands of the seated pose are.

use koru_core::data::Mount;

use crate::anim::Anim;
use crate::mesh::{Mesh, Place, Rgba, V3, hex};
use crate::model::{Model, Part};
use crate::village::cuboid;

/// Where the seated character's seat is, in its own pose (`people::Pose::Ride`): its
/// height above its feet and how far behind its origin.
const RIDER_SEAT: [f32; 2] = [0.44, 0.26];

/// Where the seat of a mount is: its height and how far back (+Z).
pub fn seat(mount: Mount) -> [f32; 2] {
    match mount {
        Mount::Horse => [1.42, 0.12],
        Mount::Bike => [0.95, 0.25],
        Mount::Motorbike => [0.92, 0.28],
        Mount::Quad => [0.98, 0.2],
    }
}

/// Where the character stands, from the origin of its mount (before turning it): its
/// seat on the seat.
pub fn rider(mount: Mount) -> V3 {
    let [h, z] = seat(mount);
    [0.0, h - RIDER_SEAT[0], z - RIDER_SEAT[1]]
}

/// A mount by the name in its key (`horse`, `bike`, `motorbike`, `quad`).
pub fn parse(key: &str) -> Option<Mount> {
    Mount::ALL.into_iter().find(|m| m.key() == key)
}

/// Where the hands are on a mount: the handlebars, the reins.
fn hands(mount: Mount) -> V3 {
    let [h, z] = seat(mount);
    [0.0, h + 0.5, z - 0.38]
}

fn tube(m: &mut Mesh, path: &[V3], r: f32, color: Rgba) {
    m.add(&Mesh::tube(path, |_| r, |_| color, 8), Place::at([0.0; 3]));
}

/// A wheel standing in the plane of travel: a tyre, a rim and a hub.
fn wheel(m: &mut Mesh, at: V3, radius: f32, width: f32, rim: Rgba) {
    let ring = |r: f32| -> Vec<V3> {
        (0..=24)
            .map(|i| {
                let a = i as f32 / 24.0 * std::f32::consts::TAU;
                [at[0], at[1] + a.cos() * r, at[2] + a.sin() * r]
            })
            .collect()
    };
    let tyre = hex("#262a30");
    m.add(
        &Mesh::tube(&ring(radius - width), |_| width, |_| tyre, 8),
        Place::at([0.0; 3]),
    );
    m.add(
        &Mesh::tube(&ring(radius * 0.62), |_| width * 0.35, |_| rim, 6),
        Place::at([0.0; 3]),
    );
    m.add(
        &Mesh::ellipsoid([width * 1.3, radius * 0.22, radius * 0.22], rim, 10),
        Place::at(at),
    );
}

/// Handlebars across, at the hands, held up by a stem from `from`.
fn handlebars(m: &mut Mesh, mount: Mount, from: V3, color: Rgba) {
    let h = hands(mount);
    tube(m, &[from, [0.0, h[1] - 0.04, h[2] - 0.04]], 0.03, color);
    tube(
        m,
        &[
            [-0.3, h[1] + 0.02, h[2] + 0.06],
            [-0.14, h[1], h[2] - 0.02],
            [0.14, h[1], h[2] - 0.02],
            [0.3, h[1] + 0.02, h[2] + 0.06],
        ],
        0.024,
        color,
    );
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::ellipsoid([0.06, 0.035, 0.035], hex("#262a30"), 8),
            Place::at([side * 0.28, h[1] + 0.02, h[2] + 0.05]),
        );
    }
}

/// The model of a mount.
pub fn model(mount: Mount) -> Model {
    match mount {
        Mount::Horse => horse(),
        Mount::Bike => bike(),
        Mount::Motorbike => motorbike(),
        Mount::Quad => quad(),
    }
}

fn horse() -> Model {
    let coat = hex("#9a6440");
    let dark = hex("#3b2a20");
    let light = hex("#f2e6d6");
    let mut body = Mesh::default();
    body.add(
        &Mesh::ellipsoid([0.3, 0.34, 0.72], coat, 24),
        Place::at([0.0, 1.06, 0.12]),
    );
    // The neck up and forward, the head pointing down its nose.
    let neck = [[0.0, 1.2, -0.45], [0.0, 1.55, -0.7], [0.0, 1.78, -0.86]];
    body.add(
        &Mesh::tube(&neck, |t| 0.19 - t * 0.06, |_| coat, 12),
        Place::at([0.0; 3]),
    );
    let head = [0.0, 1.78, -0.98];
    body.add(
        &Mesh::ellipsoid([0.13, 0.14, 0.3], coat, 16),
        Place::at(head).rot([35.0, 0.0, 0.0]),
    );
    body.add(
        &Mesh::ellipsoid([0.11, 0.1, 0.12], light, 12),
        Place::at([0.0, 1.62, -1.18]),
    );
    for side in [-1.0f32, 1.0] {
        body.add(
            &Mesh::cone(0.04, 0.12, coat, dark, 6),
            Place::at([side * 0.07, 1.9, -0.86]).rot([-10.0, 0.0, side * -12.0]),
        );
        body.add(
            &Mesh::sphere(0.03, hex("#1b2430"), 8),
            Place::at([side * 0.11, 1.82, -1.02]),
        );
    }
    // The mane along the neck, a blaze on the face.
    for k in 0..7 {
        let t = k as f32 / 6.0;
        body.add(
            &Mesh::ellipsoid([0.05, 0.09, 0.06], dark, 8),
            Place::at([0.0, 1.32 + t * 0.58, -0.4 - t * 0.48]),
        );
    }
    // The saddle and its blanket, and the reins to the hands.
    let [h, z] = seat(Mount::Horse);
    body.add(
        &Mesh::ellipsoid([0.33, 0.06, 0.32], hex("#3f7fbf"), 16),
        Place::at([0.0, h - 0.06, z]),
    );
    body.add(
        &Mesh::ellipsoid([0.22, 0.05, 0.24], hex("#6b3a22"), 14),
        Place::at([0.0, h - 0.02, z]),
    );
    let hand = hands(Mount::Horse);
    for side in [-1.0f32, 1.0] {
        tube(
            &mut body,
            &[
                [side * 0.12, 1.66, -1.12],
                [side * 0.16, hand[1] - 0.2, hand[2] - 0.2],
                [side * 0.12, hand[1], hand[2]],
            ],
            0.012,
            dark,
        );
        // Stirrups by the feet.
        tube(
            &mut body,
            &[[side * 0.3, h - 0.1, z], [side * 0.34, h - 0.55, z - 0.1]],
            0.012,
            dark,
        );
    }
    let mut parts = vec![Part::moving(
        "body",
        [0.0; 3],
        body,
        Anim::Breathe,
        0.0,
        1.0,
    )];
    // Four legs that swing two by two as it goes; the tail.
    for (name, x, z, amount) in [
        ("leg_fl", -0.17f32, -0.42f32, 1.0f32),
        ("leg_fr", 0.17, -0.42, -1.0),
        ("leg_bl", -0.17, 0.62, -1.0),
        ("leg_br", 0.17, 0.62, 1.0),
    ] {
        let hip = [x, 1.0, z];
        let mut leg = Mesh::default();
        leg.add(
            &Mesh::tube(
                &[hip, [x, 0.55, z + 0.02], [x, 0.1, z]],
                |t| 0.09 - t * 0.04,
                |_| coat,
                10,
            ),
            Place::at([0.0; 3]),
        );
        leg.add(
            &Mesh::frustum(0.065, 0.055, 0.1, dark, dark, 10),
            Place::at([x, 0.0, z]),
        );
        parts.push(Part::moving(name, hip, leg, Anim::Walk, 0.0, amount));
    }
    let root = [0.0, 1.25, 0.82];
    let tail = Mesh::tube(
        &[root, [0.0, 1.05, 1.02], [0.0, 0.7, 1.08]],
        |t| 0.06 + t * 0.06,
        |_| dark,
        10,
    );
    parts.push(Part::moving("tail", root, tail, Anim::Wag, 0.0, 1.0));
    shadow(&mut parts, [0.45, 0.9]);
    Model {
        parts,
        environment: None,
    }
}

fn bike() -> Model {
    let paint = hex("#2fb3a3");
    let metal = hex("#c8d0d8");
    let mut m = Mesh::default();
    let (front, back, r) = ([0.0, 0.34, -0.55], [0.0, 0.34, 0.55], 0.34);
    wheel(&mut m, front, r, 0.035, metal);
    wheel(&mut m, back, r, 0.035, metal);
    let [h, z] = seat(Mount::Bike);
    let crank = [0.0, 0.32, 0.05];
    let post = [0.0, h - 0.08, z];
    let head = [0.0, 0.88, -0.38];
    for path in [
        [back, post],
        [post, crank],
        [crank, back],
        [crank, head],
        [[0.0, h - 0.16, z - 0.02], head],
    ] {
        tube(&mut m, &path, 0.028, paint);
    }
    tube(&mut m, &[head, front], 0.024, metal);
    m.add(
        &Mesh::ellipsoid([0.08, 0.04, 0.15], hex("#262a30"), 10),
        Place::at([0.0, h - 0.04, z + 0.02]),
    );
    // Pedals, a basket in front, a mudguard behind.
    for side in [-1.0f32, 1.0] {
        m.add(
            &cuboid(0.1, 0.02, 0.06, hex("#262a30")),
            Place::at([side * 0.12, crank[1] - side * 0.08, crank[2]]),
        );
    }
    m.add(
        &cuboid(0.3, 0.18, 0.2, hex("#d9b27a")),
        Place::at([0.0, 0.92, -0.58]),
    );
    handlebars(&mut m, Mount::Bike, head, metal);
    let mut parts = vec![Part::fixed("body", m)];
    shadow(&mut parts, [0.25, 0.8]);
    Model {
        parts,
        environment: None,
    }
}

fn motorbike() -> Model {
    let paint = hex("#e0453a");
    let metal = hex("#c8d0d8");
    let dark = hex("#30343a");
    let mut m = Mesh::default();
    let (front, back, r) = ([0.0, 0.36, -0.66], [0.0, 0.36, 0.62], 0.36);
    wheel(&mut m, front, r, 0.075, metal);
    wheel(&mut m, back, r, 0.08, metal);
    let [h, z] = seat(Mount::Motorbike);
    // The engine, the tank, the seat, the mudguards.
    m.add(&cuboid(0.3, 0.3, 0.42, dark), Place::at([0.0, 0.3, 0.0]));
    for k in 0..3 {
        m.add(
            &cuboid(0.34, 0.03, 0.36, metal),
            Place::at([0.0, 0.36 + k as f32 * 0.08, 0.0]),
        );
    }
    m.add(
        &Mesh::ellipsoid([0.2, 0.14, 0.3], paint, 18),
        Place::at([0.0, 0.84, -0.18]),
    );
    m.add(
        &Mesh::ellipsoid([0.17, 0.07, 0.34], hex("#262a30"), 14),
        Place::at([0.0, h - 0.04, z + 0.05]),
    );
    m.add(
        &Mesh::ellipsoid([0.12, 0.08, 0.32], paint, 12),
        Place::at([0.0, 0.7, 0.62]).rot([-15.0, 0.0, 0.0]),
    );
    m.add(
        &Mesh::ellipsoid([0.1, 0.05, 0.24], paint, 12),
        Place::at([0.0, 0.76, -0.7]),
    );
    let head = [0.0, 0.92, -0.44];
    for side in [-1.0f32, 1.0] {
        tube(
            &mut m,
            &[
                [side * 0.08, head[1], head[2]],
                [side * 0.08, front[1], front[2]],
            ],
            0.035,
            metal,
        );
    }
    tube(&mut m, &[[0.0, 0.62, -0.1], head], 0.05, paint);
    // A headlight, glowing; the exhaust.
    m.add(
        &Mesh::sphere(0.09, crate::mesh::glow(hex("#fff3c4")), 12),
        Place::at([0.0, 1.0, -0.56]),
    );
    tube(
        &mut m,
        &[[0.18, 0.3, -0.05], [0.2, 0.36, 0.45], [0.2, 0.46, 0.82]],
        0.045,
        metal,
    );
    handlebars(&mut m, Mount::Motorbike, head, metal);
    let mut parts = vec![Part::fixed("body", m)];
    shadow(&mut parts, [0.3, 0.95]);
    Model {
        parts,
        environment: None,
    }
}

fn quad() -> Model {
    let paint = hex("#f0a030");
    let metal = hex("#c8d0d8");
    let dark = hex("#30343a");
    let mut m = Mesh::default();
    for x in [-0.42f32, 0.42] {
        for z in [-0.55f32, 0.55] {
            // Fat tyres: three wheels side by side.
            for dx in [-0.06f32, 0.0, 0.06] {
                wheel(&mut m, [x + dx * x.signum(), 0.3, z], 0.3, 0.07, metal);
            }
            // The mudguard over each.
            m.add(
                &Mesh::ellipsoid([0.18, 0.05, 0.3], paint, 12),
                Place::at([x, 0.62, z]),
            );
        }
    }
    m.add(&cuboid(0.62, 0.22, 1.3, dark), Place::at([0.0, 0.3, 0.0]));
    m.add(
        &Mesh::ellipsoid([0.36, 0.2, 0.62], paint, 18),
        Place::at([0.0, 0.66, 0.0]),
    );
    let [h, z] = seat(Mount::Quad);
    m.add(
        &Mesh::ellipsoid([0.2, 0.07, 0.3], hex("#262a30"), 14),
        Place::at([0.0, h - 0.04, z]),
    );
    // Racks in front and behind, and two headlights.
    for (y, zz) in [(0.8, -0.62), (0.78, 0.62)] {
        m.add(&cuboid(0.6, 0.03, 0.22, metal), Place::at([0.0, y, zz]));
    }
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::sphere(0.06, crate::mesh::glow(hex("#fff3c4")), 10),
            Place::at([side * 0.16, 0.7, -0.6]),
        );
    }
    let stem = [0.0, 0.84, -0.32];
    handlebars(&mut m, Mount::Quad, stem, metal);
    let mut parts = vec![Part::fixed("body", m)];
    shadow(&mut parts, [0.65, 0.95]);
    Model {
        parts,
        environment: None,
    }
}

/// A soft shadow under it, `[half width, half length]`.
fn shadow(parts: &mut Vec<Part>, size: [f32; 2]) {
    parts.push(Part::fixed(
        "shadow",
        Mesh::default().with(
            &Mesh::disc(1.0, crate::mesh::glow(hex("#0d2a22")), 24),
            Place::at([0.0, 0.01, 0.0]).scale([size[0], 1.0, size[1]]),
        ),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mount_has_a_model_and_a_seat_for_the_rider() {
        for m in Mount::ALL {
            assert_eq!(parse(m.key()), Some(m));
            let model = model(m);
            assert!(model.parts.iter().any(|p| p.name == "body"));
            let top = model
                .parts
                .iter()
                .flat_map(|p| p.mesh.positions.iter().map(move |v| v[1] + p.pivot[1]))
                .fold(0.0f32, f32::max);
            // The handlebars or the horse's head stand above the seat.
            assert!(top > seat(m)[0], "{m:?}");
            assert!(rider(m)[1] > 0.4, "{m:?}");
        }
    }
}
