//! Sixteen more bodies: long necks, seals, snails, octopuses, rays, mushrooms, clouds,
//! caterpillars, penguins, bats, scorpions, cacti, hedgehogs, kangaroos, stars and totems.

use std::f32::consts::{PI, TAU};

use koru_core::kin::Look;

use super::charm::{front, petal, smile};
use super::{
    Colors, Form, Frame, SEG, ball, bat_wing, claws, curve, cut, deep, ell, heads, light_of, limb,
    pale, strong_legs, tier, young,
};
use crate::anim::Anim;
use crate::mesh::{Mesh, Place, V3, hex, koru_path, mix};
use crate::model::Part;

fn round(m: &mut Mesh, radii: V3, color: crate::mesh::Rgba, at: V3) {
    m.add(&Mesh::ellipsoid(radii, color, SEG), Place::at(at));
}

/// The face of a body that is all head: its muzzle, or a smile. Its eyes.
fn front_face(
    m: &mut Mesh,
    c: Colors,
    centre: V3,
    radii: V3,
    [eye_y, spread, size]: [f32; 3],
) -> [f32; 4] {
    let y = eye_y - size * 2.3;
    let z = front(centre, radii, 0.0, y);
    if !heads::feature(m, c, [centre[0], y, z], size * 5.0) {
        smile(m, [centre[0], y, z - 0.012], size * 1.5, radii[0]);
    }
    [eye_y, spread, front(centre, radii, spread, eye_y), size]
}

/// A long neck: small on the young, a tower once grown.
pub(super) fn long_neck(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let leg = 0.24 + 0.09 * f.legs.clamp(0.0, 1.4) - young(0.08);
    let by = leg + 0.17;
    let br = [0.22, 0.2, 0.3];
    let body = [0.0, by, 0.1];
    round(m, br, c.body, body);
    ell(m, [0.16, 0.12, 0.24], c.belly, [0.0, by - 0.09, 0.06]);
    strong_legs(m, c, by, leg, -0.08, 0.28);
    let r = 0.13 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.06);
    let tall = 0.42 + 0.12 * f.long.clamp(0.0, 1.4) - young(0.18);
    let head = [0.0, by + 0.12 + tall, -0.3];
    let neck = curve(
        [0.0, by + 0.04, -0.06],
        [0.0, by + 0.22, -0.36],
        [0.0, head[1] - r * 0.2, head[2] + r * 0.35],
        12,
    );
    let (a, b) = (c.body, mix(c.body, c.accent, 0.55));
    m.add(
        &Mesh::tube(
            &neck,
            |t| 0.15 - 0.075 * t,
            move |t| {
                if (t * 5.0).fract() < 0.3 && t > 0.15 {
                    b
                } else {
                    a
                }
            },
            12,
        ),
        Place::at([0.0; 3]),
    );
    // A row of tufts down the nape.
    for k in 1..6 {
        let p = neck[k * 2];
        m.add(
            &petal(0.1, 0.035, c.accent),
            Place::at([p[0], p[1] + 0.02, p[2] + 0.075]).rot([62.0, 0.0, 0.0]),
        );
    }
    let eyes = heads::head(m, c, head, r, f.snout);
    let tail = [0.0, by + 0.02, 0.42];
    let path = curve(tail, [0.0, by + 0.1, 0.6], [0.0, by - 0.18, 0.66], 8);
    limb(m, &path, 0.06, 0.02, c.body);
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: path[8],
        eyes,
        shadow: 0.42,
    }
}

/// A seal: lying down, its chest up, two flippers and a forked tail.
pub(super) fn seal(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let long = 0.5 + 0.14 * f.long.clamp(0.0, 1.4) - young(0.12);
    let r = 0.17 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.06);
    let head = [0.0, 0.56 + 0.05 * f.legs.min(1.4), -0.26];
    let spine: Vec<V3> = curve(
        [0.0, head[1] - r * 0.5, head[2] + 0.05],
        [0.0, 0.12, -0.16],
        [0.0, 0.12, long],
        14,
    );
    let c0 = c.body;
    m.add(
        &Mesh::tube(
            &spine,
            |t| 0.11 + 0.13 * (PI * (t * 0.9 + 0.08)).sin().max(0.0) - 0.07 * t,
            move |_| c0,
            18,
        ),
        Place::at([0.0; 3]),
    );
    let body = [0.0, 0.24, 0.02];
    ell(m, [0.16, 0.2, 0.13], c.belly, [0.0, 0.3, -0.2]);
    let shade = deep(c.body, 0.15);
    for side in [-1.0f32, 1.0] {
        // The flippers, flat on the ground.
        m.add(
            &Mesh::ellipsoid([0.2, 0.035, 0.1], shade, 14),
            Place::at([side * 0.3, 0.07, -0.12]).rot([0.0, side * -28.0, side * -14.0]),
        );
        m.add(
            &petal(0.26, 0.1, shade),
            Place::at([side * 0.02, 0.13, long - 0.02]).rot([74.0, 0.0, side * -34.0]),
        );
    }
    let eyes = heads::head(m, c, head, r, f.snout);
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: [0.23, 0.21, 0.28],
        tail: [0.0, 0.18, long + 0.12],
        eyes,
        shadow: 0.44,
    }
}

/// A snail: a soft foot, a neck held up, a great spiral shell on its back.
pub(super) fn snail(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let grown = f32::from(tier() - 1);
    let skin = pale(mix(c.body, c.belly, 0.35), 0.1);
    ell(m, [0.17, 0.09, 0.48], skin, [0.0, 0.09, 0.02]);
    ell(
        m,
        [0.2, 0.045, 0.52],
        pale(c.belly, 0.2),
        [0.0, 0.045, 0.04],
    );
    let r = 0.16 + young(0.05);
    let head = [0.0, 0.44 + 0.05 * f.legs.min(1.4), -0.42];
    limb(
        m,
        &curve(
            [0.0, 0.1, -0.22],
            [0.0, 0.18, -0.48],
            [0.0, head[1] - r * 0.4, head[2] + 0.02],
            8,
        ),
        0.14,
        0.11,
        skin,
    );
    // The shell: a tube coiled on itself, on its side.
    let size = 0.3 + 0.05 * grown;
    let at = [0.0, 0.16 + size, 0.12];
    // Coiled on its side, a tall turret, a round pebble, or a crown of spines.
    let kind = cut(4, 1);
    if kind == 1 {
        for k in 0..6 {
            let t = k as f32 / 6.0;
            let s = size * (1.0 - 0.8 * t);
            ell(
                m,
                [s, size * 0.34, s],
                if k % 2 == 0 { c.body } else { c.accent },
                [0.0, 0.2 + size * 0.42 * k as f32, 0.12 + 0.06 * t],
            );
        }
    } else if kind == 2 {
        ell(m, [size * 1.1, size * 0.95, size * 1.15], c.body, at);
        for k in 0..5 {
            let a = PI * (k as f32 + 0.5) / 5.0;
            let rib: Vec<V3> = (0..=12)
                .map(|i| {
                    let b = PI * i as f32 / 12.0;
                    [
                        a.cos() * b.sin() * size * 1.12,
                        at[1] + a.sin() * b.sin() * size * 0.97,
                        at[2] - b.cos() * size * 1.17,
                    ]
                })
                .collect();
            limb(m, &rib, 0.026, 0.026, c.accent);
        }
    } else {
        let coil: Vec<V3> = (0..=44)
            .map(|i| {
                let t = i as f32 / 44.0;
                let a = TAU * 2.1 * t - 0.6;
                let q = size * 0.62 * (1.0 - t * 0.88);
                [0.05 * t, at[1] + a.cos() * q, at[2] + a.sin() * q]
            })
            .collect();
        let (a, b) = (c.body, c.accent);
        for side in [-1.0f32, 1.0] {
            let half: Vec<V3> = coil
                .iter()
                .map(|p| [side * p[0] * 2.4, p[1], p[2]])
                .collect();
            m.add(
                &Mesh::tube(
                    &half,
                    |t| size * (0.4 - 0.26 * t),
                    move |t| if (t * 13.0).fract() < 0.35 { b } else { a },
                    12,
                ),
                Place::at([0.0; 3]),
            );
        }
        if kind == 3 {
            for k in 0..9 {
                let a = PI * (k as f32 + 0.3) / 9.0;
                m.add(
                    &Mesh::cone(0.05, size * 0.62, c.accent, pale(c.accent, 0.6), 7),
                    Place::at([
                        0.0,
                        at[1] + a.sin() * size * 0.86,
                        at[2] - a.cos() * size * 0.86,
                    ])
                    .rot([a.to_degrees() - 90.0, 0.0, 0.0]),
                );
            }
        }
    }
    let paint = Colors { body: skin, ..c };
    let eyes = heads::head(m, paint, head, r, f.snout);
    // Two soft horns, a bead at their ends.
    for side in [-1.0f32, 1.0] {
        let top = [side * 0.1, head[1] + r + 0.13, head[2] - 0.05];
        limb(
            m,
            &[[side * 0.06, head[1] + r * 0.8, head[2]], top],
            0.022,
            0.016,
            skin,
        );
        ball(m, 0.034, c.accent, top);
    }
    Frame {
        head,
        head_r: [r; 3],
        body: at,
        body_r: [size * 0.75, size, size],
        tail: [0.0, 0.1, 0.5],
        eyes,
        shadow: 0.42,
    }
}

/// An octopus: a great soft head on eight curling arms.
pub(super) fn octopus(c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let grown = f32::from(tier() - 1);
    let hr = [0.3, 0.33 + 0.05 * f.long.min(1.4), 0.29];
    let head = [0.0, 0.3 + hr[1] * 0.8, 0.0];
    round(m, hr, c.body, head);
    ell(m, [0.25, 0.14, 0.24], c.body, [0.0, 0.27, 0.0]);
    let reach = 0.4 + 0.07 * grown;
    let mut bunches = [Mesh::default(), Mesh::default()];
    // Eight arms, six thick ones, or ten thin ones held high.
    let kind = cut(3, 1);
    let arms = [8, 6, 10][kind];
    let thick = [0.07, 0.1, 0.045][kind];
    let lift = [0.0, 0.0, 0.2][kind];
    for k in 0..arms {
        let a = TAU * (k as f32 + 0.5) / arms as f32;
        let (x, z) = (a.cos(), a.sin());
        let mut path = curve(
            [x * 0.16, 0.24, z * 0.16],
            [x * reach * 0.8, 0.02, z * reach * 0.8],
            [x * reach, 0.05 + lift, z * reach],
            8,
        );
        // The end curls up like a koru.
        for j in 1..=7 {
            let t = j as f32 / 7.0 * 4.6;
            let q = 0.065 * (1.0 - j as f32 / 11.0);
            path.push([
                x * (reach + q * t.sin()),
                0.05 + lift + 0.065 - q * t.cos(),
                z * (reach + q * t.sin()),
            ]);
        }
        let (body, tip) = (c.body, c.accent);
        let arm = &mut bunches[usize::from(x > 0.0)];
        arm.add(
            &Mesh::tube(
                &path,
                |t| thick * (1.0 - t) + 0.016,
                move |t| mix(body, tip, t * t),
                8,
            ),
            Place::at([0.0; 3]),
        );
        for j in [3usize, 5, 7] {
            let p = path[j];
            ball(arm, 0.02, pale(c.belly, 0.2), [p[0], p[1] + 0.05, p[2]]);
        }
    }
    for (mesh, name) in bunches.into_iter().zip(["arms_l", "arms_r"]) {
        let phase = if name == "arms_l" { 0.0 } else { 0.4 };
        parts.push(Part::moving(
            name,
            [0.0, 0.25, 0.0],
            mesh,
            Anim::Sway,
            phase,
            0.5,
        ));
    }
    let eyes = front_face(m, c, head, hr, [head[1] - 0.02, 0.14, 0.052]);
    Frame {
        head,
        head_r: hr,
        body: head,
        body_r: hr,
        tail: [0.0, 0.3, 0.3],
        eyes,
        shadow: 0.42,
    }
}

/// A ray: a wide flat kite of a body, gliding, a long thin tail.
pub(super) fn ray(c: Colors, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.6;
    let br = [0.31, 0.19, 0.38];
    let body = [0.0, y, 0.0];
    round(m, br, c.body, body);
    ell(m, [0.25, 0.11, 0.32], c.belly, [0.0, y - 0.1, -0.02]);
    let kind = cut(3, 1);
    let span = [0.42, 0.3, 0.5][kind] + 0.07 * grow;
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * 0.12, y, 0.0];
        let mut wing = Mesh::default();
        // Rows of ribs, shorter and shorter toward the tip, make a soft triangle.
        for k in 0..7 {
            let t = k as f32 / 6.0;
            let x = side * (0.18 + span * t);
            // A triangle, a round disc, or wings bent back like a swallow's.
            let deepz = [
                0.3 * (1.0 - t).powf(0.8) + 0.035,
                0.36 * (1.0 - t * t).max(0.0).sqrt() + 0.03,
                0.2 * (1.0 - t).powf(0.5) + 0.03,
            ][kind];
            wing.add(
                &Mesh::ellipsoid(
                    [span / 7.0 * 1.25, 0.08 * (1.0 - t) + 0.024, deepz],
                    if k >= 5 {
                        c.accent
                    } else {
                        mix(c.body, c.accent, t * 0.4)
                    },
                    14,
                ),
                Place::at([x, y + 0.1 * t * t, [0.06, 0.02, 0.34 * t][kind] * t]).rot([
                    0.0,
                    0.0,
                    side * 12.0 * t,
                ]),
            );
        }
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side * 0.5));
    }
    let tail = [0.0, y + 0.02, 0.3];
    let path = curve(
        tail,
        [0.0, y + 0.02, 0.62],
        [0.0, y + 0.22 + 0.08 * grow, 0.86],
        12,
    );
    let mut t = Mesh::default();
    limb(&mut t, &path, 0.045, 0.012, c.body);
    parts.push(Part::moving("tail", tail, t, Anim::Wag, 0.2, 0.6));
    // Two little horns that guide the water to its mouth.
    for side in [-1.0f32, 1.0] {
        limb(
            m,
            &curve(
                [side * 0.24, y - 0.04, -0.3],
                [side * 0.29, y - 0.04, -0.48],
                [side * 0.18, y - 0.06, -0.53],
                5,
            ),
            0.04,
            0.022,
            c.accent,
        );
    }
    let face = [0.33, 0.29, 0.33];
    let head = [0.0, y + 0.03, -0.12];
    round(m, face, c.body, head);
    let eyes = front_face(m, c, head, face, [y + 0.12, 0.18, 0.064]);
    Frame {
        head,
        head_r: face,
        body,
        body_r: br,
        tail: path[12],
        eyes,
        shadow: 0.36,
    }
}

/// A mushroom: a plump stalk with a face, under a great cap.
pub(super) fn mushroom(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let grown = f32::from(tier() - 1);
    let flesh = pale(mix(c.belly, c.body, 0.08), 0.15);
    let br = [0.23, 0.27 + 0.05 * f.long.min(1.4), 0.22];
    let body = [0.0, 0.08 + br[1], 0.0];
    round(m, br, flesh, body);
    for side in [-1.0f32, 1.0] {
        ell(
            m,
            [0.095, 0.065, 0.13],
            deep(c.body, 0.1),
            [side * 0.12, 0.06, -0.06],
        );
        ball(m, 0.06, flesh, [side * 0.25, body[1] - 0.06, -0.1]);
    }
    let top = body[1] + br[1] * 0.55;
    let wide = 0.42 + 0.06 * grown + 0.06 * f.head.clamp(0.0, 1.0);
    let high = 0.24 + 0.08 * f.legs.min(1.4);
    // The cap: a dome, its edge rolled, its gills underneath.
    // Or a pointed hood, a wide dish, a tall bell.
    let kind = cut(4, 1);
    let (wide, high) = [
        (wide, high),
        (wide * 0.82, high * 1.9),
        (wide * 1.25, high * 0.55),
        (wide * 0.72, high * 1.7),
    ][kind];
    let dome = Mesh::ellipsoid([wide, high, wide], c.body, SEG);
    let cap = Mesh {
        positions: dome
            .positions
            .iter()
            .map(|p| {
                let up = (p[1] / high).max(0.0);
                let thin = if kind == 1 {
                    1.0 - 0.5 * up * (1.0 - up) - 0.4 * up
                } else {
                    1.0
                };
                [p[0] * thin, p[1].max(-0.045), p[2] * thin]
            })
            .collect(),
        ..dome
    };
    m.add(&cap, Place::at([0.0, top, 0.0]));
    for k in 0..16 {
        let a = TAU * k as f32 / 16.0;
        m.add(
            &Mesh::ellipsoid([wide * 0.4, 0.02, 0.018], pale(c.belly, 0.3), 6),
            Place::at([a.cos() * wide * 0.5, top - 0.05, a.sin() * wide * 0.5]).rot([
                0.0,
                -a.to_degrees(),
                0.0,
            ]),
        );
    }
    if kind >= 2 {
        // Not dotted: ringed.
        for (q, s) in [(0.86f32, 0.034f32), (0.55, 0.028)] {
            let ring: Vec<V3> = (0..=28)
                .map(|k| {
                    let a = TAU * k as f32 / 28.0;
                    let up = (1.0 - q * q).sqrt() * high;
                    [a.cos() * wide * q, top + up, a.sin() * wide * q]
                })
                .collect();
            limb(m, &ring, s, s, pale(c.accent, 0.2));
        }
    }
    for k in 0..if kind < 2 { 9 } else { 0 } {
        let a = k as f32 * 2.399_963 + 0.5;
        let b = 0.35 + 1.1 * k as f32 / 9.0;
        let p = [a.cos() * b.cos(), b.sin(), a.sin() * b.cos()];
        let s = 0.05 + 0.02 * (k % 3) as f32;
        m.add(
            &Mesh::ellipsoid([s, s * 0.45, s], pale(c.accent, 0.3), 10),
            Place::at({
                let q = if kind == 1 {
                    wide * (1.0 - 0.5 * p[1] * (1.0 - p[1]) - 0.4 * p[1])
                } else {
                    wide
                };
                [p[0] * q * 0.97, top + p[1] * high * 0.97, p[2] * q * 0.97]
            })
            .rot([p[2] * 60.0, 0.0, -p[0] * 60.0]),
        );
    }
    let paint = Colors { body: flesh, ..c };
    let eyes = front_face(m, paint, body, br, [body[1] + 0.03, 0.105, 0.045]);
    Frame {
        head: [0.0, top, 0.0],
        head_r: [wide, high, wide],
        body,
        body_r: br,
        tail: [0.0, 0.18, 0.22],
        eyes,
        shadow: 0.4,
    }
}

/// A cloud: puffs all around a round face, two little feet under it, drops falling.
pub(super) fn cloud(look: &Look, c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.6;
    let wide = 0.34 + 0.07 * f.long.min(1.4);
    let core = [wide * 0.78, 0.27, 0.27];
    let body = [0.0, y, 0.0];
    round(m, core, c.body, body);
    let light = pale(c.body, 0.45);
    // A heap, a flat trail of mist, or a storm cloud piled high.
    let kind = cut(3, 1);
    for k in 0..if kind == 1 { 9 } else { 0 } {
        let t = k as f32 / 8.0;
        let s = 0.2 * (1.0 - t * 0.75);
        ball(
            m,
            s,
            mix(light, c.body, t),
            [
                0.24 + 0.06 * k as f32,
                y - 0.1 + 0.1 * (t * 7.0).sin(),
                0.1 + 0.04 * k as f32,
            ],
        );
        ball(
            m,
            s * 0.8,
            light,
            [
                -0.24 - 0.05 * k as f32,
                y + 0.06 - 0.1 * (t * 6.0).sin(),
                0.1 + 0.03 * k as f32,
            ],
        );
    }
    for k in 0..if kind == 2 { 14 } else { 0 } {
        let t = (k / 2) as f32 / 6.0;
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        ball(
            m,
            0.17 - 0.07 * t,
            mix(c.body, light, t),
            [side * (0.16 - 0.1 * t), y + 0.22 + 0.4 * t, 0.08],
        );
    }
    for k in 0..13 {
        let a = TAU * k as f32 / 13.0;
        let s = 0.13 + 0.035 * ((k * 5) % 3) as f32;
        let up = if a.sin() > 0.0 { 0.24 } else { 0.14 };
        ball(
            m,
            s,
            if a.sin() > 0.1 { light } else { c.body },
            [
                a.cos() * wide,
                y + a.sin() * up,
                0.06 + 0.05 * (k % 2) as f32,
            ],
        );
    }
    for k in 0..5 {
        let x = (k as f32 - 2.0) * wide * 0.42;
        ball(
            m,
            0.15,
            light,
            [x, y + 0.2 - 0.05 * (k as f32 - 2.0).abs(), 0.1],
        );
    }
    let mut rain = Mesh::default();
    let drop = light_of(look.element);
    for (x, dy) in [(-0.2f32, 0.0f32), (0.0, 0.08), (0.2, 0.02)] {
        rain.add(
            &Mesh::ellipsoid([0.022, 0.04, 0.022], drop, 8),
            Place::at([x, y - 0.36 - dy, 0.05]),
        );
    }
    parts.push(Part::moving(
        "rain",
        [0.0, y - 0.3, 0.0],
        rain,
        Anim::Float,
        0.3,
        0.7,
    ));
    for side in [-1.0f32, 1.0] {
        ell(
            m,
            [0.07, 0.05, 0.09],
            c.accent,
            [side * 0.12, y - 0.29, -0.06],
        );
    }
    let eyes = front_face(m, c, body, core, [y + 0.05, 0.13, 0.052]);
    Frame {
        head: [0.0, y + 0.06, 0.02],
        head_r: [wide * 0.9, 0.32, 0.28],
        body,
        body_r: [wide, 0.27, 0.28],
        tail: [0.0, y, 0.3],
        eyes,
        shadow: 0.34,
    }
}

/// A caterpillar: rings in an arch, a pair of boots under each, a big head.
pub(super) fn caterpillar(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let n = 5 + usize::from(tier() - 1);
    let r0 = 0.155;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        let rise = 0.17 * (t * PI).sin();
        let at = [0.0, 0.2 + rise, -0.14 + 0.62 * t];
        let r = r0 * (1.0 - 0.32 * t);
        ell(
            m,
            [r * 1.08, r, r * 0.86],
            if k % 2 == 0 {
                c.body
            } else {
                mix(c.body, c.accent, 0.6)
            },
            at,
        );
        ell(
            m,
            [r * 0.7, r * 0.5, r * 0.7],
            c.belly,
            [0.0, at[1] - r * 0.6, at[2]],
        );
        for side in [-1.0f32, 1.0] {
            limb(
                m,
                &[
                    [side * r * 0.6, at[1] - r * 0.4, at[2]],
                    [side * r * 0.95, 0.05, at[2]],
                ],
                0.035,
                0.03,
                deep(c.body, 0.25),
            );
            ell(
                m,
                [0.05, 0.038, 0.06],
                c.accent,
                [side * r * 0.95, 0.038, at[2] - 0.015],
            );
        }
        if k > 0 {
            m.add(
                &petal(0.1 + 0.02 * f32::from(tier()), 0.04, c.accent),
                Place::at([0.0, at[1] + r * 0.85, at[2]]).rot([18.0, 0.0, 0.0]),
            );
        }
    }
    let r = 0.19 + young(0.04);
    let head = [0.0, 0.46 + 0.05 * f.legs.min(1.4), -0.3];
    limb(m, &[[0.0, 0.24, -0.14], head], 0.13, 0.1, c.body);
    let eyes = heads::head(m, c, head, r, f.snout * 0.6);
    Frame {
        head,
        head_r: [r; 3],
        body: [0.0, 0.34, 0.12],
        body_r: [0.16, 0.17, 0.32],
        tail: [0.0, 0.24, 0.54],
        eyes,
        shadow: 0.4,
    }
}

/// A penguin: upright, a dark coat over a white front, flippers, flat feet.
pub(super) fn penguin(c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let tall = 0.32 + 0.08 * f.long.min(1.4) - young(0.04);
    let br = [0.25, tall, 0.23];
    let body = [0.0, 0.06 + tall, 0.0];
    round(m, br, c.body, body);
    m.add(
        &Mesh::ellipsoid(
            [br[0] * 0.82, tall * 0.86, br[2] * 0.7],
            pale(c.belly, 0.3),
            20,
        ),
        Place::at([0.0, body[1] - 0.02, -br[2] * 0.4]),
    );
    let horn = mix(hex("#ffa93c"), c.accent, 0.2);
    for side in [-1.0f32, 1.0] {
        ell(m, [0.09, 0.03, 0.14], horn, [side * 0.12, 0.03, -0.12]);
        claws(m, [side * 0.12, 0.035, -0.24], 0.05, false);
    }
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * br[0] * 0.88, body[1] + tall * 0.42, 0.0];
        let wing = Mesh::default().with(
            &Mesh::ellipsoid([0.045, 0.2, 0.1], deep(c.body, 0.12), 14),
            Place::at([base[0] + side * 0.07, base[1] - 0.15, 0.0]).rot([0.0, 0.0, side * 24.0]),
        );
        parts.push(Part::moving(name, base, wing, Anim::Sway, 0.2, side * 0.8));
    }
    m.add(
        &petal(0.16, 0.08, c.body),
        Place::at([0.0, 0.12, br[2] * 0.8]).rot([112.0, 0.0, 0.0]),
    );
    let r = 0.19 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.05);
    let head = [0.0, body[1] + tall + r * 0.45, -0.03];
    let eyes = heads::head(m, c, head, r, f.snout);
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, 0.14, br[2] + 0.1],
        eyes,
        shadow: 0.34,
    }
}

/// A bat: a ball of fur hanging in the air between two great wings.
pub(super) fn bat(c: Colors, f: Form, grow: f32, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let y = 0.66;
    let r = 0.23 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.02);
    let head = [0.0, y + 0.06, -0.03];
    let br = [0.18, 0.2, 0.16];
    let body = [0.0, y - 0.2, 0.05];
    round(m, br, c.body, body);
    ell(m, [0.12, 0.14, 0.08], c.belly, [0.0, y - 0.2, -0.07]);
    for k in 0..7 {
        let a = PI * k as f32 / 6.0;
        ball(
            m,
            0.07,
            pale(c.belly, 0.3),
            [a.cos() * 0.15, y - 0.1 - a.sin() * 0.04, -0.08 * a.sin()],
        );
    }
    for side in [-1.0f32, 1.0] {
        limb(
            m,
            &[[side * 0.07, y - 0.36, 0.04], [side * 0.08, y - 0.45, 0.0]],
            0.025,
            0.02,
            deep(c.body, 0.3),
        );
        ell(
            m,
            [0.04, 0.022, 0.055],
            deep(c.body, 0.3),
            [side * 0.08, y - 0.46, -0.02],
        );
    }
    for (side, name) in [(-1.0f32, "wing_l"), (1.0, "wing_r")] {
        let base = [side * 0.15, y - 0.12, 0.08];
        let wing = bat_wing(
            side,
            base,
            0.46 + 0.16 * grow,
            mix(c.accent, c.body, 0.2),
            deep(c.body, 0.25),
        );
        parts.push(Part::moving(name, base, wing, Anim::Flap, 0.0, side));
    }
    let eyes = heads::head(m, c, head, r, f.snout * 0.5);
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, y - 0.3, 0.2],
        eyes,
        shadow: 0.3,
    }
}

/// A scorpion: low on six legs, two round mittens, its tail arched over it like a lamp
/// post, a soft light at its end.
pub(super) fn scorpion(
    look: &Look,
    c: Colors,
    f: Form,
    m: &mut Mesh,
    parts: &mut Vec<Part>,
) -> Frame {
    let y = 0.26;
    for (k, w) in [(0.0f32, 0.23f32), (1.0, 0.22), (2.0, 0.18)] {
        ell(
            m,
            [w, 0.13, 0.13],
            if k == 1.0 {
                mix(c.body, c.accent, 0.35)
            } else {
                c.body
            },
            [0.0, y, 0.0 + 0.15 * k],
        );
    }
    let legs = deep(c.body, 0.25);
    for side in [-1.0f32, 1.0] {
        for (k, z) in [-0.02f32, 0.13, 0.27].into_iter().enumerate() {
            limb(
                m,
                &curve(
                    [side * 0.16, y, z],
                    [side * 0.38, y + 0.14, z + 0.03 * k as f32],
                    [side * 0.38, 0.02, z + 0.08 * (k as f32 - 0.6)],
                    7,
                ),
                0.035,
                0.022,
                legs,
            );
        }
    }
    for (side, name) in [(-1.0f32, "claw_l"), (1.0, "claw_r")] {
        let shoulder = [side * 0.18, y, -0.1];
        let hand = [side * 0.38, y + 0.08, -0.36];
        let mut claw = Mesh::default();
        limb(
            &mut claw,
            &curve(shoulder, [side * 0.42, y + 0.05, -0.12], hand, 6),
            0.045,
            0.035,
            c.body,
        );
        ell(&mut claw, [0.085, 0.075, 0.1], c.accent, hand);
        for (dx, tilt) in [(0.045f32, -16.0f32), (-0.045, 16.0)] {
            claw.add(
                &Mesh::ellipsoid([0.032, 0.04, 0.085], pale(c.accent, 0.3), 10),
                Place::at([hand[0] + dx, hand[1], hand[2] - 0.11]).rot([0.0, tilt, 0.0]),
            );
        }
        parts.push(Part::moving(
            name,
            shoulder,
            claw,
            Anim::Sway,
            0.2,
            side * 0.7,
        ));
    }
    // The tail: beads, up and over.
    let high = 0.52 + 0.08 * f32::from(tier());
    let path = curve(
        [0.0, y, 0.4],
        [0.0, y + high * 0.75, 0.78],
        [0.0, y + high, 0.22],
        7,
    );
    let mut tail = Mesh::default();
    for (k, p) in path.iter().enumerate() {
        let t = k as f32 / 7.0;
        ball(
            &mut tail,
            0.09 - 0.035 * t,
            if k % 2 == 0 { c.body } else { c.accent },
            *p,
        );
    }
    let end = path[7];
    ball(
        &mut tail,
        0.06,
        light_of(look.element),
        [end[0], end[1] - 0.02, end[2] - 0.09],
    );
    parts.push(Part::moving(
        "tail",
        [0.0, y, 0.4],
        tail,
        Anim::Wag,
        0.1,
        0.4,
    ));
    let r = 0.17 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.05);
    let head = [0.0, y + 0.12, -0.2];
    let eyes = heads::head(m, c, head, r, f.snout * 0.5);
    Frame {
        head,
        head_r: [r; 3],
        body: [0.0, y, 0.14],
        body_r: [0.23, 0.14, 0.26],
        tail: end,
        eyes,
        shadow: 0.42,
    }
}

/// A cactus: a ribbed column with a face, its two arms up, a flower at each end.
pub(super) fn cactus(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let grown = f32::from(tier() - 1);
    let tall = 0.36 + 0.09 * f.long.min(1.4) - young(0.06);
    // A column, a barrel, a pear with paddles, or a slim one with three branches a side.
    let kind = cut(4, 1);
    let tall = tall * [1.0, 0.72, 0.9, 1.25][kind];
    let br = [
        [0.25, 0.36, 0.3, 0.2][kind],
        tall,
        [0.24, 0.34, 0.17, 0.2][kind],
    ];
    let body = [0.0, 0.1 + tall, 0.0];
    round(m, br, c.body, body);
    // The ribs, and white tufts of down on them.
    for k in 0..12 {
        let a = TAU * (k as f32 + 0.5) / 12.0;
        let rib: Vec<V3> = (0..=8)
            .map(|i| {
                let b = -1.1 + 2.3 * i as f32 / 8.0;
                [
                    a.cos() * b.cos() * br[0] * 1.0,
                    body[1] + b.sin() * tall,
                    a.sin() * b.cos() * br[2] * 1.0,
                ]
            })
            .collect();
        limb(m, &rib, 0.022, 0.022, deep(c.body, 0.18));
        if a.sin() > -0.72 {
            for i in [2usize, 4, 6] {
                m.add(
                    &Mesh::sphere(0.024, pale(c.belly, 0.6), 6).faceted(),
                    Place::at([rib[i][0] * 1.08, rib[i][1], rib[i][2] * 1.08]),
                );
            }
        }
    }
    for side in [-1.0f32, 1.0] {
        if kind == 2 {
            // Flat round paddles, one on the other.
            for (x, y, s) in [
                (0.36f32, 0.12f32, 0.15f32),
                (0.5, 0.36, 0.11),
                (0.2, 0.42, 0.12),
            ] {
                let at = [side * x, body[1] + y, 0.02];
                ell(m, [s, s * 1.2, 0.05], pale(c.body, 0.12), at);
                ball(m, 0.035, c.accent, [at[0], at[1] + s * 1.2, 0.02]);
            }
        } else if kind == 3 {
            for (y, long) in [(-0.2f32, 0.2f32), (0.06, 0.26), (0.32, 0.18)] {
                let root = [side * 0.12, body[1] + y, 0.0];
                let end = [side * (0.16 + long), body[1] + y + 0.12, 0.0];
                limb(m, &[root, end], 0.055, 0.05, c.body);
                ball(m, 0.06, c.accent, end);
            }
        } else if kind == 0 {
            let lift = 0.05 * side;
            let end = [
                side * (0.4 + 0.02 * grown),
                body[1] + 0.16 + lift + 0.05 * grown,
                0.0,
            ];
            let path = curve(
                [side * 0.2, body[1] - 0.06 + lift, 0.0],
                [side * 0.44, body[1] - 0.12 + lift, 0.0],
                end,
                9,
            );
            limb(m, &path, 0.075, 0.07, c.body);
            ball(m, 0.075, c.body, end);
            for k in 0..5 {
                let a = TAU * k as f32 / 5.0;
                ball(
                    m,
                    0.034,
                    c.accent,
                    [end[0] + a.cos() * 0.045, end[1] + 0.075, a.sin() * 0.045],
                );
            }
        }
        ell(
            m,
            [0.1, 0.06, 0.13],
            deep(c.body, 0.2),
            [side * 0.12, 0.06, -0.05],
        );
    }
    let eyes = front_face(m, c, body, br, [body[1] + 0.08, 0.11, 0.048]);
    Frame {
        head: body,
        head_r: br,
        body,
        body_r: br,
        tail: [0.0, 0.16, br[2]],
        eyes,
        shadow: 0.36,
    }
}

/// A hedgehog: a dome of soft quills, a small face peeping out.
pub(super) fn hedgehog(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let grown = f32::from(tier() - 1);
    let br = [0.29, 0.27, 0.34 + 0.05 * f.long.min(1.4)];
    let body = [0.0, 0.31, 0.08];
    round(m, br, deep(c.body, 0.12), body);
    ell(m, [0.22, 0.12, 0.27], c.belly, [0.0, 0.17, 0.02]);
    let rows = 5;
    for i in 0..rows {
        let b = 0.12 + 1.35 * i as f32 / rows as f32;
        let n = (13.0 * b.cos()).max(3.0) as usize;
        for k in 0..n {
            let a = PI * (-0.16 + 1.32 * (k as f32 + 0.5 * (i % 2) as f32) / n as f32);
            let d = [a.cos() * b.cos(), b.sin(), a.sin() * b.cos()];
            let long = 0.17 + 0.05 * grown + 0.03 * ((i + k) % 2) as f32;
            // Lean back along the body.
            m.add(
                &petal(
                    long,
                    0.042,
                    if (i + k) % 3 == 0 { c.accent } else { c.body },
                ),
                Place::at([
                    body[0] + d[0] * br[0] * 0.92,
                    body[1] + d[1] * br[1] * 0.92,
                    body[2] + d[2] * br[2] * 0.92,
                ])
                .rot([(d[2] + 0.35).clamp(-1.0, 1.0) * 68.0, 0.0, -d[0] * 72.0]),
            );
        }
    }
    for side in [-1.0f32, 1.0] {
        for z in [-0.1f32, 0.24] {
            ell(m, [0.06, 0.06, 0.085], c.belly, [side * 0.16, 0.055, z]);
            claws(m, [side * 0.16, 0.045, z - 0.075], 0.04, false);
        }
    }
    let paint = Colors {
        body: pale(mix(c.belly, c.body, 0.25), 0.1),
        ..c
    };
    let r = 0.18 + young(0.05);
    let head = [0.0, 0.3 + 0.03 * f.legs.min(1.4), -0.26];
    let eyes = heads::head(m, paint, head, r, f.snout);
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: [0.0, 0.24, 0.46],
        eyes,
        shadow: 0.4,
    }
}

/// A kangaroo: great haunches, long feet, small arms, a heavy tail, a pocket.
pub(super) fn hopper(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let grown = f32::from(tier() - 1);
    let tall = 0.25 + 0.05 * f.long.min(1.4) - young(0.03);
    let br = [0.2, tall, 0.19];
    let body = [0.0, 0.24 + tall, 0.0];
    m.add(
        &Mesh::ellipsoid(br, c.body, SEG),
        Place::at(body).rot([-14.0, 0.0, 0.0]),
    );
    ell(
        m,
        [0.14, tall * 0.72, 0.1],
        c.belly,
        [0.0, body[1] - 0.02, -0.13],
    );
    // The pocket.
    m.add(
        &Mesh::ellipsoid([0.13, 0.09, 0.06], pale(c.belly, 0.35), 14),
        Place::at([0.0, body[1] - tall * 0.5, -0.19]),
    );
    let shade = deep(c.body, 0.12);
    for side in [-1.0f32, 1.0] {
        m.add(
            &Mesh::ellipsoid([0.11, 0.2, 0.18], shade, 16),
            Place::at([side * 0.19, 0.27, 0.08]).rot([-22.0, 0.0, 0.0]),
        );
        limb(
            m,
            &[[side * 0.2, 0.2, 0.18], [side * 0.2, 0.06, 0.14]],
            0.05,
            0.04,
            c.body,
        );
        ell(
            m,
            [0.07, 0.045, 0.23 + 0.02 * grown],
            c.body,
            [side * 0.2, 0.045, -0.02],
        );
        claws(m, [side * 0.2, 0.04, -0.23 - 0.02 * grown], 0.055, false);
        let hand = [side * 0.15, body[1] + tall * 0.12, -0.27];
        limb(
            m,
            &curve(
                [side * 0.17, body[1] + tall * 0.5, -0.05],
                [side * 0.25, body[1] + tall * 0.1, -0.1],
                hand,
                6,
            ),
            0.045,
            0.034,
            c.body,
        );
        ball(m, 0.042, shade, hand);
    }
    let tail = [0.0, 0.26, 0.17];
    let path = curve(tail, [0.0, 0.02, 0.44], [0.0, 0.08, 0.66 + 0.06 * grown], 9);
    let c0 = c.body;
    m.add(
        &Mesh::tube(&path, |t| 0.09 * (1.0 - t) + 0.028, move |_| c0, 10),
        Place::at([0.0; 3]),
    );
    let r = 0.155 + 0.02 * f.head.clamp(0.0, 1.0) + young(0.075);
    let head = [0.0, body[1] + tall + r * 0.62, -0.1];
    limb(
        m,
        &[
            [0.0, body[1] + tall * 0.6, -0.05],
            [0.0, head[1] - r * 0.3, head[2] + r * 0.3],
        ],
        0.11,
        0.09,
        c.body,
    );
    let eyes = heads::head(m, c, head, r, f.snout);
    Frame {
        head,
        head_r: [r; 3],
        body,
        body_r: br,
        tail: path[9],
        eyes,
        shadow: 0.42,
    }
}

/// A star: five plump arms around a face; it stands on two of them.
pub(super) fn star(c: Colors, f: Form, m: &mut Mesh) -> Frame {
    let grown = f32::from(tier() - 1);
    let reach = 0.42 + 0.05 * f.long.min(1.4) + 0.03 * grown - young(0.04);
    let body = [0.0, 0.5, 0.0];
    let br = [0.25, 0.25, 0.17];
    round(m, br, c.body, body);
    let (a0, tip) = (c.body, c.accent);
    // Five arms, six, four great ones, eight short ones; plump or pointed.
    let arms = [5, 6, 4, 8][cut(4, 1)];
    let plump = [0.17, 0.13, 0.19, 0.1][cut(4, 1)];
    let bend = [0.0, 0.5, -0.4][cut(3, 1)];
    for k in 0..arms {
        let a = TAU * k as f32 / arms as f32 + PI / 2.0;
        let path: Vec<V3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                // Straight, or its ends all bent the same way, like a pinwheel's.
                let q = a + bend * t * t;
                [
                    q.cos() * reach * t,
                    body[1] + q.sin() * reach * t,
                    -0.04 * t * t,
                ]
            })
            .collect();
        m.add(
            &Mesh::tube(
                &path,
                |t| plump * (1.0 - t).powf(0.7) + 0.045,
                move |t| mix(a0, tip, (t - 0.55).max(0.0) * 1.6),
                14,
            ),
            Place::at([0.0; 3]),
        );
        ball(m, 0.05, tip, path[8]);
        for (t, s) in [(0.5f32, 0.03f32), (0.68, 0.024), (0.84, 0.018)] {
            let r = plump * (1.0 - t).powf(0.7) + 0.045;
            let q = a + bend * t * t;
            let (x, y) = (q.cos(), q.sin());
            ball(
                m,
                s,
                pale(c.belly, 0.3),
                [x * reach * t, body[1] + y * reach * t, -r - 0.03 * t],
            );
        }
    }
    ell(m, [0.2, 0.18, 0.1], c.belly, [0.0, body[1] - 0.03, -0.09]);
    let eyes = front_face(
        m,
        c,
        [0.0, body[1], -0.02],
        [0.24, 0.24, 0.18],
        [body[1] + 0.05, 0.1, 0.045],
    );
    Frame {
        head: body,
        head_r: [0.22, reach * 0.96, 0.17],
        body,
        body_r: br,
        tail: [0.0, 0.36, 0.17],
        eyes,
        shadow: 0.34,
    }
}

/// A totem: carved blocks one over the other, floating a little apart, the face on top.
pub(super) fn totem(look: &Look, c: Colors, f: Form, m: &mut Mesh, parts: &mut Vec<Part>) -> Frame {
    let grown = tier();
    let wood = [c.body, mix(c.body, c.accent, 0.7), pale(c.body, 0.2)];
    // Carved in facets, squared, turned round, or waisted like a drum.
    let kind = cut(4, 1);
    let block = |w: f32, h: f32, n: u32, color| match kind {
        0 => Mesh::frustum(w, w * 0.88, h, color, color, n).faceted(),
        1 => Mesh::default().with(
            &Mesh::frustum(w * 1.16, w * 1.16, h, color, color, 4).faceted(),
            Place::at([0.0; 3]).rot([0.0, 45.0, 0.0]),
        ),
        2 => Mesh::frustum(w, w * 0.94, h, color, color, 22),
        _ => {
            let mut m = Mesh::frustum(w * 1.04, w * 0.72, h * 0.5, color, color, 12);
            m.add(
                &Mesh::frustum(w * 0.72, w * 1.04, h * 0.5, color, color, 12),
                Place::at([0.0, h * 0.5, 0.0]),
            );
            m.faceted()
        }
    };
    m.add(
        &block(0.27, 0.16, 8, deep(c.body, 0.2)),
        Place::at([0.0, 0.03, 0.0]),
    );
    let mut y = 0.22;
    let n = usize::from(grown);
    for k in 0..n {
        let w = 0.24 - 0.012 * k as f32;
        let mut ring = block(w, 0.17, if k % 2 == 0 { 6 } else { 8 }, wood[(k + 1) % 3]);
        // A carved koru on its front, a stud on each side.
        let spiral: Vec<V3> = koru_path(0.05, 1.4, 16)
            .into_iter()
            .map(|p| [p[0], p[1] + 0.11, -w * 0.9])
            .collect();
        let light = light_of(look.element);
        limb(&mut ring, &spiral, 0.012, 0.01, light);
        for side in [-1.0f32, 1.0] {
            ball(&mut ring, 0.045, c.accent, [side * w * 0.95, 0.085, 0.0]);
        }
        let at = [0.0, y, 0.0];
        let ring = Mesh::default().with(
            &ring,
            Place::at(at).rot([0.0, if k % 2 == 0 { 0.0 } else { 8.0 }, 0.0]),
        );
        parts.push(Part::moving(
            "block",
            at,
            ring,
            Anim::Float,
            0.25 * k as f32,
            0.35,
        ));
        y += 0.2;
    }
    // The head: a great block with a brow and two wooden wings.
    let hr = [
        0.27,
        0.2 + 0.03 * f.head.clamp(0.0, 1.0) + young(0.05),
        0.25,
    ];
    let head = [0.0, y + hr[1], 0.0];
    m.add(
        &block(hr[0], hr[1] * 2.0, 8, c.body),
        Place::at([0.0, y, 0.0]).rot([0.0, if kind == 1 { 0.0 } else { 22.5 }, 0.0]),
    );
    round(m, [hr[0] * 0.92, hr[1] * 0.95, hr[2] * 0.96], c.body, head);
    for side in [-1.0f32, 1.0] {
        // Wooden wings, round ears, or handles.
        match cut(3, 1) {
            1 => {
                let at = [side * hr[0] * 0.95, head[1] + hr[1] * 0.75, 0.02];
                ell(m, [0.1, 0.1, 0.05], wood[1], at);
                ell(m, [0.06, 0.06, 0.056], c.belly, at);
                continue;
            }
            2 => {
                let q = |x: f32, y: f32| [side * (hr[0] * 0.8 + x), head[1] + y, 0.02];
                limb(
                    m,
                    &curve(q(0.0, 0.13), q(0.3, 0.02), q(0.0, -0.1), 9),
                    0.04,
                    0.04,
                    wood[1],
                );
                continue;
            }
            _ => {}
        }
        for (k, tilt) in [(0.0f32, 62.0f32), (1.0, 88.0)] {
            m.add(
                &petal(0.24 - 0.05 * k, 0.07, wood[1]),
                Place::at([side * hr[0] * 0.75, head[1] + 0.06 - 0.1 * k, 0.03]).rot([
                    0.0,
                    0.0,
                    side * -tilt,
                ]),
            );
        }
    }
    let eyes = front_face(m, c, head, hr, [head[1] + 0.05, 0.12, 0.05]);
    Frame {
        head,
        head_r: hr,
        body: [0.0, 0.3, 0.0],
        body_r: [0.25, 0.22, 0.24],
        tail: [0.0, 0.2, 0.24],
        eyes,
        shadow: 0.34,
    }
}
